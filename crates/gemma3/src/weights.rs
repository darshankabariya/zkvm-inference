//! The weights file (SPEC-0004, section 5): parsing and the validity rules.
//!
//! As for the integer GPT-2, the int8 matrices stay where they are, as borrowed bytes, and the
//! int32 arrays (about 5 MB for Gemma 3 270M) are decoded once.

use alloc::vec::Vec;

use intgpt2_model::{Error, Shape};

use crate::consts::ROT_MAX;

/// Magic bytes at the start of a weights file of this specification.
pub const MAGIC: &[u8; 8] = b"INTGEM3\0";
/// File format version this crate reads.
pub const VERSION: u32 = 1;
/// Length of the header in bytes.
pub const HEADER_BYTES: usize = 64;
/// Number of 32-bit fields in the header after the magic.
const FIELDS: usize = 12;

/// The model configuration: the header of the weights file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    pub n_layer: usize,
    /// Query heads per block.
    pub n_head: usize,
    /// Key-value heads per block; a divisor of `n_head`.
    pub n_kv_head: usize,
    pub d_head: usize,
    pub n_embd: usize,
    pub n_ctx: usize,
    pub vocab: usize,
    pub d_mlp: usize,
    /// Positions a local block looks at, the position itself included.
    pub window: usize,
    pub n_exp: usize,
    pub n_gelu: usize,
}

impl Config {
    /// Width of the attention output: the entries of all query heads.
    pub fn d_att(&self) -> usize {
        self.n_head * self.d_head
    }

    /// Results per position of product 1: queries, keys and values.
    pub fn r1(&self) -> usize {
        (self.n_head + 2 * self.n_kv_head) * self.d_head
    }

    /// The key-value head that query head `h` reads.
    pub fn kv_of(&self, h: usize) -> usize {
        h / (self.n_head / self.n_kv_head)
    }

    /// The products of this model (SPEC-0004, section 7).
    pub fn shape(&self) -> Shape {
        Shape {
            n_layer: self.n_layer,
            n_head: self.n_head,
            attn: self.r1(),
            d_head: self.d_head,
            proj: self.n_embd,
            fc: 2 * self.d_mlp,
            mlp_proj: self.n_embd,
            vocab: self.vocab,
        }
    }

    /// Number of int32 values in the file.
    fn n_i32(&self) -> usize {
        let (d, dh, f) = (self.n_embd, self.d_head, self.d_mlp);
        let (h, g, v) = (self.n_head, self.n_kv_head, self.vocab);
        let layer = self.r1() + 2 * f + 6 * d + 2 * dh + 3 * h + g + 11;
        self.n_exp + self.n_gelu + 2 * self.n_ctx * dh + self.n_layer * layer + 3 * d + 2 * v + 3
    }

    /// Number of int8 values in the file.
    fn n_i8(&self) -> usize {
        let (d, f) = (self.n_embd, self.d_mlp);
        self.n_layer * (self.r1() * d + d * self.d_att() + 3 * d * f) + self.vocab * d
    }

    /// The exact length of a weights file with this configuration.
    pub fn file_size(&self) -> usize {
        HEADER_BYTES + 4 * self.n_i32() + self.n_i8()
    }
}

/// An RMSNorm: its epsilon and its gains.
pub struct Norm {
    pub eps: i64,
    pub g: Vec<i32>,
}

/// The arrays of one block.
pub struct Layer<'a> {
    /// True for a block that looks at the last `window` positions only.
    pub local: bool,
    pub n1: Norm,
    pub attn_k: u32,
    pub attn_m: Vec<i32>,
    pub qn: Norm,
    pub q_shift: Vec<u32>,
    pub kn: Norm,
    pub k_shift: Vec<u32>,
    pub score_m: Vec<i32>,
    pub score_k: Vec<u32>,
    pub proj_k: u32,
    pub proj_m: Vec<i32>,
    pub n2: Norm,
    pub n3: Norm,
    pub fc_k: u32,
    pub fc_m: Vec<i32>,
    pub mproj_k: u32,
    pub mproj_m: Vec<i32>,
    pub n4: Norm,
    /// `r1` rows of `n_embd` int8: queries, keys, values.
    pub attn_w: &'a [u8],
    /// `n_embd` rows of `d_att` int8.
    pub proj_w: &'a [u8],
    /// `2 d_mlp` rows of `n_embd` int8: GELU inputs, then second factors.
    pub fc_w: &'a [u8],
    /// `n_embd` rows of `d_mlp` int8.
    pub mproj_w: &'a [u8],
}

