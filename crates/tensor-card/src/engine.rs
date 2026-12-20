//! The whole request's prover's passes made of a table's functions (milestone M20): the commitment, a lookup
//! argument's leaves and tree, a domain's zero-check, the batching and the openings, each writing into the
//! transcript what crates/tensor/model-prove's own pass writes ([`tensor_model_prove::engine::Cpu`]). With the
//! host's table ([`crate::host`]) they run on the host, and the tests hold the proof they make to the CPU prover's,
//! word for word; with the card's ([`crate::card`]) the vectors are in the card's memory and the work is the card's.
//!
//! What stays on the host: the transcript, every value it takes (a round's sums, a challenge, a root), the tables'
//! sides, the trees of Poseidon2 over the rows' digests and over the folded codewords, the products' sumchecks,
//! the public values and the indicators of the domains' boxes, and the witness's cells. What the card holds: the
//! committed vectors' columns from their commitment to their opening, as 4-byte words where every element of a
//! column is a 32-bit integer; a lookup argument's tree; a domain's inputs during its zero-check.
//!
//! Since milestone M22 the engine has two ways to lay a domain's inputs out ([`Lay`]). `Host` is milestone M20's:
//! the host reads each input from the committed cells through its map (`dense_of`) and copies it to the card.
//! `Card` reads them on the card, from the cells it holds ([`Cells`]: the request's segments from the witness on,
//! then its columns; `R`'s segments), with the table's `gather_in`; takes the values of a column's boxes at a
//! point there too ([`Engine::box_values`]); and counts the uses of the tables' rows for the witness
//! ([`Counter`]). Both give the CPU prover's proof word for word (tests/engine.rs). No security claim.
use core::ffi::c_void;
use core::ptr::null;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

use rayon::prelude::*;

use tensor_full::small;
use tensor_full::terms::{eval, MAX_COMPS};
use tensor_model::circuit::{At, Circuit, Col as Column, Leaf, Opd, Product, Publics, Reads, Ref, Src, TABLES};
use tensor_model::kinds::Kind;
use tensor_model::verify::tag_of;
use tensor_model::draw::challenge;
use tensor_model_prove::commit::{by_column, ensure, grind, round, tree_of_states, tree_of_states_many, Columns, Com, SegClaims};
use tensor_model_prove::engine::{ArgIn, Engine, Which, ZeroIn};
use tensor_model_prove::product::{bind, box_values, prove_bound, prove_product, slot_bits};
use tensor_model_prove::prover::{collect, dense_of, indicator, side_rows, Counts, Tables};
use intgpt2_model::Model as IntModel;
use tensor_model::gpt2::Model;
use tensor_model::rotary::Model as RModel;
use tensor_model_prove::rotary::RW;
use tensor_model_prove::store::{elements, zeros, Locator, Reader, Store};
use tensor_model_prove::widths::{classes, misfit, Class, Classes};
use tensor_model_prove::witness::{host_segments, owners, Counter, Made, RData, Statement};
use tensor_model_prove::zero::{Data, Input};
use tensor_prove::merkle::{pair_tree, pair_tree_many, Many, Tree};
use tensor_prove::poly::mle;
use tensor_prove::prover::Ctx;
use tensor_verify::field::{root_of_unity, Gl, Gl2, G};
use tensor_verify::sponge::{Digest, Perm16};
use tensor_verify::sumcheck::interpolate;
use tensor_verify::tables::{eq, eq_bits};
use tensor_verify::verifier::Claim;

use crate::profile;
use crate::trees::{checked, host_tree, Folded, Read, PIECE};
use crate::lwitness::{LBlocks, LTables};
use crate::witness::{Blocks, Layer, Maker};
use crate::{card_kind, CBind, CBox, CCClaim, CCTab, CCUnit, CChunk, CCounts, CGather, CLIn, CPerm, CRun, CSeg, CZIn, Table, MAX_BOX_RUNS, MAX_MAP_RUNS};

/// The most inputs of a domain, and leaves of an index, that `include/card/passes.cuh` holds.
const MAX_IN: usize = 96;
const MAX_LEAVES: usize = 64;

/// The bytes the engine's buffers hold now, and the most they held at once since [`bufs_reset`] (milestone M32):
/// the buffers of this file only, not the table's own (a card's encoder and its scratch memory). They count, and
/// change nothing the passes compute.
static HELD: AtomicU64 = AtomicU64::new(0);
static HIGH: AtomicU64 = AtomicU64::new(0);
/// The high mark under each scope of `profile::SCOPES` (milestone M38): the census's phases, measured.
#[allow(clippy::declare_interior_mutable_const)]
const NONE: AtomicU64 = AtomicU64::new(0);
static SCOPE_HIGH: [AtomicU64; profile::SCOPES.len()] = [NONE; profile::SCOPES.len()];

/// The most bytes the engine's buffers held at once since [`bufs_reset`].
pub fn bufs_peak() -> u64 {
    HIGH.load(Relaxed)
}

/// Starts [`bufs_peak`] again from what the buffers hold now, and the high marks by scope from nothing.
pub fn bufs_reset() {
    HIGH.store(HELD.load(Relaxed), Relaxed);
    for s in &SCOPE_HIGH {
        s.store(0, Relaxed);
    }
}

/// The most bytes the engine's buffers held at once since [`bufs_reset`] while each scope of `profile::SCOPES` was
/// the one set (milestone M38).
pub fn bufs_by_scope() -> Vec<(&'static str, u64)> {
    profile::SCOPES.iter().zip(&SCOPE_HIGH).map(|(&n, h)| (n, h.load(Relaxed))).collect()
}

/// A buffer in a table's memory, freed when dropped; its length in words of 8 bytes.
pub struct Buf {
    t: &'static Table,
    p: *mut c_void,
    words: usize,
}

impl Buf {
    pub fn new(t: &'static Table, words: usize) -> Buf {
        // SAFETY: the table's allocator; checked for null.
        let p = unsafe { (t.alloc)(8 * words.max(1) as u64) };
        assert!(!p.is_null(), "the table's memory: {} bytes", 8 * words);
        let bytes = 8 * words.max(1) as u64;
        let now = HELD.fetch_add(bytes, Relaxed) + bytes;
        HIGH.fetch_max(now, Relaxed);
        SCOPE_HIGH[profile::scope_now()].fetch_max(now, Relaxed);
        Buf { t, p, words }
    }

    /// `n` entries of the extension, each `v`.
    pub fn ext(t: &'static Table, n: usize, v: Gl2) -> Buf {
        let mut b = Buf::new(t, 2 * n);
        // SAFETY: the buffer holds 2n words.
        unsafe { (t.fill2)(b.wm(), n as u64, v.0[0], v.0[1]) };
        b
    }

    /// The words `w`.
    pub fn of(t: &'static Table, w: &[u64]) -> Buf {
        let b = Buf::new(t, w.len());
        // SAFETY: the buffer holds w.len() words.
        unsafe { (t.put)(b.p, w.as_ptr() as *const c_void, 8 * w.len() as u64) };
        b
    }

    /// The entries of `v`, side by side: integers, or structures of them (milestone M36).
    pub(crate) fn of_slice<T: Copy>(t: &'static Table, v: &[T]) -> Buf {
        let bytes = core::mem::size_of_val(v);
        let b = Buf::new(t, bytes.div_ceil(8));
        // SAFETY: the buffer holds the bytes of `v`.
        unsafe { (t.put)(b.p, v.as_ptr() as *const c_void, bytes as u64) };
        b
    }

    /// The first `n` words of 4 bytes.
    pub(crate) fn get_slice<T: Word4>(&self, n: usize) -> Vec<T> {
        assert!(n.div_ceil(2) <= self.words, "inside the buffer");
        let mut v = vec![T::default(); n];
        // SAFETY: the buffer and `v` hold n words of 4 bytes.
        unsafe { (self.t.get)(v.as_mut_ptr() as *mut c_void, self.p, 4 * n as u64) };
        v
    }

    /// The first `n` bytes.
    pub(crate) fn get_bytes(&self, n: usize) -> Vec<u8> {
        assert!(n.div_ceil(8) <= self.words, "inside the buffer");
        let mut v = vec![0u8; n];
        // SAFETY: the buffer and `v` hold n bytes.
        unsafe { (self.t.get)(v.as_mut_ptr() as *mut c_void, self.p, n as u64) };
        v
    }

    pub fn w(&self) -> *const u64 {
        self.p as *const u64
    }

    pub fn wm(&mut self) -> *mut u64 {
        self.p as *mut u64
    }

    /// `n` words from word `from`.
    pub fn get(&self, from: usize, n: usize) -> Vec<u64> {
        assert!(from + n <= self.words, "inside the buffer");
        let mut v = vec![0u64; n];
        // SAFETY: the range lies inside the buffer, `v` holds n words.
        unsafe { (self.t.get)(v.as_mut_ptr() as *mut c_void, self.w().add(from) as *const c_void, 8 * n as u64) };
        v
    }

    /// Digests from word `from` on, as many as `out` holds.
    pub(crate) fn copy_to(&self, from: usize, out: &mut [Digest]) {
        assert!(from + 4 * out.len() <= self.words, "inside the buffer");
        // SAFETY: the range lies inside the buffer, `out` holds 32 bytes a digest.
        unsafe { (self.t.get)(out.as_mut_ptr() as *mut c_void, self.w().add(from) as *const c_void, 32 * out.len() as u64) };
    }

    /// Entry `k` of the extension.
    pub fn at(&self, k: usize) -> Gl2 {
        let w = self.get(2 * k, 2);
        Gl2([w[0], w[1]])
    }

    /// The first `n` entries of the extension.
    pub fn exts(&self, n: usize) -> Vec<Gl2> {
        self.get(0, 2 * n).chunks_exact(2).map(|c| Gl2([c[0], c[1]])).collect()
    }
}

impl Drop for Buf {
    fn drop(&mut self) {
        // SAFETY: allocated by the same table, freed once.
        unsafe { (self.t.free)(self.p) };
        HELD.fetch_sub(8 * self.words.max(1) as u64, Relaxed);
    }
}

/// A word of 4 bytes of any value.
pub(crate) trait Word4: Copy + Default {}
impl Word4 for u32 {}
impl Word4 for i32 {}

/// The words of elements of the base field (`Gl` is a `u64` below g, `repr(transparent)`).
fn words(v: &[Gl]) -> &[u64] {
    // SAFETY: `Gl` is `repr(transparent)` over `u64`.
    unsafe { core::slice::from_raw_parts(v.as_ptr() as *const u64, v.len()) }
}

/// `x` as the table's `pack` writes it at the class `int8` (`include/card/passes.cuh`, `class_fits` and `class_put`):
/// an integer from -128 to 127, as its byte; none for any other value (milestone M43).
#[inline(always)]
pub fn i8_of(x: u64) -> Option<u8> {
    if x < 1 << 7 {
        Some(x as u8)
    } else if x >= G - (1 << 7) {
        Some(-((G - x) as i64) as i8 as u8)
    } else {
        None
    }
}

/// Entries `from..from + out.len()` of `R`'s segment `s` packed at the class `int8` into `out` on the host (milestone
/// M43), as the table's `pack` packs them: a value of the class as its byte ([`i8_of`]), any other as zero, counted.
/// Pieces of 2^15 entries on every thread, each made from the weights file on its thread where `R`'s values are read
/// from it ([`Reader::seg_part`]), never a vector of the whole segment. Returns the values outside the class and the
/// first of them (its entry in the segment, its value).
pub fn pack_i8(wr: &Reader, s: usize, from: usize, out: &mut [u8]) -> (u64, Option<(usize, u64)>) {
    const PART: usize = 1 << 15;
    let pack = |v: &[Gl], o: &mut [u8], at: usize| -> (u64, Option<(usize, u64)>) {
        let (mut bad, mut first) = (0u64, None);
        for (j, (x, b)) in v.iter().zip(o.iter_mut()).enumerate() {
            match i8_of(x.0) {
                Some(y) => *b = y,
                None => {
                    *b = 0;
                    bad += 1;
                    if first.is_none() {
                        first = Some((at + j, x.0));
                    }
                }
            }
        }
        (bad, first)
    };
    let file = wr.from_file();
    out.par_chunks_mut(PART)
        .enumerate()
        .map_init(
            || if file { vec![Gl::ZERO; PART] } else { Vec::new() },
            |buf, (k, o)| {
                let at = from + k * PART;
                if file {
                    let v = &mut buf[..o.len()];
                    wr.seg_part(s, at, v);
                    pack(v, o, at)
                } else {
                    pack(&wr.seg(s)[at..at + o.len()], o, at)
                }
            },
        )
        .reduce(
            || (0, None),
            |a, b| {
                let first = match (a.1, b.1) {
                    (Some(x), Some(y)) => Some(if x.0 <= y.0 { x } else { y }),
                    (x, y) => x.or(y),
                };
                (a.0 + b.0, first)
            },
        )
}

/// Elements of the extension as two words each.
fn flat(v: &[Gl2]) -> Vec<u64> {
    v.iter().flat_map(|x| x.0).collect()
}

/// A claimed column's units of the claims' tables of a batching at `j` (milestone M41; [`CardEngine::claim_tables`],
/// include/card/batching.cuh): a claim on a segment of at least 2^j entries is a unit; the claims on shorter segments
/// share a unit a block of 2^j entries; in the order of `segs`, a block where its first claim is. A unit's sums are cut
/// into 2^q tiles of at most 2^`tile_log(j)` entries; eq at its coordinates j and above is made as two tables, over
/// its first k / 2 coordinates and over the others.
pub struct ColumnUnits {
    pub units: Vec<CCUnit>,
    pub claims: Vec<CCClaim>,
    pub coords: Vec<u64>,
    /// Each tile's unit, in the column's own count.
    pub tiles: Vec<u32>,
    /// The entries of the extension of every unit's two tables.
    pub tab_len: usize,
}

impl ColumnUnits {
    /// The most entries of a tile at `j`: 2^16, and 2^8 values of z for each of 2^j entries of a table when that is more.
    pub fn tile_log(j: u32) -> u32 {
        (j + 8).max(16)
    }

    /// The units of a column's claims at `j`.
    pub fn count(segs: &[SegClaims], j: u32) -> usize {
        let long: usize = segs.iter().filter(|((_, log), _)| *log >= j).map(|(_, list)| list.len()).sum();
        let blocks: BTreeSet<usize> = segs.iter().filter(|((_, log), _)| *log < j).map(|((off, _), _)| off >> j).collect();
        long + blocks.len()
    }

    /// The units of the claims `segs` of the column that starts at entry `first` of the vector, the first of them unit
    /// `u0` of the batching.
    pub fn new(segs: &[SegClaims], first: usize, j: u32, u0: usize) -> ColumnUnits {
        let tile_log = Self::tile_log(j);
        let mut units: Vec<CCUnit> = Vec::new();
        let mut of_unit: Vec<Vec<CCClaim>> = Vec::new();
        let mut coords: Vec<u64> = Vec::new();
        let mut blocks: BTreeMap<usize, usize> = BTreeMap::new();
        let unit = |units: &mut Vec<CCUnit>, of_unit: &mut Vec<Vec<CCClaim>>, off: usize, log: u32, coord: usize| {
            let k = log - j;
            let q = log.saturating_sub(tile_log).min(k);
            units.push(CCUnit { off: off as u64, at: (u0 + units.len()) as u64, k, m: k / 2, q, coord: coord as u32, ..Default::default() });
            of_unit.push(Vec::new());
            units.len() - 1
        };
        for ((off, log), list) in segs {
            let rel = off - first;
            if *log >= j {
                for (p, point) in list {
                    let k = unit(&mut units, &mut of_unit, rel, *log, coords.len() / 2);
                    coords.extend(flat(&point[j as usize..]));
                    of_unit[k].push(CCClaim { p: p.0, rel: 0, vars: j, coord: (coords.len() / 2) as u32, pad: 0 });
                    coords.extend(flat(&point[..j as usize]));
                }
            } else {
                let b = rel >> j;
                let k = match blocks.get(&b) {
                    Some(&k) => k,
                    None => {
                        let k = unit(&mut units, &mut of_unit, b << j, j, 0);
                        blocks.insert(b, k);
                        k
                    }
                };
                for (p, point) in list {
                    of_unit[k].push(CCClaim { p: p.0, rel: (rel & ((1usize << j) - 1)) as u32, vars: *log, coord: (coords.len() / 2) as u32, pad: 0 });
                    coords.extend(flat(point));
                }
            }
        }
        let (mut claims, mut tiles, mut tab_len) = (Vec::new(), Vec::new(), 0usize);
        for (k, (un, list)) in units.iter_mut().zip(of_unit).enumerate() {
            un.claim = claims.len() as u32;
            un.n_claims = list.len() as u32;
            claims.extend(list);
            un.tab = tab_len as u64;
            tab_len += (1usize << un.m) + (1usize << (un.k - un.m));
            un.tile = tiles.len() as u32;
            tiles.extend(core::iter::repeat(k as u32).take(1usize << un.q));
        }
        ColumnUnits { units, claims, coords, tiles, tab_len }
    }

    /// The descriptions as words, in one buffer: the units, the claims, the coordinates, the tiles (two to a word); and
    /// where each starts, in words.
    pub fn words(&self) -> (Vec<u64>, [usize; 4]) {
        const _: () = assert!(core::mem::size_of::<CCUnit>() == 56 && core::mem::size_of::<CCClaim>() == 32, "seven words and four");
        let mut w: Vec<u64> = Vec::with_capacity(7 * self.units.len() + 4 * self.claims.len() + self.coords.len() + self.tiles.len().div_ceil(2));
        let at0 = w.len();
        for u in &self.units {
            w.extend([u.off, u.tab, u.at, u.k as u64 | (u.m as u64) << 32, u.tile as u64 | (u.q as u64) << 32, u.claim as u64 | (u.n_claims as u64) << 32]);
            w.push(u.coord as u64 | (u.pad as u64) << 32);
        }
        let at1 = w.len();
        for c in &self.claims {
            w.extend([c.p[0], c.p[1], c.rel as u64 | (c.vars as u64) << 32, c.coord as u64 | (c.pad as u64) << 32]);
        }
        let at2 = w.len();
        w.extend_from_slice(&self.coords);
        let at3 = w.len();
        w.extend(self.tiles.chunks(2).map(|p| p[0] as u64 | (p.get(1).copied().unwrap_or(0) as u64) << 32));
        (w, [at0, at1, at2, at3])
    }
}

