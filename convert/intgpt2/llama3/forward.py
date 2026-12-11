"""The integer forward pass of SPEC-0005 in NumPy. Reference implementation: integers only.

Section numbers in the comments are those of specs/SPEC-0005-integer-llama3.md. Values are int64 unless they are
operands of a matrix product, which are int32 (the products are exact: SPEC-0005, section 7). What SPEC-0005 takes
unchanged from SPEC-0003 (the rounding shift, Quantise, requantisation, the activation's rule, the attention
weights, the arg-max rule and the three matrix products) is imported from the module `forward` one folder up, and
what it takes from SPEC-0004 (RMSNorm and the rotation) from `gemma3.forward`; neither is written again.

A Model is extended a few positions at a time, like those of SPEC-0003 and SPEC-0004: each block keeps the keys
and values of the positions already processed, and by section 4.12 a pass in one piece and a pass in several
pieces give the same integers; convert/tests/test_llama3.py checks that.

`cache` keeps an int32 copy of each int8 matrix after its first use, which a model of Llama 3.2 1B's size can
afford (4 bytes an entry); with `cache=False` a matrix is widened for each product and dropped after it, which a
model of Llama 3.1 8B's size needs on this laptop.
"""

import numpy as np

from ..forward import (I32_MAX, I32_MIN, SHIFT_CAP, V_MAX, act_bits, argmax_lowest,  # noqa: F401
                       attention_weights, bitlen, digest_i32, gelu as act_rule, isqrt, product_linear,
                       product_mix, product_scores, qk_bits, quantise, requant, rshr)
from ..gemma3.forward import rms_norm, rotate

# ---- constants of the scheme (SPEC-0005, section 3) ----
RES_MAX = (1 << 24) - 1          # residual values are clamped to [-RES_MAX, RES_MAX]; their unit is the file's
ACT_IN_MAX = 1 << 24             # the activation's input (units of 2^-10) is clamped to [-2^24, 2^24]
UP_MAX = (1 << 24) - 1           # the second factor of the hidden value (units of 2^-12)
NRM_FRAC = 24                    # normalised values inside an RMSNorm: units of 2^-24 (SPEC-0004)
GAIN_FRAC = 16                   # gains: units of 2^-16
OUT_FRAC = 20                    # output of an RMSNorm: units of 2^-20
ROT_FRAC = 20                    # rotation tables: units of 2^-20
Z_FRAC = 10                      # attention logits: units of 2^-10
P_BITS = 16                      # attention weights: units of 2^-16
ACT_IN_FRAC = 10                 # SiLU input: units of 2^-10
ACT_OUT_FRAC = 16                # SiLU output, and the MLP's hidden values: units of 2^-16
UP_FRAC = 12                     # the second factor of the hidden value: units of 2^-12
HID_SHIFT = UP_FRAC              # 12: hidden value = rshr(silu * up, 12)
LOGIT_FRAC = 16                  # logits: units of 2^-16


