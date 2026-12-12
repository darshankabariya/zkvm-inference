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

use tensor_model::circuit::{live, At, Circuit, Leaf, Reads, Src};
use tensor_model::kinds::Kind;
use tensor_model_prove::commit::{Columns, Segments};
use tensor_model_prove::prover::{Counts, HOLD};
use tensor_model_prove::rotary as rot_w;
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
