//! Tamper tests (milestone M4), the native side: what the guest in mode checked is given when
//! something was changed, and the reason it must then give for stopping.
//!
//! A request that the guest accepts is the starting point: a weights file, a claim whose reply is
//! the greedy reply, and the hints the witness wrote for it. A [`Case`] changes one thing, a
//! weight, a prompt token, a reply token or a hint, and says what must happen: which requirement
//! of the guest is no longer met ([`Reason`]). [`native`] runs the same steps as the guest
//! natively and names the first requirement that fails; `crates/sp1` runs the guest itself on
//! the same inputs and reads the reason out of its panic message.
//!
//! The expected reason of a changed hint is not taken from the check. It is worked out here from
//! the order of the hints as SPEC-0002, section 8, writes it down ([`Layout`]): the index of a
//! hinted value gives its product, block, head and position, and that is the check that must fail
//! first, because every hint before it is as it was.
//!
//! **No security claim.** A tamper test that passes shows that this change was rejected. It shows
//! nothing about changes that were not tried, and nothing about a prover who chooses a wrong
//! value with care: whether a wrong hint can pass the check of SPEC-0002 has not been worked out.
//! The native check and the guest share `crates/check`, so a sweep run natively says something
//! about the code the guest runs; it is still not a run of the guest.

use std::borrow::Cow;
use std::fmt;

use intgpt2_check::{hints_from_bytes, hints_to_bytes, Failure, ValuesDigest};
use intgpt2_claim::{Batch, Claim, MODE_CHECKED};
use intgpt2_model::{Config, Kind, Logits, Observer, ProductId, Products, Stage};
use sha2::{Digest, Sha256};

use crate::{
    check_batch, check_hints, commitment, witness, witness_batch, AnyModel, BatchRun, CheckedRun,
    Rejected, Threaded,
};

// ---------------------------------------------------------------------------------------------
// Where a hinted value lies
// ---------------------------------------------------------------------------------------------

/// The seven kinds of product in the order of their numbers (SPEC-0003, section 7).
pub const KINDS: [Kind; 7] = [
    Kind::Attn,
    Kind::Scores,
    Kind::Mix,
    Kind::Proj,
    Kind::Fc,
    Kind::MlpProj,
    Kind::Head,
];

/// The number of a kind of product, 1 to 7, and a short name, as the documents write them.
pub fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Attn => "product 1 (query, key and value)",
        Kind::Scores => "product 2 (scores)",
        Kind::Mix => "product 3 (mix)",
        Kind::Proj => "product 4 (projection)",
        Kind::Fc => "product 5 (first MLP matrix)",
        Kind::MlpProj => "product 6 (second MLP matrix)",
        Kind::Head => "product 7 (output head)",
    }
}

/// The hinted values of one product in one call of the forward pass: a run of the hints.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Segment {
    pub kind: Kind,
    /// The block; `n_layer` for the output head, which is how the forward pass numbers it
    /// (`ProductId::layer`) and how a failure reports it.
    pub block: usize,
    /// The head, for products 2 and 3; 0 otherwise.
    pub head: usize,
    /// The positions of the call: `first..first + new`.
    pub first: usize,
    pub new: usize,
    /// Index of the first hinted value of the run, and how many values it has.
    pub start: usize,
    pub len: usize,
    /// Hinted values per position; `None` for product 2, where position `t` has `t + 1`.
    pub row: Option<usize>,
}

/// One hinted value: its product, block, head and position, and which entry of that position's
/// results it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub kind: Kind,
    pub block: usize,
    pub head: usize,
    pub position: usize,
    pub entry: usize,
}

impl Place {
    /// The check that fails when this value is wrong and every value before it is right.
    pub fn failure(&self) -> Failure {
        Failure::Check {
            request: 0,
            kind: self.kind,
            block: self.block,
            head: self.head,
            position: self.position,
        }
    }
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}, block {}, head {}, position {}, entry {}",
            kind_name(self.kind),
            self.block,
            self.head,
            self.position,
            self.entry
        )
    }
}

/// How many results per position each product of a model has, written out from the model's
/// specification and from nothing else: not from the forward pass, not from `intgpt2_check`, and
/// not from the `Shape` that the model states for the check (a test compares the two).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sizes {
    pub n_layer: usize,
    /// Heads with a product 2 and a product 3 of their own.
    pub n_head: usize,
    /// Results per position of product 1.
    pub attn: usize,
    /// Results per position of product 3, per head.
    pub d_head: usize,
    /// Results per position of product 4.
    pub proj: usize,
    /// Results per position of product 5.
    pub fc: usize,
    /// Results per position of product 6.
    pub mlp_proj: usize,
    /// Results per position of product 7.
    pub vocab: usize,
}

impl Sizes {
    /// The integer GPT-2: SPEC-0002, section 8, with the `d`, `F`, `H` and `V` of SPEC-0003.
    pub fn gpt2(cfg: &Config) -> Sizes {
        let (d, f, h) = (cfg.n_embd, cfg.d_mlp, cfg.n_head);
        Sizes {
            n_layer: cfg.n_layer,
            n_head: h,
            attn: 3 * d,
            d_head: d / h,
            proj: d,
            fc: f,
            mlp_proj: d,
            vocab: cfg.vocab,
        }
    }

    /// The integer Gemma 3: SPEC-0004, section 7.3, with the `R1 = (H + 2 G) * d_head`, `d`, `F`,
    /// `H` and `V` of its section 3. Product 5 has `2F` results; the heads are the query heads.
    pub fn gemma3(cfg: &intgemma3_model::Config) -> Sizes {
        let (d, f, h, g, dh) = (
            cfg.n_embd,
            cfg.d_mlp,
            cfg.n_head,
            cfg.n_kv_head,
            cfg.d_head,
        );
        Sizes {
            n_layer: cfg.n_layer,
            n_head: h,
            attn: (h + 2 * g) * dh,
            d_head: dh,
            proj: d,
            fc: 2 * f,
            mlp_proj: d,
            vocab: cfg.vocab,
        }
    }

    /// Those of a model of either architecture.
    pub fn of(model: &AnyModel) -> Sizes {
        match model {
            AnyModel::Gpt2(m) => Sizes::gpt2(&m.w.cfg),
            AnyModel::Gemma3(m) => Sizes::gemma3(&m.w.cfg),
        }
    }
}

/// The order of the hints of a request, written out from SPEC-0002, section 8 (and, for the
/// integer Gemma 3, from SPEC-0004, section 7.3, which is the same order with other sizes), and
/// from nothing else: not from the forward pass and not from `intgpt2_check`. The tests compare it
/// with the products the forward pass really asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub segments: Vec<Segment>,
    /// The number of hinted values of the request.
    pub len: usize,
}

impl Layout {
    /// For a request of `p` prompt tokens and `r` reply tokens of the integer GPT-2.
    pub fn new(cfg: &Config, p: usize, r: usize) -> Layout {
        Layout::of(&Sizes::gpt2(cfg), p, r)
    }

    /// For a request of `p` prompt tokens and `r` reply tokens of the integer Gemma 3.
    pub fn gemma3(cfg: &intgemma3_model::Config, p: usize, r: usize) -> Layout {
        Layout::of(&Sizes::gemma3(cfg), p, r)
    }

