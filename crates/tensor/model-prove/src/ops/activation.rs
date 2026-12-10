//! The activation's witness (`tensor_model::ops::activation`): product 5's output requantised and biased, clamped
//! and looked up in `GELU`, quantised.
use intgpt2_model::consts as spec;
use intgpt2_model::weights::Layer;
use intgpt2_model::Model as IntModel;
use tensor_full::block::mlp;
use tensor_model::gpt2::{bd, Model};

#[allow(unused_imports)]
use crate::witness::*;
use super::linear::{quantise, QCols};

/// Steps 14 and 15 of block `l` (`SPEC-0003`, 4.7) after product 5: its output `y` requantised by `FC_M` and
/// biased (the second norm's shifts `s2`), clamped, looked up in `GELU`, and quantised. Returns the quantised
/// activation and its rows' shifts.
pub(crate) fn activation(w: &mut Wr, tm: &Model, im: &IntModel, l: usize, y: &[i64], s2: &[u32]) -> (Vec<i64>, Vec<u32>) {
    let s = &tm.sizes;
    let layer: &Layer = &im.w.layers[l];
    let dm = &tm.at.blocks[l];
    let lt = tm.dims.log_t;
    let bdims = s.block(lt, 0);
    let fl = s.f_log();
    let (tn, f) = (1usize << lt, s.f);
    let bits_f = bdims.bits_f();
    let half_gelu = bdims.half_gelu() as i64;
    let gelu = &im.w.gelu;
    let dmlp = dm[bd::MLP];
    let qf = QCols { uq: mlp::UQ, cell: mlp::CELL, f: mlp::F, mark: mlp::MARK, mv: mlp::MV };
    let mut a3 = Vec::with_capacity(tn * f);
    let mut s3 = Vec::with_capacity(tn);
    for t in 0..tn {
        let sn = layer.fc_k - s2[t];
        let mut vals = vec![0i64; f];
        for (i, val) in vals.iter_mut().enumerate() {
            let at = i + (t << fl);
            let r = w.round(dmlp, mlp::U, at, y[t * f + i] as i128 * layer.fc_m[i] as i128, sn) + layer.fc_b[i] as i64;
            let (g, gf) = clamp(r, spec::GELU_IN_MAX);
            w.cells(dmlp, mlp::GC, at, (g + spec::GELU_IN_MAX) as i128, &[16, 10]);
            w.cells(dmlp, mlp::GC + 2, at, (spec::GELU_IN_MAX - g) as i128, &[16, 10]);
            w.set(dmlp, mlp::GF, at, gf);
            let br = if g < -half_gelu {
                -1
            } else if g >= half_gelu {
                1
            } else {
                0
            };
            w.set(dmlp, mlp::BR, at, br);
            let gv = if br == 0 { gelu[(g + half_gelu) as usize] as i64 } else { 0 };
            w.set(dmlp, mlp::GV, at, gv);
            *val = intgpt2_model::prim::gelu(g, gelu);
        }
        let (a, sq) = quantise(w, dm[bd::MLPR], dmlp, qf, t, fl, &vals, bits_f, layer.mproj_k);
        a3.extend(a);
        s3.push(sq);
    }
    (a3, s3)
}
