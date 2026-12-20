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
//! Milestone M36: `CARD_TREES=card` in the environment makes the Merkle trees with the table's functions, SP1's
//! permutation among them, its constants read from SP1's crate when the command runs (`crate::sp1_perm`), in pieces
//! of 2^`CARD_TREES_PIECE` leaves (`tensor_card::trees::PIECE` if not given); `CARD_TREES=cpu`, the default, keeps
//! them on the CPU as M26 made them. The proof is the same bytes either way. [`trees_cmd`] holds the permutation and
//! a tree of the table's to the CPU's, and times both. `CARD_WITNESS=card` makes GPT-2's witness with the table's
//! functions, a block at a time (`tensor_card::witness`), and since milestone M39 Llama 3's (`tensor_card::lwitness`,
//! its products by int8 products); `cpu`, the default, keeps it on the CPU, where Gemma 3's stays in either case. A
//! witness the table's functions refuse is made again by the CPU, and the line `card_witness_by` says so.
//!
//! Milestone M38: `CARD_MEMORY=all` holds every value at its class by form (`tensor_card::engine::Memory`), and
//! `CARD_MEMORY=N` the same with N of the model's blocks in the card's memory at once, each other block made again by
//! the card where a pass reads it (GPT-2's template and, since milestone M39, Llama 3's form, with `CARD_WITNESS=card`,
//! N below the model's blocks); `off`, the default, keeps milestone M36's engine. The proof is the same bytes in
//! every setting. The line `card_memory` gives the setting and each block's makings.
//!
//! Milestone M40: `CARD_SP1=after` has `card-session` make every request's tensor proof first and SP1's proofs after
//! them, the card given back between (the pool of the passes' buffers trimmed, the table's own buffers freed), so that
//! SP1's GPU server never sits beside the engine's memory; `beside`, the default, keeps milestone M35's order. A
//! session hashes the weights file once. The tensor proofs and claims are the same bytes in either order, and so are
//! SP1's public values. The line `card_session_before_sp1` gives the card's memory just before SP1's client starts,
//! and `card_session_setup` the order.
//!
//! Milestone M43: under the memory by form (`CARD_MEMORY=all` or N) a session makes `R`'s copy and side table once,
//! at its first request's first use of `R`, and hands them from each request's engine to the next
//! (`tensor_card::engine::RHeld`); under `after` they are given back with the card before SP1's client starts. The
//! line `card_r_copy` says whether a request made the copy or was given it, and how many copies its engine made; the
//! lines `card_session_request` and `card_session` are M40's. `CARD_SP1=overlap` has SP1's proof of request k made while the card makes request k + 1's tensor
//! proof, one SP1 proof at a time, SP1's client and key first as under `beside`. The prover `mock` (`card-session`
//! only) runs the guest in SP1's executor and checks its public values, and writes no SP1 file: a mock proof is no
//! proof, and the tests use it to hold the orders' tensor proofs, claims and public values to each other quickly. The
//! tensor proofs and claims are the same bytes in every order and setting, and so are SP1's public values.
//!
//! **No security claim.** `VERIFIED` means that SP1's verifier accepts the proof for the program it names and
//! that the public values are the claim, `C` and the SHA-256 of the model's description.
use std::time::Instant;

use sha2::{Digest as _, Sha256};
use sp1_sdk::{HashableKey as _, ProveRequest, Prover, ProverClient, ProvingKey as _, SP1ProofWithPublicValues};
use tensor_card::engine::{CardEngine, Lay, Memory, RHeld};
use tensor_model::circuit::others;
use tensor_model::claim::Claim;
use tensor_model::verify::verify_described;
use tensor_model_prove::commit::Com;
use tensor_model_prove::prover::{prove_with, Params, PHASES};
use tensor_model_prove::rotary as rot_w;
use tensor_model_prove::witness::{prepare_with, Prepared, RData, Statement};
use tensor_verify::verifier::Stage;

use crate::model::{
    c_of, checked_request, checked_request_hashed, description, held_to, int_of, int_static, mb, piece_of, public_values, r_for, r_for_hashed, read, stdin, weights_of, Int, Request,
};
use crate::memory::{sp1_of, Sp1};
use crate::{client, digest_bytes, hex, peak_rss_bytes, words, Native, MODEL_ELF};

