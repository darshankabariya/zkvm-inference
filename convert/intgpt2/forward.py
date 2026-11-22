"""The integer forward pass of SPEC-0003 in NumPy. Reference implementation: integers only.

Section numbers in the comments are those of specs/SPEC-0003-integer-gpt2.md. Values are int64 unless
they are operands of a matrix product, which are int32 (the products are exact: SPEC-0003, section 7).

A Model is extended a few positions at a time. Each block keeps the keys and values of the positions
already processed, so extending by one token costs one row of every product. By section 4.9 the result
at a position does not depend on later tokens, so a pass in one piece and a pass in several pieces give
the same integers; test_forward.py checks that.
"""

import hashlib
import math

import numpy as np

# ---- constants of the scheme (SPEC-0003, section 3) ----
RES_FRAC = 10                    # residual stream: units of 2^-10
RES_MAX = (1 << 24) - 1          # residual values are clamped to [-RES_MAX, RES_MAX]
NRM_FRAC = 14                    # normalised values inside LayerNorm: units of 2^-14
LN_GAIN_FRAC = 14                # LayerNorm gains: units of 2^-14
LN_OUT_FRAC = 20                 # LayerNorm output: units of 2^-20
LN_GAIN_SHIFT = NRM_FRAC + LN_GAIN_FRAC - LN_OUT_FRAC   # 8
SHIFT_CAP = 30                   # largest dynamic shift of an activation
ACT_BITS_MAX = 14                # activations entering a linear layer have at most this many bits
QK_BITS_MAX = 12                 # queries and keys
V_MAX = (1 << 14) - 1            # values
Z_FRAC = 10                      # attention logits: units of 2^-10
EXP_ONE = 1 << 30                # exp table entry for 0
P_BITS = 16                      # attention weights: units of 2^-16, each row sums to at most 2^16
GELU_IN_FRAC = 10                # GELU input: units of 2^-10
GELU_IN_MAX = 1 << 24            # GELU input is clamped to [-2^24, 2^24]
GELU_OUT_FRAC = 16               # GELU output: units of 2^-16
LOGIT_FRAC = 16                  # logits: units of 2^-16
I32_MIN, I32_MAX = -(1 << 31), (1 << 31) - 1


def act_bits(n):
    """Bits of an activation entering a linear layer with n inputs (section 3): the largest b <= 14
    with n * 128 * (2^b - 1) <= 2^31 - 1."""
    b = ACT_BITS_MAX
    while b > 1 and n * 128 * ((1 << b) - 1) > I32_MAX:
        b -= 1
    return b


def qk_bits(d_head):
    """Bits of a query or key entry: the largest b <= 12 with d_head * (2^b - 1)^2 <= 2^31 - 1."""
    b = QK_BITS_MAX
    while b > 1 and d_head * ((1 << b) - 1) ** 2 > I32_MAX:
        b -= 1
    return b


# ---- primitives (section 4.1) ----
def rshr(x, s):
    """Rounding right shift: x for s = 0, floor((x + 2^(s-1)) / 2^s) for s >= 1."""
    s = np.asarray(s, dtype=np.int64)
    half = np.where(s > 0, np.int64(1) << np.maximum(s - 1, 0), np.int64(0))
    return (np.asarray(x, dtype=np.int64) + half) >> s


def bitlen(v):
    """Number of bits of each non-negative entry (0 for 0)."""
    v = np.asarray(v, dtype=np.int64)
    out = np.zeros(v.shape, dtype=np.int64)
    for k in range(63):
        out += v >= (np.int64(1) << k)
    return out


def isqrt(v):
    """Floor of the square root of each non-negative entry."""
    v = np.asarray(v, dtype=np.int64)
    return np.array([math.isqrt(int(e)) for e in v.ravel()], dtype=np.int64).reshape(v.shape)


