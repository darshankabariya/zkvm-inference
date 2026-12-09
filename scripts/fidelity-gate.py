#!/usr/bin/env python3
"""Roadmap item 4: the integer GPT-2 124M measured against the fidelity check of the inference-proofs benchmark, on
the machine it runs on. This script measures; model/fidelity_gate.py derives the check's result from what it prints.

Run, from the repository root, after scripts/m1-setup.sh and `cargo build --release`:

    python3 -I scripts/fidelity-gate.py --prompts FILE [--fetch]

FILE is the benchmark's prompt file of its GPT-2 rung: 15 prompts of 512 token ids, one JSON list a line. It is not
in this repository, whose texts are its own, and this script does not download it: the benchmark makes it with its
own command, `iproofs level prompts gpt-2 --out DIR`, in a checkout of its repository at COMMIT below (the command
downloads the public-domain texts its prompts are cut from). The script checks the file against the digest that the
benchmark's fidelity run records (`prompts_digest` of fidelity-run.json) and stops if it differs.

What it does, in order:
1. Reads the benchmark's files listed in FILES from DIR (attachments/raw/fidelity-gate/, which git ignores). With
   --fetch it first downloads them from the benchmark's public repository at COMMIT. Each file is checked against
   its SHA-256 in FILES; a different file stops the script. The files are data: nothing in them is run.
2. Checks the prompts file (above), and that the weights file's SHA-256, which is the model commitment of this
   repository (plan/DECISIONS.md, D-009), is the commitment that each of the benchmark's three sessions names.
3. Runs `intgpt2 greedy --new 512` on the 15 prompts, one at a time, on this machine, and keeps its replies in
   out/fidelity-gate/.
4. Scores every reply by FI-3 of the benchmark's RFC-0018: the number of its leading tokens equal to the reference
   reply's, 0 to 512. Scored: this machine's replies; the claimed outputs of the proofs of the three sessions the
   benchmark ran, each proof accepted, slot k answering prompts 5(k-1) to 5k-1 (RFC-0018, its terms); and the
   replies of the rung's seven controls, which the benchmark ran.

What it prints, for research/runs/fidelity-gate.md (model/fidelity_gate.py reads these lines):
- SHA256 <digest> <file>, for each file read;
- ALPHA and EXACT_UP_TO, the test's settings in the level file; SLOTS, the requests at a time of the benchmark's
  fidelity run (fidelity-run.json);
- SCORES <name> <kind> <recipe> <15 counts in prompt order>, for the two rows (kind `row`) and each control in the
  level file's order (kind `honest` or `damaged`, as the level file gives it);
- SAME <n> of 15: how many of this machine's replies equal the sessions' claimed outputs, token for token;
- TIME <seconds>: the wall time of step 3.
"""

import argparse
import hashlib
import json
import os
import re
import subprocess
import sys
import time
import urllib.request

