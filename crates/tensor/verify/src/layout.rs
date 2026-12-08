//! The first slice's statement and the layout of its two commitments (docs/07-stage4-build-b.md,
//! sections 2, 3, 5 and 8). Prover and verifier take every size and offset from here.
//!
//! The statement, for `T` = 2^`log_t` positions (`SPEC-0003`, sections 4.5, 4.7 and 4.8, steps 2 and 3):
//!
//! ```text
//! Y[t][i] = sum_j a[t][j] * FC_W[i][j]                              i < 3,072, j < 768
//! g[t][i] = clamp( rshr(Y[t][i] * FC_M[i], FC_K - s[t]) + FC_B[i], -2^24, 2^24 )
//! u[t][i] = Gelu(g[t][i])
//! ```
//!
//! Every side is padded to a power of two (section 3, "Packing": the first slice pads): `i` to 4,096
//! and `j` to 1,024, with zero weights, multipliers and biases in the padding, so the padded elements
//! are the statement's function of zero weights and need no selector.
//!
//! ## The commitment of the request
//!
//! One vector of field elements, cut into segments, each a power of two long and aligned to its length
//! (longest first). Its columns of 2^h elements, h = min(24, n), are encoded at rate 1/2.
//!
//! | Domain | Elements | Segments |
//! |---|---|---|
//! | `U`, the hidden units | `T x 4096`, index `t * 4096 + i` | 13 columns of cells and flags ([`U`]) |
//! | `A`, the activations | `T x 1024`, index `t * 1024 + j` | one column: `a + 16383`, a cell below 2^15 |
//! | `P`, the values of a row | `T` | 13 columns ([`P`]): the shift and what it fixes |
//! | `E`, the table of exceptions | 2^`log_e` | the four cells of each exception, and its count of uses |
//! | counts of uses | 2^17, 2^14, 2^5 | of the table of ranges, of `GELU`, of the table of shifts |
//!
//! ## The commitment of the weights, root `R`
//!
//! `FC_W` of block 0 as 4,096 x 1,024 entries (2^22), `GELU` (2^14), `FC_M` and `FC_B` each as 4,096
//! entries (2^12), `FC_K` (one): 2^23 elements in one column. This is the layout [`ID`] names.
//!
//! ## The lookup argument's tree
//!
//! One fraction tree over every lookup and every table (docs/05-open-questions.md, Q35): its leaves are
//! the 25 segments of [`instances`], laid out as a commitment's segments are (longest first, each aligned
//! to its length; [`lookup_layout`]), and the rest of 2^n leaves are padding, numerator 0 and
//! denominator 1. A segment's leaves are those of one lookup column of one domain or of one table's own
//! side; the four tables are told apart by a tag on the denominators (`verifier::tag`).
use alloc::vec::Vec;

/// The commitment's identifier (section 5, `id`): its parameters and the layout of the weights above.
/// SHA-256 of these bytes is the first thing the transcript takes.
pub const ID: &[u8] = b"zkvm-inference build-b m15-slice v1: Goldilocks, rate 1/2, columns of at most 2^24, \
rows SHA-256, tree and transcript SP1 6.10.0 Poseidon2; R: FC_W[0] 4096x1024, GELU, FC_M[0] 4096, FC_B[0] 4096, FC_K[0]";

/// Inner dimension and its padded logarithm.
pub const D: usize = 768;
pub const D_LOG: u32 = 10;
/// Rows of `FC_W` (hidden units) and their padded logarithm.
pub const F: usize = 3072;
pub const F_LOG: u32 = 12;
/// Entries of `GELU` and half of them.
pub const N_GELU_LOG: u32 = 14;
pub const HALF_GELU: u64 = 8192;
/// Activations are within this magnitude (SPEC-0003, A(768): 14 bits).
pub const ACT_MAX: i64 = 16383;
pub const GELU_IN_MAX: i64 = 1 << 24;
/// The largest shift of a row (SPEC-0003, `SHIFT_CAP`), and the bounds of `FC_K` (section 4.5).
pub const SHIFT_CAP: u32 = 30;
pub const K_MIN: u32 = 31;
pub const K_MAX: u32 = 62;
/// The table of ranges: rows (w, v), v below 2^w, w from 0 to 16.
pub const RANGE_LOG: u32 = 17;
/// The table of shifts: one row a shift of a row, 0 to 31.
pub const SHIFT_LOG: u32 = 5;
/// The commitment (section 2).
pub const HEIGHT_LOG: u32 = 24;
pub const QUERIES: usize = 203;
/// The slice's sizes: at most 1,024 positions, at most 2^20 exceptions.
pub const MAX_LOG_T: u32 = 10;
pub const MAX_LOG_E: u32 = 20;
/// Version of the proof's format: 2 since the lookup argument is one tree (Q35).
pub const VERSION: u64 = 2;

