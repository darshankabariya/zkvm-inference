//! The weights file (SPEC-0003, section 5): parsing and the validity rules.
//!
//! The int8 matrices stay where they are, as borrowed bytes; a byte is read as an `i8` where it is
//! used. The int32 arrays are small (about 4 MB for GPT-2 124M) and are decoded once.

use alloc::vec::Vec;

/// Magic bytes at the start of a weights file.
pub const MAGIC: &[u8; 8] = b"INTGPT2\0";
/// File format version this crate reads.
pub const VERSION: u32 = 1;
/// Length of the header in bytes.
pub const HEADER_BYTES: usize = 64;

// File offsets and lengths are computed in `usize`; the largest configuration the header allows
// needs more than 32 bits. Native targets and SP1's guest target are 64-bit.
const _: () = assert!(usize::BITS >= 64);

/// Why a weights file, or an input to the forward pass, was rejected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// The file does not start with the magic bytes, or is shorter than a header.
    Magic,
    /// A header field is outside its range (the name of the field).
    Header(&'static str),
    /// The file length is not the one its header implies.
    Length,
    /// A table, shift or multiplier is outside its range (the name of the array).
    Value(&'static str),
    /// A token id is not below the vocabulary size.
    Token,
    /// No tokens were given, or more positions were asked for than the model has.
    Positions,
}

/// The model configuration: the header of the weights file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    pub n_layer: usize,
    pub n_head: usize,
    pub n_embd: usize,
    pub n_ctx: usize,
    pub vocab: usize,
    pub d_mlp: usize,
    /// LayerNorm epsilon in squared residual units.
    pub ln_eps: i64,
    pub n_exp: usize,
    pub n_gelu: usize,
}

impl Config {
    pub fn d_head(&self) -> usize {
        self.n_embd / self.n_head
    }

    /// Number of int32 values in the file.
    fn n_i32(&self) -> usize {
        let (d, f, h, v) = (self.n_embd, self.d_mlp, self.n_head, self.vocab);
        let layer = 2 * d + (1 + 6 * d) + 2 * h + (1 + 2 * d) + 2 * d + (1 + 2 * f) + (1 + 2 * d);
        self.n_exp
            + self.n_gelu
            + self.n_ctx * d
            + self.n_layer * layer
            + 2 * d
            + (1 + v)
            + (1 + v + d)
    }

    /// Number of int8 values in the file.
    fn n_i8(&self) -> usize {
        let (d, f) = (self.n_embd, self.d_mlp);
        self.n_layer * (3 * d * d + d * d + f * d + d * f) + self.vocab * d
    }

    /// The exact length of a weights file with this configuration.
    pub fn file_size(&self) -> usize {
        HEADER_BYTES + 4 * self.n_i32() + self.n_i8()
    }
}

/// The arrays of one block.
pub struct Layer<'a> {
    pub ln1_g: Vec<i32>,
    pub ln1_b: Vec<i32>,
    pub attn_k: u32,
    pub attn_m: Vec<i32>,
    pub attn_b: Vec<i32>,
    pub score_m: Vec<i32>,
    pub score_k: Vec<u32>,
    pub proj_k: u32,
    pub proj_m: Vec<i32>,
    pub proj_b: Vec<i32>,
    pub ln2_g: Vec<i32>,
    pub ln2_b: Vec<i32>,
    pub fc_k: u32,
    pub fc_m: Vec<i32>,
    pub fc_b: Vec<i32>,
    pub mproj_k: u32,
    pub mproj_m: Vec<i32>,
    pub mproj_b: Vec<i32>,
    /// 3 n_embd rows of n_embd int8: queries, keys, values.
    pub attn_w: &'a [u8],
    /// n_embd rows of n_embd int8.
    pub proj_w: &'a [u8],
    /// d_mlp rows of n_embd int8.
    pub fc_w: &'a [u8],
    /// n_embd rows of d_mlp int8.
    pub mproj_w: &'a [u8],
}

