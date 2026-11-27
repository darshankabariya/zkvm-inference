//! Native host side of the integer GPT-2 (SPEC-0003) and, since milestone M10, of the integer
//! Gemma 3 (SPEC-0004), which the functions below tell apart by the magic of the weights file
//! ([`arch`]): the model commitment, digests of logits in
//! the format the NumPy reference prints, token files, a threaded implementation of the matrix
//! products, (since milestone M2) the native reference for one claim: what the guest of
//! `crates/guest` must compute for a prompt and a reply, and (since milestone M3) the witness of
//! mode checked: the hints, and the native run of the check the guest makes on them. Since
//! milestone M4 the module [`tamper`] holds the tamper cases: changed inputs and the reason the
//! guest must give for refusing each.

pub mod arch;
pub mod tamper;

use std::fmt::Write as _;

use intgpt2_check::{Failure, NoMarks, Recording, Seed, Stats, ValuesDigest};
use intgpt2_claim::{Batch, Claim, MODE_PLAIN};
use intgpt2_model::product::{self, ProductId, Products};
use intgpt2_model::{prim, Logits, NoObserver, Observer, Stage};
use sha2::{Digest, Sha256};

pub use arch::{AnyModel, AnyState, Arch};

/// The model commitment: SHA-256 of the weights file (SPEC-0003, section 6).
///
/// This is the only place where the Rust side computes it. SHA-256 is decided (`plan/DECISIONS.md`,
/// D-009, which settled P-8); if that is reopened and changes how weights are bound, this function and
/// its counterpart `commitment` in `convert/intgpt2/weights.py` change.
pub fn commitment(weights_file: &[u8]) -> [u8; 32] {
    Sha256::digest(weights_file).into()
}

pub fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(2 * bytes.len());
    for b in bytes {
        write!(s, "{b:02x}").unwrap();
    }
    s
}

/// SHA-256 of the values as little-endian int32, in the order given.
pub fn sha256_i32(values: &[i32]) -> [u8; 32] {
    let mut h = Sha256::new();
    for chunk in values.chunks(4096) {
        let mut bytes = Vec::with_capacity(4 * chunk.len());
        for v in chunk {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        h.update(&bytes);
    }
    h.finalize().into()
}

/// SHA-256 of the values as little-endian int32, in the order given. Hex string.
pub fn digest_i32(values: &[i32]) -> String {
    hex(&sha256_i32(values))
}

/// Reads a token file: one sequence per line, an identifier followed by token ids, separated by
/// single spaces; lines starting with '#' are comments.
pub fn parse_token_file(text: &str) -> Result<Vec<(String, Vec<u32>)>, String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut words = line.split(' ');
        let ident = words.next().unwrap().to_string();
        let ids: Result<Vec<u32>, _> = words.map(str::parse).collect();
        out.push((ident.clone(), ids.map_err(|e| format!("{ident}: {e}"))?));
    }
    Ok(out)
}

/// Computes the matrix products on several threads. Same results as `intgpt2_model::Direct`:
/// the entries of a product are independent of each other, and each is computed by the same code.
pub struct Threaded {
    pub threads: usize,
    /// A product with fewer multiply-accumulates than this runs on the calling thread.
    pub min_work: usize,
}

impl Threaded {
    pub fn new() -> Self {
        let threads = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);
        Threaded {
            threads,
            min_work: 1 << 22,
        }
    }

    fn parts(&self, work: usize) -> usize {
        if work < self.min_work {
            1
        } else {
            self.threads.max(1)
        }
    }
}

impl Default for Threaded {
    fn default() -> Self {
        Self::new()
    }
}

/// Splits the packed triangle rows of positions `first..first + new` into at most `parts` runs of
/// whole rows with about the same number of entries. Returns (first row, rows, entries) per run.
fn triangle_runs(first: usize, new: usize, parts: usize) -> Vec<(usize, usize, usize)> {
    let total = product::packed_len(first, new);
    let target = total.div_ceil(parts.max(1));
    let mut runs = Vec::new();
    let (mut start, mut entries) = (0, 0);
    for r in 0..new {
        entries += first + r + 1;
        if entries >= target || r + 1 == new {
            runs.push((start, r + 1 - start, entries));
            start = r + 1;
            entries = 0;
        }
    }
    runs
}

