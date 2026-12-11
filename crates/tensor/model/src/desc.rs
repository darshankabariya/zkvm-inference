//! A model's description (milestone M28, `descriptions/README.md`): one text file that the host, the prover and the
//! guest read, made from the model's `config.json` by `convert/intgpt2/describe.py`. It names the model's
//! sizes, its integer semantics and, slot by slot of the decoder, which operation of the library it uses. Its
//! SHA-256 enters the transcript beside the weights' root `R` ([`crate::verify::start`]) and is the guest's
//! public value after the claim and `C`, so that a proof names its model's wiring.
//!
//! **The format, version 1.** ASCII, one line a field, lines ending in `\n` (no `\r`), the last line too; a line
//! that starts with `#` is a comment, and blank lines are allowed; both count in the digest, as every byte does.
//! Every field is present once, in the order of [`KEYS`], as its key, one space, and its words separated by
//! single spaces. Integers are decimal, without a sign or leading zeros. A word that a field takes from
//! `config.json` as a real number (an epsilon, a base of the rotation) is kept as written and not read here.
//!
//! | Key | Words |
//! |---|---|
//! | `format` | `1` |
//! | `model` | a name |
//! | `semantics` | the integer semantics identifier a claim must give (`intgpt2-v1`, `SPEC-0003`), or `none` while none is specified |
//! | `layers`, `width`, `heads`, `kv-heads`, `head-size`, `mlp-width`, `vocab`, `context` | the sizes |
//! | `exp-table`, `activation-table` | the entries of the integer semantics' tables `EXP` and of the activation's (`GELU` in `SPEC-0003`), or `none` |
//! | `embedding` | `tied` or `untied`, then `scale sqrt-width` where the embedding is multiplied by the square root of the width |
//! | `positions` | `learned` or `none` |
//! | `norm` | `layernorm`, `rmsnorm` or `rmsnorm offset-one` (the gain `1 + w`): every norm of the model |
//! | `norm-eps` | the epsilon, as `config.json` writes it |
//! | `attention-bias` | `all` (the queries', keys', values' and the output's), `qkv` or `none` |
//! | `qk-norm` | `none` or `yes`: a norm on each head's queries and keys |
//! | `rotation` | `none`, or a rule (`default`, `llama3`, `yarn`, ...) and its words as `config.json` gives them |
//! | `window` | `none`, or the window's size, `layers`, and the layers it holds in |
//! | `post-norms` | `none` or `yes`: a norm on the attention's and the MLP's outputs before each residual |
//! | `mlp` | `plain` or `gated` |
//! | `mlp-bias` | `yes` or `no` |
//! | `activation` | `gelu-tanh`, `gelu`, `silu` or `relu` |
//! | `softcap` | `none`, or the soft caps' words |
//!
//! What the guest of this build proves is a model of one of two templates, by the description's integer
//! semantics ([`Desc::template`]): GPT-2's decoder (`intgpt2-v1`, [`Desc::gpt2_sizes`]), and since milestone M29
//! the decoders whose queries and keys are rotated, with Gemma 3's integers (`intgemma3-v1`, [`Desc::rotary_sizes`]).
//! A description that needs what its template does not have is refused with that operation's or form's name.
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use sha2::{Digest as _, Sha256};

use crate::gpt2::{Sizes, SEMANTICS};
use crate::rotary;

/// The fields of format 1, in their order.
pub const KEYS: [&str; 26] = [
    "format",
    "model",
    "semantics",
    "layers",
    "width",
    "heads",
    "kv-heads",
    "head-size",
    "mlp-width",
    "vocab",
    "context",
    "exp-table",
    "activation-table",
    "embedding",
    "positions",
    "norm",
    "norm-eps",
    "attention-bias",
    "qk-norm",
    "rotation",
    "window",
    "post-norms",
    "mlp",
    "mlp-bias",
    "activation",
    "softcap",
];

/// The largest description read: far above any of `descriptions/`.
pub const MAX_BYTES: usize = 1 << 16;

/// The operations of library v1 (docs/08-model-coverage.md, section 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Op {
    Embedding,
    LearnedPositions,
    LayerNorm,
    RmsNorm,
    QkNorm,
    Linear,
    Rotation,
    Attention,
    SlidingWindow,
    ActivationTable,
    GatedMlp,
    Residual,
    Head,
}