class Model:
    """A weights file ready to run. `arrays` as returned by weights.read()."""

    def __init__(self, cfg, arrays, cache=True):
        self.cfg = cfg
        self.a = arrays
        self.cache = cache
        self.n_layer, self.d, self.f = cfg["n_layer"], cfg["n_embd"], cfg["d_mlp"]
        self.n_head, self.n_kv, self.d_head = cfg["n_head"], cfg["n_kv_head"], cfg["d_head"]
        self.d_att = self.n_head * self.d_head
        self.bits_d = act_bits(self.d)
        self.bits_att = act_bits(self.d_att)
        self.bits_mlp = act_bits(self.f)
        self.qk_max = (1 << qk_bits(self.d_head)) - 1
        self.emb = "head_w" if cfg["tied"] == 1 else "emb_w"
        self.w32 = {}
        # how many values each clamp of the scheme changed since the model was loaded (a diagnostic;
        # it does not influence the result)
        self.clamped = {"residual": 0, "query_in": 0, "key_in": 0, "query": 0, "key": 0, "value": 0,
                        "silu_in": 0, "up": 0, "activation": 0, "logit": 0}
        self.reset()

    def w(self, name):
        if name in self.w32:
            return self.w32[name]
        w = np.asarray(self.a[name]).astype(np.int32)
        if self.cache:
            self.w32[name] = w
        return w

    def clip(self, what, x, lo, hi):
        self.clamped[what] += int(np.count_nonzero((x < lo) | (x > hi)))
        return np.clip(x, lo, hi)

    def quantise(self, o, bits):
        a, s = quantise(o, bits)
        amax = (1 << bits) - 1
        self.clamped["activation"] += int(np.count_nonzero(np.abs(rshr(o, s[:, None])) > amax))
        return a, s

    def reset(self):
        """Forget every processed position."""
        self.t = 0
        empty = lambda: np.zeros((self.n_kv, 0, self.d_head), dtype=np.int32)
        self.keys = [empty() for _ in range(self.n_layer)]
        self.values = [empty() for _ in range(self.n_layer)]

    def embed(self, tokens):
        """Section 4.2: the int8 matrix is HEAD_W if the file ties the two, EMB_W if not."""
        a = self.a
        tok = np.asarray(tokens, dtype=np.int64)
        e = np.asarray(a[self.emb][tok], dtype=np.int64)
        e = rshr(e * a["emb_m"][tok][:, None] * a["emb_c"], int(a["emb_k"][0]))
        return self.clip("residual", e + a["emb_b"], -RES_MAX, RES_MAX)

    def attention(self, l, x, t0):
        """Section 4.7, steps 1 to 7, for the new rows of block l: the projection's output, which step 8 adds to
        the residual stream."""
        a, p = self.a, f"h{l}."
        hq, g, dh, qk = self.n_head, self.n_kv, self.d_head, self.qk_max
        tn, t1 = x.shape[0], t0 + x.shape[0]
        act, s = self.quantise(rms_norm(x, a[p + "n1_g"], int(a[p + "n1_eps"][0])), self.bits_d)
        y = product_linear(act, self.w(p + "attn_w"))                                   # product 1
        r = requant(y, a[p + "attn_m"], int(a[p + "attn_k"][0]), s)
        heads = lambda z, n: z.reshape(tn, n, dh).transpose(1, 0, 2)
        qr = heads(self.clip("query_in", r[:, :hq * dh], -qk, qk), hq)
        kr = heads(self.clip("key_in", r[:, hq * dh:(hq + g) * dh], -qk, qk), g)
        v = heads(self.clip("value", r[:, (hq + g) * dh:], -V_MAX, V_MAX), g).astype(np.int32)
        cos, sin = a["rot_cos"][t0:t1], a["rot_sin"][t0:t1]
        q = self.clip("query", rshr(rotate(qr, cos, sin), a[p + "q_shift"][:, None, None]), -qk, qk)
        k = self.clip("key", rshr(rotate(kr, cos, sin), a[p + "k_shift"][:, None, None]), -qk, qk)
        self.keys[l] = np.concatenate([self.keys[l], k.astype(np.int32)], axis=1)
        self.values[l] = np.concatenate([self.values[l], v], axis=1)
        # query head h reads the keys and values of head floor(h / (H / G))
        keys = np.repeat(self.keys[l], hq // g, axis=0)
        values = np.repeat(self.values[l], hq // g, axis=0)
        sc = product_scores(q.astype(np.int32), keys)                                   # product 2
        z = rshr(sc.astype(np.int64) * a[p + "score_m"][:, None, None], a[p + "score_k"][:, None, None])
        i, j = (t0 + np.arange(tn))[:, None], np.arange(t1)[None, :]
        pr = attention_weights(z, j <= i, a["exp"]).astype(np.int32)
        o = product_mix(pr, values)                                                     # product 3
        o = o.transpose(1, 0, 2).reshape(tn, self.d_att).astype(np.int64)
        act, s = self.quantise(o, self.bits_att)
        y = product_linear(act, self.w(p + "proj_w"))                                   # product 4
        return requant(y, a[p + "proj_m"], int(a[p + "proj_k"][0]), s)

    def mlp(self, l, x):
        """Section 4.9, steps 1 to 5, for the new rows of block l: the projection's output, which step 6 adds to
        the residual stream."""
        a, p, f = self.a, f"h{l}.", self.f
        act, s = self.quantise(rms_norm(x, a[p + "n2_g"], int(a[p + "n2_eps"][0])), self.bits_d)
        y = product_linear(act, self.w(p + "fc_w"))                                     # product 5
        r = requant(y, a[p + "fc_m"], int(a[p + "fc_k"][0]), s)
        g = self.clip("silu_in", r[:, :f], -ACT_IN_MAX, ACT_IN_MAX)
        up = self.clip("up", r[:, f:], -UP_MAX, UP_MAX)
        hid = rshr(act_rule(g, a["silu"]) * up, HID_SHIFT)                              # section 4.8
        act, s = self.quantise(hid, self.bits_mlp)
        y = product_linear(act, self.w(p + "mproj_w"))                                  # product 6
        return requant(y, a[p + "mproj_m"], int(a[p + "mproj_k"][0]), s)

    def head(self, x):
        """Section 4.10: logits of the given residual rows, int32 in units of 2^-16."""
        a = self.a
        act, s = self.quantise(rms_norm(x, a["nf_g"], int(a["nf_eps"][0])), self.bits_d)
        y = product_linear(act, self.w("head_w"))                                       # product 7
        r = requant(y, a["head_m"], int(a["head_k"][0]), s)
        return self.clip("logit", r, I32_MIN, I32_MAX).astype(np.int32)

    def extend(self, tokens, logits="all", observe=None):
        """Processes further tokens. Returns the logits of the new positions: all of them ("all"), only the last
        one ("last") or none (None). `observe(name, int32 array)` receives the residual stream of the new rows
        after the embedding and after each half block."""
        t0, tn = self.t, len(tokens)
        if tn == 0 or t0 + tn > self.cfg["n_ctx"]:
            raise ValueError("no tokens, or more positions than the model has")
        if min(tokens) < 0 or max(tokens) >= self.cfg["vocab"]:
            raise ValueError("token id out of range")
        obs = observe or (lambda name, arr: None)
        x = self.embed(tokens)
        obs("emb", x)
        for l in range(self.n_layer):
            x = self.clip("residual", x + self.attention(l, x, t0), -RES_MAX, RES_MAX)  # 4.7, step 8
            obs(f"h{l}.attn", x)
            x = self.clip("residual", x + self.mlp(l, x), -RES_MAX, RES_MAX)            # 4.9, step 6
            obs(f"h{l}.mlp", x)
        self.t = t0 + tn
        if logits == "all":
            return self.head(x)
        if logits == "last":
            return self.head(x[-1:])
        return None


def greedy(model, prompt, n_new):
    """The greedy reply: n_new tokens, each the arg-max of the logits at the position before it."""
    if n_new == 0:
        return []
    if len(prompt) + n_new - 1 > model.cfg["n_ctx"]:
        raise ValueError("prompt and reply need more positions than the model has")
    model.reset()
    logits = model.extend(prompt, logits="last")
    reply = []
    while True:
        reply.append(int(argmax_lowest(logits[0])))
        if len(reply) == n_new:
            return reply
        logits = model.extend(reply[-1:], logits="last")
