//! The time of each of a table's functions, for the record of where a card's time goes (milestone M22). [`timed`]
//! gives a table whose every function calls the table it wraps, waits for the card's work when asked to (a card's
//! functions return once their work is queued, so without the wait a function's time is the time of whichever
//! later call waits for it), and adds the time to the function's total under the scope the engine set
//! ([`scope`]). The functions and their arguments are the wrapped table's, so the proof is the same word for word
//! (tests/engine.rs). One table is wrapped in a process. No security claim.
use core::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::OnceLock;
use std::time::Instant;

use crate::{CBind, CBox, CCTab, CCounts, CGather, CLIn, CPerm, CWit, CZIn, CardKind, Table};

/// The table's functions, in its order.
pub const FUNCS: [&str; 66] = ["alloc", "free", "put", "get", "copy", "fill2", "widen", "narrow", "fold", "fold_base", "eq_table", "add_eq", "add_at", "up", "gkr_round", "product_round", "product_round_base", "zero_round", "leaves", "encode", "encode2", "sha_init", "sha_rows", "axpy_base", "fold_layer", "gather", "gather_in", "collect", "zero", "tree_perm", "tree_rows", "tree_pairs", "tree_nodes",
    "w_shifts", "w_linear", "w_norm", "w_quantise", "w_requant", "w_scores", "w_weights", "w_mix", "w_residual", "w_gelu", "w_embed", "w_shifted", "w_logits",
    "pack", "bind", "fold_high", "combine_int8", "eq_split", "planes", "rows_int8", "rows_side", "add_words",
    "wl_rms", "wl_linear", "wl_qkv", "wl_rotate", "wl_scores", "wl_mix", "wl_quant_at", "wl_gated", "wl_embed", "wl_gemm_test",
    "claim_tables"];

/// The scopes the engine sets: the witness's count, then the prover's phases as `tensor_model_prove::prover::PHASES`
/// names them, the two openings together; last the products' sumchecks, on the table under the memory of milestone
/// M38 (`CardEngine::memory`).
pub const SCOPES: [&str; 8] = ["witness", "commitment", "trees' leaves", "lookup arguments", "zero-checks", "batching", "openings", "products"];

static INNER: OnceLock<&'static Table> = OnceLock::new();
static WAIT: AtomicBool = AtomicBool::new(false);
static SCOPE: AtomicUsize = AtomicUsize::new(0);
#[allow(clippy::declare_interior_mutable_const)]
const ZERO: AtomicU64 = AtomicU64::new(0);
static NANOS: [AtomicU64; SCOPES.len() * FUNCS.len()] = [ZERO; SCOPES.len() * FUNCS.len()];
static CALLS: [AtomicU64; SCOPES.len() * FUNCS.len()] = [ZERO; SCOPES.len() * FUNCS.len()];

fn inner() -> &'static Table {
    INNER.get().expect("a table is wrapped before its functions are called")
}

#[inline(always)]
fn done(f: usize, from: Instant) {
    if WAIT.load(Relaxed) {
        crate::sync();
    }
    let k = SCOPE.load(Relaxed) * FUNCS.len() + f;
    NANOS[k].fetch_add(from.elapsed().as_nanos() as u64, Relaxed);
    CALLS[k].fetch_add(1, Relaxed);
}

/// The scope the next calls are counted under: an index of [`SCOPES`].
pub fn scope(s: usize) {
    SCOPE.store(s, Relaxed);
}

/// The scope set last (milestone M38: the engine's buffers' high mark by scope, `engine::bufs_by_scope`).
pub fn scope_now() -> usize {
    SCOPE.load(Relaxed)
}

/// Whether each function waits for the card's work before its time is taken.
pub fn wait(on: bool) {
    WAIT.store(on, Relaxed);
}

/// Sets every total to zero.
pub fn reset() {
    for k in 0..NANOS.len() {
        NANOS[k].store(0, Relaxed);
        CALLS[k].store(0, Relaxed);
    }
}

