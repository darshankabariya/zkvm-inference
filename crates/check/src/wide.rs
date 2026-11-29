//! Milestone M13 only: the check with every one of its sums made by a 256-bit multiply-add.
//!
//! **Compiled only with the feature `sums-uint256`, which no recorded program has.** The guest
//! programs of milestone M12 and their keys (`crates/verifier/program.txt`,
//! `crates/verifier-gemma3/program.txt`) are built without it; with it, a guest is another program,
//! measured in SP1's executor and never proved (`plan/BUILD-PLAN.md`, "Milestone M13", step 3).
//!
//! The question it answers: what do the sums of the check cost if they go through the one operation
//! of SP1 6.10.0 that multiplies and adds integers wider than a machine word with no modulus,
//! `syscall_uint256_mul_with_carry` (`sp1-zkvm` 6.10.0, `src/syscalls/uint256_ops.rs`, line 52:
//! a * b + c of three 256-bit integers, the low and the high 256 bits of the result; one row of
//! SP1's table `Uint256Ops` a call, `research/evidence/sp1-findings.md`, section H17).
//!
//! **Two lanes in one call.** A term of a check is an integer x times a pair of field elements
//! (r0, r1), each product added to its own sum (SPEC-0002, section 5). Here the pair is one 256-bit
//! integer with r0 in its low 128 bits and r1 in its high 128 bits ([`lanes`]), x is made
//! non-negative by an offset (x + 2^31 for a 32-bit word, x + 2^7 for an int8 weight), and one call
//! adds (x + offset) * (r0 + 2^128 r1) to an accumulator of the same form. Every lane stays below
//! 2^128 whatever the hints and the weights are (`python3 -I model/m3_bounds.py`, the lines of
//! M13), so no lane carries into the other and nothing reaches 2^256: lane c of the accumulator is
//! sum (x + offset) * r_c exactly. Taking offset * sum r_c away gives sum x * r_c, the integer that
//! the loops of [`crate::field`] add into an `i128`: the same integer, hence the same field element
//! after the one reduction (SPEC-0002, section 7).
//!
//! **The rest is the check of [`crate::checked`] and [`crate::checks`], repeated** with the sums
//! replaced: the order of the hints, the challenges, which positions are checked, the failures and
//! the counts of [`Stats`] are those of the recorded code, line for line. The recorded code is not
//! touched, because a change to it would change the recorded programs; that is why this module
//! repeats it instead of sharing it. The operation itself comes in through the trait [`MulAdd`],
//! which the guest implements with SP1's system call and [`NoMarks`] here with plain integer
//! arithmetic, for the native tests.
//!
//! **The self-test.** With the feature `sums-uint256-selftest` as well, every sum is also made by
//! the recorded code of [`crate::field`] and [`crate::checks`]: each sum of a position, and each step
//! of the running sum of the scores check, is required to be the same integer as the loop's, and the
//! pass over a weight matrix the same field elements as [`crate::field::pass`] (that its unreduced
//! sums are the loop's integers is tested natively, below). A guest built so stops with a panic at
//! the first sum that differs, which is how a run in SP1's executor shows, with SP1's own operation,
//! that every sum of the check is the loop's. That guest is a third program, for that test, and its
//! runs measure the loop once more beside the operation: the difference between its prover gas and
//! the variant's is what the loop's sums cost in that run (`model/m13_precompile.py`).
//!
//! No security claim, as everywhere in this crate.

use alloc::vec;
use alloc::vec::Vec;

use intgpt2_model::product::packed_len;
use intgpt2_model::{Config, Kind, ProductId, Products, Shape};

use crate::challenge::{challenges, Label, Seed};
use crate::checked::{Failure, Marks, NoMarks, Part, Stats};
use crate::field::{agree, reduce_pair, Pair, PASS_ROWS};
use crate::request::hint_len_of;

/// A 256-bit integer as four little-endian 64-bit words, the operand of the operation.
pub type Lanes = [u64; 4];

/// The offset that makes a 32-bit word non-negative: x + 2^31 is from 0 to 2^32 - 1.
const OFFSET_WORD: u64 = 1 << 31;
/// The offset that makes an int8 weight non-negative: x + 2^7 is from 0 to 255.
const OFFSET_BYTE: u64 = 1 << 7;

