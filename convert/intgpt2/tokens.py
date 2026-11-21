"""Token files, and the one place where text is turned into GPT-2 token ids.

A token file is plain text: one line per prompt, an identifier followed by the token ids, separated by
single spaces. Lines that start with '#' are comments. The Rust code reads the same files, so that no
tokenizer is needed outside this module.

Run:  python -I -m intgpt2.tokens encode --tokenizer attachments/raw/gpt2/tokenizer.json \
          --text tests/prompts/prompts.json --out tests/prompts/prompts.tokens.txt
      python -I -m intgpt2.tokens check  (same arguments: fails if the tracked ids differ)
"""

import argparse
import json
import sys


def read_token_file(path):
    """Returns a list of (identifier, [token ids])."""
    out = []
    with open(path, encoding="ascii") as f:
        for line in f:
            line = line.strip()
            if not line or line.startswith("#"):
                continue
            parts = line.split(" ")
            out.append((parts[0], [int(p) for p in parts[1:]]))
    return out


def write_token_file(path, items, header):
    with open(path, "w", encoding="ascii") as f:
        for line in header:
            f.write("# " + line + "\n")
        for ident, ids in items:
            f.write(ident + " " + " ".join(str(i) for i in ids) + "\n")


def encode_texts(tokenizer_json, text_json):
    # Imported here: only this function needs the tokenizers package and the downloaded tokenizer file.
    from tokenizers import Tokenizer

    tok = Tokenizer.from_file(tokenizer_json)
    with open(text_json, encoding="utf-8") as f:
        entries = json.load(f)
    return [(e["id"], tok.encode(e["text"], add_special_tokens=False).ids) for e in entries]


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("mode", choices=("encode", "check"))
    ap.add_argument("--tokenizer", required=True, help="tokenizer.json of GPT-2 (downloaded, not tracked)")
    ap.add_argument("--text", required=True, help="JSON list of {id, text}")
    ap.add_argument("--out", required=True, help="token file to write (encode) or to compare with (check)")
    ap.add_argument("--min-tokens", type=int, default=0)
    args = ap.parse_args()

    items = encode_texts(args.tokenizer, args.text)
    lengths = [len(ids) for _, ids in items]
    if min(lengths) < args.min_tokens:
        sys.exit(f"a text has {min(lengths)} tokens, fewer than {args.min_tokens}")
    if args.mode == "encode":
        write_token_file(args.out, items, [
            f"GPT-2 token ids of {args.text}, one text per line: identifier, then the ids.",
            "Made by: python -I -m intgpt2.tokens encode (convert/intgpt2/tokens.py). No special tokens added.",
        ])
        print(f"wrote {args.out}: {len(items)} texts, {sum(lengths)} tokens, "
              f"shortest {min(lengths)}, longest {max(lengths)}")
    else:
        tracked = read_token_file(args.out)
        if tracked != items:
            sys.exit(f"MISMATCH: {args.out} does not hold the token ids of {args.text}")
        print(f"ok: {args.out} holds the token ids of {args.text}: {len(items)} texts, {sum(lengths)} tokens, "
              f"shortest {min(lengths)}, longest {max(lengths)}")


if __name__ == "__main__":
    main()