fn sums(w: &[u64]) -> Vec<Gl2> {
    w.chunks_exact(2).map(|c| Gl2([c[0], c[1]])).collect()
}

fn add3(a: [Gl2; 3], b: &[Gl2]) -> [Gl2; 3] {
    core::array::from_fn(|x| a[x].add(b[x]))
}

/// The bytes of an entry of a vector of the class of code `es` (`Class::code`, include/card/api.h).
fn width(es: u32) -> usize {
    Class::of_code(es).expect("a class's code").bytes()
}

/// Entry `i` of the bytes of a vector of the class of code `es`, 1 to 3, as an element (include/card/passes.cuh,
/// `cell`).
fn decoded(es: u32, raw: &[u8], i: usize) -> Gl {
    match es {
        3 => Gl::from_i64(i16::from_le_bytes([raw[2 * i], raw[2 * i + 1]]) as i64),
        2 => Gl(u16::from_le_bytes([raw[2 * i], raw[2 * i + 1]]) as u64),
        1 => Gl::from_i64(raw[i] as i8 as i64),
        _ => unreachable!("a class of fewer than 4 bytes"),
    }
}

/// A committed column, or a segment, in the table's memory: its words and their class's code, which is their size
/// in bytes but for 3 (`Class::code`): 4 or 8 by value until milestone M38, any class's since.
pub struct Col {
    buf: Buf,
    es: u32,
}

impl Col {
    /// Signed words of 4 bytes, each an element as it is.
    pub(crate) fn of_words4(buf: Buf) -> Col {
        Col { buf, es: 4 }
    }

    /// Elements as words of 8 bytes.
    pub(crate) fn of_words8(buf: Buf) -> Col {
        Col { buf, es: 8 }
    }

    /// The vector `wide` of `len` words of 8 bytes, as signed words of 4 bytes when every element is a 32-bit
    /// integer.
    pub(crate) fn narrowed(t: &'static Table, wide: Buf, len: usize) -> Col {
        let narrow = Buf::new(t, len.div_ceil(2));
        // SAFETY: `narrow` holds `len` words of 4 bytes.
        let ok = unsafe { (t.narrow)(narrow.p as *mut u32, wide.w(), len as u64) };
        if ok == 1 {
            Col { buf: narrow, es: 4 }
        } else {
            Col { buf: wide, es: 8 }
        }
    }

    /// The `len` elements of `wide` at `class` (milestone M38, `tensor_model_prove::widths`): packed by the table's
    /// `pack`, which checks every value against the class; `wide` itself at `Class::W64`. If a value is outside the
    /// class, `wide` back with their number: nothing is cut short.
    pub(crate) fn packed(t: &'static Table, wide: Buf, len: usize, class: Class) -> Result<Col, (Buf, u64)> {
        if class == Class::W64 {
            return Ok(Col { buf: wide, es: 8 });
        }
        let narrow = Buf::new(t, (len * class.bytes()).div_ceil(8));
        // SAFETY: `wide` holds `len` words, `narrow` `len` entries of the class.
        let bad = unsafe { (t.pack)(narrow.p, wide.w(), class.code(), len as u64) };
        if bad == 0 {
            Ok(Col { buf: narrow, es: class.code() })
        } else {
            Err((wide, bad))
        }
    }

    /// Its class's code (`Class::code`).
    pub fn code(&self) -> u32 {
        self.es
    }

    /// Its first `len` elements on the host.
    pub fn values(&self, len: usize) -> Vec<Gl> {
        match self.es {
            8 => self.buf.get(0, len).into_iter().map(Gl).collect(),
            4 => elements(&self.buf.get_slice::<i32>(len)),
            es => {
                let raw = self.buf.get_bytes(len * width(es));
                (0..len).map(|i| decoded(es, &raw, i)).collect()
            }
        }
    }
}

/// A domain's input during its zero-check: its variables, its vector in the base field until its first fold and in
/// the extension after, and its value once every variable is bound.
struct ZIn {
    lo: u32,
    hi: u32,
    base: Option<Buf>,
    ext: Option<Buf>,
    value: Option<Gl2>,
}

impl ZIn {
    fn of(t: &'static Table, i: &Input) -> ZIn {
        let (base, ext, value) = match &i.data {
            Data::Base(v) if i.hi == i.lo => (None, None, Some(Gl2::from_base(v[0]))),
            Data::Ext(v) if i.hi == i.lo => (None, None, Some(v[0])),
            Data::Base(v) => (Some(Buf::of(t, words(v))), None, None),
            Data::Ext(v) => (None, Some(Buf::of(t, &flat(v))), None),
        };
        ZIn { lo: i.lo, hi: i.hi, base, ext, value }
    }

    /// From an input laid out in the table's memory.
    fn dev(i: DevIn) -> ZIn {
        if i.hi == i.lo {
            let v = Gl2([i.buf.get(0, 1)[0], 0]);
            ZIn { lo: i.lo, hi: i.hi, base: None, ext: None, value: Some(v) }
        } else {
            ZIn { lo: i.lo, hi: i.hi, base: Some(i.buf), ext: None, value: None }
        }
    }

    /// Its mode at round `j` (zero.rs, `mode`).
    fn at(&self, j: u32) -> CZIn {
        let (base, ext) = (self.base.as_ref().map_or(null(), |b| b.w()), self.ext.as_ref().map_or(null(), |b| b.w()));
        if self.hi <= j {
            let v = self.value.expect("an input bound");
            CZIn { mode: 0, shift: 0, mask: 0, v0: v.0[0], v1: v.0[1], base: null(), ext: null() }
        } else if self.lo > j {
            CZIn { mode: 1, shift: self.lo - j - 1, mask: (1u64 << (self.hi - self.lo)) - 1, v0: 0, v1: 0, base, ext }
        } else {
            CZIn { mode: 2, shift: 0, mask: (1u64 << (self.hi - j)) - 1, v0: 0, v1: 0, base, ext }
        }
    }

    /// Binds its variable `j` to `r` (zero.rs, `Input::bind`).
    fn bind(&mut self, t: &'static Table, j: u32, r: Gl2) {
        let len = 1usize << (self.hi - j);
        let mut out = Buf::new(t, len);
        // SAFETY: the vector holds `len` entries, `out` len / 2 of the extension.
        unsafe {
            match (&self.base, &self.ext) {
                (Some(b), _) => (t.fold_base)(b.p, 8, len as u64, r.0.as_ptr(), out.wm()),
                (None, Some(e)) => (t.fold)(e.w(), len as u64, r.0.as_ptr(), out.wm()),
                _ => unreachable!("an input with variables has a vector"),
            }
        }
        if len == 2 {
            self.value = Some(out.at(0));
        }
        self.base = None;
        self.ext = Some(out);
    }
}

/// Who lays a domain's inputs out: the host, from the store, as milestone M20 did; or the card, from the cells
/// it holds (milestone M22).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lay {
    Host,
    Card,
}

/// A domain's input over its variables `lo..hi`, laid out in the table's memory: 2^(hi - lo) words of 8 bytes.
struct DevIn {
    lo: u32,
    hi: u32,
    buf: Buf,
}

/// The cells of a committed vector in the table's memory, for `gather_in`: pieces of `es` bytes an entry, and
/// each segment's place in them (`include/card/api.h`, `CardChunk` and `CardSeg`). Either a piece a segment (the
/// request's from the witness to its commitment, `R`'s), which this owns; or a piece a column of the commitment
/// (`CardEngine::held`), a segment at its place in the layout.
struct Cells {
    own: Vec<Col>,
    /// Each owned segment's entries.
    lens: Vec<usize>,
    chunk: Vec<(*const c_void, u32)>,
    seg: Vec<(u64, u32)>,
    h: u32,
    chunks: Buf,
    segs: Buf,
    /// The pieces held here that are not one a segment: `R`'s copy's columns and its side table (milestone M38).
    keep: Vec<Col>,
}

impl Cells {
    fn tables(t: &'static Table, chunk: &[(*const c_void, u32)], seg: &[(u64, u32)]) -> (Buf, Buf) {
        assert!(core::mem::size_of::<CChunk>() == 16 && core::mem::size_of::<CSeg>() == 16, "two words each");
        let cw: Vec<u64> = chunk.iter().flat_map(|&(p, es)| [p as u64, es as u64]).collect();
        let sw: Vec<u64> = seg.iter().flat_map(|&(off, first)| [off, first as u64]).collect();
        (Buf::of(t, &cw), Buf::of(t, &sw))
    }

    /// A piece a segment: each borrowed, or made one at a time and dropped once held (`R`'s values read from the
    /// weights file, milestone M32).
    fn of_segments<S: AsRef<[Gl]>>(t: &'static Table, segs: impl Iterator<Item = S>) -> Cells {
        let (own, lens): (Vec<Col>, Vec<usize>) = segs
            .map(|v| {
                let v = v.as_ref();
                (CardEngine::hold(t, v), v.len())
            })
            .unzip();
        Cells::of_owned(t, own, lens)
    }

    /// A piece a segment, already in the table's memory: segment `s` of `lens[s]` entries.
    fn of_owned(t: &'static Table, own: Vec<Col>, lens: Vec<usize>) -> Cells {
        let chunk: Vec<(*const c_void, u32)> = own.iter().map(|c| (c.buf.p as *const c_void, c.es)).collect();
        let seg: Vec<(u64, u32)> = (0..own.len()).map(|s| (0, s as u32)).collect();
        let (chunks, segs) = Cells::tables(t, &chunk, &seg);
        Cells { own, lens, chunk, seg, h: 63, chunks, segs, keep: Vec::new() }
    }

    /// Segment `s` held again, with its new values: at `class` where the engine holds values by form (milestone
    /// M38), an error if one is outside it.
    fn again(&mut self, t: &'static Table, s: usize, v: &[Gl], class: Option<Class>) -> Result<(), String> {
        assert!(!self.own.is_empty(), "the segments are this value's own");
        self.own[s] = match class {
            None => CardEngine::hold(t, v),
            Some(c) => CardEngine::hold_as(t, v, c)?,
        };
        self.lens[s] = v.len();
        self.chunk[s] = (self.own[s].buf.p as *const c_void, self.own[s].es);
        Ok(())
    }

    fn refresh(&mut self, t: &'static Table) {
        let (chunks, segs) = Cells::tables(t, &self.chunk, &self.seg);
        self.chunks = chunks;
        self.segs = segs;
    }

    /// A piece a column of `held`, 2^h entries each; `pieces(c)` column c's pieces of segments.
    fn of_columns<'a>(t: &'static Table, held: &[Col], h: u32, pieces: impl Fn(usize) -> &'a [(usize, usize, usize, usize)]) -> Cells {
        let chunk: Vec<(*const c_void, u32)> = held.iter().map(|c| (c.buf.p as *const c_void, c.es)).collect();
        let mut seg: Vec<(u64, u32)> = Vec::new();
        for c in 0..held.len() {
            for &(s, from, at, _) in pieces(c) {
                if seg.len() <= s {
                    seg.resize(s + 1, (0, u32::MAX));
                }
                if from == 0 {
                    seg[s] = (at as u64, c as u32);
                }
            }
        }
        assert!(seg.iter().all(|x| x.1 != u32::MAX), "every segment starts in a column");
        let (chunks, segs) = Cells::tables(t, &chunk, &seg);
        Cells { own: Vec::new(), lens: Vec::new(), chunk, seg, h, chunks, segs, keep: Vec::new() }
    }

    /// `R` as milestone M38 holds it: its copy's columns of 2^h bytes, then its side table's segments, each a piece;
    /// segment `s` at `seg[s]` (an `int8` array at its place in the copy, a side segment at the start of its piece).
    fn of_copy(t: &'static Table, keep: Vec<Col>, seg: Vec<(u64, u32)>, h: u32) -> Cells {
        let chunk: Vec<(*const c_void, u32)> = keep.iter().map(|c| (c.buf.p as *const c_void, c.es)).collect();
        let (chunks, segs) = Cells::tables(t, &chunk, &seg);
        Cells { own: Vec::new(), lens: Vec::new(), chunk, seg, h, chunks, segs, keep }
    }

    /// The pieces that hold entries `from..from + n` of segment `s`: each (address, bytes an entry, entries).
    fn parts(&self, s: usize, from: usize, n: usize) -> Vec<(*const c_void, u32, usize)> {
        let (off, first) = self.seg[s];
        let per = 1u64 << self.h;
        let mut out = Vec::new();
        let mut done = 0u64;
        while done < n as u64 {
            let g = off + from as u64 + done;
            let (p, es) = self.chunk[first as usize + (g >> self.h) as usize];
            let i = g & (per - 1);
            let take = (n as u64 - done).min(per - i);
            // SAFETY: entry `i` lies inside the piece.
            out.push((unsafe { (p as *const u8).add(i as usize * width(es)) } as *const c_void, es, take as usize));
            done += take;
        }
        out
    }
}

/// How `R` is laid out in the cells of [`Cells::of_copy`] (milestone M38): the height of its columns, their number,
/// each column's pieces (segment, its first entry in the column, the place in the column, entries), and whether each
/// segment is in the side table.
struct RCopy {
    h: u32,
    cols: usize,
    pieces: Vec<Vec<(usize, usize, usize, usize)>>,
    side: Vec<bool>,
    /// The bytes of the copy, its `int8` entries and the entries of the side table, for the record.
    copy_bytes: u64,
    copy_entries: u64,
    side_entries: u64,
    /// What the copy was made for (milestone M43): R's layout's segments and each segment's class.
    segs: Vec<(usize, u32, usize)>,
    classes: Vec<Class>,
    /// The seconds of its making (milestone M43): the `int8` values made from the weights and packed on the host,
    /// their bytes sent to the table's memory, and the side table, for the record.
    laps: [f64; 3],
}

/// `R`'s copy and side table, made once and handed from a request's engine to the next of a session (milestone M43,
/// [`CardEngine::keep_r`], [`CardEngine::give_r`], [`CardEngine::take_r`]). They are of the session's one weights
/// file; the engine given them checks that they were made for its statement's layout of `R` and classes, and makes
/// its own where not.
pub struct RHeld {
    r: RCopy,
    cells: Cells,
}

impl RHeld {
    /// Whether it was made for this circuit's layout of `R` and these classes of its segments.
    fn fits(&self, circ: &Circuit<Kind>, c: &Classes) -> bool {
        let lay = circ.weights_layout();
        (self.r.h, self.r.cols) == (lay.h, lay.cols) && self.r.segs == lay.segs && self.r.classes == c.r
    }

    /// The bytes it holds in the table's memory: the copy's columns, the side table's pieces and their tables of
    /// places.
    pub fn bytes(&self) -> u64 {
        let c = &self.cells;
        c.keep.iter().map(|k| 8 * k.buf.words.max(1) as u64).sum::<u64>() + 8 * (c.chunks.words.max(1) + c.segs.words.max(1)) as u64
    }

    /// The copy's bytes, its `int8` entries and its side table's entries ([`CardEngine::r_held`]).
    pub fn sizes(&self) -> (u64, u64, u64) {
        (self.r.copy_bytes, self.r.copy_entries, self.r.side_entries)
    }

    /// The seconds of its making: the `int8` values made and packed on the host, sent to the table's memory, and the
    /// side table.
    pub fn laps(&self) -> [f64; 3] {
        self.r.laps
    }
}

/// The buffers of the witness's count in the table's memory (`CCounts`).
struct CountBufs {
    range: Buf,
    gelu: Buf,
    small: Buf,
    exp: Buf,
    exc: Buf,
    n_exc: Buf,
    gelu_vals: Buf,
    exp_vals: Buf,
    small_rows: Buf,
}

/// The uses counted on the table and their exceptions, kept in its memory from domain to domain under the memory of
/// M38 and read back once ([`Counter::counted`]): a domain's are added once its count holds.
struct Totals {
    range: Buf,
    gelu: Buf,
    small: Buf,
    exp: Buf,
    exc: Buf,
    /// The exceptions held, and the room for them.
    n: usize,
    cap: usize,
}

impl Totals {
    fn new(t: &'static Table, counts: &Counts) -> Totals {
        let zeroed = |n: usize| {
            let mut b = Buf::new(t, n.max(1));
            // SAFETY: the buffer holds n words.
            unsafe { (t.zero)(b.wm(), n.max(1) as u64) };
            b
        };
        let cap = 1 << 16;
        Totals {
            range: zeroed(counts.range.len()),
            gelu: zeroed(counts.gelu.len()),
            small: zeroed(counts.small.len()),
            exp: zeroed(counts.exp.len()),
            exc: Buf::new(t, cap),
            n: 0,
            cap,
        }
    }

    /// `found` exceptions of a domain's count, after the others; the room doubles when they need more.
    fn push(&mut self, t: &'static Table, from: &Buf, found: usize) {
        if self.n + found > self.cap {
            let cap = (2 * self.cap).max(self.n + found);
            let more = Buf::new(t, cap);
            // SAFETY: n words held, cap words of room.
            unsafe { (t.copy)(more.p, self.exc.p, 8 * self.n as u64) };
            self.exc = more;
            self.cap = cap;
        }
        // SAFETY: the room holds n + found words; `from` holds found.
        unsafe { (t.copy)(self.exc.p.cast::<u8>().add(8 * self.n).cast(), from.p, 8 * found as u64) };
        self.n += found;
    }
}

/// The exceptions one domain's count holds in the table's memory; a domain with more is counted by the CPU.
const EXC_CAP: usize = 1 << 22;
/// A segment below this many entries is read by the host where the card would need a call each (a box's value).
const SMALL_SEG: usize = 1 << 12;

/// How the engine holds a request's values (milestone M38, [`CardEngine::memory`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Memory {
    /// Milestone M36's engine: a segment in words of 4 bytes where every value of it is a 32-bit integer, else 8.
    Off,
    /// Every value at its class by form (`tensor_model_prove::widths`), never by value, and every block of the
    /// request held at once.
    All,
    /// As [`Memory::All`], with `N` of the request's blocks in the table's memory at once (milestone M38's setting N):
    /// the first N - 1 for the whole proof, and one slot that takes each other block in turn, made again by the table's
    /// maker from the residual stream before it where a pass reads it. The embedding, the head, the exceptions and the
    /// counts, and every segment one part reads of another (each block's last residual's two cells) stay. A block not
    /// held is counted as it is first made. GPT-2's template and, since milestone M39, Llama 3's form of the rotated
    /// template, with the witness made by the table ([`CardEngine::witness_on_table`]); N of the blocks or more is
    /// [`Memory::All`].
    Blocks(usize),
}