/// `acc = a * b + acc`, three 256-bit integers, and the 256 bits above the result into `high`. The
/// callers of this module keep every result below 2^256, so `high` receives zeros; it is a place the
/// caller keeps for the whole sum, so that no call has to clear one.
///
/// Implemented in the guest with `syscall_uint256_mul_with_carry` of SP1 6.10.0, with `acc` as both
/// its third operand and its result (H17: SP1 reads the third operand before it writes the result)
/// and `high` as its fifth, and here for [`NoMarks`] with plain integers.
pub trait MulAdd {
    fn mul_add(&mut self, a: &Lanes, b: &Lanes, acc: &mut Lanes, high: &mut Lanes);
}

/// The operation in plain integers: the low 256 bits of `a * b + acc`. Stops if the result does not
/// fit 256 bits, which the bounds of this module rule out.
pub fn mul_add_native(a: &Lanes, b: &Lanes, acc: &mut Lanes) {
    let mut t = [0u64; 8];
    t[..4].copy_from_slice(acc);
    for i in 0..4 {
        let mut carry = 0u128;
        for j in 0..4 {
            // At most (2^64 - 1) + (2^64 - 1)^2 + (2^64 - 1) = 2^128 - 1.
            let cur = t[i + j] as u128 + a[i] as u128 * b[j] as u128 + carry;
            t[i + j] = cur as u64;
            carry = cur >> 64;
        }
        let mut k = i + 4;
        while carry != 0 && k < 8 {
            let cur = t[k] as u128 + carry;
            t[k] = cur as u64;
            carry = cur >> 64;
            k += 1;
        }
    }
    assert!(t[4..] == [0; 4], "a sum of the variant of M13 reached 2^256");
    acc.copy_from_slice(&t[..4]);
}

impl MulAdd for NoMarks {
    fn mul_add(&mut self, a: &Lanes, b: &Lanes, acc: &mut Lanes, high: &mut Lanes) {
        mul_add_native(a, b, acc);
        *high = [0; 4];
    }
}

/// A pair of field elements as the operand of the operation: copy 0 in the low 128 bits, copy 1 in
/// the high 128 bits.
#[inline]
pub fn lanes(r: Pair) -> Lanes {
    [r[0], 0, r[1], 0]
}

/// The sums of the two copies of a list of pairs, over the integers: below 2^24 * 2^61 for the
/// longest list of this crate.
fn sums(pairs: &[Pair]) -> [u128; 2] {
    let mut s = [0u128; 2];
    for p in pairs {
        s[0] += p[0] as u128;
        s[1] += p[1] as u128;
    }
    s
}

/// The two lanes of an accumulator, each less `offset` times the sum of its challenges: sum x * r_c
/// over the integers, the value the loop of [`crate::field`] holds in its `i128`.
#[inline]
fn unlane(acc: &Lanes, offset: u64, sum: &[u128; 2]) -> [i128; 2] {
    let l0 = acc[0] as u128 | (acc[1] as u128) << 64;
    let l1 = acc[2] as u128 | (acc[3] as u128) << 64;
    [
        l0 as i128 - (offset as u128 * sum[0]) as i128,
        l1 as i128 - (offset as u128 * sum[1]) as i128,
    ]
}

/// `sum_i x[i] * r[i][c]` for both `c`, over the integers: what [`crate::field::dot`] gives for
/// `x` and the pairs that `rl` holds as lanes. `sum`: the sums of those pairs ([`sums`]). One call
/// of the operation a term. `x` and `rl` have one length.
#[inline]
pub fn dot<S: MulAdd>(s: &mut S, x: &[i32], rl: &[Lanes], sum: &[u128; 2]) -> [i128; 2] {
    debug_assert!(x.len() == rl.len());
    let mut acc: Lanes = [0; 4];
    let mut b: Lanes = [0; 4];
    let mut high: Lanes = [0; 4];
    for (&x, r) in x.iter().zip(rl) {
        b[0] = (x as u32 ^ 0x8000_0000) as u64; // x + 2^31
        s.mul_add(r, &b, &mut acc, &mut high);
    }
    unlane(&acc, OFFSET_WORD, sum)
}

/// The self-test: the sum the loop makes, which [`dot`] must have made too.
#[cfg(feature = "sums-uint256-selftest")]
#[inline(never)]
fn same(wide: [i128; 2], x: &[i32], r: &[Pair]) {
    assert!(
        x.len() == r.len() && wide == crate::field::dot(x, r),
        "the variant of M13: a sum by the 256-bit operation is not the loop's"
    );
}

