"""The integer forward pass of SPEC-0004 in NumPy. Reference implementation: integers only.

Section numbers in the comments are those of specs/SPEC-0004-integer-gemma3.md. Values are int64 unless
they are operands of a matrix product, which are int32 (the products are exact: SPEC-0004, section 7).
What SPEC-0004 takes from SPEC-0003 unchanged (the rounding shift, Quantise, requantisation, GELU, the
attention weights, the arg-max rule and the three matrix products) is imported from the module `forward`
one folder up and not written again.

A Model is extended a few positions at a time, like the one of SPEC-0003: each block keeps the keys and
values of the positions already processed, and by section 4.12 a pass in one piece and a pass in several
pieces give the same integers; convert/tests/test_gemma3.py checks that.
"""

import numpy as np

from ..forward import (GELU_IN_MAX, I32_MAX, I32_MIN, SHIFT_CAP, V_MAX, act_bits, argmax_lowest,  # noqa: F401
                       attention_weights, bitlen, digest_i32, gelu, isqrt, product_linear, product_mix,
                       product_scores, qk_bits, quantise, requant, rshr)

# ---- constants of the scheme (SPEC-0004, section 3) ----
RES_FRAC = 8                     # residual stream: units of 2^-8
RES_MAX = (1 << 26) - 1          # residual values are clamped to [-RES_MAX, RES_MAX]
RN_MAX = (1 << 26) - 1           # every input of an RMSNorm is within [-RN_MAX, RN_MAX]
NRM_FRAC = 24                    # normalised values inside an RMSNorm: units of 2^-24
GAIN_FRAC = 16                   # gains: units of 2^-16
OUT_FRAC = 20                    # output of an RMSNorm: units of 2^-20
GAIN_SHIFT = NRM_FRAC + GAIN_FRAC - OUT_FRAC     # 20
NRM_SHIFT = 62 - NRM_FRAC        # 38: the normalised value is rshr(x * inv, 38 - h)
RES_SHIFT = OUT_FRAC - RES_FRAC  # 12: a norm's output added to the residual stream
ROT_FRAC = 20                    # rotation tables: units of 2^-20
Z_FRAC = 10                      # attention logits: units of 2^-10
P_BITS = 16                      # attention weights: units of 2^-16
GELU_IN_FRAC = 10                # GELU input: units of 2^-10
GELU_OUT_FRAC = 16               # GELU output, and the MLP's hidden values: units of 2^-16
UP_FRAC = 12                     # the second factor of the hidden value: units of 2^-12
UP_MAX = (1 << 24) - 1
HID_SHIFT = UP_FRAC              # 12: hidden value = rshr(gelu * up, 12)
LOGIT_FRAC = 16                  # logits: units of 2^-16


def rms_norm(x, g, eps):
    """Section 4.3. x: (..., n) values within RN_MAX; g: (n,) gains. Returns (..., n) in units of 2^-20."""
    x = np.asarray(x, dtype=np.int64)
    n = x.shape[-1]
    ms = (x * x).sum(axis=-1) // n + eps
    h = (62 - bitlen(ms)) >> 1
    s = isqrt(ms << (2 * h))
    inv = (np.int64(1) << 62) // s
    m = rshr(x * inv[..., None], (NRM_SHIFT - h)[..., None])
    return rshr(m * g, GAIN_SHIFT)


def rotate(o, cos, sin):
    """Section 4.6. o: (..., positions, d_head); cos, sin: (positions, d_head / 2), the rows of the
    positions. Entry i is paired with entry d_head / 2 + i. Nothing is shifted."""
    half = o.shape[-1] // 2
    a, b = o[..., :half], o[..., half:]
    return np.concatenate([a * cos - b * sin, b * cos + a * sin], axis=-1)


