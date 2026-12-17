"""The float reference: the published Llama 3 model run unchanged in PyTorch with `transformers` (CPU).

Run:  python -I -m intgpt2.llama3.floatref --model-dir attachments/raw/llama3-1b \
          --prompts tests/prompts/llama3.prompts.tokens.txt --reply-tokens 16 --out out/m30/float-ref.json

The same record as the float references of GPT-2 and Gemma 3 (`floatref` one folder up, `gemma3/floatref.py`):
for every prompt the top token at every position (the prompt is fed once; position t sees tokens 0..t), and the
greedy reply of the given length, ties to the smallest token id. The weights are published as bfloat16 and are
widened to float32, in which the model then computes; nothing is fetched (offline mode is set before the
libraries are imported). The token ids are fed as they are in the token file, which starts every sequence with the
beginning-of-sequence token; the model adds nothing.

The whole model is loaded: Llama 3.2 1B takes about 5 GB in float32, Llama 3.1 8B about 32 GB. Llama 3.1 8B's
reference was made this way on a rented machine with 755 GiB of memory (milestone M31,
research/runs/M31-llama3-8b.md); a machine that cannot hold the model in float32, as the laptop's 24 GiB cannot,
needs a reference run block by block from the mapped files, which this module does not have.

The result can differ between machines in the last bits of a logit, and so, rarely, in a top token.
"""

import argparse
import json
import os

os.environ.setdefault("HF_HUB_OFFLINE", "1")
os.environ.setdefault("TRANSFORMERS_OFFLINE", "1")
os.environ.setdefault("HF_HUB_DISABLE_TELEMETRY", "1")

from ..tokens import read_token_file


def load(model_dir):
    """The model in float32 on the CPU, in evaluation mode."""
    import torch
    import transformers
    from transformers import LlamaForCausalLM

    transformers.utils.logging.set_verbosity_error()
    transformers.utils.logging.disable_progress_bar()
    model = LlamaForCausalLM.from_pretrained(model_dir, local_files_only=True, use_safetensors=True,
                                             dtype=torch.float32)
    return model.eval()


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--model-dir", required=True, help="folder with config.json and the .safetensors files")
    ap.add_argument("--prompts", required=True, help="token file")
    ap.add_argument("--reply-tokens", type=int, default=16)
    ap.add_argument("--out", required=True)
    args = ap.parse_args()

    import torch
    import transformers

    model = load(args.model_dir)
    name = os.path.basename(os.path.normpath(args.model_dir))
    prompts = []
    with torch.no_grad():
        for ident, ids in read_token_file(args.prompts):
            logits = model(torch.tensor([ids])).logits[0]
            top = torch.argmax(logits, dim=-1).tolist()
            seq = list(ids)
            reply = []
            for _ in range(args.reply_tokens):
                nxt = int(torch.argmax(model(torch.tensor([seq])).logits[0, -1]))
                reply.append(nxt)
                seq.append(nxt)
            prompts.append({"id": ident, "tokens": len(ids), "top": top, "greedy": reply})
    out = {
        "what": f"published Llama 3 ({name}), bfloat16 weights widened to float32, PyTorch on CPU",
        "torch": torch.__version__,
        "transformers": transformers.__version__,
        "reply_tokens": args.reply_tokens,
        "prompts": prompts,
    }
    with open(args.out, "w", encoding="utf-8") as f:
        json.dump(out, f)
        f.write("\n")
    print(f"wrote {args.out}: {len(prompts)} prompts, {sum(p['tokens'] for p in prompts)} positions, "
          f"{args.reply_tokens} greedy tokens each (torch {torch.__version__}, "
          f"transformers {transformers.__version__})")


if __name__ == "__main__":
    main()
