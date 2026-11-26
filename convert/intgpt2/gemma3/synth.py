"""Small synthetic models of Gemma 3's shape for the bit-exact tests, with the logits the NumPy
reference gives for them.

Run:  python -I -m intgpt2.gemma3.synth --out tests/fixtures          (writes the files)
      python -I -m intgpt2.gemma3.synth --out tests/fixtures --check  (fails if the tracked files differ)

Three models, all seeded, none related to Gemma's weights. Each has blocks of both kinds, and a window
smaller than its context, so that its local blocks cut positions off:

  gemma3-synth-a  a random float transformer of Gemma 3's shape, passed through the converter. Values
                  stay in the ranges the scheme was designed for. Holds the two real tables of SPEC-0003
                  and rotation tables of the formula. Two query heads on one key-value head.
  gemma3-synth-b  the same with large random weights, and entries set to extreme values so that the
                  clamps of the scheme are hit: of the residual stream, of a norm's input, of queries,
                  keys and values, of the GELU input and the second factor, and of the logits
                  (convert/tests/test_gemma3.py requires each count to be above zero; the clamp at the
                  end of Quantise is in the vectors of SPEC-0003). Four query heads on two key-value heads.
  gemma3-synth-c  every array filled with random integers over its whole valid range, the rotation
                  tables included, with short tables. Nothing in it resembles a model; it tests that the
                  arithmetic is defined, and agrees, for any valid file.

For each model the six files of the synthetic models of SPEC-0003 (`synth` one folder up): <name>.bin,
.tokens.txt, .logits.txt, .trace.txt, .digests.txt and .greedy.txt.
"""

import argparse
import os
import sys

import numpy as np

from . import convert, floatmodel, forward, weights
from .. import run
from ..synth import EXTENSIONS, GREEDY_NEW, GREEDY_PROMPT, sequences
from ..tokens import write_token_file


def hf_config(n_layer, d, d_head, n_head, n_kv, d_mlp, vocab, local, window):
    """The fields of a model's config.json that floatmodel.config_from_files() reads."""
    return {"model_type": "gemma3_text", "hidden_activation": "gelu_pytorch_tanh",
            "num_hidden_layers": n_layer, "hidden_size": d, "head_dim": d_head, "num_attention_heads": n_head,
            "num_key_value_heads": n_kv, "intermediate_size": d_mlp, "vocab_size": vocab,
            "layer_types": ["sliding_attention" if c else "full_attention" for c in local],
            "sliding_window": window, "rope_local_base_freq": 10000.0, "rope_theta": 1000000.0,
            "rms_norm_eps": 1e-06, "query_pre_attn_scalar": d_head, "bos_token_id": 2,
            "attn_logit_softcapping": None, "final_logit_softcapping": None, "attention_bias": False,
            "use_bidirectional_attention": False}


def float_model(rng, hf, spread):
    """A random state dict with Gemma 3's tensor names. `spread` scales every weight matrix."""
    n = lambda *shape, s=1.0: (rng.standard_normal(shape) * s).astype(np.float32)
    d, dh, f = hf["hidden_size"], hf["head_dim"], hf["intermediate_size"]
    hq, g = hf["num_attention_heads"], hf["num_key_value_heads"]
    sd = {"model.embed_tokens.weight": n(hf["vocab_size"], d, s=0.3), "model.norm.weight": n(d, s=0.5)}
    for l in range(hf["num_hidden_layers"]):
        p = f"model.layers.{l}."
        for norm in ("input_layernorm", "post_attention_layernorm", "pre_feedforward_layernorm",
                     "post_feedforward_layernorm"):
            sd[p + norm + ".weight"] = n(d, s=0.5)           # the gain of the norm is 1 + this
        sd[p + "self_attn.q_norm.weight"] = n(dh, s=0.5)
        sd[p + "self_attn.k_norm.weight"] = n(dh, s=0.5)
        sd[p + "self_attn.q_proj.weight"] = n(hq * dh, d, s=0.3 * spread)
        sd[p + "self_attn.k_proj.weight"] = n(g * dh, d, s=0.3 * spread)
        sd[p + "self_attn.v_proj.weight"] = n(g * dh, d, s=0.3 * spread)
        sd[p + "self_attn.o_proj.weight"] = n(d, hq * dh, s=0.2 * spread)
        sd[p + "mlp.gate_proj.weight"] = n(f, d, s=0.6 * spread)
        sd[p + "mlp.up_proj.weight"] = n(f, d, s=0.6 * spread)
        sd[p + "mlp.down_proj.weight"] = n(d, f, s=0.2 * spread)
    return sd


def converted(rng, hf, n_ctx, spread):
    sd = float_model(rng, hf, spread)
    fcfg = floatmodel.config_from_files(hf, sd)
    calib = [rng.integers(0, hf["vocab_size"], n_ctx).tolist() for _ in range(4)]
    return convert.convert(sd, fcfg, convert.formats_from_calibration(sd, fcfg, calib), n_ctx=n_ctx)[:2]


