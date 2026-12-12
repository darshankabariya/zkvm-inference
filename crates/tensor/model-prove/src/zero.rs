//! The zero-check of one domain inside its boxes: `sum_x eq(z, x) ins(x) F(inputs(x)) = claim` over the
//! domain's 2^n indices, `ins` the indicator of its boxes (tensor-model's `Domain::inside`, a product of
//! values over disjoint variables, so multilinear) and `F` the combination of its relations and its lookups'
//! leaves (tensor-full's `terms::eval`). The first block's zero-check (crates/tensor/full-prove) with the
//! factor `ins`; the rounds bind the lowest variable first.
//!
//! In round `j` an input over the variables `lo..hi` is one of three: bound already (`hi <= j`), a value;
//! untouched (`lo > j`), the same at both indices of a pair; or varying (`lo <= j < hi`), its vector over the
//! variables `j..hi`, whose pair is two neighbouring entries. A pair at which `ins` is zero at both indices
//! adds nothing and is skipped.
//!
//! An input keeps its values in the base field, borrowed where it can be, until its first variable is bound,
//! and is then folded into the extension at half its length (milestone M19: a full request's largest domain
//! has inputs of 2^25 values, which the extension would hold at twice the bytes).
use std::borrow::Cow;

use rayon::prelude::*;
use tensor_full::terms::{eval, Relations, MAX_COMPS};
use tensor_prove::poly::{eq_table, fold, fold_base, PAR};
use tensor_prove::prover::Ctx;
use tensor_model::draw::challenge;
use tensor_verify::field::{Gl, Gl2};
use tensor_verify::sponge::Perm16;
use tensor_verify::sumcheck::interpolate;

/// An input's values: in the base field until its first variable is bound, then in the extension.
#[derive(Clone)]
pub enum Data<'a> {
    Base(Cow<'a, [Gl]>),
    Ext(Vec<Gl2>),
}

/// An input of a domain: its variables `lo..hi` and its values over them (bound ones folded away).
#[derive(Clone)]
pub struct Input<'a> {
    pub lo: u32,
    pub hi: u32,
    pub data: Data<'a>,
}

impl Input<'_> {
    #[inline(always)]
    fn get(&self, k: usize) -> Gl2 {
        match &self.data {
            Data::Base(v) => Gl2::from_base(v[k]),
            Data::Ext(v) => v[k],
        }
    }

    /// Binds its lowest variable to `r`.
    fn bind(&mut self, r: Gl2) {
        self.data = match &self.data {
            Data::Base(v) => Data::Ext(fold_base(v, r)),
            Data::Ext(v) => Data::Ext(fold(v, r)),
        };
    }

    /// Its value once every variable is bound.
    fn value(&self) -> Gl2 {
        self.get(0)
    }
}

#[derive(Clone, Copy)]
enum Mode {
    Value(Gl2),
    /// Index of the pair `m`: `(m >> shift) & mask`.
    Same { shift: u32, mask: usize },
    /// Entries `2m & mask` and the one after it.
    Varying { mask: usize },
}

fn mode(i: &Input, j: u32) -> Mode {
    if i.hi <= j {
        Mode::Value(i.value())
    } else if i.lo > j {
        Mode::Same { shift: i.lo - j - 1, mask: (1 << (i.hi - i.lo)) - 1 }
    } else {
        Mode::Varying { mask: (1 << (i.hi - j)) - 1 }
    }
}

/// An input's value at pair `m`'s first index and its step to the second.
#[inline(always)]
fn at(i: &Input, mode: Mode, m: usize) -> (Gl2, Option<Gl2>) {
    match mode {
        Mode::Value(v) => (v, None),
        Mode::Same { shift, mask } => (i.get((m >> shift) & mask), None),
        Mode::Varying { mask } => {
            let k = (2 * m) & mask;
            let (a, b) = (i.get(k), i.get(k + 1));
            (a, Some(b.sub(a)))
        }
    }
}

