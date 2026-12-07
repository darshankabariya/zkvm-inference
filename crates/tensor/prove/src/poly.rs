//! Multilinear helpers: the table of the equality polynomial, the binding of a vector's lowest variable,
//! and the multilinear extension at a point. Bit `i` of an index is variable `i`, as in tensor-verify;
//! every sumcheck binds the lowest variable first, so the pairs it folds are `(2m, 2m + 1)`.
use rayon::prelude::*;
use tensor_verify::field::{Gl, Gl2};

/// Below this many elements a loop runs on one thread.
pub const PAR: usize = 1 << 12;

/// `eq(z, x)` for every `x` of {0, 1}^n.
pub fn eq_table(z: &[Gl2]) -> Vec<Gl2> {
    let mut t = vec![Gl2::ZERO; 1 << z.len()];
    t[0] = Gl2::ONE;
    for (i, zi) in z.iter().enumerate() {
        let half = 1usize << i;
        let (lo, hi) = t[..2 * half].split_at_mut(half);
        let step = |(a, b): (&mut Gl2, &mut Gl2)| {
            let v = a.mul(*zi);
            *b = v;
            *a = a.sub(v);
        };
        if half >= PAR {
            lo.par_iter_mut().zip(hi.par_iter_mut()).for_each(step);
        } else {
            lo.iter_mut().zip(hi.iter_mut()).for_each(step);
        }
    }
    t
}

/// The vector with its lowest variable bound to `r`: `out[m] = v[2m] + r (v[2m+1] - v[2m])`.
pub fn fold(v: &[Gl2], r: Gl2) -> Vec<Gl2> {
    let f = |c: &[Gl2]| c[0].add(r.mul(c[1].sub(c[0])));
    if v.len() >= 2 * PAR {
        v.par_chunks_exact(2).map(f).collect()
    } else {
        v.chunks_exact(2).map(f).collect()
    }
}

/// [`fold`] of a vector of the base field.
pub fn fold_base(v: &[Gl], r: Gl2) -> Vec<Gl2> {
    let f = |c: &[Gl]| Gl2::from_base(c[0]).add(r.mul_base(c[1].sub(c[0])));
    if v.len() >= 2 * PAR {
        v.par_chunks_exact(2).map(f).collect()
    } else {
        v.chunks_exact(2).map(f).collect()
    }
}

/// The multilinear extension of `v` (2^|z| entries) at `z`.
pub fn mle(v: &[Gl], z: &[Gl2]) -> Gl2 {
    assert_eq!(v.len(), 1 << z.len(), "a vector of 2^n entries");
    if z.is_empty() {
        return Gl2::from_base(v[0]);
    }
    let mut w = fold_base(v, z[0]);
    for r in &z[1..] {
        w = fold(&w, *r);
    }
    w[0]
}

/// The multilinear extension of `v` at `z`, for a vector of the extension.
pub fn mle2(v: &[Gl2], z: &[Gl2]) -> Gl2 {
    assert_eq!(v.len(), 1 << z.len(), "a vector of 2^n entries");
    let mut w = v.to_vec();
    for r in z {
        w = fold(&w, *r);
    }
    w[0]
}

/// Field elements of signed integers.
pub fn gl_of(v: &[i64]) -> Vec<Gl> {
    v.iter().map(|&x| Gl::from_i64(x)).collect()
}

/// `v0 + x (v1 - v0)` at `x = 0, 1, ..., D - 1`.
#[inline(always)]
pub fn line<const D: usize>(v0: Gl2, v1: Gl2) -> [Gl2; D] {
    let d = v1.sub(v0);
    let mut out = [v0; D];
    for x in 1..D {
        out[x] = out[x - 1].add(d);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use tensor_verify::tables::eq_bits;

    #[test]
    fn the_table_and_the_folds_agree_with_the_definition() {
        let z: Vec<Gl2> = (0..5u64).map(|i| Gl2([3 + 7 * i, 11 * i])).collect();
        let t = eq_table(&z);
        for (x, v) in t.iter().enumerate() {
            assert_eq!(*v, eq_bits(x, &z));
        }
        let v: Vec<Gl> = (0..32u64).map(|i| Gl(i * i + 5)).collect();
        let direct = (0..32).fold(Gl2::ZERO, |acc, x| acc.add(t[x].mul_base(v[x])));
        assert_eq!(mle(&v, &z), direct);
        let v2: Vec<Gl2> = v.iter().map(|&x| Gl2::from_base(x)).collect();
        assert_eq!(mle2(&v2, &z), direct);
    }
}