/// The table the passes run with: the card's with the feature `card`, the host's otherwise.
pub(crate) fn table() -> (&'static tensor_card::Table, &'static str) {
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
    let (trees, blocks, memory) = (trees_of()?, blocks_of()?, memory_of()?);
    if blocks && lay == Lay::Host {
        return Err("card-prove: CARD_WITNESS=card needs the layout card".into());
    }
    if memory != Memory::Off && lay == Lay::Host {
        return Err("card-prove: CARD_MEMORY needs the layout card".into());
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
    memory_fits(memory, blocks, int)?;
    let start = Instant::now();
    let rd = int.r_data(&w, &desc)?;
    let r_values = start.elapsed().as_secs_f64();
    // The card's first call sets up its context, which is neither the witness nor proving: made before the clock
    // starts.
    tensor_card::warm(t);
    let mut eng = engine(t, lay, packed, trees, blocks, memory);
    tensor_card::profile::reset();
    tensor_card::engine::bufs_reset();
    let run = Run { weights, bytes: w.bytes, out, claim_out, piece, threads, which, lay, timed, packed, trees, card, r_values };
    // `R`'s commitment is read or made after the witness, as M20 to M34 timed it.
    let mut r = None;
    prove_request(&run, int, &q, &desc, &rd, &mut r, &mut eng).map(|_| ())
}

/// The engine of the card's passes. The trees with SP1's permutation applied to several states in one call where
/// the build's field has a packed form (milestone M26); `packed` false keeps them a state at a time, as M20 to M25
/// made them; `trees` has the table make them, in pieces of that many leaves as a power of two, and `blocks` GPT-2's
/// witness too (milestone M36); `memory` holds the request's values as milestone M38 does.
fn engine(t: &'static tensor_card::Table, lay: Lay, packed: bool, trees: Option<u32>, blocks: bool, memory: Memory) -> CardEngine {
    let eng = if packed { CardEngine::with(t, lay).trees_with(crate::native_many) } else { CardEngine::with(t, lay) };
    let eng = if blocks { eng.witness_on_table() } else { eng };
    let eng = if memory != Memory::Off { eng.memory(memory) } else { eng };
    match trees {
        Some(piece) => eng.trees_on_table(crate::sp1_perm(), crate::native_many, piece),
        None => eng,
    }
}

/// Who makes the Merkle trees (milestone M36): `CARD_TREES=card` the table's functions, in pieces of
/// 2^`CARD_TREES_PIECE` leaves; `cpu` or nothing the CPU (`None`).
fn trees_of() -> Result<Option<u32>, String> {
    match std::env::var("CARD_TREES").as_deref() {
        Err(_) | Ok("cpu") => Ok(None),
        Ok("card") => match std::env::var("CARD_TREES_PIECE") {
            Err(_) => Ok(Some(tensor_card::trees::PIECE)),
            Ok(v) => match v.parse::<u32>() {
                Ok(k) if k <= 30 => Ok(Some(k)),
                _ => Err(format!("CARD_TREES_PIECE={v}: a power of two from 0 to 30")),
            },
        },
        Ok(v) => Err(format!("CARD_TREES={v}: card or cpu")),
    }
}

/// Whether the table makes the witness, GPT-2's (milestone M36) or Llama 3's form's (M39): `CARD_WITNESS=card`; `cpu`
/// or nothing, the CPU.
fn blocks_of() -> Result<bool, String> {
    match std::env::var("CARD_WITNESS").as_deref() {
        Err(_) | Ok("cpu") => Ok(false),
        Ok("card") => Ok(true),
        Ok(v) => Err(format!("CARD_WITNESS={v}: card or cpu")),
    }
}

/// How the engine holds a request's values (milestone M38): `CARD_MEMORY=all` every value at its class by form,
/// every block held; `CARD_MEMORY=N` (a whole number from 1) N blocks held at once; `off` or nothing, milestone M36's
/// engine.
fn memory_of() -> Result<Memory, String> {
    match std::env::var("CARD_MEMORY").as_deref() {
        Err(_) | Ok("off") => Ok(Memory::Off),
        Ok("all") => Ok(Memory::All),
        Ok(v) => match v.parse::<usize>() {
            Ok(n) if n >= 1 && v == n.to_string() => Ok(Memory::Blocks(n)),
            _ => Err(format!("CARD_MEMORY={v}: off, all or a number of blocks from 1")),
        },
    }
}

/// The setting N makes blocks again with the card's maker: GPT-2's template or, since milestone M39, Llama 3's form, its
/// witness made by the card (`CARD_WITNESS=card`), and fewer blocks than the model has (`all` holds them all).
fn memory_fits(memory: Memory, blocks: bool, int: &Int) -> Result<(), String> {
    let Memory::Blocks(n) = memory else { return Ok(()) };
    let layers = match int {
        Int::Gpt2(m) => m.w.cfg.n_layer,
        Int::Llama3(m) => m.w.cfg.n_layer,
        Int::Gemma3(_) => {
            return Err(format!("CARD_MEMORY={n}: GPT-2's template and Llama 3's form only (the card makes no block of Gemma 3's form again); all holds every block"))
        }
    };
    if !blocks {
        return Err(format!("CARD_MEMORY={n} needs CARD_WITNESS=card: the card makes the blocks again"));
    }
    if n >= layers {
        return Err(format!("CARD_MEMORY={n}: below the model's {layers} blocks; all holds every block"));
    }
    Ok(())
}

/// Seconds since 1970 (UTC) by this machine's clock: the clock of the samples a rented run takes of the card.
fn unix_now() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
}

/// The setting's word: off, all or N.
fn memory_word(m: Memory) -> String {
    match m {
        Memory::Off => "off".into(),
        Memory::All => "all".into(),
        Memory::Blocks(n) => n.to_string(),
    }
}

