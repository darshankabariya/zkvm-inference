//! `R` by streaming (milestone M28): the weights' commitment made without holding the weights' values or their codeword
//! in memory, and saved once per model, so that a request's proof reads it instead of making it again.
//!
//! **Making it.** The weights file is mapped into memory, read only ([`Mapped`]); each column of the commitment
//! (2^24 values) is made from the file when the commitment takes it ([`FileCols`]), box by box of each array
//! there, with the values [`crate::witness::r_columns`] gives, and the file's pages are given back after it.
//! [`crate::commit::commit`] encodes eight columns at a time and takes each row's SHA-256 one block further:
//! what it holds is the rows' states (32 bytes a row of the codeword, 2^25 rows), eight encoded columns and, at
//! the end, the tree. None of it grows with the model past 2^27 values: a larger model has more columns, not
//! longer ones. The root is the one [`crate::prover::commit_r`] gives from `R`'s values laid out in memory.
//!
//! **Saving it.** [`save`] writes the root, the weights file's SHA-256, the description's, the sizes and the
//! tree without its leaves (what [`crate::commit::Com`] holds); [`load`] reads it back for a request, after
//! checking that it is of this weights file and this description. The opening of `R` in a request's proof needs
//! the tree and `R`'s values, which the prover lays out from the file ([`crate::witness::RData`]).
use std::io::{Read as _, Write as _};
use std::os::unix::io::AsRawFd;

use rayon::prelude::*;
use sha2::{Digest as _, Sha256};
use tensor_model::circuit::{Col, SegSpec};
use tensor_prove::merkle::Tree;
use tensor_verify::field::Gl;
use tensor_verify::layout::Layout;
use tensor_verify::sponge::{Digest, Perm16};

use crate::commit::{commit, Columns, Com};
use crate::store::FromFile;
use crate::witness::{described, fill_here, fill_part, r_columns, Values};
use intgemma3_model::Model as GModel;
use intgpt2_model::Model as IntModel;

/// A file mapped into memory, read only.
pub struct Mapped {
    ptr: *mut libc::c_void,
    len: usize,
}

// SAFETY: the mapping is read only and lives as long as the value.
unsafe impl Sync for Mapped {}
unsafe impl Send for Mapped {}

impl Mapped {
    pub fn open(path: &std::path::Path) -> Result<Mapped, String> {
        let file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let len = file.metadata().map_err(|e| format!("{}: {e}", path.display()))?.len() as usize;
        if len == 0 {
            return Err(format!("{}: an empty file", path.display()));
        }
        // SAFETY: a private read-only mapping of the whole file; the file stays open until it is made.
        let ptr = unsafe { libc::mmap(core::ptr::null_mut(), len, libc::PROT_READ, libc::MAP_PRIVATE, file.as_raw_fd(), 0) };
        if ptr == libc::MAP_FAILED {
            return Err(format!("{}: the file could not be mapped", path.display()));
        }
        Ok(Mapped { ptr, len })
    }

    pub fn bytes(&self) -> &[u8] {
        // SAFETY: `len` bytes mapped at `ptr`, read only, for the life of `self`.
        unsafe { core::slice::from_raw_parts(self.ptr as *const u8, self.len) }
    }

    /// Gives the file's pages back: they are read again from the file if they are needed.
    pub fn give_back(&self) {
        // SAFETY: the advice concerns this mapping only; a private read-only mapping is read again on use.
        unsafe { libc::madvise(self.ptr, self.len, libc::MADV_DONTNEED) };
    }
}

impl Drop for Mapped {
    fn drop(&mut self) {
        // SAFETY: the mapping made in `open`.
        unsafe { libc::munmap(self.ptr, self.len) };
    }
}

/// The columns of `R`'s commitment, each made from the weights file when it is taken; since milestone M30 also
/// `R`'s values for a request's proof ([`FromFile`]).
pub struct FileCols<'a> {
    lay: Layout<usize>,
    /// Each segment's entries, 2^this.
    logs: Vec<u32>,
    /// Each column's pieces: the segment, its first entry in the column, where it goes, how many.
    by_col: Vec<Vec<(usize, usize, usize, usize)>>,
    /// Each segment's array (a column of `R`) and box.
    of_seg: Vec<(usize, usize)>,
    wcols: Vec<Col>,
    vals: Vec<Values<'a>>,
    after: Option<&'a (dyn Fn() + Sync)>,
    /// Values of `R` changed in the prover's values but not in the file, for a tamper case (milestone M30): each
    /// (array, index, segment, entry, value).
    over: Vec<(usize, usize, usize, usize, Gl)>,
}

