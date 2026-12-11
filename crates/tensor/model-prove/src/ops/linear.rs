//! The linear layer's witness (`tensor_model::ops::linear`): an activation's quantisation, a product with an int8
//! matrix, its output as the products' outputs, and the queries', keys' and values' requantisation.
use intgpt2_model::consts as spec;
use intgpt2_model::prim::bitlen;
use intgpt2_model::product::linear_rows;
use intgpt2_model::weights::Layer;
use intgpt2_model::Model as IntModel;
use rayon::prelude::*;
use tensor_full::block::{self as fb, prod, qkv, qrow};
use crate::rotary::RW;
use tensor_model::gpt2::{bd, Model};
use tensor_model::rotary::{rd, rp, Model as RModel};
use tensor_verify::field::Gl;
use crate::store::zeros;

#[allow(unused_imports)]
use crate::witness::*;

/// The columns of Quantise in a domain of elements.
#[derive(Clone, Copy)]
pub(crate) struct QCols {
    pub(crate) uq: usize,
    pub(crate) cell: usize,
    pub(crate) f: usize,
    pub(crate) mark: usize,
    pub(crate) mv: usize,
}

/// Quantise of row `t` (`SPEC-0003`, 4.4): `vals` the row's `n` values. Writes the elements' cells in domain
/// `del` (row `t` at places `j + 2^width_log t`) and the row's in domain `drow`, whose next product's shift is
/// `k`; returns the activations and the shift.
#[allow(clippy::too_many_arguments)]
pub(crate) fn quantise(w: &mut Wr, drow: usize, del: usize, q: QCols, t: usize, width_log: u32, vals: &[i64], bits: u32, k: u32) -> (Vec<i64>, u32) {
    let n = vals.len();
    let mx = vals.iter().map(|v| v.unsigned_abs()).max().unwrap_or(0);
    let s = bitlen(mx).saturating_sub(bits).min(spec::SHIFT_CAP);
    assert!(s as u64 <= fb::S_MAX, "witness: a row needs a shift of {s}, above {}", fb::S_MAX);
    let mark = vals.iter().position(|v| v.unsigned_abs() == mx).expect("a row has a largest value");
    let sign: i64 = if vals[mark] < 0 { -1 } else { 1 };
    let amax = (1i64 << bits) - 1;
    let mut acts = Vec::with_capacity(n);
    for (j, &v) in vals.iter().enumerate() {
        let at = j + (t << width_log);
        let out = w.round(del, q.uq, at, v as i128, s);
        assert!(out.abs() <= 1 << bits, "witness: Quantise beyond its bound");
        let (a, fl) = clamp(out, amax);
        w.set(del, q.cell, at, a + amax);
        w.set(del, q.f, at, fl);
        w.set(del, q.mark, at, (j == mark) as i64);
        w.set(del, q.mv, at, if j == mark { v } else { 0 });
        acts.push(a);
    }
    w.setu(drow, qrow::S, t, s as u64);
    w.row(drow, qrow::G, t, s);
    w.setu(drow, qrow::LIM, t, fb::S_MAX - s as u64);
    w.set(drow, qrow::SG, t, sign);
    w.cells(drow, qrow::LB, t, sign as i128 * vals[mark] as i128 - ((1i128 << bits) * half_of(s)), &qrow::LB_W);
    w.setu(drow, qrow::SN, t, (k - s) as u64);
    w.row(drow, qrow::GN, t, k - s);
    (acts, s)
}

/// The sizes of a row's entries summed, below which crates/model's 32-bit rows give the row's sums as they are: a
/// weight is at most 128 in size, so no sum of such a row, whole or partial, reaches 2^31.
pub(crate) const ROW_32: u64 = 1 << 24;