/// The columns of domain `U`.
pub mod u {
    /// The split cell's low part (width w0 of the row) and high part (width w1).
    pub const LO: usize = 0;
    pub const HI: usize = 1;
    /// The other three cells of `Y * M + half + 2^63`, in increasing order of their place.
    pub const C2: usize = 2;
    pub const C3: usize = 3;
    pub const C4: usize = 4;
    /// `g + 2^24` and `2^24 - g`, two cells each.
    pub const E0: usize = 5;
    pub const E1: usize = 6;
    pub const D0: usize = 7;
    pub const D1: usize = 8;
    /// The clamp's flag and GELU's branch, each -1, 0 or 1.
    pub const FLAG: usize = 9;
    pub const BRANCH: usize = 10;
    /// `u + 2^31`, two cells.
    pub const O0: usize = 11;
    pub const O1: usize = 12;
    pub const COLUMNS: usize = 13;
}

/// The columns of domain `P`: a row's shift `s` and what `K - s` fixes.
pub mod p {
    pub const S: usize = 0;
    /// The weights of the five parts of `Y * M + half + 2^63`: low part, high part, three cells.
    pub const ALPHA: usize = 1;
    /// The weights of the three cells in the quotient `(Y * M + half + 2^63) >> (K - s)`, beside the
    /// high part's weight 1.
    pub const BETA: usize = 6;
    pub const HALF: usize = 9;
    pub const OFF: usize = 10;
    pub const W0: usize = 11;
    pub const W1: usize = 12;
    pub const COLUMNS: usize = 13;
}

/// The columns of domain `E`.
pub mod e {
    pub const CELLS: usize = 4;
    pub const COUNT: usize = 4;
    pub const COLUMNS: usize = 5;
}

/// A segment of the request's commitment.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Seg {
    U(usize),
    A,
    P(usize),
    E(usize),
    CountRange,
    CountGelu,
    CountShift,
}

/// A segment of the weights' commitment.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum WSeg {
    W,
    Gelu,
    M,
    B,
    K,
}

/// A commitment's segments: (segment, log2 of its length, offset), longest first.
#[derive(Clone, Debug)]
pub struct Layout<S> {
    pub segs: Vec<(S, u32, usize)>,
    /// Elements used: the sum of the segments' lengths.
    pub used: usize,
    /// log2 of the committed vector's length (at least the used elements).
    pub n: u32,
    /// log2 of a column's height.
    pub h: u32,
    /// Columns committed: those that hold a used element.
    pub cols: usize,
}

impl<S: Copy + PartialEq + Ord + core::fmt::Debug> Layout<S> {
    pub fn new(mut segs: Vec<(S, u32)>) -> Self {
        // Longest first, then in the order given (the sort is stable): every offset is then a sum of
        // lengths at least as long as the segment, so a multiple of its length.
        segs.sort_by(|a, b| b.1.cmp(&a.1));
        let mut at = 0usize;
        let mut out = Vec::with_capacity(segs.len());
        for (s, log) in segs {
            out.push((s, log, at));
            at += 1usize << log;
        }
        let n = ceil_log2(at);
        let h = n.min(HEIGHT_LOG);
        Layout {
            segs: out,
            used: at,
            n,
            h,
            cols: at.div_ceil(1 << h),
        }
    }

    pub fn find(&self, s: S) -> (u32, usize) {
        let (_, log, off) = self.segs.iter().find(|x| x.0 == s).copied().unwrap_or_else(|| panic!("no segment {s:?}"));
        (log, off)
    }
}

pub fn ceil_log2(n: usize) -> u32 {
    if n <= 1 {
        0
    } else {
        usize::BITS - (n - 1).leading_zeros()
    }
}

/// The request's layout for 2^`log_t` positions and 2^`log_e` exceptions.
pub fn request_layout(log_t: u32, log_e: u32) -> Layout<Seg> {
    let mut segs = Vec::new();
    for c in 0..u::COLUMNS {
        segs.push((Seg::U(c), log_t + F_LOG));
    }
    segs.push((Seg::A, log_t + D_LOG));
    segs.push((Seg::CountRange, RANGE_LOG));
    segs.push((Seg::CountGelu, N_GELU_LOG));
    for c in 0..p::COLUMNS {
        segs.push((Seg::P(c), log_t));
    }
    for c in 0..e::COLUMNS {
        segs.push((Seg::E(c), log_e));
    }
    segs.push((Seg::CountShift, SHIFT_LOG));
    Layout::new(segs)
}

/// The weights' layout.
pub fn weights_layout() -> Layout<WSeg> {
    Layout::new(alloc::vec![
        (WSeg::W, F_LOG + D_LOG),
        (WSeg::Gelu, N_GELU_LOG),
        (WSeg::M, F_LOG),
        (WSeg::B, F_LOG),
        (WSeg::K, 0),
    ])
}

/// The four tables of the lookup argument, each with its tag: a lookup into table `T` and the rows of `T`
/// have `T` times the tag's challenge taken from their denominators (`verifier::tag`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Table {
    Range = 0,
    Gelu = 1,
    Exceptions = 2,
    Shifts = 3,
}

pub const TABLES: usize = 4;

