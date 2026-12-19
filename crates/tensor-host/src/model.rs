//! Milestone M18 (roadmap item 14, docs/07-stage4-build-b.md, section 12): a whole request of the integer GPT-2
//! proved with build B on the CPU (crates/tensor/model-prove), its proof verified natively and by the guest of
//! crates/tensor-model-guest in SP1's executor, and its tamper cases.
//!
//! The request is a file of `tests/requests/` (the model's commitment, the semantics identifier, the prompt and
//! the reply); the witness is computed from the weights file with crates/model's integer operations and compared
//! with its forward pass, and the reply with the arg-max of its logits. Each figure is printed on a line that
//! starts `RESULT`.
//!
//! Since milestone M29 the weights file's magic says which integers it holds, GPT-2's (`SPEC-0003`) or Gemma 3's
//! (`SPEC-0004`), and so which template of the operation library proves its requests ([`Int`]); since M30 also
//! Llama 3's (`SPEC-0005`), whose `R` is read from the mapped weights file when laying it out would not fit
//! ([`weights_of`]).
//!
//! **No security claim.** A refused tamper case shows that this change was refused, and nothing more.
use std::time::Instant;

use intgemma3_model::Model as GModel;
use intllama3_model::Model as LModel;
use intgpt2_model::Model as IntModel;
use sha2::{Digest as _, Sha256};
use sp1_sdk::SP1Stdin;
use tensor_model::circuit::{others, Arg, Circuit, Reads, Src, PIECE_MAX};
use tensor_full::terms::{Relations, Shape};
use tensor_model::claim::Claim;
use tensor_model::desc::Template;
use tensor_model::gpt2::{model, Dims, Sizes, SEMANTICS};
use tensor_model::desc::digest as description_digest;
use tensor_model::verify::verify_described;
use tensor_model_prove::commit::Com;
use tensor_model_prove::prover::{commit_r, prove, Params};
use tensor_model_prove::rotary::{self as rot_w, is_gemma3, is_llama3, RW};
use tensor_model_prove::rstream::{commit_streamed, load, save, saved_path, Mapped};
use tensor_model_prove::tamper::{self, Case};
use tensor_model_prove::witness::{described, prepare, prepare_in, tables_of, Prepared, RData, Statement};
use tensor_verify::verifier::Stage;

use crate::{client, digest_bytes, execute_elf, hex, panic_message, peak_rss_bytes, program_of, vkey_of, words, Native, MODEL_ELF};

const STAGES: [&str; 8] =
    ["read", "claim", "lookup arguments", "zero-checks", "products", "batching", "opening of the request", "opening of R"];

/// A request file of `tests/requests/`: the model's commitment, the semantics identifier, the prompt, the reply.
pub struct Request {
    pub commitment: String,
    pub semantics: String,
    pub prompt: Vec<u32>,
    pub reply: Vec<u32>,
}

pub fn request(text: &str) -> Result<Request, String> {
    let line = |key: &str| -> Result<Vec<&str>, String> {
        let l = text.lines().find(|l| l.split_whitespace().next() == Some(key)).ok_or_else(|| format!("the request has no line {key}"))?;
        Ok(l.split_whitespace().skip(1).collect())
    };
    let tokens = |key: &str| -> Result<Vec<u32>, String> {
        line(key)?.iter().map(|t| t.parse::<u32>().map_err(|e| format!("token {t}: {e}"))).collect()
    };
    let one = |key: &str| -> Result<String, String> {
        let v = line(key)?;
        if v.len() != 1 {
            return Err(format!("the request's line {key} has {} words", v.len()));
        }
        Ok(v[0].to_string())
    };
    Ok(Request { commitment: one("commitment")?, semantics: one("semantics")?, prompt: tokens("prompt")?, reply: tokens("reply")? })
}

/// The nine sizes the guest reads, in its order.
pub fn sizes(s: &Sizes) -> [u64; 9] {
    [s.n_layer as u64, s.d as u64, s.heads as u64, s.dh_log as u64, s.f as u64, s.vocab as u64, s.n_ctx as u64, s.n_exp as u64, s.gelu_log as u64]
}

/// GPT-2 124M's description, the one the commands read unless the variable `DESCRIPTION` names another file.
pub const GPT2_DESCRIPTION: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../descriptions/gpt2-124m.txt");

/// The model's description (M28, `descriptions/`): the file the variable `DESCRIPTION` names, or GPT-2 124M's.
pub fn description() -> Result<Vec<u8>, String> {
    read(&std::env::var("DESCRIPTION").unwrap_or_else(|_| GPT2_DESCRIPTION.to_string()))
}

/// The guest's input: `stop` (0 reads only; 7 verifies all of it), the model's description, the claim's bytes,
/// the proof.
pub fn stdin(stop: u32, description: &[u8], claim: &[u8], proof: &[u8]) -> SP1Stdin {
    let mut stdin = SP1Stdin::new();
    stdin.write(&stop);
    stdin.write_slice(description);
    stdin.write_slice(claim);
    stdin.write_slice(proof);
    stdin
}

