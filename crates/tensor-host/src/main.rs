//! `tensor`: the runs of milestone M15 (build B's first slice, docs/07-stage4-build-b.md, section 8), since
//! milestone M17 those of one block of GPT-2 (roadmap item 14; section 12), and since milestone M18 those of
//! a whole request.
//!
//! ```text
//! tensor root WEIGHTS                              R of a weights file, its SHA-256 H, and the id
//! tensor data WEIGHTS TOKENS SEQUENCE LOG_T OUT    the slice's data on 2^LOG_T positions, checked against crates/model
//! tensor prove SLICE PROOF                         the CPU prover: time and peak memory; the verifier natively
//! tensor program                                   the guest program as built: its size, SHA-256 and verifying key
//! tensor guest R PROOF                             the verifier as SP1's guest, stage after stage, in SP1's executor
//! tensor units                                     the guest's units, each from two runs
//! tensor tamper SLICE                              the tamper cases, natively and in the guest
//! tensor block-root WEIGHTS L                      R of block L (milestone M17)
//! tensor block-prove WEIGHTS REQUEST L LOG_T PROOF block L on 2^LOG_T tokens of a request: the witness, R, the proof, the verifier natively
//! tensor block-sizes                               the block laid out at each number of positions, without a witness
//! tensor block-program                             the block's guest program as built: its size, SHA-256 and verifying key
//! tensor block-guest WEIGHTS R PROOF               the block's verifier as SP1's guest, stage after stage, in SP1's executor
//! tensor block-tamper WEIGHTS REQUEST L LOG_T      the block's tamper cases, natively and in the guest
//! tensor model-root WEIGHTS                        R of a whole weights file (milestone M18)
//! tensor model-prove WEIGHTS REQUEST PIECE PROOF CLAIM [STORE]
//!                                                  a whole request: the witness, R, the proof, the claim, the verifier natively;
//!                                                  with STORE, a folder, the cells and the products' outputs in files there,
//!                                                  mapped into memory and removed once mapped (milestone M19)
//! tensor model-witness WEIGHTS REQUEST               the witness alone, in memory, timed part by part (M26)
//! tensor model-memory WEIGHTS REQUEST PIECE [STORE]   what the card's passes hold, phase by phase (M32)
//! tensor model-memory-form TOKENS REPLY PIECE [all|N]
//!                                                  the same under the memory of M38, each cell at its class by form,
//!                                                  from the statement alone: no witness, no weights (M38)
//! tensor model-sizes                               GPT-2 laid out at each number of positions, without a witness
//! tensor model-program                             the whole model's guest program as built: its size, SHA-256 and verifying key
//! tensor model-guest WEIGHTS CLAIM PROOF           the whole model's verifier as SP1's guest, stage after stage, in SP1's executor
//! tensor model-tamper WEIGHTS REQUEST PIECE        the whole model's tamper cases, natively and in the guest
//! tensor model-request WEIGHTS TOKENS ID PROMPT NEW  a request file: the first PROMPT tokens of sequence ID and the
//!                                                  integer model's greedy reply of NEW tokens (M30)
//! tensor card-prove WEIGHTS REQUEST PIECE PROOF CLAIM [host|card] [profile] [single]
//!                                                  a whole request with build B's passes on a card (milestone M20; the
//!                                                  feature card, or card-host for the same passes on the host); who
//!                                                  lays the domains' inputs out (card if not given), and with
//!                                                  profile every function of the card's table timed (milestone M22)
//! tensor card-sp1-prove WEIGHTS CLAIM PROOF OUT cuda|cpu
//!                                                  SP1's compressed proof of the whole model's verifier on that proof
//!                                                  (cuda: the feature cuda, a card)
//! tensor card-sp1-verify WEIGHTS CLAIM PROOF SP1PROOF
//!                                                  SP1 6.10.0's verifier on that compressed proof, and its public values
//! tensor card-session WEIGHTS PIECE OUTDIR cuda|cpu REQUEST...
//!                                                  the requests of a session in one process: the weights, R, SP1's client
//!                                                  and key set up once, then each request's tensor proof and SP1's proof,
//!                                                  OUTDIR/K.proof, K.claim and K.sp1, each written as soon as it is made
//! tensor card-batching TOKENS REPLY PIECE [request|R|both] [all|off] [runs=K] [profile]
//!                                                  the batching of the card's engine at a model's sizes, from the
//!                                                  statement alone: its claims at random points on random cells,
//!                                                  timed (milestone M41)
//! ```
//!
//! Each figure is printed on a line that starts `RESULT`, which the exit test copies into its record.
//! **No security claim**: a refused tamper case shows that this change was refused, and nothing more.
use std::process::ExitCode;
use std::time::Instant;