impl Products for Threaded {
    fn linear(
        &mut self,
        _id: ProductId,
        w: &[u8],
        rows: usize,
        n: usize,
        x: &[i32],
        y: &mut [i32],
    ) {
        let parts = self.parts(y.len() * n);
        if parts == 1 {
            return product::linear_rows(w, rows, n, x, y);
        }
        // Each thread takes a run of entries of y, in row-major order.
        let chunk = y.len().div_ceil(parts);
        std::thread::scope(|scope| {
            for (c, part) in y.chunks_mut(chunk).enumerate() {
                scope.spawn(move || {
                    for (e, dst) in part.iter_mut().enumerate() {
                        let (t, i) = ((c * chunk + e) / rows, (c * chunk + e) % rows);
                        *dst = product::dot_w(&w[i * n..(i + 1) * n], &x[t * n..(t + 1) * n]);
                    }
                });
            }
        });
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
        let parts = self.parts(s.len() * d);
        if parts == 1 {
            return product::Direct.scores(id, q, k, d, first, s);
        }
        let new = q.len() / d;
        std::thread::scope(|scope| {
            let mut rest = s;
            for (row0, rows, entries) in triangle_runs(first, new, parts) {
                let (mine, tail) = rest.split_at_mut(entries);
                rest = tail;
                let q = &q[row0 * d..(row0 + rows) * d];
                scope.spawn(move || product::Direct.scores(id, q, k, d, first + row0, mine));
            }
        });
    }

    fn mix(&mut self, id: ProductId, p: &[i32], v: &[i32], d: usize, first: usize, o: &mut [i32]) {
        let parts = self.parts(p.len() * d);
        if parts == 1 {
            return product::Direct.mix(id, p, v, d, first, o);
        }
        let new = o.len() / d;
        std::thread::scope(|scope| {
            let (mut rest_p, mut rest_o) = (p, o);
            for (row0, rows, entries) in triangle_runs(first, new, parts) {
                let (mine_p, tail_p) = rest_p.split_at(entries);
                let (mine_o, tail_o) = rest_o.split_at_mut(rows * d);
                (rest_p, rest_o) = (tail_p, tail_o);
                scope.spawn(move || product::Direct.mix(id, mine_p, v, d, first + row0, mine_o));
            }
        });
    }
}

/// Hashes the residual stream at each stage.
struct StageDigests(Vec<(String, String)>);

impl Observer for StageDigests {
    fn stage(&mut self, stage: Stage, rows: &[i32]) {
        let name = match stage {
            Stage::Emb => "emb".to_string(),
            Stage::Attn(l) => format!("h{l}.attn"),
            Stage::Mlp(l) => format!("h{l}.mlp"),
        };
        self.0.push((name, digest_i32(rows)));
    }
}

/// The three header lines both commands print.
pub fn header(weights_file: &[u8], model: &AnyModel) -> String {
    format!(
        "commitment {}\nsemantics {}\n{}\n",
        hex(&commitment(weights_file)),
        model.semantics_id(),
        model.config_line()
    )
}

/// A weights file of either architecture ready to run, or the text of why it is not one.
fn load(weights_file: &[u8]) -> Result<AnyModel<'_>, String> {
    AnyModel::new(weights_file).map_err(|e| format!("weights file: {e:?}"))
}