/// The request's root `C` from a proof's header: version, `log_e`, the piece, queries, then `C` in four words.
pub fn c_of(proof: &[u8]) -> Result<[u8; 32], String> {
    let (w, _) = words(proof);
    if w.len() < 8 {
        return Err("the proof is shorter than its header".into());
    }
    let mut out = [0u8; 32];
    for k in 0..4 {
        out[8 * k..8 * k + 8].copy_from_slice(&w[4 + k].to_le_bytes());
    }
    Ok(out)
}

/// What a verified proof commits: the claim's bytes, `C`, the description's SHA-256.
pub fn public_values(claim: &[u8], c: &[u8], description: &[u8]) -> Vec<u8> {
    let mut out = claim.to_vec();
    out.extend_from_slice(c);
    out.extend_from_slice(&description_digest(description));
    out
}

/// `R`'s commitment for a request: the one `tensor model-root` saved beside the weights file, if there is one (it
/// must be of this file and this description), else made in memory. Says which.
pub(crate) fn r_for(weights: &str, bytes: &[u8], rd: &RData) -> Result<(Com, &'static str), String> {
    r_of(weights, rd, || Sha256::digest(bytes).into())
}

/// [`r_for`] given the weights file's SHA-256 (milestone M40: a session hashes the file once, in its set-up).
#[cfg(feature = "card-host")]
pub(crate) fn r_for_hashed(weights: &str, sha: &[u8; 32], rd: &RData) -> Result<(Com, &'static str), String> {
    r_of(weights, rd, || *sha)
}

/// [`r_for`]; `sha` gives the file's SHA-256 when the saved tree is read and checked against it.
fn r_of(weights: &str, rd: &RData, sha: impl FnOnce() -> [u8; 32]) -> Result<(Com, &'static str), String> {
    let saved = saved_path(std::path::Path::new(weights));
    if saved.exists() {
        Ok((load(&saved, &sha(), &rd.desc_hash)?, "saved"))
    } else {
        Ok((commit_r::<Native>(rd), "made"))
    }
}

pub(crate) fn read(path: &str) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("{path}: {e}"))
}

/// A weights file larger than this many bytes has its `R`'s values read from the mapped file, not laid out in
/// memory (milestone M30): laid out, `R` takes 8 bytes a value, about 2^31 values for Llama 3.2 1B's file of
/// 1,239,057,356 bytes; GPT-2 124M's and Gemma 3 270M's files are below it, and their `R` is laid out as before.
pub const R_IN_MEMORY_MAX_BYTES: u64 = 1 << 30;

/// A weights file's bytes, kept for the command's life (milestone M30): mapped when `R`'s values are read from the
/// file, else read into memory as before M30. `R_VALUES=file` or `R_VALUES=memory` in the environment chooses;
/// else the file's size ([`R_IN_MEMORY_MAX_BYTES`]).
pub(crate) struct Weights {
    pub bytes: &'static [u8],
    pub r_from_file: bool,
}

pub(crate) fn weights_of(path: &str) -> Result<Weights, String> {
    let len = std::fs::metadata(path).map_err(|e| format!("{path}: {e}"))?.len();
    let r_from_file = match std::env::var("R_VALUES").as_deref() {
        Ok("file") => true,
        Ok("memory") => false,
        Ok(v) => return Err(format!("R_VALUES={v}: file or memory")),
        Err(_) => len > R_IN_MEMORY_MAX_BYTES,
    };
    let bytes: &'static [u8] = if r_from_file {
        let map: &'static Mapped = Box::leak(Box::new(Mapped::open(std::path::Path::new(path))?));
        map.bytes()
    } else {
        Box::leak(read(path)?.into_boxed_slice())
    };
    Ok(Weights { bytes, r_from_file })
}

pub(crate) fn int_model(bytes: &[u8]) -> Result<IntModel<'_>, String> {
    IntModel::new(bytes).map_err(|e| format!("the weights file: {e:?}"))
}

/// The integer model of a weights file, by its magic (milestone M29): GPT-2's, or Gemma 3's or (M30) Llama 3's,
/// which the rotated decoders' template proves.
pub(crate) enum Int<'a> {
    Gpt2(IntModel<'a>),
    Gemma3(GModel<'a>),
    Llama3(LModel<'a>),
}

pub(crate) fn int_of(bytes: &[u8]) -> Result<Int<'_>, String> {
    if is_gemma3(bytes) {
        GModel::new(bytes).map(Int::Gemma3).map_err(|e| format!("the weights file: {e:?}"))
    } else if is_llama3(bytes) {
        LModel::new(bytes).map(Int::Llama3).map_err(|e| format!("the weights file: {e:?}"))
    } else {
        int_model(bytes).map(Int::Gpt2)
    }
}

/// The integer model of the weights `w`, kept for the command's life, as `R`'s values read from the file need it.
pub(crate) fn int_static(w: &Weights) -> Result<&'static Int<'static>, String> {
    Ok(Box::leak(Box::new(int_of(w.bytes)?)))
}

impl Int<'static> {
    /// `R`'s values for the model of the description `desc`, which must be of the file's sizes: laid out in memory,
    /// or read from the mapped weights file ([`weights_of`]).
    pub(crate) fn r_data(&'static self, w: &Weights, desc: &[u8]) -> Result<RData, String> {
        let bytes = w.bytes;
        match (self, w.r_from_file) {
            (Int::Gpt2(m), false) => RData::new(bytes, m, desc),
            (Int::Gpt2(m), true) => RData::mapped(bytes, m, desc),
            (Int::Gemma3(m), false) => RData::gemma3(bytes, m, desc),
            (Int::Gemma3(m), true) => RData::gemma3_mapped(bytes, m, desc),
            (Int::Llama3(m), false) => RData::llama3(bytes, m, desc),
            (Int::Llama3(m), true) => RData::llama3_mapped(bytes, m, desc),
        }
    }
}

