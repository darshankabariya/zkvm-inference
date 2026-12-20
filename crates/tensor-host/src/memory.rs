//! Milestone M32: the memory that a request's proof takes on a card, derived from the request's witness and the
//! circuit by the rules of the card's engine (crates/tensor-card/src/engine.rs, `CardEngine` with `Lay::Card`, the
//! default of `tensor card-prove`), for model/m32_memory.py. No card and no proof: the witness, a census of its
//! values, and the sizes of the buffers each pass makes.
//!
//! What the engine holds: a segment of the cells or of `R`, and a column, as 4-byte words when every element is a
//! 32-bit integer (`narrowed`: below 2^31, or at least g - 2^31), else as 8-byte words, in buffers of whole 8-byte
//! words, one at least; a domain's inputs as 8-byte words; an entry of the extension in 16 bytes. The phases, in
//! the prover's order: the witness's count (the cells and `R`'s segments held, a domain's inputs laid out), the
//! commitment of the request (the cells going as the columns come; the codewords of eight columns and the rows'
//! states), the lookup arguments (a tree's leaves and its layers), the zero-checks (a domain's inputs and the table
//! of the equality polynomial) and the values of the inputs' boxes, the batching and the openings (`R`'s columns
//! held for its own). The buffers the table makes itself (a card's encoder and its scratch memory, the encoder's
//! temporaries of an opening) are not the engine's and are not counted here; the count is of the engine's buffers,
//! which `tensor card-prove` measures as `bufs_peak_MB` (crates/tensor-card, `bufs_peak`).
//!
//! The witness is made on the CPU, in memory or, given a folder, in files mapped there (milestone M19): its values
//! are the card's witness's, as the proofs are the same word for word (crates/tensor-card/tests/engine.rs).
use std::time::Instant;

use sha2::{Digest as _, Sha256};
use tensor_full::terms::Shape;
use tensor_model::circuit::{live, others, Arg, At, Circuit, Col, Leaf, Opd, Reads, Ref, Src};
use tensor_model::desc::Template;
use tensor_model::kinds::Kind;
use tensor_model_prove::commit::{Columns, Segments};
use tensor_model_prove::product::slot_bits;
use tensor_model_prove::prover::{Counts, HOLD};
use tensor_model_prove::rotary as rot_w;
use tensor_model_prove::widths::{classes, Class};
use tensor_model_prove::witness::{prepare_in, Prepared, RData, Statement};
use tensor_verify::field::{Gl, G};

use crate::model::{checked_request, description, int_static, mb, piece_of, weights_of, Int};
use crate::peak_rss_bytes;

/// The engine's count's buffer of exceptions, in words (crates/tensor-card/src/engine.rs, `EXC_CAP`).
const EXC_CAP: usize = 1 << 22;
/// A box below this many entries has its value taken on the host (engine.rs, `SMALL_SEG`).
const SMALL_SEG: usize = 1 << 12;

/// `tensor model-memory WEIGHTS REQUEST PIECE [STORE]`: the witness of the request, then what the card's passes
/// hold at once, phase by phase, at a piece of 2^PIECE. With `STORE`, a folder, the witness's cells and the
/// products' outputs go to files there (as `tensor model-prove`'s).
pub fn memory_cmd(weights: &str, request_path: &str, piece: &str, store: Option<&str>) -> Result<(), String> {
    let piece = piece_of(piece)?;
    let desc = description()?;
    let w = weights_of(weights)?;
    let q = checked_request(w.bytes, request_path)?;
    let int = int_static(&w)?;
    let rd = int.r_data(&w, &desc)?;
    let store = store.map(std::path::Path::new);
    let start = Instant::now();
    let file = w.bytes.len() as u64;
    match int {
        Int::Gpt2(m) => census(&prepare_in(m, &rd, &q.prompt, &q.reply, store)?, &rd, piece, file, start),
        Int::Gemma3(m) => census(&rot_w::prepare_in(m, &rd, &q.prompt, &q.reply, store)?, &rd, piece, file, start),
        Int::Llama3(m) => census(&rot_w::prepare_llama_in(m, &rd, &q.prompt, &q.reply, store)?, &rd, piece, file, start),
    }
}

/// Whether an element is a 32-bit integer, as the card's `narrow` says (crates/tensor-card/ffi/host.cpp).
fn fits32(x: Gl) -> bool {
    x.0 < 1 << 31 || x.0 >= G - (1 << 31)
}

/// The bytes of a buffer of `words` words of 8 bytes (`Buf::new`: one word at least).
fn bytes(words: usize) -> u64 {
    8 * words.max(1) as u64
}

/// The bytes `CardEngine::hold` keeps for the vector `v`, and whether as 4-byte words.
fn held(v: &[Gl]) -> (u64, bool) {
    let narrow = v.iter().all(|&x| fits32(x));
    (bytes(if narrow { v.len().div_ceil(2) } else { v.len() }), narrow)
}

/// The most bytes held while the vectors of `sizes` (each its length and the bytes it is held in) are held one
/// after the other above `base`: each made wide, then narrowed, the wide one dropped if it is.
fn holding(base: u64, sizes: &[(usize, u64)]) -> u64 {
    let mut at = base;
    let mut most = base;
    for &(len, kept) in sizes {
        most = most.max(at + bytes(len) + bytes(len.div_ceil(2)));
        at += kept;
    }
    most
}

/// The variables an input of a domain is laid out over: those its map takes (`store::input`, `pub_places`), or
/// all the domain's for a product's output.
fn input_words(n: u32, s: &Src) -> usize {
    let vars = |map: &[At]| {
        let vs: Vec<u32> = map.iter().filter_map(|a| if let At::V(k) = *a { Some(k) } else { None }).collect();
        match (vs.iter().min(), vs.iter().max()) {
            (Some(lo), Some(hi)) => hi + 1 - lo,
            _ => 0,
        }
    };
    match s {
        Src::C(_, map) | Src::W(_, map) | Src::P(_, map) => 1usize << vars(map),
        Src::Y(_) => 1usize << n,
    }
}

/// The bytes of a domain's indicator laid out (prover.rs, `indicator`), 0 when every index is inside.
fn indicator_bytes(circ: &Circuit<Kind>, d: usize) -> u64 {
    let dom = &circ.domains[d];
    let vs: Vec<u32> = dom.inside.iter().flat_map(|(_, m)| m.iter().filter_map(|a| if let At::V(k) = *a { Some(k) } else { None })).collect();
    match (vs.iter().min(), vs.iter().max()) {
        (Some(lo), Some(hi)) => bytes(1usize << (hi + 1 - lo)),
        _ => 0,
    }
}

/// The bytes of domain `d`'s inputs that `need` names laid out in the card's memory, with its indicator (`lay_out`):
/// each other input a word.
fn inputs_bytes(circ: &Circuit<Kind>, d: usize, need: &[bool]) -> u64 {
    let dom = &circ.domains[d];
    let laid: u64 = dom.inputs.iter().zip(need).map(|(s, &nd)| if nd { bytes(input_words(dom.n, s)) } else { bytes(1) }).sum();
    laid + indicator_bytes(circ, d)
}