    /// For a request of `p` prompt tokens and `r` reply tokens, both at least 1, of a model with
    /// these sizes.
    pub fn of(sizes: &Sizes, p: usize, r: usize) -> Layout {
        assert!(p >= 1 && r >= 1);
        let h = sizes.n_head;
        // The calls: A, positions 0 to P - 2, only if P > 1; B, positions P - 1 to P + R - 2, with
        // the output head; C, position P + R - 1.
        let mut calls = Vec::new();
        if p > 1 {
            calls.push((0, p - 1, false));
        }
        calls.push((p - 1, r, true));
        calls.push((p + r - 1, 1, false));

        let mut segments = Vec::new();
        let mut at = 0;
        for (first, new, head) in calls {
            let mut push = |kind, block, hd, row: Option<usize>, len| {
                segments.push(Segment {
                    kind,
                    block,
                    head: hd,
                    first,
                    new,
                    start: at,
                    len,
                    row,
                });
                at += len;
            };
            // Position t has t + 1 scores: the positions first..first + new have this many.
            let triangle = new * first + new * (new + 1) / 2;
            for block in 0..sizes.n_layer {
                push(Kind::Attn, block, 0, Some(sizes.attn), new * sizes.attn);
                for hd in 0..h {
                    push(Kind::Scores, block, hd, None, triangle);
                    push(Kind::Mix, block, hd, Some(sizes.d_head), new * sizes.d_head);
                }
                push(Kind::Proj, block, 0, Some(sizes.proj), new * sizes.proj);
                push(Kind::Fc, block, 0, Some(sizes.fc), new * sizes.fc);
                push(
                    Kind::MlpProj,
                    block,
                    0,
                    Some(sizes.mlp_proj),
                    new * sizes.mlp_proj,
                );
            }
            if head {
                push(
                    Kind::Head,
                    sizes.n_layer,
                    0,
                    Some(sizes.vocab),
                    new * sizes.vocab,
                );
            }
        }
        Layout { segments, len: at }
    }

    /// Where the hinted value with this index lies.
    pub fn place(&self, index: usize) -> Place {
        assert!(index < self.len, "hint {index} of {}", self.len);
        let at = self.segments.partition_point(|s| s.start + s.len <= index);
        let seg = &self.segments[at];
        let mut rel = index - seg.start;
        let (position, entry) = match seg.row {
            Some(row) => (seg.first + rel / row, rel % row),
            None => {
                let mut position = seg.first;
                while rel > position {
                    rel -= position + 1;
                    position += 1;
                }
                (position, rel)
            }
        };
        Place {
            kind: seg.kind,
            block: seg.block,
            head: seg.head,
            position,
            entry,
        }
    }

    /// The index of a hinted value, or `None` if the request has no such value.
    pub fn index(&self, place: Place) -> Option<usize> {
        let seg = self.segments.iter().find(|s| {
            s.kind == place.kind
                && s.block == place.block
                && s.head == place.head
                && (s.first..s.first + s.new).contains(&place.position)
        })?;
        let row = place.position - seg.first;
        match seg.row {
            Some(len) => (place.entry < len).then(|| seg.start + row * len + place.entry),
            None => {
                // The rows of the positions before this one in the call, then the entry.
                let before = row * seg.first + row * (row + 1) / 2;
                (place.entry <= place.position).then(|| seg.start + before + place.entry)
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Why a run must stop
// ---------------------------------------------------------------------------------------------

/// The requirement of the guest that a run does not meet, in the order in which the guest makes
/// them (`crates/guest/src/main.rs`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    /// The first input is not a claim: the bytes are not the encoding of a batch of requests
    /// (`intgpt2_claim`), and the value says why. The guest stops here, before it reads the
    /// weights file. Milestone M12: the cases that change the number of requests in the bytes.
    Claim(intgpt2_claim::Error),
    /// The SHA-256 of the weights file is not the model commitment of the claim. The guest stops
    /// here, before it loads the file, reads a hint or makes a check.
    Commitment,
    /// The hints are not a whole number of 32-bit values.
    HintBytes,
    /// The hints do not have the number of values the request implies, a check of a product
    /// fails, or hints are left over: the value says which, and for a check its product, block,
    /// head and position.
    Hints(Failure),
    /// Every check passes, and the reply token with this index is not the top token of the
    /// logits before it. The guest's message does not carry the index; the native run does.
    Reply(usize),
    /// Anything else the native run refuses: another semantics identifier, a weights file that is
    /// not valid, a token or a number of positions out of range.
    Input(String),
}

impl Reason {
    /// The source file of the guest, as the guest program names it, in which the panic of this
    /// reason is raised.
    pub fn guest_file(&self) -> &'static str {
        match self {
            Reason::Hints(Failure::Check { .. })
            | Reason::Hints(Failure::Order { .. })
            | Reason::Hints(Failure::Unused { .. }) => "check/src/checked.rs",
            _ => "src/main.rs",
        }
    }

    /// The message the guest's panic must carry for this reason, word for word. The texts are
    /// those of `crates/guest/src/main.rs` and of `Checked::fail` in `crates/check`; a failure is
    /// printed by the `Debug` of `intgpt2_check::Failure`, which guest and host share.
    pub fn guest_message(&self) -> Option<String> {
        Some(match self {
            Reason::Claim(why) => format!("the first input is not a claim: {why:?}"),
            Reason::Commitment => {
                "the SHA-256 of the weights file is not the model commitment".to_string()
            }
            Reason::HintBytes => {
                "the hints are not a whole number of aligned 32-bit values".to_string()
            }
            Reason::Hints(length @ Failure::Length { .. }) => {
                format!("the hints do not have the length the request implies: {length:?}")
            }
            Reason::Hints(failure) => format!("mode checked rejects: {failure:?}"),
            Reason::Reply(_) => {
                "a reply token is not the top token of the logits before it".to_string()
            }
            Reason::Input(_) => return None,
        })
    }
}

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Reason::Claim(why) => write!(f, "claim: the first input is not a claim: {why:?}"),
            Reason::Commitment => write!(
                f,
                "commitment: the SHA-256 of the weights file is not the commitment of the claim"
            ),
            Reason::HintBytes => write!(f, "hints: not a whole number of 32-bit values"),
            Reason::Hints(Failure::Length { expected, found }) => match expected {
                Some(n) => write!(
                    f,
                    "length of the hints: {found} values where the request implies {n}"
                ),
                None => write!(f, "length of the hints: {found} values, none expected"),
            },
            Reason::Hints(Failure::Check {
                request,
                kind,
                block,
                head,
                position,
            }) => write!(
                f,
                "check: request {request}, {}, block {block}, head {head}, position {position}",
                kind_name(*kind)
            ),
            Reason::Hints(Failure::Order { kind, block, head }) => write!(
                f,
                "order of the products: {}, block {block}, head {head}",
                kind_name(*kind)
            ),
            Reason::Hints(Failure::Unused { left }) => write!(f, "unused hints: {left} left over"),
            Reason::Reply(i) => write!(
                f,
                "top-token rule: reply token {i} is not the top token of the logits before it"
            ),
            Reason::Input(text) => write!(f, "input: {text}"),
        }
    }
}

