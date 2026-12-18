//! Milestone M20: a whole request's proof made with the passes of the card's table is the CPU prover's, word for
//! word, on the synthetic models of `tests/fixtures/` at the pieces of crates/tensor/model-prove's tests (the
//! smallest, where domains are cut across arguments, and the one that holds the tables' sides), with the batching
//! streamed for one round (the default) and for most of its rounds (a small `hold`), with the host's table always
//! and the card's too under the feature `cuda`; and on GPT-2 124M's request of 16 + 16 tokens at a piece of 2^22
//! where `out/gpt2-int.bin` exists, with the host's table, or under the feature `cuda` with the card's alone. The
//! permutation is the stand-in (`TestPerm`): the passes are generic over it.
//!
//! Milestone M22: each table's engine is run three ways, and each gives the CPU prover's proof: the host lays the
//! domains' inputs out (`Lay::Host`, milestone M20's way); the card reads them from the columns it holds
//! (`Lay::Card`); and the card also counts the uses of the tables' rows for the witness, from the cells' segments
//! it is given, and makes the commitment's columns from them. The witness it counts must be the CPU's, cell for
//! cell. On the synthetic models one table is run once more with every function timed (`profile::timed`), each
//! waiting for the card: the proof is the same again.
//!
//! Milestone M36: the same with the Merkle trees made by the table's functions, in pieces (`trees_on_table`);
//! `tests/trees.rs` holds the trees alone to crates/tensor/prove's.
//!
//! Milestone M29: the same, each table and each way, on the three synthetic models of Gemma 3's integers
//! (`tests/fixtures/gemma3-synth-*.bin`, the rotated decoders' template, `tensor_model::rotary`) at the smallest
//! piece and at the sides'; since milestone M30 also on the three of Llama 3's (`tests/fixtures/llama3-synth-*.bin`,
//! the same template in Llama 3's form). No security claim.
//!
//! Milestone M38: each table and each test once more with every value held at its class by form
//! (`CardEngine::memory`, `tensor_model_prove::widths`): the proof is again the CPU prover's.
//!
//! Milestone M32: with `R`'s values read from the mapped weights file (`RData::llama3_mapped`, the way of a weights
//! file above 2^30 bytes, Llama 3.2 1B's), the card's segments of `R` and the values of its boxes are made from the
//! file, and the proof is again the CPU prover's, each table and each way, on two Llama-shaped models, one tied and
//! one not; crates/tensor/model-prove's `tests/mapped.rs` holds that proof to the one made with `R` laid out.
use intgemma3_model::{greedy as gemma3_greedy, Model as GModel};
use intllama3_model::{greedy as llama3_greedy, Model as LModel};
use intgpt2_model::{greedy, Direct, Model};
use tensor_card::engine::{CardEngine, Lay, Memory};
use tensor_card::trees::PIECE;
use tensor_card::{profile, CPerm, Table};
use tensor_model::circuit::PIECE_MAX;
use tensor_model::desc::{gpt2_text, rotary_text};
use tensor_model::rotary::{Form, Sizes as RSizes};
use tensor_model_prove::engine::Cpu;
use tensor_model_prove::prover::{commit_r, prove_with, Params, Proof};
use tensor_model_prove::rstream::Mapped;
use tensor_model_prove::witness::{prepare, prepare_with, sizes_of, Prepared, RData, Statement};
use tensor_verify::sponge::stand_in::TestPerm;
use tensor_verify::sponge::Perm16;

fn root() -> String {
    format!("{}/../..", env!("CARGO_MANIFEST_DIR"))
}

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/tests/fixtures/{name}", root());
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn tokens(n: usize, vocab: usize) -> Vec<u32> {
    (0..n).map(|k| ((7 * k + 3) % vocab) as u32).collect()
}

fn smallest_piece<M: Statement>(p: &Prepared<M>) -> u32 {
    let circ = p.tm.circuit();
    let shapes = circ.shapes();
    (0..=PIECE_MAX).find(|&k| circ.args(&shapes, k).is_some()).expect("a piece holds the model")
}

fn sides_piece<M: Statement>(p: &Prepared<M>) -> u32 {
    let sides = p.tm.circuit().sides_size();
    (0..=PIECE_MAX).find(|&k| 1u64 << k >= sides).expect("a piece holds the sides")
}

/// The first word where two proofs differ, with the last mark before it.
fn first_difference(a: &Proof, b: &Proof) -> Option<(usize, String)> {
    let at = a.words.iter().zip(&b.words).position(|(x, y)| x != y).or_else(|| (a.words.len() != b.words.len()).then(|| a.words.len().min(b.words.len())))?;
    let mark = a.marks.iter().filter(|m| m.1 <= at).last().map_or("(start)".to_string(), |m| m.0.clone());
    Some((at, mark))
}

fn tables() -> Vec<(&'static str, &'static Table)> {
    #[allow(unused_mut)]
    let mut t = vec![("host", tensor_card::host())];
    #[cfg(feature = "cuda")]
    t.push(("card", tensor_card::card()));
    t
}