use sha2::{Digest as _, Sha256};
use tensor_host::{
    block, client, data, digest_bytes, model, execute, hex, panic_message, peak_rss_bytes, program, tamper, unhex, units,
    verify_stdin, vkey, words, Native,
};
use tensor_prove::prover::{prove, Params, WeightsCommitment};
use tensor_prove::slice;
use tensor_prove::witness::Witness;
use tensor_verify::field::Gl;
use tensor_verify::layout::{u, ID};
use tensor_verify::verifier::{verify, Stage};

const STAGES: [&str; 8] =
    ["read", "claim", "lookup argument", "zero-check", "matrix product", "batching", "opening of the request", "opening of R"];

fn usage() -> ExitCode {
    eprintln!(
        "usage: tensor root WEIGHTS | data WEIGHTS TOKENS SEQUENCE LOG_T OUT | prove SLICE PROOF | program | guest R PROOF | units | tamper SLICE | block-root WEIGHTS L | block-prove WEIGHTS REQUEST L LOG_T PROOF | block-sizes | block-program | block-guest WEIGHTS R PROOF | block-tamper WEIGHTS REQUEST L LOG_T | model-root WEIGHTS | model-prove WEIGHTS REQUEST PIECE PROOF CLAIM [STORE] | model-witness WEIGHTS REQUEST | model-memory WEIGHTS REQUEST PIECE [STORE] | model-memory-form TOKENS REPLY PIECE [all|N] | model-sizes | model-program | model-guest WEIGHTS CLAIM PROOF | model-tamper WEIGHTS REQUEST PIECE | model-request WEIGHTS TOKENS ID PROMPT NEW | card-prove WEIGHTS REQUEST PIECE PROOF CLAIM [host|card] [profile] [single] | card-sp1-prove WEIGHTS CLAIM PROOF OUT cuda|cpu | card-sp1-verify WEIGHTS CLAIM PROOF SP1PROOF | card-session WEIGHTS PIECE OUTDIR cuda|cpu REQUEST... | card-trees STATES LEAVES | card-batching TOKENS REPLY PIECE [request|R|both] [all|off] [runs=K] [profile] (the last six with the feature card-host)"
    );
    ExitCode::from(2)
}

fn number(s: &str) -> Result<usize, String> {
    s.parse().map_err(|e| format!("{s}: {e}"))
}

fn read(path: &str) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("{path}: {e}"))
}