/// The output of `intgpt2 digests`: for every sequence the digest of all its logits and of its top
/// tokens, with `layers` one line per stage, and a last line counting what was hashed.
/// `python -m intgpt2.run digests` prints the same.
pub fn digests<P: Products>(
    weights_file: &[u8],
    sequences: &[(String, Vec<u32>)],
    layers: bool,
    prod: &mut P,
) -> Result<String, String> {
    let model = load(weights_file)?;
    let vocab = model.vocab();
    let mut out = header(weights_file, &model);
    let (mut positions, mut count) = (0, 0);
    for (ident, ids) in sequences {
        let mut st = model.start();
        let mut stages = StageDigests(Vec::new());
        let logits = model
            .extend(&mut st, ids, Logits::All, prod, &mut stages)
            .map_err(|e| format!("{ident}: {e:?}"))?;
        if layers {
            for (name, digest) in &stages.0 {
                writeln!(out, "stage {ident} {name} {digest}").unwrap();
            }
        }
        let top: Vec<i32> = logits
            .chunks_exact(vocab)
            .map(|row| prim::argmax(row) as i32)
            .collect();
        writeln!(
            out,
            "prompt {ident} tokens {} logits {} top {}",
            ids.len(),
            digest_i32(&logits),
            digest_i32(&top)
        )
        .unwrap();
        positions += ids.len();
        count += logits.len();
    }
    writeln!(
        out,
        "total sequences {} positions {positions} logits {count}",
        sequences.len()
    )
    .unwrap();
    Ok(out)
}

/// The output of `intgpt2 greedy`: for every sequence its greedy reply of `n_new` tokens.
pub fn greedy_replies<P: Products>(
    weights_file: &[u8],
    sequences: &[(String, Vec<u32>)],
    n_new: usize,
    prod: &mut P,
) -> Result<String, String> {
    let model = load(weights_file)?;
    let mut out = header(weights_file, &model);
    for (ident, ids) in sequences {
        let reply = model
            .greedy(ids, n_new, prod)
            .map_err(|e| format!("{ident}: {e:?}"))?;
        let words: Vec<String> = reply.iter().map(u32::to_string).collect();
        writeln!(out, "greedy {ident} {}", words.join(" ")).unwrap();
    }
    Ok(out)
}

// ---------------------------------------------------------------------------------------------
// One claim: a prompt and a reply (milestone M2)
// ---------------------------------------------------------------------------------------------

/// Reads a request file: the claim of one run as text. Lines starting with '#' are comments. The
/// others are, in any order and once each, `commitment` with 64 hexadecimal digits, `semantics`
/// with the identifier, and `prompt` and `reply` with token ids separated by single spaces. The
/// claim returned has mode plain.
pub fn parse_request_file(text: &str) -> Result<Claim, String> {
    let (mut commitment, mut semantics, mut prompt, mut reply) = (None, None, None, None);
    let once = |name: &str, seen: bool| {
        if seen {
            Err(format!("request file: {name} given twice"))
        } else {
            Ok(())
        }
    };
    let ids = |name: &str, rest: &str| -> Result<Vec<u32>, String> {
        rest.split(' ')
            .map(|w| {
                w.parse::<u32>()
                    .map_err(|e| format!("request file: {name}: {w:?}: {e}"))
            })
            .collect()
    };
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (name, rest) = line
            .split_once(' ')
            .ok_or(format!("request file: {line:?}"))?;
        match name {
            "commitment" => {
                once(name, commitment.is_some())?;
                let ok = rest.len() == 64 && rest.bytes().all(|b| b.is_ascii_hexdigit());
                if !ok {
                    return Err("request file: commitment is not 64 hexadecimal digits".to_string());
                }
                let mut out = [0u8; 32];
                for (i, byte) in out.iter_mut().enumerate() {
                    *byte = u8::from_str_radix(&rest[2 * i..2 * i + 2], 16).unwrap();
                }
                commitment = Some(out);
            }
            "semantics" => {
                once(name, semantics.is_some())?;
                semantics = Some(rest.as_bytes().to_vec());
            }
            "prompt" => {
                once(name, prompt.is_some())?;
                prompt = Some(ids(name, rest)?);
            }
            "reply" => {
                once(name, reply.is_some())?;
                reply = Some(ids(name, rest)?);
            }
            other => return Err(format!("request file: unknown line {other:?}")),
        }
    }
    let missing = |name: &str| format!("request file: no {name} line");
    Ok(Claim {
        mode: MODE_PLAIN,
        commitment: commitment.ok_or_else(|| missing("commitment"))?,
        semantics: semantics.ok_or_else(|| missing("semantics"))?,
        prompt: prompt.ok_or_else(|| missing("prompt"))?,
        reply: reply.ok_or_else(|| missing("reply"))?,
    })
}