/// A parsed weights file.
pub struct Weights<'a> {
    pub cfg: Config,
    pub exp: Vec<i32>,
    pub gelu: Vec<i32>,
    /// `rot_cos[c]`: `n_ctx` rows of `d_head / 2`, for the blocks whose `local` is `c`.
    pub rot_cos: [Vec<i32>; 2],
    pub rot_sin: [Vec<i32>; 2],
    pub layers: Vec<Layer<'a>>,
    pub nf: Norm,
    pub head_k: u32,
    pub head_m: Vec<i32>,
    pub emb_k: u32,
    pub emb_m: Vec<i32>,
    pub emb_c: Vec<i32>,
    pub emb_b: Vec<i32>,
    /// `vocab` rows of `n_embd` int8: the output head and, through `emb_m`, `emb_c` and `emb_b`,
    /// the embedding.
    pub head_w: &'a [u8],
}

/// Reads the file front to back.
struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn i32s(&mut self, n: usize) -> Vec<i32> {
        let bytes = &self.data[self.at..self.at + 4 * n];
        self.at += 4 * n;
        bytes
            .chunks_exact(4)
            .map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect()
    }

    /// One shift between `lo` and 62.
    fn shift(&mut self, lo: i32, name: &'static str) -> Result<u32, Error> {
        Ok(self.shifts(1, lo, name)?[0])
    }

    /// `n` shifts, each between `lo` and 62.
    fn shifts(&mut self, n: usize, lo: i32, name: &'static str) -> Result<Vec<u32>, Error> {
        let ks = self.i32s(n);
        if ks.iter().any(|&k| k < lo || k > 62) {
            return Err(Error::Value(name));
        }
        Ok(ks.iter().map(|&k| k as u32).collect())
    }

    /// An epsilon, at least 1, then `n` gains.
    fn norm(&mut self, n: usize, name: &'static str) -> Result<Norm, Error> {
        let eps = self.i32s(1)[0];
        if eps < 1 {
            return Err(Error::Value(name));
        }
        Ok(Norm {
            eps: eps as i64,
            g: self.i32s(n),
        })
    }

    /// A rotation table: every entry within `ROT_MAX`.
    fn rot(&mut self, n: usize, name: &'static str) -> Result<Vec<i32>, Error> {
        let t = self.i32s(n);
        if t.iter().any(|&v| !(-ROT_MAX..=ROT_MAX).contains(&v)) {
            return Err(Error::Value(name));
        }
        Ok(t)
    }

    fn i8s(&mut self, n: usize) -> &'a [u8] {
        let bytes = &self.data[self.at..self.at + n];
        self.at += n;
        bytes
    }
}

fn header_field(data: &[u8], index: usize) -> usize {
    let at = 8 + 4 * index;
    u32::from_le_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]]) as usize
}

impl<'a> Weights<'a> {
    /// Parses a weights file and applies the validity rules of section 5.3.
    pub fn parse(data: &'a [u8]) -> Result<Self, Error> {
        if data.len() < HEADER_BYTES || &data[..8] != MAGIC {
            return Err(Error::Magic);
        }
        if header_field(data, 0) != VERSION as usize {
            return Err(Error::Header("version"));
        }
        let cfg = Config {
            n_layer: header_field(data, 1),
            n_head: header_field(data, 2),
            n_kv_head: header_field(data, 3),
            d_head: header_field(data, 4),
            n_embd: header_field(data, 5),
            n_ctx: header_field(data, 6),
            vocab: header_field(data, 7),
            d_mlp: header_field(data, 8),
            window: header_field(data, 9),
            n_exp: header_field(data, 10),
            n_gelu: header_field(data, 11),
        };
        if data[8 + 4 * FIELDS..HEADER_BYTES].iter().any(|&b| b != 0) {
            return Err(Error::Header("reserved"));
        }
        let ok = |cond: bool, name: &'static str| {
            if cond {
                Ok(())
            } else {
                Err(Error::Header(name))
            }
        };
        ok((1..=64).contains(&cfg.n_layer), "n_layer")?;
        ok((1..=64).contains(&cfg.n_head), "n_head")?;
        ok(
            (1..=cfg.n_head).contains(&cfg.n_kv_head) && cfg.n_head % cfg.n_kv_head == 0,
            "n_kv_head",
        )?;
        ok(
            (2..=2048).contains(&cfg.d_head) && cfg.d_head % 2 == 0 && cfg.d_att() <= 4096,
            "d_head",
        )?;
        ok((1..=2048).contains(&cfg.n_embd), "n_embd")?;
        ok((1..=65536).contains(&cfg.n_ctx), "n_ctx")?;
        ok((1..=1 << 24).contains(&cfg.vocab), "vocab")?;
        ok((1..=16384).contains(&cfg.d_mlp), "d_mlp")?;
        ok((1..=65536).contains(&cfg.window), "window")?;
        ok((1..=1 << 20).contains(&cfg.n_exp), "n_exp")?;
        ok(
            (2..=1 << 20).contains(&cfg.n_gelu) && cfg.n_gelu % 2 == 0,
            "n_gelu",
        )?;
        if data.len() != cfg.file_size() {
            return Err(Error::Length);
        }

