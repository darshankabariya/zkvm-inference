//! The committed values. A column holds 2^n places and is zero outside its boxes (tensor-model's `circuit`); a
//! box is a segment of its commitment. [`Locator`] finds the box and the entry of a place; [`Laid`] is a
//! commitment's vector with every segment at its offset; [`input`] gives a domain's input over the domain's
//! variables, summed over the variables that the input's map sums over.
use rayon::prelude::*;
use tensor_model::circuit::{At, Col};
use tensor_prove::poly::PAR;
use tensor_verify::field::Gl;
use tensor_verify::layout::Layout;

/// The most runs a box's variables make: beside the box itself, so that finding a place reads no second place in
/// memory (milestone M26: the witness finds a place for every cell it writes). GPT-2's boxes have at most three.
const MAX_RUNS: usize = 4;

/// A box of a column: the bits its fixed variables must have, its segment, and its variables as runs of
/// neighbouring ones (from, length, place in the segment's index), the first `n` of `runs`.
#[derive(Clone, Debug)]
struct BoxAt {
    mask: usize,
    val: usize,
    seg: usize,
    n: usize,
    runs: [(u32, u32, u32); MAX_RUNS],
}

/// Finds a column's places in its boxes.
#[derive(Clone, Debug)]
pub struct Locator {
    boxes: Vec<BoxAt>,
}

impl Locator {
    pub fn new(col: &Col) -> Locator {
        let boxes = col
            .boxes
            .iter()
            .map(|b| {
                let (mut mask, mut val) = (0usize, 0usize);
                for &(k, bit) in &b.fixed {
                    mask |= 1 << k;
                    val |= (bit as usize) << k;
                }
                let mut runs: Vec<(u32, u32, u32)> = Vec::new();
                for (p, &k) in b.vars.iter().enumerate() {
                    match runs.last_mut() {
                        Some(r) if r.0 + r.1 == k => r.1 += 1,
                        _ => runs.push((k, 1, p as u32)),
                    }
                }
                assert!(runs.len() <= MAX_RUNS, "a box whose variables make {} runs", runs.len());
                let mut held = [(0u32, 0u32, 0u32); MAX_RUNS];
                held[..runs.len()].copy_from_slice(&runs);
                BoxAt { mask, val, seg: b.seg, n: runs.len(), runs: held }
            })
            .collect();
        Locator { boxes }
    }

    /// The segment and the entry of place `i`, if it is in a box.
    #[inline(always)]
    pub fn find(&self, i: usize) -> Option<(usize, usize)> {
        for b in &self.boxes {
            if i & b.mask == b.val {
                let mut at = 0usize;
                for &(from, len, to) in &b.runs[..b.n] {
                    at |= ((i >> from) & ((1usize << len) - 1)) << to;
                }
                return Some((b.seg, at));
            }
        }
        None
    }

    /// The segment and the entry of place `i`, and how many places from `i` on lie side by side there (at least
    /// one), if `i` is in a box: where a box's lowest variables are the place's lowest bits, the places up to the
    /// end of those bits are the entries that follow (milestone M26: a run of a column's cells is copied at once).
    pub fn span(&self, i: usize) -> Option<(usize, usize, usize)> {
        for b in &self.boxes {
            if i & b.mask == b.val {
                let (mut at, mut side) = (0usize, 1usize);
                for &(from, len, to) in &b.runs[..b.n] {
                    let low = (1usize << len) - 1;
                    at |= ((i >> from) & low) << to;
                    if from == 0 && to == 0 {
                        side = low + 1 - (i & low);
                    }
                }
                return Some((b.seg, at, side));
            }
        }
        None
    }
}

/// A commitment's vector, each segment at its offset, and the offsets.
pub struct Laid {
    pub vec: Vec<Gl>,
    pub off: Vec<usize>,
    pub logs: Vec<u32>,
}

impl Laid {
    /// The vector of `segs` laid out by `lay`; each segment is dropped once copied.
    pub fn new(lay: &Layout<usize>, segs: Vec<Vec<Gl>>) -> Laid {
        let mut vec = vec![Gl::ZERO; 1usize << lay.n];
        let mut off = vec![usize::MAX; segs.len()];
        let mut logs = vec![0u32; segs.len()];
        let mut segs: Vec<Option<Vec<Gl>>> = segs.into_iter().map(Some).collect();
        for &(s, log, o) in &lay.segs {
            let src = segs[s].take().expect("a segment once");
            assert_eq!(src.len(), 1usize << log, "segment {s} has its length");
            vec[o..o + src.len()].copy_from_slice(&src);
            off[s] = o;
            logs[s] = log;
        }
        Laid { vec, off, logs }
    }

