//! The forward pass (SPEC-0003, section 4).
//!
//! A [`State`] holds what later positions need from earlier ones: per block and head, the keys and
//! values of every processed position. [`Model::extend`] processes further tokens. Processing a
//! sequence in one call or in several gives the same integers, because a position never depends on
//! a later token (section 4.11); the tests check it.

use alloc::vec;
use alloc::vec::Vec;

use crate::consts::*;
use crate::prim;
use crate::product::{packed_len, Kind, ProductId, Products};
use crate::weights::{Error, Layer, Weights};

/// A point of the forward pass at which the residual stream of the new rows can be observed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// After the embedding.
    Emb,
    /// After the attention half of block `.0`.
    Attn(usize),
    /// After the MLP half of block `.0`.
    Mlp(usize),
}

/// Receives the residual stream of the new rows at each [`Stage`]: `new * n_embd` values.
pub trait Observer {
    fn stage(&mut self, stage: Stage, rows: &[i32]);
}

/// An observer that ignores everything.
pub struct NoObserver;

impl Observer for NoObserver {
    fn stage(&mut self, _stage: Stage, _rows: &[i32]) {}
}

/// Which logits a call of [`Model::extend`] returns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Logits {
    /// Those of every new position: `new * vocab` values.
    All,
    /// Those of the last new position: `vocab` values.
    Last,
    /// None: the output head is not evaluated.
    None,
}

/// The keys and values of the positions processed so far.
pub struct State {
    /// Number of positions processed.
    pub t: usize,
    /// Per block and head: `t * d_head` values.
    keys: Vec<Vec<i32>>,
    values: Vec<Vec<i32>>,
}

/// A weights file ready to run.
pub struct Model<'a> {
    pub w: Weights<'a>,
    bits_d: u32,
    bits_mlp: u32,
    qk_max: i64,
}

impl<'a> Model<'a> {
    /// Parses and validates a weights file.
    pub fn new(data: &'a [u8]) -> Result<Self, Error> {
        let w = Weights::parse(data)?;
        let bits_d = act_bits(w.cfg.n_embd);
        let bits_mlp = act_bits(w.cfg.d_mlp);
        let qk_max = (1i64 << qk_bits(w.cfg.d_head())) - 1;
        Ok(Model {
            w,
            bits_d,
            bits_mlp,
            qk_max,
        })
    }

    /// A state with no position processed.
    pub fn start(&self) -> State {
        let n = self.w.cfg.n_layer * self.w.cfg.n_head;
        State {
            t: 0,
            keys: vec![Vec::new(); n],
            values: vec![Vec::new(); n],
        }
    }

    /// Processes further tokens and returns the logits asked for, in units of 2^-16.
    pub fn extend<P: Products, O: Observer>(
        &self,
        st: &mut State,
        tokens: &[u32],
        want: Logits,
        prod: &mut P,
        obs: &mut O,
    ) -> Result<Vec<i32>, Error> {
        let cfg = &self.w.cfg;
        let (d, new, first) = (cfg.n_embd, tokens.len(), st.t);
        if new == 0 || first + new > cfg.n_ctx {
            return Err(Error::Positions);
        }
        if tokens.iter().any(|&tok| tok as usize >= cfg.vocab) {
            return Err(Error::Token);
        }
        let mut x = self.embed(tokens, first);
        obs.stage(Stage::Emb, &x);
        for (l, layer) in self.w.layers.iter().enumerate() {
            self.attention(l, layer, st, &mut x, new, prod);
            obs.stage(Stage::Attn(l), &x);
            self.mlp(l, layer, first, &mut x, new, prod);
            obs.stage(Stage::Mlp(l), &x);
        }
        st.t = first + new;
        Ok(match want {
            Logits::All => self.head(&x, first, prod),
            Logits::Last => self.head(&x[(new - 1) * d..], first + new - 1, prod),
            Logits::None => Vec::new(),
        })
    }

    /// Section 4.2.
    fn embed(&self, tokens: &[u32], first: usize) -> Vec<i32> {
        let w = &self.w;
        let d = w.cfg.n_embd;
        let mut x = vec![0i32; tokens.len() * d];
        for (r, &tok) in tokens.iter().enumerate() {
            let tok = tok as usize;
            let row = &w.head_w[tok * d..(tok + 1) * d];
            let m = w.emb_m[tok] as i64;
            let pos = &w.wpe[(first + r) * d..(first + r + 1) * d];
            for j in 0..d {
                let e = prim::rshr((row[j] as i8 as i64) * m * w.emb_c[j] as i64, w.emb_k);
                x[r * d + j] = (e + pos[j] as i64).clamp(-RES_MAX, RES_MAX) as i32;
            }
        }
        x
    }

