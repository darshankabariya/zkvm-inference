//! The forward pass (SPEC-0004, section 4).
//!
//! As for the integer GPT-2: a [`State`] holds what later positions need from earlier ones, the
//! keys and values of every processed position, per block and key-value head, and
//! [`Model::extend`] processes further tokens. Processing a sequence in one call or in several
//! gives the same integers, because a position never depends on a later token (section 4.12); the
//! tests check it.

use alloc::vec;
use alloc::vec::Vec;

use intgpt2_model::consts::{act_bits, qk_bits, GELU_IN_MAX, V_MAX};
use intgpt2_model::prim;
use intgpt2_model::product::packed_len;
use intgpt2_model::{Error, Kind, Logits, NoObserver, Observer, ProductId, Products, Stage};

use crate::consts::*;
use crate::prim::{rms_norm, rotate};
use crate::weights::{Layer, Norm, Weights};

/// The keys and values of the positions processed so far.
pub struct State {
    /// Number of positions processed.
    pub t: usize,
    /// Per block and key-value head: `t * d_head` values.
    keys: Vec<Vec<i32>>,
    values: Vec<Vec<i32>>,
}

/// A weights file ready to run.
pub struct Model<'a> {
    pub w: Weights<'a>,
    bits_d: u32,
    bits_att: u32,
    bits_mlp: u32,
    qk_max: i64,
}

impl<'a> Model<'a> {
    /// Parses and validates a weights file.
    pub fn new(data: &'a [u8]) -> Result<Self, Error> {
        let w = Weights::parse(data)?;
        let bits_d = act_bits(w.cfg.n_embd);
        let bits_att = act_bits(w.cfg.d_att());
        let bits_mlp = act_bits(w.cfg.d_mlp);
        let qk_max = (1i64 << qk_bits(w.cfg.d_head)) - 1;
        Ok(Model {
            w,
            bits_d,
            bits_att,
            bits_mlp,
            qk_max,
        })
    }

