//! Milestone M20 (roadmap item 14, docs/07-stage4-build-b.md, section 12): a whole request of the integer GPT-2
//! proved with build B's passes on an NVIDIA card (crates/tensor-card, `CardEngine`), the witness and the rest on
//! the CPU; and SP1's compressed proof of the whole request's verifier (crates/tensor-model-guest) made on the card
//! with SP1's CUDA prover and checked on another machine with SP1 6.10.0's verifier.
//!
//! The feature `card` builds the card's table (NVIDIA's compiler, a rented machine only); `card-host` the host's
//! table alone, whose passes are the same functions run on the host: a rehearsal of the commands on any machine,
//! slow at a full request's size. Each figure is printed on a line that starts `RESULT`.
//!
//! Milestone M22 (roadmap item 16): `card-prove` takes who lays a domain's inputs out, `host` as M20 ran it or
//! `card` (the default: the card reads them from the cells it holds, and counts the uses of the tables' rows for
//! the witness), and the word `profile`, with which every function of the table waits for the card and is timed
//! (`tensor_card::profile`): the run is then slower than one without, and its times say where the time goes, not
//! how long a proof takes.
//!
//! Milestone M32: the three commands take any model a description names, as `tensor model-prove` does (milestone
//! M30): the integer model by the weights file's magic, `R`'s values read from the mapped file above 2^30 bytes
//! (`R_VALUES` chooses otherwise), the saved `R` beside the file, the model's semantics in the claim, its
//! description from `DESCRIPTION`. GPT-2 124M's path is the one M27 ran.
//!
//! **No security claim.** `VERIFIED` means that SP1's verifier accepts the proof for the program it names and
//! that the public values are the claim, `C` and the SHA-256 of the model's description.
use std::time::Instant;

use sha2::{Digest as _, Sha256};
use sp1_sdk::{Elf, HashableKey as _, ProveRequest, Prover, ProverClient, ProvingKey as _, SP1ProofWithPublicValues};
use tensor_card::engine::{CardEngine, Lay};
use tensor_model::circuit::others;
use tensor_model::claim::Claim;
use tensor_model::verify::verify_described;
use tensor_model_prove::prover::{prove_with, Params, PHASES};
use tensor_model_prove::rotary as rot_w;
use tensor_model_prove::witness::{prepare_with, Prepared, RData, Statement};
use tensor_verify::verifier::Stage;

use crate::model::{c_of, checked_request, description, held_to, int_of, int_static, mb, piece_of, public_values, r_for, read, stdin, weights_of, Int, Request};
use crate::{client, digest_bytes, hex, peak_rss_bytes, words, Native, MODEL_ELF};

/// The table the passes run with: the card's with the feature `card`, the host's otherwise.
fn table() -> (&'static tensor_card::Table, &'static str) {
    #[cfg(feature = "card")]
    {
        (tensor_card::card(), "card")
    }
    #[cfg(not(feature = "card"))]
    {
        (tensor_card::host(), "host")
    }
}