/// The batching's buffers above the columns held (engine.rs, `batch`): a column's weights and its folded values
/// while the first rounds stream the columns, then two vectors of the extension and their folds.
fn batch_bytes(n: u32, h: u32) -> u64 {
    let streamed = n.saturating_sub(HOLD).clamp(1, h);
    let len = 1usize << (n - streamed);
    let ext = |k: usize| bytes(2 * k);
    let streaming = ext(1 << h).max(ext(1 << (h - 1)) + bytes(1 << h) + bytes(1 << (h - 1)));
    let held = 2 * ext(len);
    streaming.max(held + bytes(1 << h) + bytes(1 << (h - 1)) + ext(1 << h.saturating_sub(streamed))).max(held + 2 * bytes(len))
}

/// An opening's buffers above the columns held (engine.rs, `open`): the combined column and its codeword, the table
/// of the equality polynomial, and the first folds of the two; then a column's codeword. With `pool`, also the
/// table's own buffers of the codeword of the combined column (card.cu, `cardd_encode2`: two halves and their
/// codewords), which a card's pool holds and the engine does not count.
fn open_bytes(h: u32, pool: bool) -> u64 {
    let nsz = 1usize << h;
    let folds = bytes(2 * nsz) + bytes(4 * nsz) + bytes(2 * nsz) + 2 * bytes(nsz);
    let encode2 = bytes(2 * nsz) + bytes(4 * nsz) + if pool { 2 * bytes(nsz) + 2 * bytes(2 * nsz) } else { 0 };
    folds.max(encode2).max(bytes(2 * nsz))
}

fn census<M: Statement>(p: &Prepared<M>, rd: &RData, piece: u32, file: u64, start: Instant) -> Result<(), String> {
    let witness_s = start.elapsed().as_secs_f64();
    let circ = p.tm.circuit();
    let t = p.prompt.len() + p.reply.len();
    let shapes = circ.shapes();
    let args = circ.args(&shapes, piece).ok_or_else(|| format!("a piece of 2^{piece} is below a lookup's leaves"))?;
    let start = Instant::now();

    // The request's cells, a segment each, as the witness hands them to the card (`Counter::cells`).
    let mut cells: Vec<(usize, u64)> = Vec::with_capacity(p.cells.len());
    let mut cells_narrow = 0usize;
    for s in 0..p.cells.len() {
        let v = p.cells.seg(s);
        let (b, narrow) = held(v);
        cells_narrow += narrow as usize;
        cells.push((v.len(), b));
        if s % 64 == 63 {
            p.cells.release();
        }
    }
    p.cells.release();
    let cells_bytes: u64 = cells.iter().map(|c| c.1).sum();
    // `R`'s segments, as the card holds them from the first domain that reads `R` (`weights_cells`).
    let wr = rd.reader();
    let mut r_cells: Vec<(usize, u64)> = Vec::with_capacity(circ.wsegs.len());
    let mut r_cells_narrow = 0usize;
    for s in 0..circ.wsegs.len() {
        let v = wr.seg_values(s);
        let (b, narrow) = held(&v);
        r_cells_narrow += narrow as usize;
        r_cells.push((v.len(), b));
    }
    let r_cells_bytes: u64 = r_cells.iter().map(|c| c.1).sum();
    // The request's columns, as the commitment makes them from the cells.
    let lay = circ.request_layout();
    let csrc = Segments::new(&p.cells, &lay);
    let cols: Vec<(u64, bool)> = (0..lay.cols).map(|c| held(&csrc.col(c))).collect();
    let cols_bytes: u64 = cols.iter().map(|c| c.0).sum();
    // `R`'s columns, as its opening holds them: laid out, or made from the weights file.
    let lay_r = circ.weights_layout();
    let r_cols: Vec<(u64, bool)> = match &rd.file {
        None => (0..lay_r.cols).map(|c| held(&rd.laid.vec[c << lay_r.h..(c + 1) << lay_r.h])).collect(),
        Some(f) => {
            assert_eq!((f.h(), f.cols()), (lay_r.h, lay_r.cols), "R's layout is the statement's");
            (0..lay_r.cols).map(|c| held(&f.col(c))).collect()
        }
    };
    let r_cols_bytes: u64 = r_cols.iter().map(|c| c.0).sum();
    let census_s = start.elapsed().as_secs_f64();

    // The count's buffers (`count_bufs`), held from the witness's first count to the end; the tables' values at
    // their rows' counts, which bound them.
    let counts = Counts::new(p.tm.gelu_log(), p.tm.exp_log());
    let counts_bytes = bytes(counts.range.len())
        + 2 * bytes(counts.gelu.len())
        + bytes(counts.small.len())
        + 2 * bytes(counts.exp.len())
        + bytes(EXC_CAP)
        + bytes(1)
        + bytes(counts.small.len() * tensor_full::small::WIDTH);
    // The cells' tables of places (`Cells::tables`): two words a piece and two a segment.
    let tables = 2 * bytes(2 * cells.len()) + 2 * bytes(2 * r_cells.len());

    // The witness's count: the cells held one segment at a time, then the count's buffers, `R`'s segments, and each
    // domain's inputs, all of them.
    let all_inputs = (0..circ.domains.len()).map(|d| inputs_bytes(circ, d, &vec![true; circ.domains[d].inputs.len()])).max().unwrap_or(0);
    let witness = holding(0, &cells)
        .max(holding(cells_bytes + counts_bytes, &r_cells))
        .max(cells_bytes + counts_bytes + r_cells_bytes + all_inputs)
        + tables;

    // The commitment: column by column, the column made wide then narrowed; a segment goes once its last entry is
    // in a column (a buffer of a word in its place).
    let h = lay.h;
    let fixed = bytes(2 << h) * lay.cols.min(8) as u64 + bytes(4 * (2usize << h));
    let (mut left, mut made, mut commit) = (cells_bytes, 0u64, 0u64);
    for (c, col) in cols.iter().enumerate() {
        let before = left;
        for &(s, from, _, n) in csrc.pieces(c).expect("a column's pieces") {
            if from + n == cells[s].0 {
                left = left - cells[s].1 + bytes(1);
            }
        }
        commit = commit.max(made + fixed + (before + bytes(1 << h)).max(left + bytes(1 << h) + bytes((1usize << h) / 2)));
        made += col.0;
    }
    let commit = commit + counts_bytes + r_cells_bytes + tables;
    let after = cols_bytes + counts_bytes + r_cells_bytes + tables;

    // The lookup arguments: the leaves (two vectors of the extension) and a domain's inputs that its lookups read,
    // then every layer of the tree at once.
    let (mut arg_most, mut arg_log) = (0u64, 0u32);
    for arg in &args {
        let tree = circ.tree_layout(arg, &shapes);
        let place = |leaf: Leaf| tree.segs.iter().any(|s| s.0 == leaf);
        let mut doms: Vec<usize> = Vec::new();
        for &(d, _) in &arg.looks {
            if doms.last() != Some(&d) {
                doms.push(d);
            }
        }
        let mut reads: Reads<Kind> = Reads::new();
        let mut laid = 0u64;
        for d in doms {
            let offs: Vec<bool> = (0..shapes[d].tables.len()).map(|l| place(Leaf::Look(d, l))).collect();
            let need = reads.needs(&circ.domains[d], &offs);
            laid = laid.max(inputs_bytes(circ, d, &need));
        }
        let leaves = 2 * bytes(2usize << tree.n);
        let layers: u64 = (0..=tree.n).map(|k| 2 * bytes(2usize << k)).sum();
        arg_most = arg_most.max((leaves + laid).max(layers));
        arg_log = arg_log.max(tree.n);
    }

    // The zero-checks: a domain's inputs, all of them, its indicator, and the table of the equality polynomial with
    // its first fold; then the values of its committed inputs' boxes, each a table of the equality polynomial over
    // its box.
    let (mut zero_most, mut zero_dom) = (0u64, 0usize);
    let mut boxes_most = 0u64;
    for (d, dom) in circ.domains.iter().enumerate() {
        let z = inputs_bytes(circ, d, &vec![true; dom.inputs.len()]) + bytes(2usize << dom.n) + bytes(1usize << dom.n);
        if z > zero_most {
            (zero_most, zero_dom) = (z, d);
        }
        for s in &dom.inputs {
            let col = match s {
                Src::C(c, map) => Some((&circ.ccols[*c], map)),
                Src::W(c, map) => Some((&circ.wcols[*c], map)),
                _ => None,
            };
            if let Some((col, map)) = col {
                for b in live(col, map) {
                    let n = 1usize << col.boxes[b].vars.len();
                    if n >= SMALL_SEG {
                        boxes_most = boxes_most.max(bytes(2 * n));
                    }
                }
            }
        }
    }

    // The batching and the openings: the request's, then `R`'s with its columns held, made one at a time.
    let request_end = |pool| batch_bytes(lay.n, lay.h).max(open_bytes(lay.h, pool));
    let r_sizes: Vec<(usize, u64)> = r_cols.iter().map(|c| (1usize << lay_r.h, c.0)).collect();
    let r_end = |pool| holding(0, &r_sizes).max(r_cols_bytes + batch_bytes(lay_r.n, lay_r.h).max(open_bytes(lay_r.h, pool)));

    // Each phase: the engine's buffers, and with the table's own buffers that a card's pool holds.
    let phases = [
        ("witness", witness, witness, String::new()),
        ("commitment", commit, commit, String::new()),
        ("arguments", after + arg_most, after + arg_most, format!(" tree_log={arg_log}")),
        ("zero_checks", after + zero_most, after + zero_most, format!(" domain=\"{}\"", circ.domains[zero_dom].name)),
        ("box_values", after + boxes_most, after + boxes_most, String::new()),
        ("request_opening", after + request_end(false), after + request_end(true), String::new()),
        ("R_opening", after + r_end(false), after + r_end(true), String::new()),
    ];
    for (name, b, pool, more) in &phases {
        println!("RESULT memory_phase T={t} piece={piece} phase={name} bytes={b} MB={:.0} pool_bytes={pool} pool_MB={:.0}{more}", mb(*b), mb(*pool));
    }
    let (peak_phase, peak) = phases.iter().map(|(n, b, _, _)| (*n, *b)).max_by_key(|x| x.1).expect("phases");
    let (pool_phase, pool_peak) = phases.iter().map(|(n, _, b, _)| (*n, *b)).max_by_key(|x| x.1).expect("phases");
    let narrow_cols = cols.iter().filter(|c| c.1).count();
    let narrow_r_cols = r_cols.iter().filter(|c| c.1).count();
    println!(
        "RESULT memory_census T={t} piece={piece} witness_s={witness_s:.3} census_s={census_s:.3} store={} cells_elements={} outputs_elements={} cells_segments={} cells_segments_narrow={cells_narrow} cells_bytes={cells_bytes} request_log_n={} request_h={} request_columns={} request_columns_narrow={narrow_cols} request_columns_bytes={cols_bytes} r_segments={} r_segments_narrow={r_cells_narrow} r_cells_bytes={r_cells_bytes} r_log_n={} r_h={} r_columns={} r_columns_narrow={narrow_r_cols} r_columns_bytes={r_cols_bytes} counts_bytes={counts_bytes} arguments={} R_values={} file_bytes={file} peak_rss_MB={:.1}",
        if p.cells.is_mapped() { "mapped" } else { "memory" },
        p.cells.elements(),
        p.y.elements(),
        cells.len(),
        lay.n,
        lay.h,
        lay.cols,
        r_cells.len(),
        lay_r.n,
        lay_r.h,
        lay_r.cols,
        args.len(),
        if rd.from_the_file() { "file" } else { "memory" },
        mb(peak_rss_bytes()),
    );
    println!(
        "RESULT memory_peak T={t} piece={piece} bytes={peak} MB={:.0} phase={peak_phase} pool_bytes={pool_peak} pool_MB={:.0} pool_phase={pool_phase}",
        mb(peak),
        mb(pool_peak)
    );
    Ok(())
}

