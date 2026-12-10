//! Milestone M17 (roadmap item 14, docs/07-stage4-build-b.md, section 12): one block of the integer GPT-2
//! proved with build B on the CPU (crates/tensor/full-prove), its proof verified natively and by the guest
//! of crates/tensor-full-guest in SP1's executor, and its tamper cases.
//!
//! The block's input is crates/model's residual stream before the block, from its forward pass on the
//! first 2^`log_t` tokens of a request of `tests/requests/` (the prompt, then the reply). Each figure is
//! printed on a line that starts `RESULT`.
//!
//! **No security claim.** A refused tamper case shows that this change was refused, and nothing more.
use std::time::Instant;

use intgpt2_model::Model;
use sp1_sdk::SP1Stdin;
use tensor_full::block::{self as b, Dims};
use tensor_full::verify::verify_block;
use tensor_full_prove::gpt2::{prepare, prove_block, stages, Prepared};
use tensor_full_prove::prover::{Params, RCom};
use tensor_full_prove::tamper;
use tensor_verify::layout::ceil_log2;
use tensor_verify::verifier::Stage;

use crate::{client, digest_bytes, execute_elf, hex, panic_message, peak_rss_bytes, program_of, vkey_of, words, Native, FULL_ELF};

const STAGES: [&str; 8] =
    ["read", "claim", "lookup argument", "zero-checks", "products", "batching", "opening of the request", "opening of R"];

/// The tokens of a request file: the prompt's, then the reply's.
pub fn request_tokens(text: &str) -> Result<Vec<u32>, String> {
    let mut out = Vec::new();
    for key in ["prompt", "reply"] {
        let line = text
            .lines()
            .find(|l| l.split_whitespace().next() == Some(key))
            .ok_or_else(|| format!("the request has no line {key}"))?;
        for t in line.split_whitespace().skip(1) {
            out.push(t.parse::<u32>().map_err(|e| format!("token {t}: {e}"))?);
        }
    }
    Ok(out)
}

/// The six sizes the guest reads: `n_embd`, `n_head`, log2 of a head's size, `d_mlp`, the entries of `EXP`,
/// log2 of those of `GELU`.
pub fn sizes(d: &Dims) -> [u64; 6] {
    let p = d.params();
    [p[0], p[1], p[2], p[3], p[4], p[5]]
}

/// The guest's input: `stop` (0 reads only; 7 verifies all of it), the sizes, `R`, the proof.
pub fn stdin(stop: u32, sizes: [u64; 6], r: &[u8], proof: &[u8]) -> SP1Stdin {
    let mut stdin = SP1Stdin::new();
    stdin.write(&stop);
    stdin.write(&sizes);
    stdin.write_slice(r);
    stdin.write_slice(proof);
    stdin
}

/// The request's root `C` from a proof's header: version, `log_t`, `log_e`, queries, then `C` in four words.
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

/// What a verified proof commits: the eight sizes, `R`, `C`.
pub fn public_values(dims: &Dims, r: &[u8], c: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = dims.params().iter().flat_map(|p| p.to_le_bytes()).collect();
    out.extend_from_slice(r);
    out.extend_from_slice(c);
    out
}

fn read(path: &str) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("{path}: {e}"))
}

fn model(bytes: &[u8]) -> Result<Model<'_>, String> {
    Model::new(bytes).map_err(|e| format!("the weights file: {e:?}"))
}

fn mb(bytes: u64) -> f64 {
    bytes as f64 / 1e6
}

/// The witness of block `l` on the first 2^`log_t` tokens of a request, checked against crates/model.
fn prepared(m: &Model, request: &str, l: usize, log_t: u32) -> Result<(Prepared, f64, f64), String> {
    let toks = request_tokens(&String::from_utf8(read(request)?).map_err(|e| e.to_string())?)?;
    let t = 1usize << log_t;
    if toks.len() < t || l >= m.w.cfg.n_layer {
        return Err(format!("{} tokens and {} blocks: no block {l} on {t} positions", toks.len(), m.w.cfg.n_layer));
    }
    let start = Instant::now();
    let st = stages(m, &toks[..t]);
    let forward = start.elapsed().as_secs_f64();
    let start = Instant::now();
    let p = prepare(m, l, st.input(l), log_t);
    let witness = start.elapsed().as_secs_f64();
    if p.r1 != st.attn[l] || p.r2 != st.mlp[l] {
        return Err("the witness's outputs are not crates/model's".into());
    }
    Ok((p, forward, witness))
}