/// A parsed weights file.
pub struct Weights<'a> {
    pub cfg: Config,
    pub exp: Vec<i32>,
    pub gelu: Vec<i32>,
    pub wpe: Vec<i32>,
    pub layers: Vec<Layer<'a>>,
    pub lnf_g: Vec<i32>,
    pub lnf_b: Vec<i32>,
    pub head_k: u32,
    pub head_m: Vec<i32>,
    pub emb_k: u32,
    pub emb_m: Vec<i32>,
    pub emb_c: Vec<i32>,
    /// vocab rows of n_embd int8: the output head and, through `emb_m` and `emb_c`, the embedding.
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

    fn shift(&mut self, lo: i32, name: &'static str) -> Result<u32, Error> {
        let k = self.i32s(1)[0];
        if k < lo || k > 62 {
            return Err(Error::Value(name));
        }
        Ok(k as u32)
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
            n_embd: header_field(data, 3),
            n_ctx: header_field(data, 4),
            vocab: header_field(data, 5),
            d_mlp: header_field(data, 6),
            ln_eps: header_field(data, 7) as i64,
            n_exp: header_field(data, 8),
            n_gelu: header_field(data, 9),
        };
        if data[48..HEADER_BYTES].iter().any(|&b| b != 0) {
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
            (1..=4096).contains(&cfg.n_embd) && cfg.n_embd % cfg.n_head == 0,
            "n_embd",
        )?;
        ok((1..=65536).contains(&cfg.n_ctx), "n_ctx")?;
        ok((1..=1 << 24).contains(&cfg.vocab), "vocab")?;
        ok((1..=16384).contains(&cfg.d_mlp), "d_mlp")?;
        ok(cfg.ln_eps >= 1 && cfg.ln_eps < 1 << 31, "ln_eps")?;
        ok((1..=1 << 20).contains(&cfg.n_exp), "n_exp")?;
        ok(
            (2..=1 << 20).contains(&cfg.n_gelu) && cfg.n_gelu % 2 == 0,
            "n_gelu",
        )?;
        if data.len() != cfg.file_size() {
            return Err(Error::Length);
        }

        let (d, f, h, v) = (cfg.n_embd, cfg.d_mlp, cfg.n_head, cfg.vocab);
        let mut r = Reader {
            data,
            at: HEADER_BYTES,
        };
        let exp = r.i32s(cfg.n_exp);
        if exp[0] != 1 << 30 || exp.iter().any(|&e| !(0..=1 << 30).contains(&e)) {
            return Err(Error::Value("exp"));
        }
        let gelu = r.i32s(cfg.n_gelu);
        let wpe = r.i32s(cfg.n_ctx * d);
        // The int32 arrays of all blocks come first, then the tail, then every int8 matrix.
        struct Ints {
            ln1_g: Vec<i32>,
            ln1_b: Vec<i32>,
            attn_k: u32,
            attn_m: Vec<i32>,
            attn_b: Vec<i32>,
            score_m: Vec<i32>,
            score_k: Vec<u32>,
            proj_k: u32,
            proj_m: Vec<i32>,
            proj_b: Vec<i32>,
            ln2_g: Vec<i32>,
            ln2_b: Vec<i32>,
            fc_k: u32,
            fc_m: Vec<i32>,
            fc_b: Vec<i32>,
            mproj_k: u32,
            mproj_m: Vec<i32>,
            mproj_b: Vec<i32>,
        }
        let mut ints = Vec::with_capacity(cfg.n_layer);
        for _ in 0..cfg.n_layer {
            let ln1_g = r.i32s(d);
            let ln1_b = r.i32s(d);
            let attn_k = r.shift(31, "attn_k")?;
            let attn_m = r.i32s(3 * d);
            let attn_b = r.i32s(3 * d);
            let score_m = r.i32s(h);
            let score_k = r.i32s(h);
            if score_k.iter().any(|&k| !(1..=62).contains(&k)) {
                return Err(Error::Value("score_k"));
            }
            let score_k = score_k.iter().map(|&k| k as u32).collect();
            let proj_k = r.shift(31, "proj_k")?;
            let proj_m = r.i32s(d);
            let proj_b = r.i32s(d);
            let ln2_g = r.i32s(d);
            let ln2_b = r.i32s(d);
            let fc_k = r.shift(31, "fc_k")?;
            let fc_m = r.i32s(f);
            let fc_b = r.i32s(f);
            let mproj_k = r.shift(31, "mproj_k")?;
            let mproj_m = r.i32s(d);
            let mproj_b = r.i32s(d);
            ints.push(Ints {
                ln1_g,
                ln1_b,
                attn_k,
                attn_m,
                attn_b,
                score_m,
                score_k,
                proj_k,
                proj_m,
                proj_b,
                ln2_g,
                ln2_b,
                fc_k,
                fc_m,
                fc_b,
                mproj_k,
                mproj_m,
                mproj_b,
            });
        }
        let lnf_g = r.i32s(d);
        let lnf_b = r.i32s(d);
        let head_k = r.shift(31, "head_k")?;
        let head_m = r.i32s(v);
        let emb_k = r.shift(1, "emb_k")?;
        let emb_m = r.i32s(v);
        let emb_c = r.i32s(d);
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
                ln1_g: i.ln1_g,
                ln1_b: i.ln1_b,
                attn_k: i.attn_k,
                attn_m: i.attn_m,
                attn_b: i.attn_b,
                score_m: i.score_m,
                score_k: i.score_k,
                proj_k: i.proj_k,
                proj_m: i.proj_m,
                proj_b: i.proj_b,
                ln2_g: i.ln2_g,
                ln2_b: i.ln2_b,
                fc_k: i.fc_k,
                fc_m: i.fc_m,
                fc_b: i.fc_b,
                mproj_k: i.mproj_k,
                mproj_m: i.mproj_m,
                mproj_b: i.mproj_b,
                attn_w: r.i8s(3 * d * d),
                proj_w: r.i8s(d * d),
                fc_w: r.i8s(f * d),
                mproj_w: r.i8s(d * f),
            });
        }
        let head_w = r.i8s(v * d);
        debug_assert_eq!(r.at, data.len());
        Ok(Weights {
            cfg,
            exp,
            gelu,
            wpe,
            layers,
            lnf_g,
            lnf_b,
            head_k,
            head_m,
            emb_k,
            emb_m,
            emb_c,
            head_w,
        })
    }
}
