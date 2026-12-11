//! The head's witness (`tensor_model::ops::head`): the final norm at the positions before each reply token, the
//! logits, their clamp to 32 bits, and the arg-max.
use intgpt2_model::consts as spec;
use intgpt2_model::Model as IntModel;
use tensor_model::gpt2::Model;
use tensor_model::kinds::logits;
use tensor_verify::field::Gl;
use crate::store::zeros;

#[allow(unused_imports)]
use crate::witness::*;
use super::layernorm::layer_norm;
use super::linear::{linear, y_seg};

/// The head (`SPEC-0003`, 4.9 and 4.10) at the positions before each reply token: the final LayerNorm, the
/// logits, their clamp to 32 bits, and the arg-max. Returns the logits, `R` rows of `vocab`.
pub(crate) fn head_part(w: &mut Wr, tm: &Model, im: &IntModel, x: &[i64], reply: &[u32], ys: &mut Outs) -> Result<Vec<i32>, String> {
    let s = &tm.sizes;
    let ww = &im.w;
    let (d, dl, v, vl) = (s.d, s.d_log(), s.vocab, s.v_log());
    let (rn, p) = (tm.dims.r(), tm.dims.p());
    let bits_d = s.block(tm.dims.log_t, 0).bits_d();
    let rm = spec::RES_MAX;
    let xs: Vec<i64> = x[(p - 1) * d..(p - 1 + rn) * d].to_vec();
    // The products of the shift of positions: the residual at t' + P - 1 and its sum over the row, each cell
    // pair as the number e0 + 2^16 e1 = x + RES_MAX.
    let mut ysum = zeros(rn);
    let mut ysh = zeros(rn << dl);
    for t in 0..rn {
        let mut acc = 0i64;
        for j in 0..d {
            let e = xs[t * d + j] + rm;
            ysh[j + (t << dl)] = Gl::from_i64(e);
            acc += e;
        }
        ysum[t] = Gl::from_i64(acc);
    }
    ys.push((tm.at.ysum, ysum));
    ys.push((tm.at.ysh, ysh));
    let (act, shifts) = layer_norm(w, tm.at.hrows, tm.at.fln, s, bits_d, &xs, &ww.lnf_g, &ww.lnf_b, ww.cfg.ln_eps, ww.head_k);
    let y = linear(ww.head_w, v, d, &act);
    ys.push((tm.at.head, y_seg(&y, v, vl, rn)));
    let dl_ = tm.at.logits;
    let two31 = 1i64 << 31;
    let mut out = vec![0i32; rn * v];
    let mut tops = vec![0i64; rn];
    for t in 0..rn {
        let sh = ww.head_k - shifts[t];
        for k in 0..v {
            let at = k + (t << vl);
            let r = w.round(dl_, logits::U, at, y[t * v + k] as i128 * ww.head_m[k] as i128, sh);
            let (lg, fl) = if r > i32::MAX as i64 {
                (i32::MAX as i64, 1)
            } else if r < i32::MIN as i64 {
                (i32::MIN as i64, -1)
            } else {
                (r, 0)
            };
            w.cells(dl_, logits::E0, at, (lg + two31) as i128, &[16, 16]);
            w.set(dl_, logits::F, at, fl);
            out[t * v + k] = lg as i32;
        }
        let want = intgpt2_model::prim::argmax(&out[t * v..(t + 1) * v]);
        if want != reply[t] as usize {
            return Err(format!("reply token {t} is {} where the integer model's arg-max is {want}", reply[t]));
        }
        let top = out[t * v + want] as i64 + two31;
        tops[t] = top;
        for k in 0..v {
            let at = k + (t << vl);
            let e = out[t * v + k] as i64 + two31;
            w.cells(dl_, logits::D0, at, (top - e - (k < want) as i64) as i128, &[16, 16]);
        }
    }
    let mut ytop = zeros(rn << vl);
    for t in 0..rn {
        for k in 0..1usize << vl {
            ytop[k + (t << vl)] = Gl::from_i64(tops[t]);
        }
    }
    ys.push((tm.at.top, ytop));
    Ok(out)
}