/// The sums of the pass over a weight matrix (SPEC-0002, section 4.1, step 2) through the operation,
/// over the integers and not reduced: `sum_i w[i][j] * r[i][c]` for every column `j` and both `c`,
/// in the order of reading of [`crate::field::pass`] (block after block of [`PASS_ROWS`] rows,
/// column after column inside a block), one row a step. `rl`: the challenges as lanes; `sum`: their
/// sums.
pub fn pass_sums<S: MulAdd>(s: &mut S, w: &[u8], n: usize, rl: &[Lanes], sum: &[u128; 2]) -> Vec<[i128; 2]> {
    assert_eq!(w.len(), rl.len() * n, "matrix and challenges do not fit");
    if n == 0 {
        return Vec::new();
    }
    let mut acc: Vec<Lanes> = vec![[0; 4]; n];
    let mut b: Lanes = [0; 4];
    let mut high: Lanes = [0; 4];
    for (rows, rl) in w.chunks(PASS_ROWS * n).zip(rl.chunks(PASS_ROWS)) {
        for (j, acc) in acc.iter_mut().enumerate() {
            for (row, r) in rows.chunks_exact(n).zip(rl) {
                b[0] = (row[j] ^ 0x80) as u64; // the int8 weight + 2^7
                s.mul_add(r, &b, acc, &mut high);
            }
        }
    }
    acc.iter().map(|a| unlane(a, OFFSET_BYTE, sum)).collect()
}

/// The pass over a weight matrix with the sums through the operation: `v[j]`, reduced, as
/// [`crate::field::pass`] gives it. With the self-test the guest also makes the pass of
/// [`crate::field::pass`] itself and requires the two to be equal; that the unreduced sums are the
/// loop's integers is tested natively (`tests` below).
pub fn pass<S: MulAdd>(s: &mut S, w: &[u8], n: usize, rl: &[Lanes], sum: &[u128; 2]) -> Vec<Pair> {
    let v: Vec<Pair> = pass_sums(s, w, n, rl, sum).into_iter().map(reduce_pair).collect();
    #[cfg(feature = "sums-uint256-selftest")]
    {
        let r: Vec<Pair> = rl.iter().map(|l| [l[0], l[2]]).collect();
        assert!(
            v == crate::field::pass(w, n, &r),
            "the variant of M13: the pass by the 256-bit operation is not the loop's"
        );
    }
    v
}

/// [`crate::checks::Linear`] with the sums through the operation.
pub struct Linear {
    pub r: Vec<Pair>,
    rl: Vec<Lanes>,
    rsum: [u128; 2],
    pub v: Vec<Pair>,
    vl: Vec<Lanes>,
    vsum: [u128; 2],
}

impl Linear {
    pub fn new<S: MulAdd>(s: &mut S, w: &[u8], n: usize, r: Vec<Pair>) -> Self {
        let rl: Vec<Lanes> = r.iter().map(|&p| lanes(p)).collect();
        let rsum = sums(&r);
        let v = pass(s, w, n, &rl, &rsum);
        let vl = v.iter().map(|&p| lanes(p)).collect();
        let vsum = sums(&v);
        Linear {
            r,
            rl,
            rsum,
            v,
            vl,
            vsum,
        }
    }

    /// One position, as [`crate::checks::Linear::row`].
    pub fn row<S: MulAdd>(&self, s: &mut S, x: &[i32], y: &[i32]) -> bool {
        debug_assert!(x.len() == self.v.len() && y.len() == self.r.len());
        let hinted = dot(s, y, &self.rl, &self.rsum);
        let operand = dot(s, x, &self.vl, &self.vsum);
        #[cfg(feature = "sums-uint256-selftest")]
        {
            same(hinted, y, &self.r);
            same(operand, x, &self.v);
        }
        agree(hinted, operand)
    }
}

/// [`crate::checks::Scores`] with the sums through the operation. The running sum `u` is kept as
/// lanes, reduced at every step as there.
pub struct Scores {
    pub r: Vec<Pair>,
    rl: Vec<Lanes>,
    /// `rpre[i]`: the sums of `r[0..=i]`.
    rpre: Vec<[u128; 2]>,
    u: Vec<Lanes>,
    #[cfg(feature = "sums-uint256-selftest")]
    u_loop: Vec<Pair>,
    pub seen: usize,
}