/// A claim as a request file, after the given comment lines.
pub fn format_request_file(comments: &[String], claim: &Claim) -> String {
    let words = |ids: &[u32]| ids.iter().map(u32::to_string).collect::<Vec<_>>().join(" ");
    let mut out = String::new();
    for c in comments {
        writeln!(out, "# {c}").unwrap();
    }
    writeln!(out, "commitment {}", hex(&claim.commitment)).unwrap();
    writeln!(
        out,
        "semantics {}",
        String::from_utf8_lossy(&claim.semantics)
    )
    .unwrap();
    writeln!(out, "prompt {}", words(&claim.prompt)).unwrap();
    writeln!(out, "reply {}", words(&claim.reply)).unwrap();
    out
}

/// The request made of the first `n_prompt` tokens of a sequence and the greedy reply of `n_new`
/// tokens that the model of `weights_file` writes to them.
pub fn make_request<P: Products>(
    weights_file: &[u8],
    sequence: &[u32],
    n_prompt: usize,
    n_new: usize,
    prod: &mut P,
) -> Result<Claim, String> {
    if n_prompt == 0 || n_new == 0 || sequence.len() < n_prompt {
        return Err(format!(
            "the sequence has {} tokens; asked for a prompt of {n_prompt} and a reply of {n_new}",
            sequence.len()
        ));
    }
    let model = load(weights_file)?;
    let prompt = sequence[..n_prompt].to_vec();
    let reply = model
        .greedy(&prompt, n_new, prod)
        .map_err(|e| format!("{e:?}"))?;
    Ok(Claim {
        mode: MODE_PLAIN,
        commitment: commitment(weights_file),
        semantics: model.semantics_id().as_bytes().to_vec(),
        prompt,
        reply,
    })
}

/// Counts the attention weights that the `mix` products read, and how many of them are zero.
/// `intgpt2_model::product::mix_row` skips a zero weight, so the multiply-accumulates that the
/// mix products execute are `d_head` times the weights that are not zero.
struct CountMix<'a, P> {
    inner: &'a mut P,
    weights: u64,
    zeros: u64,
}

impl<P: Products> Products for CountMix<'_, P> {
    fn linear(&mut self, id: ProductId, w: &[u8], rows: usize, n: usize, x: &[i32], y: &mut [i32]) {
        self.inner.linear(id, w, rows, n, x, y);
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
        self.inner.scores(id, q, k, d, first, s);
    }

    fn mix(&mut self, id: ProductId, p: &[i32], v: &[i32], d: usize, first: usize, o: &mut [i32]) {
        self.weights += p.len() as u64;
        self.zeros += p.iter().filter(|&&x| x == 0).count() as u64;
        self.inner.mix(id, p, v, d, first, o);
    }
}

/// What the native forward pass gives for a prompt followed by a reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reference {
    /// SHA-256 of the logits at the positions that predict a reply token (the last prompt
    /// position and every reply position but the last), each logit as a little-endian int32,
    /// position after position. The records name the logits of a request by it. The guest
    /// committed this digest until milestone M7; since then it commits SP1's Poseidon2 digest of
    /// the same values, which `crates/sp1` computes from [`Reference::logits`].
    pub logits_digest: [u8; 32],
    /// Those logits.
    pub logits: Vec<i32>,
    /// The top token (SPEC-0003, section 4.10) at each of those positions.
    pub top: Vec<u32>,
    /// Attention weights over all blocks, heads and positions, and how many of them are zero.
    pub attention_weights: u64,
    pub attention_zeros: u64,
}

impl Reference {
    /// True if the reply is the greedy reply: each token is the top token at the position before.
    pub fn accepts(&self, reply: &[u32]) -> bool {
        self.top == reply
    }
}

