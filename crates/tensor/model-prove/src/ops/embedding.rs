//! The embedding's witness (`tensor_model::ops::embedding`): the token's row of `HEAD_W` times `EMB_M` and `EMB_C`,
//! rounded by `EMB_K`, plus `WPE`, clamped.
use intgpt2_model::consts as spec;
use intgpt2_model::Model as IntModel;
use tensor_full::block::{self as fb, head};
use crate::rotary::RW;
use tensor_model::gpt2::Model;
use tensor_model::kinds::emb;
use tensor_model::rotary::Model as RModel;

use super::rmsnorm::clamp_cells;
use tensor_verify::field::Gl;
use crate::store::zeros;

#[allow(unused_imports)]
use crate::witness::*;

/// The embedding (`SPEC-0003`, 4.2): its columns, its two products' outputs, the residual stream after it.
pub(crate) fn embedding(w: &mut Wr, tm: &Model, im: &IntModel, tokens: &[u32], ys: &mut Outs) -> Vec<i64> {
    let s = &tm.sizes;
    let (d, dl) = (s.d, s.d_log());
    let ww = &im.w;
    let rm = spec::RES_MAX;
    let (er, de) = (tm.at.emb_row, tm.at.embed);
    w.setu(er, head::S, 0, ww.emb_k as u64);
    w.row(er, head::G, 0, ww.emb_k);
    let tn = tokens.len();
    let mut x = vec![0i64; tn * d];
    let mut y1 = zeros(tn << dl);
    let mut y2 = zeros(tn << dl);
    for (t, &tok) in tokens.iter().enumerate() {
        let tok = tok as usize;
        for j in 0..1usize << dl {
            y2[j + (t << dl)] = Gl::from_i64(ww.emb_m[tok] as i64);
        }
        for j in 0..d {
            let at = j + (t << dl);
            let hv = ww.head_w[tok * d + j] as i8 as i128;
            y1[at] = Gl::from_i64(hv as i64);
            let e = w.round(de, emb::U, at, hv * ww.emb_m[tok] as i128 * ww.emb_c[j] as i128, ww.emb_k);
            let (o, fl) = clamp(e + ww.wpe[t * d + j] as i64, rm);
            w.cells(de, emb::E0, at, (o + rm) as i128, &fb::RES_W);
            w.cells(de, emb::D0, at, (rm - o) as i128, &fb::RES_W);
            w.set(de, emb::F, at, fl);
            x[t * d + j] = o;
        }
    }
    ys.push((tm.at.y1, y1));
    ys.push((tm.at.y2, y2));
    x
}

/// The embedding of the rotated decoders (milestone M29, `SPEC-0004`, 4.2): the token's row of `HEAD_W` (Llama 3's
/// `EMB_W` where it is not tied, milestone M30, `SPEC-0005`, 4.2) times `EMB_M` and `EMB_C`, rounded by `EMB_K`,
/// plus `EMB_B`, clamped to the residual's bound. Its columns, its two products' outputs, the residual stream after
/// it.
pub(crate) fn r_embedding(w: &mut Wr, tm: &RModel, rw: &RW, tokens: &[u32], ys: &mut Outs) -> Vec<i64> {
    let s = &tm.sizes;
    let (d, dl) = (s.d, s.d_log());
    let ww = rw;
    let rm = s.res_max() as i64;
    let (er, de) = (tm.at.emb_row, tm.at.embed);
    w.setu(er, head::S, 0, ww.emb_k as u64);
    w.row(er, head::G, 0, ww.emb_k);
    let tn = tokens.len();
    let mut x = vec![0i64; tn * d];
    let mut y1 = zeros(tn << dl);
    let mut y2 = zeros(tn << dl);
    for (t, &tok) in tokens.iter().enumerate() {
        let tok = tok as usize;
        for j in 0..1usize << dl {
            y2[j + (t << dl)] = Gl::from_i64(ww.emb_m[tok] as i64);
        }
        for j in 0..d {
            let at = j + (t << dl);
            let hv = ww.emb_w[tok * d + j] as i8 as i128;
            y1[at] = Gl::from_i64(hv as i64);
            let e = w.round(de, emb::U, at, hv * ww.emb_m[tok] as i128 * ww.emb_c[j] as i128, ww.emb_k);
            x[t * d + j] = clamp_cells(w, de, emb::E0, emb::F, at, e + ww.emb_b[j] as i64, rm);
        }
    }
    ys.push((tm.at.y1, y1));
    ys.push((tm.at.y2, y2));
    x
}
