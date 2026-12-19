//! The card's library from Rust: the table of functions of `include/card/api.h`, given by the host's build
//! (`ffi/host.cpp`, [`host`]) and, with the feature `cuda`, by the card's (`cuda/card.cu`, [`card`]); the kinds of
//! domain as that code numbers them; and the prover's passes made of the table's functions ([`engine`]). An
//! element of Goldilocks is a `u64` below g; one of its extension two (`c0`, `c1`). The tests hold the relations
//! of every kind to the Rust of `crates/tensor/full` and `crates/tensor/model` (`tests/relations.rs`), and a
//! proof made with the host's table to the CPU prover's, word for word (`tests/engine.rs`). No security claim.

#![allow(clippy::missing_safety_doc)]

use core::ffi::c_void;

use tensor_full::block::Kind as B;
use tensor_model::kinds::Kind;

pub mod engine;
pub mod lwitness;
pub mod profile;
pub mod trees;
pub mod witness;

extern "C" {
    pub fn card_eval(id: u32, bits: u32, a: u64, b: u64, c: u64, v: *const u64, n_in: u32, coeff: *const u64,
                     n_terms: u32, gamma: *const u64, dpow: *const u64, out: *mut u64);
    pub fn card_leaves(id: u32, bits: u32, a: u64, b: u64, c: u64, v: *const u64, n_in: u32, gamma: *const u64,
                       dpow: *const u64, num: *mut u64, den: *mut u64, cap: u32) -> u32;
    fn card_table_size() -> u64;
    fn card_wit_size() -> u64;
    fn cardh_table() -> *const Table;
    fn cardh_poison(on: u32);
}

#[cfg(feature = "cuda")]
extern "C" {
    fn cardd_table() -> *const Table;
    fn cardd_info(name: *mut u8, cap: u64) -> u64;
    fn cardd_peak() -> u64;
    fn cardd_sync();
    fn cardd_card_memory(give_back: u32, out: *mut u64);
}

/// A kind of domain as `include/card/relations.cuh` numbers it (`card::Kind`, `CardKind`): its number, its bits
/// and three parameters. GPT-2's kinds are 0 to 13; those of the rotated decoders (milestone M29, Gemma 3's
/// integers) 14 to 21, three of which take a parameter since Llama 3's form (milestone M30): the bound of the
/// residual the embedding and RMSNorm read (`a`), and the offset of the rotation's input (`c`); RMSNorm's rows also
/// the bits their quotient is held to (`b`, `tensor_model::kinds::rms::q2_bits`).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CardKind {
    pub id: u32,
    pub bits: u32,
    pub a: u64,
    pub b: u64,
    pub c: u64,
}

pub fn card_kind(k: &Kind) -> CardKind {
    let ck = |id: u32, bits: u32, a: u64, b: u64| CardKind { id, bits, a, b, c: 0 };
    match *k {
        Kind::B(B::X) => ck(0, 0, 0, 0),
        Kind::B(B::LnRow { n, pad, bits }) => ck(1, bits, n, pad),
        Kind::B(B::Ln { bits }) => ck(2, bits, 0, 0),
        Kind::B(B::Qkv { bound }) => ck(3, 0, bound, 0),
        Kind::B(B::Head) => ck(4, 0, 0, 0),
        Kind::B(B::Scores { n_exp }) => ck(5, 0, n_exp, 0),
        Kind::B(B::SRow) => ck(6, 0, 0, 0),
        Kind::B(B::Mix { bits }) => ck(7, bits, 0, 0),
        Kind::B(B::QRow { bits }) => ck(8, bits, 0, 0),
        Kind::B(B::Resid) => ck(9, 0, 0, 0),
        Kind::B(B::Mlp { bits, half_gelu }) => ck(10, bits, half_gelu, 0),
        Kind::B(B::Exc) => ck(11, 0, 0, 0),
        Kind::Embed => ck(12, 0, 0, 0),
        Kind::Logits => ck(13, 0, 0, 0),
        Kind::GEmbed { res } => ck(14, 0, res, 0),
        Kind::NormRow { n, bits, q2 } => ck(15, bits, n, q2 as u64),
        Kind::StatRow { n, q2 } => ck(16, 0, n, q2 as u64),
        Kind::NormEl { bits, res } => ck(17, bits, res, 0),
        Kind::QkPre => ck(18, 0, 0, 0),
        Kind::Rot { bound, local, window, offset } => {
            CardKind { c: offset, ..ck(19, u32::try_from(local).expect("a block's LOCAL is 0 or 1"), bound, window) }
        }
        Kind::PostResid => ck(20, 0, 0, 0),
        Kind::Gated { bits, half_gelu } => ck(21, bits, half_gelu, 0),
    }
}