/// Each function's calls and seconds under each scope, those called at least once.
pub fn report() -> Vec<(&'static str, &'static str, u64, f64)> {
    let mut out = Vec::new();
    for (s, scope) in SCOPES.iter().enumerate() {
        for (f, func) in FUNCS.iter().enumerate() {
            let k = s * FUNCS.len() + f;
            let calls = CALLS[k].load(Relaxed);
            if calls > 0 {
                out.push((*scope, *func, calls, NANOS[k].load(Relaxed) as f64 / 1e9));
            }
        }
    }
    out
}

unsafe extern "C" fn p_alloc(a: u64) -> *mut c_void {
    let t0 = Instant::now();
    let out = (inner().alloc)(a);
    done(0, t0);
    out
}

unsafe extern "C" fn p_free(a: *mut c_void) {
    let t0 = Instant::now();
    let out = (inner().free)(a);
    done(1, t0);
    out
}

unsafe extern "C" fn p_put(a: *mut c_void, b: *const c_void, c: u64) {
    let t0 = Instant::now();
    let out = (inner().put)(a, b, c);
    done(2, t0);
    out
}

unsafe extern "C" fn p_get(a: *mut c_void, b: *const c_void, c: u64) {
    let t0 = Instant::now();
    let out = (inner().get)(a, b, c);
    done(3, t0);
    out
}

unsafe extern "C" fn p_copy(a: *mut c_void, b: *const c_void, c: u64) {
    let t0 = Instant::now();
    let out = (inner().copy)(a, b, c);
    done(4, t0);
    out
}

unsafe extern "C" fn p_fill2(a: *mut u64, b: u64, c: u64, d: u64) {
    let t0 = Instant::now();
    let out = (inner().fill2)(a, b, c, d);
    done(5, t0);
    out
}

unsafe extern "C" fn p_widen(a: *mut u64, b: *const c_void, c: u32, d: u64) {
    let t0 = Instant::now();
    let out = (inner().widen)(a, b, c, d);
    done(6, t0);
    out
}

unsafe extern "C" fn p_narrow(a: *mut u32, b: *const u64, c: u64) -> u32 {
    let t0 = Instant::now();
    let out = (inner().narrow)(a, b, c);
    done(7, t0);
    out
}

unsafe extern "C" fn p_fold(a: *const u64, b: u64, c: *const u64, d: *mut u64) {
    let t0 = Instant::now();
    let out = (inner().fold)(a, b, c, d);
    done(8, t0);
    out
}

unsafe extern "C" fn p_fold_base(a: *const c_void, b: u32, c: u64, d: *const u64, e: *mut u64) {
    let t0 = Instant::now();
    let out = (inner().fold_base)(a, b, c, d, e);
    done(9, t0);
    out
}

unsafe extern "C" fn p_eq_table(a: *const u64, b: u32, c: *mut u64) {
    let t0 = Instant::now();
    let out = (inner().eq_table)(a, b, c);
    done(10, t0);
    out
}

unsafe extern "C" fn p_add_eq(a: *mut u64, b: *const u64, c: u32, d: *const u64) {
    let t0 = Instant::now();
    let out = (inner().add_eq)(a, b, c, d);
    done(11, t0);
    out
}

unsafe extern "C" fn p_add_at(a: *mut u64, b: u64, c: *const u64) {
    let t0 = Instant::now();
    let out = (inner().add_at)(a, b, c);
    done(12, t0);
    out
}

unsafe extern "C" fn p_up(a: *const u64, b: *const u64, c: u64, d: *mut u64, e: *mut u64) {
    let t0 = Instant::now();
    let out = (inner().up)(a, b, c, d, e);
    done(13, t0);
    out
}

unsafe extern "C" fn p_gkr_round(a: *const u64, b: u64, c: *const u64, d: *const u64, e: *const u64, f: *const u64, g: *const u64, h: *mut u64) {
    let t0 = Instant::now();
    let out = (inner().gkr_round)(a, b, c, d, e, f, g, h);
    done(14, t0);
    out
}

