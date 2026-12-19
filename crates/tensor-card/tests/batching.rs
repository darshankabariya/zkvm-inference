//! Milestone M38: the batching of an engine that holds a request's values by form. Its streamed rounds run on the
//! claims' tables (pass 1) and its last rounds on the columns made again and folded (pass 2), where commit.rs's
//! `batch` folds every claimed column again at each streamed round. The sums are the same field elements taken in
//! another order, so the words must be the same. Here on random columns, each value random in its segment's class
//! by form, laid out as the synthetic models' requests are; with claims on random segments, several on some, shorter
//! and longer than 2^J, two short ones in one block of 2^J; and on R, whose J is 1 at the hold of 26; at holds of 26,
//! 2, n and one between. The host's table always, the card's too under the feature `cuda`. No security claim.
use intgemma3_model::{greedy as gemma3_greedy, Model as GModel};
use intgpt2_model::{greedy, Direct, Model};
use tensor_card::engine::{CardEngine, ColumnUnits, Lay, Memory};
use tensor_card::Table;
use tensor_model::desc::{gpt2_text, rotary_text};
use tensor_model::rotary::{Form, Sizes as RSizes};
use tensor_model_prove::commit::{batch, by_column, Columns, Segments, Whole};
use tensor_model_prove::engine::{Engine, Which};
use tensor_model_prove::store::Store;
use tensor_model_prove::widths::{classes, Class};
use tensor_model_prove::witness::{prepare, sizes_of, Counter, RData, Statement};
use tensor_prove::poly::mle;
use tensor_prove::prover::{Ctx, Writer};
use tensor_verify::field::{Gl, Gl2, G};
use tensor_verify::layout::Layout;
use tensor_verify::sponge::stand_in::TestPerm;
use tensor_verify::sponge::Sponge;
use tensor_verify::verifier::Claim;

fn tables() -> Vec<(&'static str, &'static Table)> {
    tensor_card::host_poison(true);
    #[allow(unused_mut)]
    let mut t = vec![("host", tensor_card::host())];
    #[cfg(feature = "cuda")]
    t.push(("card", tensor_card::card()));
    t
}

/// The tests that use a card's table take turns (tests/engine.rs).
static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn turn() -> std::sync::MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

fn root() -> String {
    format!("{}/../..", env!("CARGO_MANIFEST_DIR"))
}

fn rng(seed: &mut u64) -> u64 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *seed >> 11
}

fn ext(s: &mut u64) -> Gl2 {
    Gl2([rng(s) % G, rng(s) % G])
}

/// A random value of class `c`: inside its range, or any element at `W64`.
fn of_class(c: Class, s: &mut u64) -> Gl {
    match c.range() {
        Some((lo, hi)) => Gl::from_i64(lo + (rng(s) % (hi - lo + 1) as u64) as i64),
        None => Gl(rng(s) % G),
    }
}

fn ctx() -> Ctx<TestPerm> {
    Ctx { t: Sponge::new(TestPerm::default()), w: Writer::default() }
}

/// Claims on about one segment of `lay` in `every`, one to three a segment, at random points, each with the value
/// of the laid vector `v` there.
fn claims(lay: &Layout<usize>, v: &[Gl], every: u64, s: &mut u64) -> Vec<Claim> {
    let mut out = Vec::new();
    for &(_, log, off) in &lay.segs {
        if rng(s) % every != 0 {
            continue;
        }
        for _ in 0..1 + rng(s) % 3 {
            let point: Vec<Gl2> = (0..log).map(|_| ext(s)).collect();
            let value = mle(&v[off..off + (1usize << log)], &point);
            out.push(Claim { log, offset: off, point, value });
        }
    }
    out
}

/// What the claims are at a batching of streamed variables `j`: on segments shorter than 2^j, on longer ones, and
/// blocks of 2^j that hold two short segments or more.
#[derive(Default, Debug)]
struct Seen {
    short: usize,
    long: usize,
    shared: usize,
}

fn seen(claims: &[Claim], j: u32) -> Seen {
    let mut s = Seen::default();
    let mut blocks: std::collections::BTreeMap<usize, std::collections::BTreeSet<usize>> = Default::default();
    for c in claims {
        if c.log < j {
            s.short += 1;
            blocks.entry(c.offset >> j).or_default().insert(c.offset);
        } else {
            s.long += 1;
        }
    }
    s.shared = blocks.values().filter(|b| b.len() > 1).count();
    s
}

