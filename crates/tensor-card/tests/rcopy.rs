//! Milestone M43: `R`'s copy and side table (milestone M38) made once a session. The engine packs R's `int8` values
//! on the host's threads and sends them a byte an entry (`tensor_card::engine::pack_i8`): the copy is the table's
//! `pack` of R's values, byte for byte, on the synthetic models of the three templates and forms, with `R` laid out
//! and read from the mapped file, and on GPT-2 124M's file where it is (`out/gpt2-int.bin`). An engine keeps its copy
//! at the end of R's opening (`keep_r`) and gives it to the next request's engine (`take_r`, `give_r`), which makes
//! none: each request's proof is the CPU prover's, word for word, under every block held and the setting N; a copy
//! made for another layout of `R` is dropped and made again. The host's table always, the card's too under the
//! feature `cuda`. No security claim.
use core::ffi::c_void;

use intgemma3_model::{greedy as gemma3_greedy, Model as GModel};
use intgpt2_model::{greedy, Direct, Model};
use intllama3_model::{greedy as llama3_greedy, Model as LModel};
use tensor_card::engine::{i8_of, pack_i8, Buf, CardEngine, Lay, Memory, RHeld};
use tensor_card::{CPerm, Table};
use tensor_model::circuit::PIECE_MAX;
use tensor_model::desc::{gpt2_text, rotary_text};
use tensor_model::gpt2::Dims;
use tensor_model::rotary::{Form, Sizes as RSizes};
use tensor_model_prove::engine::Cpu;
use tensor_model_prove::prover::{commit_r, prove_with, Params, Proof};
use tensor_model_prove::rstream::Mapped;
use tensor_model_prove::store::Reader;
use tensor_model_prove::widths::{classes, Class};
use tensor_model_prove::witness::{prepare, prepare_with, sizes_of, Counter, Prepared, RData, Statement};
use tensor_verify::field::{Gl, G};
use tensor_verify::sponge::stand_in::TestPerm;
use tensor_verify::sponge::Perm16;

fn root() -> String {
    format!("{}/../..", env!("CARGO_MANIFEST_DIR"))
}

fn fixture(name: &str) -> &'static [u8] {
    let path = format!("{}/tests/fixtures/{name}", root());
    Box::leak(std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}")).into_boxed_slice())
}

fn tables() -> Vec<(&'static str, &'static Table)> {
    tensor_card::host_poison(true);
    #[allow(unused_mut)]
    let mut t = vec![("host", tensor_card::host())];
    #[cfg(feature = "cuda")]
    t.push(("card", tensor_card::card()));
    t
}

/// The tests that use a card's table take turns (tests/engine.rs).
fn turn() -> std::sync::MutexGuard<'static, ()> {
    static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

fn tokens(n: usize, vocab: usize, step: usize) -> Vec<u32> {
    (0..n).map(|k| ((step * k + 3) % vocab) as u32).collect()
}

/// The stand-in permutation applied to every state of a slice (tests/engine.rs, `many`).
fn many(states: &mut [[u32; 16]]) {
    for s in states {
        let mut p = TestPerm::default();
        *p.state() = *s;
        p.permute();
        *s = *p.state();
    }
}

/// Values at the ends of the class `int8` and beyond them, and some of no class but a whole element.
fn values() -> Vec<u64> {
    let el = |v: i64| Gl::from_i64(v).0;
    let mut v = vec![0, 1, el(-1), G - 1, 1 << 40, G - (1 << 40), 1 << 63, u64::MAX, G, G + 1];
    for x in [-129i64, -128, -127, -64, -2, 2, 63, 126, 127, 128, 129, 255, 256, 1 << 15, -(1 << 15)] {
        v.push(el(x));
    }
    // A plain sequence of words through the whole range, every sixth one a small integer.
    let mut x = 0x9e37_79b9_7f4a_7c15u64;
    for k in 0..4096 {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        v.push(if k % 6 == 0 { el((x >> 57) as i64 - 64) } else { x });
    }
    v
}