class Model:
    """A weights file ready to run. `arrays` as returned by weights.read()."""

    def __init__(self, cfg, arrays):
        self.cfg = cfg
        self.a = arrays
        self.n_layer, self.d, self.f = cfg["n_layer"], cfg["n_embd"], cfg["d_mlp"]
        self.n_head, self.n_kv, self.d_head = cfg["n_head"], cfg["n_kv_head"], cfg["d_head"]
        self.d_att = self.n_head * self.d_head
        self.bits_d = act_bits(self.d)
        self.bits_att = act_bits(self.d_att)
        self.bits_mlp = act_bits(self.f)
        self.qk_max = (1 << qk_bits(self.d_head)) - 1
        self.w32 = {}
        # how many values each clamp of the scheme changed since the model was loaded (a diagnostic;
        # it does not influence the result)
        self.clamped = {"residual": 0, "norm_in": 0, "query": 0, "key": 0, "value": 0, "gelu_in": 0, "up": 0,
                        "activation": 0, "logit": 0}
        self.reset()

    def w(self, name):
        if name not in self.w32:
            self.w32[name] = self.a[name].astype(np.int32)
        return self.w32[name]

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
        """Section 4.2."""
        a = self.a
        tok = np.asarray(tokens, dtype=np.int64)
        e = rshr(a["head_w"][tok].astype(np.int64) * a["emb_m"][tok][:, None] * a["emb_c"], int(a["emb_k"][0]))
        return self.clip("residual", e + a["emb_b"], -RES_MAX, RES_MAX)

    def attention(self, l, x, t0):
        """Section 4.7 for the new rows of block l. Returns the change of the residual stream."""
        a, p = self.a, f"h{l}."
        hq, g, dh = self.n_head, self.n_kv, self.d_head
        tn, t1 = x.shape[0], t0 + x.shape[0]
        local = int(a[p + "local"][0])
        act, s = self.quantise(rms_norm(x, a[p + "n1_g"], int(a[p + "n1_eps"][0])), self.bits_d)
        y = product_linear(act, self.w(p + "attn_w"))                                   # product 1
        r = requant(y, a[p + "attn_m"], int(a[p + "attn_k"][0]), s)
        heads = lambda z, n: z.reshape(tn, n, dh).transpose(1, 0, 2)
        qr = heads(self.clip("norm_in", r[:, :hq * dh], -RN_MAX, RN_MAX), hq)
        kr = heads(self.clip("norm_in", r[:, hq * dh:(hq + g) * dh], -RN_MAX, RN_MAX), g)
        v = heads(self.clip("value", r[:, (hq + g) * dh:], -V_MAX, V_MAX), g).astype(np.int32)
        cos, sin = a[f"rot_cos{local}"][t0:t1], a[f"rot_sin{local}"][t0:t1]
        q = rotate(rms_norm(qr, a[p + "qn_g"], int(a[p + "qn_eps"][0])), cos, sin)
        q = self.clip("query", rshr(q, a[p + "q_shift"][:, None, None]), -self.qk_max, self.qk_max)
        k = rotate(rms_norm(kr, a[p + "kn_g"], int(a[p + "kn_eps"][0])), cos, sin)
        k = self.clip("key", rshr(k, a[p + "k_shift"][:, None, None]), -self.qk_max, self.qk_max)
        self.keys[l] = np.concatenate([self.keys[l], k.astype(np.int32)], axis=1)
        self.values[l] = np.concatenate([self.values[l], v], axis=1)
        # query head h reads the keys and values of head floor(h / (H / G))
        keys = np.repeat(self.keys[l], hq // g, axis=0)
        values = np.repeat(self.values[l], hq // g, axis=0)
        sc = product_scores(q.astype(np.int32), keys)                                   # product 2
        z = rshr(sc.astype(np.int64) * a[p + "score_m"][:, None, None], a[p + "score_k"][:, None, None])
        i, j = (t0 + np.arange(tn))[:, None], np.arange(t1)[None, :]
        seen = j <= i
        if local:
            seen = seen & (j > i - self.cfg["window"])                                  # lo = t - W + 1
        pr = attention_weights(z, seen, a["exp"]).astype(np.int32)
        o = product_mix(pr, values)                                                     # product 3
        o = o.transpose(1, 0, 2).reshape(tn, self.d_att).astype(np.int64)
        act, s = self.quantise(o, self.bits_att)
        y = product_linear(act, self.w(p + "proj_w"))                                   # product 4
        u = self.clip("norm_in", requant(y, a[p + "proj_m"], int(a[p + "proj_k"][0]), s), -RN_MAX, RN_MAX)
        return rshr(rms_norm(u, a[p + "n2_g"], int(a[p + "n2_eps"][0])), RES_SHIFT)

    def mlp(self, l, x):
        """Section 4.9 for the new rows of block l. Returns the change of the residual stream."""
        a, p, f = self.a, f"h{l}.", self.f
        act, s = self.quantise(rms_norm(x, a[p + "n3_g"], int(a[p + "n3_eps"][0])), self.bits_d)
        y = product_linear(act, self.w(p + "fc_w"))                                     # product 5
        r = requant(y, a[p + "fc_m"], int(a[p + "fc_k"][0]), s)
        g = self.clip("gelu_in", r[:, :f], -GELU_IN_MAX, GELU_IN_MAX)
        up = self.clip("up", r[:, f:], -UP_MAX, UP_MAX)
        hid = rshr(gelu(g, a["gelu"]) * up, HID_SHIFT)
        act, s = self.quantise(hid, self.bits_mlp)
        y = product_linear(act, self.w(p + "mproj_w"))                                  # product 6
        u = self.clip("norm_in", requant(y, a[p + "mproj_m"], int(a[p + "mproj_k"][0]), s), -RN_MAX, RN_MAX)
        return rshr(rms_norm(u, a[p + "n4_g"], int(a[p + "n4_eps"][0])), RES_SHIFT)

    def head(self, x):
        """Section 4.10: logits of the given residual rows, int32 in units of 2^-16."""
        a = self.a
        act, s = self.quantise(rms_norm(x, a["nf_g"], int(a["nf_eps"][0])), self.bits_d)
        y = product_linear(act, self.w("head_w"))                                       # product 7
        r = requant(y, a["head_m"], int(a["head_k"][0]), s)
        return self.clip("logit", r, I32_MIN, I32_MAX).astype(np.int32)

    def extend(self, tokens, logits="all", observe=None):
        """Processes further tokens. Returns the logits of the new positions: all of them ("all"),
        only the last one ("last") or none (None). `observe(name, int32 array)` receives the residual
        stream of the new rows after the embedding and after each half block."""
        t0, tn = self.t, len(tokens)
        if tn == 0 or t0 + tn > self.cfg["n_ctx"]:
            raise ValueError("no tokens, or more positions than the model has")
        if min(tokens) < 0 or max(tokens) >= self.cfg["vocab"]:
            raise ValueError("token id out of range")
        obs = observe or (lambda name, arr: None)
        x = self.embed(tokens)
        obs("emb", x)
        for l in range(self.n_layer):
            x = self.clip("residual", x + self.attention(l, x, t0), -RES_MAX, RES_MAX)
            obs(f"h{l}.attn", x)
            x = self.clip("residual", x + self.mlp(l, x), -RES_MAX, RES_MAX)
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