/// The engine's batching against commit.rs's, word for word, at each hold; what the claims were at each.
fn same(eng: &mut CardEngine, which: Which, src: &impl Columns, cl: &[Claim], what: &str) -> Vec<(u32, Seen)> {
    let (n, h) = (src.n(), src.h());
    let mut holds = vec![26, 2, n];
    if n > 6 {
        holds.push(n - 4);
    }
    let mut out = Vec::new();
    for hold in holds {
        let j = n.saturating_sub(hold).clamp(1, h);
        let (mut a, mut b) = (ctx(), ctx());
        let want = batch(&mut a, src, cl, true, hold);
        let got = eng.batch(&mut b, which, src, cl, false, hold);
        assert!(got == want, "{what}, hold {hold} (J {j}): the point or the value is not the CPU's");
        assert!(a.w.words == b.w.words, "{what}, hold {hold} (J {j}): the words are not the CPU's");
        out.push((j, seen(cl, j)));
    }
    out
}

/// A request's segments as the witness has them, each value random in its segment's class by form.
fn random_cells(lens: &[usize], cl: &[Class], s: &mut u64) -> Store {
    let mut st = Store::absent(lens);
    for (k, &len) in lens.iter().enumerate() {
        st.put(k, (0..len).map(|_| of_class(cl[k], s)).collect());
    }
    st
}

/// The request's batching on random cells of `tm`'s segments, and R's on `rd`'s, each against the CPU's.
fn both<M: Statement>(tm: &M, lens: &[usize], rd: &RData, name: &str, seed: u64, totals: &mut [Seen; 2], r_at_one: &mut usize) {
    let circ = tm.circuit();
    let cl = classes(tm);
    let mut s = seed;
    let st = random_cells(lens, &cl.segs, &mut s);
    let lay = circ.request_layout();
    let laid = st.laid(&lay);
    let csrc = Segments::new(&st, &lay);
    assert!(lay.cols > 1, "{name}: a request of several columns");
    let ccl = claims(&lay, &laid.vec, 3, &mut s);
    let lay_r = circ.weights_layout();
    let rsrc = Whole { v: &rd.laid.vec, h: lay_r.h, cols: lay_r.cols };
    let rcl = claims(&lay_r, &rd.laid.vec, 2, &mut s);
    for (table, t) in tables() {
        let mut eng = CardEngine::with(t, Lay::Card).memory(Memory::All);
        eng.statement(tm);
        eng.cells(&st);
        eng.hold_r(circ, &rd.reader());
        for (j, x) in same(&mut eng, Which::Request, &csrc, &ccl, &format!("{name}, the {table}'s table, the request")) {
            let _ = j;
            totals[0].short += x.short;
            totals[0].long += x.long;
            totals[0].shared += x.shared;
        }
        for (j, x) in same(&mut eng, Which::Weights, &rsrc, &rcl, &format!("{name}, the {table}'s table, R")) {
            *r_at_one += usize::from(j == 1);
            totals[1].short += x.short;
            totals[1].long += x.long;
            totals[1].shared += x.shared;
        }
    }
}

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

#[test]
fn the_batching_from_the_claims_tables_is_the_cpus_on_random_columns() {
    let _turn = turn();
    let mut totals = [Seen::default(), Seen::default()];
    let mut r_at_one = 0usize;
    // GPT-2's template: the synthetic models of two blocks and of three.
    for (k, (file, p, r)) in [("synth-a.bin", 4usize, 4usize), ("synth-b.bin", 8, 8)].into_iter().enumerate() {
        let bytes = std::fs::read(format!("{}/tests/fixtures/{file}", root())).expect("a fixture");
        let im = Model::new(&bytes).expect("a valid fixture");
        let rd = RData::new(&bytes, &im, gpt2_text("synthetic", &sizes_of(&im.w.cfg).expect("sizes")).as_bytes()).expect("R");
        let prompt: Vec<u32> = (0..p).map(|x| ((7 * x + 3) % im.w.cfg.vocab) as u32).collect();
        let reply = greedy(&im, &prompt, r, &mut Direct).expect("the greedy reply");
        let w = prepare(&im, &rd, &prompt, &reply).expect("the witness holds");
        let lens: Vec<usize> = (0..w.cells.len()).map(|s| w.cells.seg_len(s)).collect();
        both(&w.tm, &lens, &rd, file, 17 + k as u64, &mut totals, &mut r_at_one);
    }
    // The rotated template.
    let bytes = std::fs::read(format!("{}/tests/fixtures/gemma3-synth-a.bin", root())).expect("a fixture");
    let gm = GModel::new(&bytes).expect("a valid fixture");
    let desc = rotary_text("synthetic", &gemma3_sizes(&gm)).into_bytes();
    let rd = RData::gemma3(&bytes, &gm, &desc).expect("R");
    let prompt: Vec<u32> = (0..4).map(|x| ((5 * x + 1) % gm.w.cfg.vocab) as u32).collect();
    let reply = gemma3_greedy(&gm, &prompt, 4, &mut Direct).expect("the greedy reply");
    let w = tensor_model_prove::rotary::prepare(&gm, &rd, &prompt, &reply).expect("the witness holds");
    let lens: Vec<usize> = (0..w.cells.len()).map(|s| w.cells.seg_len(s)).collect();
    both(&w.tm, &lens, &rd, "gemma3-synth-a.bin", 29, &mut totals, &mut r_at_one);
    println!("BATCHING request {:?} R {:?} R_at_J_1 {r_at_one}", totals[0], totals[1]);
    assert!(totals[0].short > 0 && totals[0].long > 0 && totals[0].shared > 0, "the request's claims: {:?}", totals[0]);
    assert!(totals[1].short > 0 && totals[1].long > 0, "R's claims: {:?}", totals[1]);
    assert!(r_at_one > 0, "R batched at J = 1");
}