impl<'a> FileCols<'a> {
    /// `R`'s columns from the weights file `file` read as `m`; `after` runs once a column is made (to give the
    /// file's pages back).
    pub fn new(file: &'a [u8], m: &'a IntModel, after: Option<&'a (dyn Fn() + Sync)>) -> Result<FileCols<'a>, String> {
        let (wsegs, wcols, _, vals) = r_columns(file, m)?;
        Ok(FileCols::of(wsegs, wcols, vals, after))
    }

    /// `R`'s columns of any template from its segments, its arrays and their values (GPT-2's from
    /// [`crate::witness::r_columns`], the rotated decoders' from [`crate::rotary::r_columns`], milestone M29).
    pub fn of(wsegs: Vec<SegSpec>, wcols: Vec<Col>, vals: Vec<Values<'a>>, after: Option<&'a (dyn Fn() + Sync)>) -> FileCols<'a> {
        let lay = Layout::new(wsegs.iter().enumerate().map(|(i, s): (usize, &SegSpec)| (i, s.log)).collect());
        let mut of_seg = vec![(usize::MAX, usize::MAX); wsegs.len()];
        for (c, col) in wcols.iter().enumerate() {
            for (b, bx) in col.boxes.iter().enumerate() {
                of_seg[bx.seg] = (c, b);
            }
        }
        assert!(of_seg.iter().all(|&(c, _)| c != usize::MAX), "each segment of R is a box of one array");
        let height = 1usize << lay.h;
        let mut by_col = vec![Vec::new(); lay.cols];
        for &(s, log, off) in &lay.segs {
            let len = 1usize << log;
            let mut from = 0;
            while from < len {
                let at = off + from;
                let (c, in_col) = (at >> lay.h, at & (height - 1));
                let n = (len - from).min(height - in_col);
                by_col[c].push((s, from, in_col, n));
                from += n;
            }
        }
        let logs = wsegs.iter().map(|g| g.log).collect();
        FileCols { lay, logs, by_col, of_seg, wcols, vals, after, over: Vec::new() }
    }

    /// Sets array `c`'s value at index `i` (segment `s`, entry `k`) in the prover's values, not in the file, for a
    /// tamper case; the file's value again takes the change back. Returns the value before.
    pub fn set(&mut self, c: usize, i: usize, s: usize, k: usize, v: Gl) -> Gl {
        let old = self.value(c, i);
        self.over.retain(|o| (o.0, o.1) != (c, i));
        if v != (self.vals[c])(i) {
            self.over.push((c, i, s, k, v));
        }
        old
    }
}

impl FromFile for FileCols<'_> {
    fn value(&self, c: usize, i: usize) -> Gl {
        if !self.over.is_empty() {
            if let Some(o) = self.over.iter().find(|o| (o.0, o.1) == (c, i)) {
                return o.4;
            }
        }
        (self.vals[c])(i)
    }
    fn segment(&self, s: usize) -> Vec<Gl> {
        let (a, b) = self.of_seg[s];
        let mut out = vec![Gl::ZERO; 1usize << self.logs[s]];
        fill_part(&self.wcols[a].boxes[b], 0, &mut out, &self.vals[a]);
        for o in self.over.iter().filter(|o| o.2 == s) {
            out[o.3] = o.4;
        }
        out
    }
    fn segment_part(&self, s: usize, from: usize, out: &mut [Gl]) {
        let (a, b) = self.of_seg[s];
        fill_here(&self.wcols[a].boxes[b], from, out, &self.vals[a]);
        let to = from + out.len();
        for o in self.over.iter().filter(|o| o.2 == s && o.3 >= from && o.3 < to) {
            out[o.3 - from] = o.4;
        }
    }
}

impl Columns for FileCols<'_> {
    fn n(&self) -> u32 {
        self.lay.n
    }
    fn h(&self) -> u32 {
        self.lay.h
    }
    fn cols(&self) -> usize {
        self.lay.cols
    }
    fn col(&self, c: usize) -> Vec<Gl> {
        let mut out = vec![Gl::ZERO; 1usize << self.lay.h];
        for &(s, from, at, n) in &self.by_col[c] {
            let (a, b) = self.of_seg[s];
            fill_part(&self.wcols[a].boxes[b], from, &mut out[at..at + n], &self.vals[a]);
            for o in self.over.iter().filter(|o| o.2 == s && (from..from + n).contains(&o.3)) {
                out[at + o.3 - from] = o.4;
            }
        }
        if let Some(after) = self.after {
            after();
        }
        out
    }
}

/// `R` committed from the weights file at `path`, by streaming, for the model of the description `desc`; also
/// the file's SHA-256 `H`. The file's magic says its integers: GPT-2's, Gemma 3's (milestone M29) or Llama 3's
/// (milestone M30).
pub fn commit_streamed<P: Perm16 + Default>(path: &std::path::Path, desc: &[u8]) -> Result<(Com, [u8; 32]), String> {
    let map = Mapped::open(path)?;
    let bytes = map.bytes();
    let h: [u8; 32] = Sha256::digest(bytes).into();
    map.give_back();
    let give_back = || map.give_back();
    if crate::rotary::is_gemma3(bytes) {
        let gm = GModel::new(bytes).map_err(|e| format!("the weights file: {e:?}"))?;
        let s = crate::rotary::described(desc, &gm.w)?;
        let (wsegs, wcols, _, vals) = crate::rotary::r_columns(bytes, &crate::rotary::RW::gemma3(&gm.w), &s)?;
        let src = FileCols::of(wsegs, wcols, vals, Some(&give_back));
        return Ok((commit::<P>(&src), h));
    }
    if crate::rotary::is_llama3(bytes) {
        let lm = intllama3_model::Model::new(bytes).map_err(|e| format!("the weights file: {e:?}"))?;
        let s = crate::rotary::described_llama(desc, &lm.w)?;
        let (wsegs, wcols, _, vals) = crate::rotary::r_columns(bytes, &crate::rotary::RW::llama3(&lm.w), &s)?;
        let src = FileCols::of(wsegs, wcols, vals, Some(&give_back));
        return Ok((commit::<P>(&src), h));
    }
    let m = IntModel::new(bytes).map_err(|e| format!("the weights file: {e:?}"))?;
    described(desc, &m.w.cfg)?;
    let src = FileCols::new(bytes, &m, Some(&give_back))?;
    Ok((commit::<P>(&src), h))
}