/// Before a test's first call of a table: the host's table fills its buffers with a pattern, as a card's memory
/// holds what was there before; and on a card the tests take turns, as the prover is the card's one caller (until
/// milestone M22 the two ran at once there, and the card's table kept its scratch buffers for one caller).
fn turn() -> Option<std::sync::MutexGuard<'static, ()>> {
    static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
    tensor_card::host_poison(true);
    cfg!(feature = "cuda").then(|| TURN.lock().unwrap_or_else(|e| e.into_inner()))
}

/// A way an engine is run: who lays the inputs out, whether the engine counts for the witness, and whether the trees
/// are the table's (milestone M36), in pieces of at most 2^k leaves.
#[derive(Clone, Copy)]
struct Way {
    name: &'static str,
    lay: Lay,
    counts: bool,
    trees: Option<u32>,
    /// Whether the engine makes the witness too, where it has the template's operations (milestone M36, GPT-2's; since
    /// milestone M39 Llama 3's form's).
    witness: bool,
    /// How the engine holds the request's values (milestone M38).
    memory: Memory,
}

/// The leaves of a piece of the table's trees in the synthetic models' proofs, as a power of two: small, to cut the
/// trees; larger on a card, where every piece is a call of its own.
const CUT: u32 = if cfg!(feature = "cuda") { 6 } else { 3 };

/// The ways of every test: milestone M22's three, and the trees made by the table's functions in pieces of 2^3
/// leaves, which cut every tree but the smallest; then the witness made by them too; then every value held at its
/// class by form (milestone M38).
const WAYS: [Way; 6] = [
    Way { name: "the host's layout", lay: Lay::Host, counts: false, trees: None, witness: false, memory: Memory::Off },
    Way { name: "the card's layout", lay: Lay::Card, counts: false, trees: None, witness: false, memory: Memory::Off },
    Way { name: "the card's layout and count", lay: Lay::Card, counts: true, trees: None, witness: false, memory: Memory::Off },
    Way { name: "the card's layout, count and trees", lay: Lay::Card, counts: true, trees: Some(CUT), witness: false, memory: Memory::Off },
    Way { name: "the card's layout, count, trees and witness", lay: Lay::Card, counts: true, trees: Some(CUT), witness: true, memory: Memory::Off },
    Way { name: "the card's layout, count, trees and witness, the memory of M38", lay: Lay::Card, counts: true, trees: Some(CUT), witness: true, memory: Memory::All },
];

/// Milestone M38's setting N, of GPT-2's template (and since milestone M39 of Llama 3's form): the memory of M38 with
/// two blocks held and with one, each other block made again by the table's maker where a pass reads it, counted as it
/// is first made.
const BLOCKS: [Way; 2] = [
    Way { name: "the card's layout, count, trees and witness, the memory of M38 with 2 blocks held", memory: Memory::Blocks(2), ..WAYS[5] },
    Way { name: "the card's layout, count, trees and witness, the memory of M38 with 1 block held", memory: Memory::Blocks(1), ..WAYS[5] },
];

/// The most bytes the engine's buffers held in each run of [`compare`], by way, witness and proof, with the high mark
/// under each scope (milestone M38). The counter is the process's: a figure is of one way alone only in a run of one
/// test, as [`the_memory_of_m38_on_gpt2_at_16_and_16`] is.
static PEAKS: std::sync::Mutex<Vec<(&'static str, u64, Vec<(&'static str, u64)>)>> = std::sync::Mutex::new(Vec::new());

/// The stand-in permutation applied to every state of a slice (`tensor_prove::merkle::Many`): with it an engine
/// makes its trees many states to a call (milestone M26).
fn many(states: &mut [[u32; 16]]) {
    for s in states {
        let mut p = TestPerm::default();
        *p.state() = *s;
        p.permute();
        *s = *p.state();
    }
}

/// The witness an engine counted is the CPU's: every cell, every product's output, the exceptions and the rows used.
fn same_witness<M: Statement>(a: &Prepared<M>, b: &Prepared<M>, what: &str) {
    assert_eq!(a.cells.len(), b.cells.len(), "{what}: the segments");
    // A witness the engine made keeps the rest in the table's memory: tests/witness.rs holds all of it to the CPU's.
    for s in (0..a.cells.len()).filter(|&s| a.cells.is_here(s)) {
        assert!(a.cells.seg(s) == b.cells.seg(s), "{what}: segment {s} of the cells is not the CPU's");
    }
    for s in (0..a.y.len()).filter(|&s| a.y.is_here(s)) {
        assert!(a.y.seg(s) == b.y.seg(s), "{what}: a product's output is not the CPU's");
    }
    assert!(a.logits == b.logits, "{what}: the logits");
    assert_eq!((a.exceptions, a.used_rows, a.tm.dims().log_e), (b.exceptions, b.used_rows, b.tm.dims().log_e), "{what}: the exceptions and the rows used");
}