def layer_norm(x, g, b, eps):
    """Section 4.3. x: (t, n) residual rows. Returns (t, n) in units of 2^-20."""
    n = x.shape[1]
    total = x.sum(axis=1, keepdims=True)
    mean = (total + (n >> 1)) // n                      # floor division
    d = x - mean
    var = (d * d).sum(axis=1) // n + eps
    h = (62 - bitlen(var)) >> 1
    s = isqrt(var << (2 * h))
    inv = (np.int64(1) << 62) // s
    nrm = rshr(d * inv[:, None], (62 - NRM_FRAC - h)[:, None])
    return rshr(nrm * g, LN_GAIN_SHIFT) + b


def quantise(o, bits):
    """Section 4.4. Rows of o become activations of magnitude at most 2^bits - 1, with one shift per row."""
    amax = (1 << bits) - 1
    m = np.abs(o).max(axis=1)
    s = np.minimum(SHIFT_CAP, np.maximum(0, bitlen(m) - bits))
    a = np.clip(rshr(o, s[:, None]), -amax, amax)
    return a.astype(np.int32), s


def requant(y, m, k, s):
    """Section 4.5. y: (t, rows) int32 products; m: (rows,) multipliers; k: shift of the matrix;
    s: (t,) dynamic shifts of the input rows."""
    return rshr(y.astype(np.int64) * m, (k - s)[:, None])


def gelu(g, table):
    """Section 4.7. g in units of 2^-10, clamped by the caller; result in units of 2^-16."""
    half = len(table) // 2
    inside = table[np.clip(g + half, 0, len(table) - 1)]
    return np.where(g < -half, 0, np.where(g >= half, g << (GELU_OUT_FRAC - GELU_IN_FRAC), inside))


def attention_weights(z, seen, exp):
    """Section 4.6, steps 3 to 6. z: (..., rows, all) attention logits in units of 2^-10; seen: (rows, all),
    true where the row may look. Returns the weights in units of 2^-16; each row sums to at most 2^16."""
    n_exp = len(exp)
    zmax = np.where(seen, z, np.iinfo(np.int64).min).max(axis=-1, keepdims=True)
    u = np.where(seen, zmax - z, 0)
    e = np.where(seen & (u < n_exp), exp[np.minimum(u, n_exp - 1)], 0)
    inv = (np.int64(1) << 62) // e.sum(axis=-1, keepdims=True)
    return (e * inv) >> (62 - P_BITS)


def argmax_lowest(logits):
    """Section 4.10: the smallest index among the largest entries. np.argmax returns the first maximum."""
    return np.argmax(logits, axis=-1)


# ---- the matrix products (section 7). Every product of the forward pass goes through these three. ----
def product_linear(a, w32):
    """Y[t][i] = sum_j a[t][j] * w[i][j]. a: (t, n) int32; w32: (rows, n) int32 copy of an int8 matrix."""
    return np.einsum("tj,ij->ti", a, w32)


def product_scores(q, k):
    """S[h][i][j] = sum_c q[h][i][c] * k[h][j][c]. q: (heads, new, d_head); k: (heads, all, d_head)."""
    return np.einsum("hic,hjc->hij", q, k)


def product_mix(p, v):
    """O[h][i][c] = sum_j p[h][i][j] * v[h][j][c]. p: (heads, new, all); v: (heads, all, d_head)."""
    return np.einsum("hij,hjc->hic", p, v)


