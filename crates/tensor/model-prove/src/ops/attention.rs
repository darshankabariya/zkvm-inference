//! The attention's witness (`tensor_model::ops::attention`): the scores, the weights from `EXP`, the weights times
//! the values, quantised.
use intgpt2_model::consts as spec;
use intgpt2_model::product::dot;
use intgpt2_model::weights::Layer;
use intgpt2_model::Model as IntModel;
use rayon::prelude::*;
use intgemma3_model::Model as GModel;
use tensor_full::block::{self as fb, head, mix, prod, scores, srow};
use tensor_model::gpt2::{bd, Model};
use tensor_model::rotary::{rd, rp, Model as RModel};
use tensor_verify::field::Gl;
use crate::store::zeros;

#[allow(unused_imports)]
use crate::witness::*;
use super::linear::{entry, quantise, quantise_at, QCols};

/// Steps 6 to 10 of block `l` (`SPEC-0003`, 4.6): each head's shift, product 2 (the scores of the queries `qv`
/// and keys `kv`), each row's attention weights, product 3 (the weights times the values `vv`) and its
/// quantisation. Returns the quantised output and its rows' shifts.
#[allow(clippy::too_many_arguments)]
pub(crate) fn attention(w: &mut Wr, tm: &Model, im: &IntModel, l: usize, qv: &[i64], kv: &[i64], vv: &[i64], ys: &mut Outs) -> (Vec<i64>, Vec<u32>) {
    let s = &tm.sizes;
    let layer: &Layer = &im.w.layers[l];
    let dm = &tm.at.blocks[l];
    let pr = &tm.at.bprod[l];
    let lt = tm.dims.log_t;
    let bdims = s.block(lt, 0);
    let (dl, dhl) = (s.d_log(), s.dh_log);
    let (tn, d, heads, dh) = (1usize << lt, s.d, s.heads, 1usize << dhl);
    let bits_d = bdims.bits_d();
    let qkm = bdims.qk_max() as i64;
    // 6. The heads' shifts.
    for h in 0..heads {
        w.setu(dm[bd::HEADS], head::S, h, layer.score_k[h] as u64);
        w.row(dm[bd::HEADS], head::G, h, layer.score_k[h]);
    }

    // 7, 8. Product 2, the scores, and the attention weights of each row (`SPEC-0003`, 4.6). The product's
    // output at a head beyond the last is that of the columns' zeros less their offset: 2^dh_log qk_max^2.
    let sl = 2 * lt + s.h_log();
    let pad = Gl::from_i64((dh as i64) * qkm * qkm);
    let mut sy = zeros(1usize << sl);
    // crates/model's 32-bit `dot` where 32 bits hold every sum of a head's `dh` products (milestone M26), the 64-bit
    // sums otherwise: the same integers.
    let largest = |v: &[i64]| v.iter().map(|x| x.unsigned_abs()).max().unwrap_or(0) as u128;
    let narrow = largest(qv) * largest(kv) * (dh as u128) < 1 << 31;
    let as32 = |v: &[i64]| if narrow { v.iter().map(|&x| x as i32).collect::<Vec<i32>>() } else { Vec::new() };
    let (q32, k32) = (as32(qv), as32(kv));
    sy.par_chunks_mut(tn).enumerate().for_each(|(rh, out)| {
        let (r, h) = (rh % tn, rh / tn);
        if h >= heads {
            out.fill(pad);
            return;
        }
        let of = |v: usize| (v << dl) + h * dh..(v << dl) + (h + 1) * dh;
        if narrow {
            let q = &q32[of(r)];
            for (j, dst) in out.iter_mut().enumerate() {
                *dst = Gl::from_i64(dot(q, &k32[of(j)]) as i64);
            }
        } else {
            let q = &qv[of(r)];
            for (j, dst) in out.iter_mut().enumerate() {
                *dst = Gl::from_i64(q.iter().zip(&kv[of(j)]).map(|(a, b)| a * b).sum());
            }
        }
    });
    let n_exp = s.n_exp as i64;
    let exp = &im.w.exp;
    let (dsc, dsr, zcol) = (dm[bd::SCORES], dm[bd::SROW], tm.zmax[l]);
    let mut pw: Vec<Vec<i64>> = vec![vec![0i64; tn * tn]; heads];
    for h in 0..heads {
        let (mh, kh) = (layer.score_m[h] as i64, layer.score_k[h]);
        for r in 0..tn {
            let rh = r + tn * h;
            let mut z = vec![0i64; r + 1];
            for (j, zj) in z.iter_mut().enumerate() {
                let at = j + tn * r + tn * tn * h;
                let sv = sy[at].to_i64();
                *zj = w.round(dsc, scores::U, at, sv as i128 * mh as i128, kh);
            }
            let zmax = *z.iter().max().expect("a row has a position");
            w.put(zcol, rh, Gl::from_i64(zmax));
            let mark = z.iter().position(|&v| v == zmax).expect("the largest is in the row");
            let mut es = vec![0i64; r + 1];
            for (j, e) in es.iter_mut().enumerate() {
                let at = j + tn * r + tn * tn * h;
                let dist = zmax - z[j];
                let o = (dist >= n_exp) as i64;
                w.set(dsc, scores::O, at, o);
                w.cells(dsc, scores::DC, at, (dist - o * n_exp) as i128, &scores::DC_W);
                *e = if o == 1 { 0 } else { exp[dist as usize] as i64 };
                w.set(dsc, scores::E, at, *e);
                w.set(dsc, scores::MARK, at, (j == mark) as i64);
            }
            let total: i64 = es.iter().sum();
            let inv = (1i64 << 62) / total;
            for (j, &e) in es.iter().enumerate() {
                let at = j + tn * r + tn * tn * h;
                let p = (e as i128 * inv as i128) >> (62 - spec::P_BITS);
                w.setu(dsc, scores::P0, at, (p & 0xFFFF) as u64);
                w.setu(dsc, scores::P1, at, (p >> 16) as u64);
                w.cells(dsc, scores::REM, at, e as i128 * inv as i128 - (p << (62 - spec::P_BITS)), &scores::REM_W);
                pw[h][r * tn + j] = p as i64;
            }
            w.set(dsr, srow::INV, rh, inv);
            w.cells(dsr, srow::IC, rh, inv as i128 - 1, &srow::IC_W);
            let i1 = (inv - 1) >> 16;
            w.cells(dsr, srow::P1, rh, i1 as i128 * total as i128, &srow::P1_W);
            let rr = (1i128 << 62) - inv as i128 * total as i128;
            w.cells(dsr, srow::R4, rh, rr, &srow::R4_W);
            w.cells(dsr, srow::R4B, rh, total as i128 - 1 - rr, &srow::R4_W);
        }
    }
    ys.push((pr[prod::SCORES], sy));

    // 9, 10. Product 3, the attention's output, and Quantise.
    let mut o = vec![0i64; tn << dl];
    // Position after position, each position's values side by side, as crates/model's `mix_row` goes (milestone
    // M26: the same sums as going value after value over the positions, which reads the values far apart).
    o.par_chunks_mut(1 << dl).enumerate().for_each(|(r, out)| {
        for h in 0..heads {
            let acc = &mut out[h * dh..(h + 1) * dh];
            for j in 0..=r {
                let p = pw[h][r * tn + j];
                if p != 0 {
                    let v = &vv[(j << dl) + h * dh..(j << dl) + (h + 1) * dh];
                    for (dst, &x) in acc.iter_mut().zip(v) {
                        *dst += p * x;
                    }
                }
            }
        }
    });
    ys.push((pr[prod::MIX], o.iter().map(|&v| Gl::from_i64(v)).collect()));
    let qm = QCols { uq: mix::UQ, cell: mix::CELL, f: mix::F, mark: mix::MARK, mv: mix::MV };
    let mut a_mix = Vec::with_capacity(tn * d);
    let mut s_mix = Vec::with_capacity(tn);
    for t in 0..tn {
        let (a, sq) = quantise(w, dm[bd::MIXR], dm[bd::MIX], qm, t, dl, &o[t << dl..(t << dl) + d], bits_d, layer.proj_k);
        a_mix.extend(a);
        s_mix.push(sq);
    }
    (a_mix, s_mix)
}