/// `tensor card-prove WEIGHTS REQUEST PIECE PROOF CLAIM [host|card] [profile] [single]`: the witness (in memory), `R`, the
/// proof with the card's passes, the claim's bytes, and the verifier natively. `host` or `card` says who lays a
/// domain's inputs out (`tensor_card::engine::Lay`; `card` if not given); with `profile` every function of the
/// table waits for the card and is timed. Any model a description names (milestone M32): the weights file's magic
/// says its integer model.
pub fn prove_cmd(weights: &str, request_path: &str, piece: &str, out: &str, claim_out: &str, options: &[&str]) -> Result<(), String> {
    let piece = piece_of(piece)?;
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let (mut lay, mut timed, mut packed) = (Lay::Card, false, true);
    for o in options {
        match *o {
            "host" => lay = Lay::Host,
            "card" => lay = Lay::Card,
            "profile" => timed = true,
            "single" => packed = false,
            other => return Err(format!("card-prove: the option {other} is not host, card, profile or single")),
        }
    }
    let (t, which) = table();
    let t = if timed {
        tensor_card::profile::wait(true);
        tensor_card::profile::timed(t)
    } else {
        t
    };
    let card = tensor_card::info();
    let desc = description()?;
    let w = weights_of(weights)?;
    let q = checked_request(w.bytes, request_path)?;
    let int = int_static(&w)?;
    let start = Instant::now();
    let rd = int.r_data(&w, &desc)?;
    let r_values = start.elapsed().as_secs_f64();
    // The trees with SP1's permutation applied to several states in one call where the build's field has a packed
    // form (milestone M26); `single` as an option keeps them a state at a time, as M20 to M25 made them.
    let mut eng = if packed { CardEngine::with(t, lay).trees_with(crate::native_many) } else { CardEngine::with(t, lay) };
    // The card's first call sets up its context, which is neither the witness nor proving: made before the clock
    // starts.
    tensor_card::warm(t);
    tensor_card::profile::reset();
    tensor_card::engine::bufs_reset();
    let run = Run { weights, bytes: w.bytes, out, claim_out, piece, threads, which, lay, timed, packed, card, r_values };
    let start = Instant::now();
    match int {
        Int::Gpt2(m) => {
            let p = prepare_with(m, &rd, &q.prompt, &q.reply, None, &mut eng)?;
            prove_prepared(&run, &q, &desc, &rd, &p, start.elapsed().as_secs_f64(), &mut eng)
        }
        Int::Gemma3(m) => {
            let p = rot_w::prepare_with(m, &rd, &q.prompt, &q.reply, None, &mut eng)?;
            prove_prepared(&run, &q, &desc, &rd, &p, start.elapsed().as_secs_f64(), &mut eng)
        }
        Int::Llama3(m) => {
            let p = rot_w::prepare_llama_with(m, &rd, &q.prompt, &q.reply, None, &mut eng)?;
            prove_prepared(&run, &q, &desc, &rd, &p, start.elapsed().as_secs_f64(), &mut eng)
        }
    }
}

/// What [`prove_cmd`] was given and found before the witness.
struct Run<'a> {
    weights: &'a str,
    bytes: &'a [u8],
    out: &'a str,
    claim_out: &'a str,
    piece: u32,
    threads: usize,
    which: &'static str,
    lay: Lay,
    timed: bool,
    packed: bool,
    card: (String, u64),
    r_values: f64,
}