unsafe extern "C" fn p_product_round(a: *const u64, b: *const u64, c: u64, d: *mut u64) {
    let t0 = Instant::now();
    let out = (inner().product_round)(a, b, c, d);
    done(15, t0);
    out
}

unsafe extern "C" fn p_product_round_base(a: *const c_void, b: u32, c: *const u64, d: u64, e: *mut u64) {
    let t0 = Instant::now();
    let out = (inner().product_round_base)(a, b, c, d, e);
    done(16, t0);
    out
}

unsafe extern "C" fn p_zero_round(a: *const CardKind, b: u32, c: *const CZIn, d: *const CZIn, e: *const u64, f: u64, g: u32, h: *const u64, i: u32, j: *const u64, k: *const u64, l: *mut u64) {
    let t0 = Instant::now();
    let out = (inner().zero_round)(a, b, c, d, e, f, g, h, i, j, k, l);
    done(17, t0);
    out
}

unsafe extern "C" fn p_leaves(a: *const CardKind, b: u32, c: *const CLIn, d: *const CLIn, e: u64, f: u32, g: *const u64, h: *const u64, i: *const u64, j: *const u64, k: *mut u64, l: *mut u64) {
    let t0 = Instant::now();
    let out = (inner().leaves)(a, b, c, d, e, f, g, h, i, j, k, l);
    done(18, t0);
    out
}

unsafe extern "C" fn p_encode(a: *const c_void, b: u32, c: u32, d: *mut u64) {
    let t0 = Instant::now();
    let out = (inner().encode)(a, b, c, d);
    done(19, t0);
    out
}

unsafe extern "C" fn p_encode2(a: *const u64, b: u32, c: *mut u64) {
    let t0 = Instant::now();
    let out = (inner().encode2)(a, b, c);
    done(20, t0);
    out
}

unsafe extern "C" fn p_sha_init(a: *mut u32, b: u64) {
    let t0 = Instant::now();
    let out = (inner().sha_init)(a, b);
    done(21, t0);
    out
}

unsafe extern "C" fn p_sha_rows(a: *mut u32, b: u32, c: *const *const u64, d: u32, e: u32, f: u64) {
    let t0 = Instant::now();
    let out = (inner().sha_rows)(a, b, c, d, e, f);
    done(22, t0);
    out
}

unsafe extern "C" fn p_axpy_base(a: *mut u64, b: *const c_void, c: u32, d: u64, e: *const u64) {
    let t0 = Instant::now();
    let out = (inner().axpy_base)(a, b, c, d, e);
    done(23, t0);
    out
}

unsafe extern "C" fn p_fold_layer(a: *const u64, b: u64, c: *const u64, d: *const u64, e: *mut u64) {
    let t0 = Instant::now();
    let out = (inner().fold_layer)(a, b, c, d, e);
    done(24, t0);
    out
}

unsafe extern "C" fn p_gather(a: *const u64, b: *const u64, c: u32, d: *mut u64) {
    let t0 = Instant::now();
    let out = (inner().gather)(a, b, c, d);
    done(25, t0);
    out
}

unsafe extern "C" fn p_gather_in(a: *const CGather, b: *const CBox, c: u64, d: *mut u64) {
    let t0 = Instant::now();
    let out = (inner().gather_in)(a, b, c, d);
    done(26, t0);
    out
}

unsafe extern "C" fn p_collect(a: *const CardKind, b: u32, c: *const CLIn, d: *const CLIn, e: u64, f: *const CCounts) -> u32 {
    let t0 = Instant::now();
    let out = (inner().collect)(a, b, c, d, e, f);
    done(27, t0);
    out
}

unsafe extern "C" fn p_zero(a: *mut u64, b: u64) {
    let t0 = Instant::now();
    let out = (inner().zero)(a, b);
    done(28, t0);
    out
}