/// What the guest's steps give natively for these inputs: the claim, the weights file and the
/// hints as the bytes the guest would read. `Ok` if every requirement is met; otherwise the first
/// one that is not, in the guest's order. `digest` gives the digest of the hints, as for
/// [`check_hints`].
pub fn native(
    weights_file: &[u8],
    claim: &Claim,
    hint_bytes: &[u8],
    digest: &dyn ValuesDigest,
) -> Result<CheckedRun, Reason> {
    let rejected = |r: Rejected| match r {
        Rejected::Input(text) if text == "the commitments differ" => Reason::Commitment,
        Rejected::Input(text) => Reason::Input(text),
        Rejected::Check(failure) => Reason::Hints(failure),
        Rejected::Reply(i) => Reason::Reply(i),
    };
    match hints_from_bytes(hint_bytes) {
        Some(hints) => check_hints(weights_file, claim, &hints, digest).map_err(rejected),
        // The guest looks at the claim and the weights file before it looks at the hints: run
        // those steps on no hints at all, and only if they pass is the byte count the reason.
        None => match check_hints(weights_file, claim, &[], digest).map_err(rejected) {
            Err(Reason::Hints(_)) | Err(Reason::Reply(_)) | Ok(_) => Err(Reason::HintBytes),
            Err(other) => Err(other),
        },
    }
}

// ---------------------------------------------------------------------------------------------
// What stays as it was after a changed hint
// ---------------------------------------------------------------------------------------------

/// SHA-256 over 32-bit values as little-endian bytes, fed in pieces.
struct Words(Sha256);

impl Words {
    fn new() -> Self {
        Words(Sha256::new())
    }

    fn add(&mut self, values: &[i32]) {
        for chunk in values.chunks(4096) {
            let mut bytes = Vec::with_capacity(4 * chunk.len());
            for v in chunk {
                bytes.extend_from_slice(&v.to_le_bytes());
            }
            self.0.update(&bytes);
        }
    }

    fn finish(self) -> [u8; 32] {
        self.0.finalize().into()
    }
}

/// Takes every product from a list of hints and checks nothing: the forward pass as it would go
/// on if there were no check. Hashes the operands of every product it is asked for.
struct Unchecked<'h> {
    hints: &'h [i32],
    at: usize,
    short: bool,
    operands: Words,
}

impl Unchecked<'_> {
    fn take(&mut self, out: &mut [i32]) {
        match self.hints.get(self.at..self.at + out.len()) {
            Some(src) => out.copy_from_slice(src),
            None => {
                out.fill(0);
                self.short = true;
            }
        }
        self.at += out.len();
    }
}

impl Products for Unchecked<'_> {
    fn linear(&mut self, _: ProductId, _: &[u8], _: usize, _: usize, x: &[i32], y: &mut [i32]) {
        self.operands.add(x);
        self.take(y);
    }

    fn scores(&mut self, _: ProductId, q: &[i32], k: &[i32], _: usize, _: usize, s: &mut [i32]) {
        self.operands.add(q);
        self.operands.add(k);
        self.take(s);
    }

    fn mix(&mut self, _: ProductId, p: &[i32], v: &[i32], _: usize, _: usize, o: &mut [i32]) {
        self.operands.add(p);
        self.operands.add(v);
        self.take(o);
    }
}

/// Hashes the residual stream at every stage.
struct Residual(Words);

impl Observer for Residual {
    fn stage(&mut self, _: Stage, rows: &[i32]) {
        self.0.add(rows);
    }
}

/// Everything the forward pass computes from a list of hints when nothing is checked, as three
/// digests: of the operands of every product (the activations, queries, keys, attention weights
/// and values that the guest computes itself), of the residual stream after the embedding and
/// after each half block, and of the logits at the positions that predict a reply token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Downstream {
    pub operands: [u8; 32],
    pub residual: [u8; 32],
    pub logits: [u8; 32],
    /// The top token at each position that predicts a reply token.
    pub top: Vec<u32>,
}

/// Runs the forward pass over the prompt followed by the reply, in the calls of the guest, with
/// every product taken from `hints` and none checked.
pub fn downstream(
    weights_file: &[u8],
    prompt: &[u32],
    reply: &[u32],
    hints: &[i32],
) -> Result<Downstream, String> {
    let model = AnyModel::new(weights_file).map_err(|e| format!("weights file: {e:?}"))?;
    let vocab = model.vocab();
    let tokens: Vec<u32> = prompt.iter().chain(reply).copied().collect();
    let mut prod = Unchecked {
        hints,
        at: 0,
        short: false,
        operands: Words::new(),
    };
    let mut residual = Residual(Words::new());
    let mut st = model.start();
    let mut logits = Vec::new();
    for call in intgpt2_check::calls(prompt.len(), reply.len()) {
        let want = if call.head { Logits::All } else { Logits::None };
        let out = model
            .extend(
                &mut st,
                &tokens[call.first..call.end],
                want,
                &mut prod,
                &mut residual,
            )
            .map_err(|e| format!("{e:?}"))?;
        if call.head {
            logits = out;
        }
    }
    if prod.short || prod.at != hints.len() {
        return Err(format!(
            "{} hints given, {} asked for",
            hints.len(),
            prod.at
        ));
    }
    let mut digest = Words::new();
    digest.add(&logits);
    Ok(Downstream {
        operands: prod.operands.finish(),
        residual: residual.0.finish(),
        logits: digest.finish(),
        top: logits
            .chunks_exact(vocab)
            .map(|row| intgpt2_model::prim::argmax(row) as u32)
            .collect(),
    })
}

// ---------------------------------------------------------------------------------------------
// The cases
// ---------------------------------------------------------------------------------------------

/// What is done to the hints of a case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HintChange {
    /// Nothing: the hints of the honest request, as the witness wrote them.
    AsTheyWere,
    /// Made again by the witness for the claim and the weights file as changed.
    MadeAgain,
    /// One value changed: `delta` added to it, wrapping.
    Add { index: usize, delta: i32 },
    /// Two values exchanged.
    Exchange { a: usize, b: usize },
    /// The last value left out.
    OneValueShort,
    /// One value more, a zero, after the last.
    OneValueLong,
    /// The last byte left out: not a whole number of values.
    OneByteShort,
}

/// One change to a request the guest accepts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// A byte of the weights file, by its offset, and the bits to flip in it.
    pub weight: Option<(usize, u8)>,
    /// With a changed weight: also set the commitment of the claim to the SHA-256 of the changed
    /// file. That is a claim about another model, not a tampered claim about this one.
    pub recommit: bool,
    /// A prompt token: its index and the token that takes its place.
    pub prompt: Option<(usize, u32)>,
    /// A reply token: its index and the token that takes its place.
    pub reply: Option<(usize, u32)>,
    pub hints: HintChange,
}

impl Change {
    fn none() -> Change {
        Change {
            weight: None,
            recommit: false,
            prompt: None,
            reply: None,
            hints: HintChange::AsTheyWere,
        }
    }

    fn hints(hints: HintChange) -> Change {
        Change {
            hints,
            ..Change::none()
        }
    }
}

/// What must happen to a case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expect {
    /// The guest runs to its end and commits the claim it was given.
    Accept,
    /// The guest stops, for this reason, and commits nothing.
    Stop(Reason),
}

impl fmt::Display for Expect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expect::Accept => write!(f, "accepted"),
            Expect::Stop(reason) => write!(f, "{reason}"),
        }
    }
}

