//! The SP1 guest of the first prover.
//!
//! It reads a claim (`intgpt2_claim`: mode, model commitment, semantics identifier, prompt, reply)
//! and a weights file, and stops with a panic, which SP1 reports as exit code 1, unless all of
//! this holds:
//!
//! 1. the claim is well formed and names the semantics this program implements
//!    (`intgpt2_model::SEMANTICS_ID`);
//! 2. the SHA-256 of the weights file is the model commitment, and the file is a valid weights
//!    file (SPEC-0003, sections 5.3 and 6);
//! 3. at every reply position the reply token is the top token (SPEC-0003, section 4.10) of the
//!    logits that the integer forward pass gives at the position before, reading the prompt
//!    followed by the reply (SPEC-0001, section 3).
//!
//! Then it commits the claim, byte for byte as read, as its public values, followed by the
//! SHA-256 of the logits it computed. That digest is a test aid for comparing the guest with the
//! native forward pass; it is not part of the claim of SPEC-0001.
//!
//! Two modes behind one field of the claim. Plain (design 1, milestone M2): the guest computes
//! every matrix product itself, with `intgpt2_model::Direct`. Checked (design 2, milestone M3):
//! not built; the guest refuses it. The mode decides only which implementation of
//! `intgpt2_model::Products` the forward pass gets, in `main` below.
//!
//! The numbered steps in the comments are those of `plan/ARCHITECTURE.md`, "Data flow". Nothing is
//! proved by running this program in SP1's executor, and no security claim is made for it.
//!
//! Cycle tracking. The program prints the marker lines of SP1's cycle tracker, as read in SP1's
//! source at release 6.10.0 (`crates/core/executor/src/minimal/write.rs`): a line
//! `cycle-tracker-report-start: NAME` and a line `cycle-tracker-report-end: NAME` on standard
//! output make the executor add the cycles between the two to a total for NAME, when the host is
//! built with the feature `profiling` of `sp1-sdk`. Each marker is one `write` syscall of a
//! constant string. The regions are listed in `REGIONS`; `crates/README.md` says what each covers.
#![no_main]
sp1_zkvm::entrypoint!(main);

use intgpt2_claim::{Claim, MODE_CHECKED, MODE_PLAIN};
use intgpt2_model::{
    prim, Direct, Kind, Logits, Model, NoObserver, ProductId, Products, SEMANTICS_ID,
};
use sha2::{Digest, Sha256};
use sp1_zkvm::io;

/// A region of the cycle tracker: its two marker lines.
struct Region {
    start: &'static [u8],
    end: &'static [u8],
}

macro_rules! region {
    ($name:literal) => {
        Region {
            start: concat!("cycle-tracker-report-start: ", $name, "\n").as_bytes(),
            end: concat!("cycle-tracker-report-end: ", $name, "\n").as_bytes(),
        }
    };
}

// Outside the forward pass.
const EMPTY: Region = region!("empty");
const HASH_WEIGHTS: Region = region!("hash-weights");
const LOAD_WEIGHTS: Region = region!("load-weights");
const FORWARD: Region = region!("forward");
const ARGMAX: Region = region!("argmax");
const LOGITS_DIGEST: Region = region!("logits-digest");
const COMMIT: Region = region!("commit");
// Inside the forward pass: the seven kinds of matrix product (SPEC-0003, section 7) ...
const PRODUCT: [Region; 7] = [
    region!("product-1-attn"),
    region!("product-2-scores"),
    region!("product-3-mix"),
    region!("product-4-proj"),
    region!("product-5-fc"),
    region!("product-6-mlp-proj"),
    region!("product-7-head"),
];
// ... and everything between two products, named after the product before it.
const BEFORE_FIRST: Region = region!("other-embedding");
const AFTER: [Region; 7] = [
    region!("other-after-1-attn"),
    region!("other-after-2-scores"),
    region!("other-after-3-mix"),
    region!("other-after-4-proj"),
    region!("other-after-5-fc"),
    region!("other-after-6-mlp-proj"),
    region!("other-after-7-head"),
];

#[inline(always)]
fn start(region: &Region) {
    io::write(1, region.start);
}

#[inline(always)]
fn end(region: &Region) {
    io::write(1, region.end);
}

fn index(kind: Kind) -> usize {
    match kind {
        Kind::Attn => 0,
        Kind::Scores => 1,
        Kind::Mix => 2,
        Kind::Proj => 3,
        Kind::Fc => 4,
        Kind::MlpProj => 5,
        Kind::Head => 6,
    }
}

/// Passes every product on to `inner` and brackets it with markers, so that each cycle of a call
/// of the forward pass falls into one region: a product, or the stretch after a product.
struct Tracked<P> {
    inner: P,
    /// The region that is open between two products.
    between: Option<&'static Region>,
}

impl<P: Products> Tracked<P> {
    fn new(inner: P) -> Self {
        Tracked {
            inner,
            between: None,
        }
    }

    /// Call before each call of the forward pass.
    fn begin(&mut self) {
        start(&BEFORE_FIRST);
        self.between = Some(&BEFORE_FIRST);
    }

    /// Call when a call of the forward pass has returned.
    fn finish(&mut self) {
        if let Some(open) = self.between.take() {
            end(open);
        }
    }