/// An input of a domain over its variables `lo..hi`, in the base field, in the table's memory (`CardLIn`).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct CLIn {
    pub lo: u32,
    pub hi: u32,
    pub base: *const u64,
}

/// An input at a round of a zero-check (`CardZIn`): mode 0 a value (`v0`, `v1`), 1 the same at both indices of a
/// pair (entry `(m >> shift) & mask`), 2 varying (entries `2m & mask` and the next); its entries in the base field
/// (`base`) or in the extension (`ext`), in the table's memory.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct CZIn {
    pub mode: u32,
    pub shift: u32,
    pub mask: u64,
    pub v0: u64,
    pub v1: u64,
    pub base: *const u64,
    pub ext: *const u64,
}

/// A piece of the cells in the table's memory (`CardChunk`), and a segment's place in the pieces (`CardSeg`).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct CChunk {
    pub p: *const c_void,
    pub es: u32,
    pub pad: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct CSeg {
    pub off: u64,
    pub first: u32,
    pub pad: u32,
}

/// `len` neighbouring bits from bit `from`, put at bit `to` (`CardRun`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CRun {
    pub from: u32,
    pub len: u32,
    pub to: u32,
}

/// The most runs of a box, and of a map, that `include/card/passes.cuh` holds.
pub const MAX_BOX_RUNS: usize = 8;
pub const MAX_MAP_RUNS: usize = 32;

/// A box of a column (`CardBox`).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct CBox {
    pub mask: u64,
    pub val: u64,
    pub seg: u32,
    pub n_runs: u32,
    pub runs: [CRun; MAX_BOX_RUNS],
}

/// A column read through a map (`CardGather`).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct CGather {
    pub fixed: u64,
    pub n_runs: u32,
    pub n_half: u32,
    pub n_boxes: u32,
    pub h: u32,
    pub runs: [CRun; MAX_MAP_RUNS],
    pub half: [u32; MAX_MAP_RUNS],
    pub chunks: *const CChunk,
    pub segs: *const CSeg,
}

/// A product's operand bound to the output's point (`CardBind`, milestone M38).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct CBind {
    pub g: CGather,
    pub n_oruns: u32,
    pub n_o: u32,
    pub oruns: [CRun; MAX_MAP_RUNS],
    pub eq: *const u64,
    pub coeff: u64,
}

/// Where a domain's uses of the tables' rows are counted (`CardCounts`).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct CCounts {
    pub range: *mut u64,
    pub gelu: *mut u64,
    pub small: *mut u64,
    pub exp: *mut u64,
    pub exc: *mut u64,
    pub n_exc: *mut u64,
    pub exc_cap: u64,
    pub gelu_vals: *const u64,
    pub exp_vals: *const u64,
    pub small_rows: *const u64,
    pub gelu_len: u64,
    pub exp_len: u64,
}

/// The permutation of the Merkle trees (`CardPerm`, milestone M36): `kind` 0 the stand-in of the tests, 1 one of
/// Poseidon2's form with these constants, each an element of KoalaBear below q. Whoever gives one gives SP1's from
/// SP1's own crate (`crates/tensor-host`, `sp1_perm`): none is written in this repository, and an engine holds it to
/// the host's permutation before it makes a tree ([`trees::checked`]).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CPerm {
    pub kind: u32,
    pub full: [[u32; 16]; 8],
    pub part: [u32; 20],
    pub diag: [u32; 16],
    pub off: u32,
}

impl CPerm {
    /// The stand-in permutation of the tests (`tensor_verify::sponge::stand_in`).
    pub fn stand_in() -> CPerm {
        CPerm { kind: 0, full: [[0; 16]; 8], part: [0; 20], diag: [0; 16], off: 0 }
    }
}

/// A box of a column's shape for the witness's operations (`CardWBox`, milestone M36).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CWBox {
    pub mask: u64,
    pub val: u64,
    pub n_runs: u32,
    pub pad: u32,
    pub runs: [CRun; 4],
}

/// A column of the witness's writer (`CardWCol`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CWCol {
    pub boxes: u32,
    pub n_boxes: u32,
    pub seg: u32,
    pub pad: u32,
}

/// Where the witness's operations write their cells (`CardWriter`), all in the table's memory.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct CWriter {
    pub boxes: *const CWBox,
    pub cols: *const CWCol,
    pub segs: *const *mut u64,
    pub bad: *mut u64,
}