/// `y[t][o] = sum_i w[o][i] a[t][i]`, `w` int8 of `rows` outputs and `n` inputs, as crates/model's
/// `linear_rows`, and by it where 32 bits hold the row's sums ([`ROW_32`], milestone M26: the compiler makes
/// vector instructions of its loop and not of the 64-bit one); the 64-bit sums otherwise. The same integers
/// either way.
pub(crate) fn linear(w: &[u8], rows: usize, n: usize, a: &[i64]) -> Vec<i64> {
    let tn = a.len() / n;
    let mut y = vec![0i64; tn * rows];
    y.par_chunks_mut(rows).enumerate().for_each_init(
        || (vec![0i32; n], vec![0i32; rows]),
        |(a32, y32), (t, yr)| {
            let ar = &a[t * n..(t + 1) * n];
            if ar.iter().map(|v| v.unsigned_abs()).sum::<u64>() < ROW_32 {
                for (dst, &v) in a32.iter_mut().zip(ar) {
                    *dst = v as i32;
                }
                linear_rows(w, rows, n, a32, y32);
                for (dst, &v) in yr.iter_mut().zip(y32.iter()) {
                    *dst = v as i64;
                }
            } else {
                linear_wide(w, n, ar, yr);
            }
        },
    );
    y
}

/// A row of [`linear`] in 64 bits.
pub(crate) fn linear_wide(w: &[u8], n: usize, ar: &[i64], yr: &mut [i64]) {
    for (o, dst) in yr.iter_mut().enumerate() {
        let wr = &w[o * n..(o + 1) * n];
        *dst = wr.iter().zip(ar).map(|(&wv, &av)| wv as i8 as i64 * av).sum();
    }
}

/// A product's output over its domain's places: entry `(j, t)` at `j + 2^width_log t`, zero beyond `n`.
pub(crate) fn y_seg(y: &[i64], n: usize, width_log: u32, tn: usize) -> Vec<Gl> {
    let mut out = zeros(tn << width_log);
    for t in 0..tn {
        for j in 0..n {
            out[j + (t << width_log)] = Gl::from_i64(y[t * n + j]);
        }
    }
    out
}

/// Steps 3, 4 and 5 of block `l` (`SPEC-0003`, 4.4): product 1, the queries, keys and values of the first norm's
/// output `a1` (its rows' shifts `s1`), requantised, biased and clamped. Returns the three, each over `(j, t)`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn qkv(w: &mut Wr, tm: &Model, im: &IntModel, l: usize, a1: &[i64], s1: &[u32], ys: &mut Outs) -> Vec<Vec<i64>> {
    let s = &tm.sizes;
    let layer: &Layer = &im.w.layers[l];
    let dm = &tm.at.blocks[l];
    let pr = &tm.at.bprod[l];
    let lt = tm.dims.log_t;
    let bdims = s.block(lt, 0);
    let dl = s.d_log();
    let (tn, d) = (1usize << lt, s.d);
    let qkm = bdims.qk_max() as i64;
    // 3, 4, 5. Product 1: the queries, keys and values, requantised, biased and clamped.
    let y = linear(layer.attn_w, 3 * d, d, &a1);
    let mut qkv_vals: Vec<Vec<i64>> = Vec::with_capacity(3);
    for which in 0..3 {
        let dd = dm[bd::Q + which];
        let bound = if which == 2 { spec::V_MAX } else { qkm };
        let (m, bias) = (&layer.attn_m[which * d..(which + 1) * d], &layer.attn_b[which * d..(which + 1) * d]);
        let mut yv_all = vec![0i64; tn * d];
        let mut vals = vec![0i64; tn << dl];
        for t in 0..tn {
            let sn = layer.attn_k - s1[t];
            for j in 0..d {
                let at = j + (t << dl);
                let yv = y[t * 3 * d + which * d + j];
                yv_all[t * d + j] = yv;
                let r = w.round(dd, qkv::U, at, yv as i128 * m[j] as i128, sn) + bias[j] as i64;
                let (o, fl) = clamp(r, bound);
                w.set(dd, qkv::CELL, at, o + bound);
                w.set(dd, qkv::F, at, fl);
                vals[at] = o;
            }
        }
        ys.push((pr[prod::Q + which], y_seg(&yv_all, d, dl, tn)));
        qkv_vals.push(vals);
    }
    qkv_vals
}

// The decoders with rotated queries and keys (milestone M29, `tensor_model::rotary`): a head's entries `(i, b)`, `c
// = b half + i`, a domain's padding where `i` is past `half`.