/// One tamper case: a change, in words and as data, and what must happen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Case {
    /// A short name that does not depend on the request.
    pub name: &'static str,
    /// The change in words, with the places of this request.
    pub what: String,
    pub change: Change,
    pub expect: Expect,
}

/// The inputs of the guest for one case: what it reads as its claim, its weights file and its
/// hints.
pub struct Inputs<'a> {
    pub claim: Claim,
    pub weights: Cow<'a, [u8]>,
    pub hint_bytes: Vec<u8>,
}

/// A request the guest accepts, with what the cases are made from.
pub struct Base<'a> {
    pub weights: &'a [u8],
    /// What gives the digest of the hints to every native run of the check made from this base
    /// ([`check_hints`]).
    pub digest: &'a dyn ValuesDigest,
    /// The claim, in mode checked.
    pub claim: Claim,
    /// The hints the witness wrote for it.
    pub hints: Vec<i32>,
    /// The sizes of the model's products, from its specification.
    pub sizes: Sizes,
    pub layout: Layout,
}

impl<'a> Base<'a> {
    /// Fails unless the claim names this weights file and this semantics, the reply is the greedy
    /// reply, and the native check accepts the hints of the witness: a tamper test means
    /// something only if the request it starts from passes.
    pub fn new(
        weights: &'a [u8],
        claim: &Claim,
        digest: &'a dyn ValuesDigest,
    ) -> Result<Base<'a>, String> {
        let claim = Claim {
            mode: MODE_CHECKED,
            ..claim.clone()
        };
        if claim.commitment != commitment(weights) {
            return Err("the request names another weights file: the commitments differ".into());
        }
        let model = AnyModel::new(weights).map_err(|e| format!("weights file: {e:?}"))?;
        crate::require_semantics(&model, &claim)?;
        let sizes = Sizes::of(&model);
        let w = witness(weights, &claim.prompt, &claim.reply, &mut Threaded::new())?;
        if w.top != claim.reply {
            return Err("the reply is not the greedy reply of this model to the prompt".into());
        }
        let layout = Layout::of(&sizes, claim.prompt.len(), claim.reply.len());
        if layout.len != w.hints.len() {
            return Err(format!(
                "the witness wrote {} hints, the order of the specification has {}",
                w.hints.len(),
                layout.len
            ));
        }
        check_hints(weights, &claim, &w.hints, digest)
            .map_err(|e| format!("the native check rejects the honest request: {e:?}"))?;
        Ok(Base {
            weights,
            digest,
            claim,
            hints: w.hints,
            sizes,
            layout,
        })
    }

    /// The inputs of the guest after a change.
    pub fn inputs(&self, change: &Change) -> Result<Inputs<'a>, String> {
        let mut claim = self.claim.clone();
        let mut weights = Cow::Borrowed(self.weights);
        if let Some((offset, flip)) = change.weight {
            weights.to_mut()[offset] ^= flip;
            if change.recommit {
                claim.commitment = commitment(&weights);
            }
        }
        if let Some((index, token)) = change.prompt {
            claim.prompt[index] = token;
        }
        if let Some((index, token)) = change.reply {
            claim.reply[index] = token;
        }
        let mut hints = match change.hints {
            HintChange::MadeAgain => {
                witness(&weights, &claim.prompt, &claim.reply, &mut Threaded::new())?.hints
            }
            _ => self.hints.clone(),
        };
        match change.hints {
            HintChange::Add { index, delta } => hints[index] = hints[index].wrapping_add(delta),
            HintChange::Exchange { a, b } => hints.swap(a, b),
            HintChange::OneValueShort => {
                hints.pop();
            }
            HintChange::OneValueLong => hints.push(0),
            _ => {}
        }
        let mut hint_bytes = hints_to_bytes(&hints);
        if change.hints == HintChange::OneByteShort {
            hint_bytes.pop();
        }
        Ok(Inputs {
            claim,
            weights,
            hint_bytes,
        })
    }

    /// The first hinted value from `from` on that can be changed by one without changing anything
    /// the forward pass computes from it: the operands of every product, the residual stream at
    /// every stage and every logit stay as they were ([`downstream`]), because the value is
    /// rounded away when it is requantised. Returns the index and the change, plus or minus one.
    pub fn absorbed(&self, from: usize, tries: usize) -> Result<Option<(usize, i32)>, String> {
        let (prompt, reply) = (&self.claim.prompt, &self.claim.reply);
        let honest = downstream(self.weights, prompt, reply, &self.hints)?;
        let mut hints = self.hints.clone();
        for index in (from..self.hints.len()).take(tries) {
            for delta in [1, -1] {
                hints[index] = self.hints[index].wrapping_add(delta);
                let same = downstream(self.weights, prompt, reply, &hints)? == honest;
                hints[index] = self.hints[index];
                if same {
                    return Ok(Some((index, delta)));
                }
            }
        }
        Ok(None)
    }

    /// The tamper cases of this request, cheapest first for the guest: a case that stops early
    /// in the guest's run comes before one that stops late. Needs a prompt of at least two tokens
    /// and a reply of at least three.
    pub fn cases(&self) -> Result<Vec<Case>, String> {
        let (p, r) = (self.claim.prompt.len(), self.claim.reply.len());
        if p < 2 || r < 3 {
            return Err(format!(
                "the cases need a prompt of at least 2 tokens and a reply of at least 3; got {p} + {r}"
            ));
        }
        let sizes = &self.sizes;
        let (l, h, vocab) = (sizes.n_layer, sizes.n_head, sizes.vocab as u32);
        let n = self.hints.len();
        let mut cases = Vec::new();
        let check = |place: Place| Expect::Stop(Reason::Hints(place.failure()));
        let attn = |position| Place {
            kind: Kind::Attn,
            block: 0,
            head: 0,
            position,
            entry: 0,
        };
        let other = |token: u32| (token + 1) % vocab;

        // --- A changed weight: one byte of the weights file, the claim as it was. ---
        let size = self.weights.len();
        for (name, offset, which) in [
            ("weight-first-byte", 0, "the first byte"),
            ("weight-middle-byte", size / 2, "the byte in the middle"),
            ("weight-last-byte", size - 1, "the last byte"),
        ] {
            cases.push(Case {
                name,
                what: format!(
                    "{which} of the weights file (offset {offset} of {size}) has its lowest bit flipped; claim and hints as they were"
                ),
                change: Change {
                    weight: Some((offset, 1)),
                    ..Change::none()
                },
                expect: Expect::Stop(Reason::Commitment),
            });
        }

        // --- The hints as a whole: their length. ---
        cases.push(Case {
            name: "hints-one-byte-short",
            what: format!("the last byte of the hints left out: {} bytes", 4 * n - 1),
            change: Change::hints(HintChange::OneByteShort),
            expect: Expect::Stop(Reason::HintBytes),
        });
        cases.push(Case {
            name: "hints-one-value-short",
            what: format!("the last hinted value left out: {} values", n - 1),
            change: Change::hints(HintChange::OneValueShort),
            expect: Expect::Stop(Reason::Hints(Failure::Length {
                expected: Some(n),
                found: n - 1,
            })),
        });
        cases.push(Case {
            name: "hints-one-value-long",
            what: format!("one value more, a zero, after the last: {} values", n + 1),
            change: Change::hints(HintChange::OneValueLong),
            expect: Expect::Stop(Reason::Hints(Failure::Length {
                expected: Some(n),
                found: n + 1,
            })),
        });

        // --- Single hints that the guest reaches early. ---
        cases.push(Case {
            name: "hint-first-value",
            what: format!(
                "the first hinted value (hint 0: {}) plus 1",
                self.layout.place(0)
            ),
            change: Change::hints(HintChange::Add { index: 0, delta: 1 }),
            expect: check(self.layout.place(0)),
        });

        // A change that only the check can catch: it leaves every later integer as it was.
        let from = self.layout.segments[0].len / 2 + 1;
        let (index, delta) = self.absorbed(from, 4096)?.ok_or(format!(
            "no hinted value among the 4096 from hint {from} on can be changed by one without changing a later value"
        ))?;
        cases.push(Case {
            name: "hint-absorbed",
            what: format!(
                "hint {index} ({}) {} 1, a change that the requantisation rounds away: the operands of every product, the residual stream and every logit stay as they were, so nothing but the check can notice it",
                self.layout.place(index),
                if delta > 0 { "plus" } else { "minus" }
            ),
            change: Change::hints(HintChange::Add { index, delta }),
            expect: check(self.layout.place(index)),
        });

        // Two neighbours of one position's results exchanged, and two values far apart.
        // The first run of hints is product 1 of block 0: its results, position after position
        // (3d of them per position for the integer GPT-2).
        let row = sizes.attn;
        let a = (row / 2..row - 1)
            .find(|&i| self.hints[i] != self.hints[i + 1])
            .ok_or("no two unequal neighbours among the results of the first position")?;
        cases.push(Case {
            name: "hints-neighbours-exchanged",
            what: format!(
                "hints {a} and {} exchanged, two neighbours among the results of one position ({})",
                a + 1,
                self.layout.place(a)
            ),
            change: Change::hints(HintChange::Exchange { a, b: a + 1 }),
            expect: check(self.layout.place(a)),
        });
        let a = (2..row)
            .find(|&i| self.hints[i] != self.hints[n - 1 - i])
            .ok_or("no unequal pair of an early and a late hint")?;
        cases.push(Case {
            name: "hints-far-apart-exchanged",
            what: format!(
                "hints {a} and {} exchanged ({}; and {}): the first of the two is the first check to fail",
                n - 1 - a,
                self.layout.place(a),
                self.layout.place(n - 1 - a)
            ),
            change: Change::hints(HintChange::Exchange { a, b: n - 1 - a }),
            expect: check(self.layout.place(a)),
        });

        // --- A changed prompt token, the hints as they were: the first check that has the token's
        // position among its operands fails, product 1 of block 0. ---
        let token = other(self.claim.prompt[0]);
        cases.push(Case {
            name: "prompt-first-token-old-hints",
            what: format!(
                "prompt token 0 changed from {} to {token}; the hints as they were",
                self.claim.prompt[0]
            ),
            change: Change {
                prompt: Some((0, token)),
                ..Change::none()
            },
            expect: check(attn(0)),
        });

        // --- One value of each kind of product. Products 1 to 6 at places of the first call, in
        // blocks from the first to the last, so that the guest stops early; product 7 comes with
        // the late cases. ---
        let span = p - 1;
        let spread = |i: usize, of: usize| ((2 * i + 1) * of / 12).min(of - 1);
        let picks = [
            (Kind::Attn, 0, 1000 % sizes.attn, 1),
            (Kind::Scores, (7 * h) / 12, usize::MAX, -1),
            (Kind::Mix, (2 * h) / 12, sizes.d_head / 2, 1),
            (Kind::Proj, 0, 700 % sizes.proj, -1),
            (Kind::Fc, 0, sizes.fc - 1, 1),
            (Kind::MlpProj, 0, 5 % sizes.mlp_proj, -1),
        ];
        const NAMES: [&str; 7] = [
            "hint-product-1",
            "hint-product-2",
            "hint-product-3",
            "hint-product-4",
            "hint-product-5",
            "hint-product-6",
            "hint-product-7",
        ];
        for (i, (kind, head, entry, delta)) in picks.into_iter().enumerate() {
            let position = spread(i, span);
            let place = Place {
                kind,
                block: spread(i, l),
                head,
                position,
                // A score in the middle of the position's row.
                entry: if entry == usize::MAX {
                    position / 2
                } else {
                    entry
                },
            };
            cases.push(self.one_hint(NAMES[i], place, delta)?);
        }

        // --- Later in the guest's run: the second call starts at the last prompt token. ---
        let token = other(self.claim.prompt[p - 1]);
        cases.push(Case {
            name: "prompt-last-token-old-hints",
            what: format!(
                "prompt token {} (the last) changed from {} to {token}; the hints as they were",
                p - 1,
                self.claim.prompt[p - 1]
            ),
            change: Change {
                prompt: Some((p - 1, token)),
                ..Change::none()
            },
            expect: check(attn(p - 1)),
        });
        let reply_places = [(0, "first"), (r / 2, "middle"), (r - 1, "last")];
        const REPLY_OLD: [&str; 3] = [
            "reply-first-token-old-hints",
            "reply-middle-token-old-hints",
            "reply-last-token-old-hints",
        ];
        const REPLY_AGAIN: [&str; 3] = [
            "reply-first-token-hints-made-again",
            "reply-middle-token-hints-made-again",
            "reply-last-token-hints-made-again",
        ];
        let reply_old = |k: usize| {
            let (index, which) = reply_places[k];
            let token = other(self.claim.reply[index]);
            Case {
                name: REPLY_OLD[k],
                what: format!(
                    "reply token {index} (the {which}; it is the input of position {}) changed from {} to {token}; the hints as they were",
                    p + index,
                    self.claim.reply[index]
                ),
                change: Change {
                    reply: Some((index, token)),
                    ..Change::none()
                },
                expect: check(attn(p + index)),
            }
        };
        cases.push(reply_old(0));
        cases.push(reply_old(1));

        // Product 7: a logit before requantisation, at the position that predicts the middle
        // reply token, with its top bit flipped.
        let place = Place {
            kind: Kind::Head,
            block: l,
            head: 0,
            position: p - 1 + r / 2,
            entry: sizes.vocab / 2,
        };
        cases.push(self.one_hint(NAMES[6], place, i32::MIN)?);

        // The last reply token is the input of the last position, which the third call
        // processes; no position that predicts a reply token reads it.
        cases.push(reply_old(2));
        let last = self.layout.place(n - 1);
        cases.push(Case {
            name: "hint-last-value",
            what: format!("the last hinted value (hint {}: {last}) minus 1", n - 1),
            change: Change::hints(HintChange::Add {
                index: n - 1,
                delta: -1,
            }),
            expect: check(last),
        });

        // --- Hints made again honestly for the changed claim: every check passes, and the rule
        // that each reply token is the top token must refuse. These are full runs. ---
        cases.push(self.prompt_with_honest_hints()?);
        for (k, (index, which)) in reply_places.into_iter().enumerate() {
            let token = other(self.claim.reply[index]);
            let change = Change {
                reply: Some((index, token)),
                hints: HintChange::MadeAgain,
                ..Change::none()
            };
            // The logits before reply token `index` do not depend on it, so the top token there is
            // still the old one, and the tokens before it are unchanged.
            let inputs = self.inputs(&change)?;
            let again = witness(
                &inputs.weights,
                &inputs.claim.prompt,
                &inputs.claim.reply,
                &mut Threaded::new(),
            )?;
            if again.top[..=index] != self.claim.reply[..=index] {
                return Err(format!(
                    "reply token {index}: the top tokens up to it changed"
                ));
            }
            cases.push(Case {
                name: REPLY_AGAIN[k],
                what: format!(
                    "reply token {index} (the {which}) changed from {} to {token}; the hints made again by the witness for the changed reply",
                    self.claim.reply[index]
                ),
                change,
                expect: Expect::Stop(Reason::Reply(index)),
            });
        }

        // --- What the guest does not refuse, and must not: a claim about another model. ---
        cases.push(self.another_model()?);

        // --- The control: nothing changed. ---
        cases.push(Case {
            name: "control",
            what: "nothing changed: the honest request under the same harness".to_string(),
            change: Change::none(),
            expect: Expect::Accept,
        });
        Ok(cases)
    }

    /// One hinted value changed by `delta`.
    fn one_hint(&self, name: &'static str, place: Place, delta: i32) -> Result<Case, String> {
        let index = self
            .layout
            .index(place)
            .ok_or(format!("{name}: the request has no hint at {place}"))?;
        let how = match delta {
            1 => "plus 1".to_string(),
            -1 => "minus 1".to_string(),
            i32::MIN => "with its top bit flipped".to_string(),
            other => format!("plus {other}"),
        };
        Ok(Case {
            name,
            what: format!("hint {index} ({place}) {how}"),
            change: Change::hints(HintChange::Add { index, delta }),
            expect: Expect::Stop(Reason::Hints(place.failure())),
        })
    }

    /// A prompt token changed, with hints made again for the changed prompt and the old reply.
    ///
    /// The case that must be refused needs a change for which the old reply is no longer the
    /// greedy reply. It is looked for from the last prompt token backwards, with up to 16 other
    /// tokens at each place; the native forward pass, which computes its products itself, says
    /// where the reply first differs, and the top-token rule must refuse there.
    ///
    /// A model may give the same reply to every changed prompt that was tried (two of the
    /// synthetic models do: they write one token whatever they read). Then the claim with the
    /// changed prompt is true, the guest must accept it, and the case says so under another
    /// name: it shows what a changed prompt alone does not make the guest refuse.
    fn prompt_with_honest_hints(&self) -> Result<Case, String> {
        let vocab = self.sizes.vocab as u32;
        let last = self.claim.prompt.len() - 1;
        for index in (0..=last).rev() {
            for step in 1..vocab.min(17) {
                let token = (self.claim.prompt[index] + step) % vocab;
                let mut prompt = self.claim.prompt.clone();
                prompt[index] = token;
                let w = witness(
                    self.weights,
                    &prompt,
                    &self.claim.reply,
                    &mut Threaded::new(),
                )?;
                let differs = w
                    .top
                    .iter()
                    .zip(&self.claim.reply)
                    .position(|(a, b)| a != b);
                if let Some(first) = differs {
                    return Ok(Case {
                        name: "prompt-token-hints-made-again",
                        what: format!(
                            "prompt token {index} changed from {} to {token}; the hints made again by the witness for the changed prompt and the old reply. The greedy reply to the changed prompt has token {} where the old reply has {}, at reply token {first}",
                            self.claim.prompt[index], w.top[first], self.claim.reply[first]
                        ),
                        change: Change {
                            prompt: Some((index, token)),
                            hints: HintChange::MadeAgain,
                            ..Change::none()
                        },
                        expect: Expect::Stop(Reason::Reply(first)),
                    });
                }
            }
        }
        let token = (self.claim.prompt[last] + 1) % vocab;
        Ok(Case {
            name: "another-prompt-with-the-same-reply",
            what: format!(
                "prompt token {last} changed from {} to {token}; the hints made again by the witness. This model gives the same greedy reply to every changed prompt that was tried, so the claim with the changed prompt is true. Not a rejection: the guest accepts it and commits the changed prompt",
                self.claim.prompt[last]
            ),
            change: Change {
                prompt: Some((last, token)),
                hints: HintChange::MadeAgain,
                ..Change::none()
            },
            expect: Expect::Accept,
        })
    }

    /// One weight changed and the commitment of the claim set to the SHA-256 of the changed file,
    /// with hints made again: a request about another model. If the old reply is still that
    /// model's greedy reply the guest accepts, and must: every requirement is met. Looked for
    /// from the last byte of the file backwards.
    fn another_model(&self) -> Result<Case, String> {
        let size = self.weights.len();
        for offset in (size.saturating_sub(64)..size).rev() {
            let change = Change {
                weight: Some((offset, 1)),
                recommit: true,
                hints: HintChange::MadeAgain,
                ..Change::none()
            };
            let inputs = self.inputs(&change)?;
            if AnyModel::new(&inputs.weights).is_err() {
                continue;
            }
            let w = witness(
                &inputs.weights,
                &inputs.claim.prompt,
                &inputs.claim.reply,
                &mut Threaded::new(),
            )?;
            if w.top == inputs.claim.reply {
                return Ok(Case {
                    name: "another-model-with-its-own-commitment",
                    what: format!(
                        "the byte at offset {offset} of the weights file has its lowest bit flipped, the commitment of the claim is the SHA-256 of the changed file, and the hints are made again: a request about another model, whose greedy reply to this prompt is the same reply. Not a rejection: this shows what the guest cannot refuse"
                    ),
                    change,
                    expect: Expect::Accept,
                });
            }
        }
        Err("no changed weight among the last 64 bytes leaves the greedy reply as it was".into())
    }
}