/// The table's `pack` of `v` at the class `int8`: the bytes and the values outside the class.
fn table_pack(t: &'static Table, v: &[u64]) -> (Vec<u8>, u64) {
    let wide = Buf::of(t, v);
    let mut narrow = Buf::new(t, v.len().div_ceil(8));
    // SAFETY: `wide` holds the words of v, `narrow` a byte for each.
    let bad = unsafe { (t.pack)(narrow.wm() as *mut c_void, wide.w(), Class::I8.code(), v.len() as u64) };
    let bytes: Vec<u8> = narrow.get(0, v.len().div_ceil(8)).iter().flat_map(|w| w.to_le_bytes()).take(v.len()).collect();
    (bytes, bad)
}

#[test]
fn the_hosts_int8_is_the_tables_pack() {
    let _turn = turn();
    let v = values();
    for (name, t) in tables() {
        let (bytes, bad) = table_pack(t, &v);
        let mine: Vec<u8> = v.iter().map(|&x| i8_of(x).unwrap_or(0)).collect();
        assert_eq!(mine, bytes, "the {name}'s table: the bytes");
        assert_eq!(v.iter().filter(|&&x| i8_of(x).is_none()).count() as u64, bad, "the {name}'s table: the values outside the class");
        assert_eq!(v.iter().filter(|&&x| !Class::I8.fits(x)).count() as u64, bad, "the class's own test");
    }
}

/// [`pack_i8`] on a laid-out segment of several of its pieces, a value outside the class in the third piece and two
/// more after it: the bytes are the table's `pack`'s, the count is the piece's, the first is named by its entry.
#[test]
fn pack_i8_counts_the_values_outside_the_class_and_names_the_first() {
    let _turn = turn();
    let n = 5 << 15;
    let mut v: Vec<Gl> = (0..n).map(|k| Gl::from_i64((k % 255) as i64 - 127)).collect();
    let at = 2 * (1 << 15) + 77;
    for (k, x) in [(at, 1u64 << 40), (at + 5, 128), (n - 1, G - 129)] {
        v[k] = Gl(x);
    }
    let segs = vec![v.as_slice()];
    let wr = Reader { segs, locs: &[], file: None };
    let words: Vec<u64> = v.iter().map(|x| x.0).collect();
    let (want, want_bad) = table_pack(tensor_card::host(), &words);
    let mut out = vec![0u8; n];
    let (bad, first) = pack_i8(&wr, 0, 0, &mut out);
    assert_eq!((bad, first), (want_bad, Some((at, 1u64 << 40))), "the count and the first");
    assert_eq!(out, want, "the bytes");
    // A piece that starts inside the segment: the entries are named in the segment.
    let from = at + 1;
    let mut out = vec![0u8; n - from];
    let (bad, first) = pack_i8(&wr, 0, from, &mut out);
    assert_eq!((bad, first), (2, Some((at + 5, 128))), "a piece's count and its first, named in the segment");
    assert_eq!(out, want[from..], "a piece's bytes");
}

/// The engine's copy of `R` read back, held to the table's `pack` of R's values a piece at a time, as milestone M38's
/// engine made it; the bytes no `int8` piece covers are zero.
fn same_copy(name: &str, eng: &CardEngine, t: &'static Table, wr: &Reader) {
    let (cols, pieces, side) = eng.r_copy_bytes().expect("R's copy is made");
    for (c, col) in cols.iter().enumerate() {
        let mut covered = vec![false; col.len()];
        for &(s, from, at, n) in &pieces[c] {
            if side[s] {
                continue;
            }
            let v = wr.seg_values(s);
            let words: Vec<u64> = v[from..from + n].iter().map(|x| x.0).collect();
            let (want, bad) = table_pack(t, &words);
            assert_eq!(bad, 0, "{name}: R's values are of their class");
            assert!(col[at..at + n] == want[..], "{name}: column {c}, segment {s}'s entries {from}.. at {at}");
            covered[at..at + n].iter_mut().for_each(|x| *x = true);
        }
        assert!(col.iter().zip(&covered).all(|(&b, &k)| k || b == 0), "{name}: column {c} is zero where no int8 array lies");
    }
}

/// The sizes of a synthetic model of Llama 3's integers (tests/engine.rs, `llama3_sizes`).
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

/// The sizes of a synthetic model of Gemma 3's integers (tests/engine.rs, `gemma3_sizes`).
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