impl Op {
    pub const ALL: [Op; 13] = [
        Op::Embedding,
        Op::LearnedPositions,
        Op::LayerNorm,
        Op::RmsNorm,
        Op::QkNorm,
        Op::Linear,
        Op::Rotation,
        Op::Attention,
        Op::SlidingWindow,
        Op::ActivationTable,
        Op::GatedMlp,
        Op::Residual,
        Op::Head,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Op::Embedding => "embedding",
            Op::LearnedPositions => "learned positions",
            Op::LayerNorm => "LayerNorm",
            Op::RmsNorm => "RMSNorm",
            Op::QkNorm => "query and key norms",
            Op::Linear => "linear",
            Op::Rotation => "rotation",
            Op::Attention => "attention",
            Op::SlidingWindow => "sliding window",
            Op::ActivationTable => "activation table",
            Op::GatedMlp => "gated MLP",
            Op::Residual => "residual",
            Op::Head => "head",
        }
    }

    /// Whether the operation is in GPT-2's template ([`crate::gpt2`]): eight.
    pub fn in_gpt2(self) -> bool {
        matches!(
            self,
            Op::Embedding | Op::LearnedPositions | Op::LayerNorm | Op::Linear | Op::Attention | Op::ActivationTable | Op::Residual | Op::Head
        )
    }

    /// Whether the operation is in the template of the decoders with rotated queries and keys ([`crate::rotary`],
    /// milestone M29): all but the learned positions and LayerNorm.
    pub fn in_rotary(self) -> bool {
        !matches!(self, Op::LearnedPositions | Op::LayerNorm)
    }

    /// Whether this build has the operation's module (`crate::ops`): every operation of library v1 since milestone
    /// M29, in one template or the other.
    pub fn built(self) -> bool {
        self.in_gpt2() || self.in_rotary()
    }
}

/// The template a description's model is proved by, with its sizes (milestone M29).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Template {
    /// GPT-2's decoder, `intgpt2-v1` ([`crate::gpt2`]).
    Gpt2(Sizes),
    /// The decoders whose queries and keys are rotated, `intgemma3-v1` or, since milestone M30, `intllama3-v1`
    /// ([`crate::rotary`]; the sizes' form says which).
    Rotary(rotary::Sizes),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Norm {
    LayerNorm,
    RmsNorm { offset_one: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bias {
    All,
    Qkv,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    GeluTanh,
    Gelu,
    Silu,
    Relu,
}

/// A model's description, read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Desc<'a> {
    pub model: &'a str,
    pub semantics: Option<&'a str>,
    pub layers: usize,
    pub width: usize,
    pub heads: usize,
    pub kv_heads: usize,
    pub head_size: usize,
    pub mlp_width: usize,
    pub vocab: usize,
    pub context: usize,
    pub exp_table: Option<usize>,
    pub activation_table: Option<usize>,
    pub tied: bool,
    /// `Some("sqrt-width")` where the embedding is scaled.
    pub embedding_scale: Option<&'a str>,
    pub learned_positions: bool,
    pub norm: Norm,
    pub norm_eps: &'a str,
    pub attention_bias: Bias,
    pub qk_norm: bool,
    /// `None`, or the rule and its words as one string.
    pub rotation: Option<(&'a str, &'a str)>,
    /// `None`, or the window's size and the layers it holds in.
    pub window: Option<(usize, Vec<usize>)>,
    pub post_norms: bool,
    pub gated: bool,
    pub mlp_bias: bool,
    pub activation: Act,
    pub softcap: Option<&'a str>,
}

/// SHA-256 of a description's bytes: what the transcript and the public values carry.
pub fn digest(text: &[u8]) -> [u8; 32] {
    Sha256::digest(text).into()
}

fn int(key: &str, w: &str) -> Result<usize, String> {
    let ok = !w.is_empty() && w.len() <= 9 && w.bytes().all(|b| b.is_ascii_digit()) && (w == "0" || !w.starts_with('0'));
    if !ok {
        return Err(format!("the description: {key}: {w} is not an integer of this format"));
    }
    Ok(w.parse::<usize>().unwrap_or(0))
}

fn real(key: &str, w: &str) -> Result<(), String> {
    let ok = !w.is_empty() && w.len() <= 32 && w.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'e' | b'-' | b'+'));
    if ok && w.bytes().next().is_some_and(|b| b.is_ascii_digit()) {
        Ok(())
    } else {
        Err(format!("the description: {key}: {w} is not a number of this format"))
    }
}