/// What the engine keeps under the setting N ([`Memory::Blocks`]) to make a block again where a pass reads it.
struct Again {
    /// Blocks held for the whole proof, the first `n - 1`; each other takes the slot in turn.
    n: usize,
    /// Each segment's part (`owners`: 0 the embedding, 1 + l block l, the last the head; none the exceptions' and the
    /// counts'), each product's output's, each domain's.
    owner: Vec<Option<usize>>,
    y_owner: Vec<usize>,
    dom_part: Vec<Option<usize>>,
    /// The segments and outputs that stay from their first making to the end though their block goes: those another
    /// part's domain or product reads.
    kept: Vec<bool>,
    y_kept: Vec<bool>,
    /// The parts: the embedding, the blocks, the head.
    parts: usize,
    /// What the maker of blocks again reads besides a block's weights.
    remake: Remake,
    /// Each block that is made again: its weights and the residual stream before it, in the table's memory.
    layers: Vec<Option<Layer>>,
    streams: Vec<Option<Buf>>,
    /// The block in the slot now, by its part.
    slot: Option<usize>,
    /// Domains counted as their block was first made, and what those counts found wrong, for [`Counter::count`].
    early: Vec<bool>,
    problems: Vec<String>,
}

impl Again {
    /// Whether part `k` is a block that takes the slot.
    fn goes(&self, k: usize) -> bool {
        k >= self.n && k + 1 < self.owner_parts()
    }

    fn owner_parts(&self) -> usize {
        self.parts
    }

    /// Whether segment `s` is in the table's memory now.
    fn holds(&self, s: usize) -> bool {
        match self.owner[s] {
            None => true,
            Some(k) => self.kept[s] || !self.goes(k) || self.slot == Some(k),
        }
    }

    fn holds_y(&self, p: usize) -> bool {
        let k = self.y_owner[p];
        self.y_kept[p] || !self.goes(k) || self.slot == Some(k)
    }
}

/// What a maker of blocks again reads besides a block's weights (`Again`): GPT-2's statement made again from its sizes,
/// LayerNorm's epsilon and the tables of exp and GELU; or Llama 3's form's statement and its tables in the table's
/// memory (milestone M39).
enum Remake {
    Gpt2 { tm: Model, eps: i64, exp: Vec<i32>, gelu: Vec<i32> },
    Llama { tm: RModel, tabs: LTables },
}

/// Each domain's part: none the exceptions', 0 the embedding's, 1 + l block l's (`block_of`), the head's the rest.
fn dom_parts(doms: usize, exc: usize, emb: [usize; 2], block_of: impl Fn(usize) -> Option<usize>, parts: usize) -> Vec<Option<usize>> {
    (0..doms)
        .map(|d| {
            if d == exc {
                None
            } else if emb.contains(&d) {
                Some(0)
            } else if let Some(l) = block_of(d) {
                Some(1 + l)
            } else {
                Some(parts - 1)
            }
        })
        .collect()
}

/// The makings of each block under the setting N and the passes that asked for them, of the last request: for the
/// record.
#[derive(Clone, Debug, Default)]
pub struct Makings {
    /// Each block's makings, the first included.
    pub blocks: Vec<usize>,
    /// The makings again by the scope of `profile::SCOPES` that asked for them: the scope set when each was made,
    /// which another thread's prover changes (a run proves one request at a time; the tests of a process run at once).
    pub by_scope: [usize; profile::SCOPES.len()],
    /// The makings again while the engine counted a domain's uses for the witness: none, as a block that goes is
    /// counted as it is first made. The engine's own, whatever the other threads do.
    pub counting: usize,
}

/// The passes of [`Engine`] made of a table's functions.
pub struct CardEngine {
    pub t: &'static Table,
    pub lay: Lay,
    /// The request's columns and `R`'s, from their commitment (or first use) to their opening.
    held: [Vec<Col>; 2],
    /// The request's cells and `R`'s for the card's own reading of a domain's inputs (`Lay::Card`).
    cells: [Option<Cells>; 2],
    counts: Option<CountBufs>,
    /// The uses counted so far, under the memory of M38.
    totals: Option<Totals>,
    /// The time of the work the card's passes leave to the host, by name: for the record.
    pub host: Vec<(&'static str, Duration)>,
    /// The domains the CPU counted for the witness after the card's count found something that does not hold.
    pub recounted: usize,
    /// The permutation of the trees applied to many states in one call, if the host has it so (milestone M26):
    /// the trees are then made with it, the same trees digest for digest. It must be the permutation `P` of the
    /// calls: [`CardEngine::trees_with`].
    many: Option<Many>,
    /// The permutation of the trees for the table's own functions (milestone M36): the trees are then made in the
    /// table's memory, the same trees digest for digest, in pieces of at most 2^`piece` leaves
    /// ([`CardEngine::trees_on_table`]).
    perm: Option<CPerm>,
    piece: u32,
    /// Whether the engine makes GPT-2's witness (milestone M36, [`CardEngine::witness_on_table`]; since milestone M39 also
    /// that of Llama 3's form of the rotated template); whether it made the
    /// one it holds, whose cells the host's store then lacks; the products' outputs it made, from the witness to the
    /// batching; and why it gave a witness back to the CPU, if it did.
    blocks: bool,
    made: bool,
    ys: Vec<Col>,
    pub refused: Option<String>,
    /// How the engine holds the request's values (milestone M38); the classes of the statement's values where it
    /// holds them by form, from [`Counter::statement`] or the witness it makes; a value found outside its class,
    /// which the next count reports as a problem of the witness.
    memory: Memory,
    classes: Option<Classes>,
    misfit: Option<String>,
    /// `R`'s layout in its copy, once made (milestone M38, [`CardEngine::r_copy`]).
    r: Option<RCopy>,
    /// Milestone M43: a copy of `R` made by an engine before, for this one's first use of `R`; whether this engine
    /// keeps its copy at the end of R's opening, and the copy kept; the copies this engine made.
    given: Option<RHeld>,
    keep_r: bool,
    kept: Option<RHeld>,
    r_made: usize,
    /// What the setting N keeps to make a block again ([`Memory::Blocks`]), and the makings of the last request.
    again: Option<Again>,
    makings: Makings,
    /// Whether the engine lays a domain's inputs out to count its uses (the makings' `counting`).
    counting: bool,
}

/// The scopes of `profile::SCOPES`.
const S_WITNESS: usize = 0;
const S_COMMIT: usize = 1;
const S_LEAVES: usize = 2;
const S_ARGS: usize = 3;
const S_ZERO: usize = 4;
const S_BATCH: usize = 5;
const S_OPEN: usize = 6;
const S_PRODUCTS: usize = 7;

/// Bits that go from one index to another, each (bit of the first, bit of the second), as runs of neighbours
/// (`CRun`); None if they are more runs than the table's pass holds.
fn runs_of_bits(bits: &[(u32, u32)]) -> Option<Vec<CRun>> {
    let mut sorted = bits.to_vec();
    sorted.sort_unstable();
    let mut runs: Vec<CRun> = Vec::new();
    for (from, to) in sorted {
        match runs.last_mut() {
            Some(r) if r.from + r.len == from && r.to + r.len == to => r.len += 1,
            _ => runs.push(CRun { from, len: 1, to }),
        }
    }
    (runs.len() <= MAX_MAP_RUNS).then_some(runs)
}

/// A map's runs for `gather_in` (store.rs, `map_places`): the variables `lo..hi` it takes, the place's fixed bits,
/// the runs that put an index's bits at their places, and the bits summed over. None if it has more runs than
/// the table's pass holds.
fn map_runs(map: &[At]) -> Option<(u32, u32, u64, Vec<CRun>, Vec<u32>)> {
    let vs: Vec<(usize, u32)> = map.iter().enumerate().filter_map(|(i, a)| if let At::V(k) = *a { Some((i, k)) } else { None }).collect();
    let lo = vs.first().map_or(0, |v| v.1);
    let hi = vs.last().map_or(0, |v| v.1 + 1);
    assert_eq!((hi - lo) as usize, vs.len(), "an input over neighbouring variables");
    let fixed: u64 = map.iter().enumerate().map(|(i, a)| if *a == At::Bit(true) { 1u64 << i } else { 0 }).sum();
    let mut runs: Vec<CRun> = Vec::new();
    for &(i, k) in &vs {
        let (from, to) = (k - lo, i as u32);
        match runs.last_mut() {
            Some(r) if r.from + r.len == from && r.to + r.len == to => r.len += 1,
            _ => runs.push(CRun { from, len: 1, to }),
        }
    }
    let half: Vec<u32> = map.iter().enumerate().filter(|(_, a)| **a == At::Half).map(|(i, _)| i as u32).collect();
    if runs.len() > MAX_MAP_RUNS || half.len() > MAX_MAP_RUNS {
        return None;
    }
    Some((lo, hi, fixed, runs, half))
}

/// A column's boxes for `gather_in` (store.rs, `Locator::new`). None if a box has more runs than the pass holds.
pub(crate) fn boxes_of(col: &Column) -> Option<Vec<CBox>> {
    col.boxes
        .iter()
        .map(|b| {
            let (mut mask, mut val) = (0u64, 0u64);
            for &(k, bit) in &b.fixed {
                mask |= 1 << k;
                val |= (bit as u64) << k;
            }
            let mut runs: Vec<CRun> = Vec::new();
            for (p, &k) in b.vars.iter().enumerate() {
                match runs.last_mut() {
                    Some(r) if r.from + r.len == k => r.len += 1,
                    _ => runs.push(CRun { from: k, len: 1, to: p as u32 }),
                }
            }
            if runs.len() > MAX_BOX_RUNS {
                return None;
            }
            let mut out = CBox { mask, val, seg: b.seg as u32, n_runs: runs.len() as u32, runs: [CRun::default(); MAX_BOX_RUNS] };
            out.runs[..runs.len()].copy_from_slice(&runs);
            Some(out)
        })
        .collect()
}

impl CardEngine {
    /// The engine of milestone M20: the host lays the inputs out.
    pub fn new(t: &'static Table) -> Self {
        Self::with(t, Lay::Host)
    }

    pub fn with(t: &'static Table, lay: Lay) -> Self {
        let x = Gl2([1, 2]);
        // SAFETY: reads the 16 bytes of a `Gl2`, whose layout this checks: two words, c0 then c1.
        let w: [u64; 2] = unsafe { core::mem::transmute_copy(&x) };
        assert!(w == [1, 2] && core::mem::size_of::<Gl2>() == 16, "Gl2 is two words");
        CardEngine {
            t,
            lay,
            held: [Vec::new(), Vec::new()],
            cells: [None, None],
            counts: None,
            totals: None,
            host: Vec::new(),
            recounted: 0,
            many: None,
            perm: None,
            piece: PIECE,
            blocks: false,
            made: false,
            ys: Vec::new(),
            refused: None,
            memory: Memory::Off,
            classes: None,
            misfit: None,
            r: None,
            given: None,
            keep_r: false,
            kept: None,
            r_made: 0,
            again: None,
            makings: Makings::default(),
            counting: false,
        }
    }

    /// Holds the request's values as `m` says (milestone M38), where the engine also lays the domains' inputs out
    /// and is given the witness (`Lay::Card`, `prepare_with`). With [`Memory::All`] every segment of the cells and of
    /// `R` is held at its class by form (`tensor_model_prove::widths`), each value checked as it is packed: one
    /// outside its class stops the proof with an error that names its segment, its domain's kind and its column,
    /// and no value is cut short. The proof is the same word for word.
    pub fn memory(mut self, m: Memory) -> Self {
        assert!(m == Memory::Off || self.lay == Lay::Card, "the engine holds by form the cells it lays out");
        assert!(!matches!(m, Memory::Blocks(0)), "the setting N holds one block or more");
        self.memory = m;
        self
    }

    /// The makings of each block under the setting N, of the last request ([`Memory::Blocks`]).
    pub fn makings(&self) -> &Makings {
        &self.makings
    }

    /// Keeps `R`'s copy and side table at the end of R's opening (milestone M43), for [`CardEngine::take_r`], where
    /// the engine holds values by form ([`Memory::All`], [`Memory::Blocks`]). Under [`Memory::Off`] nothing changes.
    pub fn keep_r(mut self) -> Self {
        self.keep_r = true;
        self
    }

    /// `R`'s copy and side table kept by an engine before on the same weights file (milestone M43): used at this
    /// engine's first use of `R` if they were made for its statement's layout of `R` and classes; else dropped there,
    /// and the engine makes its own. The proof is the same word for word either way.
    pub fn give_r(mut self, r: Option<RHeld>) -> Self {
        self.given = r;
        self
    }

    /// `R`'s copy kept at the end of R's opening ([`CardEngine::keep_r`]), or the one given and not used.
    pub fn take_r(&mut self) -> Option<RHeld> {
        self.kept.take().or_else(|| self.given.take())
    }

    /// The copies of `R` this engine made (milestone M43): 1 where it made its own, 0 where it was given one that fits
    /// or read no `R` under the memory by form.
    pub fn r_made(&self) -> usize {
        self.r_made
    }

    /// The seconds of the making of `R`'s copy, if this engine made one ([`RHeld::laps`]).
    pub fn r_laps(&self) -> Option<[f64; 3]> {
        if self.r_made == 0 {
            return None;
        }
        self.r.as_ref().or(self.kept.as_ref().map(|k| &k.r)).map(|r| r.laps)
    }

    /// How the engine holds the request's values.
    pub fn memory_of(&self) -> Memory {
        self.memory
    }

    /// Makes the trees with `many`, which applies to every state of a slice the permutation that the engine's
    /// calls name as `P`. With another permutation the proof is not the CPU prover's, and the verifier refuses it.
    pub fn trees_with(mut self, many: Many) -> Self {
        self.many = Some(many);
        self
    }

    /// Makes the trees with the table's functions and the permutation `perm` (milestone M36), a piece of at most
    /// 2^`piece` leaves at a time. `many` is the host's permutation, the one the engine's calls name as `P`: the
    /// table's is held to it first, and this panics if they differ on a state.
    pub fn trees_on_table(mut self, perm: CPerm, many: Many, piece: u32) -> Self {
        checked(self.t, &perm, many);
        self.perm = Some(perm);
        self.piece = piece;
        self
    }

    /// Makes GPT-2's witness with the table's functions (milestone M36, [`Blocks`]), the parts one after another, where
    /// the engine also lays the domains' inputs out (`Lay::Card`). The cells stay in the table's memory, and the host
    /// gets those it reads (`host_segments`). The other models' witness stays the CPU's.
    pub fn witness_on_table(mut self) -> Self {
        assert!(self.lay == Lay::Card, "the engine reads the cells it makes");
        self.blocks = true;
        self
    }

    /// Whether the witness the engine holds is its own.
    pub fn made_witness(&self) -> bool {
        self.made
    }

    /// Every part of the witness of the statement `tm`, made by `maker` ([`Counter::parts`], [`Counter::rparts`]), its
    /// cells at the classes `form` by form if given; `owner` each segment's part. Under the setting N
    /// ([`Memory::Blocks`], what `again` keeps) each block that does not stay is counted as soon as it is made, then
    /// goes when the next one comes; its weights and the residual stream before it stay, to make it again.
    #[allow(clippy::too_many_arguments)]
    fn make_with<M: Statement>(&mut self, tm: &M, maker: &dyn Maker, form: Option<&Classes>, mut again: Option<Again>, owner: Vec<Option<usize>>,
                               tokens: &[u32], reply: &[u32], rd: &RData, tables: &Tables) -> Result<Made, String> {
        let t = self.t;
        let circ = tm.circuit();
        let lens: Vec<usize> = circ.segs.iter().map(|g| 1usize << g.log).collect();
        let ylens: Vec<usize> = circ.products.iter().map(|p| 1usize << circ.domains[p.dom].n).collect();
        // Milestone M38: the engine that binds the products' operands itself leaves them on the table.
        let here = host_segments(circ, SMALL_SEG, self.memory == Memory::Off);
        let (mut cells, mut own) = (Store::absent(&lens), (0..lens.len()).map(|_| None).collect::<Vec<Option<Col>>>());
        let mut ys: Vec<Option<Col>> = (0..ylens.len()).map(|_| None).collect();
        let parts = maker.parts();
        // The setting N: what stays and what goes is fixed before the first part; the cells' table is the engine's
        // from the start, each part's segments put in it as they come, so that a block is counted as it is made.
        if again.is_some() {
            self.classes = form.cloned();
            self.cells[Which::Request as usize] = Some(Cells::of_owned(t, lens.iter().map(|_| Self::gone(t)).collect(), lens.clone()));
            self.ys = ylens.iter().map(|_| Self::gone(t)).collect();
            self.made = true;
            self.makings = Makings { blocks: vec![0; tm.n_layer()], ..Makings::default() };
        }
        let locs: Vec<Locator> = circ.ccols.iter().map(Locator::new).collect();
        let (wr, pubs) = (rd.reader(), Publics { input: tokens, reply });
        let mut counts = Counts::new(tm.gelu_log(), tm.exp_log());
        let ystore = Store::absent(&ylens);
        let mut times = Vec::with_capacity(parts);
        let (mut x, mut logits) = (None, Vec::new());
        let mut copied = Duration::ZERO;
        for k in 0..parts {
            let t0 = Instant::now();
            let goes = again.as_ref().is_some_and(|a| a.goes(k));
            if goes {
                // The block before goes from the slot (its segments that stay stay).
                let a = again.as_mut().expect("the setting N");
                Self::leave(t, a, self.cells[Which::Request as usize].as_mut().expect("the cells' table"), &mut self.ys);
            }
            let part = match x.take() {
                None => {
                    let (part, next) = maker.embedding(tokens)?;
                    x = Some(next);
                    part
                }
                Some(stream) if k + 1 < parts => {
                    let w = maker.layer(k - 1);
                    let (part, next) = maker.block_with(k - 1, &w, &stream)?;
                    if goes {
                        let a = again.as_mut().expect("the setting N");
                        a.layers[k - 1] = Some(w);
                        a.streams[k - 1] = Some(stream);
                    }
                    x = Some(next);
                    part
                }
                Some(stream) => {
                    let (part, l) = maker.head(&stream, reply)?;
                    logits = l;
                    part
                }
            };
            let t1 = Instant::now();
            if let Some(a) = again.as_mut() {
                for (s, c) in part.cells {
                    if here[s] {
                        cells.put(s, c.values(lens[s]));
                    }
                    assert_eq!(a.owner[s], Some(k), "a segment written by its part");
                    Self::put(self.cells[Which::Request as usize].as_mut().expect("the cells' table"), s, c);
                }
                for (p, c) in part.ys {
                    if let Some(cl) = form {
                        assert_eq!(c.code(), cl.ys[p].code(), "{}: made at its class", cl.y_name(p));
                    }
                    assert_eq!(a.y_owner[p], k, "a product's output made by its part");
                    self.ys[p] = c;
                }
                self.cells[Which::Request as usize].as_mut().expect("the cells' table").refresh(t);
                if goes {
                    a.slot = Some(k);
                }
                if (1..parts - 1).contains(&k) {
                    self.makings.blocks[k - 1] += 1;
                }
            } else {
                for (s, c) in part.cells {
                    if here[s] {
                        cells.put(s, c.values(lens[s]));
                    }
                    assert!(own[s].replace(c).is_none(), "a segment written by two parts");
                }
                for (p, c) in part.ys {
                    if let Some(cl) = form {
                        assert_eq!(c.code(), cl.ys[p].code(), "{}: made at its class", cl.y_name(p));
                    }
                    assert!(ys[p].replace(c).is_none(), "a product's output made by two parts");
                }
            }
            copied += t1.elapsed();
            if goes {
                // The block's uses, counted now: its domains read its own segments and those that stay.
                self.again = again.take();
                let cr = Reader::store(&cells, &locs);
                let doms: Vec<usize> = (0..circ.domains.len()).filter(|&d| self.again.as_ref().is_some_and(|a| a.dom_part[d] == Some(k))).collect();
                for d in doms {
                    self.count(circ, d, &cr, &wr, &ystore, &pubs, tables, &mut counts);
                    self.again.as_mut().expect("the setting N").early[d] = true;
                }
                again = self.again.take();
            }
            times.push(t0.elapsed());
        }
        self.host.push(("witness: cells to the host", copied));
        // The segments of no part are the exceptions' and the counts': zero until `finish` writes them.
        if let Some(mut a) = again {
            let table = self.cells[Which::Request as usize].as_mut().expect("the cells' table");
            for s in (0..lens.len()).filter(|&s| owner[s].is_none()) {
                cells.put(s, zeros(lens[s]));
                let cl = form.expect("the classes by form");
                Self::put(table, s, Self::hold_as(t, cells.seg(s), cl.segs[s]).expect("zeros are of every class"));
            }
            table.refresh(t);
            a.problems.append(&mut counts.problems);
            self.again = Some(a);
            return Ok(Made { cells, ys: ystore, logits, times });
        }
        let own: Vec<Col> = own
            .into_iter()
            .enumerate()
            .map(|(s, c)| {
                assert_eq!(c.is_some(), owner[s].is_some(), "segment {s}: written by its part, and by no other");
                c.unwrap_or_else(|| {
                    cells.put(s, zeros(lens[s]));
                    match form {
                        None => Self::hold(t, cells.seg(s)),
                        Some(cl) => Self::hold_as(t, cells.seg(s), cl.segs[s]).expect("zeros are of every class"),
                    }
                })
            })
            .collect();
        self.classes = form.cloned();
        self.cells[Which::Request as usize] = Some(Cells::of_owned(t, own, lens));
        self.ys = ys.into_iter().map(|y| y.expect("every product's output is made")).collect();
        self.made = true;
        Ok(Made { cells, ys: Store::absent(&ylens), logits, times })
    }