impl Int<'_> {

    /// The model's sizes as the description gives them, which must be the file's: GPT-2's nine, which the guest
    /// read until M28, or the rotated decoders' twelve.
    pub(crate) fn sizes_of(&self, desc: &[u8]) -> Result<Vec<u64>, String> {
        match self {
            Int::Gpt2(m) => Ok(sizes(&described(desc, &m.w.cfg)?).to_vec()),
            Int::Gemma3(m) => {
                let s = rot_w::described(desc, &m.w)?;
                Ok([s.n_layer, s.d, s.heads, s.kv_heads, s.dh, s.f, s.vocab, s.context, s.n_exp, s.gelu_log as usize, s.window, s.local as usize]
                    .map(|x| x as u64)
                    .to_vec())
            }
            // Llama 3's eleven (milestone M30): no window, and whether the embedding is the head's.
            Int::Llama3(m) => {
                let s = rot_w::described_llama(desc, &m.w)?;
                Ok([s.n_layer, s.d, s.heads, s.kv_heads, s.dh, s.f, s.vocab, s.context, s.n_exp, s.gelu_log as usize, s.tied() as usize]
                    .map(|x| x as u64)
                    .to_vec())
            }
        }
    }
}

/// The integer model a witness's outputs were held to, by its semantics identifier: crates/model for GPT-2,
/// crates/gemma3 for Gemma 3, crates/llama3 for Llama 3; the word of a claim's line.
pub(crate) fn held_to(semantics: &[u8]) -> &'static str {
    if semantics.starts_with(b"intgemma3") {
        "crates_gemma3"
    } else if semantics.starts_with(b"intllama3") {
        "crates_llama3"
    } else {
        "crates_model"
    }
}

/// The semantics identifier of the weights file's integers.
fn semantics_of(bytes: &[u8]) -> &'static [u8] {
    if is_gemma3(bytes) {
        tensor_model::rotary::SEMANTICS
    } else if is_llama3(bytes) {
        tensor_model::rotary::LLAMA3_SEMANTICS
    } else {
        SEMANTICS
    }
}

pub(crate) fn mb(bytes: u64) -> f64 {
    bytes as f64 / 1e6
}

pub(crate) fn piece_of(s: &str) -> Result<u32, String> {
    let p: u32 = s.parse().map_err(|e| format!("{s}: {e}"))?;
    if p > PIECE_MAX {
        return Err(format!("a piece of 2^{p}: at most 2^{PIECE_MAX}"));
    }
    Ok(p)
}

/// A request file checked against the weights file: its commitment is the file's SHA-256, its semantics
/// identifier this build's.
pub(crate) fn checked_request(bytes: &[u8], path: &str) -> Result<Request, String> {
    checked_request_hashed(bytes, &Sha256::digest(bytes).into(), path)
}

/// [`checked_request`] given the weights file's SHA-256 (milestone M40: a session hashes the file once, in its
/// set-up, and not again for each request).
pub(crate) fn checked_request_hashed(bytes: &[u8], sha: &[u8; 32], path: &str) -> Result<Request, String> {
    let q = request(&String::from_utf8(read(path)?).map_err(|e| e.to_string())?)?;
    let h = hex(sha);
    if q.commitment != h {
        return Err(format!("the request's commitment {} is not the weights file's SHA-256 {h}", q.commitment));
    }
    if q.semantics.as_bytes() != semantics_of(bytes) {
        return Err(format!("the request's semantics identifier {} is not this build's", q.semantics));
    }
    Ok(q)
}

