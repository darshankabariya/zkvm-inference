//! How a request is cut into calls of the forward pass, and how many hints it has (SPEC-0002,
//! section 8).
//!
//! The order of the hints is the order in which the forward pass asks for its products, and that
//! depends on the calls. So the calls are fixed here, in one place: the guest, the witness and the
//! native check all take them from [`calls`].

use alloc::vec::Vec;

use intgpt2_model::product::packed_len;
use intgpt2_model::{Config, Error, Logits, Model, NoObserver, Products};

/// One call of `Model::extend`: the positions `first..end`, with or without the output head.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Call {
    pub first: usize,
    pub end: usize,
    /// True for the call whose positions predict the reply tokens: the head is evaluated at each.
    pub head: bool,
}

impl Call {
    pub fn logits(&self) -> Logits {
        if self.head {
            Logits::All
        } else {
            Logits::None
        }
    }
}

/// The calls for a request of `p` prompt tokens and `r` reply tokens, both at least 1.
///
/// Positions `0..p - 1` without the output head (no call if `p` is 1), positions
/// `p - 1..p + r - 1` with it, and the last position without it. The head is needed only where a
/// reply token is predicted. The last reply token predicts nothing; its position is processed all
/// the same, so that a request has the `p + r` positions the estimates count.
pub fn calls(p: usize, r: usize) -> impl Iterator<Item = Call> {
    assert!(
        p >= 1 && r >= 1,
        "a prompt and a reply have at least one token each"
    );
    [
        (p > 1).then_some(Call {
            first: 0,
            end: p - 1,
            head: false,
        }),
        Some(Call {
            first: p - 1,
            end: p + r - 1,
            head: true,
        }),
        Some(Call {
            first: p + r - 1,
            end: p + r,
            head: false,
        }),
    ]
    .into_iter()
    .flatten()
}

/// The number of hinted values of a request: the results of every matrix product of its calls.
///
/// Per call and block: the query, key and value product, the scores and the mix of every head,
/// the projection and the two MLP products; and once, for the call with the head, the logits
/// before requantisation. `None` if the count does not fit a `usize`.
pub fn hint_len(cfg: &Config, p: usize, r: usize) -> Option<usize> {
    let (d, f, h) = (cfg.n_embd, cfg.d_mlp, cfg.n_head);
    let mut total = 0usize;
    for call in calls(p, r) {
        let (first, new) = (call.first, call.end - call.first);
        let linear = new.checked_mul(3 * d + d + f + d)?;
        let attention = h.checked_mul(packed_len(first, new) + new * cfg.d_head())?;
        total = total.checked_add(cfg.n_layer.checked_mul(linear.checked_add(attention)?)?)?;
        if call.head {
            total = total.checked_add(new.checked_mul(cfg.vocab)?)?;
        }
    }
    Some(total)
}