/// [`prove_cmd`] after the witness, of either template.
fn prove_prepared<M: Statement>(run: &Run, q: &Request, desc: &[u8], rd: &RData, p: &Prepared<M>, witness: f64, eng: &mut CardEngine) -> Result<(), String> {
    let (piece, threads, which, lay, timed, packed, r_values) = (run.piece, run.threads, run.which, run.lay, run.timed, run.packed, run.r_values);
    let circ = p.tm.circuit();
    let shapes = circ.shapes();
    let args = circ.args(&shapes, piece).ok_or_else(|| format!("a piece of 2^{piece} is below a lookup's leaves"))?;
    let cuts: usize = others(&args, circ.domains.len()).iter().map(|o| o.len()).sum();
    let start = Instant::now();
    let (rcom, r_from) = r_for(run.weights, run.bytes, rd)?;
    let commit_r_s = start.elapsed().as_secs_f64();
    let r = rcom.root();
    let start = Instant::now();
    let proof = prove_with::<Native, CardEngine>(p, rd, &rcom, &r, &Params::new(piece), eng);
    let proving = start.elapsed().as_secs_f64();
    let rss = peak_rss_bytes();
    let proof_bytes = proof.bytes();
    std::fs::write(run.out, &proof_bytes).map_err(|e| format!("{}: {e}", run.out))?;
    let claim = Claim::one(digest_bytes(&r), p.tm.semantics(), &q.prompt, &q.reply).encode();
    std::fs::write(run.claim_out, &claim).map_err(|e| format!("{}: {e}", run.claim_out))?;
    let (w, tail) = words(&proof_bytes);
    let start = Instant::now();
    let v = verify_described::<Native>(desc, &claim, &w, tail, Stage::Full).ok_or("the verifier returned no result")?;
    let native = start.elapsed().as_secs_f64();
    if v.claim != claim || v.c != proof.c || v.desc != rd.desc_hash {
        return Err("the verifier's claim, C or description is not the prover's".into());
    }
    let (pn, rn) = (q.prompt.len(), q.reply.len());
    let tt = pn + rn;
    for (name, d) in &p.times {
        println!("RESULT card_witness T={tt} piece={piece} part=\"{name}\" seconds={:.3}", d.as_secs_f64());
    }
    for (name, d) in &p.parts {
        println!("RESULT card_witness_part T={tt} piece={piece} part=\"{name}\" seconds={:.3}", d.as_secs_f64());
    }
    println!("RESULT card_trees T={tt} piece={piece} states_a_call={}", if packed { crate::native_width() } else { 0 });
    for (name, d) in &proof.times {
        println!("RESULT card_phase T={tt} piece={piece} phase=\"{name}\" seconds={:.3}", d.as_secs_f64());
    }
    for (name, d) in &proof.parts {
        println!("RESULT card_part T={tt} piece={piece} part=\"{name}\" seconds={:.3}", d.as_secs_f64());
    }
    for (name, d) in &eng.host {
        println!("RESULT card_host T={tt} piece={piece} part=\"{name}\" seconds={:.3}", d.as_secs_f64());
    }
    if timed {
        for (scope, func, calls, seconds) in tensor_card::profile::report() {
            println!("RESULT card_func T={tt} piece={piece} scope=\"{scope}\" func={func} calls={calls} seconds={seconds:.3}");
        }
    }
    let lay_word = if lay == Lay::Host { "host" } else { "card" };
    let phases: Vec<&str> = PHASES.to_vec();
    assert_eq!(proof.times.len(), phases.len(), "a time a phase");
    println!(
        "RESULT card_prove T={tt} P={pn} R={rn} piece={piece} table={which} lay={lay_word} profile={} recounted={} card=\"{}\" card_memory_MB={:.0} card_peak_MB={:.0} threads={threads} arguments={} cut_sumchecks={cuts} R_values_s={r_values:.3} witness_s={witness:.3} commit_R_s={commit_r_s:.3} proof_s={proving:.3} request_s={:.3} verify_native_s={native:.3} proof_bytes={} proof_sha256={} peak_rss_MB={:.1} R_from={r_from} description_sha256={} R_values={} bufs_peak_MB={:.0}",
        if timed { "yes" } else { "no" },
        eng.recounted,
        run.card.0,
        mb(run.card.1),
        mb(tensor_card::peak()),
        args.len(),
        witness + proving,
        proof_bytes.len(),
        hex(&Sha256::digest(&proof_bytes)),
        mb(rss),
        hex(&rd.desc_hash),
        if rd.from_the_file() { "file" } else { "memory" },
        mb(tensor_card::engine::bufs_peak()),
    );
    println!(
        "RESULT card_claim T={tt} piece={piece} accepted=yes reply_equal_request=yes reply_tokens={rn} outputs_equal_{}=yes R={} C={} claim_bytes={} claim_sha256={}",
        held_to(p.tm.semantics()),
        hex(&digest_bytes(&r)),
        hex(&digest_bytes(&proof.c)),
        claim.len(),
        hex(&Sha256::digest(&claim))
    );
    Ok(())
}