// ---------------------------------------------------------------------------------------------
// The sweep
// ---------------------------------------------------------------------------------------------

/// The seed `intgpt2-sp1 sweep` (`intgpt2 sweep` until milestone M7) and the tests use unless another is given: the date the sweep was
/// written, 22 Nov 2026, as a number.
pub const SWEEP_SEED: u64 = 20261122;

/// A small seeded generator (SplitMix64), so that a sample can be made again from its seed. Not
/// for anything that needs unpredictable numbers.
pub struct SplitMix64(pub u64);

impl SplitMix64 {
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A number below `n`, which must not be 0. Slightly uneven for an `n` that is not a power of
    /// two; that does not matter for choosing test places.
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// The ways the sweep changes one hinted value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Twist {
    PlusOne,
    MinusOne,
    /// One bit flipped, chosen by the generator.
    OneBit,
    /// Another 32-bit word, chosen by the generator.
    AnotherWord,
}

pub const TWISTS: [Twist; 4] = [
    Twist::PlusOne,
    Twist::MinusOne,
    Twist::OneBit,
    Twist::AnotherWord,
];

impl Twist {
    pub fn name(&self) -> &'static str {
        match self {
            Twist::PlusOne => "plus-one",
            Twist::MinusOne => "minus-one",
            Twist::OneBit => "one-bit-flipped",
            Twist::AnotherWord => "another-word",
        }
    }

    /// The changed value: never the value itself.
    pub fn apply(&self, value: i32, rng: &mut SplitMix64) -> i32 {
        match self {
            Twist::PlusOne => value.wrapping_add(1),
            Twist::MinusOne => value.wrapping_sub(1),
            Twist::OneBit => value ^ (1i32 << rng.below(32)),
            Twist::AnotherWord => loop {
                let word = rng.next() as u32 as i32;
                if word != value {
                    return word;
                }
            },
        }
    }
}