/// `tensor model-root WEIGHTS`: `R` of the whole weights file by streaming (milestone M28): each column of the
/// commitment made from the mapped file when it is taken, never the weights' values or their codeword whole; then
/// saved beside the file (`WEIGHTS.r`, the tree without its leaves), for the requests to read.
pub fn root(weights: &str) -> Result<(), String> {
    let desc = description()?;
    let start = Instant::now();
    let (com, h) = commit_streamed::<Native>(std::path::Path::new(weights), &desc)?;
    let commit = start.elapsed().as_secs_f64();
    let rss = peak_rss_bytes();
    let saved = saved_path(std::path::Path::new(weights));
    let start = Instant::now();
    save(&saved, &com, &h, &description_digest(&desc))?;
    let save_s = start.elapsed().as_secs_f64();
    let saved_bytes = std::fs::metadata(&saved).map_err(|e| format!("{}: {e}", saved.display()))?.len();
    // The model's sizes, read through the file's mapping: the weights are never read into memory whole.
    let map = Mapped::open(std::path::Path::new(weights))?;
    let bytes = map.bytes();
    let s = int_of(bytes)?.sizes_of(&desc)?;
    println!(
        "RESULT model_root R={} sha256={} file_bytes={} log_n={} columns={} streamed=yes commit_s={commit:.3} peak_rss_MB={:.1} save_s={save_s:.3} saved_bytes={saved_bytes} description_sha256={} sizes={}",
        hex(&digest_bytes(&com.root())),
        hex(&h),
        bytes.len(),
        com.n,
        com.cols,
        mb(rss),
        hex(&description_digest(&desc)),
        s.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")
    );
    Ok(())
}

/// `tensor model-witness WEIGHTS REQUEST`: the witness of a request alone, in memory, timed part by part (milestone
/// M26). It makes no proof, and checks what the witness checks itself: its residual stream and logits against
/// crates/model's, its reply against the request's.
pub fn witness_cmd(weights: &str, request_path: &str) -> Result<(), String> {
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let desc = description()?;
    let w = weights_of(weights)?;
    let q = checked_request(w.bytes, request_path)?;
    let int = int_static(&w)?;
    let rd = int.r_data(&w, &desc)?;
    let t = q.prompt.len() + q.reply.len();
    let start = Instant::now();
    match int {
        Int::Gpt2(m) => witness_lines(&prepare_in(m, &rd, &q.prompt, &q.reply, None)?, t, threads, start),
        Int::Gemma3(m) => witness_lines(&rot_w::prepare_in(m, &rd, &q.prompt, &q.reply, None)?, t, threads, start),
        Int::Llama3(m) => witness_lines(&rot_w::prepare_llama_in(m, &rd, &q.prompt, &q.reply, None)?, t, threads, start),
    }
    Ok(())
}

fn witness_lines<M: Statement>(p: &Prepared<M>, t: usize, threads: usize, start: Instant) {
    println!("RESULT model_witness_alone T={t} threads={threads} seconds={:.3} peak_rss_MB={:.1}", start.elapsed().as_secs_f64(), mb(peak_rss_bytes()));
    for (name, d) in &p.times {
        println!("RESULT model_witness T={t} part=\"{name}\" seconds={:.3}", d.as_secs_f64());
    }
    for (name, d) in &p.parts {
        println!("RESULT model_witness_part T={t} part=\"{name}\" seconds={:.3}", d.as_secs_f64());
    }
}

/// `tensor model-prove WEIGHTS REQUEST PIECE PROOF CLAIM [STORE]`: the witness, `R`, the proof, the claim's
/// bytes, and the verifier natively. With `STORE`, a folder, the cells and the products' outputs go to files
/// there, mapped into memory and removed once mapped (milestone M19). `R`'s commitment is the one
/// `tensor model-root` saved, if there is one (M28).
pub fn prove_cmd(weights: &str, request_path: &str, piece: &str, out: &str, claim_out: &str, store: Option<&str>) -> Result<(), String> {
    let piece = piece_of(piece)?;
    let desc = description()?;
    let w = weights_of(weights)?;
    let q = checked_request(w.bytes, request_path)?;
    let int = int_static(&w)?;
    let start = Instant::now();
    let rd = int.r_data(&w, &desc)?;
    let r_values = start.elapsed().as_secs_f64();
    let start = Instant::now();
    let store = store.map(std::path::Path::new);
    let files = Files { weights, bytes: w.bytes, out, claim_out };
    match int {
        Int::Gpt2(m) => {
            let p = prepare_in(m, &rd, &q.prompt, &q.reply, store)?;
            prove_prepared(&files, &q, &desc, &rd, &p, piece, r_values, start.elapsed().as_secs_f64())
        }
        Int::Gemma3(m) => {
            let p = rot_w::prepare_in(m, &rd, &q.prompt, &q.reply, store)?;
            prove_prepared(&files, &q, &desc, &rd, &p, piece, r_values, start.elapsed().as_secs_f64())
        }
        Int::Llama3(m) => {
            let p = rot_w::prepare_llama_in(m, &rd, &q.prompt, &q.reply, store)?;
            prove_prepared(&files, &q, &desc, &rd, &p, piece, r_values, start.elapsed().as_secs_f64())
        }
    }
}

/// The files of a request's proof: the weights file's path and bytes, the proof's and the claim's paths.
struct Files<'a> {
    weights: &'a str,
    bytes: &'a [u8],
    out: &'a str,
    claim_out: &'a str,
}