    #[inline(always)]
    pub fn seg(&self, s: usize) -> &[Gl] {
        &self.vec[self.off[s]..self.off[s] + (1usize << self.logs[s])]
    }

    pub fn seg_mut(&mut self, s: usize) -> &mut [Gl] {
        let (o, n) = (self.off[s], 1usize << self.logs[s]);
        &mut self.vec[o..o + n]
    }
}

/// A file of `Gl`s mapped into memory, shared and writable (milestone M19: a full request's 28 GB of cells is
/// more than the laptop holds). What is written goes to the file, and the kernel keeps in memory what fits;
/// pages of a file are written back to it, never to swap. The file is removed once mapped, so that it goes
/// when the mapping does.
pub struct Mapping {
    ptr: *mut Gl,
    len: usize,
}

// SAFETY: the mapping is plain memory owned by this value; shared access is read-only, and mutable access
// goes through `&mut self` or through disjoint slices (`Store::all_mut`).
unsafe impl Send for Mapping {}
unsafe impl Sync for Mapping {}

impl Mapping {
    /// A new file at `path` of `len` elements, zero, mapped.
    pub fn create(path: &std::path::Path, len: usize) -> std::io::Result<Mapping> {
        use std::os::unix::io::AsRawFd;
        let bytes = len.max(1) * 8;
        let file = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(true).open(path)?;
        file.set_len(bytes as u64)?;
        // SAFETY: a new mapping of the whole file, shared, which nothing else maps.
        let ptr = unsafe { libc::mmap(core::ptr::null_mut(), bytes, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_SHARED, file.as_raw_fd(), 0) };
        if ptr == libc::MAP_FAILED {
            return Err(std::io::Error::last_os_error());
        }
        std::fs::remove_file(path)?;
        Ok(Mapping { ptr: ptr as *mut Gl, len })
    }

    pub fn as_slice(&self) -> &[Gl] {
        // SAFETY: `len` elements mapped, zero at first, `Gl` a `u64`.
        unsafe { core::slice::from_raw_parts(self.ptr, self.len) }
    }

    /// Writes the mapping's changed pages to the file and gives its pages back ([`Flush`]).
    pub fn release(&self) {
        self.flush().run();
    }

    /// The mapping's range, for [`Flush::run`].
    pub fn flush(&self) -> Flush {
        Flush { ptr: self.ptr as *mut libc::c_void, bytes: self.len.max(1) * 8 }
    }

    /// The pages that hold elements `from..from + n`, as bytes of the mapping: from the start of the first page
    /// to the end of the last, pages of `page` bytes.
    fn pages(&self, from: usize, n: usize, page: usize) -> (usize, usize) {
        assert!(from + n <= self.len, "a range inside the mapping");
        (from * 8 / page * page, ((from + n) * 8).div_ceil(page) * page)
    }

    /// The bytes `a..b` of the mapping, `a` at the start of a page, for [`Flush::run`].
    fn range(&self, (a, b): (usize, usize)) -> Flush {
        // SAFETY: `a` lies inside the mapping (`pages`).
        Flush { ptr: unsafe { (self.ptr as *mut u8).add(a) } as *mut libc::c_void, bytes: b - a }
    }
}

/// A mapping's range, to write its changed pages to the file and give its pages back to the kernel, also while
/// slices of it are borrowed (the witness writes through [`Store::all_mut`]). Milestone M19: the witness writes
/// a full request's 31 GB faster than the kernel writes changed pages of a file back, and the kernel then makes
/// room by compressing, and swapping out, other processes' memory; written back as it goes, and its pages
/// given back, the prover's values leave memory at the disk's pace. `msync` with `MS_INVALIDATE` frees the
/// range's pages on macOS once they are written; elsewhere it writes them, and the kernel keeps what it
/// will. The values stay in the file, and a later read of them reads the file.
#[derive(Clone, Copy)]
pub struct Flush {
    ptr: *mut libc::c_void,
    bytes: usize,
}

