//! Native host side of the integer GPT-2 (SPEC-0003): the model commitment, digests of logits in
//! the format the NumPy reference prints, token files, and a threaded implementation of the matrix
//! products.

use std::fmt::Write as _;

use intgpt2_model::product::{self, ProductId, Products};
use intgpt2_model::{greedy, prim, Config, Logits, Model, Observer, Stage, SEMANTICS_ID};
use sha2::{Digest, Sha256};

/// The model commitment: SHA-256 of the weights file (SPEC-0003, section 6).
///
/// This is the only place where the Rust side computes it. If decision P-8 changes how weights are
/// bound, this function and its counterpart `commitment` in `convert/intgpt2/weights.py` change.
pub fn commitment(weights_file: &[u8]) -> [u8; 32] {
    Sha256::digest(weights_file).into()
}

pub fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(2 * bytes.len());
    for b in bytes {
        write!(s, "{b:02x}").unwrap();
    }
    s
}

/// SHA-256 of the values as little-endian int32, in the order given. Hex string.
pub fn digest_i32(values: &[i32]) -> String {
    let mut h = Sha256::new();
    for chunk in values.chunks(4096) {
        let mut bytes = Vec::with_capacity(4 * chunk.len());
        for v in chunk {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        h.update(&bytes);
    }
    hex(&h.finalize())
}

/// Reads a token file: one sequence per line, an identifier followed by token ids, separated by
/// single spaces; lines starting with '#' are comments.
pub fn parse_token_file(text: &str) -> Result<Vec<(String, Vec<u32>)>, String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut words = line.split(' ');
        let ident = words.next().unwrap().to_string();
        let ids: Result<Vec<u32>, _> = words.map(str::parse).collect();
        out.push((ident.clone(), ids.map_err(|e| format!("{ident}: {e}"))?));
    }
    Ok(out)
}

/// Computes the matrix products on several threads. Same results as `intgpt2_model::Direct`:
/// the entries of a product are independent of each other, and each is computed by the same code.
pub struct Threaded {
    pub threads: usize,
    /// A product with fewer multiply-accumulates than this runs on the calling thread.
    pub min_work: usize,
}

impl Threaded {
    pub fn new() -> Self {
        let threads = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);
        Threaded {
            threads,
            min_work: 1 << 22,
        }
    }

    fn parts(&self, work: usize) -> usize {
        if work < self.min_work {
            1
        } else {
            self.threads.max(1)
        }
    }
}

impl Default for Threaded {
    fn default() -> Self {
        Self::new()
    }
}

/// Splits the packed triangle rows of positions `first..first + new` into at most `parts` runs of
/// whole rows with about the same number of entries. Returns (first row, rows, entries) per run.
fn triangle_runs(first: usize, new: usize, parts: usize) -> Vec<(usize, usize, usize)> {
    let total = product::packed_len(first, new);
    let target = total.div_ceil(parts.max(1));
    let mut runs = Vec::new();
    let (mut start, mut entries) = (0, 0);
    for r in 0..new {
        entries += first + r + 1;
        if entries >= target || r + 1 == new {
            runs.push((start, r + 1 - start, entries));
            start = r + 1;
            entries = 0;
        }
    }
    runs
}

impl Products for Threaded {
    fn linear(
        &mut self,
        _id: ProductId,
        w: &[u8],
        rows: usize,
        n: usize,
        x: &[i32],
        y: &mut [i32],
    ) {
        let parts = self.parts(y.len() * n);
        if parts == 1 {
            return product::linear_rows(w, rows, n, x, y);
        }
        // Each thread takes a run of entries of y, in row-major order.
        let chunk = y.len().div_ceil(parts);
        std::thread::scope(|scope| {
            for (c, part) in y.chunks_mut(chunk).enumerate() {
                scope.spawn(move || {
                    for (e, dst) in part.iter_mut().enumerate() {
                        let (t, i) = ((c * chunk + e) / rows, (c * chunk + e) % rows);
                        *dst = product::dot_w(&w[i * n..(i + 1) * n], &x[t * n..(t + 1) * n]);
                    }
                });
            }
        });
    }

    fn scores(
        &mut self,
        id: ProductId,
        q: &[i32],
        k: &[i32],
        d: usize,
        first: usize,
        s: &mut [i32],
    ) {
        let parts = self.parts(s.len() * d);
        if parts == 1 {
            return product::Direct.scores(id, q, k, d, first, s);
        }
        let new = q.len() / d;
        std::thread::scope(|scope| {
            let mut rest = s;
            for (row0, rows, entries) in triangle_runs(first, new, parts) {
                let (mine, tail) = rest.split_at_mut(entries);
                rest = tail;
                let q = &q[row0 * d..(row0 + rows) * d];
                scope.spawn(move || product::Direct.scores(id, q, k, d, first + row0, mine));
            }
        });
    }

