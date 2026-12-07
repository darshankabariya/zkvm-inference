//! The units of the guest (exit test of M15, stop rule "a unit of the guest measured at more than twice
//! M14's unit cost in the same field"): each is two runs of the guest's units mode, one without the
//! measured thing and one with `n` of it, and the unit is their difference over `n` (the method of
//! milestones M0 and M14). The inputs are made natively with SP1's permutation, so that every round and
//! every path holds and the guest does all of its work.
use sp1_sdk::LightProver;
use tensor_verify::field::{Gl, Gl2, G};
use tensor_verify::sponge::{root_of_path, Digest, Sponge, Q};
use tensor_verify::sumcheck::interpolate;

use crate::{execute, units_stdin, Native, Run};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0
    }
    fn gl(&mut self) -> Gl {
        Gl(self.next() % G)
    }
    fn gl2(&mut self) -> Gl2 {
        Gl2([self.next() % G, self.next() % G])
    }
    fn digest(&mut self) -> Digest {
        core::array::from_fn(|_| (self.next() % Q as u64) as u32)
    }
}

fn push_gl2(out: &mut Vec<u8>, x: Gl2) {
    out.extend_from_slice(&x.0[0].to_le_bytes());
    out.extend_from_slice(&x.0[1].to_le_bytes());
}

fn push_digest(out: &mut Vec<u8>, d: &Digest) {
    for k in 0..4 {
        out.extend_from_slice(&(d[2 * k] as u64 | (d[2 * k + 1] as u64) << 32).to_le_bytes());
    }
}

/// `n` rounds of degree `d` that hold, through the transcript the guest uses.
fn rounds(d: usize, n: usize, rng: &mut Rng) -> Vec<u8> {
    let mut out = Vec::new();
    let mut claim = rng.gl2();
    push_gl2(&mut out, claim);
    let mut t = Sponge::new(Native::default());
    for _ in 0..n {
        let mut e: Vec<Gl2> = (0..=d).map(|_| rng.gl2()).collect();
        e[1] = claim.sub(e[0]);
        for v in &e {
            push_gl2(&mut out, *v);
        }
        t.gl2s(&e);
        let r = t.challenge();
        claim = interpolate(&e, r);
    }
    out
}

fn paths(depth: usize, n: usize, rng: &mut Rng) -> Vec<u8> {
    let mut out = Vec::new();
    let mut p = Native::default();
    for _ in 0..n {
        let leaf = rng.digest();
        let index = (rng.next() % (1 << depth)) as u32;
        let sib: Vec<Digest> = (0..depth).map(|_| rng.digest()).collect();
        let root = root_of_path(&mut p, leaf, index, &sib);
        push_digest(&mut out, &leaf);
        out.extend_from_slice(&(index as u64).to_le_bytes());
        for s in &sib {
            push_digest(&mut out, s);
        }
        push_digest(&mut out, &root);
    }
    out
}

/// One measured unit: the two runs.
pub struct Measured {
    pub label: String,
    pub unit: &'static str,
    pub units: u64,
    pub zero: Run,
    pub with: Run,
}

impl Measured {
    pub fn gas_per_unit(&self) -> f64 {
        (self.with.gas() as f64 - self.zero.gas() as f64) / self.units as f64
    }
    pub fn cycles_per_unit(&self) -> f64 {
        (self.with.cycles() as f64 - self.zero.cycles() as f64) / self.units as f64
    }
    pub fn line(&self) -> String {
        format!(
            "RESULT unit {} unit={} units={} exit={}/{} cycles_0={} gas_0={} cycles_n={} gas_n={} poseidon2_n={} sha_compress_n={} cycles_per_unit={:.3} gas_per_unit={:.3}",
            self.label,
            self.unit,
            self.units,
            self.zero.exit_code(),
            self.with.exit_code(),
            self.zero.cycles(),
            self.zero.gas(),
            self.with.cycles(),
            self.with.gas(),
            self.with.syscall("POSEIDON2"),
            self.with.syscall("SHA_COMPRESS"),
            self.cycles_per_unit(),
            self.gas_per_unit()
        )
    }
}

async fn measure(client: &LightProver, label: String, unit: &'static str, kind: u32, param: u32, units: u64, buf: Vec<u8>) -> Measured {
    let zero = execute(client, units_stdin(kind, param, Vec::new())).await;
    let with = execute(client, units_stdin(kind, param, buf)).await;
    assert!(zero.exit_code() == 0 && with.exit_code() == 0, "{label}: the guest stopped: {}", with.stderr);
    Measured { label, unit, units, zero, with }
}

/// Every unit, in the order of the record.
pub async fn all(client: &LightProver) -> Vec<Measured> {
    let mut rng = Rng(15);
    let mut out = Vec::new();
    // Degrees 2 and 3 as M14 measured them; 5, the slice's zero-check; 6, the full request's zero-check in
    // model/stage4_b.py, section 4.
    for d in [2usize, 3, 5, 6] {
        let n = 1000;
        out.push(measure(client, format!("kind=round degree={d}"), "round", 1, d as u32, n as u64, rounds(d, n, &mut rng)).await);
    }
    for depth in [20usize, 24] {
        let n = 100;
        out.push(measure(client, format!("kind=path depth={depth}"), "path", 2, depth as u32, n as u64, paths(depth, n, &mut rng)).await);
    }
    // Rows of the slice's two commitments (1 and 4 columns), and a row as wide as the full request's
    // (210 and 327 columns in model/stage4_b.py): SHA-256 takes whole blocks of 64 bytes.
    for (cols, n) in [(1usize, 1000usize), (4, 1000), (256, 250)] {
        let buf: Vec<u8> = (0..n * cols).flat_map(|_| rng.gl().0.to_le_bytes()).collect();
        out.push(measure(client, format!("kind=leaf-row columns={cols}"), "leaf", 3, cols as u32, n as u64, buf).await);
    }
    {
        let n = 1000;
        let mut buf = Vec::new();
        for _ in 0..2 * n {
            push_gl2(&mut buf, rng.gl2());
        }
        out.push(measure(client, "kind=leaf-pair".into(), "leaf", 4, 0, n as u64, buf).await);
    }
    {
        let n = 1000;
        let mut buf = Vec::new();
        push_gl2(&mut buf, rng.gl2());
        buf.extend_from_slice(&rng.gl().0.to_le_bytes());
        for _ in 0..2 * n {
            push_gl2(&mut buf, rng.gl2());
        }
        out.push(measure(client, "kind=fold".into(), "fold", 5, 0, n as u64, buf).await);
    }
    {
        let n = 1usize << 16;
        let mut buf = Vec::new();
        for _ in 0..n {
            push_gl2(&mut buf, rng.gl2());
        }
        for _ in 0..n {
            buf.extend_from_slice(&rng.gl().0.to_le_bytes());
        }
        out.push(measure(client, "kind=multiply-add".into(), "element", 6, 0, n as u64, buf).await);
    }
    out
}
