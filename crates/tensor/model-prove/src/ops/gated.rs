//! The gated MLP's witness (`tensor_model::ops::gated`, milestone M29): product 5's two halves, the first
//! requantised, clamped and taken through GELU, the second requantised and clamped, their product `rshr(., 12)`, and
//! its quantisation (`SPEC-0004`, 4.9, as crates/gemma3's `mlp`). Llama 3's (milestone M30, `SPEC-0005`, 4.9) is
//! the same with SiLU's table for GELU's, under GELU's rule (`SPEC-0005`, 4.8).
use crate::rotary::RW;
use intgpt2_model::prim::gelu;
use tensor_full::block::GELU_IN_MAX;
use tensor_model::kinds::{g, gated};
use tensor_model::rotary::{rd, rp, Model as RModel};

use super::linear::{quantise, y_seg, QCols};
use super::rmsnorm::clamp_cells;
#[allow(unused_imports)]
use crate::witness::*;

/// Block `l`'s gated MLP of product 5's output `y` (rows of `2 d_mlp`), the third norm's shifts `s3`: its cells, its
/// two products' outputs, and the quantised activations with their rows' shifts.
pub(crate) fn gated(w: &mut Wr, tm: &RModel, rw: &RW, l: usize, y: &[i64], s3: &[u32], ys: &mut Outs) -> (Vec<i64>, Vec<u32>) {
    let s = &tm.sizes;
    let layer = &rw.layers[l];
    let dm = &tm.at.blocks[l];
    let pr = &tm.at.bprod[l];
    let lt = tm.dims.log_t;
    let (tn, f, fl) = (1usize << lt, s.f, s.f_log());
    let half_gelu = s.half_gelu() as i64;
    let table = rw.act;
    let dmlp = dm[rd::MLP];
    let (gate_m, up_m) = layer.fc_m.split_at(f);
    let mut gate = vec![0i64; tn * f];
    let mut up = vec![0i64; tn * f];
    for t in 0..tn {
        gate[t * f..(t + 1) * f].copy_from_slice(&y[t * 2 * f..t * 2 * f + f]);
        up[t * f..(t + 1) * f].copy_from_slice(&y[t * 2 * f + f..(t + 1) * 2 * f]);
    }
    ys.push((pr[rp::GATE], y_seg(&gate, f, fl, tn)));
    ys.push((pr[rp::UP], y_seg(&up, f, fl, tn)));
    let q = QCols { uq: gated::UQ, cell: gated::CELL, f: gated::F, mark: gated::MARK, mv: gated::MV };
    let mut acts = Vec::with_capacity(tn * f);
    let mut shifts = Vec::with_capacity(tn);
    let mut hidden = vec![0i64; f];
    for t in 0..tn {
        let sh = layer.fc_k - s3[t];
        for (i, hid) in hidden.iter_mut().enumerate() {
            let at = i + (t << fl);
            let rg = w.round(dmlp, gated::U, at, gate[t * f + i] as i128 * gate_m[i] as i128, sh);
            let gv = clamp_cells(w, dmlp, gated::GC, gated::GF, at, rg, GELU_IN_MAX as i64);
            let br = if gv < -half_gelu {
                -1
            } else if gv >= half_gelu {
                1
            } else {
                0
            };
            w.set(dmlp, gated::BR, at, br);
            w.set(dmlp, gated::GV, at, if br == 0 { table[(gv + half_gelu) as usize] as i64 } else { 0 });
            let ru = w.round(dmlp, gated::UU, at, up[t * f + i] as i128 * up_m[i] as i128, sh);
            let u = clamp_cells(w, dmlp, gated::UC, gated::UF, at, ru, g::UP_MAX as i64);
            *hid = w.round(dmlp, gated::UH, at, gelu(gv, table) as i128 * u as i128, g::HID_SHIFT);
        }
        let (a, s_q) = quantise(w, dm[rd::MLPR], dmlp, q, t, fl, &hidden, s.bits_f(), layer.mproj_k);
        acts.extend(a);
        shifts.push(s_q);
    }
    (acts, shifts)
}
