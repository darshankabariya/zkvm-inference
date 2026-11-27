"""Converter: the published Gemma 3 weights (bfloat16) to the integer weights file of SPEC-0004.

Run:  python -I -m intgpt2.gemma3.convert --model attachments/raw/gemma3/model.safetensors \
          --config attachments/raw/gemma3/ref/config.json \
          --calibration convert/calibration/gemma3.calibration.tokens.txt \
          --out out/gemma3-int.bin --report out/gemma3-convert-report.json

This is the only place where floating point touches the model. What it computes with floating point
(scales, multipliers, gains, formats) ends up as integers in the file; the forward pass reads only the
file. SPEC-0004, section 8, describes the procedure; the file it writes is what counts.
"""

import argparse
import json
import math

import numpy as np

from . import floatmodel, tables, weights
from .forward import (GAIN_FRAC, GELU_IN_FRAC, GELU_OUT_FRAC, LOGIT_FRAC, OUT_FRAC, P_BITS, RES_FRAC, RN_MAX,
                      ROT_FRAC, UP_FRAC, V_MAX, Z_FRAC, qk_bits)
from ..convert import MARGIN, frac_bits, multipliers, multipliers24, quantise_rows
from ..tokens import read_token_file

N_CTX = 1024    # positions the file gets rotation tables for


def calibrate(sd, fcfg, token_lists):
    """The largest magnitudes seen on the calibration text: of the raw queries and keys, of the outputs
    of products 4 and 6 and of the values per block; of the queries per block and query head and of the
    keys per block and key-value head, after their norm and rotation."""
    L, H, G = fcfg["n_layer"], fcfg["n_head"], fcfg["n_kv_head"]
    seen = {"q_raw": np.zeros(L), "k_raw": np.zeros(L), "v": np.zeros(L), "attn_out": np.zeros(L),
            "mlp_out": np.zeros(L), "q": np.zeros((L, H)), "k": np.zeros((L, G)), "resid": np.zeros(L + 1)}

    def observe(name, l, arr):
        if name in ("q", "k"):
            seen[name][l] = np.maximum(seen[name][l], np.abs(arr).max(axis=(1, 2)))
        elif name in seen:
            seen[name][l] = max(seen[name][l], float(np.abs(arr).max()))

    for ids in token_lists:
        floatmodel.forward(sd, fcfg, ids, observe=observe)
    return seen


def formats_from_calibration(sd, fcfg, token_lists):
    """Fractional bits of every value whose unit the file chooses, so that MARGIN times the largest
    value seen on the calibration text still fits its bound."""
    qk_max = (1 << qk_bits(fcfg["d_head"])) - 1
    seen = calibrate(sd, fcfg, token_lists)
    bits = lambda arr, limit: [frac_bits(x, limit) for x in arr]
    return {"q_raw": bits(seen["q_raw"], RN_MAX), "k_raw": bits(seen["k_raw"], RN_MAX),
            "attn_out": bits(seen["attn_out"], RN_MAX), "mlp_out": bits(seen["mlp_out"], RN_MAX),
            "value": bits(seen["v"], V_MAX),
            "query": [bits(row, qk_max) for row in seen["q"]], "key": [bits(row, qk_max) for row in seen["k"]],
            "seen": {k: v.tolist() for k, v in seen.items()}}