def model_a():
    rng = np.random.default_rng(20261126)
    hf = hf_config(n_layer=3, d=16, d_head=8, n_head=2, n_kv=1, d_mlp=24, vocab=64,
                   local=[True, False, True], window=6)
    cfg, arrays = converted(rng, hf, 24, 1.0)
    return cfg, arrays, sequences(rng, cfg, 4)


def model_b():
    rng = np.random.default_rng(20261127)
    hf = hf_config(n_layer=3, d=20, d_head=6, n_head=4, n_kv=2, d_mlp=28, vocab=48,
                   local=[True, True, False], window=4)
    cfg, a = converted(rng, hf, 20, 6.0)
    dh, f = cfg["d_head"], cfg["d_mlp"]
    big, small = (1 << 31) - 1, -(1 << 31)
    # The residual clamp and the logit clamp: the shifts of the embedding and of the head made
    # smaller, so that every embedding and every logit is larger by a power of two and the largest
    # of them pass the clamp. (Not by the row added to every position: with entries of it at the
    # ends of their range every position has the same activations whatever its token is, and a
    # request with a changed prompt token is then a true claim, which no tamper test can refuse.)
    a["emb_k"][0] = max(1, int(a["emb_k"][0]) - 18)
    a["head_k"][0] = max(31, int(a["head_k"][0]) - 12)
    a["head_w"][3, :5] = -128                        # the one int8 value the converter never writes
    a["h0.attn_w"][7, ::3] = -128
    a["h1.fc_m"][::5] *= -1                          # negative and zero multipliers
    a["h1.fc_m"][1::7] = 0
    # A multiplier at the end of its range reaches a clamp only beside the smallest shift of its matrix.
    a["h0.fc_k"][0] = a["h2.mproj_k"][0] = a["h1.attn_k"][0] = 31
    a["h0.fc_m"][:f:4] = big                         # GELU inputs beyond the table and beyond the clamp
    a["h0.fc_m"][2:f:4] = small
    a["h0.fc_m"][f + 1::4] = big                     # the clamp of the second factor
    a["h2.mproj_m"][0], a["h2.mproj_m"][1] = big, small     # the clamp of a norm's input
    a["h1.attn_m"][:dh] = big                        # the same for the queries before their norm
    a["h1.attn_m"][-3:] = big                        # the clamp of the values
    a["h0.q_shift"][0] = 1                           # the clamp of the queries
    a["h0.k_shift"][1] = 1                           # the clamp of the keys
    a["emb_m"][2], a["emb_m"][4] = (1 << 24) - 1, -((1 << 24) - 1)
    a["head_m"][::6] = big                           # the logit clamp
    a["nf_g"][0], a["h2.n4_g"][1], a["h0.qn_g"][2] = small, big, small
    a["h1.n1_eps"][0], a["h2.kn_eps"][0] = big, big
    a["rot_cos1"][3, 0], a["rot_sin0"][2, 1] = -(1 << 20), 1 << 20
    return cfg, a, sequences(rng, cfg, 4)


def model_c():
    rng = np.random.default_rng(20261128)
    cfg = {"version": weights.VERSION, "n_layer": 2, "n_head": 4, "n_kv_head": 2, "d_head": 6, "n_embd": 10,
           "n_ctx": 16, "vocab": 40, "d_mlp": 14, "window": 5, "n_exp": 48, "n_gelu": 32}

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
        elif base.startswith("rot_"):
            a[name] = rng.integers(-(1 << 20), (1 << 20) + 1, shape)
        elif base == "local":
            a[name] = np.array([1 - int(name[1]) % 2])        # block 0 local, block 1 not
        elif base.endswith("_eps"):
            a[name] = rng.integers(1, 1 << 31, shape)
        elif base in weights.WIDE_SHIFTS or base == "head_k":
            a[name] = rng.integers(31, 63, shape)
        elif base in weights.SHIFTS or base == "emb_k":
            a[name] = rng.integers(1, 63, shape)
        elif base in ("emb_m", "emb_c"):
            a[name] = rng.integers(-(1 << 24) + 1, 1 << 24, shape)
        else:
            a[name] = wide(shape)
    for name, shape in weights.i8_layout(cfg):
        a[name] = rng.integers(-128, 128, shape).astype(np.int8)
    a = {k: np.asarray(v, dtype=np.int64) if v.dtype != np.int8 else v for k, v in a.items()}
    return cfg, a, sequences(rng, cfg, 4)


MODELS = {"gemma3-synth-a": model_a, "gemma3-synth-b": model_b, "gemma3-synth-c": model_c}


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
                     [f"Token sequences for the synthetic model {name}. Made by convert/intgpt2/gemma3/synth.py."])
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