/// [`prove_cmd`] after the witness, of either template.
#[allow(clippy::too_many_arguments)]
fn prove_prepared<M: Statement>(f: &Files, q: &Request, desc: &[u8], rd: &RData, p: &Prepared<M>, piece: u32, r_values: f64, witness: f64) -> Result<(), String> {
    let (weights, bytes, out, claim_out) = (f.weights, f.bytes, f.out, f.claim_out);
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let rss_witness = peak_rss_bytes();
    let circ = p.tm.circuit();
    let shapes = circ.shapes();
    let args = circ.args(&shapes, piece).ok_or_else(|| format!("a piece of 2^{piece} is below a lookup's leaves"))?;
    let cuts: usize = others(&args, circ.domains.len()).iter().map(|o| o.len()).sum();
    let (zero_values, cut_read, cut_every) = given_values(circ, &args, &shapes);
    let start = Instant::now();
    let (rcom, r_from) = r_for(weights, bytes, rd)?;
    let commit_r_s = start.elapsed().as_secs_f64();
    let r = rcom.root();
    let rss_r = peak_rss_bytes();
    let start = Instant::now();
    let searched = tensor_model_prove::commit::GRIND_NANOS.load(std::sync::atomic::Ordering::Relaxed);
    let proof = prove::<Native>(p, rd, &rcom, &r, &Params::new(piece));
    let proving = start.elapsed().as_secs_f64();
    let searched = tensor_model_prove::commit::GRIND_NANOS.load(std::sync::atomic::Ordering::Relaxed) - searched;
    let rss = peak_rss_bytes();
    let proof_bytes = proof.bytes();
    std::fs::write(out, &proof_bytes).map_err(|e| format!("{out}: {e}"))?;
    let claim = Claim::one(digest_bytes(&r), p.tm.semantics(), &q.prompt, &q.reply).encode();
    std::fs::write(claim_out, &claim).map_err(|e| format!("{claim_out}: {e}"))?;
    let (w, tail) = words(&proof_bytes);
    let start = Instant::now();
    let v = verify_described::<Native>(desc, &claim, &w, tail, Stage::Full).ok_or("the verifier returned no result")?;
    let native = start.elapsed().as_secs_f64();
    if v.claim != claim || v.c != proof.c || v.desc != rd.desc_hash {
        return Err("the verifier's claim, C or description is not the prover's".into());
    }
    let (pn, rn) = (q.prompt.len(), q.reply.len());
    let t = pn + rn;
    for (name, d) in &p.times {
        println!("RESULT model_witness T={t} piece={piece} part=\"{name}\" seconds={:.3}", d.as_secs_f64());
    }
    for (name, d) in &proof.times {
        println!("RESULT model_phase T={t} piece={piece} phase=\"{name}\" seconds={:.3}", d.as_secs_f64());
    }
    // The proofs of work (M33): each nonce, which is also the count of nonces before it that failed, and the
    // time of the searches.
    let nonces: Vec<String> = proof.marks.iter().filter(|m| m.0.ends_with(".work")).map(|m| format!("{}:{}", m.0, proof.words[m.1])).collect();
    println!("RESULT model_work T={t} piece={piece} nonces={} search_s={:.3}", nonces.join(","), searched as f64 * 1e-9);
    for (a, arg) in args.iter().enumerate() {
        let tree = circ.tree_layout(arg, &shapes);
        println!(
            "RESULT model_argument T={t} piece={piece} index={a} domains={} lookups={} sides={} leaves_used={} log_n={}",
            arg.domains.len(),
            arg.looks.len(),
            if arg.sides { "yes" } else { "no" },
            tree.used,
            tree.n
        );
    }
    println!(
        "RESULT model_prove T={t} P={pn} R={rn} piece={piece} threads={threads} store={} cells_elements={} outputs_elements={} R_values_s={r_values:.3} witness_s={witness:.3} commit_R_s={commit_r_s:.3} proof_s={proving:.3} request_s={:.3} verify_native_s={native:.3} proof_bytes={} peak_rss_MB={:.1} peak_rss_after_witness_MB={:.1} peak_rss_after_R_MB={:.1} R_from={r_from} R_values={} description_sha256={}",
        if p.cells.is_mapped() { "mapped" } else { "memory" },
        p.cells.elements(),
        p.y.elements(),
        witness + proving,
        proof_bytes.len(),
        mb(rss),
        mb(rss_witness),
        mb(rss_r),
        if rd.from_the_file() { "file" } else { "memory" },
        hex(&rd.desc_hash),
    );
    let (lay_c, lay_r) = (circ.request_layout(), circ.weights_layout());
    let leaves: u64 = circ.domains.iter().enumerate().map(|(d, _)| circ.leaves_of(&shapes, d) as u64).sum();
    println!(
        "RESULT model_sizes T={t} piece={piece} domains={} products={} arguments={} cut_sumchecks={cuts} zero_values={zero_values} cut_values={cut_read} cut_values_every_input={cut_every} leaves={leaves} request_used={} request_log_n={} request_columns={} r_used={} r_log_n={} r_columns={} log_e={} exceptions={} rows_used_range={} rows_used_gelu={} rows_used_small={} rows_used_exp={}",
        circ.domains.len(),
        circ.products.len(),
        args.len(),
        lay_c.used,
        lay_c.n,
        lay_c.cols,
        lay_r.used,
        lay_r.n,
        lay_r.cols,
        p.tm.dims().log_e,
        p.exceptions,
        p.used_rows[0],
        p.used_rows[1],
        p.used_rows[3],
        p.used_rows[4],
    );
    println!(
        "RESULT model_claim T={t} piece={piece} accepted=yes reply_equal_request=yes reply_tokens={rn} outputs_equal_{}=yes R={} C={} claim_bytes={} claim_sha256={}",
        // The integer model the witness's outputs were held to.
        held_to(p.tm.semantics()),
        hex(&digest_bytes(&r)),
        hex(&digest_bytes(&proof.c)),
        claim.len(),
        hex(&Sha256::digest(&claim))
    );
    Ok(())
}