/// `tensor card-trees STATES LEAVES`: SP1's permutation of the table's against this machine's CPU's on 2^STATES
/// states, all 16 elements of each, then the tree over 2^LEAVES rows' states made by the CPU (`native_many`) and by
/// the table in pieces, digest for digest, each timed; and every state the CPU's tree took, permuted by the table.
/// An error at the first difference (milestone M36).
pub fn trees_cmd(states_log: &str, leaves_log: &str) -> Result<(), String> {
    use tensor_card::trees::{differs, host_tree, states, PIECE};
    let log = |s: &str| s.parse::<u32>().ok().filter(|k| (1..=26).contains(k)).ok_or_else(|| format!("{s}: a power of two from 1 to 26"));
    let (n, k) = (log(states_log)?, log(leaves_log)?);
    let piece = trees_of()?.unwrap_or(PIECE);
    let (t, which) = table();
    let perm = crate::sp1_perm();
    tensor_card::warm(t);
    const RUN: u64 = 1 << 20;
    let total = 1u64 << n;
    for from in (0..total).step_by(RUN as usize) {
        if let Some(i) = differs(t, &perm, crate::native_many, &states(from, RUN.min(total) as usize)) {
            return Err(format!("the {which}'s permutation is not SP1's on state {}", from + i as u64));
        }
    }
    println!("RESULT card_perm table={which} states={total} equal=yes");
    // The rows' states may be any words: made from the same counter.
    let rows: Vec<[u32; 8]> = states(total, 1 << k).iter().map(|s| core::array::from_fn(|i| s[i].wrapping_mul(0x9E37_79B1) ^ s[8 + i])).collect();
    let flat: Vec<u64> = rows.iter().flat_map(|r| [0, 2, 4, 6].map(|i| r[i] as u64 | (r[i + 1] as u64) << 32)).collect();
    let held = tensor_card::engine::Buf::of(t, &flat);
    let start = Instant::now();
    let want = tensor_model_prove::commit::tree_of_states_many(crate::native_many, rows);
    let cpu_s = start.elapsed().as_secs_f64();
    tensor_card::sync();
    let start = Instant::now();
    // SAFETY: a state of 8 words a leaf, the range inside them; `out` holds the leaves asked for.
    let got = host_tree(t, &perm, k, piece, |from, n, out| unsafe { (t.tree_rows)(&perm, (held.w() as *const u32).add(8 * from as usize), n, out) });
    let table_s = start.elapsed().as_secs_f64();
    if got.levels != want.levels {
        return Err(format!("the {which}'s tree of 2^{k} leaves is not the CPU's"));
    }
    let mut nodes = 0u64;
    for (l, level) in want.levels.iter().enumerate().filter(|(_, v)| v.len() > 1) {
        for run in level.chunks(2 * RUN as usize) {
            let st: Vec<[u32; 16]> = run.chunks_exact(2).map(|c| core::array::from_fn(|i| c[i / 8][i % 8])).collect();
            if let Some(i) = differs(t, &perm, crate::native_many, &st) {
                return Err(format!("the {which}'s permutation is not SP1's on a node's state above level {l} ({i} of its run)"));
            }
            nodes += st.len() as u64;
        }
    }
    println!(
        "RESULT card_tree table={which} leaves={} piece={piece} equal=yes cpu_s={cpu_s:.3} table_s={table_s:.3} states_a_call={} node_states={nodes} node_states_equal=yes",
        1u64 << k,
        crate::native_width()
    );
    Ok(())
}

/// `R`'s commitment and where it came from (`saved` beside the weights file, or `made` in memory).
struct RCom {
    com: Com,
    from: &'static str,
}

/// What a proved request leaves besides its files: the tensor proof's bytes and the claim's.
struct Made {
    proof: Vec<u8>,
    claim: Vec<u8>,
}

/// One request: its witness with the card's passes, then [`prove_prepared`]. `r` is `R`'s commitment if it is
/// already held; else it is read or made after the witness and kept there.
fn prove_request(
    run: &Run,
    int: &'static Int<'static>,
    q: &Request,
    desc: &[u8],
    rd: &RData,
    r: &mut Option<RCom>,
    eng: &mut CardEngine,
) -> Result<Made, String> {
    let start = Instant::now();
    match int {
        Int::Gpt2(m) => {
            let p = prepare_with(m, rd, &q.prompt, &q.reply, None, eng)?;
            prove_prepared(run, q, desc, rd, &p, start.elapsed().as_secs_f64(), r, eng)
        }
        Int::Gemma3(m) => {
            let p = rot_w::prepare_with(m, rd, &q.prompt, &q.reply, None, eng)?;
            prove_prepared(run, q, desc, rd, &p, start.elapsed().as_secs_f64(), r, eng)
        }
        Int::Llama3(m) => {
            let p = rot_w::prepare_llama_with(m, rd, &q.prompt, &q.reply, None, eng)?;
            prove_prepared(run, q, desc, rd, &p, start.elapsed().as_secs_f64(), r, eng)
        }
    }
}

/// Writes `bytes` to `path` under a temporary name in the same folder, then renames it: a reader never sees a part.
fn write_whole(path: &str, bytes: &[u8]) -> Result<(), String> {
    let tmp = format!("{path}.tmp");
    std::fs::write(&tmp, bytes).map_err(|e| format!("{tmp}: {e}"))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("{path}: {e}"))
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
    trees: Option<u32>,
    card: (String, u64),
    r_values: f64,
}