        let (d, dh, f) = (cfg.n_embd, cfg.d_head, cfg.d_mlp);
        let (h, g, v) = (cfg.n_head, cfg.n_kv_head, cfg.vocab);
        let mut r = Reader {
            data,
            at: HEADER_BYTES,
        };
        let exp = r.i32s(cfg.n_exp);
        if exp[0] != 1 << 30 || exp.iter().any(|&e| !(0..=1 << 30).contains(&e)) {
            return Err(Error::Value("exp"));
        }
        let gelu = r.i32s(cfg.n_gelu);
        let table = cfg.n_ctx * (dh / 2);
        let (cos0, sin0) = (r.rot(table, "rot_cos")?, r.rot(table, "rot_sin")?);
        let (cos1, sin1) = (r.rot(table, "rot_cos")?, r.rot(table, "rot_sin")?);
        // The int32 arrays of all blocks come first, then the tail, then every int8 matrix.
        struct Ints {
            local: bool,
            n1: Norm,
            attn_k: u32,
            attn_m: Vec<i32>,
            qn: Norm,
            q_shift: Vec<u32>,
            kn: Norm,
            k_shift: Vec<u32>,
            score_m: Vec<i32>,
            score_k: Vec<u32>,
            proj_k: u32,
            proj_m: Vec<i32>,
            n2: Norm,
            n3: Norm,
            fc_k: u32,
            fc_m: Vec<i32>,
            mproj_k: u32,
            mproj_m: Vec<i32>,
            n4: Norm,
        }
        let mut ints = Vec::with_capacity(cfg.n_layer);
        for _ in 0..cfg.n_layer {
            let local = match r.i32s(1)[0] {
                0 => false,
                1 => true,
                _ => return Err(Error::Value("local")),
            };
            let n1 = r.norm(d, "n1_eps")?;
            let attn_k = r.shift(31, "attn_k")?;
            let attn_m = r.i32s(cfg.r1());
            let qn = r.norm(dh, "qn_eps")?;
            let q_shift = r.shifts(h, 1, "q_shift")?;
            let kn = r.norm(dh, "kn_eps")?;
            let k_shift = r.shifts(g, 1, "k_shift")?;
            let score_m = r.i32s(h);
            let score_k = r.shifts(h, 1, "score_k")?;
            let proj_k = r.shift(31, "proj_k")?;
            let proj_m = r.i32s(d);
            let n2 = r.norm(d, "n2_eps")?;
            let n3 = r.norm(d, "n3_eps")?;
            let fc_k = r.shift(31, "fc_k")?;
            let fc_m = r.i32s(2 * f);
            let mproj_k = r.shift(31, "mproj_k")?;
            let mproj_m = r.i32s(d);
            let n4 = r.norm(d, "n4_eps")?;
            ints.push(Ints {
                local,
                n1,
                attn_k,
                attn_m,
                qn,
                q_shift,
                kn,
                k_shift,
                score_m,
                score_k,
                proj_k,
                proj_m,
                n2,
                n3,
                fc_k,
                fc_m,
                mproj_k,
                mproj_m,
                n4,
            });
        }
        let nf = r.norm(d, "nf_eps")?;
        let head_k = r.shift(31, "head_k")?;
        let head_m = r.i32s(v);
        let emb_k = r.shift(1, "emb_k")?;
        let emb_m = r.i32s(v);
        let emb_c = r.i32s(d);
        let emb_b = r.i32s(d);
        let small = |m: &[i32]| m.iter().all(|&x| x > -(1 << 24) && x < 1 << 24);
        if !small(&emb_m) {
            return Err(Error::Value("emb_m"));
        }
        if !small(&emb_c) {
            return Err(Error::Value("emb_c"));
        }
        let mut layers = Vec::with_capacity(cfg.n_layer);
        for i in ints {
            layers.push(Layer {
                local: i.local,
                n1: i.n1,
                attn_k: i.attn_k,
                attn_m: i.attn_m,
                qn: i.qn,
                q_shift: i.q_shift,
                kn: i.kn,
                k_shift: i.k_shift,
                score_m: i.score_m,
                score_k: i.score_k,
                proj_k: i.proj_k,
                proj_m: i.proj_m,
                n2: i.n2,
                n3: i.n3,
                fc_k: i.fc_k,
                fc_m: i.fc_m,
                mproj_k: i.mproj_k,
                mproj_m: i.mproj_m,
                n4: i.n4,
                attn_w: r.i8s(cfg.r1() * d),
                proj_w: r.i8s(d * cfg.d_att()),
                fc_w: r.i8s(2 * f * d),
                mproj_w: r.i8s(d * f),
            });
        }
        let head_w = r.i8s(v * d);
        debug_assert_eq!(r.at, data.len());
        Ok(Weights {
            cfg,
            exp,
            gelu,
            rot_cos: [cos0, cos1],
            rot_sin: [sin0, sin1],
            layers,
            nf,
            head_k,
            head_m,
            emb_k,
            emb_m,
            emb_c,
            emb_b,
            head_w,
        })
    }
}
