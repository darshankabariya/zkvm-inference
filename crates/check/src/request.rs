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