/// R's copy held to the table's `pack`, on the synthetic models of GPT-2's template, of Gemma 3's and Llama 3's forms
/// (with `R` laid out, and Llama's read from the mapped file too), and on GPT-2 124M's file where it is, laid out and
/// mapped.
#[test]
fn r_s_copy_is_the_tables_pack_of_r_s_values_byte_for_byte() {
    let _turn = turn();
    let dims = Dims { log_t: 3, log_r: 2, log_e: 0 };
    let mut n = 0;
    for (name, t) in tables() {
        for file in ["synth-a.bin", "synth-b.bin"] {
            let bytes = fixture(file);
            let im = Model::new(bytes).expect("a valid fixture");
            let sizes = sizes_of(&im.w.cfg).expect("sizes");
            let rd = RData::new(bytes, &im, gpt2_text("synthetic", &sizes).as_bytes()).expect("R");
            let tm = tensor_model::gpt2::model(sizes, dims);
            let mut eng = CardEngine::with(t, Lay::Card).memory(Memory::All);
            eng.statement(&tm);
            eng.hold_r(tm.circuit(), &rd.reader());
            same_copy(&format!("{file}, the {name}'s table"), &eng, t, &rd.reader());
            n += 1;
        }
        for file in ["gemma3-synth-a.bin", "gemma3-synth-c.bin"] {
            let bytes = fixture(file);
            let gm = GModel::new(bytes).expect("a valid fixture");
            let sizes = gemma3_sizes(&gm);
            let rd = RData::gemma3(bytes, &gm, rotary_text("synthetic", &sizes).as_bytes()).expect("R");
            let tm = tensor_model::rotary::model(sizes, dims);
            let mut eng = CardEngine::with(t, Lay::Card).memory(Memory::All);
            eng.statement(&tm);
            eng.hold_r(tm.circuit(), &rd.reader());
            same_copy(&format!("{file}, the {name}'s table"), &eng, t, &rd.reader());
            n += 1;
        }
        for file in ["llama3-synth-a.bin", "llama3-synth-b.bin"] {
            let path = format!("{}/tests/fixtures/{file}", root());
            let map: &'static Mapped = Box::leak(Box::new(Mapped::open(std::path::Path::new(&path)).expect("mapped")));
            let lm: &'static LModel<'static> = Box::leak(Box::new(LModel::new(map.bytes()).expect("a valid fixture")));
            let sizes = llama3_sizes(lm);
            let desc = rotary_text("synthetic", &sizes).into_bytes();
            let tm = tensor_model::rotary::model(sizes, dims);
            for rd in [RData::llama3(map.bytes(), lm, &desc).expect("R"), RData::llama3_mapped(map.bytes(), lm, &desc).expect("R from the file")] {
                let mut eng = CardEngine::with(t, Lay::Card).memory(Memory::All);
                eng.statement(&tm);
                eng.hold_r(tm.circuit(), &rd.reader());
                same_copy(&format!("{file}, from the file {}, the {name}'s table", rd.from_the_file()), &eng, t, &rd.reader());
                n += 1;
            }
        }
        let path = format!("{}/out/gpt2-int.bin", root());
        if let Ok(map) = Mapped::open(std::path::Path::new(&path)) {
            let map: &'static Mapped = Box::leak(Box::new(map));
            let im: &'static Model = Box::leak(Box::new(Model::new(map.bytes()).expect("GPT-2's integer weights")));
            let sizes = sizes_of(&im.w.cfg).expect("sizes");
            let desc = gpt2_text("gpt2", &sizes).into_bytes();
            let tm = tensor_model::gpt2::model(sizes, Dims { log_t: 5, log_r: 4, log_e: 0 });
            for rd in [RData::new(map.bytes(), im, &desc).expect("R"), RData::mapped(map.bytes(), im, &desc).expect("R from the file")] {
                let mut eng = CardEngine::with(t, Lay::Card).memory(Memory::All);
                eng.statement(&tm);
                eng.hold_r(tm.circuit(), &rd.reader());
                same_copy(&format!("gpt2-124m, from the file {}, the {name}'s table", rd.from_the_file()), &eng, t, &rd.reader());
                let laps = eng.r_laps().expect("the engine made the copy");
                println!("R_COPY_LAPS gpt2-124m from_file={} table={name} packed_s={:.3} sent_s={:.3} side_s={:.3}", rd.from_the_file(), laps[0], laps[1], laps[2]);
                n += 1;
            }
        } else {
            eprintln!("SKIP out/gpt2-int.bin is not here");
        }
    }
    assert!(n >= 8 * tables().len(), "every model and table");
}