    fn mix(&mut self, id: ProductId, p: &[i32], v: &[i32], d: usize, first: usize, o: &mut [i32]) {
        let parts = self.parts(p.len() * d);
        if parts == 1 {
            return product::Direct.mix(id, p, v, d, first, o);
        }
        let new = o.len() / d;
        std::thread::scope(|scope| {
            let (mut rest_p, mut rest_o) = (p, o);
            for (row0, rows, entries) in triangle_runs(first, new, parts) {
                let (mine_p, tail_p) = rest_p.split_at(entries);
                let (mine_o, tail_o) = rest_o.split_at_mut(rows * d);
                (rest_p, rest_o) = (tail_p, tail_o);
                scope.spawn(move || product::Direct.mix(id, mine_p, v, d, first + row0, mine_o));
            }
        });
    }
}

/// Hashes the residual stream at each stage.
struct StageDigests(Vec<(String, String)>);

impl Observer for StageDigests {
    fn stage(&mut self, stage: Stage, rows: &[i32]) {
        let name = match stage {
            Stage::Emb => "emb".to_string(),
            Stage::Attn(l) => format!("h{l}.attn"),
            Stage::Mlp(l) => format!("h{l}.mlp"),
        };
        self.0.push((name, digest_i32(rows)));
    }
}

/// The three header lines both commands print.
pub fn header(weights_file: &[u8], cfg: &Config) -> String {
    format!(
        "commitment {}\nsemantics {}\nconfig n_layer={} n_head={} n_embd={} n_ctx={} vocab={} d_mlp={}\n",
        hex(&commitment(weights_file)), SEMANTICS_ID, cfg.n_layer, cfg.n_head, cfg.n_embd, cfg.n_ctx, cfg.vocab,
        cfg.d_mlp
    )
}

/// The output of `intgpt2 digests`: for every sequence the digest of all its logits and of its top
/// tokens, with `layers` one line per stage, and a last line counting what was hashed.
/// `python -m intgpt2.run digests` prints the same.
pub fn digests<P: Products>(
    weights_file: &[u8],
    sequences: &[(String, Vec<u32>)],
    layers: bool,
    prod: &mut P,
) -> Result<String, String> {
    let model = Model::new(weights_file).map_err(|e| format!("weights file: {e:?}"))?;
    let vocab = model.w.cfg.vocab;
    let mut out = header(weights_file, &model.w.cfg);
    let (mut positions, mut count) = (0, 0);
    for (ident, ids) in sequences {
        let mut st = model.start();
        let mut stages = StageDigests(Vec::new());
        let logits = model
            .extend(&mut st, ids, Logits::All, prod, &mut stages)
            .map_err(|e| format!("{ident}: {e:?}"))?;
        if layers {
            for (name, digest) in &stages.0 {
                writeln!(out, "stage {ident} {name} {digest}").unwrap();
            }
        }
        let top: Vec<i32> = logits
            .chunks_exact(vocab)
            .map(|row| prim::argmax(row) as i32)
            .collect();
        writeln!(
            out,
            "prompt {ident} tokens {} logits {} top {}",
            ids.len(),
            digest_i32(&logits),
            digest_i32(&top)
        )
        .unwrap();
        positions += ids.len();
        count += logits.len();
    }
    writeln!(
        out,
        "total sequences {} positions {positions} logits {count}",
        sequences.len()
    )
    .unwrap();
    Ok(out)
}

/// The output of `intgpt2 greedy`: for every sequence its greedy reply of `n_new` tokens.
pub fn greedy_replies<P: Products>(
    weights_file: &[u8],
    sequences: &[(String, Vec<u32>)],
    n_new: usize,
    prod: &mut P,
) -> Result<String, String> {
    let model = Model::new(weights_file).map_err(|e| format!("weights file: {e:?}"))?;
    let mut out = header(weights_file, &model.w.cfg);
    for (ident, ids) in sequences {
        let reply = greedy(&model, ids, n_new, prod).map_err(|e| format!("{ident}: {e:?}"))?;
        let words: Vec<String> = reply.iter().map(u32::to_string).collect();
        writeln!(out, "greedy {ident} {}", words.join(" ")).unwrap();
    }
    Ok(out)
}