// SAFETY: an address and a length; `run` changes no value in the range.
unsafe impl Send for Flush {}
unsafe impl Sync for Flush {}

impl Flush {
    /// Nothing to write: a store held in memory.
    pub fn none() -> Flush {
        Flush { ptr: core::ptr::null_mut(), bytes: 0 }
    }

    /// Writes the range's changed pages to the file, waits for them, and gives the range's pages back. Called
    /// where no other thread writes to the range.
    pub fn run(&self) {
        if self.bytes == 0 {
            return;
        }
        // SAFETY: a range mapped shared from a file, whole; msync writes its pages and frees them, and
        // changes no value.
        let r = unsafe { libc::msync(self.ptr, self.bytes, libc::MS_SYNC | libc::MS_INVALIDATE) };
        if r != 0 {
            panic!("writing the mapped file back: {}", std::io::Error::last_os_error());
        }
    }
}

impl Drop for Mapping {
    fn drop(&mut self) {
        // SAFETY: the mapping made in `create`, unmapped once.
        unsafe {
            libc::munmap(self.ptr as *mut libc::c_void, self.len.max(1) * 8);
        }
    }
}

/// A vector of `l` zeros whose memory is asked of the system as zeros (milestone M26). `vec![Gl::ZERO; l]` writes
/// every element on the calling thread before any part of the witness starts; memory asked for as zeros is given
/// page by page when it is first written, by the thread that writes it, and a page never written is never given.
pub fn zeros(l: usize) -> Vec<Gl> {
    let mut words = std::mem::ManuallyDrop::new(vec![0u64; l]);
    // SAFETY: `Gl` is `repr(transparent)` over `u64` (the same size and alignment, so the vector's allocation is
    // one of `Gl` too), the word 0 is `Gl::ZERO`, and the vector of words is not dropped: its pointer, length and
    // capacity become the new vector's.
    unsafe { Vec::from_raw_parts(words.as_mut_ptr().cast::<Gl>(), words.len(), words.capacity()) }
}

/// The elements that integers of 32 bits stand for, as an engine holds most segments (milestone M36).
pub fn elements(w: &[i32]) -> Vec<Gl> {
    w.par_iter().with_min_len(1 << 14).map(|&x| Gl::from_i64(x as i64)).collect()
}

/// The values of a list of segments (a commitment's, or the products' outputs): each held in memory, or all in
/// one mapped file, each at its place there. A segment put with another length than its place's is held. A segment of a
/// store made by [`Store::absent`] is in neither until it is put: an engine holds it in its own memory (milestone M36),
/// and a read of it here panics, never gives zeros.
pub struct Store {
    map: Option<Mapping>,
    place: Vec<(usize, usize)>,
    held: Vec<Option<Vec<Gl>>>,
}

impl Store {
    /// Zero segments of the lengths `lens`, held in memory.
    pub fn memory(lens: &[usize]) -> Store {
        Store { map: None, place: lens.iter().map(|&l| (0, l)).collect(), held: lens.iter().map(|&l| Some(zeros(l))).collect() }
    }

    /// Segments of the lengths `lens`, none of them here yet (milestone M36).
    pub fn absent(lens: &[usize]) -> Store {
        Store { map: None, place: lens.iter().map(|&l| (0, l)).collect(), held: lens.iter().map(|_| None).collect() }
    }

    /// Whether segment `s` can be read here.
    pub fn is_here(&self, s: usize) -> bool {
        self.map.is_some() || self.held[s].is_some()
    }

    /// The length of segment `s`, here or not.
    pub fn seg_len(&self, s: usize) -> usize {
        self.held[s].as_ref().map_or(self.place[s].1, |v| v.len())
    }

    /// Zero segments of the lengths `lens`, in a new file at `path`, mapped.
    pub fn mapped(path: &std::path::Path, lens: &[usize]) -> std::io::Result<Store> {
        let mut place = Vec::with_capacity(lens.len());
        let mut at = 0usize;
        for &l in lens {
            place.push((at, l));
            at += l;
        }
        let map = Mapping::create(path, at)?;
        Ok(Store { map: Some(map), place, held: lens.iter().map(|_| None).collect() })
    }

    pub fn len(&self) -> usize {
        self.place.len()
    }

    pub fn is_empty(&self) -> bool {
        self.place.is_empty()
    }