fn smallest_piece<M: Statement>(p: &Prepared<M>) -> u32 {
    let circ = p.tm.circuit();
    let shapes = circ.shapes();
    (0..=PIECE_MAX).find(|&k| circ.args(&shapes, k).is_some()).expect("a piece holds the model")
}

/// An engine of the memory `m`, the card's layout, count, trees and witness, as tests/engine.rs's last ways.
fn engine(t: &'static Table, m: Memory) -> CardEngine {
    CardEngine::with(t, Lay::Card).trees_with(many).trees_on_table(CPerm::stand_in(), many, 3).witness_on_table().memory(m)
}

/// A request's proof by an engine that is given `given` and keeps its copy: the engine counts the witness, which must
/// be the CPU's, then proves; the proof must be the CPU's word for word. Returns the copy it kept and the copies it
/// made.
#[allow(clippy::too_many_arguments)]
fn prove_kept<M: Statement>(what: &str, t: &'static Table, m: Memory, given: Option<RHeld>, prepared: &Prepared<M>, rd: &RData,
                            recount: &dyn Fn(&mut CardEngine) -> Prepared<M>, cpu: &Proof) -> (Option<RHeld>, usize) {
    let rcom = commit_r::<TestPerm>(rd);
    let root = rcom.root();
    let params = Params::new(smallest_piece(prepared));
    let mut eng = engine(t, m).keep_r().give_r(given);
    tensor_card::engine::bufs_reset();
    let own = recount(&mut eng);
    assert!(own.cells.len() == prepared.cells.len() && own.logits == prepared.logits, "{what}: the engine's witness");
    let got = prove_with::<TestPerm, CardEngine>(&own, rd, &rcom, &root, &params, &mut eng);
    assert!(got.words == cpu.words, "{what}: the proof is the CPU's");
    assert_eq!(got.marks, cpu.marks, "{what}: the marks");
    let (made, held) = (eng.r_made(), eng.r_held());
    let kept = eng.take_r();
    let k = kept.as_ref().unwrap_or_else(|| panic!("{what}: the engine kept R's copy"));
    assert_eq!(Some(k.sizes()), held, "{what}: the copy kept is the one held");
    (kept, made)
}

/// Two requests of a session through one copy of `R`, for each memory by form and each table: the first engine makes
/// it, the second is given it and makes none, and each proof is the CPU's. The copy kept between them holds its
/// bytes in the table's memory, which the next request's high mark starts from.
fn two_requests<M: Statement>(what: &str, prepared: [&Prepared<M>; 2], rd: &RData, recount: [&dyn Fn(&mut CardEngine) -> Prepared<M>; 2],
                              memories: &[Memory]) -> usize {
    let rcom = commit_r::<TestPerm>(rd);
    let root = rcom.root();
    let cpu: Vec<Proof> = prepared
        .iter()
        .map(|p| prove_with::<TestPerm, Cpu>(*p, rd, &rcom, &root, &Params::new(smallest_piece(*p)), &mut Cpu))
        .collect();
    let mut n = 0;
    for (name, t) in tables() {
        for &m in memories {
            let w = format!("{what}, the {name}'s table, {m:?}");
            let (kept, made) = prove_kept(&format!("{w}, request 0"), t, m, None, prepared[0], rd, recount[0], &cpu[0]);
            assert_eq!(made, 1, "{w}: the first request makes R's copy");
            let bytes = kept.as_ref().expect("kept").bytes();
            tensor_card::engine::bufs_reset();
            assert!(tensor_card::engine::bufs_peak() >= bytes, "{w}: the copy kept is in the table's memory between requests");
            let (kept, made) = prove_kept(&format!("{w}, request 1"), t, m, kept, prepared[1], rd, recount[1], &cpu[1]);
            assert_eq!(made, 0, "{w}: the second request makes none");
            let (_, made) = prove_kept(&format!("{w}, request 0 again"), t, m, kept, prepared[0], rd, recount[0], &cpu[0]);
            assert_eq!(made, 0, "{w}: nor the third");
            n += 1;
        }
    }
    n
}

