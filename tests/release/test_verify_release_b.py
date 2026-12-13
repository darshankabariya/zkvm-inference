"""Tests of scripts/verify-release-b.sh and tests/release/change.py, without the proof, which is not tracked.

    python3 -I tests/release/test_verify_release_b.py

- release/v0.2.0/SHA256SUMS names one file, with the SHA-256 that the record of milestone M34 gives its proof;
- a file that is not the release's stops the script before anything is verified; a missing file is asked for and
  held to its SHA-256; a release without the file stops the script; a second argument is refused;
- with a made-up proof file of the right layout, a made-up list of SHA-256 (RELEASE_SUMS) and a stand-in for the
  verifier (B_VERIFY): the script ends with its ten cases passed when each answer is the expected one (GPT-2 124M's
  description named in each but the one that names Gemma 3 270M's), and fails when the stand-in accepts everything;
- tests/release/change.py writes its seven copies, and refuses a file whose public values do not end with the
  SHA-256 of GPT-2 124M's description.

That the script verifies the real proof was run on 13 Dec 2026, on M34's proof (research/log.md; until then on M27's,
9 Dec 2026). Everything that stands in for a proof or a verifier here was written by hand for these tests; nothing in
this file is output of a real run.
"""

import hashlib
import os
import stat
import subprocess
import sys
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SCRIPT = os.path.join(ROOT, "scripts", "verify-release-b.sh")
CHANGE = os.path.join(ROOT, "tests", "release", "change.py")
SUMS = os.path.join(ROOT, "release", "v0.2.0", "SHA256SUMS")
REQUEST = os.path.join(ROOT, "tests", "requests", "gpt2-512x512.txt")
DESCRIPTION = os.path.join(ROOT, "descriptions", "gpt2-124m.txt")
NAME = "gpt2-124m-512x512-build-b.proof"


def recorded(record, what, name):
    """The value of `name=` in the lines of research/runs/RECORD that start with `RESULT what `: one value, however
    many times the record copies the line."""
    with open(os.path.join(ROOT, "research", "runs", record), encoding="utf-8") as f:
        lines = [x for x in f.read().splitlines() if x.startswith(f"RESULT {what} ")]
    values = {next(field.split("=", 1)[1] for field in line.split() if field.startswith(name + "=")) for line in lines}
    assert len(values) == 1, (record, what, values)
    return values.pop()


R = recorded("M27-h200.md", "model_root", "R")
with open(DESCRIPTION, "rb") as _f:
    DIGEST = hashlib.sha256(_f.read()).digest()


def made_up_proof():
    """Bytes laid out as SP1's SDK writes a proof file, around build B's public values for the tracked request: no
    proof inside."""
    with open(REQUEST, encoding="ascii") as f:
        lines = dict(x.split(" ", 1) for x in f.read().splitlines() if x and not x.startswith("#"))
    prompt = [int(x) for x in lines["prompt"].split()]
    reply = [int(x) for x in lines["reply"].split()]
    u32 = lambda v: v.to_bytes(4, "little")
    claim = u32(3) + u32(2) + bytes.fromhex(R) + u32(len(lines["semantics"])) + lines["semantics"].encode()
    claim += u32(1) + u32(len(prompt)) + b"".join(map(u32, prompt)) + u32(len(reply)) + b"".join(map(u32, reply))
    values = claim + bytes([0x73]) * 32 + DIGEST
    version = b"v6.1.0"
    return bytes(range(256)) * 8 + len(values).to_bytes(8, "little") + values + len(version).to_bytes(8, "little") \
        + version + b"\x00"


STAND_IN = """#!/usr/bin/env python3
import os, sys
args = dict(zip(sys.argv[1::2], sys.argv[2::2]))
def answer(line, code):
    print("made up: the stand-in for the verifier")
    print(line)
    sys.exit(code)
if os.environ.get("STAND_IN_ACCEPTS"):
    answer("VERIFIED", 0)
if args["--root"] != "%s":
    answer("REFUSED claim-root: made up", 1)
if not args.get("--description", "").endswith("descriptions/gpt2-124m.txt"):
    answer("REFUSED description: made up", 1)
for name, word in [("semantics.txt", "claim-semantics"), ("prompt.txt", "claim-prompt"), ("reply.txt", "claim-reply")]:
    if args["--request"].endswith(name):
        answer("REFUSED " + word + ": made up", 1)
for name, word in [("description.proof", "public-values"), ("flipped.proof", "proof"), ("half.proof", "file"), ("short.proof", "file")]:
    if args["--proof"].endswith(name):
        answer("REFUSED " + word + ": made up", 1)
answer("VERIFIED", 0)
""" % R


def run(args, env=None):
    return subprocess.run(args, capture_output=True, text=True, check=False, env=env, timeout=600)