/// An operation of the witness (`CardWit`): `include/card/witness.cuh` says which fields each reads.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct CWit {
    pub w: CWriter,
    pub row: u32,
    pub el: u32,
    pub zcol: u32,
    pub q: [u32; 5],
    pub n: u32,
    pub n_log: u32,
    pub rows: u32,
    pub rows_log: u32,
    pub t_log: u32,
    pub h_log: u32,
    pub dh_log: u32,
    pub heads: u32,
    pub bits: u32,
    pub k: u32,
    pub n_tab: u32,
    pub pad: u32,
    pub tn: u64,
    pub eps: i64,
    pub bound: i64,
    pub mat: *const i8,
    pub x: *const i32,
    pub y: *const i32,
    pub a: *const i32,
    pub m: *const i32,
    pub b: *const i32,
    pub c: *const i32,
    pub tab: *const i32,
    pub ks: *const u32,
    pub s: *const u32,
    pub pw: *const u32,
    pub vals: *const i64,
    pub out: *mut i32,
    pub yout: *mut i32,
    pub yout2: *mut i32,
    pub wide: *mut i64,
    pub sout: *mut u32,
    pub pout: *mut u32,
    pub words: *mut u64,
    pub tmp: *mut u64,
    /// Milestone M39 (`include/card/lwitness.cuh`, Llama 3's form of the rotated template): a head's sizes, the
    /// bits of RMSNorm's quotient's last cell, which rows and which layout a group of heads takes, where a product's
    /// outputs are split in two, the pieces of each operand of an int8 product.
    pub kv_heads: u32,
    pub dh: u32,
    pub half: u32,
    pub hf_log: u32,
    pub last: u32,
    pub first: u32,
    pub layout: u32,
    pub split: u32,
    pub pieces_a: u32,
    pub pieces_b: u32,
    /// The int8 products' padded sizes; a matrix's row's bytes.
    pub m_pad: u64,
    pub n_pad: u64,
    pub k_pad: u64,
    pub ld: u64,
    /// The rotation's tables.
    pub cos: *const i32,
    pub sin: *const i32,
    /// The operands' pieces of 7 bits, as int8, and the pieces' products.
    pub pa: *mut i8,
    pub cs: *mut i32,
}

/// A unit of a column's claims' tables (`CardCUnit`, milestone M41; include/card/batching.cuh).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct CCUnit {
    pub off: u64,
    pub tab: u64,
    pub at: u64,
    pub k: u32,
    pub m: u32,
    pub tile: u32,
    pub q: u32,
    pub claim: u32,
    pub n_claims: u32,
    pub coord: u32,
    pub pad: u32,
}

/// A claim of a unit, for the weights (`CardCClaim`, milestone M41).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct CCClaim {
    pub p: [u64; 2],
    pub rel: u32,
    pub vars: u32,
    pub coord: u32,
    pub pad: u32,
}

/// A column's claims' tables (`CardCTab`, milestone M41): every pointer the table's memory.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct CCTab {
    pub j: u32,
    pub n_units: u32,
    pub n_tiles: u32,
    pub n_claims: u32,
    pub units: *const CCUnit,
    pub tiles: *const u32,
    pub claims: *const CCClaim,
    pub coords: *const u64,
    pub tabs: *mut u64,
    pub part: *mut u64,
    pub tv: *mut u64,
    pub wv: *mut u64,
}

/// An operation of the witness in a table.
pub type WitFn = unsafe extern "C" fn(*const CWit);

