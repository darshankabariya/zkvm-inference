//! The head's witness (`tensor_model::ops::head`): the final norm at the positions before each reply token, the
//! logits, their clamp to 32 bits, and the arg-max.
use intgpt2_model::consts as spec;
use intgpt2_model::Model as IntModel;
use intgemma3_model::Model as GModel;
use tensor_model::gpt2::Model;
use tensor_model::kinds::{g, logits};
use tensor_model::rotary::Model as RModel;
use tensor_verify::field::Gl;
use crate::store::zeros;

#[allow(unused_imports)]
use crate::witness::*;
use super::layernorm::layer_norm;
use super::linear::{linear, y_seg};
use super::rmsnorm::norm;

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
    let (out, tops) = logits_rows(w, tm.at.logits, v, vl, rn, &y, &ww.head_m, ww.head_k, &shifts, reply)?;
    let mut ytop = zeros(rn << vl);
    for t in 0..rn {
        for k in 0..1usize << vl {
            ytop[k + (t << vl)] = Gl::from_i64(tops[t]);
        }
    }
    ys.push((tm.at.top, ytop));
    Ok(out)
}

/// The logits of the head's product `y` (`R` rows of `vocab`, `v_log` its bits) in domain `dl_`: each requantised by
/// `head_m` with the shift `head_k - shifts[t]` and clamped to 32 bits, then the distance of each from the row's top,
/// which must be the reply's token. Returns the logits and each row's top + 2^31.
#[allow(clippy::too_many_arguments)]
pub(crate) fn logits_rows(w: &mut Wr, dl_: usize, v: usize, vl: u32, rn: usize, y: &[i64], head_m: &[i32], head_k: u32, shifts: &[u32], reply: &[u32]) -> Result<(Vec<i32>, Vec<i64>), String> {
    let two31 = 1i64 << 31;
    let mut out = vec![0i32; rn * v];
    let mut tops = vec![0i64; rn];
    for t in 0..rn {
        let sh = head_k - shifts[t];
        for k in 0..v {
            let at = k + (t << vl);
            let r = w.round(dl_, logits::U, at, y[t * v + k] as i128 * head_m[k] as i128, sh);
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
    Ok((out, tops))
}

/// The head of the rotated decoders (milestone M29, `SPEC-0004`, 4.10) at the positions before each reply token: the
/// final RMSNorm, the logits, their clamp to 32 bits, and the arg-max. Returns the logits, `R` rows of `vocab`.
pub(crate) fn r_head_part(w: &mut Wr, tm: &RModel, gm: &GModel, x: &[i64], reply: &[u32], ys: &mut Outs) -> Result<Vec<i32>, String> {
    let s = &tm.sizes;
    let ww = &gm.w;
    let (d, dl, v, vl) = (s.d, s.d_log(), s.vocab, s.v_log());
    let (rn, p) = (tm.dims.r(), tm.dims.p());
    let rm = g::RES_MAX as i64;
    let xs: Vec<i64> = x[(p - 1) * d..(p - 1 + rn) * d].to_vec();
    // The product of the shift of positions: the residual at t' + P - 1, each cell pair as the number e0 + 2^16 e1
    // = x + RES_MAX.
    let mut ysh = zeros(rn << dl);
    for t in 0..rn {
        for j in 0..d {
            ysh[j + (t << dl)] = Gl::from_i64(xs[t * d + j] + rm);
        }
    }
    ys.push((tm.at.ysh, ysh));
    let (act, shifts) = norm(w, tm.at.hrows, tm.at.fln, d, dl, s.bits_d(), &xs, &ww.nf.g, ww.nf.eps, ww.head_k);
    let y = linear(ww.head_w, v, d, &act);
    ys.push((tm.at.head, y_seg(&y, v, vl, rn)));
    let (out, tops) = logits_rows(w, tm.at.logits, v, vl, rn, &y, &ww.head_m, ww.head_k, &shifts, reply)?;
    let mut ytop = zeros(rn << vl);
    for t in 0..rn {
        for k in 0..1usize << vl {
            ytop[k + (t << vl)] = Gl::from_i64(tops[t]);
        }
    }
    ys.push((tm.at.top, ytop));
    Ok(out)
}