/// [`prove_cmd`] after the witness, of either template.
#[allow(clippy::too_many_arguments)]
fn prove_prepared<M: Statement>(
    run: &Run,
    q: &Request,
    desc: &[u8],
    rd: &RData,
    p: &Prepared<M>,
    witness: f64,
    held: &mut Option<RCom>,
    eng: &mut CardEngine,
) -> Result<Made, String> {
    let (piece, threads, which, lay, timed, packed, r_values) = (run.piece, run.threads, run.which, run.lay, run.timed, run.packed, run.r_values);
    let circ = p.tm.circuit();
    let shapes = circ.shapes();
    let args = circ.args(&shapes, piece).ok_or_else(|| format!("a piece of 2^{piece} is below a lookup's leaves"))?;
    let cuts: usize = others(&args, circ.domains.len()).iter().map(|o| o.len()).sum();
    let start = Instant::now();
    if held.is_none() {
        let (com, from) = r_for(run.weights, run.bytes, rd)?;
        *held = Some(RCom { com, from });
    }
    let commit_r_s = start.elapsed().as_secs_f64();
    let RCom { com: rcom, from: r_from } = held.as_ref().expect("R's commitment is held");
    let r = rcom.root();
    let start = Instant::now();
    let proof = prove_with::<Native, CardEngine>(p, rd, rcom, &r, &Params::new(piece), eng);
    let proving = start.elapsed().as_secs_f64();
    let rss = peak_rss_bytes();
    let proof_bytes = proof.bytes();
    write_whole(run.out, &proof_bytes)?;
    let claim = Claim::one(digest_bytes(&r), p.tm.semantics(), &q.prompt, &q.reply).encode();
    write_whole(run.claim_out, &claim)?;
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
    println!(
        "RESULT card_witness_by T={tt} piece={piece} made_by={} refused={}",
        if eng.made_witness() { "table" } else { "cpu" },
        eng.refused.as_ref().map_or("no".to_string(), |why| format!("\"{why}\""))
    );
    for (name, d) in &p.parts {
        println!("RESULT card_witness_part T={tt} piece={piece} part=\"{name}\" seconds={:.3}", d.as_secs_f64());
    }
    println!(
        "RESULT card_trees T={tt} piece={piece} states_a_call={} made_by={} leaves_a_piece={}",
        if packed { crate::native_width() } else { 0 },
        if run.trees.is_some() { "table" } else { "cpu" },
        run.trees.map_or(0, |k| 1u64 << k)
    );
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
    let made = eng.makings();
    println!(
        "RESULT card_memory T={tt} piece={piece} setting={} makings={} made_again={} made_again_counting={} by_scope={}",
        memory_word(eng.memory_of()),
        made.blocks.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(","),
        made.blocks.iter().map(|n| n.saturating_sub(1)).sum::<usize>(),
        made.counting,
        tensor_card::profile::SCOPES.iter().zip(&made.by_scope).map(|(s, n)| format!("{}:{n}", s.replace(' ', "_"))).collect::<Vec<_>>().join(","),
    );
    for (scope, bytes) in tensor_card::engine::bufs_by_scope() {
        println!("RESULT card_bufs T={tt} piece={piece} scope=\"{scope}\" peak_MB={:.0}", mb(bytes));
    }
    // Milestone M43: R's copy made by this request or given by the one before it in a session.
    let (copy, int8, side) = eng.r_held().unwrap_or((0, 0, 0));
    let laps = eng.r_laps().unwrap_or([0.0; 3]);
    println!(
        "RESULT card_r_copy T={tt} piece={piece} setting={} copy={} copies_made={} copy_MB={:.0} int8_entries={int8} side_entries={side} packed_s={:.3} sent_s={:.3} side_s={:.3}",
        memory_word(eng.memory_of()),
        if eng.r_made() > 0 { "made" } else if copy > 0 { "given" } else { "none" },
        eng.r_made(),
        mb(copy),
        laps[0],
        laps[1],
        laps[2],
    );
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
        "RESULT card_claim T={tt} piece={piece} accepted=yes reply_equal_request=yes reply_tokens={rn} outputs_equal_{}={} R={} C={} claim_bytes={} claim_sha256={}",
        held_to(p.tm.semantics()),
        // The CPU's witness compares its outputs with the integer model's own forward pass; the table's does not run it.
        if eng.made_witness() { "not_compared" } else { "yes" },
        hex(&digest_bytes(&r)),
        hex(&digest_bytes(&proof.c)),
        claim.len(),
        hex(&Sha256::digest(&claim))
    );
    Ok(Made { proof: proof_bytes, claim })
}

/// `tensor card-sp1-prove WEIGHTS CLAIM PROOF OUT [cuda|cpu]`: SP1's compressed proof of the whole request's
/// verifier on its proof, with SP1's CUDA prover (the feature `cuda`, a card) or its CPU prover; the proof file is
/// SP1's own encoding (`SP1ProofWithPublicValues::save`).
pub async fn sp1_prove(weights: &str, claim_path: &str, path: &str, out: &str, backend: &str) -> Result<(), String> {
    let desc = description()?;
    described_file(weights, &desc)?;
    let claim = read(claim_path)?;
    let proof = read(path)?;
    let start = Instant::now();
    match backend {
        #[cfg(feature = "cuda")]
        "cuda" => {
            let client = ProverClient::builder().cuda().build().await;
            let built = start.elapsed().as_secs_f64();
            let (pk, setup_s) = setup_on(&client).await?;
            println!("RESULT card_sp1_client backend=cuda client_s={built:.3}");
            sp1_one(&client, &pk, backend, setup_s, &desc, &claim, &proof, out).await
        }
        "cpu" => {
            let client = ProverClient::builder().cpu().build().await;
            let built = start.elapsed().as_secs_f64();
            let (pk, setup_s) = setup_on(&client).await?;
            println!("RESULT card_sp1_client backend=cpu client_s={built:.3}");
            sp1_one(&client, &pk, backend, setup_s, &desc, &claim, &proof, out).await
        }
        other => Err(no_backend(other)),
    }
}