/// What a sweep found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sweep {
    /// Changed sets of hints that were tried: one value changed in each.
    pub tried: u64,
    /// Of those, how many the native check rejected with the check that the place of the value
    /// implies: its product, block, head and position.
    pub as_expected: u64,
    /// Tried and rejected as expected, per way of changing a value, in the order of [`TWISTS`].
    pub by_twist: [(u64, u64); 4],
    /// Tried, per kind of product, in the order of [`KINDS`].
    pub by_kind: [u64; 7],
    /// The first few that went otherwise: accepted, or rejected for another reason.
    pub otherwise: Vec<String>,
}

/// Changes the hinted values with the given indices, one at a time and each in the given ways,
/// and runs the native check on every changed set of hints. Each must be rejected by the check
/// that the place of the value implies.
pub fn sweep(
    base: &Base,
    indices: impl IntoIterator<Item = usize>,
    twists: &[Twist],
    seed: u64,
) -> Sweep {
    let mut rng = SplitMix64(seed);
    let mut hints = base.hints.clone();
    let mut out = Sweep::default();
    for index in indices {
        let place = base.layout.place(index);
        let kind = KINDS.iter().position(|k| *k == place.kind).unwrap();
        for twist in twists {
            let t = TWISTS.iter().position(|x| x == twist).unwrap();
            hints[index] = twist.apply(base.hints[index], &mut rng);
            let found = check_hints(base.weights, &base.claim, &hints, base.digest).map(|_| ());
            out.tried += 1;
            out.by_twist[t].0 += 1;
            out.by_kind[kind] += 1;
            if found == Err(Rejected::Check(place.failure())) {
                out.as_expected += 1;
                out.by_twist[t].1 += 1;
            } else if out.otherwise.len() < 8 {
                out.otherwise.push(format!(
                    "hint {index} ({place}) {} from {} to {}: {found:?}",
                    twist.name(),
                    base.hints[index],
                    hints[index]
                ));
            }
            hints[index] = base.hints[index];
        }
    }
    out
}