    /// What the setting N with `n` blocks held keeps of the circuit `circ` ([`Again`]), whose segments' parts are `owner`
    /// and domains' `dom_part`, of `parts` parts: each product's output's part, and the segments and outputs read
    /// across parts, which stay; `remake` for the maker of blocks again.
    fn plan(circ: &Circuit<Kind>, owner: Vec<Option<usize>>, dom_part: Vec<Option<usize>>, n: usize, parts: usize, remake: Remake) -> Again {
        let y_owner: Vec<usize> = circ.products.iter().map(|p| dom_part[p.dom].expect("a product's output is of a part")).collect();
        let (mut kept, mut y_kept) = (vec![false; circ.segs.len()], vec![false; circ.products.len()]);
        let read = |c: usize, home: usize, kept: &mut Vec<bool>| {
            for b in &circ.ccols[c].boxes {
                if owner[b.seg].is_some_and(|o| o != home) {
                    kept[b.seg] = true;
                }
            }
        };
        for (d, dom) in circ.domains.iter().enumerate() {
            let Some(home) = dom_part[d] else { continue };
            for src in &dom.inputs {
                match src {
                    Src::C(c, _) => read(*c, home, &mut kept),
                    Src::Y(p) if y_owner[*p] != home => y_kept[*p] = true,
                    _ => {}
                }
            }
        }
        for (p, prod) in circ.products.iter().enumerate() {
            for o in [&prod.a, &prod.b] {
                if let Opd::Cols { parts: ps, .. } = o {
                    for &(r, _) in ps {
                        if let Ref::C(c) = r {
                            read(c, y_owner[p], &mut kept);
                        }
                    }
                }
            }
        }
        let l = parts - 2;
        Again {
            n,
            owner,
            y_owner,
            dom_part,
            kept,
            y_kept,
            parts,
            remake,
            layers: (0..l).map(|_| None).collect(),
            streams: (0..l).map(|_| None).collect(),
            slot: None,
            early: vec![false; circ.domains.len()],
            problems: Vec::new(),
        }
    }

    /// What a segment or an output not in the table's memory points at: one word, never read.
    fn gone(t: &'static Table) -> Col {
        Col { buf: Buf::new(t, 1), es: 8 }
    }

    /// Segment `s` of `cells`, a piece a segment, now `c` (the table of pieces is made again by `refresh`).
    fn put(cells: &mut Cells, s: usize, c: Col) {
        cells.chunk[s] = (c.buf.p as *const c_void, c.es);
        cells.own[s] = c;
    }

    /// The block in the slot goes: every segment and output of it but those that stay.
    fn leave(t: &'static Table, a: &mut Again, cells: &mut Cells, ys: &mut [Col]) {
        let Some(k) = a.slot.take() else { return };
        for s in (0..a.owner.len()).filter(|&s| a.owner[s] == Some(k) && !a.kept[s]) {
            Self::put(cells, s, Self::gone(t));
        }
        if !ys.is_empty() {
            for p in (0..a.y_owner.len()).filter(|&p| a.y_owner[p] == k && !a.y_kept[p]) {
                ys[p] = Self::gone(t);
            }
        }
    }

    /// Under the setting N: part `k` in the table's memory. A block that does not stay takes the slot, made again by
    /// the table's maker from the residual stream before it: the same cells as its first making (tests/witness.rs).
    fn visit(&mut self, k: usize) {
        let t = self.t;
        let Some(a) = self.again.as_mut() else { return };
        if !a.goes(k) || a.slot == Some(k) {
            return;
        }
        let Some(cells) = self.cells[Which::Request as usize].as_mut() else { return };
        Self::leave(t, a, cells, &mut self.ys);
        let a = self.again.as_ref().expect("the setting N");
        let l = k - 1;
        let w = a.layers[l].as_ref().expect("the weights of a block that goes");
        let x = a.streams[l].as_ref().expect("the stream before a block that goes");
        let form = self.classes.as_ref();
        let made = match &a.remake {
            Remake::Gpt2 { tm, eps, exp, gelu } => {
                let blocks = Blocks::again(t, tm, *eps, exp, gelu);
                let blocks = match form {
                    Some(c) => blocks.by_form(c),
                    None => blocks,
                };
                Maker::block_with(&blocks, l, w, x)
            }
            Remake::Llama { tm, tabs } => {
                let blocks = LBlocks::again(t, tm, tabs);
                let blocks = match form {
                    Some(c) => blocks.by_form(c),
                    None => blocks,
                };
                Maker::block_with(&blocks, l, w, x)
            }
        };
        let (part, _next) = made.unwrap_or_else(|why| panic!("block {l} made again: {why}"));
        let a = self.again.as_mut().expect("the setting N");
        let cells = self.cells[Which::Request as usize].as_mut().expect("the cells' table");
        for (s, c) in part.cells {
            if !a.kept[s] {
                Self::put(cells, s, c);
            }
        }
        if !self.ys.is_empty() {
            for (p, c) in part.ys {
                if !a.y_kept[p] {
                    self.ys[p] = c;
                }
            }
        }
        cells.refresh(t);
        a.slot = Some(k);
        self.makings.blocks[l] += 1;
        self.makings.by_scope[profile::scope_now()] += 1;
        self.makings.counting += usize::from(self.counting);
    }

    /// Under the setting N: the parts of the segments `segs` in the table's memory, one at most of them a block that
    /// goes.
    fn visit_segs(&mut self, segs: impl Iterator<Item = usize>) {
        let Some(a) = self.again.as_ref() else { return };
        let mut want: Option<usize> = None;
        for s in segs {
            if let Some(k) = a.owner[s].filter(|&k| !a.kept[s] && a.goes(k)) {
                assert!(want.is_none_or(|w| w == k), "a pass reads two blocks that go at once: blocks {} and {}", want.unwrap_or(0) - 1, k - 1);
                want = Some(k);
            }
        }
        if let Some(k) = want {
            self.visit(k);
        }
    }

    /// Under the setting N: every segment of `segs` is in the table's memory.
    fn held_now(&self, segs: impl Iterator<Item = usize>, what: &str) {
        if let Some(a) = self.again.as_ref() {
            for s in segs {
                assert!(a.holds(s), "{what}: segment {s} read where its block is not in the table's memory");
            }
        }
    }

    fn lap(&mut self, name: &'static str, from: Instant) {
        let d = from.elapsed();
        match self.host.iter_mut().find(|(n, _)| *n == name) {
            Some(e) => e.1 += d,
            None => self.host.push((name, d)),
        }
    }

    /// Column `c` of `which` read through `map`, on the card: its variables and its values. None where the card's
    /// pass does not hold the map or the column's boxes, or the cells are not held: the host then lays it out.
    fn gather(&self, which: Which, col: &Column, map: &[At]) -> Option<DevIn> {
        let t = self.t;
        let cells = self.cells[which as usize].as_ref()?;
        let (lo, hi, fixed, runs, half) = map_runs(map)?;
        let boxes = boxes_of(col)?;
        let mut g = CGather {
            fixed,
            n_runs: runs.len() as u32,
            n_half: half.len() as u32,
            n_boxes: boxes.len() as u32,
            h: cells.h,
            runs: [CRun::default(); MAX_MAP_RUNS],
            half: [0; MAX_MAP_RUNS],
            chunks: cells.chunks.p as *const CChunk,
            segs: cells.segs.p as *const CSeg,
        };
        g.runs[..runs.len()].copy_from_slice(&runs);
        g.half[..half.len()].copy_from_slice(&half);
        let n = 1usize << (hi - lo);
        let mut buf = Buf::new(t, n);
        // SAFETY: the tables and the pieces they name live in `cells`; `buf` holds n words.
        unsafe { (t.gather_in)(&g, boxes.as_ptr(), n as u64, buf.wm()) };
        Some(DevIn { lo, hi, buf })
    }

    /// `R`'s `segs` segments held, if they are not: laid out, or made from the weights file one at a time where
    /// `R`'s values are read from it (milestone M32), the same values.
    fn weights_cells(&mut self, circ: &Circuit<Kind>, wr: &Reader, segs: usize, name: &'static str) {
        if self.cells[Which::Weights as usize].is_none() {
            assert!(wr.file.is_some() || wr.segs.len() == segs, "R's segments are the circuit's");
            let t0 = Instant::now();
            let t = self.t;
            let fits = match (self.form(), self.given.as_ref()) {
                (Some(c), Some(g)) => g.fits(circ, c),
                _ => false,
            };
            let cells = match self.form() {
                None => Cells::of_segments(t, (0..segs).map(|s| wr.seg_values(s))),
                // Milestone M38: R's copy and side table, every value at its array's class in the weights file; since
                // milestone M43 the one an engine before made, where it was given one made for the same layout.
                Some(_) => {
                    let given = self.given.take();
                    let (r, cells) = match given {
                        Some(g) if fits => (g.r, g.cells),
                        other => {
                            // A copy for another layout goes before this one is made: never two at once.
                            drop(other);
                            self.r_made += 1;
                            self.r_copy(circ, wr)
                        }
                    };
                    self.r = Some(r);
                    cells
                }
            };
            self.cells[Which::Weights as usize] = Some(cells);
            self.lap(name, t0);
        }
    }

    /// `R` as milestone M38 holds it for the whole proof: its `int8` arrays in R's column order
    /// (`Circuit::weights_layout`), a byte an entry, with zeros where another array lies (the copy); its header and
    /// its 32-bit arrays, each a segment at its class (the side table). Each value is checked: one outside its class
    /// is an error that names the array. The cells read from them, and `R`'s columns are made of them
    /// ([`CardEngine::r_column`]). Since milestone M43 the `int8` values are made from the weights and packed on the
    /// host, a piece of a column at a time on every thread ([`pack_i8`], the table's `pack` written for the host), and
    /// sent a byte an entry; the side table's segments as before, a word an entry packed by the table. The bytes are
    /// those of the table's `pack` (tests/classes.rs), and a session makes them once ([`RHeld`]).
    fn r_copy(&self, circ: &Circuit<Kind>, wr: &Reader) -> (RCopy, Cells) {
        let t = self.t;
        let c = self.form().expect("R's copy holds each value at its class");
        let lay = circ.weights_layout();
        let (h, cols, n_segs) = (lay.h, lay.cols, circ.wsegs.len());
        let height = 1usize << h;
        // Each column's pieces, and each segment's (column, first entry, place, entries) (commit.rs, `Segments`).
        let mut pieces: Vec<Vec<(usize, usize, usize, usize)>> = vec![Vec::new(); cols];
        let mut by_seg: Vec<Vec<(usize, usize, usize, usize)>> = vec![Vec::new(); n_segs];
        for &(s, log, off) in &lay.segs {
            let len = 1usize << log;
            let mut from = 0;
            while from < len {
                let at = off + from;
                let (col, in_col) = (at >> h, at & (height - 1));
                let n = (len - from).min(height - in_col);
                pieces[col].push((s, from, in_col, n));
                by_seg[s].push((col, from, in_col, n));
                from += n;
            }
        }
        let mut keep: Vec<Col> = (0..cols)
            .map(|_| {
                let mut b = Buf::new(t, height.div_ceil(8));
                // SAFETY: the buffer holds 2^h bytes.
                unsafe { (t.zero)(b.wm(), height.div_ceil(8) as u64) };
                Col { buf: b, es: Class::I8.code() }
            })
            .collect();
        let mut seg: Vec<(u64, u32)> = vec![(0, 0); n_segs];
        let mut side = vec![false; n_segs];
        let (mut copy_entries, mut side_entries) = (0u64, 0u64);
        // The host's bytes of a piece, at most a column's, used again from piece to piece; the laps of the record.
        let mut bytes: Vec<u8> = Vec::new();
        let (mut packed, mut sent, mut sides) = (Duration::ZERO, Duration::ZERO, Duration::ZERO);
        for s in 0..n_segs {
            let class = c.r[s];
            if class == Class::I8 {
                for &(col, from, at, n) in &by_seg[s] {
                    let t0 = Instant::now();
                    if bytes.len() < n {
                        bytes.resize(n, 0);
                    }
                    let (bad, first) = pack_i8(wr, s, from, &mut bytes[..n]);
                    if bad != 0 {
                        let (i, x) = first.expect("a value outside the class");
                        panic!("{}: the value {x:#x} at {i} is outside the class {class:?}, and so are {} more", c.r_name(s), bad - 1);
                    }
                    let t1 = Instant::now();
                    packed += t1 - t0;
                    // SAFETY: the piece's `n` bytes, inside the column.
                    unsafe { (t.put)((keep[col].buf.p as *mut u8).add(at) as *mut c_void, bytes.as_ptr() as *const c_void, n as u64) };
                    sent += t1.elapsed();
                }
                let (col, _, at, _) = by_seg[s][0];
                seg[s] = (at as u64, col as u32);
                copy_entries += 1u64 << circ.wsegs[s].log;
            } else {
                let t0 = Instant::now();
                let v = wr.seg_values(s);
                assert!(v.len() <= height, "{}: a side segment within a column's height", c.r_name(s));
                let col = Self::hold_as(t, &v, class).unwrap_or_else(|why| panic!("{}: {why}", c.r_name(s)));
                seg[s] = (0, keep.len() as u32);
                keep.push(col);
                side[s] = true;
                side_entries += v.len() as u64;
                sides += t0.elapsed();
            }
        }
        let laps = [packed.as_secs_f64(), sent.as_secs_f64(), sides.as_secs_f64()];
        let r = RCopy { h, cols, pieces, side, copy_bytes: (cols * height) as u64, copy_entries, side_entries, segs: lay.segs.clone(), classes: c.r.clone(), laps };
        assert!(copy_entries <= r.copy_bytes, "the copy's entries within its columns");
        (r, Cells::of_copy(t, keep, seg, h))
    }

    /// Column `c` of `R` made from its copy and its side table, a word an entry (milestone M38).
    fn r_column(&self, c: usize) -> Buf {
        let t = self.t;
        let r = self.r.as_ref().expect("R's copy");
        let cells = self.cells[Which::Weights as usize].as_ref().expect("R's cells");
        let height = 1usize << r.h;
        let mut wide = Buf::new(t, height);
        let col = &cells.keep[c];
        // SAFETY: the copy's column holds 2^h entries, and so does `wide`; each side piece lies inside the column.
        unsafe {
            (t.widen)(wide.wm(), col.buf.p as *const c_void, col.es, height as u64);
            for &(s, from, at, n) in &r.pieces[c] {
                if r.side[s] {
                    let mut to = at;
                    for (q, es, take) in cells.parts(s, from, n) {
                        (t.widen)(wide.wm().add(to), q, es, take as u64);
                        to += take;
                    }
                }
            }
        }
        wide
    }

    /// `R` held as the first domain that reads it holds it: under the memory of milestone M38 its copy and side table
    /// ([`CardEngine::r_held`]); for the tests.
    pub fn hold_r(&mut self, circ: &Circuit<Kind>, wr: &Reader) {
        self.weights_cells(circ, wr, circ.wsegs.len(), "R to the card");
    }