// The decoders with rotated queries and keys (milestone M29, `tensor_model::rotary`): a key-value head shared by
// `heads / kv_heads` query heads, the sliding window of a local block, the output over `(i, b, h)`.

/// Steps 5 to 7 of block `l` (`SPEC-0004`, 4.7): each head's shift, product 2 (the scores of the rotated queries
/// `qr` and keys `kr`), each row's weights over the positions of its window, product 3 (the weights times the values
/// `vv`) and its quantisation. `qr`, `kr` and `vv` head after head, each `T` rows of `d_head`. Returns the quantised
/// output, its rows of `n_head d_head` in crates/gemma3's order (`h d_head + c`), and the rows' shifts.
#[allow(clippy::too_many_arguments)]
pub(crate) fn r_attention(w: &mut Wr, tm: &RModel, gm: &GModel, l: usize, qr: &[i64], kr: &[i64], vv: &[i64], ys: &mut Outs) -> (Vec<i64>, Vec<u32>) {
    let s = &tm.sizes;
    let layer = &gm.w.layers[l];
    let dm = &tm.at.blocks[l];
    let pr = &tm.at.bprod[l];
    let lt = tm.dims.log_t;
    let (tn, heads, dh, half, hf) = (1usize << lt, s.heads, s.dh, s.half(), s.hf_log());
    let (ci, hl) = (hf + 1, s.h_log());
    let al = ci + hl;
    let group = heads / s.kv_heads;
    for h in 0..heads {
        w.setu(dm[rd::HEADS], head::S, h, layer.score_k[h] as u64);
        w.row(dm[rd::HEADS], head::G, h, layer.score_k[h]);
    }

    // Product 2 at every pair of positions, as the statement's domain has them: the query's head's key head is its
    // top bits.
    let mut sy = zeros(1usize << (2 * lt + hl));
    sy.par_chunks_mut(tn).enumerate().for_each(|(rh, out)| {
        let (r, h) = (rh % tn, rh / tn);
        let q = &qr[(h * tn + r) * dh..(h * tn + r + 1) * dh];
        let g = h / group;
        for (j, dst) in out.iter_mut().enumerate() {
            let k = &kr[(g * tn + j) * dh..(g * tn + j + 1) * dh];
            *dst = Gl::from_i64(q.iter().zip(k).map(|(a, b)| a * b).sum());
        }
    });
    let n_exp = s.n_exp as i64;
    let exp = &gm.w.exp;
    let (dsc, dsr, zcol) = (dm[rd::SCORES], dm[rd::SROW], tm.zmax[l]);
    let window = if s.is_local(l) { s.window } else { usize::MAX };
    let mut pw: Vec<Vec<i64>> = vec![vec![0i64; tn * tn]; heads];
    for h in 0..heads {
        let (mh, kh) = (layer.score_m[h] as i64, layer.score_k[h]);
        for r in 0..tn {
            let rh = r + tn * h;
            // A local block's row looks at its window, `r + 1 - window` to `r` (crates/gemma3's `lo`).
            let lo = (r + 1).saturating_sub(window);
            let mut z = vec![0i64; r + 1 - lo];
            for (k, zj) in z.iter_mut().enumerate() {
                let at = (lo + k) + tn * r + tn * tn * h;
                *zj = w.round(dsc, scores::U, at, sy[at].to_i64() as i128 * mh as i128, kh);
            }
            let zmax = *z.iter().max().expect("a row has a position");
            w.put(zcol, rh, Gl::from_i64(zmax));
            let mark = z.iter().position(|&v| v == zmax).expect("the largest is in the row");
            let mut es = vec![0i64; z.len()];
            for (k, e) in es.iter_mut().enumerate() {
                let at = (lo + k) + tn * r + tn * tn * h;
                let dist = zmax - z[k];
                let o = (dist >= n_exp) as i64;
                w.set(dsc, scores::O, at, o);
                w.cells(dsc, scores::DC, at, (dist - o * n_exp) as i128, &scores::DC_W);
                *e = if o == 1 { 0 } else { exp[dist as usize] as i64 };
                w.set(dsc, scores::E, at, *e);
                w.set(dsc, scores::MARK, at, (k == mark) as i64);
            }
            let total: i64 = es.iter().sum();
            let inv = (1i64 << 62) / total;
            for (k, &e) in es.iter().enumerate() {
                let at = (lo + k) + tn * r + tn * tn * h;
                let p = (e as i128 * inv as i128) >> (62 - spec::P_BITS);
                w.setu(dsc, scores::P0, at, (p & 0xFFFF) as u64);
                w.setu(dsc, scores::P1, at, (p >> 16) as u64);
                w.cells(dsc, scores::REM, at, e as i128 * inv as i128 - (p << (62 - spec::P_BITS)), &scores::REM_W);
                pw[h][r * tn + lo + k] = p as i64;
            }
            w.set(dsr, srow::INV, rh, inv);
            w.cells(dsr, srow::IC, rh, inv as i128 - 1, &srow::IC_W);
            let i1 = (inv - 1) >> 16;
            w.cells(dsr, srow::P1, rh, i1 as i128 * total as i128, &srow::P1_W);
            let rr = (1i128 << 62) - inv as i128 * total as i128;
            w.cells(dsr, srow::R4, rh, rr, &srow::R4_W);
            w.cells(dsr, srow::R4B, rh, total as i128 - 1 - rr, &srow::R4_W);
        }
    }
    ys.push((pr[rp::SCORES], sy));

    // Product 3 over `(i, b, h, t)`: at the padding of `i` the values' cells are zero, and the operand their offset,
    // `-V_MAX`.
    let row = 1usize << al;
    let mut o = vec![0i64; tn << al];
    o.par_chunks_mut(row).enumerate().for_each(|(t, out)| {
        for h in 0..heads {
            let g = h / group;
            let mut acc = vec![0i64; dh];
            let mut sum_p = 0i64;
            for j in 0..=t {
                let p = pw[h][t * tn + j];
                if p != 0 {
                    sum_p += p;
                    let v = &vv[(g * tn + j) * dh..(g * tn + j + 1) * dh];
                    for (dst, &x) in acc.iter_mut().zip(v) {
                        *dst += p * x;
                    }
                }
            }
            for (k, slot) in out[h << ci..(h + 1) << ci].iter_mut().enumerate() {
                let (i, b) = (k & ((1 << hf) - 1), k >> hf);
                *slot = if i < half { acc[b * half + i] } else { -(fb::V_MAX as i64) * sum_p };
            }
        }
    });
    ys.push((pr[rp::MIX], o.iter().map(|&v| Gl::from_i64(v)).collect()));
    let qm = QCols { uq: mix::UQ, cell: mix::CELL, f: mix::F, mark: mix::MARK, mv: mix::MV };
    let places: Vec<usize> = (0..heads * dh).map(|e| entry(e % dh, e / dh, half, hf)).collect();
    let mut a_mix = Vec::with_capacity(tn * heads * dh);
    let mut s_mix = Vec::with_capacity(tn);
    let mut vals = vec![0i64; heads * dh];
    for t in 0..tn {
        for (e, v) in vals.iter_mut().enumerate() {
            *v = o[(t << al) + places[e]];
        }
        let (a, sq) = quantise_at(w, dm[rd::MIXR], dm[rd::MIX], qm, t, al, &places, &vals, s.bits_att(), layer.proj_k);
        a_mix.extend(a);
        s_mix.push(sq);
    }
    (a_mix, s_mix)
}