/// `tensor card-sp1-prove WEIGHTS CLAIM PROOF OUT [cuda|cpu]`: SP1's compressed proof of the whole request's
/// verifier on its proof, with SP1's CUDA prover (the feature `cuda`, a card) or its CPU prover; the proof file is
/// SP1's own encoding (`SP1ProofWithPublicValues::save`).
pub async fn sp1_prove(weights: &str, claim_path: &str, path: &str, out: &str, backend: &str) -> Result<(), String> {
    let desc = description()?;
    described_file(weights, &desc)?;
    let claim = read(claim_path)?;
    let proof = read(path)?;
    let input = stdin(7, &desc, &claim, &proof);
    let start = Instant::now();
    let (proved, setup_s, prove_s) = match backend {
        #[cfg(feature = "cuda")]
        "cuda" => {
            let client = ProverClient::builder().cuda().build().await;
            let built = start.elapsed().as_secs_f64();
            let (p, a, b) = prove_on(&client, MODEL_ELF, input).await?;
            println!("RESULT card_sp1_client backend=cuda client_s={built:.3}");
            (p, a, b)
        }
        "cpu" => {
            let client = ProverClient::builder().cpu().build().await;
            let built = start.elapsed().as_secs_f64();
            let (p, a, b) = prove_on(&client, MODEL_ELF, input).await?;
            println!("RESULT card_sp1_client backend=cpu client_s={built:.3}");
            (p, a, b)
        }
        other => return Err(format!("the prover {other}: this build has cpu{}", if cfg!(feature = "cuda") { " and cuda" } else { "" })),
    };
    proved.save(out).map_err(|e| format!("{out}: {e}"))?;
    let file = read(out)?;
    let want = public_values(&claim, &c_of(&proof)?, &desc);
    let equal = proved.public_values.to_vec() == want;
    println!(
        "RESULT card_sp1_prove backend={backend} kind=compressed setup_s={setup_s:.3} prove_s={prove_s:.3} proof_bytes={} proof_sha256={} public_values_bytes={} public_values_equal_claim_C_description={}",
        file.len(),
        hex(&Sha256::digest(&file)),
        want.len(),
        if equal { "yes" } else { "no" }
    );
    if !equal {
        return Err("the public values are not the claim, C and the description's SHA-256".into());
    }
    Ok(())
}

/// The description `desc` is of the weights file's model (milestone M32: any of the three; the file is mapped,
/// never read whole).
fn described_file(weights: &str, desc: &[u8]) -> Result<(), String> {
    let w = weights_of(weights)?;
    int_of(w.bytes)?.sizes_of(desc).map(|_| ())
}

async fn prove_on<P: Prover>(client: &P, elf: Elf, input: sp1_sdk::SP1Stdin) -> Result<(SP1ProofWithPublicValues, f64, f64), String> {
    let start = Instant::now();
    let pk = client.setup(elf).await.map_err(|e| format!("setting up the key: {e}"))?;
    let setup = start.elapsed().as_secs_f64();
    let start = Instant::now();
    let proof = client.prove(&pk, input).compressed().await.map_err(|e| format!("proving: {e}"))?;
    let prove = start.elapsed().as_secs_f64();
    Ok((proof, setup, prove))
}

/// `tensor card-sp1-verify WEIGHTS CLAIM PROOF SP1PROOF`: SP1 6.10.0's verifier on SP1's compressed proof, against
/// the verifying key of this build's guest program, and its public values against the claim, `C` and the SHA-256
/// of the model's description.
pub async fn sp1_verify(weights: &str, claim_path: &str, path: &str, sp1_path: &str) -> Result<(), String> {
    let desc = description()?;
    described_file(weights, &desc)?;
    let claim = read(claim_path)?;
    let proof = read(path)?;
    let file = read(sp1_path)?;
    let proved = SP1ProofWithPublicValues::load(sp1_path).map_err(|e| format!("{sp1_path}: {e}"))?;
    let kind = match &proved.proof {
        sp1_sdk::SP1Proof::Compressed(_) => "compressed",
        _ => return Err("not a compressed proof".into()),
    };
    let client = client().await;
    let pk = client.setup(MODEL_ELF).await.map_err(|e| format!("setting up the key: {e}"))?;
    let start = Instant::now();
    let verdict = client.verify(&proved, pk.verifying_key(), None).map_err(|e| e.to_string());
    let verify_s = start.elapsed().as_secs_f64();
    let want = public_values(&claim, &c_of(&proof)?, &desc);
    let equal = proved.public_values.to_vec() == want;
    println!(
        "RESULT card_sp1_verify kind={kind} sp1_version={} vkey={} proof_bytes={} proof_sha256={} verify_s={verify_s:.3} verdict={} public_values_equal_claim_C_description={}",
        proved.sp1_version,
        pk.verifying_key().bytes32(),
        file.len(),
        hex(&Sha256::digest(&file)),
        if verdict.is_ok() { "VERIFIED" } else { "REFUSED" },
        if equal { "yes" } else { "no" }
    );
    verdict?;
    if !equal {
        return Err("the public values are not the claim, C and the description's SHA-256".into());
    }
    Ok(())
}