/// The description of a model of GPT-2's decoder at the file's sizes (M28): the proofs compared are made
/// with the same one.
fn desc_of(im: &Model) -> Vec<u8> {
    gpt2_text("synthetic", &sizes_of(&im.w.cfg).expect("sizes")).into_bytes()
}

/// The CPU's proof of the request and each table's, each of `ways`, compared word for word; `timed` names a table
/// that is run once more with its functions timed.
#[allow(clippy::too_many_arguments)]
fn same(bytes: &[u8], prompt: &[u32], r_len: usize, pieces: &[Option<u32>], holds: &[Option<u32>],
        tables: &[(&'static str, &'static Table)], ways: &[Way], timed: Option<&'static str>) -> usize {
    let im = Model::new(bytes).expect("a valid model");
    let rd = RData::new(bytes, &im, &desc_of(&im)).expect("R");
    let reply = greedy(&im, prompt, r_len, &mut Direct).expect("the greedy reply");
    let prepared = prepare(&im, &rd, prompt, &reply).expect("the witness holds");
    let recount = |eng: &mut CardEngine| prepare_with(&im, &rd, prompt, &reply, None, eng).expect("the witness holds");
    compare(&prepared, &rd, bytes.len(), &recount, pieces, holds, tables, ways, timed)
}

/// The sizes of a synthetic model of Gemma 3's integers from its file, as crates/tensor/model-prove's
/// `tests/gemma3.rs` takes them (`sizes_of`): the local blocks from each block's `LOCAL`.
fn gemma3_sizes(gm: &GModel) -> RSizes {
    let c = &gm.w.cfg;
    let local = gm.w.layers.iter().enumerate().fold(0u64, |a, (l, b)| a | (b.local as u64) << l);
    RSizes {
        n_layer: c.n_layer,
        d: c.n_embd,
        heads: c.n_head,
        kv_heads: c.n_kv_head,
        dh: c.d_head,
        f: c.d_mlp,
        vocab: c.vocab,
        context: c.n_ctx,
        n_exp: c.n_exp,
        gelu_log: c.n_gelu.trailing_zeros(),
        window: c.window,
        local,
        form: Form::Gemma3,
    }
}

/// The sizes of a synthetic model of Llama 3's integers from its file, as crates/tensor/model-prove's
/// `tests/llama3.rs` takes them (`sizes_of`): no window, and whether the embedding is the head's.
fn llama3_sizes(lm: &LModel) -> RSizes {
    let c = &lm.w.cfg;
    RSizes {
        n_layer: c.n_layer,
        d: c.n_embd,
        heads: c.n_head,
        kv_heads: c.n_kv_head,
        dh: c.d_head,
        f: c.d_mlp,
        vocab: c.vocab,
        context: c.n_ctx,
        n_exp: c.n_exp,
        gelu_log: c.n_silu.trailing_zeros(),
        window: 0,
        local: 0,
        form: Form::Llama3 { tied: c.tied },
    }
}

/// [`same`] for a model of Llama 3's integers (milestone M30), at the smallest piece and at the sides', with the
/// description of a model of Llama 3's form at the file's sizes.
fn same_llama3(bytes: &[u8], prompt: &[u32], r_len: usize, holds: &[Option<u32>], tables: &[(&'static str, &'static Table)],
               ways: &[Way]) -> usize {
    let lm = LModel::new(bytes).expect("a valid model");
    let desc = rotary_text("synthetic", &llama3_sizes(&lm)).into_bytes();
    let rd = RData::llama3(bytes, &lm, &desc).expect("R");
    let reply = llama3_greedy(&lm, prompt, r_len, &mut Direct).expect("the greedy reply");
    let prepared = tensor_model_prove::rotary::prepare_llama(&lm, &rd, prompt, &reply).expect("the witness holds");
    let recount = |eng: &mut CardEngine| {
        tensor_model_prove::rotary::prepare_llama_with(&lm, &rd, prompt, &reply, None, eng).expect("the witness holds")
    };
    let pieces = [None, Some(sides_piece(&prepared))];
    compare(&prepared, &rd, bytes.len(), &recount, &pieces, holds, tables, ways, None)
}

/// [`same`] for a model of Gemma 3's integers (milestone M29), at the smallest piece and at the sides', with the
/// description of a model of the rotated decoders at the file's sizes.
fn same_gemma3(bytes: &[u8], prompt: &[u32], r_len: usize, holds: &[Option<u32>], tables: &[(&'static str, &'static Table)],
               ways: &[Way]) -> usize {
    let gm = GModel::new(bytes).expect("a valid model");
    let desc = rotary_text("synthetic", &gemma3_sizes(&gm)).into_bytes();
    let rd = RData::gemma3(bytes, &gm, &desc).expect("R");
    let reply = gemma3_greedy(&gm, prompt, r_len, &mut Direct).expect("the greedy reply");
    let prepared = tensor_model_prove::rotary::prepare(&gm, &rd, prompt, &reply).expect("the witness holds");
    let recount = |eng: &mut CardEngine| {
        tensor_model_prove::rotary::prepare_with(&gm, &rd, prompt, &reply, None, eng).expect("the witness holds")
    };
    let pieces = [None, Some(sides_piece(&prepared))];
    compare(&prepared, &rd, bytes.len(), &recount, &pieces, holds, tables, ways, None)
}