/// `count` different indices below `len`, from the generator, in increasing order.
pub fn sample(len: usize, count: usize, rng: &mut SplitMix64) -> Vec<usize> {
    let mut seen = std::collections::BTreeSet::new();
    while seen.len() < count.min(len) {
        seen.insert(rng.below(len as u64) as usize);
    }
    seen.into_iter().collect()
}

/// `count` different hinted values of each of the seven kinds of product, from the generator, in
/// increasing order. A sample over all hints of a large model falls mostly on the two widest
/// products; this one reaches every kind.
pub fn sample_per_kind(layout: &Layout, count: usize, rng: &mut SplitMix64) -> Vec<usize> {
    let mut out = Vec::new();
    for kind in KINDS {
        let runs: Vec<&Segment> = layout.segments.iter().filter(|s| s.kind == kind).collect();
        let total: usize = runs.iter().map(|s| s.len).sum();
        for nth in sample(total, count, rng) {
            // The nth value of this kind, counted over its runs in order.
            let mut rest = nth;
            for seg in &runs {
                if rest < seg.len {
                    out.push(seg.start + rest);
                    break;
                }
                rest -= seg.len;
            }
        }
    }
    out.sort_unstable();
    out
}

/// The lines `intgpt2-sp1 sweep` (`intgpt2 sweep` until milestone M7) prints about a sweep.
pub fn sweep_report(s: &Sweep) -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    for (twist, (tried, ok)) in TWISTS.iter().zip(s.by_twist) {
        if tried > 0 {
            writeln!(
                out,
                "SWEEP change={} tried={tried} rejected_by_the_expected_check={ok}",
                twist.name()
            )
            .unwrap();
        }
    }
    let kinds: Vec<String> = s
        .by_kind
        .iter()
        .enumerate()
        .map(|(i, n)| format!("product_{}={n}", i + 1))
        .collect();
    writeln!(out, "SWEEP tried per kind of product: {}", kinds.join(" ")).unwrap();
    for line in &s.otherwise {
        writeln!(out, "SWEEP OTHERWISE {line}").unwrap();
    }
    writeln!(
        out,
        "SWEEP total tried={} rejected_by_the_expected_check={} otherwise={}",
        s.tried,
        s.as_expected,
        s.tried - s.as_expected
    )
    .unwrap();
    out
}

// ---------------------------------------------------------------------------------------------
// The tamper cases of a batch (milestone M12)
// ---------------------------------------------------------------------------------------------

/// What the guest's steps give natively for these inputs, the claim as the bytes the guest would
/// read: [`native`] for a batch of requests. `Ok` if every requirement is met; otherwise the first
/// one that is not, in the guest's order.
pub fn native_batch(
    weights_file: &[u8],
    claim_bytes: &[u8],
    hint_bytes: &[u8],
    digest: &dyn ValuesDigest,
) -> Result<BatchRun, Reason> {
    let batch = Batch::decode(claim_bytes).map_err(Reason::Claim)?;
    let rejected = |r: Rejected| match r {
        Rejected::Input(text) if text == "the commitments differ" => Reason::Commitment,
        Rejected::Input(text) => Reason::Input(text),
        Rejected::Check(failure) => Reason::Hints(failure),
        Rejected::Reply(i) => Reason::Reply(i),
    };
    let run = |hints: &[i32]| check_batch(weights_file, &batch, hints, digest).map_err(|e| rejected(e.why));
    match hints_from_bytes(hint_bytes) {
        Some(hints) => run(&hints),
        None => match run(&[]) {
            Err(Reason::Hints(_)) | Err(Reason::Reply(_)) | Ok(_) => Err(Reason::HintBytes),
            Err(other) => Err(other),
        },
    }
}

/// One tamper case of a batch: the inputs of the guest after one change, and what must happen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatchCase {
    /// A short name that does not depend on the batch.
    pub name: &'static str,
    /// The change in words, with the places of this batch.
    pub what: String,
    /// What the guest reads as its claim.
    pub claim_bytes: Vec<u8>,
    /// What it reads as its hints.
    pub hint_bytes: Vec<u8>,
    pub expect: Expect,
}

/// A batch of requests that the guest accepts, with what its cases are made from.
pub struct BatchBase<'a> {
    pub weights: &'a [u8],
    pub digest: &'a dyn ValuesDigest,
    /// The batch, in mode checked.
    pub batch: Batch,
    /// The hints the witness wrote for it: those of its requests, one after the other.
    pub hints: Vec<i32>,
    /// The number of hints of each request.
    pub lens: Vec<usize>,
    vocab: u32,
}

