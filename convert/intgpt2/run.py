"""Runs the NumPy reference on token ids and prints digests, in the same format as the Rust command.

Run:  python -I -m intgpt2.run digests --weights out/gpt2-int.bin --tokens tests/prompts/prompts.tokens.txt [--layers]
      python -I -m intgpt2.run greedy  --weights out/gpt2-int.bin --tokens tests/prompts/prompts.tokens.txt --new 16

The Rust command (crates/host, `intgpt2`) takes the same arguments and prints the same lines, so the
two outputs can be compared with diff. A digest is the SHA-256 of the values as little-endian int32
in row-major order: of all logits of a prompt, of its top tokens, and with --layers of the residual
stream after the embedding and after each half block. The last line counts what was hashed.
"""

import argparse
import sys

from . import forward, weights
from .tokens import read_token_file


def header_lines(path, cfg):
    return [f"commitment {weights.commitment(path)}",
            f"semantics {weights.SEMANTICS_ID}",
            "config " + " ".join(f"{k}={cfg[k]}" for k in ("n_layer", "n_head", "n_embd", "n_ctx", "vocab", "d_mlp"))]


def digests_lines(model, sequences, layers):
    out, positions, count = [], 0, 0
    for ident, ids in sequences:
        model.reset()
        stages = []
        observe = (lambda name, arr: stages.append((name, forward.digest_i32(arr)))) if layers else None
        logits = model.extend(ids, observe=observe)
        top = forward.argmax_lowest(logits)
        out += [f"stage {ident} {name} {digest}" for name, digest in stages]
        out.append(f"prompt {ident} tokens {len(ids)} logits {forward.digest_i32(logits)} "
                   f"top {forward.digest_i32(top)}")
        positions += len(ids)
        count += logits.size
    out.append(f"total sequences {len(sequences)} positions {positions} logits {count}")
    return out


def greedy_lines(model, sequences, n_new):
    return [f"greedy {ident} " + " ".join(str(t) for t in forward.greedy(model, ids, n_new))
            for ident, ids in sequences]


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("mode", choices=("digests", "greedy"))
    ap.add_argument("--weights", required=True)
    ap.add_argument("--tokens", required=True, help="token file")
    ap.add_argument("--layers", action="store_true", help="digests: also print one line per stage")
    ap.add_argument("--new", type=int, default=16, help="greedy: number of tokens to generate")
    args = ap.parse_args()

    cfg, arrays = weights.read(args.weights)
    model = forward.Model(cfg, arrays)
    sequences = read_token_file(args.tokens)
    try:
        lines = (digests_lines(model, sequences, args.layers) if args.mode == "digests"
                 else greedy_lines(model, sequences, args.new))
    except ValueError as e:
        sys.exit(str(e))
    print("\n".join(header_lines(args.weights, cfg) + lines))


if __name__ == "__main__":
    main()