impl<'a> Desc<'a> {
    /// Reads a description; the reason it is not one of format 1 otherwise.
    pub fn parse(bytes: &'a [u8]) -> Result<Desc<'a>, String> {
        if bytes.len() > MAX_BYTES {
            return Err("the description: longer than this format allows".into());
        }
        let text = core::str::from_utf8(bytes).map_err(|_| String::from("the description: not ASCII"))?;
        if !text.is_ascii() || text.contains('\r') || text.contains('\t') || !text.ends_with('\n') {
            return Err("the description: not ASCII lines, each ending in a new line".into());
        }
        let mut fields: Vec<(&str, Vec<&str>)> = Vec::new();
        for line in text[..text.len() - 1].split('\n') {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let words: Vec<&str> = line.split(' ').collect();
            if words.iter().any(|w| w.is_empty()) || words.len() < 2 {
                return Err(format!("the description: the line {line:?} is not a key and its words, one space apart"));
            }
            fields.push((words[0], words[1..].to_vec()));
        }
        if fields.len() != KEYS.len() || fields.iter().zip(KEYS).any(|((k, _), want)| *k != want) {
            let got: Vec<&str> = fields.iter().map(|(k, _)| *k).collect();
            return Err(format!("the description: its fields are {got:?}, not those of format 1 in their order"));
        }
        let v = |k: usize| -> &[&'a str] { &fields[k].1 };
        let one = |k: usize| -> Result<&'a str, String> {
            match v(k) {
                [w] => Ok(*w),
                _ => Err(format!("the description: {} takes one word", KEYS[k])),
            }
        };
        let num = |k: usize| -> Result<usize, String> { int(KEYS[k], one(k)?) };
        let opt_num = |k: usize| -> Result<Option<usize>, String> {
            let w = one(k)?;
            if w == "none" {
                Ok(None)
            } else {
                int(KEYS[k], w).map(Some)
            }
        };
        let yes_no = |k: usize, yes: &str, no: &str| -> Result<bool, String> {
            match one(k)? {
                w if w == yes => Ok(true),
                w if w == no => Ok(false),
                w => Err(format!("the description: {}: {w} is neither {yes} nor {no}", KEYS[k])),
            }
        };
        if one(0)? != "1" {
            return Err("the description: not of format 1".into());
        }
        let semantics = match one(2)? {
            "none" => None,
            s => Some(s),
        };
        let (tied, embedding_scale) = match v(13) {
            [t] => (*t, None),
            [t, s, x] if *s == "scale" && *x == "sqrt-width" => (*t, Some(*x)),
            _ => return Err("the description: embedding is tied or untied, then scale sqrt-width or nothing".into()),
        };
        let tied = match tied {
            "tied" => true,
            "untied" => false,
            w => return Err(format!("the description: embedding: {w} is neither tied nor untied")),
        };
        let norm = match v(15) {
            ["layernorm"] => Norm::LayerNorm,
            ["rmsnorm"] => Norm::RmsNorm { offset_one: false },
            ["rmsnorm", "offset-one"] => Norm::RmsNorm { offset_one: true },
            _ => return Err("the description: norm is layernorm, rmsnorm or rmsnorm offset-one".into()),
        };
        let norm_eps = one(16)?;
        real(KEYS[16], norm_eps)?;
        let attention_bias = match one(17)? {
            "all" => Bias::All,
            "qkv" => Bias::Qkv,
            "none" => Bias::None,
            w => return Err(format!("the description: attention-bias: {w} is not all, qkv or none")),
        };
        let rotation = match v(19) {
            ["none"] => None,
            [rule, rest @ ..] if !rest.is_empty() => {
                if !rule.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') {
                    return Err(format!("the description: rotation: {rule} is not a rule's name"));
                }
                for w in rest {
                    if real(KEYS[19], w).is_err() && !w.bytes().all(|b| b.is_ascii_lowercase() || b == b'-') {
                        return Err(format!("the description: rotation: {w} is neither a number nor a name"));
                    }
                }
                // The words after the rule, as one slice of the text.
                let line = text.lines().find(|l| l.starts_with("rotation ")).unwrap_or("");
                Some((*rule, line["rotation ".len() + rule.len()..].trim_start()))
            }
            _ => return Err("the description: rotation is none, or a rule and its words".into()),
        };
        let window = match v(20) {
            ["none"] => None,
            [size, "layers", layers @ ..] if !layers.is_empty() => {
                let size = int(KEYS[20], size)?;
                let mut at = Vec::with_capacity(layers.len());
                for w in layers {
                    let l = int(KEYS[20], w)?;
                    if at.last().is_some_and(|&p| p >= l) {
                        return Err("the description: window: the layers are not in increasing order".into());
                    }
                    at.push(l);
                }
                Some((size, at))
            }
            _ => return Err("the description: window is none, or a size, layers, and the layers".into()),
        };
        let gated = match one(22)? {
            "plain" => false,
            "gated" => true,
            w => return Err(format!("the description: mlp: {w} is neither plain nor gated")),
        };
        let activation = match one(24)? {
            "gelu-tanh" => Act::GeluTanh,
            "gelu" => Act::Gelu,
            "silu" => Act::Silu,
            "relu" => Act::Relu,
            w => return Err(format!("the description: activation: {w} is not gelu-tanh, gelu, silu or relu")),
        };
        let softcap = match v(25) {
            ["none"] => None,
            _ => {
                let line = text.lines().find(|l| l.starts_with("softcap ")).unwrap_or("");
                Some(&line["softcap ".len()..])
            }
        };
        let d = Desc {
            model: one(1)?,
            semantics,
            layers: num(3)?,
            width: num(4)?,
            heads: num(5)?,
            kv_heads: num(6)?,
            head_size: num(7)?,
            mlp_width: num(8)?,
            vocab: num(9)?,
            context: num(10)?,
            exp_table: opt_num(11)?,
            activation_table: opt_num(12)?,
            tied,
            embedding_scale,
            learned_positions: yes_no(14, "learned", "none")?,
            norm,
            norm_eps,
            attention_bias,
            qk_norm: yes_no(18, "yes", "none")?,
            rotation,
            window,
            post_norms: yes_no(21, "yes", "none")?,
            gated,
            mlp_bias: yes_no(23, "yes", "no")?,
            activation,
            softcap,
        };
        let pos = |x: usize| x > 0;
        if !(pos(d.layers) && pos(d.width) && pos(d.heads) && pos(d.kv_heads) && pos(d.head_size) && pos(d.mlp_width) && pos(d.vocab) && pos(d.context)) {
            return Err("the description: a size is zero".into());
        }
        if d.heads % d.kv_heads != 0 {
            return Err("the description: the heads are not a whole number of groups of keys and values".into());
        }
        if let Some((_, at)) = &d.window {
            if at.last().is_some_and(|&l| l >= d.layers) {
                return Err("the description: window: a layer beyond the model's".into());
            }
        }
        Ok(d)
    }