fn no_backend(other: &str) -> String {
    format!("the prover {other}: this build has cpu{}", if cfg!(feature = "cuda") { " and cuda" } else { "" })
}

/// The description `desc` is of the weights file's model (milestone M32: any of the three; the file is mapped,
/// never read whole).
fn described_file(weights: &str, desc: &[u8]) -> Result<(), String> {
    let w = weights_of(weights)?;
    int_of(w.bytes)?.sizes_of(desc).map(|_| ())
}

/// SP1's proving key of the whole request's guest, and the seconds its set-up took.
async fn setup_on<P: Prover>(client: &P) -> Result<(P::ProvingKey, f64), String> {
    let start = Instant::now();
    let pk = client.setup(MODEL_ELF).await.map_err(|e| format!("setting up the key: {e}"))?;
    Ok((pk, start.elapsed().as_secs_f64()))
}

/// SP1's compressed proof of the guest's run on one tensor proof and its claim, saved to `out` under a temporary
/// name and then renamed, and its line `card_sp1_prove`; an error if its public values are not the claim, `C` and
/// the description's SHA-256. `setup_s` is the key's set-up as this call's line reports it.
#[allow(clippy::too_many_arguments)]
async fn sp1_one<P: Prover>(
    client: &P,
    pk: &P::ProvingKey,
    backend: &str,
    setup_s: f64,
    desc: &[u8],
    claim: &[u8],
    proof: &[u8],
    out: &str,
) -> Result<(), String> {
    let input = stdin(7, desc, claim, proof);
    let start = Instant::now();
    let proved = client.prove(pk, input).compressed().await.map_err(|e| format!("proving: {e}"))?;
    let prove_s = start.elapsed().as_secs_f64();
    // Milestone M43: the prover `mock` (a session's tests) ran the guest in SP1's executor; its proof is no proof, and
    // no file is written.
    let mock = backend == "mock";
    let (kind, bytes, sha) = if mock {
        ("mock", 0, "none".to_string())
    } else {
        let tmp = format!("{out}.tmp");
        proved.save(&tmp).map_err(|e| format!("{tmp}: {e}"))?;
        std::fs::rename(&tmp, out).map_err(|e| format!("{out}: {e}"))?;
        let file = read(out)?;
        ("compressed", file.len(), hex(&Sha256::digest(&file)))
    };
    let want = public_values(claim, &c_of(proof)?, desc);
    let equal = proved.public_values.to_vec() == want;
    // Milestone M40: the public values' SHA-256 too, so that a session's two orders can be held to each other.
    println!(
        "RESULT card_sp1_prove backend={backend} kind={kind} setup_s={setup_s:.3} prove_s={prove_s:.3} proof_bytes={bytes} proof_sha256={sha} public_values_bytes={} public_values_equal_claim_C_description={} public_values_sha256={}",
        want.len(),
        if equal { "yes" } else { "no" },
        hex(&Sha256::digest(proved.public_values.as_slice()))
    );
    if !equal {
        return Err("the public values are not the claim, C and the description's SHA-256".into());
    }
    Ok(())
}