const MAGIC: &[u8; 8] = b"zkvmR\x00\x01\x00";

/// Writes `R`'s commitment for the weights file of SHA-256 `h` and the description of SHA-256 `desc`.
pub fn save(path: &std::path::Path, com: &Com, h: &[u8; 32], desc: &[u8; 32]) -> Result<(), String> {
    let err = |e: std::io::Error| format!("{}: {e}", path.display());
    let mut f = std::io::BufWriter::with_capacity(1 << 24, std::fs::File::create(path).map_err(err)?);
    f.write_all(MAGIC).map_err(err)?;
    f.write_all(h).map_err(err)?;
    f.write_all(desc).map_err(err)?;
    for w in com.root() {
        f.write_all(&w.to_le_bytes()).map_err(err)?;
    }
    for v in [com.n as u64, com.h as u64, com.cols as u64, com.tree.levels.len() as u64] {
        f.write_all(&v.to_le_bytes()).map_err(err)?;
    }
    for level in &com.tree.levels {
        f.write_all(&(level.len() as u64).to_le_bytes()).map_err(err)?;
        let mut buf = Vec::with_capacity(32 * level.len().min(1 << 20));
        for chunk in level.chunks(1 << 20) {
            buf.clear();
            for d in chunk {
                for w in d {
                    buf.extend_from_slice(&w.to_le_bytes());
                }
            }
            f.write_all(&buf).map_err(err)?;
        }
    }
    f.flush().map_err(err)
}

/// Reads `R`'s commitment back, if it is of the weights file of SHA-256 `h` and the description of SHA-256
/// `desc`; checks that its tree gives its root.
pub fn load(path: &std::path::Path, h: &[u8; 32], desc: &[u8; 32]) -> Result<Com, String> {
    let err = |e: std::io::Error| format!("{}: {e}", path.display());
    let mut f = std::io::BufReader::with_capacity(1 << 24, std::fs::File::open(path).map_err(err)?);
    let mut head = [0u8; 8 + 32 + 32 + 32 + 32];
    f.read_exact(&mut head).map_err(err)?;
    if &head[..8] != MAGIC {
        return Err(format!("{}: not a saved R", path.display()));
    }
    if head[8..40] != h[..] || head[40..72] != desc[..] {
        return Err(format!("{}: saved for another weights file or another description", path.display()));
    }
    let word = |b: &[u8], k: usize| u64::from_le_bytes(b[8 * k..8 * k + 8].try_into().expect("8 bytes"));
    let root: Digest = core::array::from_fn(|k| u32::from_le_bytes(head[72 + 4 * k..76 + 4 * k].try_into().expect("4 bytes")));
    let sizes = &head[104..136];
    let (n, hh, cols, nlev) = (word(sizes, 0) as u32, word(sizes, 1) as u32, word(sizes, 2) as usize, word(sizes, 3) as usize);
    if nlev > 64 {
        return Err(format!("{}: {nlev} levels", path.display()));
    }
    let mut levels = Vec::with_capacity(nlev);
    for _ in 0..nlev {
        let mut len = [0u8; 8];
        f.read_exact(&mut len).map_err(err)?;
        let len = u64::from_le_bytes(len) as usize;
        if len > 1 << 40 {
            return Err(format!("{}: a level of {len} digests", path.display()));
        }
        let mut raw = vec![0u8; 32 * len];
        f.read_exact(&mut raw).map_err(err)?;
        let level: Vec<Digest> = raw.par_chunks_exact(32).map(|d| core::array::from_fn(|k| u32::from_le_bytes(d[4 * k..4 * k + 4].try_into().expect("4 bytes")))).collect();
        levels.push(level);
    }
    let mut rest = [0u8; 1];
    if f.read(&mut rest).map_err(err)? != 0 {
        return Err(format!("{}: bytes after the tree", path.display()));
    }
    let com = Com { n, h: hh, cols, tree: Tree { levels } };
    if com.tree.levels.last().map(|l| l.len()) != Some(1) || com.root() != root {
        return Err(format!("{}: the tree does not give its root", path.display()));
    }
    Ok(com)
}

/// Where `R` of the weights file `weights` is saved: beside it, with `.r` after its name.
pub fn saved_path(weights: &std::path::Path) -> std::path::PathBuf {
    let mut p = weights.as_os_str().to_owned();
    p.push(".r");
    p.into()
}