/// Milestone M41: the claims' tables made a column at a time (`claim_tables`), each unit's sums cut into tiles
/// (`ColumnUnits`). The synthetic models' segments hold at most 2^16 entries, one tile a unit; here segments of 2^17 and
/// 2^18 entries in columns of 2^18, with shorter ones, two to three claims on each, at J of 1, 2, 6, 9, 10 and 18: units
/// of several tiles at J of 1 and 9, tables of more than 256 entries (the card's strips) from J of 9, a column of a
/// unit at J of 18. Values of 64 bits on the longest segments, of 32 bits on the others. The engine's batching against
/// commit.rs's, word for word, on the host's table and, under the feature `cuda`, the card's.
#[test]
fn the_claims_tables_cut_into_tiles_are_the_cpus() {
    let _turn = turn();
    let logs: [u32; 16] = [18, 17, 16, 15, 12, 10, 9, 9, 5, 3, 2, 1, 0, 0, 4, 18];
    let mut lay = Layout::new(logs.iter().enumerate().map(|(s, &l)| (s, l)).collect());
    lay.h = 18;
    lay.cols = lay.used.div_ceil(1 << lay.h);
    assert!(lay.n == 20 && lay.cols == 3, "three columns of 2^18 in 2^20: {} {}", lay.n, lay.cols);
    let mut s = 41u64;
    let lens: Vec<usize> = logs.iter().map(|&l| 1usize << l).collect();
    let mut st = Store::absent(&lens);
    for (k, &len) in lens.iter().enumerate() {
        let wide = logs[k] >= 17;
        st.put(k, (0..len).map(|_| if wide { Gl(rng(&mut s) % G) } else { Gl::from_i64((rng(&mut s) % (1 << 32)) as i64 - (1 << 31)) }).collect());
    }
    let laid = st.laid(&lay);
    let src = Segments::new(&st, &lay);
    let mut cl = Vec::new();
    for &(_, log, off) in &lay.segs {
        for _ in 0..2 + rng(&mut s) % 2 {
            let point: Vec<Gl2> = (0..log).map(|_| ext(&mut s)).collect();
            let value = mle(&laid.vec[off..off + (1usize << log)], &point);
            cl.push(Claim { log, offset: off, point, value });
        }
    }
    let n = lay.n;
    let (mut tiled, mut strips) = (0usize, 0usize);
    for (table, t) in tables() {
        let mut eng = CardEngine::with(t, Lay::Card);
        eng.cells(&st);
        let mut eng = eng.memory(Memory::All);
        for hold in [19, 18, 14, 11, 10, 2] {
            let j = n.saturating_sub(hold).clamp(1, lay.h);
            let (_, by_col) = by_column(&cl, Gl2::ONE, lay.h, lay.cols);
            for (c, segs) in by_col.iter().enumerate() {
                let d = ColumnUnits::new(segs, c << lay.h, j, 0);
                assert_eq!(d.units.len(), ColumnUnits::count(segs, j), "column {c} at J {j}: the units counted");
                tiled += d.units.iter().filter(|u| u.q > 0).count();
            }
            strips += usize::from(j >= 9);
            let (mut a, mut b) = (ctx(), ctx());
            let want = batch(&mut a, &src, &cl, true, hold);
            let got = eng.batch(&mut b, Which::Request, &src, &cl, false, hold);
            assert!(got == want, "the {table}'s table, hold {hold} (J {j}): the point or the value is not the CPU's");
            assert!(a.w.words == b.w.words, "the {table}'s table, hold {hold} (J {j}): the words are not the CPU's");
        }
    }
    println!("TILES units of several tiles {tiled}, batchings with strips {strips}");
    assert!(tiled > 0 && strips > 0, "units of several tiles and tables of more than 256 entries");
}
