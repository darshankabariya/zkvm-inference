//! Milestone M38: the classes at which a card holds a request's values (`tensor_model_prove::widths`). The table's
//! `pack` writes every value of a class as it is, counts the values outside it and writes those as zero: none is cut
//! short to fit, which would read back as another value. The readers of every function that takes a vector's code
//! read each class back (`widen`). An engine that holds the cells by form turns a value outside its class into a
//! problem of the witness, which names the segment, its domain's kind and its column. Each product's operands bound
//! on the table, from the cells it holds at their classes and from R's copy and side table, are product.rs's `bind`'s.
//! The host's table always, the card's too under the feature `cuda`. No security claim.
use core::ffi::c_void;

use intgemma3_model::{greedy as gemma3_greedy, Model as GModel};
use intgpt2_model::{greedy, Direct, Model};
use tensor_card::engine::{Buf, CardEngine, Lay, Memory};
use tensor_card::Table;
use tensor_model::circuit::{Circuit, Opd, Publics, Ref};
use tensor_model::desc::{gpt2_text, rotary_text};
use tensor_model::gpt2::Dims;
use tensor_model::kinds::Kind;
use tensor_model::rotary::{Form, Sizes as RSizes};
use tensor_model_prove::product::bind;
use tensor_model_prove::prover::Counts;
use tensor_model_prove::store::{Reader, Store};
use tensor_model_prove::widths::{classes, Class, Classes};
use tensor_model_prove::witness::{host_segments, prepare, prepare_with, sizes_of, tables_of, Counter, RData, Statement};
use tensor_verify::field::{Gl, Gl2, G};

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

/// Values at each class's ends and beyond them, some of no class but a whole element.
fn values() -> Vec<u64> {
    let el = |v: i64| Gl::from_i64(v).0;
    let mut v = vec![0, 1, el(-1), G - 1, 1 << 40, G - (1 << 40), 1 << 63];
    for c in Class::ALL {
        if let Some((lo, hi)) = c.range() {
            v.extend([el(lo), el(hi), el(lo - 1), el(hi + 1), el(lo / 2), el(hi / 3)]);
        }
    }
    v
}

#[test]
fn pack_writes_a_class_s_values_as_they_are_and_counts_the_others() {
    let _turn = turn();
    let v = values();
    let n = v.len();
    for (name, t) in tables() {
        for c in Class::ALL {
            let wide = Buf::of(t, &v);
            let mut narrow = Buf::new(t, (n * c.bytes()).div_ceil(8));
            let mut back = Buf::new(t, n);
            // SAFETY: `wide` holds n words, `narrow` n entries of the class, `back` n words.
            let bad = unsafe {
                let bad = (t.pack)(narrow.wm() as *mut c_void, wide.w(), c.code(), n as u64);
                (t.widen)(back.wm(), narrow.w() as *const c_void, c.code(), n as u64);
                bad
            };
            let want_bad = v.iter().filter(|&&x| !c.fits(x)).count() as u64;
            assert_eq!(bad, want_bad, "the {name}'s table, {c:?}: the values outside the class");
            let got = back.get(0, n);
            for (i, (&x, &y)) in v.iter().zip(&got).enumerate() {
                let want = if c.fits(x) { x } else { 0 };
                assert_eq!(y, want, "the {name}'s table, {c:?}: value {i}, {x:#x}, reads back as {y:#x}");
            }
        }
    }
}