/// `tensor card-session WEIGHTS PIECE OUTDIR cuda|cpu REQUEST...`: the requests of a session proved in one process.
/// Once: the description, the weights file and its SHA-256 (milestone M40: the requests' commitments and `R`'s saved
/// tree are checked against it, the file hashed once a session), `R`'s values and `R`'s commitment (the one
/// `tensor model-root` saved beside the file, else made), the card's context, SP1's client and the key's set-up. For
/// each request, numbered from 0: the tensor proof with the card's passes, as `card-prove` makes it (the same
/// function, the same bytes), and SP1's compressed proof, as `card-sp1-prove` makes it. The files are `OUTDIR/K.proof`,
/// `OUTDIR/K.claim` and `OUTDIR/K.sp1`, each written under a temporary name and renamed, as soon as it is made; the
/// line `card_session_request` for request K follows its three files. The lines of each request are those of
/// `card-prove` and `card-sp1-prove`; a request's `commit_R_s`, `R_values_s` and `setup_s` are 0 (done once, on the
/// line `card_session_setup`, whose `setup_s` is the session's set-up and nothing of its requests).
///
/// Milestone M40, `CARD_SP1` (the order of the session): `beside` or nothing, SP1's client (which starts SP1's GPU
/// server) and the key first, then each request's tensor proof and SP1's proof in turn, as milestone M35 ran it;
/// `after`, every request's tensor proof first, each kept in this process's memory, then the card given back (the
/// pool of the passes' buffers trimmed to nothing and the table's own buffers freed, `tensor_card::card_memory`) and
/// `R`'s values and tree dropped, and only then SP1's client, the key and the SP1 proofs, in order. Each tensor proof
/// and claim is the same bytes in either order, and so are SP1's public values. The line `card_session_before_sp1`
/// gives the card's memory just before SP1's client starts, in either order. A failed request stops the session with
/// an error; the files of the requests before it stay (under `after`, their tensor proofs and claims, and no SP1
/// proof). The prover and the order are refused before anything is read or written.
///
/// Milestone M43: `overlap`, SP1's client and the key first as under `beside`, then request k's SP1 proof on a thread
/// of its own while this thread makes request k + 1's tensor proof, one SP1 proof at a time and in order; SP1's GPU
/// server is its own process, and the two share the card by turns (no MPS). Request k's line follows its SP1 proof,
/// its `seconds` the time from the line before it (the set-up's end for the first), so that the set-up and the
/// requests' seconds make the session's. A failed tensor proof waits for the SP1 proof in flight and its line, then
/// stops the session; a failed SP1 proof stops it once the tensor proof beside it is made. Under the memory by form
/// the session holds `R`'s copy from its first request's first use of `R` to its last request (under `after`, to
/// the card's giving back). The prover `mock` runs the guest in SP1's executor and writes no SP1 file.
pub async fn session_cmd(weights: &str, piece: &str, outdir: &str, backend: &str, requests: &[&str]) -> Result<(), String> {
    let session = Instant::now();
    if requests.is_empty() {
        return Err("card-session: no request".into());
    }
    if backend != "mock" && !backend_of(backend) {
        return Err(no_backend(backend));
    }
    let sp1 = sp1_of()?;
    let piece = piece_of(piece)?;
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let (trees, blocks, memory) = (trees_of()?, blocks_of()?, memory_of()?);
    let (t, which) = table();
    let card = tensor_card::info();
    let start = Instant::now();
    let desc = description()?;
    let w = weights_of(weights)?;
    let int = int_static(&w)?;
    int.sizes_of(&desc)?;
    memory_fits(memory, blocks, int)?;
    let load_s = start.elapsed().as_secs_f64();
    let start = Instant::now();
    let sha: [u8; 32] = Sha256::digest(w.bytes).into();
    let hash_s = start.elapsed().as_secs_f64();
    let start = Instant::now();
    let rd = int.r_data(&w, &desc)?;
    let r_values_s = start.elapsed().as_secs_f64();
    let start = Instant::now();
    let (com, from) = r_for_hashed(weights, &sha, &rd)?;
    let commit_r_s = start.elapsed().as_secs_f64();
    tensor_card::warm(t);
    std::fs::create_dir_all(outdir).map_err(|e| format!("{outdir}: {e}"))?;
    let root = hex(&digest_bytes(&com.root()));
    let mut s = Session {
        weights,
        bytes: w.bytes,
        sha,
        int,
        desc,
        rd: Some(rd),
        r: Some(RCom { com, from }),
        r_from: from,
        root,
        piece,
        threads,
        which,
        trees,
        blocks,
        memory,
        card,
        outdir,
        requests,
        sp1,
        hash_s,
        r_copy: None,
        r_copies: 0,
    };
    let loaded = [("load_s", load_s), ("R_values_s", r_values_s), ("commit_R_s", commit_r_s)];
    // Milestone M40: with SP1's server after, every tensor proof first, kept here; the phase's seconds are no part of
    // the set-up's.
    let made = match sp1 {
        Sp1::Beside | Sp1::Overlap => None,
        Sp1::After => {
            let start = Instant::now();
            let tensors = tokio::task::block_in_place(|| (0..requests.len()).map(|k| tensor_one(&mut s, k, requests[k])).collect::<Result<Vec<_>, _>>())?;
            Some((tensors, start.elapsed().as_secs_f64()))
        }
    };
    before_sp1(&mut s);
    let start = Instant::now();
    match backend {
        #[cfg(feature = "cuda")]
        "cuda" => {
            let client = ProverClient::builder().cuda().build().await;
            session_on(&client, backend, start.elapsed().as_secs_f64(), loaded, s, session, made).await
        }
        "cpu" => {
            let client = ProverClient::builder().cpu().build().await;
            session_on(&client, backend, start.elapsed().as_secs_f64(), loaded, s, session, made).await
        }
        "mock" => {
            let client = ProverClient::builder().mock().build().await;
            session_on(&client, backend, start.elapsed().as_secs_f64(), loaded, s, session, made).await
        }
        other => Err(no_backend(other)),
    }
}

/// Whether this build has the prover `backend` (`card-sp1-prove`'s words).
fn backend_of(backend: &str) -> bool {
    backend == "cpu" || (cfg!(feature = "cuda") && backend == "cuda")
}

/// What [`session_cmd`] loads once.
struct Session<'a> {
    weights: &'a str,
    bytes: &'static [u8],
    /// The weights file's SHA-256, taken once a session (milestone M40).
    sha: [u8; 32],
    int: &'static Int<'static>,
    desc: Vec<u8>,
    /// `R`'s values and commitment, while tensor proofs are made: under `CARD_SP1=after` dropped before SP1's server
    /// starts, which reads neither.
    rd: Option<RData>,
    r: Option<RCom>,
    r_from: &'static str,
    root: String,
    piece: u32,
    threads: usize,
    which: &'static str,
    trees: Option<u32>,
    blocks: bool,
    memory: Memory,
    card: (String, u64),
    outdir: &'a str,
    requests: &'a [&'a str],
    sp1: Sp1,
    hash_s: f64,
    /// Milestone M43: `R`'s copy and side table kept from one request's engine to the next, under the memory by form,
    /// and the copies the session's engines made.
    r_copy: Option<RHeld>,
    r_copies: usize,
}