/// Runs the forward pass over the prompt followed by the reply, in one call and with the output
/// head at every position, and keeps the logits of the positions that predict a reply token.
/// The guest reaches the same logits in three calls and evaluates the head only where needed.
pub fn reference<P: Products>(
    weights_file: &[u8],
    prompt: &[u32],
    reply: &[u32],
    prod: &mut P,
) -> Result<Reference, String> {
    if prompt.is_empty() || reply.is_empty() {
        return Err("the prompt and the reply need at least one token each".to_string());
    }
    let model = load(weights_file)?;
    let vocab = model.vocab();
    let tokens: Vec<u32> = prompt.iter().chain(reply).copied().collect();
    let mut counting = CountMix {
        inner: prod,
        weights: 0,
        zeros: 0,
    };
    let mut st = model.start();
    let logits = model
        .extend(
            &mut st,
            &tokens,
            Logits::All,
            &mut counting,
            &mut NoObserver,
        )
        .map_err(|e| format!("{e:?}"))?;
    let (first, last) = (prompt.len() - 1, tokens.len() - 1);
    let wanted = &logits[first * vocab..last * vocab];
    Ok(Reference {
        logits_digest: sha256_i32(wanted),
        logits: wanted.to_vec(),
        top: wanted
            .chunks_exact(vocab)
            .map(|row| prim::argmax(row) as u32)
            .collect(),
        attention_weights: counting.weights,
        attention_zeros: counting.zeros,
    })
}

/// An error unless the claim names the semantics identifier of the model's specification.
pub fn require_semantics(model: &AnyModel, claim: &Claim) -> Result<(), String> {
    if claim.semantics != model.semantics_id().as_bytes() {
        return Err(format!(
            "the request names another semantics identifier than {}",
            model.semantics_id()
        ));
    }
    Ok(())
}

/// The output of `intgpt2 request`: the three header lines, then what [`reference`] found for the
/// claim. An error if the claim names another weights file or another semantics identifier.
pub fn request_report<P: Products>(
    weights_file: &[u8],
    claim: &Claim,
    prod: &mut P,
) -> Result<(String, Reference), String> {
    if claim.commitment != commitment(weights_file) {
        return Err("the request names another weights file: the commitments differ".to_string());
    }
    let model = load(weights_file)?;
    require_semantics(&model, claim)?;
    let reference = reference(weights_file, &claim.prompt, &claim.reply, prod)?;
    let mut out = header(weights_file, &model);
    writeln!(
        out,
        "request prompt {} reply {} logits {} values {}",
        claim.prompt.len(),
        claim.reply.len(),
        hex(&reference.logits_digest),
        claim.reply.len() * model.vocab()
    )
    .unwrap();
    writeln!(
        out,
        "reply is the greedy reply: {}",
        if reference.accepts(&claim.reply) {
            "yes"
        } else {
            "NO"
        }
    )
    .unwrap();
    writeln!(
        out,
        "attention weights {} zero {}",
        reference.attention_weights, reference.attention_zeros
    )
    .unwrap();
    Ok((out, reference))
}

// ---------------------------------------------------------------------------------------------
// Mode checked: the witness, and the check run natively (milestone M3)
// ---------------------------------------------------------------------------------------------

/// What the host hands to the guest in mode checked, with what the same run says about the reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Witness {
    /// The result of every matrix product of the request, in the order of SPEC-0002, section 8.
    pub hints: Vec<i32>,
    /// SHA-256 of the logits at the positions that predict a reply token, as in [`Reference`].
    pub logits_digest: [u8; 32],
    /// The top token at each of those positions.
    pub top: Vec<u32>,
}

/// The native run that produces the hints: the forward pass over the prompt followed by the
/// reply, in the calls the guest makes (`intgpt2_check::calls`), with every product computed by
/// `prod` and written down. The order of the hints is the order in which the guest takes them.
pub fn witness<P: Products>(
    weights_file: &[u8],
    prompt: &[u32],
    reply: &[u32],
    prod: &mut P,
) -> Result<Witness, String> {
    let model = load(weights_file)?;
    let vocab = model.vocab();
    let mut recording = Recording::new(prod);
    let logits = model
        .run(prompt, reply, &mut recording)
        .map_err(|e| format!("{e:?}"))?;
    Ok(Witness {
        hints: recording.hints,
        logits_digest: sha256_i32(&logits),
        top: logits
            .chunks_exact(vocab)
            .map(|row| prim::argmax(row) as u32)
            .collect(),
    })
}

