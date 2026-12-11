//! The values a domain or a product reads that the verifier computes itself, from the sizes and the request's
//! public tokens: each a function on the hypercube of its own variables, and its multilinear extension at a
//! point in a few operations a variable (or a few a token).
//!
//! | Value | Variables, lowest first | On the hypercube |
//! |---|---|---|
//! | `Causal` | `j` (half of them), `r` | `[j <= r]`: the pairs of positions a position looks at |
//! | `Window(w)` | `j` (half of them), `r` | `[j <= r < j + w]`: those of a layer with a sliding window of `w` positions (milestone M29) |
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
    Window(u64),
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

/// `[j + w <= r]` at `(zj, zr)`, `j` and `r` of `zj.len()` bits: the pairs a window of `w` positions leaves out
/// below the diagonal. From the lowest bit up, over the states (carry of `j + w`, `[j + w <= r]` over the bits
/// so far), each bit's four pairs of values weighted by their factors of `eq`; the carry out of the top bit puts
/// `j + w` beyond every `r`.
fn beyond_window(w: u64, zj: &[Gl2], zr: &[Gl2]) -> Gl2 {
    let n = zj.len();
    if n < 64 && w >> n != 0 {
        return Gl2::ZERO;
    }
    // st[carry][le]
    let mut st = [[Gl2::ZERO; 2]; 2];
    st[0][1] = Gl2::ONE;
    for k in 0..n {
        let wk = (w >> k & 1) as u8;
        let mut next = [[Gl2::ZERO; 2]; 2];
        for (jb, fj) in [(0u8, Gl2::ONE.sub(zj[k])), (1, zj[k])] {
            for (rb, fr) in [(0u8, Gl2::ONE.sub(zr[k])), (1, zr[k])] {
                let f = fj.mul(fr);
                for carry in 0..2u8 {
                    for le in 0..2u8 {
                        let s = st[carry as usize][le as usize];
                        if s == Gl2::ZERO {
                            continue;
                        }
                        let sum = jb + wk + carry;
                        let (a, c2) = (sum & 1, sum >> 1);
                        let le2 = if a < rb { 1 } else if a > rb { 0 } else { le };
                        let at = &mut next[c2 as usize][le2 as usize];
                        *at = at.add(s.mul(f));
                    }
                }
            }
        }
        st = next;
    }
    st[0][1]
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

/// `eq_bits(b, z)` for every `b` below 2^|z|, in one product an entry.
fn eq_all(z: &[Gl2]) -> Vec<Gl2> {
    let mut out = Vec::with_capacity(1usize << z.len());
    out.push(Gl2::ONE);
    for zi in z {
        for b in 0..out.len() {
            let hi = out[b].mul(*zi);
            out[b] = out[b].sub(hi);
            out.push(hi);
        }
    }
    out
}

/// The sums of the entries before each one: `[i < b]` at `z` for every `b` below 2^|z|, from [`eq_all`].
fn below_all(eq: &[Gl2]) -> Vec<Gl2> {
    let mut acc = Gl2::ZERO;
    eq.iter()
        .map(|e| {
            let before = acc;
            acc = acc.add(*e);
            before
        })
        .collect()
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
            Pub::Window(w) => {
                let h = m / 2;
                let (j, r) = ((x & ((1 << h) - 1)) as u64, (x >> h) as u64);
                (j <= r && r < j + w) as u64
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
            // `[j <= r] - [j + w <= r]`: the second is within the first.
            Pub::Window(w) => {
                assert!(z.len() % 2 == 0, "a pair of positions");
                let h = z.len() / 2;
                let causal = (0..h).fold(Gl2::ONE, |acc, k| le_step(acc, z[k], z[h + k]));
                causal.sub(beyond_window(w, &z[..h], &z[h..]))
            }
            Pub::Below(n) => below_at(n, z),
            Pub::Zero => Gl2::ZERO,
            // The three below take a position's factor from a table of the positions, and a token's from two
            // tables, of the token's low bits and of its high bits: one product an entry of a table and two a
            // token, where a product a variable for each token was taken before (milestone M24). A token's bits
            // above `v_log` are left out, as `eq_bits` leaves them out.
            Pub::OneHot { list, v_log } => {
                let (zv, zt) = z.split_at(v_log as usize);
                let (lo, hi) = zv.split_at(zv.len() / 2);
                let (et, el, eh) = (eq_all(zt), eq_all(lo), eq_all(hi));
                let toks = p.list(list);
                let mut acc = Gl2::ZERO;
                for (t, &tok) in toks.iter().enumerate().take(et.len()) {
                    let tok = tok as usize;
                    acc = acc.add(et[t].mul(el[tok & (el.len() - 1)].mul(eh[(tok >> lo.len()) & (eh.len() - 1)])));
                }
                acc
            }
            Pub::Less { list, v_log } => {
                let (zv, zt) = z.split_at(v_log as usize);
                let (lo, hi) = zv.split_at(zv.len() / 2);
                let (et, el, eh) = (eq_all(zt), eq_all(lo), eq_all(hi));
                let (bl, bh) = (below_all(&el), below_all(&eh));
                let toks = p.list(list);
                let mut acc = Gl2::ZERO;
                for (t, &tok) in toks.iter().enumerate().take(et.len()) {
                    // [v < tok] = [high bits below tok's] + [high bits tok's] [low bits below tok's]; a token of
                    // 2^v_log is above every v, and a larger one is refused as before.
                    let below = if (tok as u64) >> v_log != 0 {
                        below_at(tok as u64, zv)
                    } else {
                        let (l, h) = (tok as usize & (el.len() - 1), tok as usize >> lo.len());
                        bh[h].add(eh[h].mul(bl[l]))
                    };
                    acc = acc.add(et[t].mul(below));
                }
                acc
            }
            Pub::Shift { k, t_log } => {
                let (zt, zu) = z.split_at(t_log as usize);
                let (et, eu) = (eq_all(zt), eq_all(zu));
                let mut acc = Gl2::ZERO;
                for (u, e) in eu.iter().enumerate() {
                    let t = u as u64 + k;
                    if t < 1u64 << t_log {
                        acc = acc.add(e.mul(et[t as usize]));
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
    use tensor_verify::tables::eq_bits;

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
            (Pub::Window(1), 6),
            (Pub::Window(3), 6),
            (Pub::Window(5), 8),
            (Pub::Window(8), 6),
            (Pub::Window(9), 6),
            (Pub::Window(512), 10),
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