    /// LayerNorm and Quantise of every row of `x` (sections 4.3 and 4.4).
    fn normalise(&self, x: &[i32], g: &[i32], b: &[i32], act: &mut [i32], shifts: &mut [u32]) {
        let d = self.w.cfg.n_embd;
        let mut o = vec![0i64; d];
        for (r, xr) in x.chunks_exact(d).enumerate() {
            let big = prim::layer_norm(xr, g, b, self.w.cfg.ln_eps, &mut o);
            let a = &mut act[r * d..(r + 1) * d];
            shifts[r] = prim::quantise_with_max(&o, big, self.bits_d, a);
        }
    }

    /// Adds `rshr(y * m, k - s) + b` to every row of the residual stream and clamps (section 4.5).
    /// The loop runs over the four slices together and needs no index checks (milestone M7).
    fn add_to_residual(x: &mut [i32], y: &[i32], m: &[i32], b: &[i32], k: u32, shifts: &[u32]) {
        let d = m.len();
        assert_eq!(b.len(), d);
        for (r, (xr, yr)) in x.chunks_exact_mut(d).zip(y.chunks_exact(d)).enumerate() {
            let sh = k - shifts[r];
            for (((xv, &yv), &mv), &bv) in xr.iter_mut().zip(yr).zip(m).zip(b) {
                let delta = prim::requant(yv, mv, sh) + bv as i64;
                *xv = (*xv as i64 + delta).clamp(-RES_MAX, RES_MAX) as i32;
            }
        }
    }

    /// Section 4.6: the attention half of a block, for the new rows.
    fn attention<P: Products>(
        &self,
        l: usize,
        layer: &Layer,
        st: &mut State,
        x: &mut [i32],
        new: usize,
        prod: &mut P,
    ) {
        let cfg = &self.w.cfg;
        let (d, h, dh, first) = (cfg.n_embd, cfg.n_head, cfg.d_head(), st.t);
        let id = |kind, head| ProductId {
            kind,
            layer: l,
            head,
            first_row: first,
        };

        let mut act = vec![0i32; new * d];
        let mut shifts = vec![0u32; new];
        self.normalise(x, &layer.ln1_g, &layer.ln1_b, &mut act, &mut shifts);
        let mut y = vec![0i32; new * 3 * d];
        prod.linear(id(Kind::Attn, 0), layer.attn_w, 3 * d, d, &act, &mut y);

        // Queries of the new rows, per head; keys and values join those of the earlier rows. The
        // d_head values of one head in one row are taken as one run of each slice, so that the
        // loops need no index checks and the keys and values grow by one `extend` per head and
        // row, not one `push` per value (milestone M7; the same integers in the same order).
        let mut q = vec![0i32; new * d];
        let (qk_max, attn_m, attn_b) = (self.qk_max, &layer.attn_m, &layer.attn_b);
        for (r, yr) in y.chunks_exact(3 * d).enumerate() {
            let sh = layer.attn_k - shifts[r];
            // The values `at..at + d_head` of the row, requantised, biased and clamped.
            let part = |at: usize, max: i64| {
                yr[at..at + dh]
                    .iter()
                    .zip(&attn_m[at..at + dh])
                    .zip(&attn_b[at..at + dh])
                    .map(move |((&y, &m), &b)| {
                        (prim::requant(y, m, sh) + b as i64).clamp(-max, max) as i32
                    })
            };
            for hd in 0..h {
                let j = hd * dh;
                let row = (hd * new + r) * dh;
                for (dst, v) in q[row..row + dh].iter_mut().zip(part(j, qk_max)) {
                    *dst = v;
                }
                st.keys[l * h + hd].extend(part(d + j, qk_max));
                st.values[l * h + hd].extend(part(2 * d + j, V_MAX));
            }
        }

        let tri = packed_len(first, new);
        let mut s = vec![0i32; tri];
        let mut p = vec![0i32; tri];
        let mut z = vec![0i64; first + new];
        let mut o_head = vec![0i32; new * dh];
        let mut o = vec![0i64; new * d];
        for hd in 0..h {
            let (keys, values) = (&st.keys[l * h + hd], &st.values[l * h + hd]);
            prod.scores(
                id(Kind::Scores, hd),
                &q[hd * new * dh..(hd + 1) * new * dh],
                keys,
                dh,
                first,
                &mut s,
            );
            let (m, k) = (layer.score_m[hd], layer.score_k[hd]);
            let mut at = 0;
            for r in 0..new {
                let len = first + r + 1;
                let row = &s[at..at + len];
                prim::attention_row(row, m, k, &self.w.exp, &mut z, &mut p[at..at + len]);
                at += len;
            }
            prod.mix(id(Kind::Mix, hd), &p, values, dh, first, &mut o_head);
            for r in 0..new {
                for c in 0..dh {
                    o[r * d + hd * dh + c] = o_head[r * dh + c] as i64;
                }
            }
        }

        for (r, or) in o.chunks_exact(d).enumerate() {
            shifts[r] = prim::quantise(or, self.bits_d, &mut act[r * d..(r + 1) * d]);
        }
        let mut y = vec![0i32; new * d];
        prod.linear(id(Kind::Proj, 0), layer.proj_w, d, d, &act, &mut y);
        Self::add_to_residual(x, &y, &layer.proj_m, &layer.proj_b, layer.proj_k, &shifts);
    }