    /// The elements of all the segments at their places: what a mapped file holds.
    pub fn elements(&self) -> usize {
        self.place.iter().map(|&(_, l)| l).sum()
    }

    #[inline(always)]
    pub fn seg(&self, s: usize) -> &[Gl] {
        match &self.held[s] {
            Some(v) => v,
            None => {
                let (at, l) = self.place[s];
                &self.map.as_ref().expect("a segment held or mapped, not an engine's alone").as_slice()[at..at + l]
            }
        }
    }

    pub fn seg_mut(&mut self, s: usize) -> &mut [Gl] {
        let (at, l) = self.place[s];
        let base = self.map.as_ref().map(|m| m.ptr);
        match &mut self.held[s] {
            Some(v) => v,
            // SAFETY: the place lies inside the mapping, and the slice borrows `self` mutably.
            None => unsafe { core::slice::from_raw_parts_mut(base.expect("a mapped segment").add(at), l) },
        }
    }

    /// How many segments are held in memory.
    pub fn held(&self) -> usize {
        self.held.iter().filter(|h| h.is_some()).count()
    }

    /// Puts `v` as segment `s`: into its place in the file if it is mapped and `v` has the place's length,
    /// else held.
    pub fn put(&mut self, s: usize, v: Vec<Gl>) {
        if self.map.is_some() && self.held[s].is_none() && v.len() == self.place[s].1 {
            self.seg_mut(s).copy_from_slice(&v);
        } else {
            self.held[s] = Some(v);
        }
    }

    /// Every segment, mutable at once.
    pub fn all_mut(&mut self) -> Vec<&mut [Gl]> {
        let base = self.map.as_ref().map(|m| m.ptr);
        self.held
            .iter_mut()
            .zip(&self.place)
            .map(|(h, &(at, l))| match h {
                Some(v) => &mut v[..],
                // SAFETY: the places of a mapped store do not overlap and lie inside the mapping, and the
                // slices borrow `self` mutably, so no other access to them is made while they live.
                None => unsafe { core::slice::from_raw_parts_mut(base.expect("a mapped segment").add(at), l) },
            })
            .collect()
    }

    /// Whether its segments are in a file.
    pub fn is_mapped(&self) -> bool {
        self.map.is_some()
    }

    /// Writes the file's changed pages to it and gives its pages back ([`Flush`]); nothing for a store held in
    /// memory.
    pub fn release(&self) {
        if let Some(m) = &self.map {
            m.release();
        }
    }

    /// Gives back the pages that hold parts of segments, each (segment, first entry, entries), once they are
    /// read ([`Flush`]): a pass over a mapped store's columns reads more than the machine holds, and the pages
    /// it read would stay until the kernel made room, which it makes by compressing, and swapping out, other
    /// memory (milestone M19). The parts' pages are merged into runs, one `msync` a run. Nothing for a store
    /// held in memory or a segment held.
    pub fn give_back(&self, parts: impl Iterator<Item = (usize, usize, usize)>) {
        let Some(m) = &self.map else { return };
        // SAFETY: sysconf reads a constant of the system.
        let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) } as usize;
        let mut runs: Vec<(usize, usize)> =
            parts.filter(|&(s, _, n)| n > 0 && self.held[s].is_none()).map(|(s, from, n)| m.pages(self.place[s].0 + from, n, page)).collect();
        runs.sort_unstable();
        let mut merged: Vec<(usize, usize)> = Vec::with_capacity(runs.len());
        for (a, b) in runs {
            match merged.last_mut() {
                Some(last) if a <= last.1 => last.1 = last.1.max(b),
                _ => merged.push((a, b)),
            }
        }
        for r in merged {
            m.range(r).run();
        }
    }

    /// The file's range, to release it while its segments are borrowed ([`Flush`]).
    pub fn flusher(&self) -> Flush {
        self.map.as_ref().map_or(Flush::none(), |m| m.flush())
    }

    /// The vector of the segments laid out by `lay`, held (for a small one: the tests, the tamper cases).
    pub fn laid(&self, lay: &Layout<usize>) -> Laid {
        let mut vec = vec![Gl::ZERO; 1usize << lay.n];
        let mut off = vec![usize::MAX; self.len()];
        let mut logs = vec![0u32; self.len()];
        for &(s, log, o) in &lay.segs {
            let src = self.seg(s);
            assert_eq!(src.len(), 1usize << log, "segment {s} has its length");
            vec[o..o + src.len()].copy_from_slice(src);
            off[s] = o;
            logs[s] = log;
        }
        Laid { vec, off, logs }
    }
}