/// Why the native run of mode checked does not accept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rejected {
    /// The claim or the weights file is not what the guest accepts: another commitment, another
    /// semantics identifier, an invalid file, a token or a number of positions out of range.
    Input(String),
    /// The hints have another length than the request implies, a check failed, or hints are left.
    Check(Failure),
    /// Every check passed, and the reply token at this index is not the top token. In a batch
    /// the index is that of the token in its own request, and [`BatchRejected::request`] names
    /// the request.
    Reply(usize),
}

/// What the native run of mode checked found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckedRun {
    /// The digest of the hints (SPEC-0002, section 6), as the [`ValuesDigest`] the run was given
    /// computed it.
    pub hints_digest: [u8; 32],
    /// The seed of the challenges.
    pub seed: [u8; 32],
    /// SHA-256 of the logits at the reply positions, computed with the hinted products.
    pub logits_digest: [u8; 32],
    /// Those logits, for the digest the guest commits (see [`Reference::logits_digest`]).
    pub logits: Vec<i32>,
    /// Hints taken, challenges derived, multiply-accumulates made.
    pub stats: Stats,
}

/// What the native run of mode checked found on a batch of requests (milestone M12).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatchRun {
    /// The digest of the hints of all requests, one after the other.
    pub hints_digest: [u8; 32],
    /// The seed of the challenges of the batch.
    pub seed: [u8; 32],
    /// For each request in order, the logits at its reply positions, computed with the hinted
    /// products, and their SHA-256.
    pub logits: Vec<Vec<i32>>,
    pub logits_digests: Vec<[u8; 32]>,
    /// Hints taken, challenges derived, multiply-accumulates made, over the whole batch.
    pub stats: Stats,
}

/// Why the native run of a batch does not accept, and in which request, where the reason is one
/// of a request: a token out of range, or a reply token that is not the top token. A failed check
/// names its request itself (`Failure::Check`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatchRejected {
    pub request: Option<usize>,
    pub why: Rejected,
}

/// Mode checked on a batch, natively, step for step as the guest does it: the commitment, the
/// digest of the hints of all requests, the seed, then for each request in order the forward
/// pass with every product taken from the hints and checked and the arg-max rule; last, that
/// every hint was used. Single-threaded. The guest stops at the first failure; this reports it.
///
/// `digest` gives the digest of the hints. The guest's is SP1's Poseidon2, which this crate cannot
/// compute: it needs nothing of SP1. `crates/sp1` passes SP1's permutation natively
/// (`intgpt2_sp1::digest`), so a run made there derives the guest's seed and challenges; a test
/// here may pass a stand-in, which gives other challenges and the same verdict for honest hints.
pub fn check_batch(
    weights_file: &[u8],
    batch: &Batch,
    hints: &[i32],
    digest: &dyn ValuesDigest,
) -> Result<BatchRun, BatchRejected> {
    let whole = |why: Rejected| BatchRejected { request: None, why };
    let input = |text: String| whole(Rejected::Input(text));
    if batch.commitment != commitment(weights_file) {
        return Err(input("the commitments differ".to_string()));
    }
    let model = AnyModel::new(weights_file).map_err(|e| input(format!("weights file: {e:?}")))?;
    if batch.semantics != model.semantics_id().as_bytes() {
        return Err(input(format!(
            "the semantics identifier is not {}",
            model.semantics_id()
        )));
    }
    let hints_digest = digest.digest(hints);
    let requests: Vec<(&[u32], &[u32])> = batch
        .requests
        .iter()
        .map(|r| (&r.prompt[..], &r.reply[..]))
        .collect();
    let seed = Seed::of_batch(&batch.commitment, &batch.semantics, &requests, &hints_digest);
    let mut checked = model
        .checked_batch(seed, hints, &batch.sizes(), NoMarks)
        .map_err(|f| whole(Rejected::Check(f)))?;
    let (mut all, mut digests) = (Vec::new(), Vec::new());
    for (n, request) in batch.requests.iter().enumerate() {
        let of = |why: Rejected| BatchRejected {
            request: Some(n),
            why,
        };
        checked.begin(n, request.prompt.len(), request.reply.len());
        let logits = model
            .run(&request.prompt, &request.reply, &mut checked)
            .map_err(|e| of(Rejected::Input(format!("{e:?}"))))?;
        // The guest panics at the first check that fails, inside the forward pass: before the
        // arg-max rule of this request and before anything of the next one.
        if let Some(failure) = checked.failed() {
            return Err(whole(Rejected::Check(failure)));
        }
        for (i, (row, &token)) in logits
            .chunks_exact(model.vocab())
            .zip(&request.reply)
            .enumerate()
        {
            if prim::argmax(row) as u32 != token {
                return Err(of(Rejected::Reply(i)));
            }
        }
        digests.push(sha256_i32(&logits));
        all.push(logits);
    }
    let stats = checked.finish().map_err(|f| whole(Rejected::Check(f)))?;
    Ok(BatchRun {
        hints_digest,
        seed: seed.0,
        logits: all,
        logits_digests: digests,
        stats,
    })
}