/// The values of inputs a proof gives at the end of its sumchecks over domains (milestone M19): the zero-checks'
/// (each input's boxes, a product's output one value, a value the verifier computes none), and the sumchecks of cut
/// domains', which give those of the inputs their lookups read (`circuit::reads`); beside them, what the cut
/// sumchecks would give of every input but a product's output.
fn given_values<K: Relations + Copy + PartialEq>(circ: &Circuit<K>, args: &[Arg], shapes: &[Shape]) -> (usize, usize, usize) {
    let boxes = |s: &Src| match s {
        Src::Y(_) => 1,
        _ => circ.input_boxes(s).len(),
    };
    let zero: usize = circ.domains.iter().flat_map(|d| d.inputs.iter()).map(boxes).sum();
    let mut reads = Reads::new();
    let (mut read, mut every) = (0, 0);
    for (d, o) in others(args, circ.domains.len()).iter().enumerate() {
        let dom = &circ.domains[d];
        for (_, ls) in o {
            let mut held = vec![false; shapes[d].tables.len()];
            for &l in ls {
                held[l] = true;
            }
            for (s, &n) in dom.inputs.iter().zip(&reads.needs(dom, &held)) {
                let k = if matches!(s, Src::Y(_)) { 0 } else { boxes(s) };
                every += k;
                read += if n { k } else { 0 };
            }
        }
    }
    (zero, read, every)
}

/// `tensor model-sizes`: the model of the description (GPT-2 124M's unless `DESCRIPTION` names another; since
/// milestone M29 of either template) laid out at each number of positions, half of them the reply, without a
/// witness (one row of exceptions, or 2^`LOG_E` where `LOG_E` names a number from 0 to 20, milestone M37): what the
/// request, the lookups and `R` hold, and the arguments at each piece; since M37 the request's columns' height too.
pub fn layouts() -> Result<(), String> {
    let desc = description()?;
    let template = tensor_model::desc::Desc::parse(&desc).and_then(|d| d.template())?;
    let max_log_t = match &template {
        Template::Gpt2(s) => s.max_log_t(),
        Template::Rotary(s) => s.max_log_t(),
    };
    let log_e = match std::env::var("LOG_E") {
        Ok(v) => v.parse::<u32>().ok().filter(|&e| e <= 20).ok_or(format!("LOG_E={v}: a number from 0 to 20"))?,
        Err(_) => 0,
    };
    let desc_sha = hex(&Sha256::digest(&desc));
    for log_t in 1..=max_log_t {
        let dims = Dims { log_t, log_r: log_t - 1, log_e };
        let circuit = match &template {
            Template::Gpt2(s) => model(*s, dims).circuit,
            Template::Rotary(s) => tensor_model::rotary::model(*s, dims).circuit,
        };
        let circ = &circuit;
        let shapes = circ.shapes();
        let (c, r) = (circ.request_layout(), circ.weights_layout());
        let leaves: Vec<u64> = (0..circ.domains.len()).map(|d| circ.leaves_of(&shapes, d) as u64).collect();
        let largest = leaves.iter().copied().max().unwrap_or(0);
        let args = |k: u32| circ.args(&shapes, k).map_or("none".to_string(), |a| a.len().to_string());
        let cuts = |k: u32| circ.args(&shapes, k).map_or("none".to_string(), |a| others(&a, circ.domains.len()).iter().map(|o| o.len()).sum::<usize>().to_string());
        println!(
            "RESULT model_layout T={} domains={} products={} leaves={} largest_domain_leaves={largest} arguments_24={} arguments_26={} arguments_28={} cut_sumchecks_24={} cut_sumchecks_26={} cut_sumchecks_28={} request_used={} request_log_n={} request_columns={} r_used={} r_log_n={} r_columns={} log_e={log_e} request_h={} request_parts={} description_sha256={desc_sha}",
            1usize << log_t,
            circ.domains.len(),
            circ.products.len(),
            leaves.iter().sum::<u64>(),
            args(24),
            args(26),
            args(28),
            cuts(24),
            cuts(26),
            cuts(28),
            c.used,
            c.n,
            c.cols,
            r.used,
            r.n,
            r.cols,
            c.h,
            circ.parts.len()
        );
    }
    Ok(())
}