    /// Section 4.8: the MLP half of a block, for the new rows.
    fn mlp<P: Products>(
        &self,
        l: usize,
        layer: &Layer,
        first: usize,
        x: &mut [i32],
        new: usize,
        prod: &mut P,
    ) {
        let cfg = &self.w.cfg;
        let (d, f) = (cfg.n_embd, cfg.d_mlp);
        let id = |kind| ProductId {
            kind,
            layer: l,
            head: 0,
            first_row: first,
        };

        let mut act = vec![0i32; new * d];
        let mut shifts = vec![0u32; new];
        self.normalise(x, &layer.ln2_g, &layer.ln2_b, &mut act, &mut shifts);
        let mut y = vec![0i32; new * f];
        prod.linear(id(Kind::Fc), layer.fc_w, f, d, &act, &mut y);

        let mut act2 = vec![0i32; new * f];
        let mut hidden = vec![0i64; f];
        for (r, yr) in y.chunks_exact(f).enumerate() {
            let sh = layer.fc_k - shifts[r];
            // The largest magnitude of the row is found while the row is made, so that quantising
            // it takes one pass and not two (milestone M7; the same integers).
            let mut big = 0u64;
            for i in 0..f {
                let g = prim::requant(yr[i], layer.fc_m[i], sh) + layer.fc_b[i] as i64;
                let v = prim::gelu(g.clamp(-GELU_IN_MAX, GELU_IN_MAX), &self.w.gelu);
                hidden[i] = v;
                big = big.max(v.unsigned_abs());
            }
            let a = &mut act2[r * f..(r + 1) * f];
            shifts[r] = prim::quantise_with_max(&hidden, big, self.bits_mlp, a);
        }
        let mut y = vec![0i32; new * d];
        prod.linear(id(Kind::MlpProj), layer.mproj_w, d, f, &act2, &mut y);
        Self::add_to_residual(
            x,
            &y,
            &layer.mproj_m,
            &layer.mproj_b,
            layer.mproj_k,
            &shifts,
        );
    }

    /// Section 4.9: the logits of the given residual rows.
    fn head<P: Products>(&self, x: &[i32], first_row: usize, prod: &mut P) -> Vec<i32> {
        let w = &self.w;
        let (d, v) = (w.cfg.n_embd, w.cfg.vocab);
        let rows = x.len() / d;
        let mut act = vec![0i32; rows * d];
        let mut shifts = vec![0u32; rows];
        self.normalise(x, &w.lnf_g, &w.lnf_b, &mut act, &mut shifts);
        let mut y = vec![0i32; rows * v];
        let id = ProductId {
            kind: Kind::Head,
            layer: w.cfg.n_layer,
            head: 0,
            first_row,
        };
        prod.linear(id, w.head_w, v, d, &act, &mut y);
        for (r, yr) in y.chunks_exact_mut(v).enumerate() {
            let sh = w.head_k - shifts[r];
            for (dst, &m) in yr.iter_mut().zip(&w.head_m) {
                *dst = prim::requant(*dst, m, sh).clamp(i32::MIN as i64, i32::MAX as i64) as i32;
            }
        }
        y
    }
}

/// The greedy reply to a prompt: `n_new` tokens, each the arg-max (section 4.10) of the logits at
/// the position before it. Starts from an empty state.
pub fn greedy<P: Products>(
    model: &Model,
    prompt: &[u32],
    n_new: usize,
    prod: &mut P,
) -> Result<Vec<u32>, Error> {
    if n_new == 0 {
        return Ok(Vec::new());
    }
    if prompt.len() + n_new - 1 > model.w.cfg.n_ctx {
        return Err(Error::Positions);
    }
    let mut st = model.start();
    let mut logits = model.extend(&mut st, prompt, Logits::Last, prod, &mut NoObserver)?;
    let mut reply = Vec::with_capacity(n_new);
    loop {
        let next = prim::argmax(&logits) as u32;
        reply.push(next);
        if reply.len() == n_new {
            return Ok(reply);
        }
        logits = model.extend(&mut st, &[next], Logits::Last, prod, &mut NoObserver)?;
    }
}