unsafe extern "C" fn p_tree_perm(a: *const CPerm, b: *mut u32, c: u64) {
    let t0 = Instant::now();
    (inner().tree_perm)(a, b, c);
    done(29, t0);
}

unsafe extern "C" fn p_tree_rows(a: *const CPerm, b: *const u32, c: u64, d: *mut u32) {
    let t0 = Instant::now();
    (inner().tree_rows)(a, b, c, d);
    done(30, t0);
}

unsafe extern "C" fn p_tree_pairs(a: *const CPerm, b: *const u64, c: u64, d: u64, e: u64, f: *mut u32) {
    let t0 = Instant::now();
    (inner().tree_pairs)(a, b, c, d, e, f);
    done(31, t0);
}

unsafe extern "C" fn p_tree_nodes(a: *const CPerm, b: *const u32, c: u64, d: *mut u32) {
    let t0 = Instant::now();
    (inner().tree_nodes)(a, b, c, d);
    done(32, t0);
}

/// The wrappers of the witness's operations, all of one signature (milestone M36).
macro_rules! timed_witness {
    ($($name:ident, $func:ident, $k:expr;)*) => {$(
        unsafe extern "C" fn $name(a: *const CWit) {
            let t0 = Instant::now();
            (inner().$func)(a);
            done($k, t0);
        }
    )*};
}
timed_witness! {
    p_w_shifts, w_shifts, 33;
    p_w_linear, w_linear, 34;
    p_w_norm, w_norm, 35;
    p_w_quantise, w_quantise, 36;
    p_w_requant, w_requant, 37;
    p_w_scores, w_scores, 38;
    p_w_weights, w_weights, 39;
    p_w_mix, w_mix, 40;
    p_w_residual, w_residual, 41;
    p_w_gelu, w_gelu, 42;
    p_w_embed, w_embed, 43;
    p_w_shifted, w_shifted, 44;
    p_w_logits, w_logits, 45;
}

unsafe extern "C" fn p_pack(a: *mut c_void, b: *const u64, c: u32, d: u64) -> u64 {
    let t0 = Instant::now();
    let out = (inner().pack)(a, b, c, d);
    done(46, t0);
    out
}

unsafe extern "C" fn p_bind(a: *const CBind, b: *const CBox, c: u64, d: *mut u64) {
    let t0 = Instant::now();
    (inner().bind)(a, b, c, d);
    done(47, t0);
}

unsafe extern "C" fn p_fold_high(a: *const c_void, b: u32, c: u64, d: u32, e: u32, f: *const u64, g: *mut u64) {
    let t0 = Instant::now();
    (inner().fold_high)(a, b, c, d, e, f, g);
    done(48, t0);
}

unsafe extern "C" fn p_combine_int8(a: *mut u64, b: *const *const c_void, c: u32, d: u64, e: *const u64) {
    let t0 = Instant::now();
    (inner().combine_int8)(a, b, c, d, e);
    done(49, t0);
}

unsafe extern "C" fn p_eq_split(a: *const u64, b: u32, c: u32, d: u32, e: *mut u64, f: *mut u64) {
    let t0 = Instant::now();
    (inner().eq_split)(a, b, c, d, e, f);
    done(50, t0);
}

unsafe extern "C" fn p_planes(a: *const u64, b: u64, c: u32, d: *mut c_void) {
    let t0 = Instant::now();
    (inner().planes)(a, b, c, d);
    done(51, t0);
}

#[allow(clippy::too_many_arguments)]
unsafe extern "C" fn p_rows_int8(a: *const *const c_void, b: u32, c: u32, d: u32, e: u32, f: *const c_void, g: *const u64, h: *mut u64) {
    let t0 = Instant::now();
    (inner().rows_int8)(a, b, c, d, e, f, g, h);
    done(52, t0);
}