class Script(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.folder = os.path.join(self.tmp.name, "proofs")
        self.served = os.path.join(self.tmp.name, "served")
        os.makedirs(self.folder)
        os.makedirs(self.served)

    def start(self, *args, **env):
        # A folder of this machine stands in for the release page: nothing here uses the network.
        return run([SCRIPT, *args], env=dict(os.environ, RELEASE_URL="file://" + self.served, **env))

    def stand_in(self):
        path = os.path.join(self.tmp.name, "verify")
        with open(path, "w", encoding="ascii") as f:
            f.write(STAND_IN)
        os.chmod(path, os.stat(path).st_mode | stat.S_IXUSR)
        proof = made_up_proof()
        with open(os.path.join(self.folder, NAME), "wb") as f:
            f.write(proof)
        sums = os.path.join(self.tmp.name, "SHA256SUMS")
        with open(sums, "w", encoding="ascii") as f:
            f.write(f"{hashlib.sha256(proof).hexdigest()}  {NAME}\n")
        return {"B_VERIFY": path, "RELEASE_SUMS": sums}

    def test_the_sums_name_m34s_proof(self):
        with open(SUMS, encoding="ascii") as f:
            sums = [line.split() for line in f.read().splitlines()]
        self.assertEqual(sums, [[recorded("M34-h200.md", "card_sp1_prove", "proof_sha256"), NAME]])

    def test_a_file_that_is_not_the_release_s_is_not_verified(self):
        with open(os.path.join(self.folder, NAME), "w", encoding="ascii") as f:
            f.write("made up: not a proof\n")
        out = self.start(self.folder)
        self.assertEqual(out.returncode, 1, out.stdout + out.stderr)
        self.assertIn("MISMATCH: ", out.stderr)
        self.assertNotIn("VERIFIED", out.stdout)
        self.assertNotIn("downloading", out.stdout)

    def test_a_missing_file_is_asked_for_and_held_to_its_sum(self):
        with open(os.path.join(self.served, NAME), "w", encoding="ascii") as f:
            f.write("made up: not a proof\n")
        out = self.start(self.folder)
        self.assertEqual(out.returncode, 1, out.stdout + out.stderr)
        self.assertIn(f"downloading {NAME} from the release v0.2.0", out.stdout)
        self.assertIn("MISMATCH: ", out.stderr)
        self.assertNotIn("VERIFIED", out.stdout)

    def test_a_release_without_the_file_stops_the_script(self):
        out = self.start(self.folder)
        self.assertEqual(out.returncode, 1, out.stdout + out.stderr)
        self.assertNotIn("VERIFIED", out.stdout)
        self.assertEqual(os.listdir(self.folder), [])

    def test_arguments(self):
        out = self.start(self.folder, "more")
        self.assertEqual(out.returncode, 2, out.stdout + out.stderr)

    def test_the_ten_cases_pass_when_each_answer_is_the_expected_one(self):
        out = self.start(self.folder, **self.stand_in())
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        self.assertIn("VERIFIER cases=10 faults=0", out.stdout)
        self.assertEqual(out.stdout.count(" pass: "), 10)
        self.assertTrue(out.stdout.rstrip().endswith("BUILD B'S PROOF VERIFIED, 9 CHANGED CASES REFUSED"), out.stdout)
        # Every case names a description: GPT-2 124M's, but the one that must be refused for Gemma 3 270M's.
        cases = [line for line in out.stdout.splitlines() if line.startswith("$ ") and " --proof " in line]
        self.assertEqual(len(cases), 11)
        self.assertEqual(sum(" --description descriptions/gemma-3-270m.txt" in c for c in cases), 1)
        self.assertEqual(sum(" --description descriptions/gpt2-124m.txt" in c for c in cases), 10)
        # The caller's R is the record's; the copy with another R differs from it in the first digit only.
        self.assertIn(f"--root {R}", out.stdout)
        self.assertIn(f"--root {'0' if R[0] != '0' else '1'}{R[1:]}", out.stdout)

    def test_a_verifier_that_accepts_everything_fails_the_script(self):
        out = self.start(self.folder, STAND_IN_ACCEPTS="1", **self.stand_in())
        self.assertEqual(out.returncode, 1, out.stdout + out.stderr)
        self.assertIn("faults=9", out.stdout)
        self.assertIn("MISMATCH: a case did not end as expected", out.stdout)
        self.assertNotIn("BUILD B'S PROOF VERIFIED", out.stdout)


class Change(unittest.TestCase):
    def test_the_copies(self):
        with tempfile.TemporaryDirectory() as tmp:
            proof = os.path.join(tmp, NAME)
            honest = made_up_proof()
            with open(proof, "wb") as f:
                f.write(honest)
            out = run([sys.executable, "-I", CHANGE, proof, REQUEST, DESCRIPTION, os.path.join(tmp, "changed")])
            self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
            names = sorted(os.listdir(os.path.join(tmp, "changed")))
            self.assertEqual(names, sorted(["semantics.txt", "prompt.txt", "reply.txt", "description.proof",
                                            "flipped.proof", "half.proof", "short.proof"]))
            with open(os.path.join(tmp, "changed", "description.proof"), "rb") as f:
                other = f.read()
            changed = [i for i in range(len(honest)) if honest[i] != other[i]]
            self.assertEqual(len(changed), 1)
            self.assertEqual((honest[changed[0]], other[changed[0]]), (DIGEST[0], DIGEST[0] ^ 1))
            self.assertEqual(changed[0], len(honest) - 1 - 6 - 8 - 32)
            # A file whose public values end with another description's SHA-256 is refused.
            with open(proof, "wb") as f:
                f.write(other)
            out = run([sys.executable, "-I", CHANGE, proof, REQUEST, DESCRIPTION, os.path.join(tmp, "again")])
            self.assertNotEqual(out.returncode, 0)
            self.assertIn("do not end with the SHA-256 of", out.stderr)
            # A file that is not laid out as a proof file is refused.
            with open(proof, "wb") as f:
                f.write(b"made up: not a proof\n")
            out = run([sys.executable, "-I", CHANGE, proof, REQUEST, DESCRIPTION, os.path.join(tmp, "again")])
            self.assertNotEqual(out.returncode, 0)


if __name__ == "__main__":
    unittest.main(verbosity=2)