// Milestone M38: the census by form.

/// The pieces of the trees when `CARD_TREES_PIECE` is not given (crates/tensor-card/src/trees.rs, `PIECE`).
const TREES_PIECE: u32 = 22;
/// The exceptions' log when no record gives the request's: the most a proof may name (`tensor model-sizes`, `LOG_E`).
const LOG_E_CAP: u32 = 20;
/// The engine's first room for the exceptions it keeps from domain to domain (engine.rs, `Totals`), in words.
const TOTALS_EXC: usize = 1 << 16;
/// The low variables of the tables of `R`'s rows (engine.rs, `r_rows`).
const ROWS_LO: u32 = 16;

/// How many blocks the census holds: every one (the engine's `Memory::All`), or N (the engine's `Memory::Blocks`,
/// milestone M38's second part): the blocks before the N-th stay, and one block of the others at a time is held, made
/// again where a pass reads it. The card makes GPT-2's blocks again only: for the rotated template the setting N is
/// projected, its blocks' weights counted from its sizes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Setting {
    All,
    Blocks(usize),
}

impl Setting {
    fn word(self) -> String {
        match self {
            Setting::All => "all".into(),
            Setting::Blocks(n) => n.to_string(),
        }
    }
}

/// The highest of the bytes held, as buffers come and go in the engine's order.
#[derive(Default)]
struct Sim {
    now: u64,
    most: u64,
}

impl Sim {
    fn add(&mut self, b: u64) -> u64 {
        self.now += b;
        self.most = self.most.max(self.now);
        b
    }
    fn sub(&mut self, b: u64) {
        self.now -= b;
    }
    /// `b` held a moment, then gone.
    fn brief(&mut self, b: u64) {
        self.most = self.most.max(self.now + b);
    }
}

/// A segment of `len` elements at `class` in the table's memory (engine.rs, `Col::packed`): a whole word a value
/// at `W64`.
fn packed(len: usize, class: Class) -> u64 {
    if class == Class::W64 {
        bytes(len)
    } else {
        bytes((len * class.bytes()).div_ceil(8))
    }
}

/// A tree of 2^k leaves kept in the table's memory, in pieces of at most 2^piece leaves and their top (trees.rs,
/// `TableTree`).
fn table_tree(k: u32, piece: u32) -> u64 {
    let p = piece.min(k);
    let n = 1usize << (k - p);
    n as u64 * bytes(4 * (2usize << p)) + bytes(4 * (2usize << (k - p)))
}