    /// The operations of library v1 the model takes, each once, in [`Op`]'s order; and the parts of the
    /// description that library v1 does not hold.
    pub fn ops(&self) -> (Vec<Op>, Vec<&'static str>) {
        let mut ops = Vec::from([Op::Embedding, Op::Linear, Op::Attention, Op::ActivationTable, Op::Residual, Op::Head]);
        if self.learned_positions {
            ops.push(Op::LearnedPositions);
        }
        ops.push(match self.norm {
            Norm::LayerNorm => Op::LayerNorm,
            Norm::RmsNorm { .. } => Op::RmsNorm,
        });
        if self.qk_norm {
            ops.push(Op::QkNorm);
        }
        if self.rotation.is_some() {
            ops.push(Op::Rotation);
        }
        if self.window.is_some() {
            ops.push(Op::SlidingWindow);
        }
        if self.gated {
            ops.push(Op::GatedMlp);
        }
        ops.sort();
        let mut beyond = Vec::new();
        if self.softcap.is_some() {
            beyond.push("soft caps");
        }
        (ops, beyond)
    }

    /// What GPT-2's template lacks to prove the model: the operations not in it, then the forms of its operations
    /// that only GPT-2's are built in. Empty for GPT-2's decoder.
    pub fn missing(&self) -> Vec<&'static str> {
        let (ops, beyond) = self.ops();
        let mut out: Vec<&'static str> = ops.iter().filter(|o| !o.in_gpt2()).map(|o| o.name()).collect();
        out.extend(beyond);
        let forms = [
            (self.semantics != core::str::from_utf8(SEMANTICS).ok(), "an integer semantics other than intgpt2-v1"),
            (!self.tied, "an untied embedding"),
            (self.embedding_scale.is_some(), "a scaled embedding"),
            (self.kv_heads != self.heads, "grouped keys and values"),
            (self.attention_bias != Bias::All || !self.mlp_bias, "a linear layer without a bias"),
            (self.post_norms, "norms after the attention and the MLP"),
            (self.activation != Act::GeluTanh, "an activation other than GPT-2's GELU"),
            (self.norm == Norm::LayerNorm && !self.learned_positions, "LayerNorm without learned positions"),
        ];
        out.extend(forms.iter().filter(|(lacks, _)| *lacks).map(|(_, name)| *name));
        out
    }

    /// GPT-2's sizes, for a description of GPT-2's decoder; the reason this build cannot prove it otherwise.
    pub fn gpt2_sizes(&self) -> Result<Sizes, String> {
        let missing = self.missing();
        if !missing.is_empty() {
            return Err(format!("the description: this program does not prove {}", missing.join(", ")));
        }
        let (Some(n_exp), Some(n_gelu)) = (self.exp_table, self.activation_table) else {
            return Err("the description: the tables' sizes are not given".into());
        };
        let pow2 = |x: usize| x.is_power_of_two();
        if !pow2(self.head_size) || !pow2(n_gelu) || self.heads * self.head_size != self.width {
            return Err("the description: a head's size and the activation table's are not powers of two, or the heads are not the width".into());
        }
        let s = Sizes {
            n_layer: self.layers,
            d: self.width,
            heads: self.heads,
            dh_log: self.head_size.trailing_zeros(),
            f: self.mlp_width,
            vocab: self.vocab,
            n_ctx: self.context,
            n_exp,
            gelu_log: n_gelu.trailing_zeros(),
        };
        if !s.in_range() {
            return Err("the description: the sizes are out of range".into());
        }
        Ok(s)
    }

    /// What the template of the rotated decoders lacks to prove the model (milestone M29): the operations not in
    /// it, then the forms of its operations that only Gemma 3's are built in. Empty for Gemma 3's decoder.
    pub fn rotary_missing(&self) -> Vec<&'static str> {
        let (ops, beyond) = self.ops();
        let mut out: Vec<&'static str> = ops.iter().filter(|o| !o.in_rotary()).map(|o| o.name()).collect();
        out.extend(beyond);
        // Gemma 3's rotation: the rule `default`, a base for the global blocks and one for the local blocks. The
        // angles are the weights file's tables (`R`); the description names their rule.
        let two_bases = self.rotation.is_some_and(|(rule, words)| {
            let w: Vec<&str> = words.split(' ').collect();
            rule == "default" && w.len() == 3 && w[1] == "local"
        });
        let forms = [
            (self.semantics != core::str::from_utf8(rotary::SEMANTICS).ok(), "an integer semantics other than intgemma3-v1"),
            (!self.tied, "an untied embedding"),
            (self.embedding_scale.is_none(), "an embedding not scaled"),
            (self.attention_bias != Bias::None || self.mlp_bias, "a linear layer with a bias"),
            (self.norm == Norm::RmsNorm { offset_one: false }, "RMSNorm without the gain's offset one"),
            (!self.qk_norm, "no norms on the queries and keys"),
            (!self.post_norms, "no norms after the attention and the MLP"),
            (!self.gated, "an MLP that is not gated"),
            (self.activation != Act::GeluTanh, "an activation other than GELU's tanh form"),
            (self.rotation.is_some() && !two_bases, "a rotation other than Gemma 3's two bases"),
            (self.rotation.is_none(), "no rotation"),
            (self.window.is_none(), "no sliding window"),
        ];
        out.extend(forms.iter().filter(|(lacks, _)| *lacks).map(|(_, name)| *name));
        out
    }

    /// The sizes of a model of the rotated decoders' template (milestone M29); the reason this build cannot prove
    /// it otherwise.
    pub fn rotary_sizes(&self) -> Result<rotary::Sizes, String> {
        let missing = self.rotary_missing();
        if !missing.is_empty() {
            return Err(format!("the description: this program does not prove {}", missing.join(", ")));
        }
        let (Some(n_exp), Some(n_gelu), Some((window, layers))) = (self.exp_table, self.activation_table, self.window.as_ref()) else {
            return Err("the description: the tables' sizes are not given".into());
        };
        if !n_gelu.is_power_of_two() || layers.iter().any(|&l| l >= 64) {
            return Err("the description: the activation table's entries are not a power of two, or a window's layer is past 63".into());
        }
        let s = rotary::Sizes {
            n_layer: self.layers,
            d: self.width,
            heads: self.heads,
            kv_heads: self.kv_heads,
            dh: self.head_size,
            f: self.mlp_width,
            vocab: self.vocab,
            context: self.context,
            n_exp,
            gelu_log: n_gelu.trailing_zeros(),
            window: *window,
            local: layers.iter().fold(0u64, |a, &l| a | 1 << l),
            form: rotary::Form::Gemma3,
        };
        if !s.in_range() {
            return Err("the description: the sizes are out of range".into());
        }
        Ok(s)
    }

    /// What the template of the rotated decoders lacks to prove a model of Llama 3's integers (milestone M30): the
    /// operations not in it, then the forms of its operations that only Llama 3's are built in. Empty for Llama 3's
    /// decoders, tied or not.
    pub fn llama_missing(&self) -> Vec<&'static str> {
        let (ops, beyond) = self.ops();
        let mut out: Vec<&'static str> = ops.iter().filter(|o| !o.in_rotary()).map(|o| o.name()).collect();
        out.extend(beyond);
        let forms = [
            (self.semantics != core::str::from_utf8(rotary::LLAMA3_SEMANTICS).ok(), "an integer semantics other than intllama3-v1"),
            (self.embedding_scale.is_some(), "a scaled embedding"),
            (self.attention_bias != Bias::None || self.mlp_bias, "a linear layer with a bias"),
            (self.norm == Norm::RmsNorm { offset_one: true }, "RMSNorm with the gain's offset one"),
            (self.qk_norm, "norms on the queries and keys"),
            (self.post_norms, "norms after the attention and the MLP"),
            (!self.gated, "an MLP that is not gated"),
            (self.activation != Act::Silu, "an activation other than SiLU"),
            (self.rotation.is_some_and(|(rule, _)| rule != "llama3"), "a rotation other than Llama 3's"),
            (self.rotation.is_none(), "no rotation"),
            (self.window.is_some(), "a sliding window"),
        ];
        out.extend(forms.iter().filter(|(lacks, _)| *lacks).map(|(_, name)| *name));
        out
    }

    /// The sizes of a model of Llama 3's integers, in the rotated decoders' template (milestone M30); the reason this
    /// build cannot prove it otherwise.
    pub fn llama_sizes(&self) -> Result<rotary::Sizes, String> {
        let missing = self.llama_missing();
        if !missing.is_empty() {
            return Err(format!("the description: this program does not prove {}", missing.join(", ")));
        }
        let (Some(n_exp), Some(n_act)) = (self.exp_table, self.activation_table) else {
            return Err("the description: the tables' sizes are not given".into());
        };
        if !n_act.is_power_of_two() {
            return Err("the description: the activation table's entries are not a power of two".into());
        }
        let s = rotary::Sizes {
            n_layer: self.layers,
            d: self.width,
            heads: self.heads,
            kv_heads: self.kv_heads,
            dh: self.head_size,
            f: self.mlp_width,
            vocab: self.vocab,
            context: self.context,
            n_exp,
            gelu_log: n_act.trailing_zeros(),
            window: 0,
            local: 0,
            form: rotary::Form::Llama3 { tied: self.tied },
        };
        if !s.in_range() {
            return Err("the description: the sizes are out of range".into());
        }
        Ok(s)
    }

    /// The template of the model and its sizes, by the description's integer semantics (milestone M29); the reason
    /// this build cannot prove it otherwise. A description of GPT-2's semantics is refused as [`Desc::gpt2_sizes`]
    /// refuses it, word for word as before M29.
    pub fn template(&self) -> Result<Template, String> {
        match self.semantics {
            Some(s) if s.as_bytes() == SEMANTICS => self.gpt2_sizes().map(Template::Gpt2),
            Some(s) if s.as_bytes() == rotary::SEMANTICS => self.rotary_sizes().map(Template::Rotary),
            Some(s) if s.as_bytes() == rotary::LLAMA3_SEMANTICS => self.llama_sizes().map(Template::Rotary),
            Some(s) => Err(format!("the description: this program does not prove the integer semantics {s}")),
            None => Err("the description: this program does not prove a model without integer semantics".into()),
        }
    }
}