/// The CPU's proof of a request's witness and each table's, each of `ways`, compared word for word, at each piece
/// (`None` the smallest) and each `hold`; a way that counts makes the witness again with the engine (`recount`),
/// which must be the CPU's. `timed` names a table that is run once more with its functions timed.
#[allow(clippy::too_many_arguments)]
fn compare<M: Statement>(prepared: &Prepared<M>, rd: &RData, file_len: usize, recount: &dyn Fn(&mut CardEngine) -> Prepared<M>,
                         pieces: &[Option<u32>], holds: &[Option<u32>], tables: &[(&'static str, &'static Table)],
                         ways: &[Way], timed: Option<&'static str>) -> usize {
    let (p_len, r_len) = (prepared.prompt.len(), prepared.reply.len());
    let rcom = commit_r::<TestPerm>(rd);
    let root = rcom.root();
    let mut compared = 0;
    for piece in pieces {
        let piece = piece.unwrap_or_else(|| smallest_piece(prepared));
        for hold in holds {
            let mut params = Params::new(piece);
            if let Some(h) = hold {
                params.hold = *h;
            }
            let cpu = prove_with::<TestPerm, Cpu>(prepared, rd, &rcom, &root, &params, &mut Cpu);
            let mut runs: Vec<(&str, &'static Table, Way)> = Vec::new();
            for &(name, t) in tables {
                for &way in ways {
                    runs.push((name, t, way));
                }
                if timed == Some(name) {
                    profile::wait(true);
                    runs.push((name, profile::timed(t), Way { name: "every function timed", ..WAYS[5] }));
                }
            }
            for (name, t, Way { name: way, lay, counts, trees, witness: made, memory }) in runs {
                // Shown when the test fails: the run that did.
                println!("the {name}'s table, {way}: {p_len} + {r_len} tokens, piece {piece:?}, hold {hold:?}");
                // The card's layout with the trees made many states to a call, the host's a state at a time: both
                // ways of making a tree are held to the CPU's proof.
                let mut eng = if lay == Lay::Card { CardEngine::with(t, lay).trees_with(many) } else { CardEngine::with(t, lay) };
                if let Some(k) = trees {
                    eng = eng.trees_on_table(CPerm::stand_in(), many, k);
                }
                if made {
                    eng = eng.witness_on_table();
                }
                if memory != Memory::Off {
                    eng = eng.memory(memory);
                }
                tensor_card::engine::bufs_reset();
                let own;
                let witness = if counts {
                    own = recount(&mut eng);
                    same_witness(&own, prepared, &format!("the {name}'s table, {way}"));
                    assert_eq!(eng.recounted, 0, "the {name}'s table: the card's count holds on every domain");
                    assert_eq!(eng.refused, None, "the {name}'s table: the engine's witness holds");
                    // The table makes GPT-2's witness and, since milestone M39, Llama 3's form's; Gemma 3's stays the CPU's.
                    let sem = own.tm.semantics();
                    let ours = sem == tensor_model::gpt2::SEMANTICS || sem == tensor_model::rotary::LLAMA3_SEMANTICS;
                    assert_eq!(eng.made_witness(), made && ours, "the {name}'s table: who made the witness");
                    // The smallest models' segments are all small enough for the host to read; the outputs never are its.
                    assert!((0..own.y.len()).all(|s| own.y.is_here(s) != eng.made_witness()), "the products' outputs are with who made them");
                    &own
                } else {
                    prepared
                };
                let got = prove_with::<TestPerm, CardEngine>(witness, rd, &rcom, &root, &params, &mut eng);
                if let Some((at, mark)) = first_difference(&cpu, &got) {
                    panic!("the {name}'s table, {way}: the proof at a piece of 2^{piece}, hold {hold:?}, differs from the CPU's at word {at}, after mark {mark}");
                }
                assert_eq!(cpu.marks, got.marks, "the marks");
                assert_eq!(cpu.c, got.c, "the request's root");
                PEAKS.lock().unwrap_or_else(|e| e.into_inner()).push((way, tensor_card::engine::bufs_peak(), tensor_card::engine::bufs_by_scope()));
                if let Memory::Blocks(n) = memory {
                    // Under the setting N each block is made once if it stays, and again by the passes if it goes.
                    let m = eng.makings();
                    println!("MAKINGS {way}: blocks {:?} by scope {:?}", m.blocks, profile::SCOPES.iter().zip(m.by_scope).collect::<Vec<_>>());
                    assert!(m.blocks.iter().enumerate().all(|(l, &k)| if l + 1 < n { k == 1 } else { k >= 2 }) || m.blocks.len() <= n, "the {name}'s table: who stays and who goes: {:?}", m.blocks);
                    assert_eq!(m.counting, 0, "the {name}'s table: no block made again for the witness's count");
                }
                if memory != Memory::Off {
                    // Milestone M38: R's copy holds the file's int8 entries, its side table the header's 16 words and
                    // the int32 entries: with the header's 64 bytes, every byte of the weights file.
                    let (copy, int8, side) = eng.r_held().expect("R's copy is made");
                    println!("R_COPY bytes {copy} int8 {int8} side {side}");
                    assert_eq!(64 + 4 * (side - 16) + int8, file_len as u64, "the {name}'s table: R's copy and side table are the file's bytes");
                }
                compared += 1;
            }
        }
    }
    compared
}

#[test]
fn the_tables_passes_give_the_cpus_proof_on_the_synthetic_models() {
    let _turn = turn();
    let mut n = 0;
    for (file, p, r) in [("synth-a.bin", 4, 4), ("synth-b.bin", 8, 8), ("synth-b.bin", 1, 1)] {
        let bytes = fixture(file);
        let vocab = Model::new(&bytes).expect("a valid fixture").w.cfg.vocab;
        let pieces = {
            let im = Model::new(&bytes).expect("a valid fixture");
            let rd = RData::new(&bytes, &im, &desc_of(&im)).expect("R");
            let prompt = tokens(p, vocab);
            let reply = greedy(&im, &prompt, r, &mut Direct).expect("the greedy reply");
            let prepared = prepare(&im, &rd, &prompt, &reply).expect("the witness holds");
            [None, Some(sides_piece(&prepared))]
        };
        // The last table is the one timed: the card's on a card.
        let timed = tables().last().map(|t| t.0);
        n += same(&bytes, &tokens(p, vocab), r, &pieces, &[None, Some(2)], &tables(), &[WAYS.as_slice(), BLOCKS.as_slice()].concat(), timed);
    }
    assert_eq!(n, 12 * ((WAYS.len() + BLOCKS.len()) * tables().len() + 1), "every request, piece, hold, table and way compared");
    let report = profile::report();
    for f in ["gather_in", "collect", "zero_round", "leaves", "encode", "tree_rows", "tree_pairs", "tree_nodes", "pack", "bind"] {
        assert!(report.iter().any(|r| r.1 == f && r.2 > 0), "the timed table counted calls of {f}");
    }
    assert!(report.iter().any(|r| r.0 == "products" && r.1 == "bind"), "the operands bound under the products' scope");
    assert!(report.iter().all(|r| profile::SCOPES.contains(&r.0)), "each under a scope");
}

/// Milestone M29: the synthetic models of Gemma 3's integers, whose statement has the rotated decoders' eight kinds
/// of domain (`card_kind` 14 to 21) beside GPT-2's: requests whose positions the windows leave out, of one token and
/// one reply too, each at the smallest piece and at the sides', the batching streamed for one round and for most.
#[test]
fn the_tables_passes_give_the_cpus_proof_on_the_synthetic_gemma3_models() {
    let _turn = turn();
    let mut n = 0;
    let requests = [("gemma3-synth-a.bin", 4, 4), ("gemma3-synth-b.bin", 8, 8), ("gemma3-synth-b.bin", 1, 1), ("gemma3-synth-c.bin", 12, 4)];
    for (file, p, r) in requests {
        let bytes = fixture(file);
        let vocab = GModel::new(&bytes).expect("a valid fixture").w.cfg.vocab;
        n += same_gemma3(&bytes, &tokens(p, vocab), r, &[None, Some(2)], &tables(), &WAYS);
    }
    assert_eq!(n, requests.len() * 2 * 2 * WAYS.len() * tables().len(), "every request, piece, hold, table and way compared");
}

/// Milestone M30: the synthetic models of Llama 3's integers, whose statement takes three kinds of the rotated
/// decoders with Llama 3's parameters (`card_kind` 14, 17 and 19: the residual's bound, the rotation's offset), the
/// embedding tied to the head and not: each at the smallest piece and at the sides', the batching streamed for one
/// round and for most. Since milestone M39 the witness made by the table too (`tensor_card::lwitness`), with M36's
/// memory, every block held, and the setting N with two blocks held and with one.
#[test]
fn the_tables_passes_give_the_cpus_proof_on_the_synthetic_llama3_models() {
    let _turn = turn();
    let mut n = 0;
    let requests = [("llama3-synth-a.bin", 4, 4), ("llama3-synth-b.bin", 8, 8), ("llama3-synth-b.bin", 1, 1), ("llama3-synth-c.bin", 12, 4)];
    let ways = [WAYS.as_slice(), BLOCKS.as_slice()].concat();
    for (file, p, r) in requests {
        let bytes = fixture(file);
        let vocab = LModel::new(&bytes).expect("a valid fixture").w.cfg.vocab;
        n += same_llama3(&bytes, &tokens(p, vocab), r, &[None, Some(2)], &tables(), &ways);
    }
    assert_eq!(n, requests.len() * 2 * 2 * ways.len() * tables().len(), "every request, piece, hold, table and way compared");
}

/// Milestone M39: Llama 3.2 1B's request of 16 + 16 tokens at a piece of 2^22, where its integer weights file exists
/// (`scripts/m30-setup.sh`), as `tests/requests/llama3-1b-16x16.txt` gives it: the card's layout and count, then the
/// witness made by the table with M36's memory, every block held, and two blocks held. Ignored: on the laptop's CPUs a
/// proof of it takes minutes (`research/runs/M30-llama3.md`), and this test makes five.
#[test]
#[ignore = "five proofs of Llama 3.2 1B's request of 16 + 16 tokens"]
fn the_tables_passes_give_the_cpus_proof_on_llama3_1b_at_16_and_16() {
    let _turn = turn();
    let path = format!("{}/out/llama3-1b-int.bin", root());
    let Ok(bytes) = std::fs::read(&path) else {
        eprintln!("skipped: no {path}");
        return;
    };
    let req = std::fs::read_to_string(format!("{}/tests/requests/llama3-1b-16x16.txt", root())).expect("the request file");
    let (prompt, reply) = request(&req);
    let lm = LModel::new(&bytes).expect("Llama 3.2 1B's integer weights");
    let desc = std::fs::read(format!("{}/descriptions/llama-3.2-1b.txt", root())).expect("the description");
    let rd = RData::llama3(&bytes, &lm, &desc).expect("R");
    let prepared = tensor_model_prove::rotary::prepare_llama(&lm, &rd, &prompt, &reply).expect("the witness holds");
    let recount = |eng: &mut CardEngine| {
        tensor_model_prove::rotary::prepare_llama_with(&lm, &rd, &prompt, &reply, None, eng).expect("the witness holds")
    };
    let ts: Vec<(&'static str, &'static Table)> =
        tables().into_iter().filter(|&(name, _)| !cfg!(feature = "cuda") || name == "card").collect();
    let ways = [WAYS[2], Way { trees: Some(PIECE), ..WAYS[4] }, Way { trees: Some(PIECE), ..WAYS[5] }, Way { trees: Some(PIECE), ..BLOCKS[0] }];
    let n = compare(&prepared, &rd, bytes.len(), &recount, &[Some(22)], &[None], &ts, &ways, None);
    assert_eq!(n, ways.len() * ts.len());
}

/// Milestone M32: two synthetic models of Llama 3's integers, tied and not, with `R`'s values read from the mapped
/// file, the mapping and the parsed model kept for the life of the test's process, as the host keeps them for a
/// request: each at the smallest piece and at the sides', the batching streamed for one round and for most.
#[test]
fn the_tables_passes_give_the_cpus_proof_with_r_from_the_mapped_file() {
    let _turn = turn();
    let mut n = 0;
    let requests = [("llama3-synth-a.bin", 4, 4), ("llama3-synth-b.bin", 8, 8)];
    for (file, p, r) in requests {
        let path = format!("{}/tests/fixtures/{file}", root());
        let map: &'static Mapped = Box::leak(Box::new(Mapped::open(std::path::Path::new(&path)).expect("mapped")));
        let bytes: &'static [u8] = map.bytes();
        let lm: &'static LModel<'static> = Box::leak(Box::new(LModel::new(bytes).expect("a valid fixture")));
        let desc = rotary_text("synthetic", &llama3_sizes(lm)).into_bytes();
        let rd = RData::llama3_mapped(bytes, lm, &desc).expect("R from the file");
        assert!(rd.from_the_file(), "R's values are read from the file");
        let prompt = tokens(p, lm.w.cfg.vocab);
        let reply = llama3_greedy(lm, &prompt, r, &mut Direct).expect("the greedy reply");
        let prepared = tensor_model_prove::rotary::prepare_llama(lm, &rd, &prompt, &reply).expect("the witness holds");
        let recount = |eng: &mut CardEngine| {
            tensor_model_prove::rotary::prepare_llama_with(lm, &rd, &prompt, &reply, None, eng).expect("the witness holds")
        };
        let pieces = [None, Some(sides_piece(&prepared))];
        n += compare(&prepared, &rd, bytes.len(), &recount, &pieces, &[None, Some(2)], &tables(), &WAYS, None);
    }
    assert_eq!(n, requests.len() * 2 * 2 * WAYS.len() * tables().len(), "every request, piece, hold, table and way compared");
}

/// GPT-2 124M's request of 16 + 16 tokens at a piece of 2^22, the size of M19's tamper cases: where the integer
/// weights file exists (`scripts/m1-setup.sh`), as `tests/requests/gpt2-16x16.txt` gives it.
#[test]
fn the_tables_passes_give_the_cpus_proof_on_gpt2_at_16_and_16() {
    let _turn = turn();
    let path = format!("{}/out/gpt2-int.bin", root());
    let Ok(bytes) = std::fs::read(&path) else {
        eprintln!("skipped: no {path}");
        return;
    };
    let req = std::fs::read_to_string(format!("{}/tests/requests/gpt2-16x16.txt", root())).expect("the request file");
    let (prompt, reply) = request(&req);
    let im = Model::new(&bytes).expect("GPT-2's integer weights");
    let want = greedy(&im, &prompt, reply.len(), &mut Direct).expect("the greedy reply");
    assert_eq!(want, reply, "the request file's reply is the model's");
    // On a card the card's table alone: the host's is held to the CPU prover on the laptop
    // (scripts/m20-local.sh), and a proof of GPT-2 made with it takes the card's machine minutes of its CPUs.
    let ts: Vec<(&'static str, &'static Table)> =
        tables().into_iter().filter(|&(name, _)| !cfg!(feature = "cuda") || name == "card").collect();
    // The host's layout as milestone M20 ran it, and the card's with its count: the second holds the first's reads.
    // The trees of the table in pieces of the size a run takes; with the memory of M38 too, every block held, two and
    // one.
    let ways = [
        WAYS[0],
        WAYS[2],
        Way { trees: Some(PIECE), ..WAYS[4] },
        Way { trees: Some(PIECE), ..WAYS[5] },
        Way { trees: Some(PIECE), ..BLOCKS[0] },
        Way { trees: Some(PIECE), ..BLOCKS[1] },
    ];
    let n = same(&bytes, &prompt, reply.len(), &[Some(22)], &[None], &ts, &ways, None);
    assert_eq!(n, ways.len() * ts.len());
}

/// Milestone M38: what the engine's buffers hold at once on GPT-2 124M's request of 16 + 16 tokens at a piece of 2^22,
/// M36's way and M38's, every block held and 2 blocks (its second part), the trees in pieces of 2^22: each way's high
/// mark and the high mark under each scope, for the census by form (`tensor model-memory-form`). Ignored: the counter is the process's, so the figures are of one way
/// alone only when this test runs by itself (`cargo test --release --test engine -- --ignored --exact
/// the_memory_of_m38_on_gpt2_at_16_and_16 --nocapture`).
#[test]
#[ignore]
fn the_memory_of_m38_on_gpt2_at_16_and_16() {
    let _turn = turn();
    let path = format!("{}/out/gpt2-int.bin", root());
    let Ok(bytes) = std::fs::read(&path) else {
        eprintln!("skipped: no {path}");
        return;
    };
    let req = std::fs::read_to_string(format!("{}/tests/requests/gpt2-16x16.txt", root())).expect("the request file");
    let (prompt, reply) = request(&req);
    let ts: Vec<(&'static str, &'static Table)> = tables().into_iter().filter(|&(name, _)| name == if cfg!(feature = "cuda") { "card" } else { "host" }).collect();
    let ways = [Way { trees: Some(PIECE), ..WAYS[4] }, Way { trees: Some(PIECE), ..WAYS[5] }, Way { trees: Some(PIECE), ..BLOCKS[0] }];
    PEAKS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    let n = same(&bytes, &prompt, reply.len(), &[Some(22)], &[None], &ts, &ways, None);
    assert_eq!(n, ways.len() * ts.len());
    let peaks = PEAKS.lock().unwrap_or_else(|e| e.into_inner()).clone();
    for (way, b, scopes) in &peaks {
        println!("BUFS_PEAK {b} {way}");
        for (scope, sb) in scopes {
            println!("BUFS_SCOPE {sb} {scope}: {way}");
        }
    }
    let of = |name: &str| peaks.iter().find(|p| p.0 == name).map(|p| p.1).expect("the way's run");
    assert!(of(WAYS[5].name) < of(WAYS[4].name), "the memory of M38 holds less at once than M36's way: {peaks:?}");
}

/// Milestone M39: what the engine's buffers hold at once on Llama 3.2 1B's request of 16 + 16 tokens at a piece of
/// 2^22, the witness made by the table, M36's memory, every block held and 2 blocks, the trees in pieces of 2^22: each
/// way's high mark and the high mark under each scope, for the census by form (`tensor model-memory-form`), as
/// [`the_memory_of_m38_on_gpt2_at_16_and_16`] gives GPT-2's. Ignored, and run by itself, for the same reason
/// (`cargo test --release --test engine -- --ignored --exact the_memory_of_m39_on_llama3_1b_at_16_and_16 --nocapture`).
#[test]
#[ignore]
fn the_memory_of_m39_on_llama3_1b_at_16_and_16() {
    let _turn = turn();
    let path = format!("{}/out/llama3-1b-int.bin", root());
    let Ok(bytes) = std::fs::read(&path) else {
        eprintln!("skipped: no {path}");
        return;
    };
    let req = std::fs::read_to_string(format!("{}/tests/requests/llama3-1b-16x16.txt", root())).expect("the request file");
    let (prompt, reply) = request(&req);
    let lm = LModel::new(&bytes).expect("Llama 3.2 1B's integer weights");
    let desc = std::fs::read(format!("{}/descriptions/llama-3.2-1b.txt", root())).expect("the description");
    let rd = RData::llama3(&bytes, &lm, &desc).expect("R");
    let prepared = tensor_model_prove::rotary::prepare_llama(&lm, &rd, &prompt, &reply).expect("the witness holds");
    let recount = |eng: &mut CardEngine| {
        tensor_model_prove::rotary::prepare_llama_with(&lm, &rd, &prompt, &reply, None, eng).expect("the witness holds")
    };
    let ts: Vec<(&'static str, &'static Table)> = tables().into_iter().filter(|&(name, _)| name == if cfg!(feature = "cuda") { "card" } else { "host" }).collect();
    let ways = [Way { trees: Some(PIECE), ..WAYS[4] }, Way { trees: Some(PIECE), ..WAYS[5] }, Way { trees: Some(PIECE), ..BLOCKS[0] }];
    // The request's exceptions' log, which the census takes from its record (`LOG_E`).
    println!("LOG_E {}", prepared.tm.dims.log_e);
    PEAKS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    let n = compare(&prepared, &rd, bytes.len(), &recount, &[Some(22)], &[None], &ts, &ways, None);
    assert_eq!(n, ways.len() * ts.len());
    let peaks = PEAKS.lock().unwrap_or_else(|e| e.into_inner()).clone();
    for (way, b, scopes) in &peaks {
        println!("BUFS_PEAK {b} {way}");
        for (scope, sb) in scopes {
            println!("BUFS_SCOPE {sb} {scope}: {way}");
        }
    }
}

/// Milestone M38's setting N makes blocks again with the table's maker: it refuses Gemma 3's form of the rotated
/// template, whose witness the table does not make (since milestone M39 it makes Llama 3's form's), with the switch's
/// name in its message.
#[test]
#[should_panic(expected = "the setting N (CARD_MEMORY=N) makes blocks again with the table's maker")]
fn the_setting_n_refuses_the_rotated_template() {
    let _turn = turn();
    let bytes = fixture("gemma3-synth-a.bin");
    let gm = GModel::new(&bytes).expect("a valid fixture");
    let desc = rotary_text("synthetic", &gemma3_sizes(&gm)).into_bytes();
    let rd = RData::gemma3(&bytes, &gm, &desc).expect("R");
    let prompt = tokens(4, gm.w.cfg.vocab);
    let reply = gemma3_greedy(&gm, &prompt, 4, &mut Direct).expect("the greedy reply");
    let t = tensor_card::host();
    let mut eng = CardEngine::with(t, Lay::Card).witness_on_table().memory(Memory::Blocks(1));
    let _ = tensor_model_prove::rotary::prepare_with(&gm, &rd, &prompt, &reply, None, &mut eng);
}

/// The same for GPT-2's witness where the table does not make it (`CARD_WITNESS` off).
#[test]
#[should_panic(expected = "the setting N (CARD_MEMORY=N) makes blocks again with the table's maker")]
fn the_setting_n_refuses_a_witness_the_table_did_not_make() {
    let _turn = turn();
    let bytes = fixture("synth-b.bin");
    let im = Model::new(&bytes).expect("a valid fixture");
    let rd = RData::new(&bytes, &im, &desc_of(&im)).expect("R");
    let prompt = tokens(8, im.w.cfg.vocab);
    let reply = greedy(&im, &prompt, 8, &mut Direct).expect("the greedy reply");
    let mut eng = CardEngine::with(tensor_card::host(), Lay::Card).memory(Memory::Blocks(1));
    let _ = prepare_with(&im, &rd, &prompt, &reply, None, &mut eng);
}

/// The prompt and the reply of a request file: its lines `prompt` and `reply`, token ids separated by spaces (as
/// crates/tensor-host's `request` reads them).
fn request(text: &str) -> (Vec<u32>, Vec<u32>) {
    let ids = |key: &str| -> Vec<u32> {
        let line = text.lines().find(|l| l.split_whitespace().next() == Some(key)).unwrap_or_else(|| panic!("a line {key}"));
        line.split_whitespace().skip(1).map(|s| s.parse().expect("a token id")).collect()
    };
    (ids("prompt"), ids("reply"))
}

/// Milestone M39: the same for Llama 3's form where the table does not make its witness (`CARD_WITNESS` off).
#[test]
#[should_panic(expected = "the setting N (CARD_MEMORY=N) makes blocks again with the table's maker")]
fn the_setting_n_refuses_a_witness_of_llama3_the_table_did_not_make() {
    let _turn = turn();
    let bytes = fixture("llama3-synth-a.bin");
    let lm = LModel::new(&bytes).expect("a valid fixture");
    let desc = rotary_text("synthetic", &llama3_sizes(&lm)).into_bytes();
    let rd = RData::llama3(&bytes, &lm, &desc).expect("R");
    let prompt = tokens(4, lm.w.cfg.vocab);
    let reply = llama3_greedy(&lm, &prompt, 4, &mut Direct).expect("the greedy reply");
    let mut eng = CardEngine::with(tensor_card::host(), Lay::Card).memory(Memory::Blocks(1));
    let _ = tensor_model_prove::rotary::prepare_llama_with(&lm, &rd, &prompt, &reply, None, &mut eng);
}