/// The claims a proof leaves on the request's commitment and on `R`'s, each the segment it is on, from the statement
/// alone: the prover's order (prover.rs; tensor-model's `Claims`): each domain's zero-check and the sumchecks of its
/// cut lookups, the products' operands, the tables' sides.
pub(crate) fn claimed(circ: &Circuit<Kind>, args: &[Arg], shapes: &[Shape]) -> (Vec<usize>, Vec<usize>) {
    let (mut on_c, mut on_r) = (Vec::new(), Vec::new());
    let mut put = |is_c: bool, col: &Col, boxes: &[usize]| {
        let to = if is_c { &mut on_c } else { &mut on_r };
        to.extend(boxes.iter().map(|&b| col.boxes[b].seg));
    };
    let more = others(args, circ.domains.len());
    let mut reads: Reads<Kind> = Reads::new();
    for (d, dom) in circ.domains.iter().enumerate() {
        let mut sums: Vec<Vec<bool>> = vec![vec![true; dom.inputs.len()]];
        for (_, ls) in &more[d] {
            let mut held = vec![false; shapes[d].tables.len()];
            for &l in ls {
                held[l] = true;
            }
            sums.push(reads.needs(dom, &held));
        }
        for need in &sums {
            for (s, _) in dom.inputs.iter().zip(need).filter(|(_, &n)| n) {
                match s {
                    Src::C(c, map) => put(true, &circ.ccols[*c], &live(&circ.ccols[*c], map)),
                    Src::W(c, map) => put(false, &circ.wcols[*c], &live(&circ.wcols[*c], map)),
                    Src::Y(_) | Src::P(..) => {}
                }
            }
        }
    }
    for prod in &circ.products {
        for o in [&prod.a, &prod.b] {
            if let Opd::Cols { parts, .. } = o {
                for (&(r, _), boxes) in parts.iter().zip(circ.opd_boxes(o)) {
                    put(matches!(r, Ref::C(_)), circ.col(r), &boxes);
                }
            }
        }
    }
    for &c in &circ.sides.counts {
        put(true, &circ.ccols[c], &[0]);
    }
    for w in [circ.sides.gelu, circ.sides.exp] {
        let all: Vec<usize> = (0..circ.wcols[w].boxes.len()).collect();
        put(false, &circ.wcols[w], &all);
    }
    for &c in &circ.sides.exc {
        put(true, &circ.ccols[c], &[0]);
    }
    (on_c, on_r)
}

/// The units of the claims' tables of a batching (engine.rs, `claim_tables`): a claim on a segment of at least 2^j
/// entries is one; the claims on shorter segments share a unit a block of 2^j entries of a column.
fn units(claims: &[usize], lay: &tensor_verify::layout::Layout<usize>, j: u32) -> usize {
    let mut at = vec![(0u32, 0usize); lay.segs.len()];
    for &(s, log, off) in &lay.segs {
        at[s] = (log, off);
    }
    let mut long = 0usize;
    let mut blocks = std::collections::BTreeSet::new();
    for &s in claims {
        let (log, off) = at[s];
        if log >= j {
            long += 1;
        } else {
            blocks.insert((off >> lay.h, (off & ((1usize << lay.h) - 1)) >> j));
        }
    }
    long + blocks.len()
}

/// The most bytes that a column's claims' tables need beside the column (engine.rs, `ColumnUnits`, milestone M41): its
/// units, claims, coordinates and tiles as words, two tables of the equality polynomial for each unit, and each tile's
/// sums, 2^j entries of the extension. A claim on a segment of 2^log entries, at least 2^j: one unit, two tables of
/// 2^(k/2) and 2^(k - k/2) entries (k = log - j), 2^q tiles (q = log - max(16, j + 8), between 0 and k). The claims on
/// shorter segments: one unit and one tile a block of 2^j entries of a column, tables of one entry each.
fn column_form(claims: &[usize], lay: &tensor_verify::layout::Layout<usize>, j: u32) -> u64 {
    let tile_log = (j + 8).max(16);
    let mut at = vec![(0u32, 0usize); lay.segs.len()];
    for &(s, log, off) in &lay.segs {
        at[s] = (log, off);
    }
    // Each column's units, claims, coordinates, tiles and tables' entries.
    let mut cols: std::collections::BTreeMap<usize, [usize; 5]> = std::collections::BTreeMap::new();
    let mut blocks = std::collections::BTreeSet::new();
    for &s in claims {
        let (log, off) = at[s];
        let c = cols.entry(off >> lay.h).or_default();
        c[1] += 1;
        c[2] += log as usize;
        if log >= j {
            let k = log - j;
            c[0] += 1;
            c[3] += 1usize << log.saturating_sub(tile_log).min(k);
            c[4] += (1usize << (k / 2)) + (1usize << (k - k / 2));
        } else if blocks.insert((off >> lay.h, (off & ((1usize << lay.h) - 1)) >> j)) {
            c[0] += 1;
            c[3] += 1;
            c[4] += 2;
        }
    }
    cols.values()
        .map(|&[u, cl, co, t, tab]| bytes(7 * u + 4 * cl + 2 * co + t.div_ceil(2)) + bytes(2 * tab) + bytes(2 * (t << j)))
        .max()
        .unwrap_or(0)
}

/// A batching's most bytes above what is held (engine.rs, `batch` under the memory of M38): the claims' tables and
/// their streamed rounds (pass 1; since milestone M41 a column at a time, its claims' tables beside it, `column_form`),
/// then each column made again and folded into two vectors of 2^(n - J) entries of the extension, and their rounds
/// (pass 2).
fn batch_form(n: u32, h: u32, units: usize, column: u64) -> u64 {
    let j = n.saturating_sub(HOLD).clamp(1, h);
    let (per, len) = (units << j, 1usize << (n - j));
    let tables = 2 * bytes(2 * per);
    let pass1 = (tables + bytes(1 << h) + column).max(tables + 2 * bytes(per));
    let vv = 2 * bytes(2 * len);
    let pass2 = (vv + bytes(1 << h) + bytes(1 << h) + bytes(1 << (h - 1)) + bytes(2 << (h - j))).max(vv + 2 * bytes(len));
    pass1.max(pass2)
}

/// An opening's most bytes above what is held (engine.rs, `open` under the memory of M38), followed buffer by buffer:
/// the combined column (from each column made again, or from `R`'s copy), its codeword and the table of the equality
/// polynomial; each fold, with its tree kept in the table's memory when the trees are the table's; then the queried
/// rows: each column made again and encoded, or `R`'s by int8 products.
fn open_form(h: u32, cols: usize, from_copy: bool, trees: Option<u32>) -> u64 {
    let nsz = 1usize << h;
    let mut m = Sim::default();
    let mut g = m.add(bytes(2 * nsz));
    if !from_copy {
        m.brief(bytes(nsz));
    }
    let mut layer = m.add(bytes(4 * nsz));
    let mut eqt = m.add(bytes(2 * nsz));
    let (mut len, mut llen) = (nsz, 2 * nsz);
    let mut kept = 0u64;
    for k in 0..h {
        let (g2, e2) = (m.add(bytes(len)), m.add(bytes(len)));
        m.sub(g + eqt);
        (g, eqt) = (g2, e2);
        len /= 2;
        let half = llen / 2;
        let next = m.add(bytes(2 * half));
        match trees {
            Some(piece) if k + 1 < h => {
                let tree = m.add(table_tree((half / 2).trailing_zeros(), piece));
                let copy = m.add(bytes(2 * half));
                m.sub(layer);
                layer = copy;
                kept += next + tree;
            }
            _ => {
                m.sub(layer);
                layer = next;
            }
        }
        llen = half;
    }
    m.sub(g + eqt + layer);
    let rows = if from_copy {
        let (nq, lo) = (tensor_verify::layout::QUERIES, (h - 1).min(ROWS_LO));
        2 * bytes(nq << lo) + bytes(nq << (h - 1 - lo)) + bytes(2 * cols * nq) + bytes(1)
    } else {
        bytes(2 * nsz) + bytes(nsz)
    };
    m.brief(rows);
    debug_assert_eq!(m.now, kept);
    m.most
}

