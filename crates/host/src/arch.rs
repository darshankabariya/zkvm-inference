//! Which integer model a weights file is (milestone M10): the integer GPT-2 of SPEC-0003
//! (`intgpt2_model`) or the integer Gemma 3 of SPEC-0004 (`intgemma3_model`).
//!
//! The first eight bytes of a weights file, its magic, name the specification it follows. The
//! commands of this crate and of `crates/sp1` take any weights file: [`AnyModel`] reads it with
//! the code of its architecture and runs the forward pass that goes with it, and everything
//! above it (digests, requests, the witness, the native run of the check, the tamper cases) is
//! written once. Nothing here is compiled into a guest: each guest program has the one model it
//! proves.

use intgemma3_model as gemma3;
use intgpt2_check::{Checked, Failure, Marks, Seed};
use intgpt2_model as gpt2;
use intgpt2_model::{Error, Logits, NoObserver, Observer, Products, Shape};

/// An architecture: a specification of an integer forward pass, with its weights file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arch {
    /// SPEC-0003, the integer GPT-2.
    Gpt2,
    /// SPEC-0004, the integer Gemma 3.
    Gemma3,
}

impl Arch {
    pub const ALL: [Arch; 2] = [Arch::Gpt2, Arch::Gemma3];

    /// The architecture of a weights file, by its magic. `None` if it has neither.
    pub fn of_file(weights_file: &[u8]) -> Option<Arch> {
        let magic = weights_file.get(..8)?;
        if magic == gpt2::weights::MAGIC {
            Some(Arch::Gpt2)
        } else if magic == gemma3::MAGIC {
            Some(Arch::Gemma3)
        } else {
            None
        }
    }

    /// The architecture a semantics identifier names. `None` for an identifier of neither.
    pub fn of_semantics(id: &[u8]) -> Option<Arch> {
        Arch::ALL
            .into_iter()
            .find(|a| a.semantics_id().as_bytes() == id)
    }

    /// The semantics identifier of the specification.
    pub fn semantics_id(self) -> &'static str {
        match self {
            Arch::Gpt2 => gpt2::SEMANTICS_ID,
            Arch::Gemma3 => gemma3::SEMANTICS_ID,
        }
    }

    /// A short name, as file names and options write it.
    pub fn name(self) -> &'static str {
        match self {
            Arch::Gpt2 => "gpt2",
            Arch::Gemma3 => "gemma3",
        }
    }
}

