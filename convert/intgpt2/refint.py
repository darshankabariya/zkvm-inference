"""The forward pass of SPEC-0003 written a second time, in plain Python integers.

A test oracle, not the reference: slow, one value at a time, for small models only. Python integers
do not overflow, so a disagreement with forward.py (NumPy, int64 and int32) would show an overflow or
a vectorisation mistake there. It follows the specification step by step and shares no code with
forward.py except the constants.
"""

import math

from . import forward as F


def rshr(x, s):
    return x if s == 0 else (x + (1 << (s - 1))) >> s


def clamp(x, lo, hi):
    return lo if x < lo else hi if x > hi else x


def layer_norm(x, g, b, eps):
    n = len(x)
    mean = (sum(x) + (n >> 1)) // n
    d = [v - mean for v in x]
    var = sum(v * v for v in d) // n + eps
    h = (62 - var.bit_length()) >> 1
    s = math.isqrt(var << (2 * h))
    inv = (1 << 62) // s
    nrm = [rshr(v * inv, 62 - F.NRM_FRAC - h) for v in d]
    return [rshr(nrm[j] * g[j], F.LN_GAIN_SHIFT) + b[j] for j in range(n)]


def quantise(o, bits):
    amax = (1 << bits) - 1
    m = max(abs(v) for v in o)
    s = min(F.SHIFT_CAP, max(0, m.bit_length() - bits))
    return [clamp(rshr(v, s), -amax, amax) for v in o], s


def linear(a, w, rows, n):
    """w: flat list, row-major, rows x n."""
    return [sum(a[j] * w[i * n + j] for j in range(n)) for i in range(rows)]


def requant(y, m, k, s):
    return [rshr(y[i] * m[i], k - s) for i in range(len(y))]


def gelu(g, table):
    half = len(table) // 2
    if g < -half:
        return 0
    if g >= half:
        return g << (F.GELU_OUT_FRAC - F.GELU_IN_FRAC)
    return table[g + half]


def logits(cfg, arrays, tokens):
    """Logits at every position: a list of lists of Python integers."""
    A = {k: [int(v) for v in arr.ravel()] for k, arr in arrays.items()}
    L, H, d, f, vocab = cfg["n_layer"], cfg["n_head"], cfg["n_embd"], cfg["d_mlp"], cfg["vocab"]
    dh = d // H
    bits_d, bits_mlp = F.act_bits(d), F.act_bits(f)
    qk_max = (1 << F.qk_bits(dh)) - 1
    eps, n_exp = cfg["ln_eps"], cfg["n_exp"]
    T = len(tokens)
    res = lambda v: clamp(v, -F.RES_MAX, F.RES_MAX)

    x = [[res(rshr(A["head_w"][tok * d + j] * A["emb_m"][tok] * A["emb_c"][j], A["emb_k"][0])
              + A["wpe"][t * d + j]) for j in range(d)] for t, tok in enumerate(tokens)]
    for l in range(L):
        p = f"h{l}."
        q, k, v = [], [], []
        for t in range(T):
            a, s = quantise(layer_norm(x[t], A[p + "ln1_g"], A[p + "ln1_b"], eps), bits_d)
            y = linear(a, A[p + "attn_w"], 3 * d, d)
            r = requant(y, A[p + "attn_m"], A[p + "attn_k"][0], s)
            r = [r[i] + A[p + "attn_b"][i] for i in range(3 * d)]
            q.append([clamp(e, -qk_max, qk_max) for e in r[:d]])
            k.append([clamp(e, -qk_max, qk_max) for e in r[d:2 * d]])
            v.append([clamp(e, -F.V_MAX, F.V_MAX) for e in r[2 * d:]])
        for i in range(T):
            o = [0] * d
            for hd in range(H):
                c0 = hd * dh
                sc = [sum(q[i][c0 + c] * k[j][c0 + c] for c in range(dh)) for j in range(i + 1)]
                z = [rshr(e * A[p + "score_m"][hd], A[p + "score_k"][hd]) for e in sc]
                zmax = max(z)
                e = [A["exp"][zmax - zj] if zmax - zj < n_exp else 0 for zj in z]
                inv = (1 << 62) // sum(e)
                pr = [(ej * inv) >> (62 - F.P_BITS) for ej in e]
                for c in range(dh):
                    o[c0 + c] = sum(pr[j] * v[j][c0 + c] for j in range(i + 1))
            a, s = quantise(o, bits_d)
            y = linear(a, A[p + "proj_w"], d, d)
            r = requant(y, A[p + "proj_m"], A[p + "proj_k"][0], s)
            x[i] = [res(x[i][j] + r[j] + A[p + "proj_b"][j]) for j in range(d)]
        for t in range(T):
            a, s = quantise(layer_norm(x[t], A[p + "ln2_g"], A[p + "ln2_b"], eps), bits_d)
            y = linear(a, A[p + "fc_w"], f, d)
            r = requant(y, A[p + "fc_m"], A[p + "fc_k"][0], s)
            g = [clamp(r[i] + A[p + "fc_b"][i], -F.GELU_IN_MAX, F.GELU_IN_MAX) for i in range(f)]
            a, s = quantise([gelu(e, A["gelu"]) for e in g], bits_mlp)
            y = linear(a, A[p + "mproj_w"], d, f)
            r = requant(y, A[p + "mproj_m"], A[p + "mproj_k"][0], s)
            x[t] = [res(x[t][j] + r[j] + A[p + "mproj_b"][j]) for j in range(d)]
    out = []
    for t in range(T):
        a, s = quantise(layer_norm(x[t], A["lnf_g"], A["lnf_b"], eps), bits_d)
        y = linear(a, A["head_w"], vocab, d)
        r = requant(y, A["head_m"], A["head_k"][0], s)
        out.append([clamp(e, F.I32_MIN, F.I32_MAX) for e in r])
    return out