/// `tensor model-memory-form TOKENS REPLY PIECE [all|N]` (milestone M38): what the card engine's buffers hold at once
/// under the memory of M38 (crates/tensor-card/src/engine.rs, `Memory`), phase by phase, for the model `DESCRIPTION`
/// names on a request of TOKENS tokens, REPLY of them the reply, at a piece of 2^PIECE: from the statement alone, no
/// witness and no weights. Each cell at its class by form (`tensor_model_prove::widths`), `R` as its int8 copy and its
/// side table, the products' operands bound on the card, the counts kept there through the witness. `all` holds
/// every block, as the engine's `Memory::All` does; N holds N blocks and makes each other block again where it is
/// read (GPT-2's template since M38's second part and Llama 3's form since milestone M39, with `CARD_WITNESS=card`;
/// otherwise projected). `CARD_WITNESS`, `CARD_TREES` and `CARD_TREES_PIECE` are read as
/// `tensor card-prove` reads them; `LOG_E` is the request's exceptions' log from its record, and without it the
/// census takes the most a proof may name and says so. The buffers the table makes itself (a card's encoder and its
/// scratch memory) are not the engine's and are not counted, as in [`memory_cmd`]. `CARD_SP1` (milestone M40) is read
/// as `tensor card-session` reads it: the line `form_order` gives what the engine holds while SP1's server runs.
pub fn form_cmd(tokens: &str, reply: &str, piece: &str, setting: &str) -> Result<(), String> {
    let pow2 = |s: &str| s.parse::<usize>().ok().filter(|n| n.is_power_of_two()).ok_or_else(|| format!("{s}: a power of two"));
    let (tn, rn) = (pow2(tokens)?, pow2(reply)?);
    if rn >= tn {
        return Err(format!("a reply of {rn} tokens in a request of {tn}: the prompt has one at least"));
    }
    let piece = piece_of(piece)?;
    let setting = match setting {
        "all" => Setting::All,
        v => Setting::Blocks(v.parse::<usize>().ok().filter(|&n| n >= 1).ok_or_else(|| format!("{v}: all or a number of blocks"))?),
    };
    let card_witness = match std::env::var("CARD_WITNESS").as_deref() {
        Err(_) | Ok("cpu") => false,
        Ok("card") => true,
        Ok(v) => return Err(format!("CARD_WITNESS={v}: card or cpu")),
    };
    let trees = match std::env::var("CARD_TREES").as_deref() {
        Err(_) | Ok("cpu") => None,
        Ok("card") => Some(match std::env::var("CARD_TREES_PIECE") {
            Err(_) => TREES_PIECE,
            Ok(v) => v.parse::<u32>().ok().filter(|&k| k <= 30).ok_or_else(|| format!("CARD_TREES_PIECE={v}: a power of two from 0 to 30"))?,
        }),
        Ok(v) => return Err(format!("CARD_TREES={v}: card or cpu")),
    };
    let (log_e, log_e_from) = match std::env::var("LOG_E") {
        Ok(v) => (v.parse::<u32>().ok().filter(|&e| e <= LOG_E_CAP).ok_or_else(|| format!("LOG_E={v}: a number from 0 to {LOG_E_CAP}"))?, "record"),
        Err(_) => (LOG_E_CAP, "cap"),
    };
    let sp1 = sp1_of()?;
    let desc = description()?;
    let template = tensor_model::desc::Desc::parse(&desc).and_then(|d| d.template())?;
    let dims = tensor_model::gpt2::Dims { log_t: tn.trailing_zeros(), log_r: rn.trailing_zeros(), log_e };
    let run = Form { tn, rn, piece, setting, card_witness, trees, log_e, log_e_from, desc_sha: crate::hex(&Sha256::digest(&desc)), sp1 };
    match template {
        Template::Gpt2(s) => {
            if dims.log_t > s.max_log_t() {
                return Err(format!("{tn} tokens: above the model's {}", 1usize << s.max_log_t()));
            }
            // The card's witness keeps two of GPT-2's products' outputs a word of 8 bytes an entry (tensor-card's
            // `witness.rs`, the head): the rows' sums and their tops.
            let m = tensor_model::gpt2::model(s, dims);
            let wide = [m.at.ysum, m.at.top];
            // A block that goes keeps its weights on the card (tensor-card's `LayerBufs`, each buffer whole words of 8
            // bytes) and the stream before it, a 32-bit word an entry.
            let (d, f, h) = (s.d, s.f, s.heads);
            let layer = 4 * bytes4(d) + 3 * bytes1(d * d) + 6 * bytes4(d) + 2 * bytes4(h) + bytes1(d * d) + 2 * bytes4(d)
                + bytes1(d * f) + 2 * bytes4(f) + bytes1(f * d) + 2 * bytes4(d);
            // Each domain's part as the engine finds it (`Again`), the exceptions' none (`usize::MAX`); each segment's,
            // the layout's, which must be the witness's `owners`.
            let (circ, n_layer) = (&m.circuit, s.n_layer);
            let homes: Vec<usize> = (0..circ.domains.len())
                .map(|d| {
                    if d == m.at.exc {
                        usize::MAX
                    } else if d == m.at.emb_row || d == m.at.embed {
                        0
                    } else if let Some(l) = m.at.blocks.iter().position(|b| b.contains(&d)) {
                        1 + l
                    } else {
                        n_layer + 1
                    }
                })
                .collect();
            let owner = tensor_model_prove::witness::owners(&m, n_layer + 2);
            for (i, w) in circ.parts.windows(2).enumerate().take(n_layer + 2) {
                if let Some(s) = (w[0]..w[1]).find(|&s| owner[s] != Some(i)) {
                    return Err(format!("segment {s}: of part {i} in the layout, of {:?} in the witness", owner[s]));
                }
            }
            form(&m, &run, &wide, layer + bytes4(tn * d), Some(&homes))
        }
        Template::Rotary(s) => {
            if card_witness && !s.llama() {
                return Err("CARD_WITNESS=card: the table makes the witness of GPT-2's template and of Llama 3's form only".into());
            }
            if dims.log_t > s.max_log_t() {
                return Err(format!("{tn} tokens: above the model's {}", 1usize << s.max_log_t()));
            }
            let m = tensor_model::rotary::model(s, dims);
            if !card_witness {
                // Projected: without the table's witness the card makes no rotated block again. A block that goes keeps
                // the stream before it; its weights are read from R's int8 copy, which the card holds already, and not
                // kept twice.
                return form(&m, &run, &[], bytes4(tn * s.d), None);
            }
            // Milestone M39: the card's witness of Llama 3's form (tensor-card's `lwitness.rs`) keeps three kinds of its
            // products' outputs a word of 8 bytes an entry: each block's two of ATTN_M at the queries' and the keys'
            // places, and the head's tops.
            let mut wide: Vec<usize> = m.at.bprod.iter().flat_map(|b| [b[tensor_model::rotary::rp::MQ], b[tensor_model::rotary::rp::MK]]).collect();
            wide.push(m.at.top);
            // A block that goes keeps its weights on the card (tensor-card's `LLayer`, each buffer whole words of 8
            // bytes, each matrix's rows and entries to multiples of 16) and the stream before it, a 32-bit word an entry.
            let r16 = |x: usize| x.div_ceil(16) * 16;
            let (d, f, dh, h, g) = (s.d, s.f, s.dh, s.heads, s.kv_heads);
            let r1 = (h + 2 * g) * dh;
            let layer = bytes4(d) + bytes1(r16(r1) * r16(d)) + bytes4(r1) + 3 * bytes4(h) + bytes4(g) + bytes1(r16(d) * r16(h * dh))
                + bytes4(d) + bytes4(d) + bytes1(r16(2 * f) * r16(d)) + 2 * bytes4(f) + bytes1(r16(d) * r16(f)) + bytes4(d);
            let (circ, n_layer) = (&m.circuit, s.n_layer);
            let homes: Vec<usize> = (0..circ.domains.len())
                .map(|dm| {
                    if dm == m.at.exc {
                        usize::MAX
                    } else if dm == m.at.emb_row || dm == m.at.embed {
                        0
                    } else if let Some(l) = m.at.blocks.iter().position(|b| b.contains(&dm)) {
                        1 + l
                    } else {
                        n_layer + 1
                    }
                })
                .collect();
            let owner = tensor_model_prove::rotary::owners(&m, n_layer + 2);
            for (i, w) in circ.parts.windows(2).enumerate().take(n_layer + 2) {
                if let Some(sg) = (w[0]..w[1]).find(|&sg| owner[sg] != Some(i)) {
                    return Err(format!("segment {sg}: of part {i} in the layout, of {:?} in the witness", owner[sg]));
                }
            }
            form(&m, &run, &wide, layer + bytes4(tn * d), Some(&homes))
        }
    }
}