impl<'a> BatchBase<'a> {
    /// Fails unless there are at least two requests, all of this weights file and its semantics,
    /// every reply is the greedy reply, and the native check accepts the hints of the witness.
    pub fn new(
        weights: &'a [u8],
        claims: &[Claim],
        digest: &'a dyn ValuesDigest,
    ) -> Result<BatchBase<'a>, String> {
        let claims: Vec<Claim> = claims
            .iter()
            .map(|c| Claim {
                mode: MODE_CHECKED,
                ..c.clone()
            })
            .collect();
        let batch = Batch::from_claims(&claims)
            .ok_or("the requests do not make a batch: none, too many, or not of one model")?;
        if batch.requests.len() < 2 {
            return Err("the cases of a batch need at least two requests".into());
        }
        if batch.commitment != commitment(weights) {
            return Err("the requests name another weights file: the commitments differ".into());
        }
        let model = AnyModel::new(weights).map_err(|e| format!("weights file: {e:?}"))?;
        crate::require_semantics(&model, &claims[0])?;
        let (hints, each) = witness_batch(weights, &batch, &mut Threaded::new())?;
        for (n, (w, request)) in each.iter().zip(&batch.requests).enumerate() {
            if w.top != request.reply {
                return Err(format!(
                    "the reply of request {n} is not the greedy reply of this model to its prompt"
                ));
            }
        }
        let shape = model.shape();
        let lens: Vec<usize> = batch
            .sizes()
            .iter()
            .map(|&(p, r)| intgpt2_check::hint_len_of(shape, p, r).unwrap_or(0))
            .collect();
        if lens.iter().sum::<usize>() != hints.len() {
            return Err("the witness wrote another number of hints than the requests imply".into());
        }
        check_batch(weights, &batch, &hints, digest)
            .map_err(|e| format!("the native check rejects the honest batch: {e:?}"))?;
        Ok(BatchBase {
            weights,
            digest,
            batch,
            hints,
            lens,
            vocab: model.vocab() as u32,
        })
    }

    /// The tamper cases of this batch, beside those of one request ([`Base::cases`]), cheapest
    /// first for the guest: the number of requests changed in the bytes of the claim, one more
    /// and one fewer; a request repeated and a request dropped, with the hints as they were; two
    /// requests exchanged in the claim, with the hints as they were; a token of one request
    /// changed, a reply token of the first request and a prompt token of the last, with the hints
    /// as they were; and the control, the batch as it is. A case that passes shows that this
    /// change was refused, and nothing about changes that were not tried.
    pub fn cases(&self) -> Vec<BatchCase> {
        let batch = &self.batch;
        let n = batch.requests.len();
        let last = n - 1;
        let total = self.hints.len();
        let hint_bytes = hints_to_bytes(&self.hints);
        let honest = batch.encode();
        let case = |name, what: String, claim_bytes: Vec<u8>, expect| BatchCase {
            name,
            what,
            claim_bytes,
            hint_bytes: hint_bytes.clone(),
            expect,
        };
        let stop = |reason| Expect::Stop(reason);
        let attn = |request, position| {
            stop(Reason::Hints(Failure::Check {
                request,
                kind: Kind::Attn,
                block: 0,
                head: 0,
                position,
            }))
        };
        let other = |token: u32| (token + 1) % self.vocab;
        let mut cases = Vec::new();

        // --- The number of requests, changed in the bytes alone. The field lies after the
        // version, the mode, the commitment and the semantics identifier. ---
        let at = 4 + 4 + 32 + 4 + batch.semantics.len();
        for (name, count, which) in [
            ("batch-count-one-more", n as u32 + 1, "one more than there are"),
            ("batch-count-one-fewer", n as u32 - 1, "one fewer than there are"),
        ] {
            let mut bytes = honest.clone();
            bytes[at..at + 4].copy_from_slice(&count.to_le_bytes());
            let why = match Batch::decode(&bytes) {
                Err(why) => stop(Reason::Claim(why)),
                Ok(_) => Expect::Accept,
            };
            cases.push(case(
                name,
                format!("the number of requests in the bytes of the claim set to {count}, {which}; the requests and the hints as they were"),
                bytes,
                why,
            ));
        }

        // --- A request repeated, a request dropped: well-formed claims of other batches, whose
        // hints would have another length. ---
        let mut repeated = batch.clone();
        repeated.requests.push(batch.requests[0].clone());
        cases.push(case(
            "batch-request-repeated",
            format!("request 0 a second time, after request {last}: {} requests; the hints as they were", n + 1),
            repeated.encode(),
            stop(Reason::Hints(Failure::Length {
                expected: Some(total + self.lens[0]),
                found: total,
            })),
        ));
        let mut dropped = batch.clone();
        dropped.requests.pop();
        cases.push(case(
            "batch-request-dropped",
            format!("request {last}, the last, left out: {last} requests; the hints as they were"),
            dropped.encode(),
            stop(Reason::Hints(Failure::Length {
                expected: Some(total - self.lens[last]),
                found: total,
            })),
        ));

        // --- Two requests exchanged in the claim, the hints as they were: the hints of request 0
        // are then those of what the claim calls request 1. The hints of a request begin with the
        // results of product 1 of block 0 for the positions of its first call, in order (SPEC-0002,
        // section 8), so the first position at which the two requests have another token is where
        // the first check fails, if both first calls reach it; with requests of the same sizes
        // that holds for every position, because everything before it is the same in both. Two
        // equal requests exchanged are the same batch. A pair for which neither holds is not
        // tried: the case is then left out. ---
        let (a, b) = (&batch.requests[0], &batch.requests[1]);
        let first_call = |r: &intgpt2_claim::Request| {
            if r.prompt.len() > 1 {
                r.prompt.len() - 1
            } else {
                r.reply.len()
            }
        };
        let same_sizes = (a.prompt.len(), a.reply.len()) == (b.prompt.len(), b.reply.len());
        let differ = a
            .prompt
            .iter()
            .chain(&a.reply)
            .zip(b.prompt.iter().chain(&b.reply))
            .position(|(x, y)| x != y);
        let expect = match differ {
            Some(position) if same_sizes || position < first_call(a).min(first_call(b)) => {
                Some(attn(0, position))
            }
            None if same_sizes => Some(Expect::Accept),
            _ => None,
        };
        if let Some(expect) = expect {
            let mut swapped = batch.clone();
            swapped.requests.swap(0, 1);
            cases.push(case(
                "batch-requests-swapped",
                "requests 0 and 1 exchanged in the claim; the hints as they were".to_string(),
                swapped.encode(),
                expect,
            ));
        }

        // --- A token of one request changed, the hints as they were. ---
        let mut changed = batch.clone();
        let r0 = changed.requests[0].reply.len();
        let index = r0 / 2;
        let old = changed.requests[0].reply[index];
        changed.requests[0].reply[index] = other(old);
        let position = changed.requests[0].prompt.len() + index;
        cases.push(case(
            "batch-first-request-reply-token",
            format!("reply token {index} of request 0 (the input of its position {position}) changed from {old} to {}; the hints as they were", other(old)),
            changed.encode(),
            attn(0, position),
        ));
        let mut changed = batch.clone();
        let old = changed.requests[last].prompt[0];
        changed.requests[last].prompt[0] = other(old);
        cases.push(case(
            "batch-last-request-prompt-token",
            format!("prompt token 0 of request {last}, the last, changed from {old} to {}; the hints as they were", other(old)),
            changed.encode(),
            attn(last, 0),
        ));

        // --- The control. ---
        cases.push(case(
            "batch-control",
            format!("nothing: the batch of {n} requests as it is"),
            honest,
            Expect::Accept,
        ));
        cases
    }
}
