"""Converter: the published GPT-2 weights (float32) to the integer weights file of SPEC-0003.

Run:  python -I -m intgpt2.convert --model attachments/raw/gpt2/model.safetensors \
          --config attachments/raw/gpt2/config.json \
          --calibration convert/calibration/calibration.tokens.txt \
          --out out/gpt2-int.bin --report out/convert-report.json

This is the only place where floating point touches the model. What it computes with floating point
(scales, multipliers, biases, formats) ends up as integers in the file; the forward pass reads only
the file. SPEC-0003, section 8, describes the procedure; the file it writes is what counts.
"""

import argparse
import json
import math

import numpy as np

from . import floatmodel, tables, weights
from .forward import (GELU_IN_FRAC, GELU_OUT_FRAC, I32_MAX, LN_GAIN_FRAC, LN_OUT_FRAC, LOGIT_FRAC,
                      P_BITS, RES_FRAC, V_MAX, Z_FRAC, qk_bits)
from .tokens import read_token_file

MARGIN = 2.0    # a calibrated format leaves room for twice the largest value seen in calibration


def quantise_rows(w):
    """int8 rows with one scale per row: the largest entry of a row maps to 127."""
    largest = np.abs(w).max(axis=1)
    scale = np.where(largest > 0, largest / 127.0, 1.0)
    q = np.clip(np.rint(w / scale[:, None]), -127, 127).astype(np.int8)
    return q, scale


def multipliers(real, k_min, what):
    """Integers m and one shift k with m / 2^k close to the real multipliers: the largest k <= 62 for
    which every m fits int32."""
    real = np.atleast_1d(np.asarray(real, dtype=np.float64))
    if real.min() < 0:
        raise ValueError(what + ": negative multiplier")
    k = 62
    while k > 0 and float(real.max()) * 2.0 ** k > I32_MAX:
        k -= 1
    if k < k_min:
        raise ValueError(f"{what}: shift {k} is below {k_min}; the formats of the scheme do not fit this model")
    return np.rint(real * 2.0 ** k).astype(np.int64), k


def multipliers24(real, what):
    """As multipliers(), for the two factors of the embedding: every m stays below 2^24."""
    real = np.asarray(real, dtype=np.float64)
    if real.min() < 0:
        raise ValueError(what + ": negative multiplier")
    k = 40
    while k > 0 and np.rint(float(real.max()) * 2.0 ** k) >= 1 << 24:
        k -= 1
    return np.rint(real * 2.0 ** k).astype(np.int64), k


def frac_bits(largest, limit):
    """The most fractional bits f for which MARGIN * largest * 2^f still fits the limit."""
    return int(math.floor(math.log2(limit / (MARGIN * largest))))


def calibrate(sd, n_head, token_lists):
    """Largest |query| and |key| entry per block and head, largest |value| entry per block."""
    cfg = floatmodel.config_from_tensors(sd)
    q = np.zeros((cfg["n_layer"], n_head))
    k = np.zeros((cfg["n_layer"], n_head))
    v = np.zeros(cfg["n_layer"])

    def observe(name, l, arr):
        if name == "q":
            q[l] = np.maximum(q[l], np.abs(arr).max(axis=(1, 2)))
        elif name == "k":
            k[l] = np.maximum(k[l], np.abs(arr).max(axis=(1, 2)))
        elif name == "v":
            v[l] = max(v[l], float(np.abs(arr).max()))

    for ids in token_lists:
        floatmodel.forward(sd, ids, n_head, observe=observe)
    return q, k, v