/// `R`'s values made from the weights file when they are read, never laid out (milestone M30): an array's entry
/// at its index, and a segment of `R`.
pub trait FromFile: Sync {
    /// Array `c` at index `i`, a place inside its boxes.
    fn value(&self, c: usize, i: usize) -> Gl;
    /// Segment `s`, as it would be laid out.
    fn segment(&self, s: usize) -> Vec<Gl>;
    /// Entries `from..from + out.len()` of segment `s`, made on the calling thread (milestone M43): those of
    /// [`FromFile::segment`], with no vector of the whole segment.
    fn segment_part(&self, s: usize, from: usize, out: &mut [Gl]) {
        out.copy_from_slice(&self.segment(s)[from..from + out.len()]);
    }
}

/// Reads columns, the request's or `R`'s: each segment's values and each column's places.
pub struct Reader<'a> {
    pub segs: Vec<&'a [Gl]>,
    pub locs: &'a [Locator],
    /// `R`'s values from the mapped weights file where they are not laid out (milestone M30): `segs` is then empty.
    pub file: Option<&'a dyn FromFile>,
}

impl<'a> Reader<'a> {
    /// From segments held one by one.
    pub fn of(segs: &'a [Vec<Gl>], locs: &'a [Locator]) -> Reader<'a> {
        Reader { segs: segs.iter().map(|v| &v[..]).collect(), locs, file: None }
    }
    /// From a vector laid out.
    pub fn laid(laid: &'a Laid, locs: &'a [Locator]) -> Reader<'a> {
        Reader { segs: (0..laid.off.len()).map(|s| laid.seg(s)).collect(), locs, file: None }
    }
    /// From a store's segments. One that is not there ([`Store::absent`]) is empty here: a read of a place of it, or
    /// of the whole, panics.
    pub fn store(store: &'a Store, locs: &'a [Locator]) -> Reader<'a> {
        Reader { segs: (0..store.len()).map(|s| if store.is_here(s) { store.seg(s) } else { &[] }).collect(), locs, file: None }
    }
    /// From the weights file, `R`'s values made when they are read (milestone M30).
    pub fn file(file: &'a dyn FromFile, locs: &'a [Locator]) -> Reader<'a> {
        Reader { segs: Vec::new(), locs, file: Some(file) }
    }
    /// Column `c` at place `i`.
    #[inline(always)]
    pub fn get(&self, c: usize, i: usize) -> Gl {
        match self.locs[c].find(i) {
            Some((s, at)) => match self.file {
                None => self.segs[s][at],
                Some(f) => f.value(c, i),
            },
            None => Gl::ZERO,
        }
    }
    /// Segment `s`, laid out: not of a reader of the weights file ([`Reader::seg_values`]).
    #[inline(always)]
    pub fn seg(&self, s: usize) -> &'a [Gl] {
        assert!(self.file.is_none(), "a segment of R read from the weights file is made, not borrowed");
        assert!(!self.segs[s].is_empty(), "segment {s} is an engine's alone");
        self.segs[s]
    }
    /// Segment `s`: borrowed where it is laid out, made from the weights file where not.
    pub fn seg_values(&self, s: usize) -> std::borrow::Cow<'a, [Gl]> {
        match self.file {
            None => std::borrow::Cow::Borrowed(self.seg(s)),
            Some(f) => std::borrow::Cow::Owned(f.segment(s)),
        }
    }
    /// Entries `from..from + out.len()` of segment `s`, those of [`Reader::seg_values`], made on the calling thread
    /// where they are read from the weights file (milestone M43, [`FromFile::segment_part`]).
    pub fn seg_part(&self, s: usize, from: usize, out: &mut [Gl]) {
        match self.file {
            None => out.copy_from_slice(&self.seg(s)[from..from + out.len()]),
            Some(f) => f.segment_part(s, from, out),
        }
    }
    /// Whether `R`'s values are read from the weights file, not laid out.
    pub fn from_file(&self) -> bool {
        self.file.is_some()
    }
}