    /// Product `prod`'s operands bound to the output's point `out` as [`Engine::product`] binds them under the memory
    /// of milestone M38; `tests/classes.rs` holds them to product.rs's `bind`.
    #[allow(clippy::too_many_arguments)]
    pub fn bound_operands(&mut self, circ: &Circuit<Kind>, prod: &Product, out: &[Gl2], cr: &Reader, wr: &Reader, pubs: &Publics)
        -> (Vec<Gl2>, Vec<Gl2>) {
        assert!(self.memory != Memory::Off, "the memory of M38");
        let (k, nb) = (prod.k, prod.nb());
        (self.bound(circ, &prod.a, k, nb, out, cr, wr, pubs), self.bound(circ, &prod.b, k, nb, out, cr, wr, pubs))
    }

    /// Column `c` of `which` made again from what the table holds (milestone M38): R's from its copy and side table
    /// ([`CardEngine::r_column`]), the request's from the pieces of its segments (commit.rs, `Segments::col`); 2^h
    /// words.
    fn column(&mut self, which: Which, src: &impl Columns, c: usize) -> Buf {
        if matches!(which, Which::Weights) {
            return self.r_column(c);
        }
        let t = self.t;
        let h = src.h();
        // The setting N (milestone M38): a column's segments are of one part (the request's layout, M37).
        let pieces = src.pieces(c).expect("a column's pieces");
        self.visit_segs(pieces.iter().map(|p| p.0));
        self.held_now(pieces.iter().map(|p| p.0), "a column");
        let cells = self.cells[which as usize].as_ref().expect("the segments held");
        let mut wide = Buf::new(t, 1usize << h);
        // SAFETY: the column's 2^h words; each piece lies inside it and inside its segment.
        unsafe {
            (t.zero)(wide.wm(), 1u64 << h);
            for &(s, from, at, len) in src.pieces(c).expect("a column's pieces") {
                let mut to = at;
                for (p, es, take) in cells.parts(s, from, len) {
                    (t.widen)(wide.wm().add(to), p, es, take as u64);
                    to += take;
                }
            }
        }
        wide
    }

    /// `g` plus the combination of R's columns with the coefficients `coeff` (commit.rs, `open`; milestone M38): one
    /// pass over R's int8 copy (`combine_int8`), then each piece of its side table at its place in its column.
    fn r_combined(&self, coeff: &[Gl2], g: &mut Buf) {
        let t = self.t;
        let r = self.r.as_ref().expect("R's copy");
        let cells = self.cells[Which::Weights as usize].as_ref().expect("R's cells");
        assert_eq!(coeff.len(), r.cols, "a coefficient a column of R");
        let ptrs: Vec<*const c_void> = (0..r.cols).map(|c| cells.keep[c].buf.p as *const c_void).collect();
        let ks = flat(coeff);
        // SAFETY: each copy's column and g hold 2^h entries; a coefficient a column.
        unsafe { (t.combine_int8)(g.wm(), ptrs.as_ptr(), r.cols as u32, 1u64 << r.h, ks.as_ptr()) };
        for (c, pieces) in r.pieces.iter().enumerate() {
            for &(s, from, at, n) in pieces.iter().filter(|p| r.side[p.0]) {
                let mut to = at;
                for (p, es, take) in cells.parts(s, from, n) {
                    // SAFETY: the piece lies inside its column, and so inside g.
                    unsafe { (t.axpy_base)(g.wm().add(2 * to), p, es, take as u64, coeff[c].0.as_ptr()) };
                    to += take;
                }
            }
        }
    }

    /// R's rows at the queries' indices j and j + 2^h (milestone M38; api.h, `eq_split` to `rows_side`), from its int8
    /// copy and side table, none of its columns made or encoded: at x = w^j, w of order 2^(h+1), a column's symbol is
    /// the sum of its entries times eq at (x, x^2, x^4, ...) (`encode`), so (1 - x) A_0 + x A_1, and at -x, which
    /// differs only in the first factor, (1 + x) A_0 - x A_1, A_t the sum over the entries whose bit 0 is t.
    fn r_rows(&self, indices: &[u32], h: u32) -> Vec<Vec<[Gl; 2]>> {
        let t = self.t;
        let r = self.r.as_ref().expect("R's copy");
        let cells = self.cells[Which::Weights as usize].as_ref().expect("R's cells");
        assert!(h >= 1 && h == r.h, "R's columns, of 2^h entries, h at least 1");
        let (nq, cols) = (indices.len(), r.cols);
        let lo = (h - 1).min(16);
        let w = root_of_unity(h + 1);
        let xs: Vec<u64> = indices.iter().map(|&j| w.pow(u64::from(j)).0).collect();
        let mut elo = Buf::new(t, nq << lo);
        let mut ehi = Buf::new(t, nq << (h - 1 - lo));
        let mut planes = Buf::new(t, nq << lo);
        let mut sums = Buf::new(t, 2 * cols * nq);
        let ptrs: Vec<*const c_void> = (0..cols).map(|c| cells.keep[c].buf.p as *const c_void).collect();
        // SAFETY: elo and the planes hold 2^lo entries a query (eight bytes each), ehi 2^(h-1-lo), the sums two a
        // column and query; the copy's columns 2^h bytes.
        unsafe {
            (t.zero)(sums.wm(), (2 * cols * nq) as u64);
            (t.eq_split)(xs.as_ptr(), nq as u32, h, lo, elo.wm(), ehi.wm());
            (t.planes)(elo.w(), (nq << lo) as u64, lo, planes.wm() as *mut c_void);
            (t.rows_int8)(ptrs.as_ptr(), cols as u32, h, lo, nq as u32, planes.w() as *const c_void, ehi.w(), sums.wm());
        }
        drop(planes);
        for (c, pieces) in r.pieces.iter().enumerate() {
            for &(s, from, at, n) in pieces.iter().filter(|p| r.side[p.0]) {
                let mut to = at;
                for (p, es, take) in cells.parts(s, from, n) {
                    // SAFETY: the piece lies inside its column; the tables and the sums as above.
                    unsafe { (t.rows_side)(p, es, to as u64, take as u64, c as u32, h, lo, nq as u32, elo.w(), ehi.w(), sums.wm()) };
                    to += take;
                }
            }
        }
        drop((elo, ehi));
        let got = sums.get(0, 2 * cols * nq);
        (0..nq)
            .map(|q| {
                let x = Gl(xs[q]);
                (0..cols)
                    .map(|c| {
                        let (a0, a1) = (Gl(got[2 * (c * nq + q)]), Gl(got[2 * (c * nq + q) + 1]));
                        [Gl::ONE.sub(x).mul(a0).add(x.mul(a1)), Gl::ONE.add(x).mul(a0).sub(x.mul(a1))]
                    })
                    .collect()
            })
            .collect()
    }

    /// `R`'s copy and side table, once made (milestone M38): the copy's bytes, its `int8` entries, and the side
    /// table's entries.
    pub fn r_held(&self) -> Option<(u64, u64, u64)> {
        self.r.as_ref().or(self.kept.as_ref().map(|k| &k.r)).map(|r| (r.copy_bytes, r.copy_entries, r.side_entries))
    }

    /// The bytes of each column of `R`'s copy, read back from the table's memory, with the copy's layout: each
    /// column's pieces (segment, its first entry, its place in the column, entries) and whether each segment is in the
    /// side table (milestone M43); for the tests.
    pub fn r_copy_bytes(&self) -> Option<(Vec<Vec<u8>>, Vec<Vec<(usize, usize, usize, usize)>>, Vec<bool>)> {
        let (r, cells) = match (&self.r, &self.cells[Which::Weights as usize], &self.kept) {
            (Some(r), Some(c), _) => (r, c),
            (_, _, Some(k)) => (&k.r, &k.cells),
            _ => return None,
        };
        let cols = (0..r.cols).map(|c| cells.keep[c].buf.get_bytes(1usize << r.h)).collect();
        Some((cols, r.pieces.clone(), r.side.clone()))
    }