#[test]
fn a_session_s_requests_share_one_copy_of_r_on_the_synthetic_models() {
    let _turn = turn();
    let mut n = 0;
    // GPT-2's template: every block held, and one block held (milestone M38's setting N).
    {
        let bytes = fixture("synth-b.bin");
        let im = Model::new(bytes).expect("a valid fixture");
        let sizes = sizes_of(&im.w.cfg).expect("sizes");
        let rd = RData::new(bytes, &im, gpt2_text("synthetic", &sizes).as_bytes()).expect("R");
        let vocab = im.w.cfg.vocab;
        let (p0, p1) = (tokens(8, vocab, 7), tokens(8, vocab, 5));
        let (r0, r1) = (greedy(&im, &p0, 8, &mut Direct).expect("reply"), greedy(&im, &p1, 8, &mut Direct).expect("reply"));
        let a = prepare(&im, &rd, &p0, &r0).expect("the witness holds");
        let b = prepare(&im, &rd, &p1, &r1).expect("the witness holds");
        let ra = |e: &mut CardEngine| prepare_with(&im, &rd, &p0, &r0, None, e).expect("the witness holds");
        let rb = |e: &mut CardEngine| prepare_with(&im, &rd, &p1, &r1, None, e).expect("the witness holds");
        n += two_requests("synth-b", [&a, &b], &rd, [&ra, &rb], &[Memory::All, Memory::Blocks(1)]);
    }
    // Gemma 3's form: every block held (the setting N makes no block of it again).
    {
        let bytes = fixture("gemma3-synth-b.bin");
        let gm = GModel::new(bytes).expect("a valid fixture");
        let rd = RData::gemma3(bytes, &gm, rotary_text("synthetic", &gemma3_sizes(&gm)).as_bytes()).expect("R");
        let vocab = gm.w.cfg.vocab;
        let (p0, p1) = (tokens(8, vocab, 7), tokens(8, vocab, 5));
        let (r0, r1) = (gemma3_greedy(&gm, &p0, 8, &mut Direct).expect("reply"), gemma3_greedy(&gm, &p1, 8, &mut Direct).expect("reply"));
        let a = tensor_model_prove::rotary::prepare(&gm, &rd, &p0, &r0).expect("the witness holds");
        let b = tensor_model_prove::rotary::prepare(&gm, &rd, &p1, &r1).expect("the witness holds");
        let ra = |e: &mut CardEngine| tensor_model_prove::rotary::prepare_with(&gm, &rd, &p0, &r0, None, e).expect("the witness holds");
        let rb = |e: &mut CardEngine| tensor_model_prove::rotary::prepare_with(&gm, &rd, &p1, &r1, None, e).expect("the witness holds");
        n += two_requests("gemma3-synth-b", [&a, &b], &rd, [&ra, &rb], &[Memory::All]);
    }
    // Llama 3's form, R read from the mapped file as for a weights file above 2^30 bytes: every block held, and one.
    {
        let path = format!("{}/tests/fixtures/llama3-synth-b.bin", root());
        let map: &'static Mapped = Box::leak(Box::new(Mapped::open(std::path::Path::new(&path)).expect("mapped")));
        let lm: &'static LModel<'static> = Box::leak(Box::new(LModel::new(map.bytes()).expect("a valid fixture")));
        let desc = rotary_text("synthetic", &llama3_sizes(lm)).into_bytes();
        let rd = RData::llama3_mapped(map.bytes(), lm, &desc).expect("R from the file");
        let vocab = lm.w.cfg.vocab;
        let (p0, p1) = (tokens(8, vocab, 7), tokens(8, vocab, 5));
        let (r0, r1) = (llama3_greedy(lm, &p0, 8, &mut Direct).expect("reply"), llama3_greedy(lm, &p1, 8, &mut Direct).expect("reply"));
        let a = tensor_model_prove::rotary::prepare_llama(lm, &rd, &p0, &r0).expect("the witness holds");
        let b = tensor_model_prove::rotary::prepare_llama(lm, &rd, &p1, &r1).expect("the witness holds");
        let ra = |e: &mut CardEngine| tensor_model_prove::rotary::prepare_llama_with(lm, &rd, &p0, &r0, None, e).expect("the witness holds");
        let rb = |e: &mut CardEngine| tensor_model_prove::rotary::prepare_llama_with(lm, &rd, &p1, &r1, None, e).expect("the witness holds");
        n += two_requests("llama3-synth-b, from the file", [&a, &b], &rd, [&ra, &rb], &[Memory::All, Memory::Blocks(1)]);
    }
    assert_eq!(n, 5 * tables().len(), "every model, memory and table");
}