def convert(sd, fcfg, formats, n_ctx=N_CTX):
    """Returns (cfg, arrays, report). `fcfg` as returned by floatmodel.config_from_files(), `formats` as
    returned by formats_from_calibration()."""
    L, d, dh, H, G, F = (fcfg[k] for k in ("n_layer", "d", "d_head", "n_head", "n_kv_head", "d_mlp"))
    f64 = lambda name: sd[name].astype(np.float64)
    exp, gelu = tables.exp_table(), tables.gelu_table()
    cfg = {"n_layer": L, "n_head": H, "n_kv_head": G, "d_head": dh, "n_embd": d, "n_ctx": n_ctx,
           "vocab": fcfg["vocab"], "d_mlp": F, "window": fcfg["window"], "n_exp": len(exp), "n_gelu": len(gelu)}
    a = {"exp": np.array(exp, dtype=np.int64), "gelu": np.array(gelu, dtype=np.int64)}
    # LOCAL = 0, a block with full attention, reads table 0; LOCAL = 1, a sliding window, table 1.
    for kind, theta in ((0, fcfg["theta_global"]), (1, fcfg["theta_local"])):
        cos, sin = tables.rot_tables(n_ctx, dh, theta)
        a[f"rot_cos{kind}"], a[f"rot_sin{kind}"] = np.array(cos, dtype=np.int64), np.array(sin, dtype=np.int64)
    report = {"layers": []}
    res_unit, out_unit = 2.0 ** -RES_FRAC, 2.0 ** -OUT_FRAC
    gains = lambda w: np.rint((1.0 + w) * 2.0 ** GAIN_FRAC).astype(np.int64)
    eps_of = lambda unit: np.array([max(1, int(round(fcfg["eps"] / (unit * unit))))], dtype=np.int64)

    def linear(name, w_rows, in_unit, out_units):
        """out_units: one number per row. The input unit excludes the dynamic shift."""
        wq, scale = quantise_rows(w_rows)
        m, k = multipliers(in_unit * scale / out_units, 31, name)
        a[name + "_w"], a[name + "_m"], a[name + "_k"] = wq, m, np.array([k])
        return k

    def fitting(bits, in_unit, w_rows):
        """A unit of 2^-bits for the outputs of a product, made no finer than half the step of the
        product itself, so that its multipliers stay below one."""
        largest = np.abs(w_rows).max(axis=1)
        step = in_unit * float(np.where(largest > 0, largest / 127.0, 1.0).max())
        return min(bits, int(math.floor(-math.log2(step))) - 1)

    for l in range(L):
        p, h = f"model.layers.{l}.", f"h{l}."
        w = lambda name: f64(p + name + ".weight")
        a[h + "local"] = np.array([1 if fcfg["local"][l] else 0], dtype=np.int64)
        fq, fk, fv = formats["query"][l], formats["key"][l], formats["value"][l]
        a[h + "n1_g"], a[h + "n1_eps"] = gains(w("input_layernorm")), eps_of(res_unit)
        wq, wk, wv = w("self_attn.q_proj"), w("self_attn.k_proj"), w("self_attn.v_proj")
        fqr, fkr = fitting(formats["q_raw"][l], out_unit, wq), fitting(formats["k_raw"][l], out_unit, wk)
        units = np.concatenate([np.full(H * dh, 2.0 ** -fqr), np.full(G * dh, 2.0 ** -fkr),
                                np.full(G * dh, 2.0 ** -fv)])
        ks = {"attn": linear(h + "attn", np.concatenate([wq, wk, wv]), out_unit, units)}
        a[h + "qn_g"], a[h + "qn_eps"] = gains(w("self_attn.q_norm")), eps_of(2.0 ** -fqr)
        a[h + "kn_g"], a[h + "kn_eps"] = gains(w("self_attn.k_norm")), eps_of(2.0 ** -fkr)
        # the rotated output of a norm is in units of 2^-(OUT_FRAC + ROT_FRAC)
        a[h + "q_shift"] = np.array([OUT_FRAC + ROT_FRAC - b for b in fq], dtype=np.int64)
        a[h + "k_shift"] = np.array([OUT_FRAC + ROT_FRAC - b for b in fk], dtype=np.int64)
        # attention logit = (q . k) * query_scale, in units of 2^-Z_FRAC
        sm, sk = zip(*(multipliers(2.0 ** (Z_FRAC - fq[i] - fk[i // (H // G)]) * fcfg["query_scale"], 1,
                                   h + "score") for i in range(H)))
        a[h + "score_m"] = np.array([int(m[0]) for m in sm], dtype=np.int64)
        a[h + "score_k"] = np.array(sk, dtype=np.int64)
        mix_unit = 2.0 ** -(P_BITS + fv)
        wo = w("self_attn.o_proj")
        fao = fitting(formats["attn_out"][l], mix_unit, wo)
        ks["proj"] = linear(h + "proj", wo, mix_unit, np.full(d, 2.0 ** -fao))
        a[h + "n2_g"], a[h + "n2_eps"] = gains(w("post_attention_layernorm")), eps_of(2.0 ** -fao)
        a[h + "n3_g"], a[h + "n3_eps"] = gains(w("pre_feedforward_layernorm")), eps_of(res_unit)
        units = np.concatenate([np.full(F, 2.0 ** -GELU_IN_FRAC), np.full(F, 2.0 ** -UP_FRAC)])
        ks["fc"] = linear(h + "fc", np.concatenate([w("mlp.gate_proj"), w("mlp.up_proj")]), out_unit, units)
        wd = w("mlp.down_proj")
        fmo = fitting(formats["mlp_out"][l], 2.0 ** -GELU_OUT_FRAC, wd)
        ks["mproj"] = linear(h + "mproj", wd, 2.0 ** -GELU_OUT_FRAC, np.full(d, 2.0 ** -fmo))
        a[h + "n4_g"], a[h + "n4_eps"] = gains(w("post_feedforward_layernorm")), eps_of(2.0 ** -fmo)
        report["layers"].append({"layer": l, "local": bool(fcfg["local"][l]), "query_frac_bits": fq,
                                 "key_frac_bits": fk, "value_frac_bits": fv, "raw_query_frac_bits": fqr,
                                 "raw_key_frac_bits": fkr, "attn_out_frac_bits": fao, "mlp_out_frac_bits": fmo,
                                 "shifts": ks})
    # The output head and the embedding share one int8 matrix (Gemma 3 ties them). Stored is
    # (embedding - mean row) / column scale, as for SPEC-0003: the mean row adds the same amount to
    # every logit of a position and is left out of the logits; the column scales move into the gains of
    # the last norm. The embedding undoes both and applies the float model's factor sqrt(d): a
    # multiplier per column, and the mean row times that factor as one row added to every position.
    emb = f64("model.embed_tokens.weight")
    mean_row = emb.mean(axis=0)
    col = np.abs(emb - mean_row).max(axis=0)
    col = np.where(col > 0, col, 1.0)
    centred = (emb - mean_row) / col
    a["nf_g"] = np.rint((1.0 + f64("model.norm.weight")) * col * 2.0 ** GAIN_FRAC).astype(np.int64)
    a["nf_eps"] = eps_of(res_unit)
    wq, scale = quantise_rows(centred)
    m, k = multipliers(out_unit * scale / 2.0 ** -LOGIT_FRAC, 31, "head")
    a["head_w"], a["head_m"], a["head_k"] = wq, m, np.array([k])
    report["head_shift"] = k
    factor = math.sqrt(d)
    m_row, k_row = multipliers24(scale, "emb_m")
    m_col, k_col = multipliers24(factor * col / res_unit, "emb_c")
    a["emb_m"], a["emb_c"], a["emb_k"] = m_row, m_col, np.array([k_row + k_col])
    a["emb_b"] = np.rint(factor * mean_row / res_unit).astype(np.int64)
    report["emb_shift"] = k_row + k_col
    return cfg, a, report


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--model", required=True, help="model.safetensors of Gemma 3 (downloaded, not tracked)")
    ap.add_argument("--config", required=True, help="config.json of the model")
    ap.add_argument("--calibration", required=True, help="token file of the calibration text")
    ap.add_argument("--n-ctx", type=int, default=N_CTX, help="positions the file gets rotation tables for")
    ap.add_argument("--out", required=True)
    ap.add_argument("--report", required=True)
    args = ap.parse_args()

    with open(args.config, encoding="utf-8") as f:
        hf = json.load(f)
    sd = floatmodel.load_safetensors(args.model)
    fcfg = floatmodel.config_from_files(hf, sd)
    token_lists = [ids for _, ids in read_token_file(args.calibration)]
    formats = formats_from_calibration(sd, fcfg, token_lists)
    cfg, arrays, report = convert(sd, fcfg, formats, n_ctx=args.n_ctx)
    report["largest_seen_in_calibration"] = formats["seen"]
    weights.write(args.out, cfg, arrays)
    report.update({"semantics": weights.SEMANTICS_ID, "config": cfg, "bytes": weights.file_size(cfg),
                   "sha256": weights.commitment(args.out),
                   "calibration_texts": len(token_lists),
                   "calibration_tokens": sum(len(t) for t in token_lists)})
    with open(args.report, "w", encoding="utf-8") as f:
        json.dump(report, f, indent=1)
        f.write("\n")
    print(f"wrote {args.out}: {report['bytes']} bytes, semantics {report['semantics']}")
    print(f"model commitment (SHA-256 of the file): {report['sha256']}")
    print(f"calibration: {report['calibration_texts']} texts, {report['calibration_tokens']} tokens")
    print(f"report: {args.report}")


if __name__ == "__main__":
    main()