impl Scores {
    pub fn new(r: Vec<Pair>, d: usize) -> Self {
        let rl = r.iter().map(|&p| lanes(p)).collect();
        let mut rpre = Vec::with_capacity(r.len());
        let mut s = [0u128; 2];
        for p in &r {
            s[0] += p[0] as u128;
            s[1] += p[1] as u128;
            rpre.push(s);
        }
        Scores {
            r,
            rl,
            rpre,
            u: vec![[0; 4]; d],
            #[cfg(feature = "sums-uint256-selftest")]
            u_loop: vec![[0, 0]; d],
            seen: 0,
        }
    }

    /// Starts the running sum again (a new request of a batch).
    pub fn restart(&mut self) {
        self.u.fill([0; 4]);
        #[cfg(feature = "sums-uint256-selftest")]
        self.u_loop.fill([0, 0]);
        self.seen = 0;
    }

    /// The next position, as [`crate::checks::Scores::row`]. Panics if the request has no position
    /// `seen`.
    pub fn row<S: MulAdd>(&mut self, s: &mut S, k: &[i32], q: &[i32], sc: &[i32]) -> bool {
        let i = self.seen;
        debug_assert!(k.len() == self.u.len() && q.len() == self.u.len() && sc.len() == i + 1);
        let ri = self.r[i];
        let rli = self.rl[i];
        let mut usum = [0u128; 2];
        let mut b: Lanes = [0; 4];
        let mut high: Lanes = [0; 4];
        for (u, &k) in self.u.iter_mut().zip(k) {
            // u[c] + (k + 2^31) * r[i][c] in lane c; less 2^31 * r[i][c] that is u[c] + k * r[i][c],
            // the integer the loop reduces.
            b[0] = (k as u32 ^ 0x8000_0000) as u64;
            s.mul_add(&rli, &b, u, &mut high);
            let next = reduce_pair(unlane(u, OFFSET_WORD, &[ri[0] as u128, ri[1] as u128]));
            *u = lanes(next);
            usum[0] += next[0] as u128;
            usum[1] += next[1] as u128;
        }
        self.seen = i + 1;
        let hinted = dot(s, sc, &self.rl[..=i], &self.rpre[i]);
        let operand = dot(s, q, &self.u, &usum);
        #[cfg(feature = "sums-uint256-selftest")]
        {
            for (u, &k) in self.u_loop.iter_mut().zip(k) {
                let k = k as i128;
                u[0] = crate::field::reduce(u[0] as i128 + k * ri[0] as i128);
                u[1] = crate::field::reduce(u[1] as i128 + k * ri[1] as i128);
            }
            for (wide, u) in self.u.iter().zip(&self.u_loop) {
                assert!(
                    [wide[0], wide[2]] == *u && wide[1] == 0 && wide[3] == 0,
                    "the variant of M13: a running sum by the 256-bit operation is not the loop's"
                );
            }
            same(hinted, sc, &self.r[..=i]);
            same(operand, q, &self.u_loop);
        }
        agree(hinted, operand)
    }
}

/// [`crate::checks::Mix`] with the sums through the operation.
pub struct Mix {
    pub r: Vec<Pair>,
    rl: Vec<Lanes>,
    rsum: [u128; 2],
    pub z: Vec<Pair>,
    zl: Vec<Lanes>,
    /// `zpre[j]`: the sums of `z[0..=j]`.
    zpre: Vec<[u128; 2]>,
}

impl Mix {
    pub fn new(r: Vec<Pair>) -> Self {
        let rl = r.iter().map(|&p| lanes(p)).collect();
        let rsum = sums(&r);
        Mix {
            r,
            rl,
            rsum,
            z: Vec::new(),
            zl: Vec::new(),
            zpre: Vec::new(),
        }
    }

    /// Starts again (a new request of a batch).
    pub fn restart(&mut self) {
        self.z.clear();
        self.zl.clear();
        self.zpre.clear();
    }

    /// The value of the next position, as [`crate::checks::Mix::value`].
    pub fn value<S: MulAdd>(&mut self, s: &mut S, v: &[i32]) {
        debug_assert!(v.len() == self.r.len());
        let sum = dot(s, v, &self.rl, &self.rsum);
        #[cfg(feature = "sums-uint256-selftest")]
        same(sum, v, &self.r);
        let z = reduce_pair(sum);
        let before = self.zpre.last().copied().unwrap_or([0, 0]);
        self.z.push(z);
        self.zl.push(lanes(z));
        self.zpre.push([before[0] + z[0] as u128, before[1] + z[1] as u128]);
    }