#[allow(clippy::too_many_arguments)]
unsafe extern "C" fn p_rows_side(a: *const c_void, b: u32, c: u64, d: u64, e: u32, f: u32, g: u32, h: u32, i: *const u64, j: *const u64, k: *mut u64) {
    let t0 = Instant::now();
    (inner().rows_side)(a, b, c, d, e, f, g, h, i, j, k);
    done(53, t0);
}

unsafe extern "C" fn p_add_words(a: *mut u64, b: *const u64, c: u64) {
    let t0 = Instant::now();
    (inner().add_words)(a, b, c);
    done(54, t0);
}

// Milestone M39: the witness of Llama 3's form.
timed_witness! {
    p_wl_rms, wl_rms, 55;
    p_wl_linear, wl_linear, 56;
    p_wl_qkv, wl_qkv, 57;
    p_wl_rotate, wl_rotate, 58;
    p_wl_scores, wl_scores, 59;
    p_wl_mix, wl_mix, 60;
    p_wl_quant_at, wl_quant_at, 61;
    p_wl_gated, wl_gated, 62;
    p_wl_embed, wl_embed, 63;
    p_wl_gemm_test, wl_gemm_test, 64;
}

unsafe extern "C" fn p_claim_tables(a: *const c_void, b: u32, c: *const CCTab) {
    let t0 = Instant::now();
    (inner().claim_tables)(a, b, c);
    done(65, t0);
}

static TIMED: Table = Table {
    alloc: p_alloc,
    free: p_free,
    put: p_put,
    get: p_get,
    copy: p_copy,
    fill2: p_fill2,
    widen: p_widen,
    narrow: p_narrow,
    fold: p_fold,
    fold_base: p_fold_base,
    eq_table: p_eq_table,
    add_eq: p_add_eq,
    add_at: p_add_at,
    up: p_up,
    gkr_round: p_gkr_round,
    product_round: p_product_round,
    product_round_base: p_product_round_base,
    zero_round: p_zero_round,
    leaves: p_leaves,
    encode: p_encode,
    encode2: p_encode2,
    sha_init: p_sha_init,
    sha_rows: p_sha_rows,
    axpy_base: p_axpy_base,
    fold_layer: p_fold_layer,
    gather: p_gather,
    gather_in: p_gather_in,
    collect: p_collect,
    zero: p_zero,
    tree_perm: p_tree_perm,
    tree_rows: p_tree_rows,
    tree_pairs: p_tree_pairs,
    tree_nodes: p_tree_nodes,
    w_shifts: p_w_shifts,
    w_linear: p_w_linear,
    w_norm: p_w_norm,
    w_quantise: p_w_quantise,
    w_requant: p_w_requant,
    w_scores: p_w_scores,
    w_weights: p_w_weights,
    w_mix: p_w_mix,
    w_residual: p_w_residual,
    w_gelu: p_w_gelu,
    w_embed: p_w_embed,
    w_shifted: p_w_shifted,
    w_logits: p_w_logits,
    pack: p_pack,
    bind: p_bind,
    fold_high: p_fold_high,
    combine_int8: p_combine_int8,
    eq_split: p_eq_split,
    planes: p_planes,
    rows_int8: p_rows_int8,
    rows_side: p_rows_side,
    add_words: p_add_words,
    wl_rms: p_wl_rms,
    wl_linear: p_wl_linear,
    wl_qkv: p_wl_qkv,
    wl_rotate: p_wl_rotate,
    wl_scores: p_wl_scores,
    wl_mix: p_wl_mix,
    wl_quant_at: p_wl_quant_at,
    wl_gated: p_wl_gated,
    wl_embed: p_wl_embed,
    wl_gemm_test: p_wl_gemm_test,
    claim_tables: p_claim_tables,
};

/// `table` with every function timed. Panics if another table was wrapped before.
pub fn timed(table: &'static Table) -> &'static Table {
    let held = INNER.get_or_init(|| table);
    assert!(core::ptr::eq(*held, table), "one table is wrapped in a process");
    &TIMED
}