/// The places of a column that a map reads: for each value `y` of the map's domain variables (`lo..hi`, in
/// order), the place with the map's fixed bits; and the offsets of the variables summed over.
pub fn map_places(map: &[At]) -> (u32, u32, Vec<usize>, Vec<usize>) {
    let vs: Vec<(usize, u32)> = map.iter().enumerate().filter_map(|(i, a)| if let At::V(k) = *a { Some((i, k)) } else { None }).collect();
    let lo = vs.first().map_or(0, |v| v.1);
    let hi = vs.last().map_or(0, |v| v.1 + 1);
    assert_eq!((hi - lo) as usize, vs.len(), "an input over neighbouring variables");
    let fixed: usize = map.iter().enumerate().map(|(i, a)| if *a == At::Bit(true) { 1 << i } else { 0 }).sum();
    let base: Vec<usize> = (0..1usize << vs.len())
        .map(|y| vs.iter().fold(fixed, |acc, &(i, k)| acc | ((y >> (k - lo)) & 1) << i))
        .collect();
    let halves: Vec<usize> = map.iter().enumerate().filter(|(_, a)| **a == At::Half).map(|(i, _)| i).collect();
    let sums: Vec<usize> = (0..1usize << halves.len()).map(|h| halves.iter().enumerate().fold(0, |acc, (p, &i)| acc | ((h >> p) & 1) << i)).collect();
    (lo, hi, base, sums)
}

/// A column's values through a map, over the map's domain variables `lo..hi`: `(lo, hi, values)`.
pub fn input(r: &Reader, c: usize, map: &[At]) -> (u32, u32, Vec<Gl>) {
    let (lo, hi, base, sums) = map_places(map);
    let f = |y: usize| -> Gl {
        let b = base[y];
        sums.iter().fold(Gl::ZERO, |acc, &h| acc.add(r.get(c, b | h)))
    };
    let vals: Vec<Gl> = if base.len() * sums.len() >= PAR { (0..base.len()).into_par_iter().map(f).collect() } else { (0..base.len()).map(f).collect() };
    (lo, hi, vals)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value(s: usize, i: usize) -> Gl {
        Gl::from_u64((s as u64) * 1_000_003 + i as u64)
    }

    #[test]
    fn zeros_are_the_vector_of_zero_elements_and_can_be_written_and_grown() {
        for l in [0usize, 1, 5, 4096, (1 << 16) + 3] {
            let mut v = zeros(l);
            assert_eq!(v, vec![Gl::ZERO; l]);
            v.push(Gl::from_u64(7));
            assert_eq!((v.len(), v[l]), (l + 1, Gl::from_u64(7)));
            v[l / 2] = Gl::from_u64(9);
            assert_eq!(v[l / 2], Gl::from_u64(9));
        }
    }

    #[test]
    fn values_whose_pages_go_back_are_read_again_from_the_file() {
        // Segments of lengths that fill no page, written; their pages given back in parts that share pages, first
        // before the file is written back and then after, and read again (milestone M19).
        let lens = [3usize, 5000, 1, 70000, 2048];
        let path = std::env::temp_dir().join(format!("tensor-model-prove-store-{}", std::process::id()));
        let mut st = Store::mapped(&path, &lens).expect("a mapped store");
        assert!(st.is_mapped() && !path.exists(), "the file is removed once mapped");
        for (s, &l) in lens.iter().enumerate() {
            st.put(s, (0..l).map(|i| value(s, i)).collect());
        }
        let parts = [(1, 7, 100), (3, 0, 70000), (0, 0, 3), (3, 5, 9), (4, 2047, 1), (2, 0, 1), (1, 4999, 1)];
        st.give_back(parts.into_iter());
        st.release();
        st.give_back(parts.into_iter());
        for (s, &l) in lens.iter().enumerate() {
            assert_eq!(st.seg(s).len(), l);
            assert!(st.seg(s).iter().enumerate().all(|(i, &x)| x == value(s, i)), "segment {s}");
        }
        assert_eq!(st.held(), 0);
        // A store held in memory gives nothing back, and keeps its values.
        let mut mem = Store::memory(&lens);
        mem.put(3, (0..70000).map(|i| value(3, i)).collect());
        mem.give_back(parts.into_iter());
        assert!(mem.seg(3).iter().enumerate().all(|(i, &x)| x == value(3, i)));
    }
}