    /// Position `i`, as [`crate::checks::Mix::row`].
    pub fn row<S: MulAdd>(&self, s: &mut S, p: &[i32], o: &[i32]) -> bool {
        debug_assert!(o.len() == self.r.len() && p.len() <= self.z.len());
        let n = p.len();
        let hinted = dot(s, o, &self.rl, &self.rsum);
        let zsum = if n == 0 { [0, 0] } else { self.zpre[n - 1] };
        let operand = dot(s, p, &self.zl[..n], &zsum);
        #[cfg(feature = "sums-uint256-selftest")]
        {
            same(hinted, o, &self.r);
            same(operand, p, &self.z[..n]);
        }
        agree(hinted, operand)
    }
}

/// [`crate::checked::Checked`] with the checks of this module: every result taken from the hints
/// and checked, the sums through the operation that `M` provides. What it accepts, refuses and
/// counts is what the recorded `Checked` does; the code below repeats it, method for method.
pub struct Checked<'h, M: Marks + MulAdd = NoMarks> {
    seed: Seed,
    hints: &'h [i32],
    at: usize,
    request: usize,
    positions: usize,
    max_positions: usize,
    n_layer: usize,
    n_head: usize,
    linear: Vec<Option<Linear>>,
    scores: Vec<Option<Scores>>,
    mix: Vec<Option<Mix>>,
    failure: Option<Failure>,
    panic_on_failure: bool,
    marks: M,
    stats: Stats,
}

impl<'h, M: Marks + MulAdd> Checked<'h, M> {
    /// As [`crate::checked::Checked::new`].
    pub fn new(
        seed: Seed,
        hints: &'h [i32],
        cfg: &Config,
        p: usize,
        r: usize,
        marks: M,
    ) -> Result<Self, Failure> {
        Self::batch(seed, hints, &cfg.shape(), &[(p, r)], marks)
    }

    /// As [`crate::checked::Checked::batch`].
    pub fn batch(
        seed: Seed,
        hints: &'h [i32],
        shape: &Shape,
        requests: &[(usize, usize)],
        marks: M,
    ) -> Result<Self, Failure> {
        let mut expected = Some(0usize);
        for &(p, r) in requests {
            expected = match (expected, hint_len_of(shape, p, r)) {
                (Some(sum), Some(n)) => sum.checked_add(n),
                _ => None,
            };
        }
        if requests.is_empty() || expected != Some(hints.len()) {
            return Err(Failure::Length {
                expected: expected.filter(|_| !requests.is_empty()),
                found: hints.len(),
            });
        }
        let heads = shape.n_layer * shape.n_head;
        Ok(Checked {
            seed,
            hints,
            at: 0,
            request: 0,
            positions: requests[0].0 + requests[0].1,
            max_positions: requests.iter().map(|&(p, r)| p + r).max().unwrap_or(0),
            n_layer: shape.n_layer,
            n_head: shape.n_head,
            linear: (0..4 * shape.n_layer + 1).map(|_| None).collect(),
            scores: (0..heads).map(|_| None).collect(),
            mix: (0..heads).map(|_| None).collect(),
            failure: None,
            panic_on_failure: false,
            marks,
            stats: Stats::default(),
        })
    }

    /// As [`crate::checked::Checked::begin`].
    pub fn begin(&mut self, request: usize, p: usize, r: usize) {
        self.request = request;
        self.positions = (p + r).min(self.max_positions);
        for check in self.scores.iter_mut().flatten() {
            check.restart();
        }
        for check in self.mix.iter_mut().flatten() {
            check.restart();
        }
    }

    /// As [`crate::checked::Checked::panic_on_failure`].
    pub fn panic_on_failure(mut self) -> Self {
        self.panic_on_failure = true;
        self
    }

    /// As [`crate::checked::Checked::failed`].
    pub fn failed(&self) -> Option<Failure> {
        self.failure
    }

    /// As [`crate::checked::Checked::finish`].
    pub fn finish(mut self) -> Result<Stats, Failure> {
        if self.at != self.hints.len() {
            self.fail(Failure::Unused {
                left: self.hints.len() - self.at,
            });
        }
        match self.failure {
            Some(f) => Err(f),
            None => Ok(self.stats),
        }
    }

    fn fail(&mut self, failure: Failure) {
        if self.panic_on_failure {
            panic!("mode checked rejects: {failure:?}");
        }
        self.failure.get_or_insert(failure);
    }

