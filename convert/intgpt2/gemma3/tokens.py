"""The one place where text is turned into Gemma 3 token ids.

Run:  python -I -m intgpt2.gemma3.tokens encode --tokenizer-model attachments/raw/gemma3/tokenizer.model \
          --text tests/prompts/prompts.json --out tests/prompts/gemma3.prompts.tokens.txt
      python -I -m intgpt2.gemma3.tokens check   (same arguments: fails if the tracked ids differ)
      python -I -m intgpt2.gemma3.tokens long --tokens tests/prompts/gemma3.prompts.tokens.txt \
          --out tests/prompts/gemma3.long.tokens.txt [--check]

The ids are those of the model's own SentencePiece file, `tokenizer.model`, read with the `sentencepiece`
package, and every sequence starts with the beginning-of-sequence token that this file names, as the
float model's tokenizer puts it there. With `--tokenizer-json` the same texts are also encoded with a
`tokenizer.json` (the `tokenizers` package, as the float reference loads it), and the command fails
unless both give the same ids.

Token files are those of the module `tokens` one folder up: one line per text, an identifier and the ids.
"""

import argparse
import json
import sys

from ..tokens import read_token_file, write_token_file


def encode_texts(tokenizer_model, text_json, tokenizer_json=None):
    """Returns [(id, [bos] + ids)]. Imports are here: only this function needs the tokenizer packages."""
    import sentencepiece

    sp = sentencepiece.SentencePieceProcessor(model_file=tokenizer_model)
    bos = sp.bos_id()
    if bos < 0:
        raise SystemExit("the tokenizer file names no beginning-of-sequence token")
    with open(text_json, encoding="utf-8") as f:
        entries = json.load(f)
    items = [(e["id"], [bos] + sp.encode(e["text"])) for e in entries]
    if tokenizer_json:
        from tokenizers import Tokenizer

        fast = Tokenizer.from_file(tokenizer_json)
        for e, (_, ids) in zip(entries, items):
            if fast.encode(e["text"], add_special_tokens=True).ids != ids:
                raise SystemExit(f"MISMATCH: {tokenizer_json} and {tokenizer_model} give other ids for {e['id']}")
    return items


def long_sequence(items, length):
    """One sequence of `length` ids: the first token of the first text, the beginning-of-sequence token,
    then the ids of the texts one after the other, each without its own first token."""
    ids = [items[0][1][0]] + [t for _, seq in items for t in seq[1:]]
    if len(ids) < length:
        raise SystemExit(f"the texts have {len(ids)} tokens, fewer than {length}")
    return [(f"long{length}", ids[:length])]


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("mode", choices=("encode", "check", "long"))
    ap.add_argument("--tokenizer-model", help="tokenizer.model of Gemma 3 (downloaded, not tracked)")
    ap.add_argument("--tokenizer-json", help="a tokenizer.json to hold to the same ids")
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
                f"{args.length} tokens. Used to compare the implementations on a pass longer than the window",
                "of a local block; it is not part of the fidelity figure.",
            ])
            print(f"wrote {args.out}: {len(items[0][1])} tokens")
        return

    items = encode_texts(args.tokenizer_model, args.text, args.tokenizer_json)
    lengths = [len(ids) for _, ids in items]
    if min(lengths) < args.min_tokens:
        sys.exit(f"a text has {min(lengths)} tokens, fewer than {args.min_tokens}")
    also = " The same ids from the tokenizer.json given." if args.tokenizer_json else ""
    if args.mode == "encode":
        write_token_file(args.out, items, [
            f"Gemma 3 token ids of {args.text}, one text per line: identifier, then the ids.",
            "Made by: python -I -m intgpt2.gemma3.tokens encode (convert/intgpt2/gemma3/tokens.py), from the",
            "model's SentencePiece file. Every line starts with its beginning-of-sequence token.",
        ])
        print(f"wrote {args.out}: {len(items)} texts, {sum(lengths)} tokens, "
              f"shortest {min(lengths)}, longest {max(lengths)}.{also}")
    else:
        if read_token_file(args.out) != items:
            sys.exit(f"MISMATCH: {args.out} does not hold the token ids of {args.text}")
        print(f"ok: {args.out} holds the token ids of {args.text}: {len(items)} texts, {sum(lengths)} tokens, "
              f"shortest {min(lengths)}, longest {max(lengths)}.{also}")


if __name__ == "__main__":
    main()