/// One round: the sum over the pairs of `eq(x) ins(x) F(x)` at `x = 0 .. degree`.
#[allow(clippy::too_many_arguments)]
fn round_sums<K: Relations + Sync>(
    kind: &K,
    j: u32,
    degree: usize,
    inputs: &[Input],
    ins: Option<&Input>,
    eqz: &[Gl2],
    coeff: &[Gl2],
    gamma: Gl2,
    dpow: &[Gl2; MAX_COMPS],
) -> Vec<Gl2> {
    let modes: Vec<Mode> = inputs.iter().map(|i| mode(i, j)).collect();
    let ins_mode = ins.map(|i| mode(i, j));
    let pairs = eqz.len() / 2;
    let points = degree + 1;
    let n_in = inputs.len();
    let chunk = (pairs / (rayon::current_num_threads() * 8)).clamp(1, 1 << 12);
    let add = |mut a: Vec<Gl2>, b: Vec<Gl2>| {
        for (x, y) in a.iter_mut().zip(b) {
            *x = x.add(y);
        }
        a
    };
    let work = |range: core::ops::Range<usize>| -> Vec<Gl2> {
        let mut acc = vec![Gl2::ZERO; points];
        let mut vals = vec![Gl2::ZERO; n_in];
        let mut step = vec![Gl2::ZERO; n_in];
        let mut varying: Vec<usize> = Vec::with_capacity(n_in);
        for m in range {
            let (mut w, w_step) = match (ins, ins_mode) {
                (Some(i), Some(md)) => at(i, md, m),
                _ => (Gl2::ONE, None),
            };
            let dw = w_step.unwrap_or(Gl2::ZERO);
            if w.is_zero() && dw.is_zero() {
                continue;
            }
            varying.clear();
            for (i, (inp, md)) in inputs.iter().zip(&modes).enumerate() {
                let (a, d) = at(inp, *md, m);
                vals[i] = a;
                if let Some(d) = d {
                    step[i] = d;
                    varying.push(i);
                }
            }
            let (e0, e1) = (eqz[2 * m], eqz[2 * m + 1]);
            let de = e1.sub(e0);
            let mut e = e0;
            for (x, a) in acc.iter_mut().enumerate() {
                if x > 0 {
                    for &i in &varying {
                        vals[i] = vals[i].add(step[i]);
                    }
                    e = e.add(de);
                    w = w.add(dw);
                }
                *a = a.add(e.mul(w).mul(eval(kind, &vals, coeff, gamma, dpow)));
            }
        }
        acc
    };
    if pairs >= PAR / 16 {
        let n_chunks = pairs.div_ceil(chunk);
        (0..n_chunks)
            .into_par_iter()
            .map(|c| work(c * chunk..((c + 1) * chunk).min(pairs)))
            .reduce_with(add)
            .unwrap_or_else(|| vec![Gl2::ZERO; points])
    } else {
        work(0..pairs)
    }
}

/// The zero-check of a domain of 2^`n` indices at `z`, its claim `claim`, `ins` its indicator (none when every
/// index is inside). Writes its rounds, and returns its point, every input's value there (the public ones
/// too, which the proof does not give) and the indicator's.
#[allow(clippy::too_many_arguments)]
pub fn zero_check<'a, K: Relations + Sync, P: Perm16>(
    cx: &mut Ctx<P>,
    kind: &K,
    degree: usize,
    z: &[Gl2],
    mut inputs: Vec<Input<'a>>,
    mut ins: Option<Input<'a>>,
    coeff: &[Gl2],
    gamma: Gl2,
    dpow: &[Gl2; MAX_COMPS],
    mut claim: Gl2,
    strict: bool,
) -> (Vec<Gl2>, Vec<Gl2>, Gl2) {
    let n = z.len() as u32;
    let mut eqz = eq_table(z);
    let mut rho = Vec::with_capacity(n as usize);
    for j in 0..n {
        let s = round_sums(kind, j, degree, &inputs, ins.as_ref(), &eqz, coeff, gamma, dpow);
        if strict {
            assert!(s[0].add(s[1]) == claim, "prover: a round of a zero-check");
        }
        for v in &s {
            cx.w.gl2(*v);
        }
        cx.t.gl2s(&s);
        let r = challenge(&mut cx.t);
        claim = interpolate(&s, r);
        rho.push(r);
        eqz = fold(&eqz, r);
        for inp in inputs.iter_mut().chain(ins.iter_mut()) {
            if inp.lo <= j && j < inp.hi {
                inp.bind(r);
            }
        }
    }
    let vals: Vec<Gl2> = inputs.iter().map(|i| i.value()).collect();
    let w = ins.map_or(Gl2::ONE, |i| i.value());
    if strict {
        assert!(claim == eqz[0].mul(w).mul(eval(kind, &vals, coeff, gamma, dpow)), "prover: the last round of a zero-check");
    }
    (rho, vals, w)
}
