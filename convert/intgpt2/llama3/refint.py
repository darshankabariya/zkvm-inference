"""The forward pass of SPEC-0005 written a second time, in plain Python integers.

A test oracle, not the reference: slow, one value at a time, for small models only. Python integers do not
overflow, so a disagreement with forward.py (NumPy, int64 and int32) would show an overflow or a vectorisation
mistake there. It follows the specification step by step and shares no code with forward.py except the
constants; the steps that SPEC-0005 takes from SPEC-0003 (Quantise, the linear product, requantisation, the
activation's rule) are those of the oracle of SPEC-0003, one folder up, and the steps it takes from SPEC-0004
(RMSNorm, the rotation) those of the oracle of SPEC-0004, beside this one.
"""

from . import forward as F
from ..gemma3.refint import rms_norm, rot
from ..refint import clamp, gelu as act_rule, linear, quantise, requant, rshr


def logits(cfg, arrays, tokens):
    """Logits at every position: a list of lists of Python integers."""
    A = {k: [int(v) for v in arr.ravel()] for k, arr in arrays.items()}
    L, H, G, dh = cfg["n_layer"], cfg["n_head"], cfg["n_kv_head"], cfg["d_head"]
    d, f, vocab = cfg["n_embd"], cfg["d_mlp"], cfg["vocab"]
    d_att, r1, half = H * dh, (H + 2 * G) * dh, dh // 2
    bits_d, bits_att, bits_mlp = F.act_bits(d), F.act_bits(d_att), F.act_bits(f)
    qk = (1 << F.qk_bits(dh)) - 1
    n_exp = cfg["n_exp"]
    T = len(tokens)
    res = lambda v: clamp(v, -F.RES_MAX, F.RES_MAX)
    emb = A["head_w"] if cfg["tied"] == 1 else A["emb_w"]

    x = [[res(rshr(emb[tok * d + j] * A["emb_m"][tok] * A["emb_c"][j], A["emb_k"][0]) + A["emb_b"][j])
          for j in range(d)] for tok in tokens]
    for l in range(L):
        p = f"h{l}."
        q, k, v = [], [], []          # per position: per head, a list of d_head entries
        for t in range(T):
            a, s = quantise(rms_norm(x[t], A[p + "n1_g"], A[p + "n1_eps"][0]), bits_d)
            r = requant(linear(a, A[p + "attn_w"], r1, d), A[p + "attn_m"], A[p + "attn_k"][0], s)
            cos = A["rot_cos"][t * half:(t + 1) * half]
            sin = A["rot_sin"][t * half:(t + 1) * half]
            qt, kt, vt = [], [], []
            for hd in range(H):
                raw = [clamp(e, -qk, qk) for e in r[hd * dh:(hd + 1) * dh]]
                qt.append([clamp(rshr(e, A[p + "q_shift"][hd]), -qk, qk) for e in rot(raw, cos, sin)])
            for g in range(G):
                raw = [clamp(e, -qk, qk) for e in r[(H + g) * dh:(H + g + 1) * dh]]
                kt.append([clamp(rshr(e, A[p + "k_shift"][g]), -qk, qk) for e in rot(raw, cos, sin)])
                vt.append([clamp(e, -F.V_MAX, F.V_MAX) for e in r[(H + G + g) * dh:(H + G + g + 1) * dh]])
            q.append(qt)
            k.append(kt)
            v.append(vt)
        for t in range(T):
            o = [0] * d_att
            for hd in range(H):
                g = hd // (H // G)
                sc = [sum(q[t][hd][e] * k[j][g][e] for e in range(dh)) for j in range(t + 1)]
                z = [rshr(sc[j] * A[p + "score_m"][hd], A[p + "score_k"][hd]) for j in range(t + 1)]
                zmax = max(z)
                e = [A["exp"][zmax - zj] if zmax - zj < n_exp else 0 for zj in z]
                inv = (1 << 62) // sum(e)
                pr = [(ej * inv) >> (62 - F.P_BITS) for ej in e]
                for e_ in range(dh):
                    o[hd * dh + e_] = sum(pr[j] * v[j][g][e_] for j in range(t + 1))
            a, s = quantise(o, bits_att)
            r = requant(linear(a, A[p + "proj_w"], d, d_att), A[p + "proj_m"], A[p + "proj_k"][0], s)
            x[t] = [res(x[t][j] + r[j]) for j in range(d)]
        for t in range(T):
            a, s = quantise(rms_norm(x[t], A[p + "n2_g"], A[p + "n2_eps"][0]), bits_d)
            r = requant(linear(a, A[p + "fc_w"], 2 * f, d), A[p + "fc_m"], A[p + "fc_k"][0], s)
            hid = [rshr(act_rule(clamp(r[i], -F.ACT_IN_MAX, F.ACT_IN_MAX), A["silu"])
                        * clamp(r[f + i], -F.UP_MAX, F.UP_MAX), 12) for i in range(f)]
            a, s = quantise(hid, bits_mlp)
            r = requant(linear(a, A[p + "mproj_w"], d, f), A[p + "mproj_m"], A[p + "mproj_k"][0], s)
            x[t] = [res(x[t][j] + r[j]) for j in range(d)]
    out = []
    for t in range(T):
        a, s = quantise(rms_norm(x[t], A["nf_g"], A["nf_eps"][0]), bits_d)
        r = requant(linear(a, A["head_w"], vocab, d), A["head_m"], A["head_k"][0], s)
        out.append([clamp(e, F.I32_MIN, F.I32_MAX) for e in r])
    return out
