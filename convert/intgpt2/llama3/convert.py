"""Converter: the published Llama 3 weights (bfloat16) to the integer weights file of SPEC-0005.

Run:  python -I -m intgpt2.llama3.convert --model attachments/raw/llama3-1b/model.safetensors \
          --config attachments/raw/llama3-1b/config.json \
          --calibration convert/calibration/llama3.calibration.tokens.txt \
          --out out/llama3-1b-int.bin --report out/llama3-1b-convert-report.json

`--model` takes one .safetensors file or the index of several (`model.safetensors.index.json`). This is the
only place where floating point touches the model. What it computes with floating point (scales, multipliers,
gains, units) ends up as integers in the file; the forward pass reads only the file. SPEC-0005, section 8,
describes the procedure; the file it writes is what counts.

The file is written a block at a time: the int32 arrays first, then each block's int8 matrices as they are made,
so that the converter of Llama 3.1 8B holds one block's float matrices at a time and not the model's.
"""

import argparse
import json
import struct

import numpy as np

from . import floatmodel, tables, weights
from .forward import (ACT_IN_FRAC, ACT_OUT_FRAC, GAIN_FRAC, LOGIT_FRAC, OUT_FRAC, P_BITS, RES_MAX, ROT_FRAC,
                      UP_FRAC, V_MAX, Z_FRAC, qk_bits)
from ..convert import frac_bits, multipliers, multipliers24, quantise_rows
from ..tokens import read_token_file

N_CTX = 1024    # positions the file gets rotation tables for


def calibrate(sd, fcfg, token_lists):
    """The largest magnitudes seen on the calibration text: of the residual stream, of the values per block; of
    the queries per block and query head and of the keys per block and key-value head, before and after the
    rotation."""
    L, H, G = fcfg["n_layer"], fcfg["n_head"], fcfg["n_kv_head"]
    seen = {"resid": np.zeros(L + 1), "resid_mid": np.zeros(L), "v": np.zeros(L),
            "q_raw": np.zeros((L, H)), "k_raw": np.zeros((L, G)), "q": np.zeros((L, H)), "k": np.zeros((L, G))}

    def observe(name, l, arr):
        if name in ("q", "k", "q_raw", "k_raw"):
            seen[name][l] = np.maximum(seen[name][l], np.abs(arr).max(axis=(1, 2)))
        elif name in seen:
            seen[name][l] = max(seen[name][l], float(np.abs(arr).max()))

    for ids in token_lists:
        floatmodel.forward(sd, fcfg, ids, observe=observe, logits=False)
    return seen


def formats_from_calibration(sd, fcfg, token_lists):
    """Fractional bits of every value whose unit the file chooses, so that MARGIN times the largest value seen
    on the calibration text still fits its bound."""
    qk_max = (1 << qk_bits(fcfg["d_head"])) - 1
    seen = calibrate(sd, fcfg, token_lists)
    largest_resid = max(float(seen["resid"].max()), float(seen["resid_mid"].max()))
    return {"resid": frac_bits(largest_resid, RES_MAX),
            "value": [frac_bits(x, V_MAX) for x in seen["v"]],
            "query": [[frac_bits(max(a, b), qk_max) for a, b in zip(r0, r1)]
                      for r0, r1 in zip(seen["q_raw"], seen["q"])],
            "key": [[frac_bits(max(a, b), qk_max) for a, b in zip(r0, r1)]
                    for r0, r1 in zip(seen["k_raw"], seen["k"])],
            "seen": {k: v.tolist() for k, v in seen.items()}}


def table_of(sd, name, rows=8192):
    """A matrix of one row per token id stored as SPEC-0005, section 8, says: (rows - mean row) / column
    factor, rows quantised to int8 with a scale each. Returns (int8 matrix, row scales, column factors, mean
    row). Read `rows` rows at a time, so that the float64 copy of Llama 3.1 8B's matrix (4.2 GB) is never made
    whole; quantise_rows works row by row, so the int8 matrix is the same as from one piece."""
    n, width = sd.shape(name)
    raw = sd[name]
    chunks = lambda: ((i, np.asarray(raw[i:i + rows], dtype=np.float64)) for i in range(0, n, rows))
    total = np.zeros(width)
    for _, c in chunks():
        total += c.sum(axis=0)
    mean_row = total / n
    col = np.zeros(width)
    for _, c in chunks():
        col = np.maximum(col, np.abs(c - mean_row).max(axis=0))
    col = np.where(col > 0, col, 1.0)
    wq, scale = np.empty((n, width), dtype=np.int8), np.empty(n)
    for i, c in chunks():
        wq[i:i + len(c)], scale[i:i + len(c)] = quantise_rows((c - mean_row) / col)
    return wq, scale, col, mean_row


