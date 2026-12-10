"""A made-up weights file of GPT-2's decoder at a size of one's choosing, and its description, for timing R made by
streaming at sizes this laptop has no model of (milestone M28; scripts/m28-root-scale.sh).

    python -I -m intgpt2.scale --layers 40 --width 4096 --heads 32 --mlp 16384 OUT.bin

Writes OUT.bin, the arrays in the file's order, one array at a time, and OUT.txt, the file's description (format 1,
descriptions/README.md), whose sizes are the file's. Every value is random over the range a valid file allows, as in
synth-c (convert/intgpt2/synth.py): nothing in the file resembles a model, and nothing about any model's weights is
in it. The vocabulary, the context and the tables are GPT-2 124M's. Seeded: the same arguments give the same file.
"""

import argparse
import struct
import sys

import numpy as np

from . import weights

VOCAB, N_CTX, N_EXP, N_GELU = 50257, 1024, 22528, 16384   # GPT-2 124M's, as SPEC-0003 has them
SEED = 20261211


def config(layers, width, heads, mlp):
    cfg = {"version": weights.VERSION, "n_layer": layers, "n_head": heads, "n_embd": width, "n_ctx": N_CTX,
           "vocab": VOCAB, "d_mlp": mlp, "ln_eps": 1 << 20, "n_exp": N_EXP, "n_gelu": N_GELU}
    weights.check_config(cfg)
    return cfg


def i32_values(rng, name, shape):
    """Random values of an int32 array over the range SPEC-0003, section 5.3, allows it (as synth-c's)."""
    base = name.split(".")[-1]
    if base == "exp":
        a = rng.integers(0, (1 << 30) + 1, shape)
        a[0] = 1 << 30
        return a
    if base in ("attn_k", "proj_k", "fc_k", "mproj_k", "head_k"):
        return rng.integers(31, 63, shape)
    if base in ("score_k", "emb_k"):
        return rng.integers(1, 63, shape)
    if base in ("emb_m", "emb_c"):
        return rng.integers(-(1 << 24) + 1, 1 << 24, shape)
    b = int(rng.integers(1, 32))
    return rng.integers(-(1 << b), 1 << b, shape)


def write(path, cfg):
    """Writes the file one array at a time; returns its length in bytes."""
    rng = np.random.default_rng(SEED)
    with open(path, "wb") as f:
        head = weights.MAGIC + struct.pack("<10I", *(cfg[k] for k in weights.HEADER_FIELDS))
        f.write(head + bytes(weights.HEADER_BYTES - len(head)))
        for name, shape in weights.i32_layout(cfg):
            f.write(i32_values(rng, name, shape).astype("<i4").tobytes())
        for name, shape in weights.i8_layout(cfg):
            rows, cols = shape
            step = max(1, (1 << 26) // cols)       # at most 64 MiB at a time
            for r in range(0, rows, step):
                f.write(rng.integers(-128, 128, (min(step, rows - r), cols), dtype=np.int8).tobytes())
        n = f.tell()
    if n != weights.file_size(cfg):
        raise ValueError(f"{path}: {n} bytes written, {weights.file_size(cfg)} expected")
    return n


def description(model, cfg):
    """The file's description, as crates/tensor/model/src/desc.rs writes one of GPT-2's decoder (gpt2_text)."""
    head = cfg["n_embd"] // cfg["n_head"]
    lines = [
        "# A model's description for build B's prover, format 1 (descriptions/README.md).",
        "# Made by convert/intgpt2/scale.py for a made-up weights file of GPT-2's decoder: no model's.",
        "format 1", f"model {model}", f"semantics {weights.SEMANTICS_ID}", f"layers {cfg['n_layer']}",
        f"width {cfg['n_embd']}", f"heads {cfg['n_head']}", f"kv-heads {cfg['n_head']}", f"head-size {head}",
        f"mlp-width {cfg['d_mlp']}", f"vocab {cfg['vocab']}", f"context {cfg['n_ctx']}", f"exp-table {cfg['n_exp']}",
        f"activation-table {cfg['n_gelu']}", "embedding tied", "positions learned", "norm layernorm",
        "norm-eps 1e-05", "attention-bias all", "qk-norm none", "rotation none", "window none", "post-norms none",
        "mlp plain", "mlp-bias yes", "activation gelu-tanh", "softcap none",
    ]
    return "\n".join(lines) + "\n"


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--layers", type=int, required=True)
    ap.add_argument("--width", type=int, required=True)
    ap.add_argument("--heads", type=int, required=True)
    ap.add_argument("--mlp", type=int, required=True)
    ap.add_argument("out", help="the weights file to write; its description goes beside it, ending in .txt")
    a = ap.parse_args(argv)
    if a.width % a.heads or (a.width // a.heads) & (a.width // a.heads - 1):
        sys.exit("a head's size, the width over the heads, must be a power of two")
    cfg = config(a.layers, a.width, a.heads, a.mlp)
    n = write(a.out, cfg)
    stem = a.out[:-4] if a.out.endswith(".bin") else a.out
    with open(stem + ".txt", "w", encoding="ascii", newline="\n") as f:
        f.write(description(stem.rsplit("/", 1)[-1], cfg))
    params = sum(int(np.prod(s)) for _, s in weights.i32_layout(cfg) + weights.i8_layout(cfg))
    print(f"RESULT scale_file bytes={n} values={params} layers={a.layers} width={a.width} heads={a.heads} "
          f"mlp={a.mlp} description={stem}.txt")


if __name__ == "__main__":
    main()