/// The forward pass over the prompt followed by the reply, in the calls of [`calls`]. Returns the
/// logits of the positions that predict a reply token: `r * vocab` values.
pub fn run<P: Products>(
    model: &Model,
    prompt: &[u32],
    reply: &[u32],
    prod: &mut P,
) -> Result<Vec<i32>, Error> {
    if prompt.is_empty() || reply.is_empty() {
        return Err(Error::Positions);
    }
    let tokens: Vec<u32> = prompt.iter().chain(reply).copied().collect();
    let mut st = model.start();
    let mut logits = Vec::new();
    for call in calls(prompt.len(), reply.len()) {
        let out = model.extend(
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

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> Config {
        Config {
            n_layer: 12,
            n_head: 12,
            n_embd: 768,
            n_ctx: 1024,
            vocab: 50257,
            d_mlp: 3072,
            ln_eps: 10,
            n_exp: 22528,
            n_gelu: 16384,
        }
    }

    #[test]
    fn the_calls_cover_every_position_once() {
        for (p, r) in [(1, 1), (1, 5), (2, 1), (4, 5), (16, 16), (512, 512)] {
            let all: Vec<Call> = calls(p, r).collect();
            assert_eq!(all.len(), if p > 1 { 3 } else { 2 });
            assert_eq!(all[0].first, 0);
            assert_eq!(all.last().unwrap().end, p + r);
            for pair in all.windows(2) {
                assert_eq!(pair[0].end, pair[1].first);
            }
            let head: Vec<&Call> = all.iter().filter(|c| c.head).collect();
            assert_eq!(head.len(), 1);
            assert_eq!((head[0].first, head[0].end), (p - 1, p + r - 1));
        }
    }

    #[test]
    fn the_number_of_hints_does_not_depend_on_the_cut() {
        // The count that model/designs.py gives for GPT-2 124M ("hinted"), written out again.
        let c = cfg();
        for (p, r) in [(1usize, 1usize), (16, 16), (512, 512), (1, 1023), (1023, 1)] {
            let t = p + r;
            let pairs = t * (t + 1) / 2;
            let want = 12 * t * (3 * 768 + 768 + 3072 + 768)
                + r * 50257
                + 12 * 12 * pairs
                + 12 * t * 12 * 64;
            assert_eq!(hint_len(&c, p, r), Some(want), "{p} + {r}");
        }
        assert_eq!(hint_len(&c, 512, 512), Some(195_674_624));
        assert_eq!(hint_len(&c, 16, 16), Some(3_829_264));
    }
}

// ---------------------------------------------------------------------------------------------
// Milestone M10: the count of the hints from the sizes that a model states
// ---------------------------------------------------------------------------------------------
//
// Added below everything else, with no function above changed. `hint_len` counts with the sizes
// of the integer GPT-2, which it reads from that model's `Config`. A second architecture has the
// same seven kinds of product with other sizes (`SPEC-0004`, section 7), so the count is also
// made from an `intgpt2_model::Shape`, which each model states for itself.
//
// The function is generic, though `&Shape` is all its callers pass. A generic function is
// compiled where it is used and not into this crate's own code, and that keeps the guest program
// of the integer GPT-2 the recorded file: with the same function not generic, the program built
// from this crate had the recorded size and another SHA-256 (`research/runs/M10-exit-test.md`).

/// The number of hinted values of a request of `p` prompt and `r` reply tokens, for a model whose
/// products have the sizes of `shape`: [`hint_len`] with those sizes in place of the ones of the
/// integer GPT-2. `None` if the count does not fit a `usize`.
pub fn hint_len_of<S: core::borrow::Borrow<intgpt2_model::Shape>>(
    shape: S,
    p: usize,
    r: usize,
) -> Option<usize> {
    let shape = shape.borrow();
    let per_position = shape
        .attn
        .checked_add(shape.proj)?
        .checked_add(shape.fc)?
        .checked_add(shape.mlp_proj)?;
    let mut total = 0usize;
    for call in calls(p, r) {
        let (first, new) = (call.first, call.end - call.first);
        let linear = new.checked_mul(per_position)?;
        let per_head = packed_len(first, new).checked_add(new.checked_mul(shape.d_head)?)?;
        let attention = shape.n_head.checked_mul(per_head)?;
        total = total.checked_add(shape.n_layer.checked_mul(linear.checked_add(attention)?)?)?;
        if call.head {
            total = total.checked_add(new.checked_mul(shape.vocab)?)?;
        }
    }
    Some(total)
}

#[cfg(test)]
mod shape_tests {
    use super::*;
    use intgpt2_model::Shape;

    #[test]
    fn the_count_from_the_shape_of_the_integer_gpt2_is_the_count_of_its_config() {
        for (n_layer, n_head, n_embd, vocab, d_mlp) in
            [(12, 12, 768, 50257, 3072), (2, 2, 16, 64, 64), (3, 3, 24, 48, 40), (1, 1, 1, 1, 1)]
        {
            let c = Config {
                n_layer,
                n_head,
                n_embd,
                n_ctx: 1024,
                vocab,
                d_mlp,
                ln_eps: 10,
                n_exp: 22528,
                n_gelu: 16384,
            };
            for (p, r) in [(1usize, 1usize), (1, 5), (2, 1), (4, 5), (16, 16), (512, 512), (1023, 1)] {
                assert_eq!(hint_len_of(&c.shape(), p, r), hint_len(&c, p, r), "{p} + {r}");
            }
        }
    }

    #[test]
    fn the_count_of_another_shape() {
        // The sizes of Gemma 3 270M (SPEC-0004, section 3) and the formula of its section 7.3,
        // written out again.
        let s = Shape {
            n_layer: 18,
            n_head: 4,
            attn: 1536,
            d_head: 256,
            proj: 640,
            fc: 4096,
            mlp_proj: 640,
            vocab: 262144,
        };
        for (p, r) in [(1usize, 1usize), (16, 16), (512, 512), (1, 1023), (1023, 1)] {
            let t = p + r;
            let want = 18 * t * (1536 + 640 + 4096 + 640)
                + 18 * 4 * (t * (t + 1) / 2)
                + 18 * 4 * t * 256
                + r * 262144;
            assert_eq!(hint_len_of(&s, p, r), Some(want), "{p} + {r}");
        }
        assert_eq!(hint_len_of(&s, 16, 16), Some(8_803_456));
        assert_eq!(hint_len_of(&s, 512, 512), Some(318_279_680));
        // A count that does not fit.
        let huge = Shape { vocab: usize::MAX, ..s };
        assert_eq!(hint_len_of(&huge, 2, 2), None);
    }
}