/// The table of functions of `include/card/api.h`, field for field.
#[repr(C)]
pub struct Table {
    pub alloc: unsafe extern "C" fn(u64) -> *mut c_void,
    pub free: unsafe extern "C" fn(*mut c_void),
    pub put: unsafe extern "C" fn(*mut c_void, *const c_void, u64),
    pub get: unsafe extern "C" fn(*mut c_void, *const c_void, u64),
    pub copy: unsafe extern "C" fn(*mut c_void, *const c_void, u64),
    pub fill2: unsafe extern "C" fn(*mut u64, u64, u64, u64),
    pub widen: unsafe extern "C" fn(*mut u64, *const c_void, u32, u64),
    pub narrow: unsafe extern "C" fn(*mut u32, *const u64, u64) -> u32,
    pub fold: unsafe extern "C" fn(*const u64, u64, *const u64, *mut u64),
    pub fold_base: unsafe extern "C" fn(*const c_void, u32, u64, *const u64, *mut u64),
    pub eq_table: unsafe extern "C" fn(*const u64, u32, *mut u64),
    pub add_eq: unsafe extern "C" fn(*mut u64, *const u64, u32, *const u64),
    pub add_at: unsafe extern "C" fn(*mut u64, u64, *const u64),
    pub up: unsafe extern "C" fn(*const u64, *const u64, u64, *mut u64, *mut u64),
    pub gkr_round: unsafe extern "C" fn(*const u64, u64, *const u64, *const u64, *const u64, *const u64, *const u64, *mut u64),
    pub product_round: unsafe extern "C" fn(*const u64, *const u64, u64, *mut u64),
    pub product_round_base: unsafe extern "C" fn(*const c_void, u32, *const u64, u64, *mut u64),
    pub zero_round: unsafe extern "C" fn(*const CardKind, u32, *const CZIn, *const CZIn, *const u64, u64, u32, *const u64, u32,
                                         *const u64, *const u64, *mut u64),
    pub leaves: unsafe extern "C" fn(*const CardKind, u32, *const CLIn, *const CLIn, u64, u32, *const u64, *const u64,
                                     *const u64, *const u64, *mut u64, *mut u64),
    pub encode: unsafe extern "C" fn(*const c_void, u32, u32, *mut u64),
    pub encode2: unsafe extern "C" fn(*const u64, u32, *mut u64),
    pub sha_init: unsafe extern "C" fn(*mut u32, u64),
    pub sha_rows: unsafe extern "C" fn(*mut u32, u32, *const *const u64, u32, u32, u64),
    pub axpy_base: unsafe extern "C" fn(*mut u64, *const c_void, u32, u64, *const u64),
    pub fold_layer: unsafe extern "C" fn(*const u64, u64, *const u64, *const u64, *mut u64),
    pub gather: unsafe extern "C" fn(*const u64, *const u64, u32, *mut u64),
    pub gather_in: unsafe extern "C" fn(*const CGather, *const CBox, u64, *mut u64),
    pub collect: unsafe extern "C" fn(*const CardKind, u32, *const CLIn, *const CLIn, u64, *const CCounts) -> u32,
    pub zero: unsafe extern "C" fn(*mut u64, u64),
    pub tree_perm: unsafe extern "C" fn(*const CPerm, *mut u32, u64),
    pub tree_rows: unsafe extern "C" fn(*const CPerm, *const u32, u64, *mut u32),
    pub tree_pairs: unsafe extern "C" fn(*const CPerm, *const u64, u64, u64, u64, *mut u32),
    pub tree_nodes: unsafe extern "C" fn(*const CPerm, *const u32, u64, *mut u32),
    pub w_shifts: WitFn,
    pub w_linear: WitFn,
    pub w_norm: WitFn,
    pub w_quantise: WitFn,
    pub w_requant: WitFn,
    pub w_scores: WitFn,
    pub w_weights: WitFn,
    pub w_mix: WitFn,
    pub w_residual: WitFn,
    pub w_gelu: WitFn,
    pub w_embed: WitFn,
    pub w_shifted: WitFn,
    pub w_logits: WitFn,
    /// Milestone M38: a vector of elements written at a class (`tensor_model_prove::widths`), the values outside it
    /// counted.
    pub pack: unsafe extern "C" fn(*mut c_void, *const u64, u32, u64) -> u64,
    /// Milestone M38: a product's operand bound to the output's point, added to a vector of the extension.
    pub bind: unsafe extern "C" fn(*const CBind, *const CBox, u64, *mut u64),
    /// Milestone M38: a segment folded on its high variables by an equality table (the batching's claims' tables).
    pub fold_high: unsafe extern "C" fn(*const c_void, u32, u64, u32, u32, *const u64, *mut u64),
    /// Milestone M38: R's combined column from its int8 copy.
    pub combine_int8: unsafe extern "C" fn(*mut u64, *const *const c_void, u32, u64, *const u64),
    /// Milestone M38: R's queried rows by int8 products.
    pub eq_split: unsafe extern "C" fn(*const u64, u32, u32, u32, *mut u64, *mut u64),
    pub planes: unsafe extern "C" fn(*const u64, u64, u32, *mut c_void),
    pub rows_int8: unsafe extern "C" fn(*const *const c_void, u32, u32, u32, u32, *const c_void, *const u64, *mut u64),
    #[allow(clippy::type_complexity)]
    pub rows_side: unsafe extern "C" fn(*const c_void, u32, u64, u64, u32, u32, u32, u32, *const u64, *const u64, *mut u64),
    /// Milestone M38: the uses counted, added in the table's memory.
    pub add_words: unsafe extern "C" fn(*mut u64, *const u64, u64),
    /// Milestone M39: the witness of Llama 3's form of the rotated template (`include/card/lwitness.cuh`), its
    /// products by int8 products; and those products alone, for the tests.
    pub wl_rms: WitFn,
    pub wl_linear: WitFn,
    pub wl_qkv: WitFn,
    pub wl_rotate: WitFn,
    pub wl_scores: WitFn,
    pub wl_mix: WitFn,
    pub wl_quant_at: WitFn,
    pub wl_gated: WitFn,
    pub wl_embed: WitFn,
    pub wl_gemm_test: WitFn,
    /// Milestone M41: the claims' tables of the batching for one column, and their weights (`CCTab`;
    /// include/card/batching.cuh), in place of a `fold_high`, an `eq_table` and an `add_eq` a claim.
    pub claim_tables: unsafe extern "C" fn(*const c_void, u32, *const CCTab),
}