fn mb(bytes: u64) -> f64 {
    bytes as f64 / 1e6
}

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let a: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let result = match a.as_slice() {
        ["root", weights] => root(weights),
        ["data", weights, tokens, seq, log_t, out] => make_data(weights, tokens, seq, log_t, out),
        ["prove", slice, out] => prove_cmd(slice, out),
        ["program"] => program_cmd().await,
        ["guest", r, proof] => guest(r, proof).await,
        ["units"] => units_cmd().await,
        ["tamper", slice] => tamper_cmd(slice).await,
        ["block-root", weights, l] => number(l).and_then(|l| block::root(weights, l)),
        ["block-prove", weights, request, l, log_t, out] => match (number(l), number(log_t)) {
            (Ok(l), Ok(t)) => block::prove(weights, request, l, t as u32, out),
            (Err(e), _) | (_, Err(e)) => Err(e),
        },
        ["block-program"] => block::program().await,
        ["block-sizes"] => block::layouts(),
        ["block-guest", weights, r, proof] => block::guest(weights, r, proof).await,
        ["block-tamper", weights, request, l, log_t] => match (number(l), number(log_t)) {
            (Ok(l), Ok(t)) => block::tamper_cmd(weights, request, l, t as u32).await,
            (Err(e), _) | (_, Err(e)) => Err(e),
        },
        ["model-root", weights] => model::root(weights),
        ["model-prove", weights, request, piece, out, claim] => model::prove_cmd(weights, request, piece, out, claim, None),
        ["model-prove", weights, request, piece, out, claim, store] => model::prove_cmd(weights, request, piece, out, claim, Some(store)),
        ["model-witness", weights, request] => model::witness_cmd(weights, request),
        ["model-memory", weights, request, piece, store @ ..] if store.len() <= 1 => {
            tensor_host::memory::memory_cmd(weights, request, piece, store.first().copied())
        }
        ["model-memory-form", tokens, reply, piece, setting @ ..] if setting.len() <= 1 => {
            tensor_host::memory::form_cmd(tokens, reply, piece, setting.first().copied().unwrap_or("all"))
        }
        ["model-sizes"] => model::layouts(),
        ["model-program"] => model::program().await,
        ["model-guest", weights, claim, proof] => model::guest(weights, claim, proof).await,
        ["model-tamper", weights, request, piece] => model::tamper_cmd(weights, request, piece).await,
        ["model-request", weights, tokens, id, prompt, new] => model::request_cmd(weights, tokens, id, prompt, new),
        #[cfg(feature = "card-host")]
        ["card-prove", weights, request, piece, out, claim, options @ ..] if options.len() <= 3 => {
            tensor_host::card::prove_cmd(weights, request, piece, out, claim, options)
        }
        #[cfg(feature = "card-host")]
        ["card-sp1-prove", weights, claim, proof, out, backend] => tensor_host::card::sp1_prove(weights, claim, proof, out, backend).await,
        #[cfg(feature = "card-host")]
        ["card-sp1-verify", weights, claim, proof, sp1] => tensor_host::card::sp1_verify(weights, claim, proof, sp1).await,
        #[cfg(feature = "card-host")]
        ["card-session", weights, piece, outdir, backend, requests @ ..] => {
            tensor_host::card::session_cmd(weights, piece, outdir, backend, requests).await
        }
        #[cfg(feature = "card-host")]
        ["card-trees", states, leaves] => tensor_host::card::trees_cmd(states, leaves),
        #[cfg(feature = "card-host")]
        ["card-batching", tokens, reply, piece, options @ ..] if options.len() <= 4 => {
            tensor_host::batching::batching_cmd(tokens, reply, piece, options)
        }
        _ => return usage(),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("tensor: {e}");
            ExitCode::FAILURE
        }
    }
}

/// The script that computes `R` from the weights file (note, section 5): the file is checked by
/// `crates/model` first, then the slice's arrays are laid out as `ID` says and committed.
fn root(weights: &str) -> Result<(), String> {
    let file = read(weights)?;
    let h = Sha256::digest(&file);
    let w = data::weights(&file)?;
    let start = Instant::now();
    let wc = WeightsCommitment::new::<Native>(&w);
    let seconds = start.elapsed().as_secs_f64();
    println!("id: {}", String::from_utf8_lossy(ID));
    println!(
        "RESULT root R={} H={} id_sha256={} elements={} seconds={seconds:.3}",
        hex(&digest_bytes(&wc.root())),
        hex(&h),
        hex(&Sha256::digest(ID)),
        wc.vector.len()
    );
    Ok(())
}