def formats_from_calibration(sd, n_head, token_lists):
    """Fractional bits of queries and keys (per block and head) and of values (per block), chosen so
    that MARGIN times the largest value seen on the calibration text still fits."""
    shape = floatmodel.config_from_tensors(sd)
    qk_max = (1 << qk_bits(shape["n_embd"] // n_head)) - 1
    qmax, kmax, vmax = calibrate(sd, n_head, token_lists)
    return {"query": [[frac_bits(x, qk_max) for x in row] for row in qmax],
            "key": [[frac_bits(x, qk_max) for x in row] for row in kmax],
            "value": [frac_bits(x, V_MAX) for x in vmax],
            "seen": {"query": qmax.tolist(), "key": kmax.tolist(), "value": vmax.tolist()}}


def convert(sd, n_head, eps, formats, head="equalised"):
    """Returns (cfg, arrays, report). `formats` as returned by formats_from_calibration().
    head="plain" stores the embedding matrix as it is, one scale per row: the first attempt of
    milestone M1, kept so that its fidelity figure can be measured again (research/log.md)."""
    shape = floatmodel.config_from_tensors(sd)
    d, n_layer = shape["n_embd"], shape["n_layer"]
    dh = d // n_head
    f64 = lambda name: sd[name].astype(np.float64)
    exp = tables.exp_table()
    gelu = tables.gelu_table()
    cfg = dict(shape, n_head=n_head, n_exp=len(exp), n_gelu=len(gelu),
               ln_eps=max(1, int(round(eps * 2.0 ** (2 * RES_FRAC)))))
    a = {"exp": np.array(exp, dtype=np.int64), "gelu": np.array(gelu, dtype=np.int64)}
    report = {"layers": []}
    ln_unit = 2.0 ** -LN_OUT_FRAC
    res_unit = 2.0 ** -RES_FRAC

    def ln(prefix, name):
        a[name + "_g"] = np.rint(f64(prefix + ".weight") * 2.0 ** LN_GAIN_FRAC).astype(np.int64)
        a[name + "_b"] = np.rint(f64(prefix + ".bias") * 2.0 ** LN_OUT_FRAC).astype(np.int64)

    def linear(name, w_rows, bias, in_unit, out_unit):
        """out_unit: one number or one per row. The input unit excludes the dynamic shift."""
        wq, scale = quantise_rows(w_rows)
        out_unit = np.broadcast_to(np.asarray(out_unit, dtype=np.float64), scale.shape)
        m, k = multipliers(in_unit * scale / out_unit, 31, name)
        a[name + "_w"], a[name + "_m"], a[name + "_k"] = wq, m, np.array([k])
        if bias is not None:
            a[name + "_b"] = np.rint(bias / out_unit).astype(np.int64)
        return k

    for l in range(n_layer):
        p, h = f"h.{l}.", f"h{l}."
        fq, fk, fv = formats["query"][l], formats["key"][l], formats["value"][l]
        ln(p + "ln_1", h + "ln1")
        unit = np.concatenate([np.repeat(2.0 ** -np.array(fq, dtype=np.float64), dh),
                               np.repeat(2.0 ** -np.array(fk, dtype=np.float64), dh),
                               np.full(d, 2.0 ** -fv)])
        ks = {"attn": linear(h + "attn", f64(p + "attn.c_attn.weight").T, f64(p + "attn.c_attn.bias"),
                             ln_unit, unit)}
        # attention logit = (q . k) / sqrt(d_head), in units of 2^-Z_FRAC
        sm, sk = zip(*(multipliers(2.0 ** (Z_FRAC - fq[i] - fk[i]) / math.sqrt(dh), 1, h + "score")
                       for i in range(n_head)))
        a[h + "score_m"] = np.array([int(m[0]) for m in sm], dtype=np.int64)
        a[h + "score_k"] = np.array(sk, dtype=np.int64)
        mix_unit = 2.0 ** -(P_BITS + fv)
        ks["proj"] = linear(h + "proj", f64(p + "attn.c_proj.weight").T, f64(p + "attn.c_proj.bias"),
                            mix_unit, res_unit)
        ln(p + "ln_2", h + "ln2")
        ks["fc"] = linear(h + "fc", f64(p + "mlp.c_fc.weight").T, f64(p + "mlp.c_fc.bias"),
                          ln_unit, 2.0 ** -GELU_IN_FRAC)
        ks["mproj"] = linear(h + "mproj", f64(p + "mlp.c_proj.weight").T, f64(p + "mlp.c_proj.bias"),
                             2.0 ** -GELU_OUT_FRAC, res_unit)
        report["layers"].append({"layer": l, "query_frac_bits": fq, "key_frac_bits": fk,
                                 "value_frac_bits": fv, "shifts": ks})
    # The output head and the embedding share one int8 matrix (GPT-2 ties them). Stored is
    # (wte - mean row) / column scale: the mean row adds the same amount to every logit of a position
    # and is left out of the logits; the column scales move into the gains and biases of the last
    # LayerNorm. The embedding undoes both: a multiplier per column, and the mean row added to the
    # position table.
    wte = f64("wte.weight")
    if head == "equalised":
        mean_row = wte.mean(axis=0)
        col = np.abs(wte - mean_row).max(axis=0)
        col = np.where(col > 0, col, 1.0)
    elif head == "plain":
        mean_row, col = np.zeros(d), np.ones(d)
    else:
        raise ValueError("head: equalised or plain")
    centred = wte - mean_row
    a["lnf_g"] = np.rint(f64("ln_f.weight") * col * 2.0 ** LN_GAIN_FRAC).astype(np.int64)
    a["lnf_b"] = np.rint(f64("ln_f.bias") * col * 2.0 ** LN_OUT_FRAC).astype(np.int64)
    report["head_shift"] = linear("head", centred / col, None, ln_unit, 2.0 ** -LOGIT_FRAC)
    _, scale = quantise_rows(centred / col)
    m_row, k_row = multipliers24(scale, "emb_m")
    m_col, k_col = multipliers24(col / res_unit, "emb_c")
    a["emb_m"], a["emb_c"], a["emb_k"] = m_row, m_col, np.array([k_row + k_col])
    a["wpe"] = np.rint((f64("wpe.weight") + mean_row) * 2.0 ** RES_FRAC).astype(np.int64)
    report["emb_shift"] = k_row + k_col
    return cfg, a, report


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--model", required=True, help="model.safetensors of GPT-2 (downloaded, not tracked)")
    ap.add_argument("--config", required=True, help="config.json of GPT-2")
    ap.add_argument("--calibration", required=True, help="token file of the calibration text")
    ap.add_argument("--out", required=True)
    ap.add_argument("--report", required=True)
    ap.add_argument("--head", choices=("equalised", "plain"), default="equalised",
                    help="plain: the first attempt of milestone M1, for measuring it again")
    args = ap.parse_args()

    with open(args.config, encoding="utf-8") as f:
        hf = json.load(f)
    sd = floatmodel.load_safetensors(args.model)
    token_lists = [ids for _, ids in read_token_file(args.calibration)]
    formats = formats_from_calibration(sd, hf["n_head"], token_lists)
    cfg, arrays, report = convert(sd, hf["n_head"], hf["layer_norm_epsilon"], formats, head=args.head)
    report["head"] = args.head
    report["largest_seen_in_calibration"] = formats["seen"]
    weights.write(args.out, cfg, arrays)
    report.update({"semantics": weights.SEMANTICS_ID, "config": cfg, "bytes": weights.file_size(cfg),
                   "sha256": weights.commitment(args.out),
                   "calibration_texts": len(token_lists),
                   "calibration_tokens": sum(len(t) for t in token_lists)})
    with open(args.report, "w", encoding="utf-8") as f:
        json.dump(report, f, indent=1)
        f.write("\n")
    print(f"wrote {args.out}: {report['bytes']} bytes, semantics {report['semantics']}, head matrix {args.head}")
    print(f"model commitment (SHA-256 of the file): {report['sha256']}")
    print(f"calibration: {report['calibration_texts']} texts, {report['calibration_tokens']} tokens")
    print(f"report: {args.report}")


if __name__ == "__main__":
    main()