/// A request's tensor proof in a session: what [`prove_request`] made, its files, and when; under `CARD_SP1=after` kept
/// until SP1's proof of it.
struct Tensor {
    made: Made,
    out: String,
    claim_out: String,
    sp1_out: String,
    started: Instant,
    seconds: f64,
    from_unix: f64,
    to_unix: f64,
}

/// Request `k` of a session, the file `path`: its tensor proof with the card's passes, as `card-prove` makes it (the
/// same function, the same bytes), its proof and claim written. Its engine is dropped when it returns, its buffers
/// back in the pool; since milestone M43 it is given `R`'s copy the request before kept, and keeps its own for the
/// next.
fn tensor_one(s: &mut Session, k: usize, path: &str) -> Result<Tensor, String> {
    let started = Instant::now();
    let from_unix = unix_now();
    let (out, claim_out, sp1_out) = (format!("{}/{k}.proof", s.outdir), format!("{}/{k}.claim", s.outdir), format!("{}/{k}.sp1", s.outdir));
    let made = (|| -> Result<Made, String> {
        let q = checked_request_hashed(s.bytes, &s.sha, path)?;
        let mut eng = engine(table().0, Lay::Card, true, s.trees, s.blocks, s.memory).keep_r().give_r(s.r_copy.take());
        tensor_card::profile::reset();
        tensor_card::engine::bufs_reset();
        let run = Run {
            weights: s.weights,
            bytes: s.bytes,
            out: &out,
            claim_out: &claim_out,
            piece: s.piece,
            threads: s.threads,
            which: s.which,
            lay: Lay::Card,
            timed: false,
            packed: true,
            trees: s.trees,
            card: s.card.clone(),
            r_values: 0.0,
        };
        let rd = s.rd.as_ref().ok_or("R's values were dropped before this request")?;
        let made = prove_request(&run, s.int, &q, &s.desc, rd, &mut s.r, &mut eng);
        s.r_copies += eng.r_made();
        s.r_copy = eng.take_r();
        made
    })()
    .map_err(|e| format!("request {k} ({path}): {e}"))?;
    let seconds = started.elapsed().as_secs_f64();
    Ok(Tensor { made, out, claim_out, sp1_out, started, seconds, from_unix, to_unix: unix_now() })
}

/// Just before SP1's client starts (milestone M40): under `CARD_SP1=after` the card given back and `R`'s values and
/// tree dropped; in either order, the line `card_session_before_sp1` with the card's memory then (the pool's reserved
/// memory before and after, the table's own buffers freed, the card's use, free and whole memory, every process's, in
/// MB), its seconds and the machine's clock (seconds since 1970, UTC: the clock of a rented run's samples).
fn before_sp1(s: &mut Session) {
    let start = Instant::now();
    let give = s.sp1 == Sp1::After;
    // Milestone M43: R's copy goes back to the pool before the pool is trimmed.
    let r_copy = if give { s.r_copy.take().map_or(0, |r| r.bytes()) } else { 0 };
    let m = tensor_card::card_memory(give);
    if give {
        s.rd = None;
        s.r = None;
    }
    let seconds = start.elapsed().as_secs_f64();
    println!(
        "RESULT card_session_before_sp1 sp1={} table={} given_back={} r_copy_freed_MB={:.0} pool_before_MB={:.0} pool_after_MB={:.0} pool_given_back_MB={:.0} own_freed_MB={:.0} card_used_MB={:.0} card_free_MB={:.0} card_total_MB={:.0} seconds={seconds:.3} unix={:.3}",
        s.sp1.word(),
        s.which,
        if give { "yes" } else { "no" },
        mb(r_copy),
        mb(m.pool_before),
        mb(m.pool_after),
        mb(m.pool_before.saturating_sub(m.pool_after)),
        mb(m.own_freed),
        mb(m.total.saturating_sub(m.free)),
        mb(m.free),
        mb(m.total),
        unix_now(),
    );
}

