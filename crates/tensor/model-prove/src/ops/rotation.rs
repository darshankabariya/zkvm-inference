//! The rotation's witness (`tensor_model::ops::rotation`, milestone M29): each head's shift, and each pair of a head's
//! entries `(i, half + i)` of the norm's output turned by the angle of the position and of `i` (`ROT_COS` and
//! `ROT_SIN` of the block's base), rounded by the head's shift and clamped (`SPEC-0004`, 4.6, as crates/gemma3's
//! `rotate`). Llama 3's (milestone M30, `SPEC-0005`, 4.6) turns the queries and keys of
//! [`super::linear::r_qk`], with its one pair of tables.
use crate::rotary::RW;
use tensor_full::block::head;
use tensor_model::kinds::rot;
use tensor_model::rotary::{rd, Model as RModel};

#[allow(unused_imports)]
use crate::witness::*;

/// Block `l`'s heads' shifts and the rotation of the queries (with `keys`, of the keys) `o`, the norm's outputs head
/// after head, each `T` rows of `d_head` ([`super::rmsnorm::qk`]). Returns the rotated and clamped values in the same
/// order.
pub(crate) fn rotate(w: &mut Wr, tm: &RModel, rw: &RW, l: usize, keys: bool, o: &[i64]) -> Vec<i64> {
    let s = &tm.sizes;
    let layer = &rw.layers[l];
    let dm = &tm.at.blocks[l];
    let (n_h, hl, ds, dr) = if keys { (s.kv_heads, s.g_log(), rd::KS, rd::KROT) } else { (s.heads, s.h_log(), rd::QS, rd::QROT) };
    let shifts = if keys { layer.k_shift } else { layer.q_shift };
    for (h, &sh) in shifts.iter().enumerate() {
        w.setu(dm[ds], head::S, h, sh as u64);
        w.row(dm[ds], head::G, h, sh);
    }
    let lt = tm.dims.log_t;
    let (tn, dh, half, hf) = (1usize << lt, s.dh, s.half(), s.hf_log());
    let table = layer.local as usize;
    let (cos, sin) = (rw.rot_cos[table], rw.rot_sin[table]);
    let qk_max = s.qk_max() as i64;
    let mut out = vec![0i64; n_h * tn * dh];
    for h in 0..n_h {
        for t in 0..tn {
            let base = (h * tn + t) * dh;
            for i in 0..half {
                let (a, b) = (o[base + i] as i128, o[base + half + i] as i128);
                let (c, sn) = (cos[t * half + i] as i128, sin[t * half + i] as i128);
                for (k, expr) in [a * c - b * sn, b * c + a * sn].into_iter().enumerate() {
                    let at = i + (t << hf) + (h << (hf + lt)) + (k << (hf + lt + hl));
                    let r = w.round(dm[dr], rot::U, at, expr, shifts[h]);
                    let (v, fl) = clamp(r, qk_max);
                    w.set(dm[dr], rot::QV, at, v);
                    w.set(dm[dr], rot::F, at, fl);
                    out[base + k * half + i] = v;
                }
            }
        }
    }
    out
}