/// A value of a segment of 16 bits moved up by 2^16: cut to 16 bits it would read back as the value it was, and the
/// witness would seem to hold. The engine that holds the cells by form reports it as a problem of the witness, with
/// the segment, its domain's kind and its column.
#[test]
fn a_value_outside_its_class_is_a_problem_of_the_witness_not_a_value_cut_short() {
    let _turn = turn();
    let path = format!("{}/tests/fixtures/synth-a.bin", root());
    let bytes = std::fs::read(&path).expect("a fixture");
    let im = Model::new(&bytes).expect("a valid fixture");
    let rd = RData::new(&bytes, &im, gpt2_text("synthetic", &sizes_of(&im.w.cfg).expect("sizes")).as_bytes()).expect("R");
    let prompt: Vec<u32> = (0..4).map(|k| ((7 * k + 3) % im.w.cfg.vocab) as u32).collect();
    let reply = greedy(&im, &prompt, 4, &mut Direct).expect("the greedy reply");
    let p = prepare(&im, &rd, &prompt, &reply).expect("the witness holds");
    let cl = classes(&p.tm);
    let circ = p.tm.circuit();
    let s = (0..p.cells.len())
        .find(|&s| cl.segs[s] == Class::U16 && p.cells.seg(s).iter().any(|x| x.0 != 0))
        .expect("a segment of 16 bits with a value that is not zero");
    let at = p.cells.seg(s).iter().position(|x| x.0 != 0).expect("a value");
    let moved = p.cells.seg(s)[at].0 + (1 << 16);
    let lens: Vec<usize> = (0..p.cells.len()).map(|k| p.cells.seg_len(k)).collect();
    let mut cells = Store::absent(&lens);
    for k in 0..lens.len() {
        let mut v = p.cells.seg(k).to_vec();
        if k == s {
            v[at] = Gl(moved);
        }
        cells.put(k, v);
    }
    let mut tokens = prompt.clone();
    tokens.extend(&reply);
    let pubs = Publics { input: &tokens, reply: &reply };
    let d = (0..circ.domains.len()).find(|&d| d != p.tm.exc()).expect("a domain");
    for (name, t) in tables() {
        let mut eng = CardEngine::with(t, Lay::Card).memory(Memory::All);
        eng.statement(&p.tm);
        eng.cells(&cells);
        let mut counts = Counts::new(p.tm.gelu_log(), p.tm.exp_log());
        let (cr, wr) = (Reader::store(&cells, &p.locs), rd.reader());
        eng.count(circ, d, &cr, &wr, &p.y, &pubs, &tables_of(&im), &mut counts);
        let why = counts.problems.first().unwrap_or_else(|| panic!("the {name}'s table: a problem of the witness"));
        assert!(why.starts_with(&cl.name(s)), "the {name}'s table: {why}");
        assert!(why.contains(&format!("the value {moved:#x} at {at} is outside the class U16")), "the {name}'s table: {why}");
        assert!(cl.name(s).contains("column") && cl.name(s).contains("of domain"), "{}", cl.name(s));
        // The engine held none of the cells: the CPU counts what it can.
        assert_eq!(eng.recounted, 0, "the {name}'s table");
    }
}

/// The sizes of a synthetic model of Gemma 3's integers from its file (tests/engine.rs, `gemma3_sizes`).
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

/// A point of `n` coordinates of the extension, the same at every run.
fn point(n: usize, seed: u64) -> Vec<Gl2> {
    (0..n as u64).map(|i| Gl2([(seed * 1_000_003 + 7919 * i + 17) % G, (seed * 999_983 + 104_729 * i + 3) % G])).collect()
}

