//! The encoding of a column (docs/07-stage4-build-b.md, section 2): the multilinear polynomial whose
//! values on the hypercube are the column, as the univariate polynomial with the same coefficients
//! (`F(Y) = f(Y, Y^2, Y^4, ...)`, as BaseFold does), evaluated by a number-theoretic transform at the
//! 2^(h+1) powers of a root of unity of that order, in their natural order: Reed-Solomon at rate 1/2.
use rayon::prelude::*;
use tensor_verify::field::{gl_add, gl_mul, gl_sub, root_of_unity, Gl};

use crate::poly::PAR;

macro_rules! count {
    ($kind:ident, $n:expr) => {
        #[cfg(feature = "count")]
        tensor_verify::count::add(tensor_verify::count::Kind::$kind, $n as u64);
    };
}

/// Values on the hypercube to the coefficients of the monomials (the Möbius transform): coefficient `S`
/// is `sum_{T subset of S} (-1)^{|S - T|} v[T]`.
pub fn mobius(v: &mut [Gl]) {
    let n = v.len();
    let mut half = 1;
    while half < n {
        let step = |block: &mut [Gl]| {
            let (lo, hi) = block.split_at_mut(half);
            for (a, b) in lo.iter().zip(hi.iter_mut()) {
                b.0 = gl_sub(b.0, a.0);
            }
        };
        if n >= PAR {
            v.par_chunks_mut(2 * half).for_each(step);
        } else {
            v.chunks_mut(2 * half).for_each(step);
        }
        count!(BaseAdd, n / 2);
        half *= 2;
    }
}

fn bit_reverse(i: usize, bits: u32) -> usize {
    if bits == 0 {
        0
    } else {
        i.reverse_bits() >> (usize::BITS - bits)
    }
}

/// `out[j] = sum_m c[m] w^(j m)` for `j < 2^log_n`, `w` the root of unity of order 2^log_n; `c` is
/// zero beyond its length.
pub fn ntt(c: &[Gl], log_n: u32) -> Vec<Gl> {
    let n = 1usize << log_n;
    assert!(c.len() <= n);
    let mut a: Vec<Gl> = (0..n)
        .into_par_iter()
        .with_min_len(PAR)
        .map(|i| {
            let k = bit_reverse(i, log_n);
            if k < c.len() {
                c[k]
            } else {
                Gl::ZERO
            }
        })
        .collect();
    let w = root_of_unity(log_n);
    // Powers of w up to n / 2.
    let mut tw = vec![Gl::ONE; (n / 2).max(1)];
    for i in 1..tw.len() {
        tw[i] = Gl(gl_mul(tw[i - 1].0, w.0));
    }
    let mut m = 2;
    while m <= n {
        let half = m / 2;
        let stride = n / m;
        let tw = &tw;
        let block = |blk: &mut [Gl]| {
            let (lo, hi) = blk.split_at_mut(half);
            let bf = |(j, (u, v)): (usize, (&mut Gl, &mut Gl))| {
                let t = gl_mul(tw[j * stride].0, v.0);
                let x = u.0;
                u.0 = gl_add(x, t);
                v.0 = gl_sub(x, t);
            };
            if half >= PAR {
                lo.par_iter_mut().zip(hi.par_iter_mut()).enumerate().for_each(bf);
            } else {
                lo.iter_mut().zip(hi.iter_mut()).enumerate().for_each(bf);
            }
        };
        if half >= PAR {
            a.chunks_mut(m).for_each(block);
        } else {
            a.par_chunks_mut(m.max(PAR)).for_each(|big| big.chunks_mut(m).for_each(block));
        }
        count!(Butterfly, n / 2);
        m *= 2;
    }
    a
}

/// The codeword of a column of 2^h values: 2^(h+1) elements.
pub fn encode(column: &[Gl]) -> Vec<Gl> {
    let h = column.len().trailing_zeros();
    assert_eq!(column.len(), 1 << h);
    let mut c = column.to_vec();
    mobius(&mut c);
    ntt(&c, h + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tensor_verify::field::Gl2;

    #[test]
    fn the_codeword_holds_the_multilinear_polynomial() {
        // F(Y) = f(Y, Y^2, Y^4): at every point of the domain the codeword is the multilinear
        // polynomial at the point's powers.
        let h = 3u32;
        let col: Vec<Gl> = (0..8u64).map(|i| Gl(i * 1000 + 17)).collect();
        let code = encode(&col);
        let w = root_of_unity(h + 1);
        for j in 0..16u64 {
            let x = w.pow(j);
            let z: Vec<Gl2> = (0..h).map(|k| Gl2::from_base(x.pow(1 << k))).collect();
            assert_eq!(Gl2::from_base(code[j as usize]), crate::poly::mle(&col, &z));
        }
        // And a large transform against the direct sum at a few points.
        let c: Vec<Gl> = (0..1u64 << 13).map(|i| Gl((i * 7919) % 65521)).collect();
        let out = ntt(&c, 14);
        let w = root_of_unity(14);
        for j in [0usize, 1, 77, 16383] {
            let x = w.pow(j as u64);
            let direct = c.iter().rev().fold(Gl::ZERO, |acc, v| acc.mul(x).add(*v));
            assert_eq!(out[j], direct);
        }
    }
}