COMMIT = "bf33f0435c5ca79c7b49a33fe9bd4ac9da02d041"  # 4 Dec 2026, 16:10 UTC: the merge after the GPT-2 rung's run
REPO = "https://raw.githubusercontent.com/ai-verification-observatory/inference-proofs"
FILES = {  # path in the benchmark's repository at COMMIT: SHA-256 of the file as fetched on 9 Dec 2026
    "levels/L1.yaml": "6b7b0a069f46a5d6646e3768b57d0b77c01492ea12e80f639b59cb3d819aaa3e",
    "preview/fidelity/gpt-2/fidelity-run.json": "a0e977dd1d3aa4d652e83d2c3be958c28e222fff2d91f81dd6960a4334488b9b",
    "preview/fidelity/gpt-2/replies/reference.jsonl": "765bd1a99d3771b3ce43b7eae253951a1785b0bcec6be1b37198d53a6c933e49",
    "preview/fidelity/gpt-2/replies/reference-2.jsonl": "765bd1a99d3771b3ce43b7eae253951a1785b0bcec6be1b37198d53a6c933e49",
    "preview/fidelity/gpt-2/replies/q8_0.jsonl": "f67b2c151fcd82b404a1e24a7d3871517fd50fff467216548f9536b2141061dd",
    "preview/fidelity/gpt-2/replies/q4_k_m.jsonl": "f7e8ffc337a90a8bbb13b5a6ebbe16c8dd929946bed2a2e85c1bce064cdbb46d",
    "preview/fidelity/gpt-2/replies/q3_k_s.jsonl": "3c309f214ac0b6f8d20b22c9abec10e0cc69a972465f8d5f636264b1db43e6a3",
    "preview/fidelity/gpt-2/replies/q2_k.jsonl": "af97904f5c689b1223e5f768a78c250da70723a7cd6eb5fa2e74ce091cd98c9f",
    "preview/fidelity/gpt-2/replies/drop-every-4th-block.jsonl":
        "2358b7ced0474fd704db7f5fbf5fb2382babecf0b80049f6e4183ef3eb48d8d3",
    "preview/fidelity/gpt-2/replies/smaller-model.jsonl": "ea08544f7d08a9b37e511efead065deeda21cf4dc9916dcf88341f2032bdf8a0",
    "preview/zkvm-inference/slot-1/run.json": "8bcd5c26a47e202cb1c32426f4a4e7721765cb1ef6176a9579145d71b9d81a7d",
    "preview/zkvm-inference/slot-2/run.json": "70224a8768b089d38f7222d5de079328f7e976c5ed4e01e418769829262c84d5",
    "preview/zkvm-inference/slot-3/run.json": "22112f126648b747aa851483c2b6350b0cfc4aa4c38a307bf8a486ce53f76b57",
    "preview/zkvm-inference/slot-1/manifest.json": "52cc4faccaed28ed6c56660b86f07df9ade8d27a6a82282fcf26ed44a3c44054",
    "preview/zkvm-inference/slot-2/manifest.json": "10ccf3ccd5e272a1d06b953f4bb55063172166abacab75358fe107e3b9ddf521",
    "preview/zkvm-inference/slot-3/manifest.json": "520b1349a0553fbe85e615b4e43929c68d0cbaa3ad2e82e8c8a263656a03007c",
}
RUNG, SLOTS_OF_LEVEL, PER_SESSION, REPLY = "gpt-2", 3, 5, 512


def fail(message):
    sys.exit(f"fidelity-gate: {message}")


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def fetch(folder):
    for path in FILES:
        target = os.path.join(folder, path)
        os.makedirs(os.path.dirname(target), exist_ok=True)
        with urllib.request.urlopen(f"{REPO}/{COMMIT}/{path}", timeout=60) as r, open(target, "wb") as f:
            f.write(r.read())


def jsonl(path):
    with open(path, encoding="utf-8") as f:
        return [json.loads(line) for line in f if line.strip()]


def matched_prefix(reply, reference):
    """FI-3: the number of leading tokens of the reply equal to the reference reply's."""
    n = 0
    for a, b in zip(reply, reference):
        if a != b:
            break
        n += 1
    return n


def controls_of(level_text):
    """The rung's controls in the level file's order: (id, kind, recipe), the recipe `quantize` with its type."""
    rung = re.search(r'\n  - id: "' + re.escape(RUNG) + r'"\n(.*?)(?=\n  - id: |\n\S)', level_text, re.S)
    block = re.search(r"\n    controls:\n(.*)", rung.group(1), re.S).group(1)
    out = []
    for item in re.split(r"\n      - ", "\n" + block)[1:]:
        field = lambda name: (re.search(name + r': "([^"]+)"', item) or [None, None])[1]
        recipe = field("recipe") + (":" + field("type") if field("type") else "")
        out.append((field("id"), field("kind"), recipe))
    return out