/// Every product's operands bound on the table equal product.rs's `bind` of the CPU's witness at a point of the
/// output; returns how many operands were of each form: columns of the request, R's `int8` arrays, R's other
/// arrays, public.
fn same_bound(eng: &mut CardEngine, circ: &Circuit<Kind>, cl: &Classes, cr: &Reader, wr: &Reader, pubs: &Publics, what: &str) -> [usize; 4] {
    let mut forms = [0usize; 4];
    for (p, prod) in circ.products.iter().enumerate() {
        let out = point(circ.domains[prod.dom].n as usize, p as u64);
        let (a, b) = eng.bound_operands(circ, prod, &out, cr, wr, pubs);
        for (o, got) in [(&prod.a, &a), (&prod.b, &b)] {
            let want = bind(circ, o, prod.k, prod.nb(), &out, cr, wr, pubs);
            assert!(*got == want, "{what}: product {p}'s operand bound on the table is not the CPU's");
            match o {
                Opd::Pub { .. } => forms[3] += 1,
                Opd::Cols { parts, .. } => {
                    for &(r, _) in parts {
                        match r {
                            Ref::C(_) => forms[0] += 1,
                            Ref::W(_) => {
                                let seg = circ.col(r).boxes[0].seg;
                                forms[if cl.r[seg] == Class::I8 { 1 } else { 2 }] += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    forms
}

#[test]
fn the_operands_bound_on_the_table_are_the_cpus() {
    let _turn = turn();
    let mut forms = [0usize; 4];
    // GPT-2's template, its witness made by the table's maker (the host keeps none of the operands).
    for (file, p, r) in [("synth-a.bin", 4, 4), ("synth-b.bin", 8, 8)] {
        let bytes = std::fs::read(format!("{}/tests/fixtures/{file}", root())).expect("a fixture");
        let im = Model::new(&bytes).expect("a valid fixture");
        let rd = RData::new(&bytes, &im, gpt2_text("synthetic", &sizes_of(&im.w.cfg).expect("sizes")).as_bytes()).expect("R");
        let prompt: Vec<u32> = (0..p).map(|k| ((7 * k + 3) % im.w.cfg.vocab) as u32).collect();
        let reply = greedy(&im, &prompt, r, &mut Direct).expect("the greedy reply");
        let cpu = prepare(&im, &rd, &prompt, &reply).expect("the witness holds");
        let mut tokens = prompt.clone();
        tokens.extend(&reply);
        let pubs = Publics { input: &tokens, reply: &reply };
        let cl = classes(&cpu.tm);
        for (name, t) in tables() {
            let mut eng = CardEngine::with(t, Lay::Card).witness_on_table().memory(Memory::All);
            let mine = prepare_with(&im, &rd, &prompt, &reply, None, &mut eng).expect("the witness holds");
            assert!(eng.made_witness(), "the table made the witness");
            let circ = cpu.tm.circuit();
            let (cr, wr) = (Reader::store(&cpu.cells, &cpu.locs), rd.reader());
            let got = same_bound(&mut eng, circ, &cl, &cr, &wr, &pubs, &format!("the {name}'s table, {file}"));
            (0..4).for_each(|k| forms[k] += got[k]);
            // The host holds the small segments, the counts and the exceptions, and none of the operands' others.
            let here = host_segments(circ, 1 << 12, false);
            assert!((0..mine.cells.len()).all(|s| mine.cells.is_here(s) == here[s]), "the {name}'s table: what the host holds");
        }
    }
    // The rotated template, its witness the CPU's, held by the engine at its classes.
    let bytes = std::fs::read(format!("{}/tests/fixtures/gemma3-synth-a.bin", root())).expect("a fixture");
    let gm = GModel::new(&bytes).expect("a valid fixture");
    let desc = rotary_text("synthetic", &gemma3_sizes(&gm)).into_bytes();
    let rd = RData::gemma3(&bytes, &gm, &desc).expect("R");
    let prompt: Vec<u32> = (0..4).map(|k| ((5 * k + 1) % gm.w.cfg.vocab) as u32).collect();
    let reply = gemma3_greedy(&gm, &prompt, 4, &mut Direct).expect("the greedy reply");
    let cpu = tensor_model_prove::rotary::prepare(&gm, &rd, &prompt, &reply).expect("the witness holds");
    let mut tokens = prompt.clone();
    tokens.extend(&reply);
    let pubs = Publics { input: &tokens, reply: &reply };
    let cl = classes(&cpu.tm);
    for (name, t) in tables() {
        let mut eng = CardEngine::with(t, Lay::Card).memory(Memory::All);
        tensor_model_prove::rotary::prepare_with(&gm, &rd, &prompt, &reply, None, &mut eng).expect("the witness holds");
        let circ = cpu.tm.circuit();
        let (cr, wr) = (Reader::store(&cpu.cells, &cpu.locs), rd.reader());
        let got = same_bound(&mut eng, circ, &cl, &cr, &wr, &pubs, &format!("the {name}'s table, gemma3-synth-a"));
        (0..4).for_each(|k| forms[k] += got[k]);
    }
    println!("BOUND request {} r_int8 {} r_other {} public {}", forms[0], forms[1], forms[2], forms[3]);
    assert!(forms.iter().all(|&f| f > 0), "every form of operand bound: {forms:?}");
}

/// A weights file of `out/` kept for the life of the process, if it is there (its set-up script makes it).
fn weights(name: &str) -> Option<&'static [u8]> {
    match std::fs::read(format!("{}/out/{name}", root())) {
        Ok(b) => Some(Box::leak(b.into_boxed_slice())),
        Err(_) => {
            eprintln!("SKIP out/{name} is not here");
            None
        }
    }
}

/// R's copy, its side table and the weights file: the copy holds the file's int8 entries, the side table the
/// header's 16 words and every int32 entry, so that with the header's 64 bytes they are every byte of the file.
fn check_copy(name: &str, eng: &CardEngine, file_len: usize, side_want: Option<u64>) {
    let (copy, int8, side) = eng.r_held().expect("R's copy is made");
    println!("R_COPY {name} copy_bytes {copy} int8 {int8} side {side} file {file_len}");
    assert_eq!(64 + 4 * (side - 16) + int8, file_len as u64, "{name}: R's copy and side table are the file's bytes");
    if let Some(w) = side_want {
        assert_eq!(side, w, "{name}: the side table is the specification's int32 count and the header's 16 words");
    }
}

/// R of the real models, where their integer weights are (`scripts/m1-setup.sh`, `scripts/m10-setup.sh`,
/// `scripts/m30-setup.sh`), held as the memory of milestone M38 holds it, R's values read from the mapped file. The
/// side tables: GPT-2 124M's 1,131,252 int32 entries (SPEC-0003, section 5.2, at its sizes) and Gemma 3 270M's
/// 5,078,220 bytes of int32 arrays (SPEC-0004, section 5.2), each with the header's 16 words.
#[test]
fn r_s_copy_and_side_table_hold_the_weights_file() {
    let _turn = turn();
    let dims = Dims { log_t: 5, log_r: 4, log_e: 0 };
    if let Some(bytes) = weights("gpt2-int.bin") {
        let im: &'static Model = Box::leak(Box::new(Model::new(bytes).expect("GPT-2's integer weights")));
        let sizes = sizes_of(&im.w.cfg).expect("sizes");
        let rd = RData::mapped(bytes, im, gpt2_text("gpt2", &sizes).as_bytes()).expect("R");
        let tm = tensor_model::gpt2::model(sizes, dims);
        for (name, t) in tables() {
            let mut eng = CardEngine::with(t, Lay::Card).memory(Memory::All);
            eng.statement(&tm);
            eng.hold_r(tm.circuit(), &rd.reader());
            check_copy(&format!("gpt2-124m, the {name}'s table"), &eng, bytes.len(), Some(1_131_252 + 16));
        }
    }
    if let Some(bytes) = weights("gemma3-int.bin") {
        let gm: &'static GModel = Box::leak(Box::new(GModel::new(bytes).expect("Gemma 3's integer weights")));
        let sizes = gemma3_sizes(gm);
        let rd = RData::gemma3_mapped(bytes, gm, rotary_text("gemma3", &sizes).as_bytes()).expect("R");
        let tm = tensor_model::rotary::model(sizes, dims);
        for (name, t) in tables() {
            let mut eng = CardEngine::with(t, Lay::Card).memory(Memory::All);
            eng.statement(&tm);
            eng.hold_r(tm.circuit(), &rd.reader());
            check_copy(&format!("gemma-3-270m, the {name}'s table"), &eng, bytes.len(), Some(5_078_220 / 4 + 16));
        }
    }
}