fn make_data(weights: &str, tokens: &str, seq: &str, log_t: &str, out: &str) -> Result<(), String> {
    let file = read(weights)?;
    let text = String::from_utf8(read(tokens)?).map_err(|e| e.to_string())?;
    let toks = data::tokens(&text, seq)?;
    let log_t: u32 = log_t.parse().map_err(|e| format!("LOG_T: {e}"))?;
    let s = data::slice(&file, &toks, log_t)?;
    let bytes = slice::write(&s);
    std::fs::write(out, &bytes).map_err(|e| format!("{out}: {e}"))?;
    let t = 1usize << log_t;
    let shifts = (s.input.s.iter().min().unwrap(), s.input.s.iter().max().unwrap());
    println!(
        "RESULT data T={t} sequence={seq} FC_K={} shifts={}..{} slice_sha256={} u_checked=yes",
        s.weights.fc_k,
        shifts.0,
        shifts.1,
        hex(&Sha256::digest(&bytes))
    );
    Ok(())
}

/// The flags and branches of the committed elements: how often the data reach the clamp and each
/// branch of GELU.
fn branches(wit: &Witness) -> String {
    let count = |col: usize, v: i64| wit.ucols[col].iter().filter(|x| x.0 == Gl::from_i64(v).0).count();
    format!(
        "flag_minus={} flag_plus={} branch_low={} branch_table={} branch_high={}",
        count(u::FLAG, -1),
        count(u::FLAG, 1),
        count(u::BRANCH, -1),
        count(u::BRANCH, 0) - (wit.ucols[u::BRANCH].len() - wit.t() * tensor_verify::layout::F),
        count(u::BRANCH, 1)
    )
}

fn prove_cmd(path: &str, out: &str) -> Result<(), String> {
    let s = slice::read(&read(path)?)?;
    let t = 1usize << s.input.log_t;
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let start = Instant::now();
    let wc = WeightsCommitment::new::<Native>(&s.weights);
    let commit_r = start.elapsed().as_secs_f64();
    let rss_r = peak_rss_bytes();
    let start = Instant::now();
    let mut wit = Witness::new(&s.input, &s.weights);
    wit.derive();
    let witness = start.elapsed().as_secs_f64();
    if !wit.missing.is_empty() {
        return Err(format!("the witness does not hold: {:?}", &wit.missing[..wit.missing.len().min(4)]));
    }
    if wit.u != s.u {
        return Err("the prover's u is not what crates/model computes".into());
    }
    let start = Instant::now();
    let proof = prove::<Native>(&wc.root(), &wc, &s.weights, &wit, &wit, &Params::default());
    let proving = start.elapsed().as_secs_f64();
    let rss = peak_rss_bytes();
    let bytes = proof.bytes();
    std::fs::write(out, &bytes).map_err(|e| format!("{out}: {e}"))?;
    let (w, tail) = words(&bytes);
    let start = Instant::now();
    let v = verify::<Native>(&wc.root(), &w, tail, Stage::Full).ok_or("the verifier returned no result")?;
    let native = start.elapsed().as_secs_f64();
    if v.r != wc.root() || v.c != proof.c {
        return Err("the verifier's R or C is not the prover's".into());
    }
    for (name, d) in &proof.times {
        println!("RESULT phase T={t} phase=\"{name}\" seconds={:.3}", d.as_secs_f64());
    }
    println!(
        "RESULT prove T={t} threads={threads} commit_R_s={commit_r:.3} witness_s={witness:.3} proof_s={proving:.3} request_s={:.3} verify_native_s={native:.3} proof_bytes={} peak_rss_MB={:.1} peak_rss_after_R_MB={:.1} log_e={} u_equal=yes accepted=yes R={} C={}",
        witness + proving,
        bytes.len(),
        mb(rss),
        mb(rss_r),
        proof.log_e,
        hex(&digest_bytes(&wc.root())),
        hex(&digest_bytes(&proof.c))
    );
    println!("RESULT values T={t} {}", branches(&wit));
    Ok(())
}

/// The root of the request's commitment, from the proof's header: version, `log_t`, `log_e`, queries,
/// `K`, then `C` in four words of two 32-bit halves each.
fn c_of(proof: &[u8]) -> Result<[u8; 32], String> {
    let (w, _) = words(proof);
    if w.len() < 9 {
        return Err("the proof is shorter than its header".into());
    }
    let mut out = [0u8; 32];
    for k in 0..4 {
        out[8 * k..8 * k + 8].copy_from_slice(&w[5 + k].to_le_bytes());
    }
    Ok(out)
}