def convert(sd, fcfg, formats, n_ctx=N_CTX, sink=None):
    """Returns (cfg, arrays, report). `fcfg` as returned by floatmodel.config_from_files(), `formats` as
    returned by formats_from_calibration(). With `sink(name, int8 matrix)` each block's int8 matrices go to it as
    they are made, in the file's order, and are not kept in `arrays`; the head's and the embedding's are kept."""
    L, d, dh, H, G, F = (fcfg[k] for k in ("n_layer", "d", "d_head", "n_head", "n_kv_head", "d_mlp"))
    f64 = lambda name: np.asarray(sd[name], dtype=np.float64)
    exp, silu = tables.exp_table(), tables.silu_table()
    tied = 1 if fcfg["tied"] else 0
    cfg = {"version": weights.VERSION, "n_layer": L, "n_head": H, "n_kv_head": G, "d_head": dh, "n_embd": d,
           "n_ctx": n_ctx, "vocab": fcfg["vocab"], "d_mlp": F, "tied": tied, "n_exp": len(exp),
           "n_silu": len(silu)}
    a = {"exp": np.array(exp, dtype=np.int64), "silu": np.array(silu, dtype=np.int64)}
    cos, sin = tables.rot_tables(n_ctx, dh, fcfg["theta"], fcfg["rule"])
    a["rot_cos"], a["rot_sin"] = np.array(cos, dtype=np.int64), np.array(sin, dtype=np.int64)
    report = {"layers": [], "resid_frac_bits": formats["resid"]}
    res_unit, out_unit = 2.0 ** -formats["resid"], 2.0 ** -OUT_FRAC
    gains = lambda w: np.rint(w * 2.0 ** GAIN_FRAC).astype(np.int64)
    eps = np.array([max(1, int(round(fcfg["eps"] / (res_unit * res_unit))))], dtype=np.int64)
    keep = sink or (lambda name, wq: a.__setitem__(name, wq))

    def linear(name, w_rows, in_unit, out_units):
        """out_units: one number per row. The input unit excludes the dynamic shift."""
        wq, scale = quantise_rows(w_rows)
        m, k = multipliers(in_unit * scale / out_units, 31, name)
        keep(name + "_w", wq)
        a[name + "_m"], a[name + "_k"] = m, np.array([k])
        return k

    for l in range(L):
        p, h = f"model.layers.{l}.", f"h{l}."
        w = lambda name: f64(p + name + ".weight")
        fq, fk, fv = formats["query"][l], formats["key"][l], formats["value"][l]
        a[h + "n1_g"], a[h + "n1_eps"] = gains(w("input_layernorm")), eps
        units = np.concatenate([np.repeat(2.0 ** -np.array(fq, dtype=np.float64), dh),
                                np.repeat(2.0 ** -np.array(fk, dtype=np.float64), dh),
                                np.full(G * dh, 2.0 ** -fv)])
        ks = {"attn": linear(h + "attn", np.concatenate([w("self_attn.q_proj"), w("self_attn.k_proj"),
                                                          w("self_attn.v_proj")]), out_unit, units)}
        # the rotated queries and keys are in units 2^-20 finer than before the rotation
        a[h + "q_shift"] = np.full(H, ROT_FRAC, dtype=np.int64)
        a[h + "k_shift"] = np.full(G, ROT_FRAC, dtype=np.int64)
        # attention logit = (q . k) * d_head^-0.5, in units of 2^-Z_FRAC
        sm, sk = zip(*(multipliers(2.0 ** (Z_FRAC - fq[i] - fk[i // (H // G)]) * dh ** -0.5, 1, h + "score")
                       for i in range(H)))
        a[h + "score_m"] = np.array([int(m[0]) for m in sm], dtype=np.int64)
        a[h + "score_k"] = np.array(sk, dtype=np.int64)
        mix_unit = 2.0 ** -(P_BITS + fv)
        ks["proj"] = linear(h + "proj", w("self_attn.o_proj"), mix_unit, np.full(d, res_unit))
        a[h + "n2_g"], a[h + "n2_eps"] = gains(w("post_attention_layernorm")), eps
        units = np.concatenate([np.full(F, 2.0 ** -ACT_IN_FRAC), np.full(F, 2.0 ** -UP_FRAC)])
        ks["fc"] = linear(h + "fc", np.concatenate([w("mlp.gate_proj"), w("mlp.up_proj")]), out_unit, units)
        ks["mproj"] = linear(h + "mproj", w("mlp.down_proj"), 2.0 ** -ACT_OUT_FRAC, np.full(d, res_unit))
        report["layers"].append({"layer": l, "query_frac_bits": fq, "key_frac_bits": fk, "value_frac_bits": fv,
                                 "shifts": ks})
    # The head: as SPEC-0003 and SPEC-0004 store it (section 8). The column factors move into the last norm's
    # gains; the mean row adds the same amount to every logit of a position and is left out.
    head = "model.embed_tokens.weight" if tied else "lm_head.weight"
    wq, scale, col, mean_row = table_of(sd, head)
    a["nf_g"] = np.rint(f64("model.norm.weight") * col * 2.0 ** GAIN_FRAC).astype(np.int64)
    a["nf_eps"] = eps
    m, k = multipliers(out_unit * scale / 2.0 ** -LOGIT_FRAC, 31, "head")
    a["head_w"], a["head_m"], a["head_k"] = wq, m, np.array([k])
    report["head_shift"] = k
    if not tied:
        # The embedding's own matrix, stored the same way with its own mean row and column factors.
        wq, scale, col, mean_row = table_of(sd, "model.embed_tokens.weight")
        a["emb_w"] = wq
    m_row, k_row = multipliers24(scale, "emb_m")
    m_col, k_col = multipliers24(col / res_unit, "emb_c")
    a["emb_m"], a["emb_c"], a["emb_k"] = m_row, m_col, np.array([k_row + k_col])
    a["emb_b"] = np.rint(mean_row / res_unit).astype(np.int64)
    report["emb_shift"] = k_row + k_col
    return cfg, a, report


def write_streamed(path, sd, fcfg, formats, n_ctx=N_CTX):
    """Writes the file of convert() with each block's int8 matrices sent to the file as they are made: the int32
    arrays are written last, over the room left for them, since they are known only at the end. Returns
    (cfg, report)."""
    probe = {k: fcfg[k] for k in ("n_layer", "n_head", "n_kv_head", "d_head", "d_mlp", "vocab")}
    cfg0 = dict(probe, version=weights.VERSION, n_embd=fcfg["d"], n_ctx=n_ctx, tied=1 if fcfg["tied"] else 0,
                n_exp=len(tables.exp_table()), n_silu=tables.SILU_ENTRIES)
    n32 = sum(int(np.prod(s)) for _, s in weights.i32_layout(cfg0))
    with open(path, "wb") as f:
        f.truncate(weights.file_size(cfg0))
        f.seek(weights.HEADER_BYTES + 4 * n32)
        order = [name for name, _ in weights.i8_layout(cfg0)]
        sent = []

        def sink(name, wq):
            if order[len(sent)] != name:
                raise ValueError(f"{name}: written out of the file's order")
            f.write(np.asarray(wq).astype("i1").tobytes())
            sent.append(name)

        cfg, a, report = convert(sd, fcfg, formats, n_ctx=n_ctx, sink=sink)
        if cfg != cfg0:
            raise ValueError("the configuration changed while the file was written")
        for name in order[len(sent):]:
            f.write(np.asarray(a[name]).astype("i1").tobytes())
            sent.append(name)
        weights.check_config(cfg)
        weights.check_arrays(cfg, a)
        f.seek(0)
        head = weights.MAGIC + struct.pack(f"<{len(weights.HEADER_FIELDS)}I",
                                           *(cfg[k] for k in weights.HEADER_FIELDS))
        f.write(head + bytes(weights.HEADER_BYTES - len(head)))
        for name, shape in weights.i32_layout(cfg):
            arr = np.asarray(a[name])
            if arr.shape != tuple(shape) or arr.min() < -(1 << 31) or arr.max() > (1 << 31) - 1:
                raise ValueError(f"{name}: not an int32 array of shape {shape}")
            f.write(arr.astype("<i4").tobytes())
    weights.read(path)          # the file is valid as written
    return cfg, report


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--model", required=True, help="model.safetensors, or its index (downloaded, not tracked)")
    ap.add_argument("--config", required=True, help="config.json of the model")
    ap.add_argument("--calibration", required=True, help="token file of the calibration text")
    ap.add_argument("--n-ctx", type=int, default=N_CTX, help="positions the file gets rotation tables for")
    ap.add_argument("--out", required=True)
    ap.add_argument("--report", required=True)
    args = ap.parse_args()

    with open(args.config, encoding="utf-8") as f:
        hf = json.load(f)
    sd = floatmodel.load(args.model)
    fcfg = floatmodel.config_from_files(hf, sd)
    token_lists = [ids for _, ids in read_token_file(args.calibration)]
    formats = formats_from_calibration(sd, fcfg, token_lists)
    cfg, report = write_streamed(args.out, sd, fcfg, formats, n_ctx=args.n_ctx)
    report["largest_seen_in_calibration"] = formats["seen"]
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