/// A copy made for another layout of `R` (another model's) is dropped at the first use of `R` and made again: the proof
/// is the CPU's, and the engine made one copy. A copy held is kept only at the end of R's opening; one given and not
/// used is taken back. Under milestone M36's memory the engine keeps none.
#[test]
fn a_copy_of_r_for_another_layout_is_made_again() {
    let _turn = turn();
    let t = tensor_card::host();
    {
        let bytes = fixture("synth-a.bin");
        let im = Model::new(bytes).expect("a valid fixture");
        let sizes = sizes_of(&im.w.cfg).expect("sizes");
        let rd = RData::new(bytes, &im, gpt2_text("synthetic", &sizes).as_bytes()).expect("R");
        let tm = tensor_model::gpt2::model(sizes, Dims { log_t: 3, log_r: 2, log_e: 0 });
        let mut eng = CardEngine::with(t, Lay::Card).memory(Memory::All).keep_r();
        eng.statement(&tm);
        eng.hold_r(tm.circuit(), &rd.reader());
        assert!(eng.take_r().is_none(), "a copy is kept at the end of R's opening, not before");
        let mut eng = CardEngine::with(t, Lay::Card).memory(Memory::All).give_r(Some(make_kept(t)));
        assert!(eng.take_r().is_some(), "a copy given and not used is taken back");
        assert_eq!(eng.r_made(), 0);
    }
    let other = make_kept(t);
    let bytes = fixture("synth-b.bin");
    let im = Model::new(bytes).expect("a valid fixture");
    let sizes = sizes_of(&im.w.cfg).expect("sizes");
    let rd = RData::new(bytes, &im, gpt2_text("synthetic", &sizes).as_bytes()).expect("R");
    let p0 = tokens(8, im.w.cfg.vocab, 7);
    let r0 = greedy(&im, &p0, 8, &mut Direct).expect("reply");
    let a = prepare(&im, &rd, &p0, &r0).expect("the witness holds");
    let ra = |e: &mut CardEngine| prepare_with(&im, &rd, &p0, &r0, None, e).expect("the witness holds");
    let rcom = commit_r::<TestPerm>(&rd);
    let cpu = prove_with::<TestPerm, Cpu>(&a, &rd, &rcom, &rcom.root(), &Params::new(smallest_piece(&a)), &mut Cpu);
    let (_, made) = prove_kept("synth-b given synth-a's copy", t, Memory::All, Some(other), &a, &rd, &ra, &cpu);
    assert_eq!(made, 1, "a copy for another layout is made again");
    // Milestone M36's memory: nothing kept.
    let mut eng = CardEngine::with(t, Lay::Card).memory(Memory::Off).keep_r();
    let own = ra(&mut eng);
    let got = prove_with::<TestPerm, CardEngine>(&own, &rd, &rcom, &rcom.root(), &Params::new(smallest_piece(&a)), &mut eng);
    assert!(got.words == cpu.words, "the memory of M36: the proof is the CPU's");
    assert!(eng.take_r().is_none() && eng.r_made() == 0, "the memory of M36 makes and keeps no copy of R");
}

/// A copy of `R` kept by an engine that proved synth-a's request.
fn make_kept(t: &'static Table) -> RHeld {
    let bytes = fixture("synth-a.bin");
    let im = Model::new(bytes).expect("a valid fixture");
    let rd = RData::new(bytes, &im, gpt2_text("synthetic", &sizes_of(&im.w.cfg).expect("sizes")).as_bytes()).expect("R");
    let prompt = tokens(4, im.w.cfg.vocab, 7);
    let reply = greedy(&im, &prompt, 4, &mut Direct).expect("reply");
    let mut eng = engine(t, Memory::All).keep_r();
    let own = prepare_with(&im, &rd, &prompt, &reply, None, &mut eng).expect("the witness holds");
    let rcom = commit_r::<TestPerm>(&rd);
    let _ = prove_with::<TestPerm, CardEngine>(&own, &rd, &rcom, &rcom.root(), &Params::new(smallest_piece(&own)), &mut eng);
    let k = eng.take_r().expect("kept");
    let cl = classes(&own.tm);
    assert!(cl.r.contains(&Class::I8), "synth-a has int8 arrays");
    k
}

