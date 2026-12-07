//! The slice's data (docs/07-stage4-build-b.md, section 8, exit test step 1): the real weights of block
//! 0 from the integer weights file, and activations from the integer model's own forward pass on a
//! prompt of this repository.
//!
//! The forward pass (`crates/model`) runs block 0 only. Its residual stream after the attention half of
//! block 0 gives the activations `a` and shifts `s` of product 5 by the model's own normalisation
//! (`prim::layer_norm`, `prim::quantise_with_max`); they are checked against the input the forward pass
//! gave its product 5. The outputs `u` are computed with the model's primitives (`prim::requant`, the
//! clamp, `prim::gelu`) from the product the forward pass computed, and checked against the input the
//! forward pass gave its product 6, which is `u` quantised. The prover's `u` is then checked against them.
use intgpt2_model::consts::{act_bits, GELU_IN_MAX};
use intgpt2_model::{prim, Direct, Kind, Logits, Model, Observer, ProductId, Products, Stage};
pub use tensor_prove::slice::Slice;
use tensor_prove::witness::{Input, Weights};
use tensor_verify::layout::{D, F};

/// The slice's weights: block 0's `FC_W`, `FC_M`, `FC_B`, `FC_K`, and `GELU`. The file is parsed and
/// checked by `crates/model` first (SPEC-0003, section 5.3), as SPEC-0001, section 10, asks of whoever
/// computes `R`.
pub fn weights(file: &[u8]) -> Result<Weights, String> {
    let model = Model::new(file).map_err(|e| format!("the weights file: {e:?}"))?;
    weights_of(&model)
}

fn weights_of(model: &Model) -> Result<Weights, String> {
    let cfg = &model.w.cfg;
    if (cfg.n_embd, cfg.d_mlp, cfg.n_gelu) != (D, F, 1 << tensor_verify::layout::N_GELU_LOG) {
        return Err("the slice is GPT-2 124M's: n_embd 768, d_mlp 3,072, 16,384 entries of GELU".into());
    }
    let l = &model.w.layers[0];
    let w = Weights {
        fc_w: l.fc_w.iter().map(|&b| b as i8).collect(),
        fc_m: l.fc_m.clone(),
        fc_b: l.fc_b.clone(),
        fc_k: l.fc_k,
        gelu: model.w.gelu.clone(),
    };
    w.check();
    Ok(w)
}

/// The sequences of a token file of `tests/prompts/`: a name, then the token ids, one sequence a line.
pub fn tokens(text: &str, name: &str) -> Result<Vec<u32>, String> {
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut it = line.split_whitespace();
        if it.next() == Some(name) {
            return it.map(|t| t.parse::<u32>().map_err(|e| format!("token {t}: {e}"))).collect();
        }
    }
    Err(format!("no sequence {name}"))
}

/// The inputs of product 5 and 6 of block 0, and its result, as the forward pass gives them.
#[derive(Default)]
struct Recorder {
    fc_x: Vec<i32>,
    fc_y: Vec<i32>,
    mlp_x: Vec<i32>,
}

impl Products for Recorder {
    fn linear(&mut self, id: ProductId, w: &[u8], rows: usize, n: usize, x: &[i32], y: &mut [i32]) {
        Direct.linear(id, w, rows, n, x, y);
        if id.layer == 0 && id.kind == Kind::Fc {
            self.fc_x = x.to_vec();
            self.fc_y = y.to_vec();
        }
        if id.layer == 0 && id.kind == Kind::MlpProj {
            self.mlp_x = x.to_vec();
        }
    }
    fn scores(&mut self, id: ProductId, q: &[i32], k: &[i32], d: usize, first: usize, s: &mut [i32]) {
        Direct.scores(id, q, k, d, first, s);
    }
    fn mix(&mut self, id: ProductId, p: &[i32], v: &[i32], d: usize, first: usize, o: &mut [i32]) {
        Direct.mix(id, p, v, d, first, o);
    }
}

/// The residual stream after the attention half of block 0.
#[derive(Default)]
struct Residual(Vec<i32>);

impl Observer for Residual {
    fn stage(&mut self, stage: Stage, rows: &[i32]) {
        if stage == Stage::Attn(0) {
            self.0 = rows.to_vec();
        }
    }
}

/// The slice's statement on the first `2^log_t` tokens: the weights, the input, and the outputs `u` as
/// the model's primitives compute them (`T x 3072`).
pub fn slice(file: &[u8], tokens: &[u32], log_t: u32) -> Result<Slice, String> {
    let t = 1usize << log_t;
    if tokens.len() < t {
        return Err(format!("{} tokens, fewer than {t}", tokens.len()));
    }
    let mut model = Model::new(file).map_err(|e| format!("the weights file: {e:?}"))?;
    let weights = weights_of(&model)?;
    model.w.layers.truncate(1);
    let mut st = model.start();
    let (mut rec, mut obs) = (Recorder::default(), Residual::default());
    model
        .extend(&mut st, &tokens[..t], Logits::None, &mut rec, &mut obs)
        .map_err(|e| format!("the forward pass: {e:?}"))?;
    let l = &model.w.layers[0];
    let bits = act_bits(D);
    let (mut a, mut s) = (vec![0i32; t * D], vec![0u32; t]);
    let mut o = vec![0i64; D];
    for r in 0..t {
        let big = prim::layer_norm(&obs.0[r * D..(r + 1) * D], &l.ln2_g, &l.ln2_b, model.w.cfg.ln_eps, &mut o);
        s[r] = prim::quantise_with_max(&o, big, bits, &mut a[r * D..(r + 1) * D]);
    }
    if a != rec.fc_x {
        return Err("the activations made here are not the input the forward pass gave product 5".into());
    }
    let mut u = vec![0i64; t * F];
    let bits_mlp = act_bits(F);
    let mut q = vec![0i32; F];
    for r in 0..t {
        let sh = l.fc_k - s[r];
        let row = &mut u[r * F..(r + 1) * F];
        for i in 0..F {
            let g = prim::requant(rec.fc_y[r * F + i], l.fc_m[i], sh) + l.fc_b[i] as i64;
            row[i] = prim::gelu(g.clamp(-GELU_IN_MAX, GELU_IN_MAX), &model.w.gelu);
        }
        prim::quantise(row, bits_mlp, &mut q);
        if q[..] != rec.mlp_x[r * F..(r + 1) * F] {
            return Err(format!("position {r}: u quantised is not the input the forward pass gave product 6"));
        }
    }
    let input = Input { log_t, a, s };
    input.check();
    Ok(Slice { weights, input, u })
}