/// The guest program as built, and the hash of its verifying key: a program of its own, with its own key.
async fn program_cmd() -> Result<(), String> {
    let client = client().await;
    let (size, sha) = program();
    println!("RESULT program bytes={size} sha256={sha} vkey={}", vkey(&client).await?);
    Ok(())
}

async fn guest(r_hex: &str, path: &str) -> Result<(), String> {
    let r = unhex(r_hex)?;
    if r.len() != 32 {
        return Err("R is 32 bytes".into());
    }
    let proof = read(path)?;
    let client = client().await;
    let mut previous = 0u64;
    for stop in 0..=7u32 {
        let run = execute(&client, verify_stdin(stop, &r, &proof)).await;
        if run.exit_code() != 0 {
            return Err(format!("stage {stop}: exit code {}: {:?}", run.exit_code(), run.panic()));
        }
        let committed = run.committed();
        println!(
            "RESULT guest stop={stop} stage=\"{}\" exit={} cycles={} gas={} gas_of_stage={} poseidon2={} sha_compress={} public_values_bytes={} wall_s={:.1}",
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
            let mut want = r.clone();
            want.extend_from_slice(&c_of(&proof)?);
            if committed != want {
                return Err("the public values are not R and C".into());
            }
            println!("RESULT guest public_values={} equal_R_C=yes", hex(&committed));
        } else if !committed.is_empty() {
            return Err(format!("stage {stop} committed values"));
        }
    }
    Ok(())
}

async fn units_cmd() -> Result<(), String> {
    let client = client().await;
    for m in units::all(&client).await {
        println!("{}", m.line());
    }
    Ok(())
}

async fn tamper_cmd(path: &str) -> Result<(), String> {
    let s = slice::read(&read(path)?)?;
    let wc = WeightsCommitment::new::<Native>(&s.weights);
    let mut wit = Witness::new(&s.input, &s.weights);
    wit.derive();
    let proof = prove::<Native>(&wc.root(), &wc, &s.weights, &wit, &wit, &Params::default());
    let cases = tamper::cases(&s.weights, &wc, &s.input, &wit, &proof);
    let client = client().await;
    let mut refused = 0;
    let mut made = 0;
    for (k, case) in cases.iter().enumerate() {
        let quote = |x: &str| x.replace('"', "'");
        if case.proof.is_empty() {
            println!("RESULT tamper case={} row={} made=no change=\"{}\"", k + 1, case.row, quote(&case.change));
            continue;
        }
        made += 1;
        let (w, tail) = words(&case.proof);
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let native = panic_message(|| {
            verify::<Native>(&case.r, &w, tail, Stage::Full);
        });
        std::panic::set_hook(hook);
        let run = execute(&client, verify_stdin(7, &digest_bytes(&case.r), &case.proof)).await;
        let p = run.panic();
        let (file, message) = p.as_ref().map(|p| (p.file.clone(), p.message.clone())).unwrap_or_default();
        let ok = run.exit_code() == 1
            && run.committed().is_empty()
            && message == case.expect
            && file == case.file
            && native.as_deref() == Some(case.expect);
        refused += ok as usize;
        println!(
            "RESULT tamper case={} row={} refused={} exit={} public_values_bytes={} location=\"{}\" message=\"{}\" expected=\"{}\" native=\"{}\" gas={} witness=\"{}\" change=\"{}\"",
            k + 1,
            case.row,
            if ok { "yes" } else { "NO" },
            run.exit_code(),
            run.committed().len(),
            p.as_ref().map(|p| p.location.clone()).unwrap_or_default(),
            quote(&message),
            quote(case.expect),
            quote(native.as_deref().unwrap_or("accepted")),
            run.gas(),
            quote(&case.witness.join("; ")),
            quote(&case.change)
        );
    }
    println!("RESULT tamper made={made} refused={refused}");
    if refused != made {
        return Err(format!("{} of {made} tamper cases not refused as expected", made - refused));
    }
    Ok(())
}