/// R's copy of the weights file `name` of `out/` made the way of milestone M38 (each segment's values a word an entry,
/// packed by the table a piece at a time) and the way of milestone M43 (packed on the host's threads, sent a byte an
/// entry), each timed, with the host's table; R's values read from the mapped file, as a request reads a file above
/// 2^30 bytes. Ignored: run by itself for the record (`cargo test --release --test rcopy -- --ignored --exact
/// the_copy_of_r_timed_two_ways --nocapture`, `RCOPY_MODEL=llama3-1b` or `llama3-8b`).
#[test]
#[ignore]
fn the_copy_of_r_timed_two_ways() {
    let _turn = turn();
    let which = std::env::var("RCOPY_MODEL").unwrap_or_else(|_| "llama3-1b".into());
    let (file, desc) = match which.as_str() {
        "llama3-1b" => ("llama3-1b-int.bin", "llama-3.2-1b.txt"),
        "llama3-8b" => ("llama3-8b-int.bin", "llama-3.1-8b.txt"),
        w => panic!("RCOPY_MODEL={w}: llama3-1b or llama3-8b"),
    };
    let path = format!("{}/out/{file}", root());
    let Ok(map) = Mapped::open(std::path::Path::new(&path)) else {
        eprintln!("SKIP out/{file} is not here");
        return;
    };
    let map: &'static Mapped = Box::leak(Box::new(map));
    let lm: &'static LModel<'static> = Box::leak(Box::new(LModel::new(map.bytes()).expect("Llama 3's integer weights")));
    let desc = std::fs::read(format!("{}/descriptions/{desc}", root())).expect("the description");
    let rd = RData::llama3_mapped(map.bytes(), lm, &desc).expect("R from the file");
    let tm = tensor_model::rotary::model(llama3_sizes(lm), Dims { log_t: 5, log_r: 4, log_e: 0 });
    let circ = tm.circuit();
    let cl = classes(&tm);
    let wr = rd.reader();
    let t = tensor_card::host();
    // The file's pages read once before either way is timed.
    let t0 = std::time::Instant::now();
    let sum = map.bytes().iter().step_by(4096).fold(0u64, |a, &b| a.wrapping_add(b as u64));
    println!("R_COPY_TIMED {which} pages_read_s={:.3} ({sum})", t0.elapsed().as_secs_f64());
    // Milestone M38's way, into one column's scratch: each segment's values made whole, each piece sent a word an entry
    // and packed by the table.
    let lay = circ.weights_layout();
    let height = 1usize << lay.h;
    let mut scratch = Buf::new(t, height.div_ceil(8));
    let (mut made, mut sent, mut entries) = (0f64, 0f64, 0u64);
    for &(s, log, off) in &lay.segs {
        if cl.r[s] != Class::I8 {
            continue;
        }
        let t0 = std::time::Instant::now();
        let v = wr.seg_values(s);
        made += t0.elapsed().as_secs_f64();
        let len = 1usize << log;
        let mut from = 0;
        while from < len {
            let in_col = (off + from) & (height - 1);
            let n = (len - from).min(height - in_col);
            let t1 = std::time::Instant::now();
            let words: Vec<u64> = v[from..from + n].iter().map(|x| x.0).collect();
            let wide = Buf::of(t, &words);
            // SAFETY: n words in, n bytes out.
            let bad = unsafe { (t.pack)(scratch.wm() as *mut c_void, wide.w(), Class::I8.code(), n as u64) };
            assert_eq!(bad, 0);
            sent += t1.elapsed().as_secs_f64();
            from += n;
        }
        entries += len as u64;
    }
    println!("R_COPY_TIMED {which} way=m38 int8_entries={entries} values_made_s={made:.3} sent_and_packed_s={sent:.3} total_s={:.3}", made + sent);
    drop(scratch);
    // Milestone M43's way.
    let t0 = std::time::Instant::now();
    let mut eng = CardEngine::with(t, Lay::Card).memory(Memory::All);
    eng.statement(&tm);
    eng.hold_r(circ, &wr);
    let laps = eng.r_laps().expect("made");
    println!(
        "R_COPY_TIMED {which} way=m43 int8_entries={entries} packed_s={:.3} sent_s={:.3} side_s={:.3} total_s={:.3} threads={}",
        laps[0],
        laps[1],
        laps[2],
        t0.elapsed().as_secs_f64(),
        rayon::current_num_threads()
    );
}