/// The host's build of the table.
pub fn host() -> &'static Table {
    // SAFETY: the C side returns a pointer to a table of static storage, of the size checked here.
    unsafe {
        assert_eq!(card_table_size() as usize, core::mem::size_of::<Table>(), "the C table is the Rust one");
        assert_eq!(card_wit_size() as usize, core::mem::size_of::<CWit>(), "the C operation is the Rust one");
        &*cardh_table()
    }
}

/// The host's table fills each buffer with a pattern when it is made and again when it is freed, as a card's memory
/// holds what was there before: a pass that reads what it never wrote then differs on the host too. For the tests.
pub fn host_poison(on: bool) {
    // SAFETY: sets a flag of the host's build.
    unsafe { cardh_poison(on as u32) }
}

/// The card's build of the table (NVIDIA's compiler, a card).
#[cfg(feature = "cuda")]
pub fn card() -> &'static Table {
    // SAFETY: as `host`; the card's build has the same table.
    unsafe { &*cardd_table() }
}

/// The card's name and its memory in bytes; with no card, a word saying so and 0.
pub fn info() -> (String, u64) {
    #[cfg(feature = "cuda")]
    {
        let mut name = [0u8; 256];
        // SAFETY: the C side writes at most 256 bytes, ending with a zero.
        let bytes = unsafe { cardd_info(name.as_mut_ptr(), name.len() as u64) };
        let end = name.iter().position(|&b| b == 0).unwrap_or(name.len());
        (String::from_utf8_lossy(&name[..end]).into_owned(), bytes)
    }
    #[cfg(not(feature = "cuda"))]
    {
        ("none".to_string(), 0)
    }
}

/// The most memory the card's passes held at once, in bytes (the pool's high mark; the encoder's tables, a few
/// hundred MB, besides): 0 with no card.
pub fn peak() -> u64 {
    #[cfg(feature = "cuda")]
    {
        // SAFETY: no arguments.
        unsafe { cardd_peak() }
    }
    #[cfg(not(feature = "cuda"))]
    {
        0
    }
}

/// The card's memory as a session of `tensor card-session` reads it just before SP1's server starts (milestone M40),
/// in bytes; every figure 0 with no card.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CardMemory {
    /// The pool of the passes' buffers: its reserved memory before the card was given back, and after.
    pub pool_before: u64,
    pub pool_after: u64,
    /// The table's own buffers freed: the encoders' tables and the scratch memory (`cuda/card.cu`).
    pub own_freed: u64,
    /// The card's free memory then, and its whole memory: every process's use, as `nvidia-smi` gives it.
    pub free: u64,
    pub total: u64,
}

/// The card's memory now; with `give_back`, the card given back first (milestone M40, `CARD_SP1=after`): the table's
/// own buffers freed and the pool trimmed to nothing, so that another process (SP1's GPU server) can have it. A
/// later call of the table makes again what it needs. With no card, nothing to give back: zeros.
pub fn card_memory(give_back: bool) -> CardMemory {
    #[cfg(feature = "cuda")]
    {
        let mut out = [0u64; 5];
        // SAFETY: the C side writes five words.
        unsafe { cardd_card_memory(give_back as u32, out.as_mut_ptr()) };
        CardMemory { pool_before: out[0], pool_after: out[1], own_freed: out[2], free: out[3], total: out[4] }
    }
    #[cfg(not(feature = "cuda"))]
    {
        let _ = give_back;
        CardMemory::default()
    }
}

/// Waits for the card's work; nothing with no card.
pub fn sync() {
    #[cfg(feature = "cuda")]
    // SAFETY: no arguments.
    unsafe {
        cardd_sync()
    };
}

/// Makes the table's first allocation, which on a card sets up its context, and waits for it.
pub fn warm(t: &'static Table) {
    // SAFETY: an allocation of 8 bytes, freed at once.
    unsafe {
        let p = (t.alloc)(8);
        (t.free)(p);
    }
    #[cfg(feature = "cuda")]
    // SAFETY: no arguments.
    unsafe {
        cardd_sync()
    };
}
