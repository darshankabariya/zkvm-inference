"""Which matrix costs fidelity when it is stored as int8? A float experiment on the calibration text.

Run:  python -I -m intgpt2.ablate --model attachments/raw/gpt2/model.safetensors \
          --config attachments/raw/gpt2/config.json --tokens convert/calibration/calibration.tokens.txt

Everything here is floating point (the float64 copy of GPT-2 in floatmodel.py). One kind of matrix at
a time is replaced by what its int8 version stands for (rounded to 8 bits with one scale per row,
then scaled back), and the top tokens are compared with those of the unchanged model. Nothing else of
the integer scheme is simulated. This is the experiment that led from the first attempt of milestone
M1 to the second (research/log.md); it is a development aid, run on the calibration text, and its
figures are not fidelity figures of the integer model.
"""

import argparse
import json

import numpy as np

from . import floatmodel
from .convert import quantise_rows
from .tokens import read_token_file

BLOCK = {"query-key-value matrices": "attn.c_attn.weight", "attention projections": "attn.c_proj.weight",
         "first MLP matrices": "mlp.c_fc.weight", "second MLP matrices": "mlp.c_proj.weight"}


def as_int8(w_rows):
    q, scale = quantise_rows(w_rows)
    return q * scale[:, None]


def embedding_plain(wte):
    return as_int8(wte)


def embedding_equalised(wte):
    """As the converter stores it: mean row removed, every column scaled to largest entry 1."""
    mean_row = wte.mean(axis=0)
    col = np.abs(wte - mean_row).max(axis=0)
    return as_int8((wte - mean_row) / col) * col + mean_row


def variant(sd, kinds, embedding):
    out = dict(sd)
    for name in sd:
        if any(name.endswith(BLOCK[k]) for k in kinds):
            out[name] = as_int8(sd[name].astype(np.float64).T).T        # GPT-2 stores (inputs, outputs)
    if embedding is not None:
        out["wte.weight"] = embedding(sd["wte.weight"].astype(np.float64))
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--model", required=True)
    ap.add_argument("--config", required=True)
    ap.add_argument("--tokens", required=True)
    args = ap.parse_args()
    with open(args.config, encoding="utf-8") as f:
        n_head = json.load(f)["n_head"]
    sd = floatmodel.load_safetensors(args.model)
    seqs = [ids for _, ids in read_token_file(args.tokens)]
    top = lambda model: [floatmodel.forward(model, ids, n_head).argmax(axis=-1) for ids in seqs]
    ref = top(sd)
    total = sum(len(ids) for ids in seqs)
    every = list(BLOCK)
    rows = [(f"only the {k}", [k], None) for k in every]
    rows += [("only the embedding matrix (also the output head), one scale per row", [], embedding_plain),
             ("only the embedding matrix, mean row removed and columns equalised", [], embedding_equalised),
             ("all five kinds, embedding matrix with one scale per row (attempt 1)", every, embedding_plain),
             ("all five kinds, embedding matrix equalised (attempt 2)", every, embedding_equalised)]
    print(f"float64 model with int8 matrices, against the unchanged float64 model: {len(seqs)} texts, {total} positions")
    print("positions with the same top token | matrices stored as int8")
    for label, kinds, embedding in rows:
        got = top(variant(sd, kinds, embedding))
        agree = sum(int((a == b).sum()) for a, b in zip(got, ref))
        print(f"  {agree:4d} of {total} = {100.0 * agree / total:6.2f} % | {label}")


if __name__ == "__main__":
    main()