/// What [`form_cmd`] was asked.
struct Form {
    tn: usize,
    rn: usize,
    piece: u32,
    setting: Setting,
    card_witness: bool,
    trees: Option<u32>,
    log_e: u32,
    log_e_from: &'static str,
    desc_sha: String,
    /// The session's order (milestone M40, `CARD_SP1`).
    sp1: Sp1,
}

fn form<M: Statement>(tm: &M, run: &Form, wide_ys: &[usize], keep_a_block: u64, homes: Option<&[usize]>) -> Result<(), String> {
    let circ = tm.circuit();
    let cl = classes(tm);
    let shapes = circ.shapes();
    let args = circ.args(&shapes, run.piece).ok_or_else(|| format!("a piece of 2^{} is below a lookup's leaves", run.piece))?;
    let (lay, lay_r) = (circ.request_layout(), circ.weights_layout());
    let (t, piece) = (run.tn, run.piece);
    let (pre, setting) = (format!("T={t} R={} piece={piece}", run.rn), run.setting.word());

    // The cells, each segment at its class, by part: the embedding, the blocks, the head, the tables.
    let n_segs = circ.segs.len();
    let len = |s: usize| 1usize << circ.segs[s].log;
    let n_layer = tm.n_layer();
    if circ.parts.len() != n_layer + 3 || circ.parts[0] != 0 {
        return Err(format!("{} parts for {n_layer} blocks: the census reads the embedding, the blocks, the head and the tables", circ.parts.len()));
    }
    let part_of: Vec<std::ops::Range<usize>> = (0..circ.parts.len()).map(|i| circ.parts[i]..circ.parts.get(i + 1).copied().unwrap_or(n_segs)).collect();
    let seg_bytes: Vec<u64> = (0..n_segs).map(|s| packed(len(s), cl.segs[s])).collect();
    let part_bytes: Vec<u64> = part_of.iter().map(|r| r.clone().map(|s| seg_bytes[s]).sum()).collect();
    let cells_bytes: u64 = seg_bytes.iter().sum();
    let elements: usize = (0..n_segs).map(len).sum();
    for class in Class::ALL {
        let of: Vec<usize> = (0..n_segs).filter(|&s| cl.segs[s] == class).collect();
        let (e, b): (usize, u64) = (of.iter().map(|&s| len(s)).sum(), of.iter().map(|&s| seg_bytes[s]).sum());
        println!("RESULT form_cells {pre} class={class:?} segments={} elements={e} bytes={b}", of.len());
    }
    // A part made a second time, and the first time by the table: its segments wide, a word an element (the card's
    // witness, `Sheet`), then packed one at a time; by the CPU, a segment at a time to the card and packed there.
    let remake = |r: &std::ops::Range<usize>| -> u64 {
        let narrow = r.clone().map(|s| seg_bytes[s]).max().unwrap_or(0);
        if run.card_witness {
            r.clone().map(|s| bytes(len(s))).sum::<u64>() + narrow
        } else {
            part_bytes_of(r, &seg_bytes) + r.clone().map(|s| bytes(len(s))).max().unwrap_or(0)
        }
    };
    // The setting N (crates/tensor-card's engine, `Again`): block k goes when N <= k; a segment of a block that goes
    // stays where a domain or a product of another part reads it, and so does a product's output; the others are
    // held one block at a time (the slot), and made again where a pass reads them. A domain's part is the engine's
    // (`homes`, GPT-2's template) or that of the columns it writes; a product's, its domain's; the exceptions' domain
    // (`usize::MAX`) reads no block's segment.
    let blocks: Vec<usize> = (1..=n_layer).collect();
    let goes = |k: usize| matches!(run.setting, Setting::Blocks(n) if n < n_layer && k >= n && k <= n_layer);
    let mut part_of_seg = vec![0usize; n_segs];
    for (i, r) in part_of.iter().enumerate() {
        for s in r.clone() {
            part_of_seg[s] = i;
        }
    }
    let home: Vec<usize> = match homes {
        Some(h) => h.to_vec(),
        None => (0..circ.domains.len())
            .map(|d| tm.cols()[d].iter().find_map(|&c| circ.ccols[c].boxes.first()).map_or(n_layer + 1, |b| part_of_seg[b.seg]))
            .collect(),
    };
    let y_home: Vec<usize> = circ.products.iter().map(|p| home[p.dom]).collect();
    let (mut kept, mut y_kept) = (vec![false; n_segs], vec![false; circ.products.len()]);
    let read = |c: usize, h: usize, kept: &mut Vec<bool>| {
        for b in &circ.ccols[c].boxes {
            if part_of_seg[b.seg] != h {
                kept[b.seg] = true;
            }
        }
    };
    for (d, dom) in circ.domains.iter().enumerate().filter(|(d, _)| home[*d] != usize::MAX) {
        for src in &dom.inputs {
            match src {
                Src::C(c, _) => read(*c, home[d], &mut kept),
                Src::Y(p) if y_home[*p] != home[d] => y_kept[*p] = true,
                _ => {}
            }
        }
    }
    for (p, prod) in circ.products.iter().enumerate() {
        for o in [&prod.a, &prod.b] {
            if let Opd::Cols { parts: ps, .. } = o {
                for &(r, _) in ps {
                    if let Ref::C(c) = r {
                        read(c, y_home[p], &mut kept);
                    }
                }
            }
        }
    }
    let going: Vec<usize> = blocks.iter().copied().filter(|&k| goes(k)).collect();
    let stay: u64 = (0..n_segs).filter(|&s| !goes(part_of_seg[s]) || kept[s]).map(|s| seg_bytes[s]).sum();
    let slot_of = |k: usize| part_of[k].clone().filter(|&s| !kept[s]).map(|s| seg_bytes[s]).sum::<u64>();
    let slot = going.iter().map(|&k| slot_of(k)).max().unwrap_or(0);
    let held_cells = stay + slot;
    // A block made again: the slot left first, then the block made as at the first making.
    let again = going.iter().map(|&k| remake(&part_of[k])).max().unwrap_or(0).saturating_sub(slot);
    // What each block that goes keeps on the card to be made again: its weights and the stream before it.
    let keep = going.len() as u64 * keep_a_block;
    // The products' outputs, signed words of 4 bytes but those of `wide_ys`, when the table makes the witness
    // (milestone M36), to the batching: those of a block that goes held with it, in the slot.
    let y_len = |p: usize| 1usize << circ.domains[circ.products[p].dom].n;
    let y_bytes = |p: usize| if !run.card_witness { 0 } else if wide_ys.contains(&p) { bytes(y_len(p)) } else { bytes(y_len(p).div_ceil(2)) };
    let n_prods = circ.products.len();
    let ys_slot = going.iter().map(|&k| (0..n_prods).filter(|&p| y_home[p] == k && !y_kept[p]).map(y_bytes).sum::<u64>()).max().unwrap_or(0);
    let ys: u64 = (0..n_prods).filter(|&p| !goes(y_home[p]) || y_kept[p]).map(y_bytes).sum::<u64>() + ys_slot;
    let kept_bytes: u64 = (0..n_segs).filter(|&s| goes(part_of_seg[s]) && kept[s]).map(|s| seg_bytes[s]).sum();
    // R: its int8 copy, a byte an entry of its columns, and its side table, each other segment at its class.
    let r_copy = lay_r.cols as u64 * bytes((1usize << lay_r.h).div_ceil(8));
    let side: Vec<usize> = (0..circ.wsegs.len()).filter(|&s| cl.r[s] != Class::I8).collect();
    let r_side: u64 = side.iter().map(|&s| packed(1usize << circ.wsegs[s].log, cl.r[s])).sum();
    let side_elements: usize = side.iter().map(|&s| 1usize << circ.wsegs[s].log).sum();
    // The count's buffers (`count_bufs`), and the totals kept from domain to domain to the end of the witness.
    let counts = Counts::new(tm.gelu_log(), tm.exp_log());
    let count_bufs = bytes(counts.range.len())
        + 2 * bytes(counts.gelu.len())
        + bytes(counts.small.len())
        + 2 * bytes(counts.exp.len())
        + bytes(EXC_CAP)
        + bytes(1)
        + bytes(counts.small.len() * tensor_full::small::WIDTH);
    let totals = bytes(counts.range.len()) + bytes(counts.gelu.len()) + bytes(counts.small.len()) + bytes(counts.exp.len()) + bytes(TOTALS_EXC.max(2usize << run.log_e));
    // The cells' tables of places, two words a piece and two a segment (as `memory_cmd` counts them).
    let tables = 2 * bytes(2 * n_segs) + 2 * bytes(2 * circ.wsegs.len());
    let all_inputs = (0..circ.domains.len()).map(|d| inputs_bytes(circ, d, &vec![true; circ.domains[d].inputs.len()])).max().unwrap_or(0);

    // The witness: its cells made (by the table a part at a time, each wide until it is packed; by the CPU, then sent
    // a segment at a time), then counted, domain by domain, with R's copy made at the first domain that reads R.
    let first = if run.card_witness {
        let resident = |i: usize| if goes(i) { slot } else { part_bytes[i] };
        let each = (0..part_of.len()).map(|i| held_cells.saturating_sub(resident(i).min(held_cells)) + remake(&part_of[i])).max().unwrap_or(0);
        each + ys + keep
    } else {
        held_cells + (0..n_segs).map(|s| bytes(len(s))).max().unwrap_or(0) + keep
    };
    let held = held_cells + ys + r_copy + r_side + count_bufs + tables + keep;
    let witness = first.max(held + totals + all_inputs + again);

    // The commitment: the rows' states, eight codewords, a column made wide from the cells; then the trees a piece
    // at a time.
    let (h, size) = (lay.h, 2usize << lay.h);
    let states = bytes(4 * size);
    let codewords = bytes(size) * lay.cols.min(8) as u64;
    let tree = run.trees.map_or(0, |p| bytes(4 * (2usize << p.min(lay.h + 1))));
    let commit = held + again + (states + codewords + bytes(1 << h)).max(states + tree);

    // The lookup arguments, the zero-checks and the values of the inputs' boxes, as `memory_cmd` counts them.
    let (mut arg_most, mut arg_log) = (0u64, 0u32);
    for arg in &args {
        let tl = circ.tree_layout(arg, &shapes);
        let place = |leaf: Leaf| tl.segs.iter().any(|s| s.0 == leaf);
        let mut doms: Vec<usize> = Vec::new();
        for &(d, _) in &arg.looks {
            if doms.last() != Some(&d) {
                doms.push(d);
            }
        }
        let mut reads: Reads<Kind> = Reads::new();
        let mut laid = 0u64;
        for d in doms {
            let offs: Vec<bool> = (0..shapes[d].tables.len()).map(|l| place(Leaf::Look(d, l))).collect();
            let need = reads.needs(&circ.domains[d], &offs);
            laid = laid.max(inputs_bytes(circ, d, &need));
        }
        let leaves = 2 * bytes(2usize << tl.n);
        let layers: u64 = (0..=tl.n).map(|k| 2 * bytes(2usize << k)).sum();
        arg_most = arg_most.max((leaves + laid).max(layers));
        arg_log = arg_log.max(tl.n);
    }
    let (mut zero_most, mut boxes_most) = (0u64, 0u64);
    for (d, dom) in circ.domains.iter().enumerate() {
        zero_most = zero_most.max(inputs_bytes(circ, d, &vec![true; dom.inputs.len()]) + bytes(2usize << dom.n) + bytes(1usize << dom.n));
        for s in &dom.inputs {
            let col = match s {
                Src::C(c, map) => Some((&circ.ccols[*c], map)),
                Src::W(c, map) => Some((&circ.wcols[*c], map)),
                _ => None,
            };
            if let Some((col, map)) = col {
                for b in live(col, map) {
                    let n = 1usize << col.boxes[b].vars.len();
                    if n >= SMALL_SEG {
                        boxes_most = boxes_most.max(bytes(2 * n));
                    }
                }
            }
        }
    }
    // The products: each operand bound on the card, the table of the equality polynomial at the output's slots and
    // the sum of 2^(k + nb) entries of the extension, one operand at a time.
    // Then the values of the operands' boxes, each on the card a table of the equality polynomial over its box
    // (engine.rs, `segment_at`) where it is not small.
    let mut bind_most = 0u64;
    for prod in &circ.products {
        for o in [&prod.a, &prod.b] {
            if let Opd::Cols { parts, .. } = o {
                let n_o = slot_bits(o.slots(), prod.k).out_vars.len();
                bind_most = bind_most.max(bytes(2usize << n_o) + bytes(2usize << (prod.k + prod.nb())));
                for (&(r, _), boxes) in parts.iter().zip(circ.opd_boxes(o)) {
                    for b in boxes {
                        let n = 1usize << circ.col(r).boxes[b].vars.len();
                        if n >= SMALL_SEG {
                            bind_most = bind_most.max(bytes(2 * n));
                        }
                    }
                }
            }
        }
    }

    // The batchings and the openings: the request's, then R's; the products' outputs gone at the first batching, the
    // request's cells at the end of its opening.
    let (on_c, on_r) = claimed(circ, &args, &shapes);
    let jc = lay.n.saturating_sub(HOLD).clamp(1, lay.h);
    let jr = lay_r.n.saturating_sub(HOLD).clamp(1, lay_r.h);
    let (uc, ur) = (units(&on_c, &lay, jc), units(&on_r, &lay_r, jr));
    let late = held - ys;
    let phases = [
        ("witness", witness),
        ("commitment", commit),
        ("arguments", held + again + arg_most),
        ("zero_checks", held + again + zero_most.max(boxes_most)),
        ("products", held + again + bind_most.max(boxes_most)),
        ("batching_request", late + again + batch_form(lay.n, lay.h, uc, column_form(&on_c, &lay, jc))),
        ("batching_R", late + again + batch_form(lay_r.n, lay_r.h, ur, column_form(&on_r, &lay_r, jr))),
        ("opening_request", late + again + open_form(lay.h, lay.cols, false, run.trees)),
        ("opening_R", late - held_cells - keep + open_form(lay_r.h, lay_r.cols, true, run.trees)),
    ];
    for (name, b) in &phases {
        println!("RESULT form_phase {pre} setting={setting} phase={name} bytes={b} MB={:.0}", mb(*b));
    }
    let (peak_phase, peak) = phases.iter().copied().max_by_key(|x| x.1).expect("phases");
    println!(
        "RESULT form_census {pre} setting={setting} witness={} trees={} tree_piece={} log_e={} log_e_from={} blocks={n_layer} cells_segments={n_segs} cells_elements={elements} cells_bytes={cells_bytes} held_cells_bytes={held_cells} again_bytes={again} going_blocks={} kept_segments_bytes={kept_bytes} slot_bytes={slot} kept_for_again_bytes={keep} bytes_a_cell={:.4} ys_bytes={ys} r_copy_bytes={r_copy} r_side_elements={side_elements} r_side_bytes={r_side} count_bytes={count_bufs} totals_bytes={totals} request_log_n={} request_h={} request_columns={} r_log_n={} r_h={} r_columns={} claims_request={} claims_R={} units_request={uc} units_R={ur} arguments={} tree_log={arg_log} description_sha256={}",
        if run.card_witness { "card" } else { "cpu" },
        if run.trees.is_some() { "card" } else { "cpu" },
        run.trees.unwrap_or(0),
        run.log_e,
        run.log_e_from,
        going.len(),
        cells_bytes as f64 / elements as f64,
        lay.n,
        lay.h,
        lay.cols,
        lay_r.n,
        lay_r.h,
        lay_r.cols,
        on_c.len(),
        on_r.len(),
        args.len(),
        run.desc_sha,
    );
    println!("RESULT form_peak {pre} setting={setting} bytes={peak} MB={:.0} phase={peak_phase}", mb(peak));
    // Milestone M43: a session's engines hand R's copy and side table (and their tables of places) from one request to
    // the next, so that from its second request on they are held from the start of the witness, and between two
    // requests they are all the engine holds. The session's peak is the larger of the request's and that witness's.
    let between = r_copy + r_side + 2 * bytes(2 * circ.wsegs.len());
    let first_kept = first + between;
    let session_peak = peak.max(first_kept);
    println!(
        "RESULT form_session {pre} setting={setting} between_requests_bytes={between} witness_with_r_kept_bytes={first_kept} session_peak_bytes={session_peak} session_peak_MB={:.0} peak_moves={}",
        mb(session_peak),
        if session_peak > peak { "yes" } else { "no" }
    );
    // Milestone M40: what the engine's buffers hold while SP1's server runs. Beside, the pool keeps the engine's peak
    // (its release threshold keeps everything, crates/tensor-card/cuda/card.cu); after, the session gives it back
    // before SP1's server starts. Milestone M43: overlap as beside, SP1's server working while the next request's
    // tensor proof is made; the session's peak, R's copy kept.
    let beside_sp1 = match run.sp1 {
        Sp1::Beside | Sp1::Overlap => session_peak,
        Sp1::After => 0,
    };
    println!(
        "RESULT form_order {pre} setting={setting} sp1={} engine_tensor_phase_bytes={session_peak} engine_beside_sp1_bytes={beside_sp1} engine_beside_sp1_MB={:.0}",
        run.sp1.word(),
        mb(beside_sp1)
    );
    Ok(())
}