/// Mode checked on one request, natively: [`check_batch`] on the batch of that request.
pub fn check_hints(
    weights_file: &[u8],
    claim: &Claim,
    hints: &[i32],
    digest: &dyn ValuesDigest,
) -> Result<CheckedRun, Rejected> {
    let mut run =
        check_batch(weights_file, &Batch::of(claim), hints, digest).map_err(|e| e.why)?;
    Ok(CheckedRun {
        hints_digest: run.hints_digest,
        seed: run.seed,
        logits_digest: run.logits_digests[0],
        logits: run.logits.swap_remove(0),
        stats: run.stats,
    })
}

/// The hints of a batch: those of its requests, one after the other, each from the native forward
/// pass of [`witness`]. Also, for each request, what [`witness`] says of it, with its hints moved
/// into the hints of the batch and their number in their place.
pub fn witness_batch<P: Products>(
    weights_file: &[u8],
    batch: &Batch,
    prod: &mut P,
) -> Result<(Vec<i32>, Vec<RequestWitness>), String> {
    let mut hints = Vec::new();
    let mut each = Vec::with_capacity(batch.requests.len());
    for request in &batch.requests {
        let mut w = witness(weights_file, &request.prompt, &request.reply, prod)?;
        each.push(RequestWitness {
            hints: w.hints.len(),
            logits_digest: w.logits_digest,
            top: w.top,
        });
        hints.append(&mut w.hints);
    }
    Ok((hints, each))
}

/// One request of [`witness_batch`]: how many of the hints of the batch are its own, the SHA-256
/// of its logits at the positions that predict a reply token, and its top tokens there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestWitness {
    pub hints: usize,
    pub logits_digest: [u8; 32],
    pub top: Vec<u32>,
}

/// The line both `intgpt2 witness` and `intgpt2-sp1 check` print about a set of hints. The SHA-256
/// is that of the file of the hints, a name for them; it is not the digest of SPEC-0002, section 6,
/// which is SP1's Poseidon2 since milestone M7 and which `intgpt2-sp1` prints beside it.
pub fn hints_line(hints: &[i32]) -> String {
    format!(
        "hints values {} bytes {} sha256 {}",
        hints.len(),
        4 * hints.len(),
        hex(&sha256_i32(hints))
    )
}

/// The lines `intgpt2-sp1 check` prints about an accepted run; `intgpt2-sp1 execute` prints them too.
pub fn checked_report(run: &CheckedRun) -> String {
    let s = &run.stats;
    format!(
        "hints digest {}\nseed {}\nchecked logits {}\nCHECKED hints={} challenges={} weight_pass={} linear_rows={} attention={}\n",
        hex(&run.hints_digest),
        hex(&run.seed),
        hex(&run.logits_digest),
        s.hints,
        s.challenges,
        s.weight_pass,
        s.linear_rows,
        s.attention
    )
}