    fn take(&mut self, kind: Kind, out: &mut [i32]) -> bool {
        self.marks.start(Part::Take, kind);
        let ok = match self.hints.get(self.at..self.at + out.len()) {
            Some(src) => {
                out.copy_from_slice(src);
                self.at += out.len();
                self.stats.hints += out.len() as u64;
                true
            }
            None => {
                out.fill(0);
                false
            }
        };
        self.marks.end(Part::Take, kind);
        ok
    }

    fn derive(&mut self, kind: Kind, block: usize, head: usize, len: usize) -> Vec<Pair> {
        self.marks.start(Part::Challenges, kind);
        let r = challenges(&self.seed, Label::new(kind, block, head), len);
        self.marks.end(Part::Challenges, kind);
        self.stats.challenges += len as u64;
        r
    }
}

impl<M: Marks + MulAdd> Products for Checked<'_, M> {
    fn linear(&mut self, id: ProductId, w: &[u8], rows: usize, n: usize, x: &[i32], y: &mut [i32]) {
        let order = Failure::Order {
            kind: id.kind,
            block: id.layer,
            head: 0,
        };
        let slot = match id.kind {
            Kind::Attn => 4 * id.layer,
            Kind::Proj => 4 * id.layer + 1,
            Kind::Fc => 4 * id.layer + 2,
            Kind::MlpProj => 4 * id.layer + 3,
            Kind::Head => 4 * self.n_layer,
            Kind::Scores | Kind::Mix => usize::MAX,
        };
        let block_ok = id.kind == Kind::Head || id.layer < self.n_layer;
        if slot == usize::MAX || !block_ok || !self.take(id.kind, y) {
            y.fill(0);
            return self.fail(order);
        }
        if self.linear[slot].is_none() {
            let r = self.derive(id.kind, id.layer, 0, rows);
            self.marks.start(Part::WeightPass, id.kind);
            let check = Linear::new(&mut self.marks, w, n, r);
            self.linear[slot] = Some(check);
            self.marks.end(Part::WeightPass, id.kind);
            self.stats.weight_pass += (rows * n) as u64;
        }
        let check = self.linear[slot].as_ref().unwrap();
        if check.r.len() != rows || check.v.len() != n {
            return self.fail(order);
        }
        let new = y.len() / rows;
        let marks = &mut self.marks;
        let bad = x
            .chunks_exact(n)
            .zip(y.chunks_exact(rows))
            .position(|(xr, yr)| !check.row(marks, xr, yr));
        self.stats.linear_rows += (new * (rows + n)) as u64;
        if let Some(t) = bad {
            self.fail(Failure::Check {
                request: self.request,
                kind: id.kind,
                block: id.layer,
                head: 0,
                position: id.first_row + t,
            });
        }
    }

    fn scores(
        &mut self,
        id: ProductId,
        q: &[i32],
        k: &[i32],
        d: usize,
        first: usize,
        s: &mut [i32],
    ) {
        let order = Failure::Order {
            kind: id.kind,
            block: id.layer,
            head: id.head,
        };
        let new = q.len() / d;
        let in_range = id.layer < self.n_layer && id.head < self.n_head;
        if !in_range || first + new > self.positions || !self.take(id.kind, s) {
            s.fill(0);
            return self.fail(order);
        }
        let slot = id.layer * self.n_head + id.head;
        if self.scores[slot].is_none() {
            let r = self.derive(id.kind, id.layer, id.head, self.max_positions);
            self.scores[slot] = Some(Scores::new(r, d));
        }
        let check = self.scores[slot].as_mut().unwrap();
        if check.seen != first || check.u.len() != d {
            return self.fail(order);
        }
        let (mut at, mut bad) = (0, None);
        for (row, qr) in q.chunks_exact(d).enumerate() {
            let i = first + row;
            let ok = check.row(&mut self.marks, &k[i * d..(i + 1) * d], qr, &s[at..at + i + 1]);
            at += i + 1;
            if !ok && bad.is_none() {
                bad = Some(i);
            }
        }
        self.stats.attention += (2 * new * d + packed_len(first, new)) as u64;
        if let Some(position) = bad {
            self.fail(Failure::Check {
                request: self.request,
                kind: id.kind,
                block: id.layer,
                head: id.head,
                position,
            });
        }
    }

    fn mix(&mut self, id: ProductId, p: &[i32], v: &[i32], d: usize, first: usize, o: &mut [i32]) {
        let order = Failure::Order {
            kind: id.kind,
            block: id.layer,
            head: id.head,
        };
        let new = o.len() / d;
        let in_range = id.layer < self.n_layer && id.head < self.n_head;
        if !in_range || !self.take(id.kind, o) {
            o.fill(0);
            return self.fail(order);
        }
        let slot = id.layer * self.n_head + id.head;
        if self.mix[slot].is_none() {
            let r = self.derive(id.kind, id.layer, id.head, d);
            self.mix[slot] = Some(Mix::new(r));
        }
        let check = self.mix[slot].as_mut().unwrap();
        if check.z.len() != first || check.r.len() != d || v.len() != (first + new) * d {
            return self.fail(order);
        }
        for vr in v[first * d..].chunks_exact(d) {
            check.value(&mut self.marks, vr);
        }
        let (mut at, mut bad) = (0, None);
        for (row, or) in o.chunks_exact(d).enumerate() {
            let i = first + row;
            if !check.row(&mut self.marks, &p[at..at + i + 1], or) && bad.is_none() {
                bad = Some(i);
            }
            at += i + 1;
        }
        self.stats.attention += (2 * new * d + packed_len(first, new)) as u64;
        if let Some(position) = bad {
            self.fail(Failure::Check {
                request: self.request,
                kind: id.kind,
                block: id.layer,
                head: id.head,
                position,
            });
        }
    }
}