    #[inline(always)]
    fn enter(&mut self, kind: Kind) {
        self.finish();
        start(&PRODUCT[index(kind)]);
    }

    #[inline(always)]
    fn leave(&mut self, kind: Kind) {
        end(&PRODUCT[index(kind)]);
        let after = &AFTER[index(kind)];
        start(after);
        self.between = Some(after);
    }
}

impl<P: Products> Products for Tracked<P> {
    fn linear(&mut self, id: ProductId, w: &[u8], rows: usize, n: usize, x: &[i32], y: &mut [i32]) {
        self.enter(id.kind);
        self.inner.linear(id, w, rows, n, x, y);
        self.leave(id.kind);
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
        self.enter(id.kind);
        self.inner.scores(id, q, k, d, first, s);
        self.leave(id.kind);
    }

    fn mix(&mut self, id: ProductId, p: &[i32], v: &[i32], d: usize, first: usize, o: &mut [i32]) {
        self.enter(id.kind);
        self.inner.mix(id, p, v, d, first, o);
        self.leave(id.kind);
    }
}

/// One call of the forward pass over further tokens, with its cycles attributed.
fn extend<P: Products>(
    model: &Model,
    st: &mut intgpt2_model::State,
    tokens: &[u32],
    want: Logits,
    prod: &mut Tracked<P>,
) -> Vec<i32> {
    prod.begin();
    let logits = model
        .extend(st, tokens, want, prod, &mut NoObserver)
        .expect("a token id or the number of positions is outside what the model accepts");
    prod.finish();
    logits
}

/// Steps 5 and 6: the forward pass over the prompt followed by the reply, and the arg-max rule
/// at every reply position. Returns the SHA-256 of the logits it compared.
fn run<P: Products>(model: &Model, claim: &Claim, prod: P) -> [u8; 32] {
    let (p, r) = (claim.prompt.len(), claim.reply.len());
    let tokens: Vec<u32> = claim.prompt.iter().chain(&claim.reply).copied().collect();
    let vocab = model.w.cfg.vocab;
    let mut prod = Tracked::new(prod);
    let mut st = model.start();

    // One pass over the p + r positions, in three calls, because the output head is needed only
    // where a reply token is predicted: at positions p - 1 to p + r - 2. A position depends only
    // on the tokens up to it (SPEC-0003, section 4.11), so the calls give what one call would.
    start(&FORWARD);
    if p > 1 {
        extend(model, &mut st, &tokens[..p - 1], Logits::None, &mut prod);
    }
    let logits = extend(
        model,
        &mut st,
        &tokens[p - 1..p + r - 1],
        Logits::All,
        &mut prod,
    );
    // The last reply token predicts nothing, and SPEC-0001 does not need the forward pass at its
    // position. It is processed all the same, so that the request has the p + r positions that
    // the yardstick and the estimates of model/designs.py count.
    extend(
        model,
        &mut st,
        &tokens[p + r - 1..],
        Logits::None,
        &mut prod,
    );
    end(&FORWARD);

    start(&ARGMAX);
    for (row, &token) in logits.chunks_exact(vocab).zip(&claim.reply) {
        assert!(
            prim::argmax(row) as u32 == token,
            "a reply token is not the top token of the logits before it"
        );
    }
    end(&ARGMAX);

    // The test aid: the logits as little-endian int32, position after position.
    start(&LOGITS_DIGEST);
    let mut hasher = Sha256::new();
    let mut bytes = Vec::with_capacity(4 * vocab);
    for row in logits.chunks_exact(vocab) {
        bytes.clear();
        for v in row {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        hasher.update(&bytes);
    }
    let digest = hasher.finalize().into();
    end(&LOGITS_DIGEST);
    digest
}

pub fn main() {
    // What two markers cost when nothing is between them: the overhead inside every region.
    start(&EMPTY);
    end(&EMPTY);

    // Step 1: the public inputs. They come from the input stream, which whoever runs the prover
    // controls; step 7 commits the same bytes, so the public values say what this run was about.
    let claim_bytes = io::read_vec();
    let claim = Claim::decode(&claim_bytes).expect("the first input is not a claim");
    assert!(
        claim.semantics == SEMANTICS_ID.as_bytes(),
        "the claim names a semantics identifier this program does not implement"
    );

    // Step 2: the weights file. One buffer, two syscalls; no instruction copies it.
    let weights = io::read_vec();
    start(&HASH_WEIGHTS);
    let digest: [u8; 32] = Sha256::digest(&weights).into();
    end(&HASH_WEIGHTS);
    assert!(
        digest == claim.commitment,
        "the SHA-256 of the weights file is not the model commitment"
    );
    start(&LOAD_WEIGHTS);
    let model = Model::new(&weights).expect("the weights file is not valid");
    end(&LOAD_WEIGHTS);

    // Steps 3 and 4 (the hints and the challenges) belong to mode checked. The mode chooses the
    // implementation of the matrix products and nothing else.
    let logits_digest = match claim.mode {
        MODE_PLAIN => run(&model, &claim, Direct),
        MODE_CHECKED => panic!("mode checked is milestone M3: not built"),
        _ => unreachable!("Claim::decode accepts no other mode"),
    };

    // Step 7: the public values.
    start(&COMMIT);
    io::commit_slice(&claim_bytes);
    io::commit_slice(&logits_digest);
    end(&COMMIT);
}