/// `tensor block-root WEIGHTS L`: block `l`'s `R`.
pub fn root(weights: &str, l: usize) -> Result<(), String> {
    let bytes = read(weights)?;
    let m = model(&bytes)?;
    let dims = tensor_full_prove::gpt2::dims_of(&m.w.cfg, 0, 0);
    let blk = b::block(dims);
    let wd = tensor_full_prove::gpt2::weights(&blk, &m, l);
    let start = Instant::now();
    let rc = RCom::new::<b::Kind, Native>(&blk.circuit, &wd);
    println!(
        "RESULT block_root block={l} R={} elements={} log_n={} seconds={:.3}",
        hex(&digest_bytes(&rc.root())),
        rc.vector.len(),
        rc.com.n,
        start.elapsed().as_secs_f64()
    );
    Ok(())
}

/// `tensor block-prove WEIGHTS REQUEST L LOG_T PROOF`: the witness, `R`, the proof and the verifier natively.
pub fn prove(weights: &str, request: &str, l: usize, log_t: u32, out: &str) -> Result<(), String> {
    let bytes = read(weights)?;
    let m = model(&bytes)?;
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let (p, forward, witness) = prepared(&m, request, l, log_t)?;
    let rss_witness = peak_rss_bytes();
    let start = Instant::now();
    let rc = RCom::new::<b::Kind, Native>(&p.block.circuit, &p.wd);
    let commit_r = start.elapsed().as_secs_f64();
    let r = rc.root();
    let rss_r = peak_rss_bytes();
    let start = Instant::now();
    let proof = prove_block::<Native>(&p, &r, &rc, &Params::default());
    let proving = start.elapsed().as_secs_f64();
    let rss = peak_rss_bytes();
    let proof_bytes = proof.bytes();
    std::fs::write(out, &proof_bytes).map_err(|e| format!("{out}: {e}"))?;
    let base = Dims { log_t: 0, log_e: 0, ..p.block.dims };
    let start = Instant::now();
    let v = verify_block::<Native>(base, &r, &proof.words, 0, Stage::Full).ok_or("the verifier returned no result")?;
    let native = start.elapsed().as_secs_f64();
    if v.r != r || v.c != proof.c {
        return Err("the verifier's R or C is not the prover's".into());
    }
    let t = 1usize << log_t;
    let circ = &p.block.circuit;
    let shapes = circ.shapes();
    let tree = circ.tree_layout(&shapes);
    let (lay_c, lay_r) = (circ.request_layout(), circ.weights_layout());
    for (d, (dom, sh)) in circ.domains.iter().zip(&shapes).enumerate() {
        println!(
            "RESULT domain T={t} index={d} name=\"{}\" log_n={} degree={} inputs={} terms={} lookups={}",
            dom.name,
            dom.n,
            dom.degree,
            dom.inputs.len(),
            sh.terms,
            sh.tables.len()
        );
    }
    for (name, d) in &proof.times {
        println!("RESULT phase T={t} phase=\"{name}\" seconds={:.3}", d.as_secs_f64());
    }
    println!(
        "RESULT block_prove T={t} block={l} threads={threads} forward_s={forward:.3} witness_s={witness:.3} commit_R_s={commit_r:.3} proof_s={proving:.3} request_s={:.3} verify_native_s={native:.3} proof_bytes={} peak_rss_MB={:.1} peak_rss_after_witness_MB={:.1} peak_rss_after_R_MB={:.1}",
        witness + proving,
        proof_bytes.len(),
        mb(rss),
        mb(rss_witness),
        mb(rss_r),
    );
    println!(
        "RESULT block_sizes T={t} domains={} products={} request_used={} request_log_n={} request_columns={} r_used={} r_log_n={} tree_leaves_used={} tree_log_n={} log_e={} exceptions={} rows_used_range={} rows_used_gelu={} rows_used_small={} rows_used_exp={}",
        circ.domains.len(),
        circ.products.len(),
        lay_c.used,
        lay_c.n,
        lay_c.cols,
        lay_r.used,
        lay_r.n,
        tree.used,
        tree.n,
        p.block.dims.log_e,
        p.exceptions,
        p.used_rows[0],
        p.used_rows[1],
        p.used_rows[3],
        p.used_rows[4],
    );
    println!(
        "RESULT block_claim T={t} accepted=yes outputs_equal_crates_model=yes R={} C={} exceptions_log={}",
        hex(&digest_bytes(&r)),
        hex(&digest_bytes(&proof.c)),
        ceil_log2(p.exceptions)
    );
    Ok(())
}