/// Quantise of row `t` as [`quantise`], its elements at the places `places` of the row (row `t` at `2^row_log t`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn quantise_at(w: &mut Wr, drow: usize, del: usize, q: QCols, t: usize, row_log: u32, places: &[usize], vals: &[i64], bits: u32, k: u32) -> (Vec<i64>, u32) {
    let mx = vals.iter().map(|v| v.unsigned_abs()).max().unwrap_or(0);
    let s = bitlen(mx).saturating_sub(bits).min(spec::SHIFT_CAP);
    assert!(s as u64 <= fb::S_MAX, "witness: a row needs a shift of {s}, above {}", fb::S_MAX);
    let mark = vals.iter().position(|v| v.unsigned_abs() == mx).expect("a row has a largest value");
    let sign: i64 = if vals[mark] < 0 { -1 } else { 1 };
    let amax = (1i64 << bits) - 1;
    let mut acts = Vec::with_capacity(vals.len());
    for (j, &v) in vals.iter().enumerate() {
        let at = places[j] + (t << row_log);
        let out = w.round(del, q.uq, at, v as i128, s);
        assert!(out.abs() <= 1 << bits, "witness: Quantise beyond its bound");
        let (a, fl) = clamp(out, amax);
        w.set(del, q.cell, at, a + amax);
        w.set(del, q.f, at, fl);
        w.set(del, q.mark, at, (j == mark) as i64);
        w.set(del, q.mv, at, if j == mark { v } else { 0 });
        acts.push(a);
    }
    w.setu(drow, qrow::S, t, s as u64);
    w.row(drow, qrow::G, t, s);
    w.setu(drow, qrow::LIM, t, fb::S_MAX - s as u64);
    w.set(drow, qrow::SG, t, sign);
    w.cells(drow, qrow::LB, t, sign as i128 * vals[mark] as i128 - ((1i128 << bits) * half_of(s)), &qrow::LB_W);
    w.setu(drow, qrow::SN, t, (k - s) as u64);
    w.row(drow, qrow::GN, t, k - s);
    (acts, s)
}

/// The place of a head's entry `c` in a row of heads, `(i, b, head)`: `i + 2^hf b + 2^(hf + 1) head`.
pub(crate) fn entry(c: usize, head: usize, half: usize, hf: u32) -> usize {
    (c % half) + ((c / half) << hf) + (head << (hf + 1))
}

/// Product 1's outputs of block `l` (`y`, rows of `r1`) over the domains of the queries `(i, b, t, h)`, keys `(i, b,
/// t, g)` and values `(i, b, g, t)`, and `ATTN_M`'s query and key parts at the queries' and keys' places; zero at the
/// padding.
pub(crate) fn r_outputs1(tm: &RModel, rw: &RW, l: usize, y: &[i64], ys: &mut Outs) {
    let s = &tm.sizes;
    let layer = &rw.layers[l];
    let pr = &tm.at.bprod[l];
    let lt = tm.dims.log_t;
    let (tn, dh, half, hf) = (1usize << lt, s.dh, s.half(), s.hf_log());
    let (ci, hl, gl) = (hf + 1, s.h_log(), s.g_log());
    let r1 = (s.heads + 2 * s.kv_heads) * dh;
    let (hq, g) = (s.heads, s.kv_heads);
    // (heads, the first head's row, the heads' bits): the queries', the keys'.
    for (n_h, first, nl, py, pm) in [(hq, 0, hl, rp::Q, rp::MQ), (g, hq, gl, rp::K, rp::MK)] {
        let mut out = zeros(1usize << (ci + lt + nl));
        let mut m = zeros(1usize << (ci + lt + nl));
        for t in 0..tn {
            for h in 0..n_h {
                for c in 0..dh {
                    let row = (first + h) * dh + c;
                    let at = (c % half) + ((c / half) << hf) + (t << ci) + (h << (ci + lt));
                    out[at] = Gl::from_i64(y[t * r1 + row]);
                    m[at] = Gl::from_i64(layer.attn_m[row] as i64);
                }
            }
        }
        ys.push((pr[py], out));
        ys.push((pr[pm], m));
    }
    let mut out = zeros(1usize << (ci + gl + lt));
    for t in 0..tn {
        for h in 0..g {
            for c in 0..dh {
                let at = (c % half) + ((c / half) << hf) + (h << ci) + (t << (ci + gl));
                out[at] = Gl::from_i64(y[t * r1 + (hq + g + h) * dh + c]);
            }
        }
    }
    ys.push((pr[rp::V], out));
}