/// A weights file of either architecture, ready to run.
pub enum AnyModel<'a> {
    Gpt2(gpt2::Model<'a>),
    Gemma3(gemma3::Model<'a>),
}

/// The keys and values of the positions processed so far, for the model that made it.
pub enum AnyState {
    Gpt2(gpt2::State),
    Gemma3(gemma3::State),
}

impl<'a> AnyModel<'a> {
    /// Parses and validates a weights file of either specification.
    pub fn new(weights_file: &'a [u8]) -> Result<Self, Error> {
        match Arch::of_file(weights_file) {
            Some(Arch::Gpt2) => gpt2::Model::new(weights_file).map(AnyModel::Gpt2),
            Some(Arch::Gemma3) => gemma3::Model::new(weights_file).map(AnyModel::Gemma3),
            None => Err(Error::Magic),
        }
    }

    pub fn arch(&self) -> Arch {
        match self {
            AnyModel::Gpt2(_) => Arch::Gpt2,
            AnyModel::Gemma3(_) => Arch::Gemma3,
        }
    }

    pub fn semantics_id(&self) -> &'static str {
        self.arch().semantics_id()
    }

    pub fn vocab(&self) -> usize {
        match self {
            AnyModel::Gpt2(m) => m.w.cfg.vocab,
            AnyModel::Gemma3(m) => m.w.cfg.vocab,
        }
    }

    pub fn n_ctx(&self) -> usize {
        match self {
            AnyModel::Gpt2(m) => m.w.cfg.n_ctx,
            AnyModel::Gemma3(m) => m.w.cfg.n_ctx,
        }
    }

    /// The sizes of the model's products, as the model states them.
    pub fn shape(&self) -> Shape {
        match self {
            AnyModel::Gpt2(m) => m.w.cfg.shape(),
            AnyModel::Gemma3(m) => m.w.cfg.shape(),
        }
    }

    /// The `config` line of the commands: the fields of the header, as
    /// `python -I -m intgpt2.run` prints them for the same file.
    pub fn config_line(&self) -> String {
        match self {
            AnyModel::Gpt2(m) => {
                let c = &m.w.cfg;
                format!(
                    "config n_layer={} n_head={} n_embd={} n_ctx={} vocab={} d_mlp={}",
                    c.n_layer, c.n_head, c.n_embd, c.n_ctx, c.vocab, c.d_mlp
                )
            }
            AnyModel::Gemma3(m) => {
                let c = &m.w.cfg;
                format!(
                    "config n_layer={} n_head={} n_kv_head={} d_head={} n_embd={} n_ctx={} vocab={} d_mlp={} window={}",
                    c.n_layer, c.n_head, c.n_kv_head, c.d_head, c.n_embd, c.n_ctx, c.vocab, c.d_mlp,
                    c.window
                )
            }
        }
    }

    /// A state with no position processed.
    pub fn start(&self) -> AnyState {
        match self {
            AnyModel::Gpt2(m) => AnyState::Gpt2(m.start()),
            AnyModel::Gemma3(m) => AnyState::Gemma3(m.start()),
        }
    }

    /// Processes further tokens and returns the logits asked for. Panics if the state is one of
    /// the other architecture.
    pub fn extend<P: Products, O: Observer>(
        &self,
        st: &mut AnyState,
        tokens: &[u32],
        want: Logits,
        prod: &mut P,
        obs: &mut O,
    ) -> Result<Vec<i32>, Error> {
        match (self, st) {
            (AnyModel::Gpt2(m), AnyState::Gpt2(st)) => m.extend(st, tokens, want, prod, obs),
            (AnyModel::Gemma3(m), AnyState::Gemma3(st)) => m.extend(st, tokens, want, prod, obs),
            _ => panic!("a state of the other architecture"),
        }
    }

    /// The greedy reply to a prompt: `n_new` tokens, each the top token of the logits before it.
    pub fn greedy<P: Products>(
        &self,
        prompt: &[u32],
        n_new: usize,
        prod: &mut P,
    ) -> Result<Vec<u32>, Error> {
        match self {
            AnyModel::Gpt2(m) => gpt2::greedy(m, prompt, n_new, prod),
            AnyModel::Gemma3(m) => gemma3::greedy(m, prompt, n_new, prod),
        }
    }

    /// The forward pass over the prompt followed by the reply, in the calls that the guest makes
    /// (`intgpt2_check::calls`). Returns the logits of the positions that predict a reply token.
    /// For the integer GPT-2 this is `intgpt2_check::run`, as before milestone M10.
    pub fn run<P: Products>(
        &self,
        prompt: &[u32],
        reply: &[u32],
        prod: &mut P,
    ) -> Result<Vec<i32>, Error> {
        match self {
            AnyModel::Gpt2(m) => intgpt2_check::run(m, prompt, reply, prod),
            AnyModel::Gemma3(m) => {
                if prompt.is_empty() || reply.is_empty() {
                    return Err(Error::Positions);
                }
                let tokens: Vec<u32> = prompt.iter().chain(reply).copied().collect();
                let mut st = m.start();
                let mut logits = Vec::new();
                for call in intgpt2_check::calls(prompt.len(), reply.len()) {
                    let out = m.extend(
                        &mut st,
                        &tokens[call.first..call.end],
                        call.logits(),
                        prod,
                        &mut NoObserver,
                    )?;
                    if call.head {
                        logits = out;
                    }
                }
                Ok(logits)
            }
        }
    }

    /// The implementation of `Products` of mode checked for a request of `p` prompt and `r`
    /// reply tokens of this model, made as its guest makes it: a batch of that one request.
    pub fn checked<'h, M: Marks>(
        &self,
        seed: Seed,
        hints: &'h [i32],
        p: usize,
        r: usize,
        marks: M,
    ) -> Result<Checked<'h, M>, Failure> {
        self.checked_batch(seed, hints, &[(p, r)], marks)
    }

    /// The implementation of `Products` of mode checked for a batch of requests of this model,
    /// made as its guest makes it (milestone M12): `Checked::batch` with the sizes the model
    /// states. `requests`: the numbers of prompt and of reply tokens of each.
    pub fn checked_batch<'h, M: Marks>(
        &self,
        seed: Seed,
        hints: &'h [i32],
        requests: &[(usize, usize)],
        marks: M,
    ) -> Result<Checked<'h, M>, Failure> {
        Checked::batch(seed, hints, &self.shape(), requests, marks)
    }
}