class Model:
    """A weights file ready to run. `arrays` as returned by weights.read()."""

    def __init__(self, cfg, arrays):
        self.cfg = cfg
        self.a = arrays
        self.n_layer, self.n_head, self.d = cfg["n_layer"], cfg["n_head"], cfg["n_embd"]
        self.d_head = self.d // self.n_head
        self.bits_d = act_bits(self.d)
        self.bits_mlp = act_bits(cfg["d_mlp"])
        self.qk_max = (1 << qk_bits(self.d_head)) - 1
        # int32 copies of the int8 matrices: the operands of the linear products
        self.w32 = {}
        # how many values each clamp of the scheme changed since the model was loaded (a diagnostic;
        # it does not influence the result)
        self.clamped = {"residual": 0, "query": 0, "key": 0, "value": 0, "gelu_in": 0, "activation": 0,
                        "logit": 0}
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
        empty = lambda: np.zeros((self.n_head, 0, self.d_head), dtype=np.int32)
        self.keys = [empty() for _ in range(self.n_layer)]
        self.values = [empty() for _ in range(self.n_layer)]

    def embed(self, tokens, t0):
        """Section 4.2."""
        a = self.a
        tok = np.asarray(tokens, dtype=np.int64)
        e = rshr(a["head_w"][tok].astype(np.int64) * a["emb_m"][tok][:, None] * a["emb_c"], int(a["emb_k"][0]))
        return self.clip("residual", e + a["wpe"][t0:t0 + len(tok)], -RES_MAX, RES_MAX)

    def attention(self, l, x, t0):
        """Section 4.6 for the new rows of block l. Returns the change of the residual stream."""
        a, p = self.a, f"h{l}."
        h, dh, d = self.n_head, self.d_head, self.d
        tn = x.shape[0]
        act, s = self.quantise(layer_norm(x, a[p + "ln1_g"], a[p + "ln1_b"], self.cfg["ln_eps"]), self.bits_d)
        y = product_linear(act, self.w(p + "attn_w"))                                   # product 1
        r = requant(y, a[p + "attn_m"], int(a[p + "attn_k"][0]), s) + a[p + "attn_b"]
        heads = lambda z: z.reshape(tn, h, dh).transpose(1, 0, 2).astype(np.int32)
        q = heads(self.clip("query", r[:, :d], -self.qk_max, self.qk_max))
        k = heads(self.clip("key", r[:, d:2 * d], -self.qk_max, self.qk_max))
        v = heads(self.clip("value", r[:, 2 * d:], -V_MAX, V_MAX))
        self.keys[l] = np.concatenate([self.keys[l], k], axis=1)
        self.values[l] = np.concatenate([self.values[l], v], axis=1)
        t1 = t0 + tn
        sc = product_scores(q, self.keys[l])                                           # product 2
        z = rshr(sc.astype(np.int64) * a[p + "score_m"][:, None, None], a[p + "score_k"][:, None, None])
        seen = np.arange(t1)[None, :] <= (t0 + np.arange(tn))[:, None]                 # j <= i
        pr = attention_weights(z, seen, a["exp"]).astype(np.int32)
        o = product_mix(pr, self.values[l])                                            # product 3
        o = o.transpose(1, 0, 2).reshape(tn, d).astype(np.int64)
        act, s = self.quantise(o, self.bits_d)
        y = product_linear(act, self.w(p + "proj_w"))                                   # product 4
        return requant(y, a[p + "proj_m"], int(a[p + "proj_k"][0]), s) + a[p + "proj_b"]

    def mlp(self, l, x):
        """Section 4.8 for the new rows of block l. Returns the change of the residual stream."""
        a, p = self.a, f"h{l}."
        act, s = self.quantise(layer_norm(x, a[p + "ln2_g"], a[p + "ln2_b"], self.cfg["ln_eps"]), self.bits_d)
        y = product_linear(act, self.w(p + "fc_w"))                                     # product 5
        g = self.clip("gelu_in", requant(y, a[p + "fc_m"], int(a[p + "fc_k"][0]), s) + a[p + "fc_b"],
                      -GELU_IN_MAX, GELU_IN_MAX)
        act, s = self.quantise(gelu(g, a["gelu"]), self.bits_mlp)
        y = product_linear(act, self.w(p + "mproj_w"))                                  # product 6
        return requant(y, a[p + "mproj_m"], int(a[p + "mproj_k"][0]), s) + a[p + "mproj_b"]

    def head(self, x):
        """Section 4.9: logits of the given residual rows, int32 in units of 2^-16."""
        a = self.a
        act, s = self.quantise(layer_norm(x, a["lnf_g"], a["lnf_b"], self.cfg["ln_eps"]), self.bits_d)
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
        x = self.embed(tokens, t0)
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


def digest_i32(arr):
    """SHA-256 of the values as little-endian int32, in row-major order. Hex string."""
    return hashlib.sha256(np.ascontiguousarray(arr).astype("<i4").tobytes()).hexdigest()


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