/// Block `l`'s values (`SPEC-0004`, 4.7, step 4): product 1's output `y` at the values' rows, requantised by
/// `ATTN_M` with the rows' shifts `s1` and clamped to `V_MAX`. Returns them head after head, each `T` rows of
/// `d_head`.
pub(crate) fn r_values(w: &mut Wr, tm: &RModel, rw: &RW, l: usize, y: &[i64], s1: &[u32]) -> Vec<i64> {
    let s = &tm.sizes;
    let layer = &rw.layers[l];
    let dv = tm.at.blocks[l][rd::V];
    let lt = tm.dims.log_t;
    let (tn, dh, half, hf) = (1usize << lt, s.dh, s.half(), s.hf_log());
    let (ci, gl) = (hf + 1, s.g_log());
    let r1 = (s.heads + 2 * s.kv_heads) * dh;
    let first = (s.heads + s.kv_heads) * dh;
    let bound = fb::V_MAX as i64;
    let mut out = vec![0i64; s.kv_heads * tn * dh];
    for t in 0..tn {
        let sn = layer.attn_k - s1[t];
        for h in 0..s.kv_heads {
            for c in 0..dh {
                let row = first + h * dh + c;
                let at = (c % half) + ((c / half) << hf) + (h << ci) + (t << (ci + gl));
                let r = w.round(dv, qkv::U, at, y[t * r1 + row] as i128 * layer.attn_m[row] as i128, sn);
                let (o, fl) = clamp(r, bound);
                w.set(dv, qkv::CELL, at, o + bound);
                w.set(dv, qkv::F, at, fl);
                out[(h * tn + t) * dh + c] = o;
            }
        }
    }
    out
}

/// Llama 3's queries (with `keys`, its keys) of block `l` before their rotation (milestone M30, `SPEC-0005`, 4.7,
/// step 3): product 1's output `y` at their rows, requantised by `ATTN_M` with the rows' shifts `s1` and clamped to
/// the queries' bound, each cell the value plus the bound (tensor-full's `Qkv`, as [`r_values`]). Returns them head
/// after head, each `T` rows of `d_head`.
pub(crate) fn r_qk(w: &mut Wr, tm: &RModel, rw: &RW, l: usize, keys: bool, y: &[i64], s1: &[u32]) -> Vec<i64> {
    let s = &tm.sizes;
    let layer = &rw.layers[l];
    let (n_h, first, de) = if keys { (s.kv_heads, s.heads, rd::K) } else { (s.heads, 0, rd::Q) };
    let dq = tm.at.blocks[l][de];
    let lt = tm.dims.log_t;
    let (tn, dh, half, hf) = (1usize << lt, s.dh, s.half(), s.hf_log());
    let ci = hf + 1;
    let r1 = (s.heads + 2 * s.kv_heads) * dh;
    let bound = s.qk_max() as i64;
    let mut out = vec![0i64; n_h * tn * dh];
    for t in 0..tn {
        let sn = layer.attn_k - s1[t];
        for h in 0..n_h {
            for c in 0..dh {
                let row = (first + h) * dh + c;
                let at = (c % half) + ((c / half) << hf) + (t << ci) + (h << (ci + lt));
                let r = w.round(dq, qkv::U, at, y[t * r1 + row] as i128 * layer.attn_m[row] as i128, sn);
                let (o, fl) = clamp(r, bound);
                w.set(dq, qkv::CELL, at, o + bound);
                w.set(dq, qkv::F, at, fl);
                out[(h * tn + t) * dh + c] = o;
            }
        }
    }
    out
}