/// `tensor block-sizes`: the block of GPT-2 124M laid out at each number of positions, without a witness (one
/// row of exceptions): what the request, the tree of the lookup argument and `R` hold.
pub fn layouts() -> Result<(), String> {
    for log_t in 0..=b::MAX_LOG_T {
        let blk = b::block(Dims::gpt2(log_t, 0));
        let circ = &blk.circuit;
        let shapes = circ.shapes();
        let tree = circ.tree_layout(&shapes);
        let (c, r) = (circ.request_layout(), circ.weights_layout());
        println!(
            "RESULT block_layout T={} request_used={} request_log_n={} request_columns={} tree_leaves_used={} tree_log_n={} r_used={} r_log_n={}",
            1usize << log_t,
            c.used,
            c.n,
            c.cols,
            tree.used,
            tree.n,
            r.used,
            r.n
        );
    }
    Ok(())
}

/// `tensor block-program`: the guest program as built, and its verifying key.
pub async fn program() -> Result<(), String> {
    let client = client().await;
    let (size, sha) = program_of(&FULL_ELF);
    println!("RESULT block_program bytes={size} sha256={sha} vkey={}", vkey_of(&client, FULL_ELF).await?);
    Ok(())
}

/// `tensor block-guest WEIGHTS R PROOF`: the verifier as SP1's guest, stage after stage, in SP1's executor.
pub async fn guest(weights: &str, r_hex: &str, path: &str) -> Result<(), String> {
    let bytes = read(weights)?;
    let m = model(&bytes)?;
    let r = crate::unhex(r_hex)?;
    if r.len() != 32 {
        return Err("R is 32 bytes".into());
    }
    let proof = read(path)?;
    let (w, _) = words(&proof);
    if w.len() < 3 {
        return Err("the proof is shorter than its header".into());
    }
    let dims = tensor_full_prove::gpt2::dims_of(&m.w.cfg, w[1] as u32, w[2] as u32);
    let client = client().await;
    let mut previous = 0u64;
    for stop in 0..=7u32 {
        let run = execute_elf(&client, FULL_ELF, stdin(stop, sizes(&dims), &r, &proof)).await;
        if run.exit_code() != 0 {
            return Err(format!("stage {stop}: exit code {}: {:?}", run.exit_code(), run.panic()));
        }
        let committed = run.committed();
        println!(
            "RESULT block_guest T={} stop={stop} stage=\"{}\" exit={} cycles={} gas={} gas_of_stage={} poseidon2={} sha_compress={} public_values_bytes={} wall_s={:.1}",
            1usize << dims.log_t,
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
            if committed != public_values(&dims, &r, &c_of(&proof)?) {
                return Err("the public values are not the sizes, R and C".into());
            }
            println!("RESULT block_guest public_values={} equal_sizes_R_C=yes", hex(&committed));
        } else if !committed.is_empty() {
            return Err(format!("stage {stop} committed values"));
        }
    }
    Ok(())
}

/// `tensor block-tamper WEIGHTS REQUEST L LOG_T`: the tamper cases, natively and in the guest.
pub async fn tamper_cmd(weights: &str, request: &str, l: usize, log_t: u32) -> Result<(), String> {
    let bytes = read(weights)?;
    let m = model(&bytes)?;
    let (p, _, _) = prepared(&m, request, l, log_t)?;
    let rc = RCom::new::<b::Kind, Native>(&p.block.circuit, &p.wd);
    let honest = tamper::honest::<Native>(&p, &rc);
    let cases = tamper::cases::<Native>(&p, &rc, &honest);
    let base = Dims { log_t: 0, log_e: 0, ..p.block.dims };
    let client = client().await;
    let mut refused = 0;
    let quote = |x: &str| x.replace('"', "'");
    for (k, case) in cases.iter().enumerate() {
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let native = panic_message(|| {
            verify_block::<Native>(base, &case.r, &case.words, 0, Stage::Full);
        });
        std::panic::set_hook(hook);
        let run = execute_elf(&client, FULL_ELF, stdin(7, sizes(&base), &digest_bytes(&case.r), &case.bytes())).await;
        let panic = run.panic();
        let (file, message) = panic.as_ref().map(|p| (p.file.clone(), p.message.clone())).unwrap_or_default();
        let ok = run.exit_code() == 1
            && run.committed().is_empty()
            && message == case.expect
            && file == case.file
            && native.as_deref() == Some(case.expect);
        refused += ok as usize;
        println!(
            "RESULT block_tamper case={} name=\"{}\" refused={} exit={} public_values_bytes={} location=\"{}\" message=\"{}\" expected=\"{}\" native=\"{}\" gas={} witness=\"{}\" change=\"{}\"",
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
    println!("RESULT block_tamper made={} refused={refused}", cases.len());
    if refused != cases.len() {
        return Err(format!("{} of {} tamper cases not refused as expected", cases.len() - refused, cases.len()));
    }
    Ok(())
}
