"""The float reference: the published GPT-2 124M run unchanged in PyTorch (float32, CPU).

Run:  python -I -m intgpt2.floatref --model-dir attachments/raw/gpt2 \
          --prompts tests/prompts/prompts.tokens.txt --reply-tokens 16 --out out/float-ref.json

For every prompt it records the top token at every position (the prompt is fed once; position t sees
tokens 0..t), and the greedy reply of the given length. Ties go to the smallest token id, as in
SPEC-0003. The weights are read from model.safetensors only; nothing is fetched (offline mode is set
before the libraries are imported).

The result can differ between machines in the last bits of a logit, and so, rarely, in a top token:
float32 sums depend on the order the linear-algebra library adds in.
"""

import argparse
import json
import os

os.environ.setdefault("HF_HUB_OFFLINE", "1")
os.environ.setdefault("TRANSFORMERS_OFFLINE", "1")
os.environ.setdefault("HF_HUB_DISABLE_TELEMETRY", "1")

from .tokens import read_token_file


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--model-dir", required=True, help="folder with config.json and model.safetensors")
    ap.add_argument("--prompts", required=True, help="token file")
    ap.add_argument("--reply-tokens", type=int, default=16)
    ap.add_argument("--out", required=True)
    args = ap.parse_args()

    import torch
    import transformers
    from transformers import GPT2LMHeadModel

    transformers.utils.logging.set_verbosity_error()
    transformers.utils.logging.disable_progress_bar()
    model = GPT2LMHeadModel.from_pretrained(args.model_dir, local_files_only=True, use_safetensors=True)
    model.eval()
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
        "what": "published GPT-2 124M, float32, PyTorch on CPU",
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
