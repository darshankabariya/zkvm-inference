//! The zero-check of one domain: `sum_x eq(z, x) F(inputs(x)) = claim` over the domain's 2^n indices, `F`
//! the combination of its relations and its lookups' leaves (tensor-full's `terms::eval`), its inputs each
//! a vector over some of the domain's variables (`Vars`). The rounds bind the lowest variable first.
//!
//! In round `j` an input over the variables `lo..hi` is one of three: bound already (`hi <= j`), a value;
//! untouched (`lo > j`), the same at both indices of a pair; or varying (`lo <= j < hi`), its vector over the
//! variables `j..hi`, whose pair is two neighbouring entries.
use rayon::prelude::*;
use tensor_full::circuit::Vars;
use tensor_full::terms::{eval, Relations, MAX_COMPS};
use tensor_prove::poly::{eq_table, fold, PAR};
use tensor_prove::prover::Ctx;
use tensor_verify::field::Gl2;
use tensor_verify::sponge::Perm16;
use tensor_verify::sumcheck::interpolate;

/// An input of a domain: its variables and its values over them (bound ones folded away).
#[derive(Clone)]
pub struct Input {
    pub vars: Vars,
    pub data: Vec<Gl2>,
}

#[derive(Clone, Copy)]
enum Mode {
    Value(Gl2),
    /// Index of the pair `m`: `(m >> shift) & mask`.
    Same { shift: u32, mask: usize },
    /// Entries `2m & mask` and the one after it.
    Varying { mask: usize },
}

/// One round: the sum over the pairs of `eq(x) F(x)` at `x = 0 .. degree`.
#[allow(clippy::too_many_arguments)]
fn round_sums<K: Relations + Sync>(
    kind: &K,
    j: u32,
    degree: usize,
    inputs: &[Input],
    eqz: &[Gl2],
    coeff: &[Gl2],
    gamma: Gl2,
    dpow: &[Gl2; MAX_COMPS],
) -> Vec<Gl2> {
    let modes: Vec<Mode> = inputs
        .iter()
        .map(|i| {
            let (lo, hi) = (i.vars.lo, i.vars.hi);
            if hi <= j {
                Mode::Value(i.data[0])
            } else if lo > j {
                Mode::Same { shift: lo - j - 1, mask: (1 << (hi - lo)) - 1 }
            } else {
                Mode::Varying { mask: (1 << (hi - j)) - 1 }
            }
        })
        .collect();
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
        let mut base = vec![Gl2::ZERO; n_in];
        let mut step = vec![Gl2::ZERO; n_in];
        let mut vals = vec![Gl2::ZERO; n_in];
        let mut varying: Vec<usize> = Vec::with_capacity(n_in);
        for m in range {
            varying.clear();
            for (i, (inp, mode)) in inputs.iter().zip(&modes).enumerate() {
                match *mode {
                    Mode::Value(v) => base[i] = v,
                    Mode::Same { shift, mask } => base[i] = inp.data[(m >> shift) & mask],
                    Mode::Varying { mask } => {
                        let at = (2 * m) & mask;
                        let (a, b) = (inp.data[at], inp.data[at + 1]);
                        base[i] = a;
                        step[i] = b.sub(a);
                        varying.push(i);
                    }
                }
            }
            let (e0, e1) = (eqz[2 * m], eqz[2 * m + 1]);
            let de = e1.sub(e0);
            let mut e = e0;
            vals.copy_from_slice(&base);
            for (x, a) in acc.iter_mut().enumerate() {
                if x > 0 {
                    for &i in &varying {
                        vals[i] = vals[i].add(step[i]);
                    }
                    e = e.add(de);
                }
                *a = a.add(e.mul(eval(kind, &vals, coeff, gamma, dpow)));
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

/// The zero-check of a domain of 2^`n` indices at `z`, its claim `claim`. Writes its rounds, and returns its
/// point and every input's value there (the public ones too, which the proof does not give).
#[allow(clippy::too_many_arguments)]
pub fn zero_check<K: Relations + Sync, P: Perm16>(
    cx: &mut Ctx<P>,
    kind: &K,
    degree: usize,
    z: &[Gl2],
    mut inputs: Vec<Input>,
    coeff: &[Gl2],
    gamma: Gl2,
    dpow: &[Gl2; MAX_COMPS],
    mut claim: Gl2,
    strict: bool,
) -> (Vec<Gl2>, Vec<Gl2>) {
    let n = z.len() as u32;
    let mut eqz = eq_table(z);
    let mut rho = Vec::with_capacity(n as usize);
    for j in 0..n {
        let s = round_sums(kind, j, degree, &inputs, &eqz, coeff, gamma, dpow);
        if strict {
            assert!(s[0].add(s[1]) == claim, "prover: a round of a zero-check");
        }
        for v in &s {
            cx.w.gl2(*v);
        }
        cx.t.gl2s(&s);
        let r = cx.t.challenge();
        claim = interpolate(&s, r);
        rho.push(r);
        eqz = fold(&eqz, r);
        for inp in inputs.iter_mut() {
            if inp.vars.lo <= j && j < inp.vars.hi {
                inp.data = fold(&inp.data, r);
            }
        }
    }
    let vals: Vec<Gl2> = inputs.iter().map(|i| i.data[0]).collect();
    if strict {
        assert!(claim == eqz[0].mul(eval(kind, &vals, coeff, gamma, dpow)), "prover: the last round of a zero-check");
    }
    (rho, vals)
}