/// [`session_cmd`] once SP1's client is built; `made`, under `CARD_SP1=after`, the session's tensor proofs and the
/// seconds they took.
async fn session_on<P: Prover>(
    client: &P,
    backend: &str,
    client_s: f64,
    loaded: [(&str, f64); 3],
    mut s: Session<'_>,
    session: Instant,
    made: Option<(Vec<Tensor>, f64)>,
) -> Result<(), String> {
    let (pk, sp1_setup_s) = setup_on(client).await?;
    println!("RESULT card_sp1_client backend={backend} client_s={client_s:.3}");
    let (made, tensor_phase_s) = match made {
        Some((m, secs)) => (Some(m.into_iter()), secs),
        None => (None, 0.0),
    };
    let mut made = made;
    let setup_s = session.elapsed().as_secs_f64() - tensor_phase_s;
    println!(
        "RESULT card_session_setup backend={backend} requests={} piece={} table={} states_a_call={} {} client_s={client_s:.3} sp1_setup_s={sp1_setup_s:.3} setup_s={setup_s:.3} R_from={} R={} card_memory={} sp1={} hash_s={:.3}",
        s.requests.len(),
        s.piece,
        s.which,
        crate::native_width(),
        loaded.iter().map(|(k, v)| format!("{k}={v:.3}")).collect::<Vec<_>>().join(" "),
        s.r_from,
        s.root,
        memory_word(s.memory),
        s.sp1.word(),
        s.hash_s,
    );
    let requests = s.requests;
    if s.sp1 == Sp1::Overlap {
        overlap_on(client, &pk, backend, &mut s).await?;
        return session_end(backend, &s, setup_s, session);
    }
    for (k, path) in requests.iter().enumerate() {
        let tensor = match made.as_mut() {
            Some(m) => m.next().ok_or("a tensor proof a request")?,
            None => tokio::task::block_in_place(|| tensor_one(&mut s, k, path))?,
        };
        let (sp1_from, start) = (unix_now(), Instant::now());
        sp1_one(client, &pk, backend, 0.0, &s.desc, &tensor.made.claim, &tensor.made.proof, &tensor.sp1_out).await.map_err(|e| format!("request {k} ({path}): {e}"))?;
        let sp1_s = start.elapsed().as_secs_f64();
        let sp1_to = unix_now();
        // Beside, the request's whole time; after, its two proofs' (they are made apart).
        let seconds = match s.sp1 {
            Sp1::Beside | Sp1::Overlap => tensor.started.elapsed().as_secs_f64(),
            Sp1::After => tensor.seconds + sp1_s,
        };
        request_line(k, path, &tensor, backend, sp1_s, seconds, sp1_from, sp1_to);
    }
    session_end(backend, &s, setup_s, session)
}

/// Request `k`'s line, once its three files are written (`sp1_proof` none under the prover `mock`, which writes none).
/// Milestone M38: the clock of the machine's samples of the card (seconds since 1970, UTC), where each proof started
/// and ended.
#[allow(clippy::too_many_arguments)]
fn request_line(k: usize, path: &str, tensor: &Tensor, backend: &str, sp1_s: f64, seconds: f64, sp1_from: f64, sp1_to: f64) {
    println!(
        "RESULT card_session_request index={k} request={path} tensor_s={:.3} sp1_s={sp1_s:.3} seconds={seconds:.3} proof={} claim={} sp1_proof={} tensor_from_unix={:.3} tensor_to_unix={:.3} sp1_from_unix={sp1_from:.3} sp1_to_unix={sp1_to:.3}",
        tensor.seconds,
        tensor.out,
        tensor.claim_out,
        if backend == "mock" { "none" } else { tensor.sp1_out.as_str() },
        tensor.from_unix,
        tensor.to_unix,
    );
}

/// The session's last line, as milestone M40 wrote it: its set-up and its whole time. The copies of `R` its engines
/// made (milestone M43) are the sum of the lines `card_r_copy`'s `copies_made`.
fn session_end(backend: &str, s: &Session, setup_s: f64, session: Instant) -> Result<(), String> {
    debug_assert!(s.r_copies <= s.requests.len());
    println!(
        "RESULT card_session backend={backend} requests={} setup_s={setup_s:.3} seconds={:.3} sp1={}",
        s.requests.len(),
        session.elapsed().as_secs_f64(),
        s.sp1.word()
    );
    Ok(())
}

/// Milestone M43, `CARD_SP1=overlap`: the session's requests with request k's SP1 proof made on a thread of its own while
/// this thread makes request k + 1's tensor proof ([`session_cmd`]). One SP1 proof at a time, in order; each request's
/// line once its SP1 proof is written, `seconds` the time since the line before it, or since this call for the first.
async fn overlap_on<P: Prover>(client: &P, pk: &P::ProvingKey, backend: &str, s: &mut Session<'_>) -> Result<(), String> {
    let handle = tokio::runtime::Handle::current();
    let requests = s.requests;
    let desc = s.desc.clone();
    let mut last = Instant::now();
    let mut waiting: Option<(usize, Tensor)> = None;
    for k in 0..=requests.len() {
        let (made, done) = tokio::task::block_in_place(|| {
            std::thread::scope(|sc| {
                let sp1 = waiting.as_ref().map(|(_, t)| {
                    let (handle, desc) = (&handle, &desc);
                    sc.spawn(move || {
                        let (from, start) = (unix_now(), Instant::now());
                        let got = handle.block_on(sp1_one(client, pk, backend, 0.0, desc, &t.made.claim, &t.made.proof, &t.sp1_out));
                        (got, start.elapsed().as_secs_f64(), from, unix_now(), Instant::now())
                    })
                });
                let made = (k < requests.len()).then(|| tensor_one(s, k, requests[k]));
                let done = sp1.map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)));
                (made, done)
            })
        });
        if let (Some((j, t)), Some((got, sp1_s, from, to, at))) = (waiting.take(), done) {
            got.map_err(|e| format!("request {j} ({}): {e}", requests[j]))?;
            let seconds = (at - last).as_secs_f64();
            last = at;
            request_line(j, requests[j], &t, backend, sp1_s, seconds, from, to);
        }
        match made {
            Some(Ok(t)) => waiting = Some((k, t)),
            Some(Err(e)) => return Err(e),
            None => {}
        }
    }
    Ok(())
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