/// `tensor model-program`: the guest program as built, its verifying key, and the seconds SP1's set-up of the
/// program took here (milestone M28: one program for every model, so the set-up is made once whatever the model).
pub async fn program() -> Result<(), String> {
    let client = client().await;
    let (size, sha) = program_of(&MODEL_ELF);
    let start = Instant::now();
    let vkey = vkey_of(&client, MODEL_ELF).await?;
    let setup_s = start.elapsed().as_secs_f64();
    println!("RESULT model_program bytes={size} sha256={sha} vkey={vkey} setup_s={setup_s:.3}");
    Ok(())
}

/// `tensor model-guest WEIGHTS CLAIM PROOF`: the verifier as SP1's guest, stage after stage, in SP1's executor.
pub async fn guest(weights: &str, claim_path: &str, path: &str) -> Result<(), String> {
    let desc = description()?;
    // The model's sizes, read through the file's mapping (milestone M30): the weights are not read whole.
    let map = Mapped::open(std::path::Path::new(weights))?;
    int_of(map.bytes())?.sizes_of(&desc)?;
    map.give_back();
    let claim = read(claim_path)?;
    let proof = read(path)?;
    let c = Claim::decode(&claim).map_err(|e| e.message().to_string())?;
    let t = c.requests.first().map_or(0, |q| q.prompt.len() + q.reply.len());
    let client = client().await;
    let mut previous = 0u64;
    for stop in 0..=7u32 {
        let run = execute_elf(&client, MODEL_ELF, stdin(stop, &desc, &claim, &proof)).await;
        if run.exit_code() != 0 {
            return Err(format!("stage {stop}: exit code {}: {:?}", run.exit_code(), run.panic()));
        }
        let committed = run.committed();
        println!(
            "RESULT model_guest T={t} stop={stop} stage=\"{}\" exit={} cycles={} gas={} gas_of_stage={} poseidon2={} sha_compress={} public_values_bytes={} wall_s={:.1}",
            STAGES[stop as usize],
            run.exit_code(),
            run.cycles(),
            run.gas(),
            run.gas() as i64 - previous as i64,
            run.syscall("POSEIDON2"),
            run.syscall("SHA_COMPRESS"),
            committed.len(),
            run.wall.as_secs_f64()
        );
        previous = run.gas();
        if stop == 7 {
            if committed != public_values(&claim, &c_of(&proof)?, &desc) {
                return Err("the public values are not the claim, C and the description's SHA-256".into());
            }
            println!(
                "RESULT model_guest public_values_bytes={} begin_with_claim=yes equal_claim_C_description=yes description_sha256={} public_values={}",
                committed.len(),
                hex(&description_digest(&desc)),
                hex(&committed)
            );
        } else if !committed.is_empty() {
            return Err(format!("stage {stop} committed values"));
        }
    }
    Ok(())
}

/// `tensor model-request WEIGHTS TOKENS ID PROMPT NEW` (milestone M30): a request file of `tests/requests/`, the
/// first `PROMPT` tokens of sequence `ID` of the token file `TOKENS` as the prompt and the greedy reply of `NEW`
/// tokens that the integer model of the weights file writes to them, in the form `intgpt2 make-request`
/// (crates/host) writes for GPT-2's and Gemma 3's integers; this one reads Llama 3's too, which build A's host does
/// not. The weights file is read through its mapping.
pub fn request_cmd(weights: &str, tokens: &str, id: &str, prompt: &str, new: &str) -> Result<(), String> {
    let n = |s: &str| s.parse::<usize>().map_err(|e| format!("{s}: {e}"));
    let (n_prompt, n_new) = (n(prompt)?, n(new)?);
    let text = String::from_utf8(read(tokens)?).map_err(|e| format!("{tokens}: {e}"))?;
    let seq: Vec<u32> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .find_map(|l| l.strip_prefix(id).and_then(|r| r.strip_prefix(' ')))
        .ok_or(format!("{tokens}: no sequence {id}"))?
        .split(' ')
        .map(|w| w.parse::<u32>().map_err(|e| format!("{id}: {e}")))
        .collect::<Result<_, _>>()?;
    if n_prompt == 0 || n_new == 0 || seq.len() < n_prompt {
        return Err(format!("the sequence has {} tokens; asked for a prompt of {n_prompt} and a reply of {n_new}", seq.len()));
    }
    let map = Mapped::open(std::path::Path::new(weights))?;
    let bytes = map.bytes();
    let p = &seq[..n_prompt];
    let reply = match int_of(bytes)? {
        Int::Gpt2(m) => intgpt2_model::greedy(&m, p, n_new, &mut intgpt2_model::Direct).map_err(|e| format!("{e:?}"))?,
        Int::Gemma3(m) => intgemma3_model::greedy(&m, p, n_new, &mut intgpt2_model::Direct).map_err(|e| format!("{e:?}"))?,
        Int::Llama3(m) => intllama3_model::greedy(&m, p, n_new, &mut intgpt2_model::Direct).map_err(|e| format!("{e:?}"))?,
    };
    let ids = |v: &[u32]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ");
    println!("# A request: the first {n_prompt} tokens of sequence {id} of {tokens} as the prompt,");
    println!("# and the greedy reply of {n_new} tokens that the integer model with this commitment");
    println!("# writes to them. Made by: tensor model-request (crates/tensor-host).");
    println!("commitment {}", hex(&Sha256::digest(bytes)));
    println!("semantics {}", String::from_utf8_lossy(semantics_of(bytes)));
    println!("prompt {}", ids(p));
    println!("reply {}", ids(&reply));
    Ok(())
}

