"""The one place where text is turned into Llama 3 token ids.

Run:  python -I -m intgpt2.llama3.tokens encode --tokenizer-json attachments/raw/llama3-1b/tokenizer.json \
          --config attachments/raw/llama3-1b/config.json --text tests/prompts/prompts.json \
          --out tests/prompts/llama3.prompts.tokens.txt
      python -I -m intgpt2.llama3.tokens check   (same arguments: fails if the tracked ids differ)
      python -I -m intgpt2.llama3.tokens long --tokens tests/prompts/llama3.prompts.tokens.txt \
          --out tests/prompts/llama3.long.tokens.txt [--check]

The ids are those of the model's own `tokenizer.json`, read with the `tokenizers` package as the float reference
loads it, with its special tokens: every sequence starts with the beginning-of-sequence token, which the file's
post-processor puts there, and the command fails unless it is the one `config.json` names (`bos_token_id`).
Llama 3.2 1B and Llama 3.1 8B have one tokenizer: one token file serves both. With a second `--tokenizer-json`
(`--also`), the same texts are encoded with it too, and the command fails unless both give the same ids.

Token files are those of the module `tokens` one folder up: one line per text, an identifier and the ids.
"""

import argparse
import json
import sys

from ..gemma3.tokens import long_sequence
from ..tokens import read_token_file, write_token_file


def encode_texts(tokenizer_json, config_json, text_json, also=None):
    """Returns [(id, ids)], each starting with the beginning-of-sequence token. Imports are here: only this
    function needs the tokenizer package."""
    from tokenizers import Tokenizer

    with open(config_json, encoding="utf-8") as f:
        bos = json.load(f)["bos_token_id"]
    tok = Tokenizer.from_file(tokenizer_json)
    with open(text_json, encoding="utf-8") as f:
        entries = json.load(f)
    items = []
    for e in entries:
        ids = tok.encode(e["text"], add_special_tokens=True).ids
        if not ids or ids[0] != bos or bos in ids[1:]:
            raise SystemExit(f"{e['id']}: the ids do not start with the beginning-of-sequence token {bos} alone")
        items.append((e["id"], ids))
    for other in also or []:
        second = Tokenizer.from_file(other)
        for e, (_, ids) in zip(entries, items):
            if second.encode(e["text"], add_special_tokens=True).ids != ids:
                raise SystemExit(f"MISMATCH: {other} and {tokenizer_json} give other ids for {e['id']}")
    return items


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("mode", choices=("encode", "check", "long"))
    ap.add_argument("--tokenizer-json", help="tokenizer.json of Llama 3 (downloaded, not tracked)")
    ap.add_argument("--config", help="config.json of the same model: its bos_token_id")
    ap.add_argument("--also", action="append", help="another tokenizer.json to hold to the same ids")
    ap.add_argument("--text", help="JSON list of {id, text}")
    ap.add_argument("--tokens", help="long: the token file of the texts")
    ap.add_argument("--length", type=int, default=1024)
    ap.add_argument("--check", action="store_true", help="long: compare with --out instead of writing it")
    ap.add_argument("--out", required=True, help="token file to write, or to compare with")
    ap.add_argument("--min-tokens", type=int, default=0)
    args = ap.parse_args()

    if args.mode == "long":
        items = long_sequence(read_token_file(args.tokens), args.length)
        if args.check:
            if read_token_file(args.out) != items:
                sys.exit(f"MISMATCH: {args.out} is not the texts of {args.tokens} one after the other")
            print(f"ok: {args.out} is the first {args.length} tokens of the texts of {args.tokens}")
        else:
            write_token_file(args.out, items, [
                f"One sequence of {args.length} tokens: the beginning-of-sequence token, then the token ids of",
                f"{args.tokens} one text after the other, each without its own first token, cut after",
                f"{args.length} tokens. Used to compare the implementations on a long pass; it is not part of the",
                "fidelity figure.",
            ])
        return
    if not (args.tokenizer_json and args.config and args.text):
        sys.exit("encode and check need --tokenizer-json, --config and --text")
    items = encode_texts(args.tokenizer_json, args.config, args.text, args.also)
    short = [ident for ident, ids in items if len(ids) < args.min_tokens]
    if short:
        sys.exit(f"fewer than {args.min_tokens} tokens: {', '.join(short)}")
    if args.mode == "check":
        if read_token_file(args.out) != items:
            sys.exit(f"MISMATCH: {args.out} is not what the tokenizer gives for {args.text}")
        print(f"ok: {args.out} holds the ids of the {len(items)} texts of {args.text}")
        return
    write_token_file(args.out, items, [
        f"Token ids of the texts of {args.text}, made with the model's tokenizer.json (the `tokenizers`",
        "package) with its special tokens: each starts with the beginning-of-sequence token.",
        "Llama 3.2 1B and Llama 3.1 8B have one tokenizer: these ids serve both.",
    ])
    print(f"wrote {args.out}: {len(items)} texts, {sum(len(ids) for _, ids in items)} tokens")


if __name__ == "__main__":
    main()