    /// A state with no position processed.
    pub fn start(&self) -> State {
        let n = self.w.cfg.n_layer * self.w.cfg.n_kv_head;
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
        let mut x = self.embed(tokens);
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
    fn embed(&self, tokens: &[u32]) -> Vec<i32> {
        let w = &self.w;
        let d = w.cfg.n_embd;
        let mut x = vec![0i32; tokens.len() * d];
        for (xr, &tok) in x.chunks_exact_mut(d).zip(tokens) {
            let tok = tok as usize;
            let row = &w.head_w[tok * d..(tok + 1) * d];
            let m = w.emb_m[tok] as i64;
            for (((dst, &e), &c), &b) in xr.iter_mut().zip(row).zip(&w.emb_c).zip(&w.emb_b) {
                let v = prim::rshr((e as i8 as i64) * m * c as i64, w.emb_k) + b as i64;
                *dst = v.clamp(-RES_MAX, RES_MAX) as i32;
            }
        }
        x
    }

    /// RMSNorm and Quantise of every row of `x` (sections 4.3 and 4.4).
    fn normalise(&self, x: &[i32], norm: &Norm, act: &mut [i32], shifts: &mut [u32]) {
        let d = self.w.cfg.n_embd;
        let mut o = vec![0i64; d];
        for ((xr, a), shift) in x.chunks_exact(d).zip(act.chunks_exact_mut(d)).zip(shifts) {
            let big = rms_norm(xr, &norm.g, norm.eps, &mut o);
            *shift = prim::quantise_with_max(&o, big, self.bits_d, a);
        }
    }

    /// The end of both halves of a block (steps 8 and 9 of section 4.7, steps 6 and 7 of 4.9):
    /// every row of a product is requantised and clamped, normalised, and added to the residual
    /// stream, which is clamped.
    fn add_normed(x: &mut [i32], y: &[i32], m: &[i32], k: u32, shifts: &[u32], norm: &Norm) {
        let d = m.len();
        let mut u = vec![0i32; d];
        let mut o = vec![0i64; d];
        for ((xr, yr), &s) in x.chunks_exact_mut(d).zip(y.chunks_exact(d)).zip(shifts) {
            let sh = k - s;
            for ((dst, &yv), &mv) in u.iter_mut().zip(yr).zip(m) {
                *dst = prim::requant(yv, mv, sh).clamp(-RN_MAX, RN_MAX) as i32;
            }
            rms_norm(&u, &norm.g, norm.eps, &mut o);
            for (xv, &ov) in xr.iter_mut().zip(&o) {
                *xv = (*xv as i64 + prim::rshr(ov, RES_SHIFT)).clamp(-RES_MAX, RES_MAX) as i32;
            }
        }
    }

    /// Section 4.7: the attention half of a block, for the new rows.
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
        let (d, dh, first) = (cfg.n_embd, cfg.d_head, st.t);
        let (hq, g, d_att, r1) = (cfg.n_head, cfg.n_kv_head, cfg.d_att(), cfg.r1());
        let id = |kind, head| ProductId {
            kind,
            layer: l,
            head,
            first_row: first,
        };

        let mut act = vec![0i32; new * d];
        let mut shifts = vec![0u32; new];
        self.normalise(x, &layer.n1, &mut act, &mut shifts);
        let mut y = vec![0i32; new * r1];
        prod.linear(id(Kind::Attn, 0), layer.attn_w, r1, d, &act, &mut y);

        // Queries of the new rows, per query head; keys and values join those of the earlier
        // rows, per key-value head. A query or key is requantised and clamped, normalised,
        // turned by the angle of its position, shifted to its format and clamped (steps 3 and 4).
        let half = dh / 2;
        let table = layer.local as usize;
        let (rot_cos, rot_sin) = (&self.w.rot_cos[table], &self.w.rot_sin[table]);
        let (qk_max, attn_m) = (self.qk_max, &layer.attn_m);
        let mut q = vec![0i32; new * d_att];
        let mut raw = vec![0i32; dh];
        let mut normed = vec![0i64; dh];
        let mut key = vec![0i32; dh];
        for (r, yr) in y.chunks_exact(r1).enumerate() {
            let sh = layer.attn_k - shifts[r];
            let t = first + r;
            let (cos, sin) = (
                &rot_cos[t * half..(t + 1) * half],
                &rot_sin[t * half..(t + 1) * half],
            );
            // The entries `at..at + d_head` of the row, requantised and clamped to `max`.
            let part = |at: usize, max: i64| {
                yr[at..at + dh]
                    .iter()
                    .zip(&attn_m[at..at + dh])
                    .map(move |(&y, &m)| prim::requant(y, m, sh).clamp(-max, max) as i32)
            };
            for hd in 0..hq {
                for (dst, v) in raw.iter_mut().zip(part(hd * dh, RN_MAX)) {
                    *dst = v;
                }
                rms_norm(&raw, &layer.qn.g, layer.qn.eps, &mut normed);
                let row = (hd * new + r) * dh;
                rotate(
                    &normed,
                    cos,
                    sin,
                    layer.q_shift[hd],
                    qk_max,
                    &mut q[row..row + dh],
                );
            }
            for kv in 0..g {
                for (dst, v) in raw.iter_mut().zip(part((hq + kv) * dh, RN_MAX)) {
                    *dst = v;
                }
                rms_norm(&raw, &layer.kn.g, layer.kn.eps, &mut normed);
                rotate(&normed, cos, sin, layer.k_shift[kv], qk_max, &mut key);
                st.keys[l * g + kv].extend_from_slice(&key);
                st.values[l * g + kv].extend(part((hq + g + kv) * dh, V_MAX));
            }
        }

        // Step 5. The scores are taken over every earlier position; a local block gives the
        // positions before its window the weight 0 and leaves their scores unused.
        let tri = packed_len(first, new);
        let mut s = vec![0i32; tri];
        let mut p = vec![0i32; tri];
        let mut z = vec![0i64; first + new];
        let mut o_head = vec![0i32; new * dh];
        let mut o = vec![0i64; new * d_att];
        for hd in 0..hq {
            let kv = l * g + cfg.kv_of(hd);
            let (keys, values) = (&st.keys[kv], &st.values[kv]);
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
                let lo = if layer.local {
                    len.saturating_sub(cfg.window)
                } else {
                    0
                };
                p[at..at + lo].fill(0);
                prim::attention_row(
                    &s[at + lo..at + len],
                    m,
                    k,
                    &self.w.exp,
                    &mut z,
                    &mut p[at + lo..at + len],
                );
                at += len;
            }
            prod.mix(id(Kind::Mix, hd), &p, values, dh, first, &mut o_head);
            for (or, hr) in o.chunks_exact_mut(d_att).zip(o_head.chunks_exact(dh)) {
                for (dst, &v) in or[hd * dh..(hd + 1) * dh].iter_mut().zip(hr) {
                    *dst = v as i64;
                }
            }
        }