def setting(level_text, name):
    return re.search(r"\n  " + name + r": ([0-9.]+)\n", level_text).group(1)


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--prompts", required=True, help="the benchmark's prompts.jsonl of the GPT-2 rung")
    ap.add_argument("--dir", default="attachments/raw/fidelity-gate", help="where the benchmark's files are")
    ap.add_argument("--fetch", action="store_true", help="download the benchmark's files into --dir first")
    ap.add_argument("--weights", default="out/gpt2-int.bin")
    ap.add_argument("--intgpt2", default="target/release/intgpt2")
    ap.add_argument("--out", default="out/fidelity-gate")
    args = ap.parse_args()

    if args.fetch:
        fetch(args.dir)
    for path, want in FILES.items():
        got = sha256(os.path.join(args.dir, path))
        if got != want:
            fail(f"{path}: SHA-256 {got}, not the {want} of commit {COMMIT}")
        print(f"SHA256 {got} {path}")

    def read(path):
        return os.path.join(args.dir, path)

    run = json.load(open(read("preview/fidelity/gpt-2/fidelity-run.json"), encoding="utf-8"))
    digest = sha256(args.prompts)
    if run["rung"] != RUNG or run["prompts_digest"] != "sha256:" + digest:
        fail(f"{args.prompts}: SHA-256 {digest}, not the prompts of the benchmark's run ({run['prompts_digest']})")
    print(f"SHA256 {digest} the prompts file")
    prompts = jsonl(args.prompts)
    if len(prompts) != SLOTS_OF_LEVEL * PER_SESSION or any(len(p) != 512 for p in prompts):
        fail(f"{args.prompts}: not 15 prompts of 512 token ids")

    commitment = sha256(args.weights)
    print(f"SHA256 {commitment} {args.weights}")
    for k in range(1, SLOTS_OF_LEVEL + 1):
        named = json.load(open(read(f"preview/zkvm-inference/slot-{k}/manifest.json"), encoding="utf-8"))
        if named["commitment"]["commitment_id"] != commitment:
            fail(f"session {k} names the commitment {named['commitment']['commitment_id']}, not the weights file's")

    level = open(read("levels/L1.yaml"), encoding="utf-8").read()
    print(f"ALPHA {setting(level, 'alpha')}")
    print(f"EXACT_UP_TO {setting(level, 'exact_up_to')}")
    print(f"SLOTS {run['slots']}")

    reference = jsonl(read("preview/fidelity/gpt-2/replies/reference.jsonl"))
    if len(reference) != len(prompts) or any(len(r) != REPLY for r in reference):
        fail("the reference replies are not 15 of 512 tokens")

    # The sessions' claimed outputs, in prompt order: slot k answers prompts 5(k-1) to 5k-1, each proof accepted.
    sessions = []
    for k in range(1, SLOTS_OF_LEVEL + 1):
        proofs = json.load(open(read(f"preview/zkvm-inference/slot-{k}/run.json"), encoding="utf-8"))["proofs"]
        by_request = {}
        for proof in proofs:
            if proof["verdict"] != "accept":
                fail(f"session {k}: proof {proof['proof_id']} was not accepted")
            by_request.setdefault(proof["request_index"], []).extend(proof["claimed_output"])
        if sorted(by_request) != list(range(PER_SESSION)):
            fail(f"session {k}: its proofs do not cover requests 0 to {PER_SESSION - 1}")
        sessions += [by_request[i] for i in range(PER_SESSION)]

    # This machine's replies: the integer model's greedy reply of 512 tokens to each prompt.
    os.makedirs(args.out, exist_ok=True)
    tokens = os.path.join(args.out, "prompts.tokens.txt")
    with open(tokens, "w", encoding="utf-8") as f:
        f.write("# The benchmark's 15 prompts of its GPT-2 rung (not this repository's texts): p00 to p14.\n")
        for i, ids in enumerate(prompts):
            f.write(f"p{i:02d} " + " ".join(map(str, ids)) + "\n")
    start = time.monotonic()
    done = subprocess.run([args.intgpt2, "greedy", "--weights", args.weights, "--tokens", tokens, "--new",
                           str(REPLY)], capture_output=True, text=True)
    seconds = time.monotonic() - start
    if done.returncode != 0:
        fail(f"intgpt2 greedy exited {done.returncode}: {done.stderr.strip()}")
    replies = {}
    for line in done.stdout.splitlines():
        if line.startswith("greedy "):
            words = line.split()
            replies[words[1]] = [int(w) for w in words[2:]]
    laptop = [replies[f"p{i:02d}"] for i in range(len(prompts))]
    with open(os.path.join(args.out, "laptop.jsonl"), "w", encoding="utf-8") as f:
        for reply in laptop:
            f.write(json.dumps(reply, separators=(",", ":")) + "\n")
    print(f"SHA256 {sha256(os.path.join(args.out, 'laptop.jsonl'))} {os.path.join(args.out, 'laptop.jsonl')}")

    def scores(rows):
        return " ".join(str(matched_prefix(r, ref)) for r, ref in zip(rows, reference))

    print(f"SCORES laptop row intgpt2-greedy {scores(laptop)}")
    print(f"SCORES sessions row claimed-outputs {scores(sessions)}")
    for ident, kind, recipe in controls_of(level):
        rows = jsonl(read(f"preview/fidelity/gpt-2/replies/{ident}.jsonl"))
        if len(rows) != len(reference):
            fail(f"control {ident}: {len(rows)} replies, not {len(reference)}")
        print(f"SCORES {ident} {kind} {recipe} {scores(rows)}")
    same = sum(a == b for a, b in zip(laptop, sessions))
    print(f"SAME {same} of {len(laptop)}")
    print(f"TIME {seconds:.2f}")


if __name__ == "__main__":
    main()