/// The segments of the lookup argument's tree, in the order of [`instances`]: each the leaves of one
/// lookup column of one domain (numerator minus the condition) or of one table's own side (numerator the
/// count of uses). Until Q35 each was an instance of its own, a fraction tree; the name stays.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Inst {
    /// Range lookups of domain `U`, by column (`u::LO` .. `u::D1`, `u::O0`, `u::O1`).
    URange(usize),
    /// The clamp's exception, GELU's lookup and GELU's exception, in domain `U`.
    UClampExc,
    UGelu,
    UBranchExc,
    /// The two range lookups of an activation: `a + 16383` and `16383 - a`.
    ARange(usize),
    /// The lookup of a row's values in the table of shifts.
    PShift,
    /// The four range lookups of an exception's cells.
    ERange(usize),
    /// The table sides.
    ExcTable,
    RangeTable,
    GeluTable,
    ShiftTable,
}

/// The range lookups of domain `U`, in the order of their instances.
pub const U_RANGES: [usize; 11] = [u::LO, u::HI, u::C2, u::C3, u::C4, u::E0, u::E1, u::D0, u::D1, u::O0, u::O1];
/// The widths of an exception's four cells: it is below 2^63.
pub const E_WIDTHS: [u64; 4] = [16, 16, 16, 15];

impl Inst {
    pub fn table(self) -> Table {
        match self {
            Inst::URange(_) | Inst::ARange(_) | Inst::ERange(_) | Inst::RangeTable => Table::Range,
            Inst::UClampExc | Inst::UBranchExc | Inst::ExcTable => Table::Exceptions,
            Inst::UGelu | Inst::GeluTable => Table::Gelu,
            Inst::PShift | Inst::ShiftTable => Table::Shifts,
        }
    }

    /// log2 of the number of leaves.
    pub fn size_log(self, log_t: u32, log_e: u32) -> u32 {
        match self {
            Inst::URange(_) | Inst::UClampExc | Inst::UGelu | Inst::UBranchExc => log_t + F_LOG,
            Inst::ARange(_) => log_t + D_LOG,
            Inst::PShift => log_t,
            Inst::ERange(_) | Inst::ExcTable => log_e,
            Inst::RangeTable => RANGE_LOG,
            Inst::GeluTable => N_GELU_LOG,
            Inst::ShiftTable => SHIFT_LOG,
        }
    }
}

/// Every segment of the lookup argument's tree, in the order of [`lookup_layout`]'s sort (which keeps
/// this order among segments of one length).
pub fn instances() -> Vec<Inst> {
    let mut v: Vec<Inst> = U_RANGES.iter().map(|&c| Inst::URange(c)).collect();
    v.extend([Inst::UClampExc, Inst::UGelu, Inst::UBranchExc, Inst::ARange(0), Inst::ARange(1), Inst::PShift]);
    v.extend((0..4).map(Inst::ERange));
    v.extend([Inst::ExcTable, Inst::RangeTable, Inst::GeluTable, Inst::ShiftTable]);
    v
}

/// The lookup argument's tree for 2^`log_t` positions and 2^`log_e` exceptions: its 25 segments, longest
/// first and each aligned to its length, in 2^n leaves.
pub fn lookup_layout(log_t: u32, log_e: u32) -> Layout<Inst> {
    Layout::new(instances().into_iter().map(|i| (i, i.size_log(log_t, log_e))).collect())
}

/// The number of segments of domain `U`: their leaves are claims the zero-check takes over. They are the
/// first 14 of [`instances`], and keep that order among themselves in [`lookup_layout`].
pub const U_INSTANCES: usize = 14;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments_are_aligned_and_the_sizes_are_the_slices() {
        for (log_t, log_e) in [(4, 0), (4, 6), (10, 12), (0, 0)] {
            let l = request_layout(log_t, log_e);
            for &(_, log, off) in &l.segs {
                assert_eq!(off % (1 << log), 0);
            }
            assert!(l.used <= 1 << l.n);
        }
        let small = request_layout(4, 5);
        assert_eq!((small.n, small.h, small.cols), (20, 20, 1));
        let large = request_layout(10, 12);
        assert_eq!((large.n, large.h, large.cols), (26, 24, 4));
        let w = weights_layout();
        assert_eq!((w.n, w.h, w.cols), (23, 23, 1));
        assert_eq!(w.find(WSeg::W), (22, 0));
        assert_eq!(instances().len(), 25);
        assert_eq!(instances().iter().filter(|i| i.size_log(4, 0) == 16).count(), U_INSTANCES);
        // The tree: 1,097,781 leaves in 2^21 at 16 positions, 60,965,925 in 2^26 at 1,024, with one row of
        // exceptions. Domain U's segments keep the order of the instances among themselves; at 16 positions
        // the table of ranges, 2^17, comes before them.
        for (log_t, log_e, used, n) in [(4, 0, 1_097_781, 21), (10, 0, 60_965_925, 26)] {
            let l = lookup_layout(log_t, log_e);
            assert_eq!((l.used, l.n), (used, n));
            let u: Vec<Inst> = l.segs.iter().map(|s| s.0).filter(|i| i.size_log(log_t, log_e) == log_t + F_LOG).collect();
            assert_eq!(u, instances()[..U_INSTANCES].to_vec());
            for &(_, log, off) in &l.segs {
                assert_eq!(off % (1 << log), 0);
            }
        }
    }
}