    /// Domain `d`'s inputs that `need` names and its indicator, in the table's memory (prover.rs, `dense_of` and
    /// `indicator`). With `Lay::Card` the committed columns are read on the card; the products' outputs, the
    /// public values and the indicator are the host's, copied. `names` the laps: the host's work, then its copies.
    #[allow(clippy::too_many_arguments)]
    fn lay_out(&mut self, circ: &Circuit<Kind>, d: usize, cr: &Reader, wr: &Reader, y: &Store, pubs: &Publics, need: &[bool], names: [&'static str; 2])
        -> (Vec<DevIn>, Option<DevIn>, Duration) {
        let t = self.t;
        let dom = &circ.domains[d];
        let card = self.lay == Lay::Card;
        // The setting N (milestone M38): the domain's block in the table's memory, made again if it went.
        if let Some(k) = self.again.as_ref().and_then(|a| a.dom_part[d]) {
            self.visit(k);
            let segs = dom.inputs.iter().zip(need).filter(|(_, &nd)| nd).flat_map(|(s, _)| match s {
                Src::C(c, _) => circ.ccols[*c].boxes.iter().map(|b| b.seg).collect::<Vec<usize>>(),
                _ => Vec::new(),
            });
            self.held_now(segs, &dom.name);
            if let Some(a) = self.again.as_ref() {
                for (s, _) in dom.inputs.iter().zip(need).filter(|(_, &nd)| nd) {
                    if let Src::Y(p) = s {
                        assert!(self.ys.is_empty() || a.holds_y(*p), "{}: product {p}'s output read where its block is not in the table's memory", dom.name);
                    }
                }
            }
        }
        if card && dom.inputs.iter().zip(need).any(|(s, &nd)| nd && matches!(s, Src::W(..))) {
            self.weights_cells(circ, wr, circ.wsegs.len(), names[1]);
        }
        // What the card reads itself; the rest is the host's.
        let mut got: Vec<Option<DevIn>> = dom
            .inputs
            .iter()
            .zip(need)
            .map(|(s, &nd)| match s {
                Src::C(c, map) if card && nd => self.gather(Which::Request, &circ.ccols[*c], map),
                Src::W(c, map) if card && nd => self.gather(Which::Weights, &circ.wcols[*c], map),
                Src::Y(p) if nd && !self.ys.is_empty() => {
                    let (c, n) = (&self.ys[*p], 1usize << dom.n);
                    let mut buf = Buf::new(t, n);
                    // SAFETY: the output has an entry an index of its domain.
                    unsafe { (t.widen)(buf.wm(), c.buf.p, c.es, n as u64) };
                    Some(DevIn { lo: 0, hi: dom.n, buf })
                }
                _ => None,
            })
            .collect();
        let rest: Vec<bool> = got.iter().zip(need).map(|(g, &nd)| nd && g.is_none()).collect();
        let t0 = Instant::now();
        let inputs = dense_of(circ, d, cr, wr, y, pubs, &rest);
        let ins = indicator(dom, pubs);
        let laid = t0.elapsed();
        self.lap(names[0], t0);
        let t0 = Instant::now();
        let out: Vec<DevIn> = inputs
            .iter()
            .zip(got.iter_mut())
            .map(|(i, g)| match g.take() {
                Some(dev) => dev,
                None => DevIn { lo: i.lo, hi: i.hi, buf: Buf::of(t, words(&i.data)) },
            })
            .collect();
        let ind = ins.as_ref().map(|i| DevIn { lo: i.lo, hi: i.hi, buf: Buf::of(t, words(&i.data)) });
        self.lap(names[1], t0);
        (out, ind, laid)
    }

    /// The multilinear extension of segment `s` of `cells`, 2^|point| entries, at `point`: the sum of its entries
    /// times the table of the equality polynomial there.
    fn segment_at(&self, cells: &Cells, s: usize, point: &[Gl2]) -> Gl2 {
        let t = self.t;
        let n = 1usize << point.len();
        let mut eqt = Buf::new(t, 2 * n);
        let pf = flat(point);
        // SAFETY: |point| coordinates, 2^|point| entries.
        unsafe { (t.eq_table)(pf.as_ptr(), point.len() as u32, eqt.wm()) };
        let mut acc = Gl2::ZERO;
        let mut done = 0usize;
        for (p, es, take) in cells.parts(s, 0, n) {
            assert!(take >= 2 && take.is_power_of_two(), "a piece of a segment of 2 entries or more");
            let mut sw = [0u64; 6];
            // SAFETY: the piece holds `take` entries, and so does the table from entry `done`.
            unsafe { (t.product_round_base)(p, es, eqt.w().add(2 * done), (take / 2) as u64, sw.as_mut_ptr()) };
            let sm = sums(&sw);
            acc = acc.add(sm[0]).add(sm[1]);
            done += take;
        }
        acc
    }

    /// The values of the live boxes `boxes` of `col` at the column's point `x` (product.rs, `box_values`): of a
    /// segment the table holds on the table, of a small one on the host.
    fn values_of_boxes(&self, which: Which, col: &Column, boxes: &[usize], x: &[Gl2], rd: &Reader) -> Vec<Gl2> {
        let Some(cells) = self.cells[which as usize].as_ref().filter(|_| self.lay == Lay::Card) else {
            return box_values(col, boxes, x, rd);
        };
        if matches!(which, Which::Request) {
            self.held_now(boxes.iter().map(|&b| col.boxes[b].seg), "a box's value");
        }
        boxes
            .iter()
            .map(|&b| {
                let s = col.boxes[b].seg;
                let point = col.box_point(b, x);
                if 1usize << point.len() < SMALL_SEG {
                    mle(&rd.seg_values(s), &point)
                } else {
                    self.segment_at(cells, s, &point)
                }
            })
            .collect()
    }

    /// Operand `o` of a product bound to the output's point `out` on its output slots (product.rs, `bind`), on the
    /// table (milestone M38): each part's column read from the cells the table holds, the request's at their classes
    /// and R's from its copy and side table, weighed by the equality table of the output's point; a public operand
    /// is the host's, which reads no cell.
    #[allow(clippy::too_many_arguments)]
    fn bound(&mut self, circ: &Circuit<Kind>, o: &Opd, k: u32, nb: u32, out: &[Gl2], cr: &Reader, wr: &Reader, pubs: &Publics) -> Vec<Gl2> {
        let Opd::Cols { parts, offset, .. } = o else {
            return bind(circ, o, k, nb, out, cr, wr, pubs);
        };
        let t = self.t;
        let bits = slot_bits(o.slots(), k);
        let n = 1usize << (k + nb);
        let point: Vec<Gl2> = bits.out_vars.iter().map(|&v| out[v as usize]).collect();
        let n_o = point.len() as u32;
        let mut eqo = Buf::new(t, 2usize << n_o);
        let pf = flat(&point);
        // SAFETY: |point| coordinates, 2^|point| entries of the extension.
        unsafe { (t.eq_table)(pf.as_ptr(), n_o, eqo.wm()) };
        let xruns = runs_of_bits(&bits.xs).expect("the summed and shared variables' runs within the pass's");
        let oruns = runs_of_bits(&bits.os).expect("the output slots' runs within the pass's");
        let mut acc = Buf::ext(t, n, Gl2::from_base(Gl::from_i64(*offset)));
        // The setting N (milestone M38): the operand's block in the table's memory, made again if it went.
        let segs: Vec<usize> = parts.iter().filter(|(r, _)| matches!(r, Ref::C(_))).flat_map(|&(r, _)| circ.col(r).boxes.iter().map(|b| b.seg)).collect();
        self.visit_segs(segs.iter().copied());
        self.held_now(segs.into_iter(), "a product's operand");
        if parts.iter().any(|(r, _)| matches!(r, Ref::W(_))) {
            self.weights_cells(circ, wr, circ.wsegs.len(), "R to the card");
        }
        for &(r, c) in parts {
            let which = if matches!(r, Ref::C(_)) { Which::Request } else { Which::Weights };
            let cells = self.cells[which as usize].as_ref().expect("the cells of a product's operand on the table");
            let boxes = boxes_of(circ.col(r)).expect("a column's boxes within the pass's");
            let mut g = CGather {
                fixed: bits.fixed,
                n_runs: xruns.len() as u32,
                n_half: 0,
                n_boxes: boxes.len() as u32,
                h: cells.h,
                runs: [CRun::default(); MAX_MAP_RUNS],
                half: [0; MAX_MAP_RUNS],
                chunks: cells.chunks.p as *const CChunk,
                segs: cells.segs.p as *const CSeg,
            };
            g.runs[..xruns.len()].copy_from_slice(&xruns);
            let mut bd = CBind { g, n_oruns: oruns.len() as u32, n_o, oruns: [CRun::default(); MAX_MAP_RUNS], eq: eqo.w(), coeff: Gl::from_i64(c).0 };
            bd.oruns[..oruns.len()].copy_from_slice(&oruns);
            // SAFETY: the tables and the pieces they name live in `cells`; `eqo` holds 2^n_o entries, `acc` n.
            unsafe { (t.bind)(&bd, boxes.as_ptr(), n as u64, acc.wm()) };
        }
        acc.exts(n)
    }

    /// A column in the table's memory: as signed words of 4 bytes when every element is a 32-bit integer.
    fn hold(t: &'static Table, col: &[Gl]) -> Col {
        Col::narrowed(t, Buf::of(t, words(col)), col.len())
    }

    /// A column in the table's memory at `class` (milestone M38), every value checked as it is packed: the first
    /// value outside the class, and how many are, otherwise.
    fn hold_as(t: &'static Table, col: &[Gl], class: Class) -> Result<Col, String> {
        Col::packed(t, Buf::of(t, words(col)), col.len(), class).map_err(|(_, bad)| {
            let (i, x) = misfit(class, col).expect("a value outside the class");
            format!("the value {x:#x} at {i} is outside the class {class:?}, and so are {} more: the proof stops", bad - 1)
        })
    }

    /// The classes of the statement's values where the engine holds them by form (milestone M38).
    fn form(&self) -> Option<&Classes> {
        match self.memory {
            Memory::Off => None,
            Memory::All | Memory::Blocks(_) => Some(self.classes.as_ref().expect("an engine that holds values by form is given the statement first (`Counter::statement`)")),
        }
    }

    /// The columns of `src` held, if they are not: `R`'s, whose commitment is made once for every request.
    fn held_of(&mut self, which: Which, src: &impl Columns) {
        let k = which as usize;
        if self.held[k].is_empty() {
            let t0 = Instant::now();
            let t = self.t;
            self.held[k] = match (which, self.memory) {
                // Milestone M38: R's columns made of its copy and its side table.
                (Which::Weights, Memory::All) => {
                    let r = self.r.as_ref().expect("R's copy is made at the first domain that reads R");
                    assert!(r.h == src.h() && r.cols == src.cols(), "R's copy has R's layout");
                    (0..src.cols()).map(|c| Col::narrowed(t, self.r_column(c), 1usize << r.h)).collect()
                }
                _ => (0..src.cols()).map(|c| Self::hold(t, &src.col(c))).collect(),
            };
            self.lap("columns to the card", t0);
        }
        assert_eq!(self.held[k].len(), src.cols(), "the columns held are the vector's");
    }

    /// Column `c` of `which` folded on its lowest variables with `r` (commit.rs, `folded`), r not empty.
    fn folded(&self, which: Which, c: usize, h: u32, r: &[Gl2]) -> Buf {
        let col = &self.held[which as usize][c];
        self.folded_from(col.buf.p, col.es, h, r)
    }

    /// A column of 2^h entries of code `es` at `p` folded on its lowest variables with `r`, r not empty.
    fn folded_from(&self, p: *const c_void, es: u32, h: u32, r: &[Gl2]) -> Buf {
        let t = self.t;
        let mut len = 1usize << h;
        let mut v = Buf::new(t, len);
        // SAFETY: the column holds 2^h entries; `v` 2^(h-1) of the extension.
        unsafe { (t.fold_base)(p, es, len as u64, r[0].0.as_ptr(), v.wm()) };
        len /= 2;
        for x in &r[1..] {
            let mut next = Buf::new(t, len);
            // SAFETY: `v` holds `len` entries, `next` len / 2.
            unsafe { (t.fold)(v.w(), len as u64, x.0.as_ptr(), next.wm()) };
            v = next;
            len /= 2;
        }
        v
    }

    /// The weights of the claims on column `c` folded on their lowest `j` variables with `r` (commit.rs,
    /// `weights`): 2^(h - j) entries.
    fn weights(&self, segs: &[SegClaims], c: usize, h: u32, j: u32, r: &[Gl2]) -> Buf {
        let t = self.t;
        let mut w = Buf::ext(t, 1usize << (h - j), Gl2::ZERO);
        for ((off, log), list) in segs {
            let rel = off - (c << h);
            if *log >= j {
                let at = rel >> j;
                for (p, point) in list {
                    let scale = p.mul(eq(&point[..j as usize], r));
                    let rest = flat(&point[j as usize..]);
                    // SAFETY: the claim's 2^(log - j) entries lie inside the column's weights (commit.rs, `batch`).
                    unsafe { (t.add_eq)(w.wm().add(2 * at), rest.as_ptr(), log - j, scale.0.as_ptr()) };
                }
            } else {
                let mut bitf = Gl2::ONE;
                for b in *log..j {
                    let rb = r[b as usize];
                    bitf = bitf.mul(if (rel >> b) & 1 == 1 { rb } else { Gl2::ONE.sub(rb) });
                }
                let sum = list.iter().fold(Gl2::ZERO, |acc, (p, point)| acc.add(p.mul(eq(point, &r[..*log as usize]))));
                let x = sum.mul(bitf);
                // SAFETY: entry rel >> j lies inside the weights.
                unsafe { (t.add_at)(w.wm(), (rel >> j) as u64, x.0.as_ptr()) };
            }
        }
        w
    }

    /// Pass 1 of the batching (milestone M38; commit.rs, `batch`): its first `j` rounds read only each claim's table
    /// of 2^j entries and its weights there, side by side, a unit after another. A claim on a segment of at least 2^j
    /// entries: the segment folded on its variables j and above by eq at the point's coordinates there, and eq at its
    /// first j coordinates times its power of lambda. The claims on shorter segments: each aligned block of 2^j entries
    /// of a column that holds one, and their weights in it. A round's sums are then commit.rs's, summed in another
    /// order. Returns the tables, the weights and the units.
    ///
    /// Milestone M41: a claimed column's units in one call of the table (`claim_tables`, include/card/batching.cuh),
    /// where M38 made a `fold_high`, an `eq_table` and an `add_eq` a claim, whose sums of the runs a card made with 2^j
    /// threads, one value after another: about 12 s a request of GPT-2 124M at 512 + 512 on one H200
    /// (research/runs/M38-h200.md). Each unit's sums are cut into tiles of at most 2^`tile_log` entries
    /// ([`ColumnUnits`]). The tables are the same words.
    fn claim_tables(&mut self, which: Which, src: &impl Columns, by_col: &[Vec<SegClaims>], h: u32, j: u32) -> (Buf, Buf, usize) {
        let t = self.t;
        let per = 1usize << j;
        let units: usize = by_col.iter().map(|segs| ColumnUnits::count(segs, j)).sum();
        // Every entry of both is written by `claim_tables`.
        let mut tv = Buf::new(t, 2 * units * per);
        let mut wv = Buf::new(t, 2 * units * per);
        let mut u = 0usize;
        for (c, segs) in by_col.iter().enumerate() {
            if segs.is_empty() {
                continue;
            }
            let col = self.column(which, src, c);
            let d = ColumnUnits::new(segs, c << h, j, u);
            u += d.units.len();
            let (words, at) = d.words();
            let desc = Buf::of(t, &words);
            let mut tabs = Buf::new(t, 2 * d.tab_len.max(1));
            let mut part = Buf::new(t, 2 * (d.tiles.len() << j).max(1));
            // SAFETY: the descriptions lie in `desc` at the places `words` gave; every unit's tables, tiles, tables and
            // weights lie inside `tabs`, `part`, `tv` and `wv`, as ColumnUnits counted them.
            unsafe {
                let base = desc.w();
                let a = CCTab {
                    j,
                    n_units: d.units.len() as u32,
                    n_tiles: d.tiles.len() as u32,
                    n_claims: d.claims.len() as u32,
                    units: base.add(at[0]) as *const CCUnit,
                    claims: base.add(at[1]) as *const CCClaim,
                    coords: base.add(at[2]),
                    tiles: base.add(at[3]) as *const u32,
                    tabs: tabs.wm(),
                    part: part.wm(),
                    tv: tv.wm(),
                    wv: wv.wm(),
                };
                (t.claim_tables)(col.p, 8, &a);
            }
        }
        assert_eq!(u, units, "every unit of the claims' tables made");
        (tv, wv, units)
    }

    /// One lookup argument's leaves (prover.rs, `tree_leaves`), in the table's memory.
    fn leaves(&mut self, a: &ArgIn) -> (Buf, Buf) {
        let t = self.t;
        let size = 1usize << a.tree.n;
        let mut tp = Buf::ext(t, size, Gl2::ZERO);
        let mut tq = Buf::ext(t, size, Gl2::ONE);
        let place = |leaf: Leaf| a.tree.segs.iter().find(|s| s.0 == leaf).map(|s| s.2);
        let mut doms: Vec<usize> = Vec::new();
        for &(d, _) in &a.arg.looks {
            if doms.last() != Some(&d) {
                doms.push(d);
            }
        }
        let gamma = a.gamma.0;
        let dpow = flat(a.dpow);
        let mut reads: Reads<Kind> = Reads::new();
        for d in doms {
            let dom = &a.circ.domains[d];
            let sh = &a.shapes[d];
            let offs: Vec<Option<usize>> = (0..sh.tables.len()).map(|l| place(Leaf::Look(d, l))).collect();
            let need = reads.needs(dom, &offs.iter().map(|o| o.is_some()).collect::<Vec<_>>());
            let (inputs, ins, _) = self.lay_out(a.circ, d, a.cr, a.wr, a.y, a.pubs, &need, ["inputs laid out", "inputs to the card"]);
            assert!(inputs.len() <= MAX_IN && offs.len() <= MAX_LEAVES, "a domain the card's passes hold");
            let tags: Vec<u64> = sh.tables.iter().flat_map(|&tb| tag_of(a.eps, tb).0).collect();
            let off: Vec<u64> = offs.iter().map(|o| o.map_or(u64::MAX, |o| o as u64)).collect();
            let cl: Vec<CLIn> = inputs.iter().map(|i| CLIn { lo: i.lo, hi: i.hi, base: i.buf.w() }).collect();
            let ci: Option<CLIn> = ins.as_ref().map(|i| CLIn { lo: i.lo, hi: i.hi, base: i.buf.w() });
            let ck = card_kind(&dom.kind);
            // SAFETY: the inputs, the indicator and the tree's vectors live through the call; each lookup's place
            // and its 2^n leaves lie inside the tree (`Circuit::tree_layout`).
            unsafe {
                (t.leaves)(
                    &ck,
                    cl.len() as u32,
                    cl.as_ptr(),
                    ci.as_ref().map_or(null(), |c| c as *const CLIn),
                    1u64 << dom.n,
                    off.len() as u32,
                    off.as_ptr(),
                    tags.as_ptr(),
                    gamma.as_ptr(),
                    dpow.as_ptr(),
                    tp.wm(),
                    tq.wm(),
                )
            };
        }
        if a.arg.sides {
            for tb in TABLES {
                let off = place(Leaf::Side(tb)).expect("a side's segment");
                let t0 = Instant::now();
                let rows = side_rows(a.circ, a.cr, a.wr, tb, a.gamma, a.eps, a.dpow);
                self.lap("the sides", t0);
                let p: Vec<u64> = rows.iter().flat_map(|r| r.0 .0).collect();
                let q: Vec<u64> = rows.iter().flat_map(|r| r.1 .0).collect();
                // SAFETY: the side's rows lie inside the tree.
                unsafe {
                    (t.put)(tp.wm().add(2 * off) as *mut c_void, p.as_ptr() as *const c_void, 8 * p.len() as u64);
                    (t.put)(tq.wm().add(2 * off) as *mut c_void, q.as_ptr() as *const c_void, 8 * q.len() as u64);
                }
            }
        }
        (tp, tq)
    }

    /// The tree of the leaves `(p, q)`, 2^n of each (gkr.rs, `gkr`).
    #[allow(clippy::too_many_arguments)]
    fn gkr<P: Perm16>(&mut self, cx: &mut Ctx<P>, name: &str, p: Buf, q: Buf, n: u32, want: &[(u32, usize)], strict: bool) -> (Vec<Gl2>, Vec<(Gl2, Gl2)>) {
        let t = self.t;
        assert!(n >= 1, "a tree of 2^n leaves, n at least 1");
        let half_n = 1usize << (n - 1);
        for &(log, off) in want {
            assert!(log <= n && off >> log << log == off && off + (1 << log) <= 1 << n, "a segment of the tree, aligned");
        }
        let mut layers: Vec<Option<(Buf, Buf)>> = (0..=n).map(|_| None).collect();
        layers[n as usize] = Some((p, q));
        for d in (0..n as usize).rev() {
            let half = 1usize << d;
            let (mut np, mut nq) = (Buf::new(t, 2 * half), Buf::new(t, 2 * half));
            let (lp, lq) = layers[d + 1].as_ref().expect("the layer above");
            // SAFETY: the layer above holds 2 half entries of each, the new one half.
            unsafe { (t.up)(lp.w(), lq.w(), half as u64, np.wm(), nq.wm()) };
            layers[d] = Some((np, nq));
        }
        let (mut pc, mut qc) = {
            let (lp, lq) = layers[0].take().expect("the root");
            (lp.at(0), lq.at(0))
        };
        cx.w.mark(format!("{name}.root"));
        cx.w.gl2(pc);
        cx.w.gl2(qc);
        cx.t.gl2(pc);
        cx.t.gl2(qc);
        let mut out = vec![(Gl2::ZERO, Gl2::ZERO); want.len()];
        // At round m of the last layer, the four vectors `cur` (p's halves, then q's), each of `len` entries.
        let take = |cur: &[*const u64; 4], m: usize, out: &mut Vec<(Gl2, Gl2)>| {
            for (w, &(log, off)) in want.iter().enumerate() {
                if log as usize == m && log < n {
                    let (hp, hq) = if off < half_n { (cur[0], cur[2]) } else { (cur[1], cur[3]) };
                    let at = (off & (half_n - 1)) >> m;
                    let mut v = [0u64; 4];
                    // SAFETY: entry `at` lies inside the folded halves.
                    unsafe {
                        (t.get)(v.as_mut_ptr() as *mut c_void, hp.add(2 * at) as *const c_void, 16);
                        (t.get)(v.as_mut_ptr().add(2) as *mut c_void, hq.add(2 * at) as *const c_void, 16);
                    }
                    out[w] = (Gl2([v[0], v[1]]), Gl2([v[2], v[3]]));
                }
            }
        };
        let mut r: Vec<Gl2> = Vec::new();
        for k in 0..n {
            let lambda = challenge(&mut cx.t);
            let lp = flat(&[Gl2::ONE, lambda]);
            let mut claim = pc.add(lambda.mul(qc));
            let half = 1usize << k;
            let (lpb, lqb) = layers[k as usize + 1].take().expect("the layer");
            // SAFETY: the layer holds 2 half entries of each; its halves start at entry half.
            let mut cur: [*const u64; 4] = unsafe { [lpb.w(), lpb.w().add(2 * half), lqb.w(), lqb.w().add(2 * half)] };
            let mut owned: Vec<Buf> = Vec::new();
            let last = k + 1 == n;
            if last {
                take(&cur, 0, &mut out);
            }
            let rf = flat(&r);
            let mut eqt = Buf::new(t, 2 * half);
            // SAFETY: k coordinates, 2^k entries.
            unsafe { (t.eq_table)(rf.as_ptr(), k, eqt.wm()) };
            let mut rho = Vec::with_capacity(k as usize);
            cx.w.mark(format!("{name}.layer{k}"));
            let mut len = half;
            for _ in 0..k {
                let mut sw = [0u64; 8];
                // SAFETY: each vector holds `len` entries.
                unsafe { (t.gkr_round)(eqt.w(), (len / 2) as u64, cur[0], cur[1], cur[2], cur[3], lp.as_ptr(), sw.as_mut_ptr()) };
                let s = sums(&sw);
                if strict {
                    assert!(s[0].add(s[1]) == claim, "prover: a round of the lookup argument");
                }
                for v in &s {
                    cx.w.gl2(*v);
                }
                cx.t.gl2s(&s);
                let ch = challenge(&mut cx.t);
                claim = interpolate(&s, ch);
                rho.push(ch);
                let mut e2 = Buf::new(t, len);
                // SAFETY: `len` entries in, len / 2 out.
                unsafe { (t.fold)(eqt.w(), len as u64, ch.0.as_ptr(), e2.wm()) };
                eqt = e2;
                let mut next: Vec<Buf> = Vec::with_capacity(4);
                for x in cur {
                    let mut f = Buf::new(t, len);
                    // SAFETY: as above.
                    unsafe { (t.fold)(x, len as u64, ch.0.as_ptr(), f.wm()) };
                    next.push(f);
                }
                cur = [next[0].w(), next[1].w(), next[2].w(), next[3].w()];
                owned = next;
                len /= 2;
                if last {
                    take(&cur, rho.len(), &mut out);
                }
            }
            let mut v = [0u64; 8];
            for (i, x) in cur.iter().enumerate() {
                // SAFETY: each vector holds at least one entry.
                unsafe { (t.get)(v.as_mut_ptr().add(2 * i) as *mut c_void, *x as *const c_void, 16) };
            }
            drop(owned);
            let vals = sums(&v);
            let [p0, p1, q0, q1] = [vals[0], vals[1], vals[2], vals[3]];
            cx.w.mark(format!("{name}.layer{k}.values"));
            for x in [p0, p1, q0, q1] {
                cx.w.gl2(x);
            }
            cx.t.gl2s(&[p0, p1, q0, q1]);
            if strict {
                let mut expected = p0.mul(q1).add(p1.mul(q0)).add(lambda.mul(q0.mul(q1)));
                if k > 0 {
                    expected = expected.mul(eq(&r, &rho));
                }
                assert!(claim == expected, "prover: a layer of the lookup argument");
            }
            let beta = challenge(&mut cx.t);
            pc = p0.add(beta.mul(p1.sub(p0)));
            qc = q0.add(beta.mul(q1.sub(q0)));
            r = rho;
            r.push(beta);
            drop((lpb, lqb));
        }
        for (w, &(log, _)) in want.iter().enumerate() {
            if log == n {
                out[w] = (pc, qc);
            }
        }
        (r, out)
    }
}

impl Engine for CardEngine {
    fn commit<P: Perm16 + Default + Sync>(&mut self, which: Which, src: &impl Columns) -> Com {
        profile::scope(S_COMMIT);
        let t = self.t;
        let (n, h, cols) = (src.n(), src.h(), src.cols());
        // The segments the card holds from the witness on: each column is made of them there, and a segment goes
        // once its last entry is in a column, so that the card never holds the cells twice.
        let from_segments = self.cells[which as usize].as_ref().is_some_and(|c| !c.own.is_empty()) && (0..cols).all(|c| src.pieces(c).is_some());
        // Milestone M38: the segments stay, at their classes, for every pass after this one, and each column goes once
        // it is encoded: the batching and the opening make it again.
        let keep = from_segments && self.memory != Memory::Off;
        let mut segments = if from_segments && !keep { self.cells[which as usize].take() } else { None };
        assert!(cols >= 1 && cols << h <= 1usize << n, "a vector of its columns' sizes");
        let size = 2usize << h;
        let states = Buf::new(t, 4 * size);
        // SAFETY: eight words of 4 bytes a row.
        unsafe { (t.sha_init)(states.p as *mut u32, size as u64) };
        let mut cws: Vec<Buf> = (0..cols.min(8)).map(|_| Buf::new(t, size)).collect();
        let mut held: Vec<Col> = Vec::with_capacity(cols);
        let mut c = 0;
        while c < cols {
            let g = (cols - c).min(8);
            for (k, cw) in cws.iter_mut().enumerate().take(g) {
                let hc = if keep {
                    // Made from the segments, which stay (under the setting N a block that went is made again).
                    Col::of_words8(self.column(which, src, c + k))
                } else if let Some(cells) = segments.as_mut() {
                    let mut wide = Buf::new(t, 1usize << h);
                    // SAFETY: the column's 2^h words; each piece lies inside it and inside its segment.
                    unsafe {
                        (t.zero)(wide.wm(), 1u64 << h);
                        for &(s, from, at, len) in src.pieces(c + k).expect("a column's pieces") {
                            let mut to = at;
                            for (p, es, take) in cells.parts(s, from, len) {
                                (t.widen)(wide.wm().add(to), p, es, take as u64);
                                to += take;
                            }
                            if from + len == cells.lens[s] {
                                cells.own[s] = Col { buf: Buf::new(t, 1), es: 8 };
                            }
                        }
                    }
                    Col::narrowed(t, wide, 1usize << h)
                } else {
                    let t0 = Instant::now();
                    let col = src.col(c + k);
                    self.lap("columns made", t0);
                    let t0 = Instant::now();
                    let hc = Self::hold(t, &col);
                    self.lap("columns to the card", t0);
                    hc
                };
                // SAFETY: the column holds 2^h entries, the codeword 2^(h+1).
                unsafe { (t.encode)(hc.buf.p, hc.es, h, cw.wm()) };
                if !keep {
                    held.push(hc);
                }
            }
            let ptrs: Vec<*const u64> = cws[..g].iter().map(|b| b.w()).collect();
            // SAFETY: g codewords of 2^(h+1) entries; a state a row.
            unsafe { (t.sha_rows)(states.p as *mut u32, h, ptrs.as_ptr(), g as u32, (c + g == cols) as u32, cols as u64) };
            c += g;
        }
        drop(cws);
        if !keep {
            // The card reads a domain's inputs from the columns from here on.
            drop(segments);
            self.cells[which as usize] = None;
        }
        if !keep && self.lay == Lay::Card && (0..cols).all(|c| src.pieces(c).is_some()) {
            self.cells[which as usize] = Some(Cells::of_columns(t, &held, h, |c| src.pieces(c).expect("a column's pieces")));
        }
        self.held[which as usize] = held;
        if let Some(perm) = self.perm {
            // The rows' hashes end before the trees' clock starts.
            crate::sync();
            let t0 = Instant::now();
            let at = states.p as *const u32;
            let tree = host_tree(t, &perm, h + 1, self.piece, |from, n, out| {
                // SAFETY: a state of 8 words a leaf, the range inside them; `out` holds n digests.
                unsafe { (t.tree_rows)(&perm, at.add(8 * from as usize), n, out) }
            });
            self.lap("trees", t0);
            return Com { n, h, cols, tree };
        }
        let t0 = Instant::now();
        let mut st = vec![[0u32; 8]; size];
        // SAFETY: `st` holds the 32 bytes of each of `size` states.
        unsafe { (t.get)(st.as_mut_ptr() as *mut c_void, states.p, 32 * size as u64) };
        drop(states);
        self.lap("trees: what they are made of, to the host", t0);
        let t0 = Instant::now();
        let tree = match self.many {
            Some(many) => tree_of_states_many(many, st),
            None => tree_of_states::<P>(st),
        };
        self.lap("trees", t0);
        Com { n, h, cols, tree }
    }

    fn argument<P: Perm16>(&mut self, cx: &mut Ctx<P>, name: &str, a: &ArgIn, want: &[(u32, usize)], strict: bool)
        -> (Vec<Gl2>, Vec<(Gl2, Gl2)>, Duration) {
        profile::scope(S_LEAVES);
        let t0 = Instant::now();
        let (tp, tq) = self.leaves(a);
        let took = t0.elapsed();
        // The CPU's order (crates/tensor/model-prove, `Cpu::argument`): a store held in memory gives nothing back.
        (a.release)();
        profile::scope(S_ARGS);
        let (z, got) = self.gkr(cx, name, tp, tq, a.tree.n, want, strict);
        (z, got, took)
    }

    fn zero_check<P: Perm16>(
        &mut self,
        cx: &mut Ctx<P>,
        zi: &ZeroIn,
        z: &[Gl2],
        coeff: &[Gl2],
        gamma: Gl2,
        dpow: &[Gl2; MAX_COMPS],
        mut claim: Gl2,
        strict: bool,
    ) -> (Vec<Gl2>, Vec<Gl2>, Gl2, Duration) {
        profile::scope(S_ZERO);
        let t = self.t;
        let n = z.len() as u32;
        let dom = zi.dom();
        let (kind, degree) = (&dom.kind, dom.degree as usize);
        assert!(dom.inputs.len() <= MAX_IN && degree < 16, "a domain the card's passes hold");
        let (mut devs, mut dind, laid): (Vec<ZIn>, Option<ZIn>, Duration) = match self.lay {
            Lay::Host => {
                let t0 = Instant::now();
                let (inputs, ins): (Vec<Input>, Option<Input>) = zi.laid();
                let laid = t0.elapsed();
                self.lap("zero-checks: inputs laid out", t0);
                let t0 = Instant::now();
                let devs = inputs.iter().map(|i| ZIn::of(t, i)).collect();
                let dind = ins.as_ref().map(|i| ZIn::of(t, i));
                self.lap("zero-checks: inputs to the card", t0);
                (devs, dind, laid)
            }
            Lay::Card => {
                let names = ["zero-checks: inputs laid out", "zero-checks: inputs to the card"];
                let (inputs, ins, laid) = self.lay_out(zi.circ, zi.d, zi.cr, zi.wr, zi.y, zi.pubs, zi.need, names);
                (inputs.into_iter().map(ZIn::dev).collect(), ins.map(ZIn::dev), laid)
            }
        };
        let mut eqz = Buf::new(t, 2usize << n);
        let zf = flat(z);
        // SAFETY: n coordinates, 2^n entries.
        unsafe { (t.eq_table)(zf.as_ptr(), n, eqz.wm()) };
        let ck = card_kind(kind);
        let (cf, df) = (flat(coeff), flat(dpow));
        let mut rho = Vec::with_capacity(n as usize);
        let mut len = 1usize << n;
        for j in 0..n {
            let zins: Vec<CZIn> = devs.iter().map(|d| d.at(j)).collect();
            let zind: Option<CZIn> = dind.as_ref().map(|d| d.at(j));
            let mut sw = vec![0u64; 2 * (degree + 1)];
            // SAFETY: the inputs' vectors live through the call; `sw` holds degree + 1 sums.
            unsafe {
                (t.zero_round)(
                    &ck,
                    zins.len() as u32,
                    zins.as_ptr(),
                    zind.as_ref().map_or(null(), |z| z as *const CZIn),
                    eqz.w(),
                    (len / 2) as u64,
                    degree as u32,
                    cf.as_ptr(),
                    coeff.len() as u32,
                    gamma.0.as_ptr(),
                    df.as_ptr(),
                    sw.as_mut_ptr(),
                )
            };
            let s = sums(&sw);
            if strict {
                assert!(s[0].add(s[1]) == claim, "prover: a round of a zero-check");
            }
            for v in &s {
                cx.w.gl2(*v);
            }
            cx.t.gl2s(&s);
            let r = challenge(&mut cx.t);
            claim = interpolate(&s, r);
            rho.push(r);
            let mut e2 = Buf::new(t, len);
            // SAFETY: `len` entries in, len / 2 out.
            unsafe { (t.fold)(eqz.w(), len as u64, r.0.as_ptr(), e2.wm()) };
            eqz = e2;
            len /= 2;
            for d in devs.iter_mut().chain(dind.iter_mut()) {
                if d.lo <= j && j < d.hi {
                    d.bind(t, j, r);
                }
            }
        }
        let vals: Vec<Gl2> = devs.iter().map(|d| d.value.expect("every input bound")).collect();
        let w = dind.as_ref().map_or(Gl2::ONE, |d| d.value.expect("the indicator bound"));
        if strict {
            assert!(claim == eqz.at(0).mul(w).mul(eval(kind, &vals, coeff, gamma, dpow)), "prover: the last round of a zero-check");
        }
        (rho, vals, w, laid)
    }

    fn box_values(&mut self, which: Which, col: &Column, boxes: &[usize], x: &[Gl2], rd: &Reader) -> Vec<Gl2> {
        profile::scope(S_ZERO);
        if matches!(which, Which::Request) {
            self.visit_segs(boxes.iter().map(|&b| col.boxes[b].seg));
        }
        self.values_of_boxes(which, col, boxes, x, rd)
    }

    /// Milestone M38: under the memory of M38 the operands are bound on the table from the cells it holds (the
    /// request's at their classes, R's copy and side table), and their boxes' values taken there; the rounds are the
    /// host's, on vectors of 2^(k + nb) entries. Otherwise the CPU's pass.
    fn product<P: Perm16>(
        &mut self,
        cx: &mut Ctx<P>,
        circ: &Circuit<Kind>,
        prod: &Product,
        out: &[Gl2],
        claim: Gl2,
        cr: &Reader,
        wr: &Reader,
        pubs: &Publics,
        strict: bool,
    ) -> (Vec<Gl2>, Vec<Vec<Gl2>>, Vec<Vec<Gl2>>) {
        if self.memory == Memory::Off || self.lay != Lay::Card {
            return prove_product(cx, circ, prod, out, claim, cr, wr, pubs, strict);
        }
        profile::scope(S_PRODUCTS);
        let (k, nb) = (prod.k, prod.nb());
        let t0 = Instant::now();
        let a = self.bound(circ, &prod.a, k, nb, out, cr, wr, pubs);
        let b = self.bound(circ, &prod.b, k, nb, out, cr, wr, pubs);
        self.lap("products: operands bound", t0);
        let mut values = |r: Ref, col: &Column, boxes: &[usize], x: &[Gl2]| {
            let (which, rd) = if matches!(r, Ref::C(_)) { (Which::Request, cr) } else { (Which::Weights, wr) };
            self.values_of_boxes(which, col, boxes, x, rd)
        };
        prove_bound(cx, circ, prod, out, claim, a, b, pubs, strict, &mut values)
    }

    fn batch<P: Perm16>(&mut self, cx: &mut Ctx<P>, which: Which, src: &impl Columns, claims: &[Claim], strict: bool, hold: u32)
        -> (Vec<Gl2>, Gl2) {
        profile::scope(S_BATCH);
        let t = self.t;
        // The products' outputs were the zero-checks' inputs, and are read no more (milestone M36).
        self.ys.clear();
        let (n, h, cols) = (src.n(), src.h(), src.cols());
        assert!(n >= 1 && h >= 1 && cols << h <= 1usize << n, "a vector of 2^n, n at least 1");
        // Milestone M38: the columns are made again from what the table holds, a column at a time, never held.
        let made = self.memory != Memory::Off;
        if !made {
            self.held_of(which, src);
        }
        let lambda = challenge(&mut cx.t);
        let (mut claim, by_col) = by_column(claims, lambda, h, cols);
        let streamed = n.saturating_sub(hold).clamp(1, h);
        let mut rho: Vec<Gl2> = Vec::with_capacity(n as usize);
        let order = |forward: bool| -> Vec<usize> { if forward { (0..cols).collect() } else { (0..cols).rev().collect() } };
        // Milestone M38: the streamed rounds from the claims' tables (pass 1); the fold below is pass 2.
        if self.memory != Memory::Off {
            let t0 = Instant::now();
            let (mut tv, mut wv, units) = self.claim_tables(which, src, &by_col, h, streamed);
            self.lap("batching: the claims' tables", t0);
            let mut len = units << streamed;
            for _ in 0..streamed {
                let mut sw = [0u64; 6];
                // SAFETY: both hold `len` entries.
                unsafe { (t.product_round)(tv.w(), wv.w(), (len / 2) as u64, sw.as_mut_ptr()) };
                let s = sums(&sw);
                ensure(s[0].add(s[1]) == claim, "a round of the batching", strict);
                let r = round(cx, &s);
                claim = interpolate(&s, r);
                rho.push(r);
                let (mut t2, mut w2) = (Buf::new(t, len), Buf::new(t, len));
                // SAFETY: `len` entries in, len / 2 out.
                unsafe {
                    (t.fold)(tv.w(), len as u64, r.0.as_ptr(), t2.wm());
                    (t.fold)(wv.w(), len as u64, r.0.as_ptr(), w2.wm());
                }
                tv = t2;
                wv = w2;
                len /= 2;
            }
        }
        let by_columns = self.memory == Memory::Off;
        for j in (0..streamed).filter(|_| by_columns) {
            let mut s = [Gl2::ZERO; 3];
            for c in order(j % 2 == 0) {
                let segs = &by_col[c];
                if segs.is_empty() {
                    continue;
                }
                let w = self.weights(segs, c, h, j, &rho);
                let mut sw = [0u64; 6];
                let pairs = 1u64 << (h - j - 1);
                if j == 0 {
                    let col = &self.held[which as usize][c];
                    // SAFETY: the column and the weights hold 2^h entries.
                    unsafe { (t.product_round_base)(col.buf.p, col.es, w.w(), pairs, sw.as_mut_ptr()) };
                } else {
                    let v = self.folded(which, c, h, &rho);
                    // SAFETY: both hold 2^(h - j) entries.
                    unsafe { (t.product_round)(v.w(), w.w(), pairs, sw.as_mut_ptr()) };
                }
                s = add3(s, &sums(&sw));
            }
            ensure(s[0].add(s[1]) == claim, "a round of the batching", strict);
            let r = round(cx, &s);
            claim = interpolate(&s, r);
            rho.push(r);
        }
        let per = 1usize << (h - streamed);
        let mut len = 1usize << (n - streamed);
        let mut vv = Buf::ext(t, len, Gl2::ZERO);
        let mut wl = Buf::ext(t, len, Gl2::ZERO);
        for c in order(streamed % 2 == 0) {
            let v = if made {
                let col = self.column(which, src, c);
                self.folded_from(col.p, 8, h, &rho)
            } else {
                self.folded(which, c, h, &rho)
            };
            // SAFETY: column c's `per` entries lie inside vv.
            unsafe { (t.copy)(vv.wm().add(2 * c * per) as *mut c_void, v.p, 16 * per as u64) };
            if !by_col[c].is_empty() {
                let w = self.weights(&by_col[c], c, h, streamed, &rho);
                // SAFETY: as above.
                unsafe { (t.copy)(wl.wm().add(2 * c * per) as *mut c_void, w.p, 16 * per as u64) };
            }
        }
        for _ in streamed..n {
            let mut sw = [0u64; 6];
            // SAFETY: both hold `len` entries.
            unsafe { (t.product_round)(vv.w(), wl.w(), (len / 2) as u64, sw.as_mut_ptr()) };
            let s = sums(&sw);
            ensure(s[0].add(s[1]) == claim, "a round of the batching", strict);
            let r = round(cx, &s);
            claim = interpolate(&s, r);
            rho.push(r);
            let (mut v2, mut w2) = (Buf::new(t, len), Buf::new(t, len));
            // SAFETY: `len` entries in, len / 2 out.
            unsafe {
                (t.fold)(vv.w(), len as u64, r.0.as_ptr(), v2.wm());
                (t.fold)(wl.w(), len as u64, r.0.as_ptr(), w2.wm());
            }
            vv = v2;
            wl = w2;
            len /= 2;
        }
        let y = vv.at(0);
        cx.w.gl2(y);
        cx.t.gl2(y);
        ensure(claim == y.mul(wl.at(0)), "the batching's last round", strict);
        (rho, y)
    }

    fn open<P: Perm16 + Default + Sync>(
        &mut self,
        cx: &mut Ctx<P>,
        which: Which,
        com: &Com,
        src: &impl Columns,
        point: &[Gl2],
        value: Gl2,
        queries: usize,
        name: &str,
        strict: bool,
    ) {
        profile::scope(S_OPEN);
        let t = self.t;
        // Milestone M38: the combined column and the rows from the columns made again, a column at a time: R's from
        // its copy and side table, the request's from its segments; neither held.
        let made = self.memory != Memory::Off;
        let from_copy = matches!(which, Which::Weights) && made;
        if !made {
            self.held_of(which, src);
        }
        let (h, cols) = (com.h, com.cols);
        let nsz = 1usize << h;
        let (low, high) = point.split_at(h as usize);
        let coeff: Vec<Gl2> = (0..cols).map(|c| eq_bits(c, high)).collect();
        let mut g = Buf::ext(t, nsz, Gl2::ZERO);
        if from_copy {
            let t0 = Instant::now();
            self.r_combined(&coeff, &mut g);
            self.lap("opening: R's combined column from its copy", t0);
        } else if made {
            for (c, k) in coeff.iter().enumerate() {
                let col = self.column(which, src, c);
                // SAFETY: the column and g hold 2^h entries.
                unsafe { (t.axpy_base)(g.wm(), col.p, 8, nsz as u64, k.0.as_ptr()) };
            }
        } else {
            for (c, k) in coeff.iter().enumerate() {
                let col = &self.held[which as usize][c];
                // SAFETY: the column and g hold 2^h entries.
                unsafe { (t.axpy_base)(g.wm(), col.buf.p, col.es, nsz as u64, k.0.as_ptr()) };
            }
        }
        let mut layer = Buf::new(t, 4 * nsz);
        // SAFETY: g holds 2^h entries, the codeword 2^(h+1).
        unsafe { (t.encode2)(g.w(), h, layer.wm()) };
        let mut eqt = Buf::new(t, 2 * nsz);
        let lf = flat(low);
        // SAFETY: h coordinates, 2^h entries.
        unsafe { (t.eq_table)(lf.as_ptr(), h, eqt.wm()) };
        let mut claim = value;
        let mut rs = Vec::with_capacity(h as usize);
        // The folded codewords after each fold but the last, on the host for the queries; the CPU prover's
        // `layers[k]` is `layers[k - 1]` here.
        let mut layers: Vec<Vec<Gl2>> = Vec::with_capacity(h as usize);
        let mut trees: Vec<Tree> = Vec::with_capacity(h as usize);
        // With the trees in the table's memory (milestone M36) the codewords and their trees stay there instead.
        let mut kept: Vec<Folded> = Vec::with_capacity(h as usize);
        let mut wk = root_of_unity(h + 1).inverse();
        let mut len = nsz;
        let mut llen = 2 * nsz;
        for k in 0..h {
            let mut sw = [0u64; 6];
            // SAFETY: both hold `len` entries.
            unsafe { (t.product_round)(g.w(), eqt.w(), (len / 2) as u64, sw.as_mut_ptr()) };
            let s = sums(&sw);
            ensure(s[0].add(s[1]) == claim, "a round of an opening", strict);
            let r = round(cx, &s);
            claim = interpolate(&s, r);
            rs.push(r);
            let (mut g2, mut e2) = (Buf::new(t, len), Buf::new(t, len));
            // SAFETY: `len` entries in, len / 2 out.
            unsafe {
                (t.fold)(g.w(), len as u64, r.0.as_ptr(), g2.wm());
                (t.fold)(eqt.w(), len as u64, r.0.as_ptr(), e2.wm());
            }
            g = g2;
            eqt = e2;
            len /= 2;
            let half = llen / 2;
            let mut next = Buf::new(t, 2 * half);
            let wkw = [wk.0];
            // SAFETY: the codeword holds 2 half entries, `next` half.
            unsafe { (t.fold_layer)(layer.w(), half as u64, r.0.as_ptr(), wkw.as_ptr(), next.wm()) };
            wk = wk.mul(wk);
            if let (Some(perm), true) = (self.perm, k + 1 < h) {
                crate::sync();
                let t0 = Instant::now();
                let folded = Folded::new(t, &perm, self.piece, next, half / 2);
                self.lap("trees", t0);
                let root = folded.tree.root();
                cx.w.digest(&root);
                cx.t.words(&root);
                layer = Buf::new(t, 2 * half);
                // SAFETY: both hold `half` entries of the extension.
                unsafe { (t.copy)(layer.p, folded.v.p, 16 * half as u64) };
                kept.push(folded);
                llen = half;
                continue;
            }
            if k + 1 < h {
                let t0 = Instant::now();
                let host = next.exts(half);
                self.lap("trees: what they are made of, to the host", t0);
                let t0 = Instant::now();
                let tree = match self.many {
                    Some(many) => pair_tree_many(many, &host),
                    None => pair_tree::<P>(&host),
                };
                self.lap("trees", t0);
                let root = tree.root();
                cx.w.digest(&root);
                cx.t.words(&root);
                trees.push(tree);
                layers.push(host);
            }
            layer = next;
            llen = half;
        }
        let constant = layer.at(0);
        ensure(llen == 2 && layer.at(1) == constant && g.at(0) == constant, "the folded constant", strict);
        cx.w.gl2(constant);
        cx.t.gl2(constant);
        ensure(claim == constant.mul(eq(low, &rs)), "the opening's last round", strict);
        drop((g, eqt, layer));
        grind(cx, &format!("open.{name}.work"));
        let indices = cx.t.indices(queries, h);
        let idx: Vec<u64> = indices.iter().flat_map(|&j| [j as u64, j as u64 + nsz as u64]).collect();
        let mut rows: Vec<Vec<[Gl; 2]>> = vec![vec![[Gl::ZERO; 2]; cols]; indices.len()];
        let mut cw = Buf::new(t, if from_copy { 1 } else { 2 * nsz });
        if from_copy {
            let t0 = Instant::now();
            rows = self.r_rows(&indices, h);
            self.lap("opening: R's rows by int8 products", t0);
        }
        for c in (0..cols).rev().filter(|_| !from_copy) {
            let wide;
            let (p, es) = if made {
                wide = self.column(which, src, c);
                (wide.p as *const c_void, 8)
            } else {
                let col = &self.held[which as usize][c];
                (col.buf.p as *const c_void, col.es)
            };
            let mut got = vec![0u64; idx.len()];
            // SAFETY: the column holds 2^h entries, the codeword 2^(h+1); the indices lie inside it.
            unsafe {
                (t.encode)(p, es, h, cw.wm());
                (t.gather)(cw.w(), idx.as_ptr(), idx.len() as u32, got.as_mut_ptr());
            }
            for (q, row) in rows.iter_mut().enumerate() {
                row[c] = [Gl(got[2 * q]), Gl(got[2 * q + 1])];
            }
        }
        drop(cw);
        // The cells' pieces are the columns, which go here; under the setting N, what it kept to make a block again.
        // Milestone M43: R's copy and side table stay for the next request of a session where the engine keeps them.
        let cells = self.cells[which as usize].take();
        if from_copy && self.keep_r {
            if let (Some(r), Some(cells)) = (self.r.take(), cells) {
                self.kept = Some(RHeld { r, cells });
            }
        }
        if matches!(which, Which::Request) {
            self.again = None;
        }
        self.held[which as usize] = Vec::new();
        // What the queries read of the codewords kept in the table's memory: layer after layer, query after query.
        let t0 = Instant::now();
        let mut places: Vec<usize> = indices.iter().map(|&j| j as usize).collect();
        let reads: Vec<Vec<Read>> = kept
            .iter()
            .map(|f| {
                for j in places.iter_mut() {
                    *j = if *j >= f.half { *j - f.half } else { *j };
                }
                f.reads(t, &places)
            })
            .collect();
        if !kept.is_empty() {
            self.lap("trees: the queries' paths", t0);
        }
        drop(kept);
        for (qi, &j) in indices.iter().enumerate() {
            let j = j as usize;
            if qi == 0 {
                cx.w.mark(format!("open.{name}.query0.row"));
            }
            for c in 0..cols {
                cx.w.gl(rows[qi][c][0]);
            }
            for c in 0..cols {
                cx.w.gl(rows[qi][c][1]);
            }
            if qi == 0 {
                cx.w.mark(format!("open.{name}.query0.path"));
            }
            for d in com.tree.path(1, j) {
                cx.w.digest(&d);
            }
            for r in reads.iter().map(|l| &l[qi]) {
                for v in r.pair {
                    cx.w.gl2(Gl2(v));
                }
                for d in &r.path {
                    cx.w.digest(d);
                }
            }
            let mut pos = j;
            for k in 1..=layers.len() {
                let lk = &layers[k - 1];
                let half = lk.len() / 2;
                let jk = if pos >= half { pos - half } else { pos };
                cx.w.gl2(lk[jk]);
                cx.w.gl2(lk[jk + half]);
                for d in trees[k - 1].path(0, jk) {
                    cx.w.digest(&d);
                }
                pos = jk;
            }
        }
    }
}

impl CardEngine {
    /// The count's buffers in the table's memory, made once: the tables' contents the uses are held to.
    fn count_bufs(&mut self, tables: &Tables, counts: &Counts) {
        if self.counts.is_some() {
            return;
        }
        let t = self.t;
        let rows: Vec<u64> = small::rows().iter().flat_map(|r| r.iter().copied()).collect();
        assert_eq!(rows.len(), counts.small.len() * small::WIDTH, "the small table's rows");
        assert!(tables.gelu.len() <= counts.gelu.len() && tables.exp.len() <= counts.exp.len(), "a count a row");
        self.counts = Some(CountBufs {
            range: Buf::new(t, counts.range.len()),
            gelu: Buf::new(t, counts.gelu.len()),
            small: Buf::new(t, counts.small.len()),
            exp: Buf::new(t, counts.exp.len()),
            exc: Buf::new(t, EXC_CAP),
            n_exc: Buf::new(t, 1),
            gelu_vals: Buf::of(t, words(&tables.gelu)),
            exp_vals: Buf::of(t, words(&tables.exp)),
            small_rows: Buf::of(t, &rows),
        });
    }
}

/// The witness's count on the card (`Lay::Card`): the cells' segments are copied to the card once written, and each
/// domain's inputs are read and its uses counted there. A domain where the card finds something that does not hold
/// is counted by the CPU, whose count says what; with `Lay::Host` the CPU counts every domain.
impl Counter for CardEngine {
    fn statement<M: Statement>(&mut self, tm: &M) {
        if self.memory != Memory::Off {
            self.classes = Some(classes(tm));
        }
        // The setting N makes GPT-2's blocks again with the table's maker: a witness the engine did not make is one it
        // cannot make again, but where it gave its own back (`refused`), which the CPU's then says the reason of.
        if matches!(self.memory, Memory::Blocks(_)) && self.lay == Lay::Card {
            assert!(
                self.made || self.refused.is_some(),
                "the setting N (CARD_MEMORY=N) makes blocks again with the table's maker: GPT-2's template and Llama 3's form only, with the witness made by the table (CARD_WITNESS=card)"
            );
        }
    }

    fn parts(&mut self, im: &IntModel, tm: &Model, tokens: &[u32], reply: &[u32], rd: &RData, tables: &Tables) -> Option<Result<Made, String>> {
        if !self.blocks {
            return None;
        }
        profile::scope(S_WITNESS);
        // Milestone M38: the parts' cells at their classes by form, each value checked as it is packed.
        let form = (self.memory != Memory::Off).then(|| classes(tm));
        let blocks = Blocks::new(self.t, tm, im);
        let blocks = match form.as_ref() {
            Some(c) => blocks.by_form(c),
            None => blocks,
        };
        let parts = Maker::parts(&blocks);
        let owner = owners(tm, parts);
        let again = match self.memory {
            Memory::Blocks(n) if n < tm.sizes.n_layer => {
                let block_of = |d: usize| tm.at.blocks.iter().position(|b| b.contains(&d));
                let dom_part = dom_parts(tm.circuit.domains.len(), tm.at.exc, [tm.at.emb_row, tm.at.embed], block_of, parts);
                let remake = Remake::Gpt2 { tm: tensor_model::gpt2::model(tm.sizes, tm.dims), eps: im.w.cfg.ln_eps, exp: im.w.exp.clone(), gelu: im.w.gelu.clone() };
                Some(Self::plan(&tm.circuit, owner.clone(), dom_part, n, parts, remake))
            }
            _ => None,
        };
        Some(self.make_with(tm, &blocks, form.as_ref(), again, owner, tokens, reply, rd, tables))
    }

    /// Milestone M39: Llama 3's form of the rotated template, as [`Counter::parts`] GPT-2's; none of Gemma 3's form,
    /// whose witness stays the CPU's.
    fn rparts(&mut self, rw: &RW, tm: &RModel, tokens: &[u32], reply: &[u32], rd: &RData, tables: &Tables) -> Option<Result<Made, String>> {
        if !self.blocks || !tm.sizes.llama() {
            return None;
        }
        profile::scope(S_WITNESS);
        if let Err(why) = LBlocks::held(tm) {
            return Some(Err(why));
        }
        let t = self.t;
        let form = (self.memory != Memory::Off).then(|| classes(tm));
        let blocks = LBlocks::new(t, tm, rw);
        let blocks = match form.as_ref() {
            Some(c) => blocks.by_form(c),
            None => blocks,
        };
        let parts = Maker::parts(&blocks);
        let owner = tensor_model_prove::rotary::owners(tm, parts);
        let again = match self.memory {
            Memory::Blocks(n) if n < tm.sizes.n_layer => {
                let block_of = |d: usize| tm.at.blocks.iter().position(|b| b.contains(&d));
                let dom_part = dom_parts(tm.circuit.domains.len(), tm.at.exc, [tm.at.emb_row, tm.at.embed], block_of, parts);
                let remake = Remake::Llama { tm: tensor_model::rotary::model(tm.sizes, tm.dims), tabs: LTables::new(t, tm, rw) };
                Some(Self::plan(&tm.circuit, owner.clone(), dom_part, n, parts, remake))
            }
            _ => None,
        };
        Some(self.make_with(tm, &blocks, form.as_ref(), again, owner, tokens, reply, rd, tables))
    }

    fn refused(&mut self, why: String) {
        self.made = false;
        self.ys.clear();
        self.cells[Which::Request as usize] = None;
        self.again = None;
        self.refused = Some(why);
    }

    fn cells(&mut self, cells: &Store) {
        if self.lay != Lay::Card || self.made {
            return;
        }
        profile::scope(S_WITNESS);
        let t0 = Instant::now();
        let t = self.t;
        let held = match self.form() {
            None => Ok(Cells::of_segments(t, (0..cells.len()).map(|s| cells.seg(s)))),
            // Milestone M38: each segment at its class by form; a value outside it is a problem of the witness,
            // which the next count reports, and the card holds none of the cells.
            Some(c) => {
                let (mut own, mut lens) = (Vec::with_capacity(cells.len()), Vec::with_capacity(cells.len()));
                let mut failed = None;
                for s in 0..cells.len() {
                    let v = cells.seg(s);
                    match Self::hold_as(t, v, c.segs[s]) {
                        Ok(col) => {
                            own.push(col);
                            lens.push(v.len());
                        }
                        Err(why) => {
                            failed = Some(format!("{}: {why}", c.name(s)));
                            break;
                        }
                    }
                }
                match failed {
                    None => Ok(Cells::of_owned(t, own, lens)),
                    Some(why) => Err(why),
                }
            }
        };
        match held {
            Ok(c) => self.cells[Which::Request as usize] = Some(c),
            Err(why) => self.misfit = Some(why),
        }
        self.lap("witness: cells to the card", t0);
    }

    fn count(&mut self, circ: &Circuit<Kind>, d: usize, cr: &Reader, wr: &Reader, y: &Store, pubs: &Publics, tables: &Tables, counts: &mut Counts) {
        if let Some(why) = self.misfit.take() {
            counts.problems.push(why);
        }
        // The setting N (milestone M38): a domain of a block that goes was counted as the block was first made.
        if let Some(a) = self.again.as_mut() {
            counts.problems.append(&mut a.problems);
            if a.early[d] {
                return;
            }
        }
        if self.lay != Lay::Card || self.cells[Which::Request as usize].is_none() {
            return collect(circ, d, cr, wr, y, pubs, tables, counts);
        }
        profile::scope(S_WITNESS);
        let t = self.t;
        self.count_bufs(tables, counts);
        let dom = &circ.domains[d];
        let need = vec![true; dom.inputs.len()];
        self.counting = true;
        let (inputs, ins, _) = self.lay_out(circ, d, cr, wr, y, pubs, &need, ["witness: inputs laid out", "witness: inputs to the card"]);
        self.counting = false;
        assert!(inputs.len() <= MAX_IN, "a domain the card's passes hold");
        let cl: Vec<CLIn> = inputs.iter().map(|i| CLIn { lo: i.lo, hi: i.hi, base: i.buf.w() }).collect();
        let ci: Option<CLIn> = ins.as_ref().map(|i| CLIn { lo: i.lo, hi: i.hi, base: i.buf.w() });
        let b = self.counts.as_mut().expect("the count's buffers");
        let ck = card_kind(&dom.kind);
        let cc = CCounts {
            range: b.range.wm(),
            gelu: b.gelu.wm(),
            small: b.small.wm(),
            exp: b.exp.wm(),
            exc: b.exc.wm(),
            n_exc: b.n_exc.wm(),
            exc_cap: EXC_CAP as u64,
            gelu_vals: b.gelu_vals.w(),
            exp_vals: b.exp_vals.w(),
            small_rows: b.small_rows.w(),
            gelu_len: tables.gelu.len() as u64,
            exp_len: tables.exp.len() as u64,
        };
        // SAFETY: the buffers hold a word a row; the inputs and the indicator live through the call.
        let bad = unsafe {
            (t.zero)(cc.range, counts.range.len() as u64);
            (t.zero)(cc.gelu, counts.gelu.len() as u64);
            (t.zero)(cc.small, counts.small.len() as u64);
            (t.zero)(cc.exp, counts.exp.len() as u64);
            (t.zero)(cc.n_exc, 1);
            (t.collect)(&ck, cl.len() as u32, cl.as_ptr(), ci.as_ref().map_or(null(), |c| c as *const CLIn), 1u64 << dom.n, &cc)
        };
        drop((inputs, ins));
        if bad != 0 {
            // Something does not hold, or the exceptions are more than the buffer: the CPU's count, which says what;
            // where the cells are the engine's alone, the CPU's witness first (`refused`).
            self.recounted += 1;
            if self.made {
                counts.problems.push(format!("{}: the engine's count does not hold, or its exceptions are more than {EXC_CAP}", dom.name));
                return;
            }
            return collect(circ, d, cr, wr, y, pubs, tables, counts);
        }
        let t0 = Instant::now();
        let b = self.counts.as_ref().expect("the count's buffers");
        if self.memory != Memory::Off {
            // Milestone M38: the domain's uses added in the table's memory; the host reads them once, at the end.
            let tot = self.totals.get_or_insert_with(|| Totals::new(t, counts));
            for (into, from, n) in [(&mut tot.range, &b.range, counts.range.len()), (&mut tot.gelu, &b.gelu, counts.gelu.len()), (&mut tot.small, &b.small, counts.small.len()), (&mut tot.exp, &b.exp, counts.exp.len())] {
                // SAFETY: both hold n words.
                unsafe { (t.add_words)(into.wm(), from.w(), n as u64) };
            }
            let found = b.n_exc.get(0, 1)[0] as usize;
            assert!(found <= EXC_CAP, "the exceptions fit the buffer when the count holds");
            if found > 0 {
                tot.push(t, &b.exc, found);
            }
            self.lap("witness: counts added in the table's memory", t0);
            return;
        }
        for (into, from) in [(&mut counts.range, &b.range), (&mut counts.gelu, &b.gelu), (&mut counts.small, &b.small), (&mut counts.exp, &b.exp)] {
            let got = from.get(0, into.len());
            for (x, y) in into.iter_mut().zip(got) {
                *x += y;
            }
        }
        let found = b.n_exc.get(0, 1)[0] as usize;
        assert!(found <= EXC_CAP, "the exceptions fit the buffer when the count holds");
        counts.exc.extend(b.exc.get(0, found));
        self.lap("witness: counts merged", t0);
    }

    fn counted(&mut self, counts: &mut Counts) {
        let Some(tot) = self.totals.take() else {
            return;
        };
        profile::scope(S_WITNESS);
        let t0 = Instant::now();
        for (into, from) in [(&mut counts.range, &tot.range), (&mut counts.gelu, &tot.gelu), (&mut counts.small, &tot.small), (&mut counts.exp, &tot.exp)] {
            if !into.is_empty() {
                let got = from.get(0, into.len());
                for (x, y) in into.iter_mut().zip(got) {
                    *x += y;
                }
            }
        }
        if tot.n > 0 {
            counts.exc.extend(tot.exc.get(0, tot.n));
        }
        self.lap("witness: counts to the host, once", t0);
    }

    fn rewritten(&mut self, cells: &Store, segs: &[usize]) {
        let t = self.t;
        profile::scope(S_WITNESS);
        let class_of: Vec<Option<Class>> = segs.iter().map(|&s| self.form().map(|c| c.segs[s])).collect();
        let mut failed = None;
        if let Some(c) = self.cells[Which::Request as usize].as_mut().filter(|c| !c.own.is_empty()) {
            let t0 = Instant::now();
            for (&s, &class) in segs.iter().zip(&class_of) {
                if let Err(why) = c.again(t, s, cells.seg(s), class) {
                    failed = Some((s, why));
                    break;
                }
            }
            c.refresh(t);
            self.lap("witness: cells to the card", t0);
        }
        // The exceptions' and the counts' segments, whole elements (milestone M38): none can be outside its class.
        if let Some((s, why)) = failed {
            let name = self.form().map_or_else(|| format!("segment {s}"), |c| c.name(s));
            panic!("{name}: {why}");
        }
    }
}