/// The description of a model of GPT-2's decoder of sizes `s`, named `model`, without comments: what
/// `convert/intgpt2/describe.py` writes after its comments for GPT-2's `config.json`, and the description of the
/// tests' synthetic models.
pub fn gpt2_text(model: &str, s: &Sizes) -> String {
    let mut t = String::new();
    let mut put = |k: &str, v: String| {
        t.push_str(k);
        t.push(' ');
        t.push_str(&v);
        t.push('\n');
    };
    put("format", "1".into());
    put("model", model.into());
    put("semantics", String::from_utf8_lossy(SEMANTICS).into());
    put("layers", format!("{}", s.n_layer));
    put("width", format!("{}", s.d));
    put("heads", format!("{}", s.heads));
    put("kv-heads", format!("{}", s.heads));
    put("head-size", format!("{}", 1usize << s.dh_log));
    put("mlp-width", format!("{}", s.f));
    put("vocab", format!("{}", s.vocab));
    put("context", format!("{}", s.n_ctx));
    put("exp-table", format!("{}", s.n_exp));
    put("activation-table", format!("{}", 1usize << s.gelu_log));
    put("embedding", "tied".into());
    put("positions", "learned".into());
    put("norm", "layernorm".into());
    put("norm-eps", "1e-05".into());
    put("attention-bias", "all".into());
    put("qk-norm", "none".into());
    put("rotation", "none".into());
    put("window", "none".into());
    put("post-norms", "none".into());
    put("mlp", "plain".into());
    put("mlp-bias", "yes".into());
    put("activation", "gelu-tanh".into());
    put("softcap", "none".into());
    t
}

