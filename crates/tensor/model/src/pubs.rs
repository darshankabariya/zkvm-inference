//! The values a domain or a product reads that the verifier computes itself, from the sizes and the request's
//! public tokens: each a function on the hypercube of its own variables, and its multilinear extension at a
//! point in a few operations a variable (or a few a token).
//!
//! | Value | Variables, lowest first | On the hypercube |
//! |---|---|---|
//! | `Causal` | `j` (half of them), `r` | `[j <= r]`: the pairs of positions a position looks at |
//! | `Below(n)` | `i` | `[i < n]` |
//! | `Zero` | none | 0 |
//! | `OneHot { list, v_log }` | `v` (`v_log` of them), `t` | `[v = list[t]]`: the token at position `t`, or 0 beyond the list |
//! | `Less { list, v_log }` | `v`, `t` | `[v < list[t]]` |
//! | `Shift { k, t_log }` | `t` (`t_log` of them), `u` | `[t = u + k]` |
//!
//! The lists are the request's tokens ([`Publics`]): `Input`, the tokens at the positions of the forward
//! pass (the prompt, then the reply), and `Reply`, the reply's tokens, which the arg-max picks.
use alloc::vec::Vec;
use tensor_verify::field::{Gl, Gl2};
use tensor_verify::tables::eq_bits;

/// A list of the request's tokens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum List {
    Input,
    Reply,
}

/// The request's public tokens.
#[derive(Clone, Copy, Debug)]
pub struct Publics<'a> {
    pub input: &'a [u32],
    pub reply: &'a [u32],
}

impl<'a> Publics<'a> {
    pub fn list(&self, l: List) -> &'a [u32] {
        match l {
            List::Input => self.input,
            List::Reply => self.reply,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pub {
    Causal,
    Below(u64),
    Zero,
    OneHot { list: List, v_log: u32 },
    Less { list: List, v_log: u32 },
    Shift { k: u64, t_log: u32 },
}

/// `[a <= b]` over the bits `0..=k` from the lowest up: `[a_k < b_k] + [a_k = b_k] [a <= b over 0..k]`.
#[inline(always)]
fn le_step(acc: Gl2, a: Gl2, b: Gl2) -> Gl2 {
    let ab = a.mul(b);
    let lt = b.sub(ab);
    let same = ab.double().sub(a).sub(b).add(Gl2::ONE);
    lt.add(same.mul(acc))
}

/// `[i < n]` at `z`, `n` from 0 to 2^|z|.
pub fn below_at(n: u64, z: &[Gl2]) -> Gl2 {
    let m = z.len();
    if n == 0 {
        return Gl2::ZERO;
    }
    assert!(m >= 64 || n <= 1u64 << m, "[i < n] over {m} variables");
    let top = n - 1;
    (0..m).fold(Gl2::ONE, |acc, k| le_step(acc, z[k], Gl2::small(top >> k & 1)))
}

impl Pub {
    /// Its value at index `x` of its `m` variables.
    pub fn value(self, m: u32, x: usize, p: &Publics) -> u64 {
        match self {
            Pub::Causal => {
                let h = m / 2;
                let (j, r) = (x & ((1 << h) - 1), x >> h);
                (j <= r) as u64
            }
            Pub::Below(n) => ((x as u64) < n) as u64,
            Pub::Zero => 0,
            Pub::OneHot { list, v_log } => {
                let (v, t) = (x & ((1 << v_log) - 1), x >> v_log);
                p.list(list).get(t).is_some_and(|&tok| tok as usize == v) as u64
            }
            Pub::Less { list, v_log } => {
                let (v, t) = (x & ((1 << v_log) - 1), x >> v_log);
                p.list(list).get(t).is_some_and(|&tok| v < tok as usize) as u64
            }
            Pub::Shift { k, t_log } => {
                let (t, u) = (x & ((1 << t_log) - 1), x >> t_log);
                (t as u64 == u as u64 + k) as u64
            }
        }
    }

    /// Its multilinear extension at `z`.
    pub fn at(self, z: &[Gl2], p: &Publics) -> Gl2 {
        match self {
            Pub::Causal => {
                assert!(z.len() % 2 == 0, "a pair of positions");
                let h = z.len() / 2;
                (0..h).fold(Gl2::ONE, |acc, k| le_step(acc, z[k], z[h + k]))
            }
            Pub::Below(n) => below_at(n, z),
            Pub::Zero => Gl2::ZERO,
            Pub::OneHot { list, v_log } => {
                let (zv, zt) = z.split_at(v_log as usize);
                let toks = p.list(list);
                let mut acc = Gl2::ZERO;
                for (t, &tok) in toks.iter().enumerate().take(1usize << zt.len()) {
                    acc = acc.add(eq_bits(t, zt).mul(eq_bits(tok as usize, zv)));
                }
                acc
            }
            Pub::Less { list, v_log } => {
                let (zv, zt) = z.split_at(v_log as usize);
                let toks = p.list(list);
                let mut acc = Gl2::ZERO;
                for (t, &tok) in toks.iter().enumerate().take(1usize << zt.len()) {
                    acc = acc.add(eq_bits(t, zt).mul(below_at(tok as u64, zv)));
                }
                acc
            }
            Pub::Shift { k, t_log } => {
                let (zt, zu) = z.split_at(t_log as usize);
                let mut acc = Gl2::ZERO;
                for u in 0..1u64 << zu.len() {
                    let t = u + k;
                    if t < 1u64 << t_log {
                        acc = acc.add(eq_bits(u as usize, zu).mul(eq_bits(t as usize, zt)));
                    }
                }
                acc
            }
        }
    }

    /// Its values on the hypercube of `m` variables, as field elements.
    pub fn table(self, m: u32, p: &Publics) -> Vec<Gl> {
        (0..1usize << m).map(|x| Gl(self.value(m, x, p))).collect()
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use alloc::vec;

    fn point(seed: u64, n: usize) -> Vec<Gl2> {
        let mut s = seed;
        (0..n)
            .map(|_| {
                s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                Gl2([(s >> 1) % tensor_verify::field::G, (s >> 7) % tensor_verify::field::G])
            })
            .collect()
    }

    #[test]
    fn each_value_is_its_own_extension() {
        let input = vec![3u32, 0, 7, 7, 1];
        let reply = vec![5u32, 2];
        let p = Publics { input: &input, reply: &reply };
        let cases = [
            (Pub::Causal, 6u32),
            (Pub::Below(5), 3),
            (Pub::Below(0), 2),
            (Pub::Zero, 0),
            (Pub::OneHot { list: List::Input, v_log: 3 }, 6),
            (Pub::OneHot { list: List::Reply, v_log: 3 }, 4),
            (Pub::Less { list: List::Input, v_log: 3 }, 6),
            (Pub::Less { list: List::Reply, v_log: 3 }, 4),
            (Pub::Shift { k: 3, t_log: 3 }, 5),
            (Pub::Shift { k: 0, t_log: 2 }, 4),
        ];
        for (q, m) in cases {
            let z = point(m as u64 + 11, m as usize);
            let direct = (0..1usize << m).fold(Gl2::ZERO, |acc, x| {
                acc.add(eq_bits(x, &z).mul_base(Gl(q.value(m, x, &p))))
            });
            assert_eq!(q.at(&z, &p), direct, "{q:?} over {m}");
        }
    }
}