/// As [`crate::checked::with_shape`].
pub fn with_shape<'h, M: Marks + MulAdd>(
    seed: Seed,
    hints: &'h [i32],
    shape: &Shape,
    p: usize,
    r: usize,
    marks: M,
) -> Result<Checked<'h, M>, Failure> {
    Checked::batch(seed, hints, shape, &[(p, r)], marks)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::{dot as loop_dot, pass as loop_pass, P};

    struct Lcg(u128);

    impl Lcg {
        fn next(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(0x2360_ED05_1FC6_5DA4_4385_DF64_9FCC_F645)
                .wrapping_add(1);
            (self.0 >> 64) as u64
        }
    }

    #[test]
    fn the_operation_is_a_times_b_plus_c() {
        let mut g = Lcg(0x0F1E_2D3C_4B5A_6978_8796_A5B4_C3D2_E1F0);
        for _ in 0..2000 {
            // Two numbers whose product and sum stay below 2^256: below 2^127 each, the sum below 2^254.
            let a = [g.next(), g.next() >> 1, 0, 0];
            let b = [g.next(), g.next() >> 1, 0, 0];
            let c = [g.next(), g.next(), g.next(), g.next() >> 3];
            let mut acc = c;
            mul_add_native(&a, &b, &mut acc);
            // The same with u128 halves, by hand: (a0 + 2^64 a1)(b0 + 2^64 b1) + c.
            let (a0, a1, b0, b1) = (a[0] as u128, a[1] as u128, b[0] as u128, b[1] as u128);
            let mut want = [0u128; 4]; // 64-bit digits in u128 cells
            for (i, ai) in [a0, a1].iter().enumerate() {
                for (j, bj) in [b0, b1].iter().enumerate() {
                    let pr = ai * bj;
                    want[i + j] += pr & u64::MAX as u128;
                    want[i + j + 1] += pr >> 64;
                }
            }
            for (k, ck) in c.iter().enumerate() {
                want[k] += *ck as u128;
            }
            let mut carry = 0u128;
            let mut out = [0u64; 4];
            for k in 0..4 {
                let cur = want[k] + carry;
                out[k] = cur as u64;
                carry = cur >> 64;
            }
            assert_eq!(carry, 0);
            assert_eq!(acc, out);
        }
    }

    #[test]
    #[should_panic(expected = "reached 2^256")]
    fn the_operation_refuses_a_result_of_more_than_256_bits() {
        let mut acc = [u64::MAX; 4];
        mul_add_native(&[1, 0, 0, 0], &[1, 0, 0, 0], &mut acc);
    }

    /// Every sum of the check, by the operation, is the loop's, at the largest terms too.
    #[test]
    fn the_sums_by_the_operation_are_those_of_the_loop() {
        let mut g = Lcg(0x0123_4567_89AB_CDEF_0F1E_2D3C_4B5A_6978);
        for len in [0usize, 1, 2, 3, 7, 64, 769, 3072] {
            let r: Vec<Pair> = (0..len).map(|_| [g.next() % P, g.next() % P]).collect();
            let rl: Vec<Lanes> = r.iter().map(|&p| lanes(p)).collect();
            let rsum = sums(&r);
            let x: Vec<i32> = (0..len).map(|_| g.next() as i32).collect();
            assert_eq!(dot(&mut NoMarks, &x, &rl, &rsum), loop_dot(&x, &r), "{len} terms");
            for extreme in [i32::MIN, i32::MAX, -1, 0] {
                let x = vec![extreme; len];
                let top = vec![[P - 1, P - 1]; len];
                let tl: Vec<Lanes> = top.iter().map(|&p| lanes(p)).collect();
                assert_eq!(dot(&mut NoMarks, &x, &tl, &sums(&top)), loop_dot(&x, &top));
            }
        }
    }

    #[test]
    fn the_pass_by_the_operation_is_the_pass_of_the_loop() {
        let mut g = Lcg(0x9E37_79B9_7F4A_7C15_F39C_C060_5CED_C835);
        for m in [0usize, 1, 2, 3, PASS_ROWS - 1, PASS_ROWS, PASS_ROWS + 1, 2 * PASS_ROWS + 3] {
            for n in [1usize, 2, 3, 8, 17] {
                let w: Vec<u8> = (0..m * n).map(|_| g.next() as u8).collect();
                let r: Vec<Pair> = (0..m).map(|_| [g.next() % P, g.next() % P]).collect();
                let rl: Vec<Lanes> = r.iter().map(|&p| lanes(p)).collect();
                assert_eq!(pass(&mut NoMarks, &w, n, &rl, &sums(&r)), loop_pass(&w, n, &r), "{m} rows of {n}");
                // The unreduced sums are the integers the loop adds, column by column.
                let wide = pass_sums(&mut NoMarks, &w, n, &rl, &sums(&r));
                for (j, got) in wide.iter().enumerate() {
                    let mut exact = [0i128; 2];
                    for (row, r) in w.chunks_exact(n).zip(&r) {
                        let x = row[j] as i8 as i128;
                        exact[0] += x * r[0] as i128;
                        exact[1] += x * r[1] as i128;
                    }
                    assert_eq!(*got, exact, "{m} rows of {n}, column {j}");
                }
            }
        }
        // The largest terms: every weight -128 or 127 and every challenge p - 1.
        let (m, n) = (2 * PASS_ROWS + 5, 3);
        let r = vec![[P - 1, P - 1]; m];
        let rl: Vec<Lanes> = r.iter().map(|&p| lanes(p)).collect();
        for byte in [0x80u8, 0x7f] {
            let w = vec![byte; m * n];
            assert_eq!(pass(&mut NoMarks, &w, n, &rl, &sums(&r)), loop_pass(&w, n, &r));
        }
    }

    /// The running sum of the scores check and its two sides, step after step, as the recorded check
    /// makes them.
    #[test]
    fn the_scores_and_the_mix_by_the_operation_are_those_of_the_loop() {
        use crate::checks;
        let mut g = Lcg(0x5555_AAAA_3333_CCCC_0F0F_F0F0_1234_5678);
        let (t, d) = (37usize, 16usize);
        let r: Vec<Pair> = (0..t).map(|_| [g.next() % P, g.next() % P]).collect();
        let mut wide = Scores::new(r.clone(), d);
        let mut rec = checks::Scores::new(r, d);
        for i in 0..t {
            let k: Vec<i32> = (0..d).map(|_| g.next() as i32).collect();
            let q: Vec<i32> = (0..d).map(|_| g.next() as i32).collect();
            let s: Vec<i32> = (0..=i).map(|_| g.next() as i32).collect();
            assert_eq!(wide.row(&mut NoMarks, &k, &q, &s), rec.row(&k, &q, &s));
            let u: Vec<Pair> = wide.u.iter().map(|l| [l[0], l[2]]).collect();
            assert_eq!(u, rec.u, "position {i}");
        }
        let r: Vec<Pair> = (0..d).map(|_| [g.next() % P, g.next() % P]).collect();
        let mut wide = Mix::new(r.clone());
        let mut rec = checks::Mix::new(r);
        for i in 0..t {
            let v: Vec<i32> = (0..d).map(|_| g.next() as i32).collect();
            wide.value(&mut NoMarks, &v);
            rec.value(&v);
            assert_eq!(wide.z, rec.z);
            let p: Vec<i32> = (0..=i).map(|_| (g.next() % (1 << 16)) as i32).collect();
            let o: Vec<i32> = (0..d).map(|_| g.next() as i32).collect();
            assert_eq!(wide.row(&mut NoMarks, &p, &o), rec.row(&p, &o));
        }
    }
}