        let mut act = vec![0i32; new * d_att];
        for ((or, a), shift) in o
            .chunks_exact(d_att)
            .zip(act.chunks_exact_mut(d_att))
            .zip(shifts.iter_mut())
        {
            *shift = prim::quantise(or, self.bits_att, a);
        }
        let mut y = vec![0i32; new * d];
        prod.linear(id(Kind::Proj, 0), layer.proj_w, d, d_att, &act, &mut y);
        Self::add_normed(x, &y, &layer.proj_m, layer.proj_k, &shifts, &layer.n2);
    }

    /// Section 4.9: the MLP half of a block, for the new rows.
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
        self.normalise(x, &layer.n3, &mut act, &mut shifts);
        let mut y = vec![0i32; new * 2 * f];
        prod.linear(id(Kind::Fc), layer.fc_w, 2 * f, d, &act, &mut y);

        let mut act2 = vec![0i32; new * f];
        let mut hidden = vec![0i64; f];
        let (gate_m, up_m) = layer.fc_m.split_at(f);
        for ((yr, a), shift) in y
            .chunks_exact(2 * f)
            .zip(act2.chunks_exact_mut(f))
            .zip(shifts.iter_mut())
        {
            let sh = layer.fc_k - *shift;
            let (gate, up) = yr.split_at(f);
            let mut big = 0u64;
            for ((((dst, &gy), &gm), &uy), &um) in
                hidden.iter_mut().zip(gate).zip(gate_m).zip(up).zip(up_m)
            {
                let g = prim::requant(gy, gm, sh).clamp(-GELU_IN_MAX, GELU_IN_MAX);
                let u = prim::requant(uy, um, sh).clamp(-UP_MAX, UP_MAX);
                let v = prim::rshr(prim::gelu(g, &self.w.gelu) * u, HID_SHIFT);
                *dst = v;
                big = big.max(v.unsigned_abs());
            }
            *shift = prim::quantise_with_max(&hidden, big, self.bits_mlp, a);
        }
        let mut y = vec![0i32; new * d];
        prod.linear(id(Kind::MlpProj), layer.mproj_w, d, f, &act2, &mut y);
        Self::add_normed(x, &y, &layer.mproj_m, layer.mproj_k, &shifts, &layer.n4);
    }

    /// Section 4.10: the logits of the given residual rows.
    fn head<P: Products>(&self, x: &[i32], first_row: usize, prod: &mut P) -> Vec<i32> {
        let w = &self.w;
        let (d, v) = (w.cfg.n_embd, w.cfg.vocab);
        let rows = x.len() / d;
        let mut act = vec![0i32; rows * d];
        let mut shifts = vec![0u32; rows];
        self.normalise(x, &w.nf, &mut act, &mut shifts);
        let mut y = vec![0i32; rows * v];
        let id = ProductId {
            kind: Kind::Head,
            layer: w.cfg.n_layer,
            head: 0,
            first_row,
        };
        prod.linear(id, w.head_w, v, d, &act, &mut y);
        for (yr, &s) in y.chunks_exact_mut(v).zip(&shifts) {
            let sh = w.head_k - s;
            for (dst, &m) in yr.iter_mut().zip(&w.head_m) {
                *dst = prim::requant(*dst, m, sh).clamp(i32::MIN as i64, i32::MAX as i64) as i32;
            }
        }
        y
    }
}

/// The greedy reply to a prompt: `n_new` tokens, each the arg-max (section 4.11) of the logits at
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
    let mut obs = NoObserver;
    let mut st = model.start();
    let mut logits = model.extend(&mut st, prompt, Logits::Last, prod, &mut obs)?;
    let mut reply = Vec::with_capacity(n_new);
    loop {
        let next = prim::argmax(&logits) as u32;
        reply.push(next);
        if reply.len() == n_new {
            return Ok(reply);
        }
        logits = model.extend(&mut st, &[next], Logits::Last, prod, &mut obs)?;
    }
}
