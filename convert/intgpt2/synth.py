"""Small synthetic models for the bit-exact tests, with the logits the NumPy reference gives for them.

Run:  python -I -m intgpt2.synth --out tests/fixtures          (writes the files)
      python -I -m intgpt2.synth --out tests/fixtures --check  (fails if the tracked files differ)

Three models, all seeded, none related to GPT-2's weights:

  synth-a  a random float transformer of GPT-2's shape, passed through the converter. Values stay in
           the ranges the scheme was designed for. Holds the two real tables.
  synth-b  the same with large random weights, formats chosen too fine and a few entries set to
           extreme values, so that every clamp of the scheme is hit.
  synth-c  every array filled with random integers over its whole valid range, with short tables.
           Nothing in it resembles a model; it tests that the arithmetic is defined, and agrees, for
           any valid file.

For each model: <name>.bin (the weights file), <name>.tokens.txt (token sequences), <name>.logits.txt
(one line per position: sequence, position, then every logit), <name>.trace.txt (the residual
stream after the embedding and after each half block: sequence, stage, position, then the values),
<name>.digests.txt (what `python -I -m intgpt2.run digests --layers` prints for the model) and
<name>.greedy.txt (what `intgpt2.run greedy --new 5` prints when every sequence is cut to its first
GREEDY_PROMPT tokens).
"""

import argparse
import os
import sys

import numpy as np

from . import convert, forward, run, weights
from .tokens import read_token_file, write_token_file

EXTENSIONS = (".bin", ".tokens.txt", ".logits.txt", ".trace.txt", ".digests.txt", ".greedy.txt")
GREEDY_PROMPT, GREEDY_NEW = 4, 5


def float_model(rng, n_layer, d, n_ctx, vocab, d_mlp, spread):
    """A random state dict with GPT-2's tensor names. `spread` scales every weight matrix."""
    n = lambda *shape, s=1.0: (rng.standard_normal(shape) * s).astype(np.float32)
    sd = {"wte.weight": n(vocab, d, s=0.3), "wpe.weight": n(n_ctx, d, s=0.1),
          "ln_f.weight": 1 + n(d, s=0.3), "ln_f.bias": n(d, s=0.2)}
    for l in range(n_layer):
        p = f"h.{l}."
        for ln in ("ln_1", "ln_2"):
            sd[p + ln + ".weight"] = 1 + n(d, s=0.3)
            sd[p + ln + ".bias"] = n(d, s=0.2)
        sd[p + "attn.c_attn.weight"] = n(d, 3 * d, s=0.3 * spread)
        sd[p + "attn.c_attn.bias"] = n(3 * d, s=0.1)
        sd[p + "attn.c_proj.weight"] = n(d, d, s=0.2 * spread)
        sd[p + "attn.c_proj.bias"] = n(d, s=0.1)
        sd[p + "mlp.c_fc.weight"] = n(d, d_mlp, s=0.6 * spread)
        sd[p + "mlp.c_fc.bias"] = n(d_mlp, s=0.1)
        sd[p + "mlp.c_proj.weight"] = n(d_mlp, d, s=0.2 * spread)
        sd[p + "mlp.c_proj.bias"] = n(d, s=0.1)
    return sd