/// The rotation line of the descriptions of the tests' synthetic models of Llama 3's integers: Llama 3.2 1B's.
pub const LLAMA_ROTATION: &str = "llama3 500000.0 factor 32.0 low 1.0 high 4.0 original 8192";

/// The description of a model of the rotated decoders' template with Gemma 3's integers, of sizes `s`, named
/// `model`, without comments (milestone M29): what `convert/intgpt2/describe.py` writes after its comments for Gemma
/// 3's `config.json` of these sizes, and the description of the tests' synthetic models. For sizes of Llama 3's
/// form, [`llama_text`] with [`LLAMA_ROTATION`].
pub fn rotary_text(model: &str, s: &rotary::Sizes) -> String {
    if s.llama() {
        return llama_text(model, s, LLAMA_ROTATION);
    }
    let mut t = String::new();
    let mut put = |k: &str, v: String| {
        t.push_str(k);
        t.push(' ');
        t.push_str(&v);
        t.push('\n');
    };
    put("format", "1".into());
    put("model", model.into());
    put("semantics", String::from_utf8_lossy(rotary::SEMANTICS).into());
    put("layers", format!("{}", s.n_layer));
    put("width", format!("{}", s.d));
    put("heads", format!("{}", s.heads));
    put("kv-heads", format!("{}", s.kv_heads));
    put("head-size", format!("{}", s.dh));
    put("mlp-width", format!("{}", s.f));
    put("vocab", format!("{}", s.vocab));
    put("context", format!("{}", s.context));
    put("exp-table", format!("{}", s.n_exp));
    put("activation-table", format!("{}", 1usize << s.gelu_log));
    put("embedding", "tied scale sqrt-width".into());
    put("positions", "none".into());
    put("norm", "rmsnorm offset-one".into());
    put("norm-eps", "1e-06".into());
    put("attention-bias", "none".into());
    put("qk-norm", "yes".into());
    put("rotation", "default 1000000.0 local 10000.0".into());
    let layers: Vec<String> = (0..s.n_layer).filter(|&l| s.is_local(l)).map(|l| format!("{l}")).collect();
    put("window", format!("{} layers {}", s.window, layers.join(" ")));
    put("post-norms", "yes".into());
    put("mlp", "gated".into());
    put("mlp-bias", "no".into());
    put("activation", "gelu-tanh".into());
    put("softcap", "none".into());
    t
}

