//! LayerNorm's witness (`tensor_model::ops::layernorm`): each row's mean and inverse deviation, each element
//! normalised, scaled and biased, and its quantisation.
use intgpt2_model::consts as spec;
use intgpt2_model::prim::{bitlen, isqrt};
use tensor_full::block::{ln, lnrow};
use tensor_model::gpt2::Sizes;

#[allow(unused_imports)]
use crate::witness::*;
use super::linear::{quantise, QCols};

/// LayerNorm and Quantise of every row of `xs` (rows of `d`): the rows' columns in `drow`, the elements' in
/// `del`. Returns the activations and the rows' shifts.
#[allow(clippy::too_many_arguments)]
pub(crate) fn layer_norm(w: &mut Wr, drow: usize, del: usize, s: &Sizes, bits: u32, xs: &[i64], g: &[i32], bias: &[i32], eps: i64, k: u32) -> (Vec<i64>, Vec<u32>) {
    let (d, dl) = (s.d, s.d_log());
    let tn = xs.len() / d;
    let n = d as i64;
    let mut acts = Vec::with_capacity(tn * d);
    let mut shifts = Vec::with_capacity(tn);
    let q = QCols { uq: ln::UQ, cell: ln::CELL, f: ln::F, mark: ln::MARK, mv: ln::MV };
    for t in 0..tn {
        let row = &xs[t * d..(t + 1) * d];
        let total: i64 = row.iter().sum();
        let mean = (total + (n >> 1)).div_euclid(n);
        let rem1 = total + (n >> 1) - n * mean;
        let sq: i64 = row.iter().map(|&v| (v - mean) * (v - mean)).sum();
        let q2 = sq / n;
        let var = q2 + eps;
        let h = (62 - bitlen(var as u64)) >> 1;
        let vh = (var as u64) << (2 * h);
        let sr = isqrt(vh);
        let inv = (1u64 << 62) / sr;
        let shift = 62 - spec::NRM_FRAC - h;
        w.set(drow, lnrow::MEAN, t, mean);
        w.set(drow, lnrow::REM1, t, rem1);
        w.cells(drow, lnrow::MC, t, mean as i128 + (1 << 24), &lnrow::MC_W);
        w.cells(drow, lnrow::Q2, t, q2 as i128, &lnrow::Q2_W);
        w.set(drow, lnrow::REM2, t, sq - n * q2);
        w.setu(drow, lnrow::H, t, h as u64);
        w.setu(drow, lnrow::P4, t, 1 << (2 * h));
        w.setu(drow, lnrow::LO, t, 1 << (60 - 2 * h));
        w.setu(drow, lnrow::HI, t, 1 << (62 - 2 * h));
        w.cells(drow, lnrow::B1, t, var as i128 - (1i128 << (60 - 2 * h)), &lnrow::B_W);
        w.cells(drow, lnrow::B2, t, (1i128 << (62 - 2 * h)) - 1 - var as i128, &lnrow::B_W);
        w.cells(drow, lnrow::SC, t, sr as i128 - (1 << 30), &lnrow::SC_W);
        let dd = vh as i128 - (sr as i128) * (sr as i128);
        w.cells(drow, lnrow::D1, t, dd, &lnrow::D_W);
        w.cells(drow, lnrow::D2, t, 2 * sr as i128 - dd, &lnrow::D_W);
        w.setu(drow, lnrow::INV, t, inv);
        w.cells(drow, lnrow::IC, t, inv as i128 - 1, &lnrow::D_W);
        let rr = (1i128 << 62) - (inv as i128) * (sr as i128);
        w.cells(drow, lnrow::R3, t, rr, &lnrow::R3_W);
        w.cells(drow, lnrow::R3B, t, sr as i128 - 1 - rr, &lnrow::R3_W);
        w.setu(drow, lnrow::SL, t, shift as u64);
        w.row(drow, lnrow::GL, t, shift);
        let mut vals = vec![0i64; d];
        for (j, val) in vals.iter_mut().enumerate() {
            let at = j + (t << dl);
            let dx = row[j] - mean;
            w.set(del, ln::DSQ, at, dx * dx);
            let nrm = w.round(del, ln::U1, at, dx as i128 * inv as i128, shift);
            *val = w.round(del, ln::U2, at, nrm as i128 * g[j] as i128, spec::LN_GAIN_SHIFT) + bias[j] as i64;
        }
        let (a, s_q) = quantise(w, drow, del, q, t, dl, &vals, bits, k);
        acts.extend(a);
        shifts.push(s_q);
    }
    (acts, shifts)
}