def sequences(rng, cfg, count):
    """Token sequences: one of full length, one of a single token, the rest in between, some with a
    token repeated."""
    out = [("s0", rng.integers(0, cfg["vocab"], cfg["n_ctx"]).tolist()),
           ("s1", rng.integers(0, cfg["vocab"], 1).tolist())]
    for i in range(2, count):
        ids = rng.integers(0, cfg["vocab"], int(rng.integers(2, cfg["n_ctx"]))).tolist()
        ids[len(ids) // 2] = ids[0]
        out.append((f"s{i}", ids))
    return out


def model_a():
    rng = np.random.default_rng(20261121)
    sd = float_model(rng, n_layer=2, d=16, n_ctx=24, vocab=64, d_mlp=64, spread=1.0)
    n_head = 2
    calib = [rng.integers(0, 64, 24).tolist() for _ in range(4)]
    cfg, arrays, _ = convert.convert(sd, n_head, 1e-5, convert.formats_from_calibration(sd, n_head, calib))
    return cfg, arrays, sequences(rng, cfg, 4)


def model_b():
    rng = np.random.default_rng(20261122)
    n_layer, n_head = 3, 3
    sd = float_model(rng, n_layer=n_layer, d=24, n_ctx=20, vocab=48, d_mlp=40, spread=6.0)
    sd["wpe.weight"][5] *= 3.0e5                     # the residual clamp
    too_fine = {"query": [[12] * n_head] * n_layer, "key": [[12] * n_head] * n_layer, "value": [13] * n_layer}
    cfg, a, _ = convert.convert(sd, n_head, 1e-5, too_fine)
    a["head_w"][3, :5] = -128                        # the one int8 value the converter never writes
    a["h0.attn_w"][7, ::3] = -128
    a["h1.fc_m"][::5] *= -1                          # negative and zero multipliers
    a["h1.fc_m"][1::7] = 0
    a["h2.mproj_b"][0], a["h2.mproj_b"][1] = (1 << 31) - 1, -(1 << 31)
    a["h0.fc_b"][::4] = 3 << 24                      # GELU inputs beyond the table and beyond the clamp
    a["h0.fc_b"][2::4] = -(3 << 24)
    a["emb_m"][2], a["emb_m"][4] = (1 << 24) - 1, -((1 << 24) - 1)
    a["head_m"][::6] = (1 << 31) - 1                 # the logit clamp
    a["lnf_g"][0], a["lnf_b"][1] = -(1 << 31), (1 << 31) - 1
    return cfg, a, sequences(rng, cfg, 4)


def model_c():
    rng = np.random.default_rng(20261123)
    cfg = {"version": weights.VERSION, "n_layer": 2, "n_head": 2, "n_embd": 12, "n_ctx": 16, "vocab": 40,
           "d_mlp": 20, "ln_eps": int(rng.integers(1, 1 << 31)), "n_exp": 48, "n_gelu": 32}

    def wide(shape):
        """Each array gets its own magnitude: uniform in [-2^b, 2^b - 1], b drawn from 1 to 31."""
        b = int(rng.integers(1, 32))
        return rng.integers(-(1 << b), 1 << b, shape)

    a = {}
    for name, shape in weights.i32_layout(cfg):
        base = name.split(".")[-1]
        if base == "exp":
            a[name] = rng.integers(0, (1 << 30) + 1, shape)
            a[name][0] = 1 << 30
        elif base in ("attn_k", "proj_k", "fc_k", "mproj_k", "head_k"):
            a[name] = rng.integers(31, 63, shape)
        elif base in ("score_k", "emb_k"):
            a[name] = rng.integers(1, 63, shape)
        elif base in ("emb_m", "emb_c"):
            a[name] = rng.integers(-(1 << 24) + 1, 1 << 24, shape)
        else:
            a[name] = wide(shape)
    for name, shape in weights.i8_layout(cfg):
        a[name] = rng.integers(-128, 128, shape).astype(np.int8)
    a = {k: np.asarray(v, dtype=np.int64) if v.dtype != np.int8 else v for k, v in a.items()}
    return cfg, a, sequences(rng, cfg, 4)


MODELS = {"synth-a": model_a, "synth-b": model_b, "synth-c": model_c}


def expected(cfg, arrays, seqs):
    """Lines of the logits file and of the trace file, from the NumPy reference."""
    model = forward.Model(cfg, arrays)
    logit_lines, trace_lines = [], []
    for ident, ids in seqs:
        model.reset()
        stages = []
        logits = model.extend(ids, observe=lambda name, arr: stages.append((name, arr.copy())))
        for t in range(len(ids)):
            logit_lines.append(f"{ident} {t} " + " ".join(str(int(v)) for v in logits[t]))
        for name, arr in stages:
            for t in range(len(ids)):
                trace_lines.append(f"{ident} {name} {t} " + " ".join(str(int(v)) for v in arr[t]))
    return logit_lines, trace_lines, model.clamped


def build(out_dir, name):
    cfg, arrays, seqs = MODELS[name]()
    base = os.path.join(out_dir, name)
    weights.write(base + ".bin", cfg, arrays)
    cfg, arrays = weights.read(base + ".bin")          # what the tests will read
    write_token_file(base + ".tokens.txt", seqs,
                     [f"Token sequences for the synthetic model {name}. Made by convert/intgpt2/synth.py."])
    logit_lines, trace_lines, clamped = expected(cfg, arrays, seqs)
    with open(base + ".logits.txt", "w", encoding="ascii") as f:
        f.write(f"# Logits of {name} from the NumPy reference: sequence, position, then one value per token id.\n")
        f.write("\n".join(logit_lines) + "\n")
    with open(base + ".trace.txt", "w", encoding="ascii") as f:
        f.write(f"# Residual stream of {name} from the NumPy reference: sequence, stage, position, values.\n")
        f.write("\n".join(trace_lines) + "\n")
    model = forward.Model(cfg, arrays)
    head = run.header_lines(base + ".bin", cfg)
    with open(base + ".digests.txt", "w", encoding="ascii") as f:
        f.write("\n".join(head + run.digests_lines(model, seqs, True)) + "\n")
    short = [(ident, ids[:GREEDY_PROMPT]) for ident, ids in seqs]
    with open(base + ".greedy.txt", "w", encoding="ascii") as f:
        f.write("\n".join(head + run.greedy_lines(model, short, GREEDY_NEW)) + "\n")
    return cfg, clamped


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--out", required=True)
    ap.add_argument("--check", action="store_true", help="write to a temporary folder and compare")
    args = ap.parse_args()
    if not args.check:
        os.makedirs(args.out, exist_ok=True)
        for name in MODELS:
            cfg, clamped = build(args.out, name)
            print(f"{name}: {weights.file_size(cfg)} bytes; values changed by each clamp: {clamped}")
        return
    import tempfile
    bad = 0
    with tempfile.TemporaryDirectory() as tmp:
        for name in MODELS:
            build(tmp, name)
            for ext in EXTENSIONS:
                with open(os.path.join(tmp, name + ext), "rb") as f1, \
                        open(os.path.join(args.out, name + ext), "rb") as f2:
                    same = f1.read() == f2.read()
                print(f"{name}{ext}: {'same as tracked' if same else 'DIFFERS from the tracked file'}")
                bad += not same
    if bad:
        sys.exit(f"{bad} fixture files differ from what synth.py writes now")


if __name__ == "__main__":
    main()
