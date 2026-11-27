#!/usr/bin/env python3
"""What the second architecture touched (milestone M10): files and lines added and changed, by area.

Run: python3 -I model/m10_touched.py [BASE [HEAD]]

Everything it prints is derived from `git diff --numstat BASE HEAD`: for each file the lines added and the
lines removed, as git counts them. BASE is the commit of `main` that milestone M10 started from, the merge
of pull request #20; HEAD is the commit to compare. Since milestone M11 that is by default the commit that
merged milestone M10 into `main`, so that later work is not counted as the second architecture's; until
then it was the checked-out commit, which `python3 -I model/m10_touched.py a8e8ad0 HEAD` still gives. A file
that git counts as binary (a weights file of a synthetic model) has no lines and is counted as a file only; a symbolic
link is one line, its target.

The table is the evidence for the claim under test at M10, "a new model is a new program, not a new
prover": a second architecture should need new model code and nothing in SP1, in the check of
`crates/check` or in the verifier's code. So after the table come the paths that the plan says must not
change (plan/BUILD-PLAN.md, "Milestone M10", "What must not change"), each with what git counts for it.
A line "removed" in a file is a line that was changed or deleted; "0 removed" means that no line the file
had before M10 was touched.
"""

import subprocess
import sys

BASE = "a8e8ad0"        # main at the start of milestone M10: the merge of pull request #20
HEAD = "4101e01"        # main with milestone M10 in it: the merge of pull request #21

# An area for every tracked path, first match first.
AREAS = [
    ("specification", ("specs/",)),
    ("converter and Python references", ("convert/intgpt2/", "convert/pyproject.toml", "convert/uv.lock",
                                          "convert/calibration/", "convert/README.md")),
    ("model: the first one", ("crates/model/src/", "crates/model/Cargo.toml")),
    ("model: the second one", ("crates/gemma3/src/", "crates/gemma3/Cargo.toml")),
    ("guest: the first program", ("crates/guest/",)),
    ("guest: the second program", ("crates/guest-gemma3/",)),
    ("claim", ("crates/claim/",)),
    ("check", ("crates/check/src/", "crates/check/Cargo.toml")),
    ("verifier: its code", ("crates/verifier/src/", "crates/verifier/Cargo.toml", "crates/verifier/program.txt")),
    ("verifier: its lockfile", ("crates/verifier/Cargo.lock",)),
    ("verifier: the second build", ("crates/verifier-gemma3/",)),
    ("tests and their data", ("tests/", "convert/tests/", "convert/tests_download/", "crates/model/tests/",
                              "crates/gemma3/tests/", "crates/check/tests/", "crates/host/tests/",
                              "crates/sp1/tests/", "crates/verifier/tests/")),
    ("prover, host side", ("crates/host/", "crates/sp1/", "Cargo.toml", "Cargo.lock")),
    ("scripts", ("scripts/",)),
    ("cost model", ("model/",)),
    ("documents and records", ("",)),
]

# The paths that must not change, and what is said beside each.
HELD = [
    ("crates/check/src/", "the check: field, challenges, the three checks, Checked"),
    ("crates/verifier/src/", "the verifier's code"),
    ("crates/verifier/program.txt", "the program of the integer GPT-2 that the verifier accepts"),
    ("crates/guest/", "the guest of the integer GPT-2"),
    ("crates/claim/", "the claim of SPEC-0001 as bytes"),
    ("crates/model/src/", "the integer GPT-2"),
    ("specs/SPEC-0001-claim.md", "the claim"),
    ("specs/SPEC-0002-checked-matmul.md", "the check's specification"),
    ("specs/SPEC-0003-integer-gpt2.md", "the integer GPT-2's specification"),
    ("tests/expected/gpt2-int", "the recorded digests of GPT-2 124M"),
    ("tests/requests/gpt2-", "the recorded requests of GPT-2 124M"),
]


def git(*args):
    return subprocess.run(["git", *args], capture_output=True, text=True, check=True).stdout


def area_of(path):
    for name, prefixes in AREAS:
        if any(path.startswith(p) for p in prefixes):
            return name
    raise AssertionError(path)


def main():
    base = sys.argv[1] if len(sys.argv) > 1 else BASE
    head = sys.argv[2] if len(sys.argv) > 2 else HEAD
    base_id, head_id = git("rev-parse", "--short", base).strip(), git("rev-parse", "--short", head).strip()
    status = {}
    for line in git("diff", "--name-status", "--no-renames", base, head).splitlines():
        code, path = line.split("\t")
        status[path] = code
    rows = []
    for line in git("diff", "--numstat", "--no-renames", base, head).splitlines():
        added, removed, path = line.split("\t")
        binary = added == "-"
        rows.append((path, status[path], 0 if binary else int(added), 0 if binary else int(removed), binary))

    print(f"== what milestone M10 touched: git diff --numstat {base_id} {head_id} (derived)")
    print(f"   {len(rows)} files; {sum(r[2] for r in rows):,} lines added, {sum(r[3] for r in rows):,} lines removed")
    print(f"   {'area':<34} {'new files':>9} {'changed':>8} {'deleted':>8} {'lines added':>12} {'lines removed':>14}")
    for name, _ in AREAS:
        mine = [r for r in rows if area_of(r[0]) == name]
        new = sum(1 for r in mine if r[1] == "A")
        changed = sum(1 for r in mine if r[1] == "M")
        deleted = sum(1 for r in mine if r[1] == "D")
        note = f"   ({sum(1 for r in mine if r[4])} binary)" if any(r[4] for r in mine) else ""
        print(f"   {name:<34} {new:>9} {changed:>8} {deleted:>8} {sum(r[2] for r in mine):>12,} "
              f"{sum(r[3] for r in mine):>14,}{note}")

    print("== the paths that must not change (plan/BUILD-PLAN.md, \"What must not change\")")
    for prefix, what in HELD:
        mine = [r for r in rows if r[0].startswith(prefix)]
        if not mine:
            print(f"   {prefix:<36} no file touched                      {what}")
            continue
        added, removed = sum(r[2] for r in mine), sum(r[3] for r in mine)
        kinds = ", ".join(f"{r[0][len(prefix):] or r[0]} {'new' if r[1] == 'A' else 'changed'} +{r[2]} -{r[3]}"
                          for r in mine)
        print(f"   {prefix:<36} {len(mine)} file(s), +{added} -{removed}: {kinds}")
        print(f"   {'':<36} {what}; " + ("no line that was there before was changed or removed"
                                         if removed == 0 else "LINES THAT WERE THERE BEFORE CHANGED"))

    print("== SP1: no file of SP1 is in this repository; what names its release")
    pins = git("grep", "-n", "-E", r'^(sp1-[a-z-]+|slop-[a-z-]+) = ', head, "--", "crates/*/Cargo.toml").splitlines()
    releases = sorted({line.split('"')[1] if '"' in line.split("=", 1)[1] else "?" for line in pins
                       if "version" not in line} | {line.split('version = "')[1].split('"')[0] for line in pins
                                                    if 'version = "' in line})
    print(f"   {len(pins)} dependencies on SP1's crates in crates/*/Cargo.toml at {head_id}, pinned to: {', '.join(releases)}")
    changed = [l for l in git("diff", "-U0", base, head, "--", "crates/guest/Cargo.toml", "crates/sp1/Cargo.toml",
                              "crates/verifier/Cargo.toml").splitlines()
               if l[:1] in "+-" and not l.startswith(("+++", "---")) and ("sp1-" in l or "slop-" in l)]
    print(f"   lines about them changed in the manifests that were there before M10: {len(changed)}")


if __name__ == "__main__":
    main()