/// The description of a model of Llama 3's integers of sizes `s`, named `model`, its rotation's line `rotation`,
/// without comments (milestone M30): what `convert/intgpt2/describe.py` writes after its comments for a Llama 3
/// `config.json` of these sizes.
pub fn llama_text(model: &str, s: &rotary::Sizes, rotation: &str) -> String {
    let mut t = String::new();
    let mut put = |k: &str, v: String| {
        t.push_str(k);
        t.push(' ');
        t.push_str(&v);
        t.push('\n');
    };
    put("format", "1".into());
    put("model", model.into());
    put("semantics", String::from_utf8_lossy(rotary::LLAMA3_SEMANTICS).into());
    put("layers", format!("{}", s.n_layer));
    put("width", format!("{}", s.d));
    put("heads", format!("{}", s.heads));
    put("kv-heads", format!("{}", s.kv_heads));
    put("head-size", format!("{}", s.dh));
    put("mlp-width", format!("{}", s.f));
    put("vocab", format!("{}", s.vocab));
    put("context", format!("{}", s.context));
    put("exp-table", format!("{}", s.n_exp));
    put("activation-table", format!("{}", 1usize << s.gelu_log));
    put("embedding", if s.tied() { "tied" } else { "untied" }.into());
    put("positions", "none".into());
    put("norm", "rmsnorm".into());
    put("norm-eps", "1e-05".into());
    put("attention-bias", "none".into());
    put("qk-norm", "none".into());
    put("rotation", rotation.into());
    put("window", "none".into());
    put("post-norms", "none".into());
    put("mlp", "gated".into());
    put("mlp-bias", "no".into());
    put("activation", "silu".into());
    put("softcap", "none".into());
    t
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;

    fn read(name: &str) -> std::vec::Vec<u8> {
        let path = std::format!("{}/../../../descriptions/{name}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
    }

    fn without_comments(b: &[u8]) -> String {
        let t = core::str::from_utf8(b).unwrap();
        t.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| std::format!("{l}\n")).collect()
    }

    #[test]
    fn gpt2s_description_is_gpt2s_sizes() {
        let b = read("gpt2-124m.txt");
        let d = Desc::parse(&b).expect("GPT-2's description");
        assert_eq!(d.gpt2_sizes(), Ok(Sizes::GPT2));
        assert_eq!(without_comments(&b), gpt2_text("gpt2-124m", &Sizes::GPT2));
        let (ops, beyond) = d.ops();
        assert!(ops.iter().all(|o| o.built()) && beyond.is_empty());
        assert_eq!(ops.len(), 8);
    }

    #[test]
    fn the_three_models_of_stage_2_are_described() {
        for (file, want) in [
            ("gemma-3-270m.txt", std::vec!["RMSNorm", "query and key norms", "rotation", "sliding window", "gated MLP"]),
            ("llama-3.2-1b.txt", std::vec!["RMSNorm", "rotation", "gated MLP"]),
            ("llama-3.1-8b.txt", std::vec!["RMSNorm", "rotation", "gated MLP"]),
        ] {
            let b = read(file);
            let d = Desc::parse(&b).unwrap_or_else(|e| panic!("{file}: {e}"));
            let (ops, beyond) = d.ops();
            let beyond_gpt2: std::vec::Vec<&str> = ops.iter().filter(|o| !o.in_gpt2()).map(|o| o.name()).collect();
            assert_eq!(beyond_gpt2, want, "{file}");
            assert!(ops.iter().all(|o| o.built() && o.in_rotary()), "{file}: every operation in the rotated decoders' template");
            assert!(beyond.is_empty(), "{file}: every operation in library v1");
            let refused = d.gpt2_sizes().expect_err("not GPT-2's decoder");
            assert!(refused.starts_with("the description: this program does not prove RMSNorm"), "{file}: {refused}");
        }
        // Gemma 3 270M is the rotated decoders' (milestone M29); the Llamas the same template in Llama 3's form
        // (milestone M30), each with its rotation's rule as config.json gives it.
        let d = read("gemma-3-270m.txt");
        assert_eq!(Desc::parse(&d).and_then(|d| d.template()), Ok(Template::Rotary(rotary::GEMMA3)));
        assert_eq!(without_comments(&d), rotary_text("gemma-3-270m", &rotary::GEMMA3));
        for (file, name, s, rotation) in [
            ("llama-3.2-1b.txt", "llama-3.2-1b", rotary::LLAMA32_1B, LLAMA_ROTATION),
            ("llama-3.1-8b.txt", "llama-3.1-8b", rotary::LLAMA31_8B, "llama3 500000.0 factor 8.0 low 1.0 high 4.0 original 8192"),
        ] {
            let b = read(file);
            assert_eq!(Desc::parse(&b).and_then(|d| d.template()), Ok(Template::Rotary(s)), "{file}");
            assert_eq!(without_comments(&b), llama_text(name, &s, rotation), "{file}");
        }
    }

    #[test]
    fn a_changed_gemma3_description_is_refused_by_its_template() {
        let good = String::from_utf8(read("gemma-3-270m.txt")).unwrap();
        for (from, to, why) in [
            ("norm rmsnorm offset-one", "norm layernorm", "LayerNorm"),
            ("norm rmsnorm offset-one", "norm rmsnorm", "RMSNorm without the gain's offset one"),
            ("qk-norm yes", "qk-norm none", "no norms on the queries and keys"),
            ("post-norms yes", "post-norms none", "no norms after the attention and the MLP"),
            ("mlp gated", "mlp plain", "an MLP that is not gated"),
            ("activation gelu-tanh", "activation silu", "an activation other than GELU's tanh form"),
            ("rotation default 1000000.0 local 10000.0", "rotation default 1000000.0", "a rotation other than Gemma 3's two bases"),
            ("attention-bias none", "attention-bias qkv", "a linear layer with a bias"),
            ("embedding tied scale sqrt-width", "embedding tied", "an embedding not scaled"),
            ("positions none", "positions learned", "learned positions"),
        ] {
            let b = good.replace(from, to);
            assert_ne!(b, good, "{from}");
            let e = Desc::parse(b.as_bytes()).and_then(|d| d.template()).expect_err(to);
            assert!(e.starts_with("the description: this program does not prove ") && e.contains(why), "{to}: {e}");
        }
        let b = good.replace("semantics intgemma3-v1", "semantics intgemma3-v2");
        let e = Desc::parse(b.as_bytes()).and_then(|d| d.template()).expect_err("v2");
        assert_eq!(e, "the description: this program does not prove the integer semantics intgemma3-v2");
    }

    #[test]
    fn a_changed_or_misordered_description_is_refused() {
        let good = gpt2_text("synth", &Sizes::GPT2);
        assert!(Desc::parse(good.as_bytes()).is_ok());
        let bad = [
            good.replace("format 1", "format 2"),
            good.replace("layers 12\n", ""),
            good.replace("layers 12\nwidth 768\n", "width 768\nlayers 12\n"),
            good.replace("heads 12\n", "heads 012\n"),
            good.replace("heads 12\n", "heads  12\n"),
            good.replace("norm layernorm", "norm batchnorm"),
            good.replace('\n', "\r\n"),
            good.trim_end().into(),
            good.replace("window none", "window 512 layers 3 2"),
            good.replace("window none", "window 512 layers 12"),
            good.replace("kv-heads 12", "kv-heads 5"),
        ];
        for b in bad {
            assert!(Desc::parse(b.as_bytes()).is_err(), "{b}");
        }
        // Parsed, but not a model this build proves.
        for (from, to, why) in [
            ("activation gelu-tanh", "activation silu", "an activation other than GPT-2's GELU"),
            ("kv-heads 12", "kv-heads 4", "grouped keys and values"),
            ("semantics intgpt2-v1", "semantics none", "an integer semantics other than intgpt2-v1"),
            ("softcap none", "softcap final 30.0", "soft caps"),
            ("embedding tied", "embedding untied", "an untied embedding"),
        ] {
            let b = good.replace(from, to);
            let d = Desc::parse(b.as_bytes()).expect(to);
            let e = d.gpt2_sizes().expect_err(to);
            assert!(e.contains(why), "{to}: {e}");
        }
        assert_eq!(digest(good.as_bytes()), digest(good.as_bytes()));
        assert_ne!(digest(good.as_bytes()), digest(std::format!("# a comment\n{good}").as_bytes()));
    }
}