/// When a session's SP1 server runs (milestone M40, `CARD_SP1`): beside the tensor prover, its client and key made
/// before the first request, as milestone M35 ran it; or after the session's tensor proofs, the card given back first;
/// or (milestone M43) beside it with request k's SP1 proof made while the card makes request k + 1's tensor proof.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sp1 {
    Beside,
    After,
    Overlap,
}

impl Sp1 {
    /// The setting's word.
    pub fn word(self) -> &'static str {
        match self {
            Sp1::Beside => "beside",
            Sp1::After => "after",
            Sp1::Overlap => "overlap",
        }
    }
}

/// The order of a session (milestone M40), as `tensor card-session` and `tensor model-memory-form` read it:
/// `CARD_SP1=after`, SP1's server after the session's tensor proofs; `overlap` (milestone M43), SP1's proof of a
/// request beside the next request's tensor proof; `beside` or nothing, beside the tensor prover.
pub fn sp1_of() -> Result<Sp1, String> {
    match std::env::var("CARD_SP1").as_deref() {
        Err(_) | Ok("beside") => Ok(Sp1::Beside),
        Ok("after") => Ok(Sp1::After),
        Ok("overlap") => Ok(Sp1::Overlap),
        Ok(v) => Err(format!("CARD_SP1={v}: beside, after or overlap")),
    }
}

/// The bytes of `n` entries of one byte, or of four, in whole words of 8 bytes (`Buf::of_slice`).
fn bytes1(n: usize) -> u64 {
    8 * n.div_ceil(8).max(1) as u64
}

fn bytes4(n: usize) -> u64 {
    8 * n.div_ceil(2).max(1) as u64
}

/// The bytes of the segments `r` at their classes.
fn part_bytes_of(r: &std::ops::Range<usize>, seg_bytes: &[u64]) -> u64 {
    r.clone().map(|s| seg_bytes[s]).sum()
}