// ---------------------------------------------------------------------------------------------
// The two orders of the pass over a weight matrix (milestone M12)
// ---------------------------------------------------------------------------------------------

/// What [`pass_orders`] found on the weight matrices of a model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassOrders {
    /// Weight matrices that the check of a request passes over: four per block and the head.
    pub matrices: usize,
    /// Values `v[j]` of all of them: one pair per column of each matrix.
    pub values: usize,
    /// Of those, the values that the two orders give differently. Must be zero.
    pub differing: usize,
    /// SHA-256 of the values of the pass in blocks, each pair as two little-endian `u64`, matrix
    /// after matrix in the order in which the forward pass first uses them.
    pub sha256: [u8; 32],
}

/// Computes every product with `inner`, and at the first product with each weight matrix makes
/// the pass over it in both orders, with the challenges that the check derives for it.
struct BothOrders<'a, P> {
    inner: &'a mut P,
    seed: Seed,
    seen: Vec<(u8, usize)>,
    found: PassOrders,
    hash: Sha256,
}

impl<P: Products> Products for BothOrders<'_, P> {
    fn linear(&mut self, id: ProductId, w: &[u8], rows: usize, n: usize, x: &[i32], y: &mut [i32]) {
        let label = intgpt2_check::Label::new(id.kind, id.layer, 0);
        let key = (label.kind, label.block as usize);
        if !self.seen.contains(&key) {
            self.seen.push(key);
            let r = intgpt2_check::challenges(&self.seed, label, rows);
            let blocks = intgpt2_check::field::pass(w, n, &r);
            let columns = intgpt2_check::field::pass_by_columns(w, n, &r);
            self.found.matrices += 1;
            self.found.values += blocks.len();
            self.found.differing += blocks.iter().zip(&columns).filter(|(a, b)| a != b).count()
                + blocks.len().abs_diff(columns.len());
            for v in &blocks {
                self.hash.update(v[0].to_le_bytes());
                self.hash.update(v[1].to_le_bytes());
            }
        }
        self.inner.linear(id, w, rows, n, x, y);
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
        self.inner.scores(id, q, k, d, first, s);
    }

    fn mix(&mut self, id: ProductId, p: &[i32], v: &[i32], d: usize, first: usize, o: &mut [i32]) {
        self.inner.mix(id, p, v, d, first, o);
    }
}

/// The pass over every weight matrix of the model in both orders, block after block of rows
/// (`intgpt2_check::field::pass`, what the check does since milestone M12) and column after
/// column (`pass_by_columns`, what it did until then), with the challenge vector that the check
/// of a request with this seed derives for each matrix. The forward pass of the request runs
/// once, natively, to meet each matrix as the check meets it. This is the comparison that
/// milestone M12 asks for on the tracked requests of both models: every value `v[j]` that the
/// check computes from a weight matrix is the same in both orders, or `differing` says how many
/// are not. The sums of the checks after the pass are the same code for both.
pub fn pass_orders<P: Products>(
    weights_file: &[u8],
    claim: &Claim,
    seed: [u8; 32],
    prod: &mut P,
) -> Result<PassOrders, String> {
    let model = load(weights_file)?;
    let mut both = BothOrders {
        inner: prod,
        seed: Seed(seed),
        seen: Vec::new(),
        found: PassOrders {
            matrices: 0,
            values: 0,
            differing: 0,
            sha256: [0; 32],
        },
        hash: Sha256::new(),
    };
    model
        .run(&claim.prompt, &claim.reply, &mut both)
        .map_err(|e| format!("{e:?}"))?;
    let mut found = both.found;
    found.sha256 = both.hash.finalize().into();
    Ok(found)
}

/// The line `intgpt2-sp1 check` prints about [`pass_orders`].
pub fn pass_orders_line(found: &PassOrders) -> String {
    format!(
        "PASS-ORDERS matrices={} values={} differing={} sha256={}",
        found.matrices,
        found.values,
        found.differing,
        hex(&found.sha256)
    )
}