/// `tensor model-tamper WEIGHTS REQUEST PIECE`: the tamper cases, natively and in the guest.
pub async fn tamper_cmd(weights: &str, request_path: &str, piece: &str) -> Result<(), String> {
    let piece = piece_of(piece)?;
    let desc = description()?;
    let w = weights_of(weights)?;
    let bytes = w.bytes;
    let q = checked_request(bytes, request_path)?;
    let int = int_static(&w)?;
    let mut rd = int.r_data(&w, &desc)?;
    let cases: Vec<Case> = match int {
        Int::Gpt2(m) => {
            let mut p = prepare(m, &rd, &q.prompt, &q.reply)?;
            let (rcom, _) = r_for(weights, bytes, &rd)?;
            let honest = tamper::honest::<Native>(&p, &rd, &rcom, piece);
            let tables = tables_of(m);
            let start = Instant::now();
            let cases = tamper::cases::<Native>(&mut p, &mut rd, &rcom, m, &tables, &honest, piece);
            println!("RESULT model_tamper made={} cases_s={:.1}", cases.len(), start.elapsed().as_secs_f64());
            cases
        }
        Int::Gemma3(m) => {
            let mut p = rot_w::prepare(m, &rd, &q.prompt, &q.reply)?;
            let (rcom, _) = r_for(weights, bytes, &rd)?;
            let honest = tamper::honest::<Native>(&p, &rd, &rcom, piece);
            let tables = rot_w::tables_of(m);
            let start = Instant::now();
            let cases = tamper::rotary_cases::<Native>(&mut p, &mut rd, &rcom, m, &tables, &honest, piece);
            println!("RESULT model_tamper made={} cases_s={:.1}", cases.len(), start.elapsed().as_secs_f64());
            cases
        }
        Int::Llama3(m) => {
            let mut p = rot_w::prepare_llama(m, &rd, &q.prompt, &q.reply)?;
            let (rcom, _) = r_for(weights, bytes, &rd)?;
            let honest = tamper::honest::<Native>(&p, &rd, &rcom, piece);
            let tables = rot_w::tables_rw(&RW::llama3(&m.w));
            let start = Instant::now();
            let cases = tamper::llama_cases::<Native>(&mut p, &mut rd, &rcom, m, &tables, &honest, piece);
            println!("RESULT model_tamper made={} cases_s={:.1} R_values={}", cases.len(), start.elapsed().as_secs_f64(), if rd.from_the_file() { "file" } else { "memory" });
            cases
        }
    };
    let client = client().await;
    let mut refused = 0;
    let quote = |x: &str| x.replace('"', "'");
    for (k, case) in cases.iter().enumerate() {
        let (w, tail) = words(&case.bytes());
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let d = case.description(&rd);
        let native = panic_message(|| {
            verify_described::<Native>(d, &case.claim, &w, tail, Stage::Full);
        });
        std::panic::set_hook(hook);
        let run = execute_elf(&client, MODEL_ELF, stdin(7, d, &case.claim, &case.bytes())).await;
        let panic = run.panic();
        let (file, message) = panic.as_ref().map(|p| (p.file.clone(), p.message.clone())).unwrap_or_default();
        let ok = run.exit_code() == 1
            && run.committed().is_empty()
            && message == case.expect
            && file == case.file
            && native.as_deref() == Some(case.expect);
        refused += ok as usize;
        println!(
            "RESULT model_tamper case={} name=\"{}\" refused={} exit={} public_values_bytes={} location=\"{}\" message=\"{}\" expected=\"{}\" native=\"{}\" gas={} witness=\"{}\" change=\"{}\"",
            k + 1,
            case.name,
            if ok { "yes" } else { "NO" },
            run.exit_code(),
            run.committed().len(),
            panic.as_ref().map(|p| p.location.clone()).unwrap_or_default(),
            quote(&message),
            quote(case.expect),
            quote(native.as_deref().unwrap_or("accepted")),
            run.gas(),
            quote(&case.witness.join("; ")),
            quote(&case.change)
        );
    }
    println!("RESULT model_tamper made={} refused={refused}", cases.len());
    if refused != cases.len() {
        return Err(format!("{} of {} tamper cases not refused as expected", cases.len() - refused, cases.len()));
    }
    Ok(())
}
