#!/usr/bin/env python3
"""Tests of milestone M40's step for a rented card, on the laptop: scripts/m40-session.sh and scripts/m40-peaks.py
parse; the step, sourced as a rented run's script sources it, is rehearsed with stand-ins for the command `tensor`,
taskset, /usr/bin/time and the clock, to its last line. The stand-in `tensor` prints lines rendered from the format
strings of crates/tensor-host/src/card.rs, in the order the session prints them in each order, so that every line the
step matches is a line the code prints (milestone M38's first rental stopped on a line the code did not print). The
step must stop, each for its reason, on a tensor proof, a claim or public values that differ between the orders, on a
session that does not say its order, on a session at after that does not give the card back or that makes an SP1 proof
before its last tensor proof, and on an SP1 proof not verified; and scripts/m40-peaks.py must give the peaks of each
order and phase, and the memory before SP1's server, of made-up samples. The made-up figures are no measurement.

Run: python3 -I tests/m20/test_m40.py
"""
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
STEP, PEAKS = (os.path.join(ROOT, "scripts", n) for n in ("m40-session.sh", "m40-peaks.py"))
CARD = os.path.join(ROOT, "crates", "tensor-host", "src", "card.rs")
BASE = {"beside": 1_900_000_000, "after": 1_900_001_000}   # the made-up clock of each session, seconds
CLOCK = [BASE["beside"] - 10, BASE["beside"] + 500, BASE["after"] - 10, BASE["after"] + 500]  # the step's four readings
TENSOR_MIB, SP1_MIB, CONTEXT_MIB = 30_000, 26_000, 600   # made up


def read(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


def formats():
    """{kind: [format string]} of every `println!("RESULT kind ...")` of card.rs, its escapes undone."""
    out = {}
    for m in re.finditer(r'println!\(\s*"((?:[^"\\]|\\.)*)"', read(CARD), flags=re.S):
        s = m.group(1).replace('\\"', '"')
        if s.startswith("RESULT "):
            out.setdefault(s.split()[1], []).append(s)
    return out


PLACE = re.compile(r"\{\{|\}\}|\{([^{}]*)\}")


def render(fmt, values, bare="load_s=1.000 R_values_s=1.000 commit_R_s=1.000"):
    """The line that `fmt` prints with each placeholder `KEY={...}` given values[KEY] (1, 1.000 or x if not given) and
    a placeholder of no key given `bare`."""
    out, pos = [], 0
    for m in PLACE.finditer(fmt):
        out.append(fmt[pos:m.start()])
        tok = m.group(0)
        if tok in ("{{", "}}"):
            out.append(tok[0])
        else:
            spec = m.group(1).partition(":")[2]
            key = re.search(r'(\w+)="?$', "".join(out))
            if key:
                v = values.get(key.group(1))
                out.append(str(v) if v is not None else "1.000" if spec == ".3" else "1" if spec == ".0" else "x")
            else:
                out.append(bare)
        pos = m.end()
    out.append(fmt[pos:])
    return "".join(out)


def one(fmts, kind, need=""):
    got = [f for f in fmts[kind] if need in f]
    assert len(got) == 1, (kind, need, got)
    return got[0]


def session(order, outdir, change=None):
    """The lines of a made-up session of five requests at `order`, rendered from card.rs, and its files:
    ({name: bytes}, [lines]). `change` makes it another: a dict of what to change (see the tests)."""
    change = change or {}
    fmts = formats()
    b = BASE[order]
    files, req, tensor, sp1 = {}, [], [], []
    for k in range(5):
        proof = f"proof {k}".encode() + (b" other" if change.get("proof") == k and order == "after" else b"")
        claim = f"claim {k}".encode()
        files.update({f"{k}.proof": proof, f"{k}.claim": claim, f"{k}.sp1": f"sp1 {k} {order}".encode()})
        values = f"{k:064x}" if not (change.get("values") == k and order == "after") else f"{k + 1:064x}"
        if order == "beside":
            t = (b + 10 + 60 * k, b + 40 + 60 * k, b + 41 + 60 * k, b + 69 + 60 * k)
        else:
            t = (b + 10 + 30 * k, b + 38 + 30 * k, b + 170 + 30 * k, b + 198 + 30 * k)
        common = {"T": 1024, "piece": 28, "made_by": "table", "refused": "no", "setting": "all", "backend": "cuda"}
        tensor.append([render(one(fmts, "card_witness_by"), common), render(one(fmts, "card_memory"), common),
                       render(one(fmts, "card_prove"), {**common, "card": "stand-in"})])
        sp1.append(render(one(fmts, "card_sp1_prove"), {"backend": "cuda", "public_values_equal_claim_C_description": "yes",
                                                        "public_values_sha256": values}))
        req.append(render(one(fmts, "card_session_request"), {
            "index": k, "request": f"request-{k}.txt", "proof": f"{outdir}/{k}.proof", "claim": f"{outdir}/{k}.claim",
            "sp1_proof": f"{outdir}/{k}.sp1", "tensor_from_unix": f"{t[0]:.3f}", "tensor_to_unix": f"{t[1]:.3f}",
            "sp1_from_unix": f"{t[2]:.3f}", "sp1_to_unix": f"{t[3]:.3f}"}))
    said = change.get("said", order) if order == "after" else order
    given = change.get("given", "yes") if order == "after" else "no"
    at = b + 1 if order == "beside" else b + 160
    before = render(one(fmts, "card_session_before_sp1"), {"sp1": said, "table": "card", "given_back": given,
                                                            "unix": f"{at:.3f}"})
    head = [before, render(one(fmts, "card_sp1_client", "{backend}"), {"backend": "cuda"}),
            render(one(fmts, "card_session_setup"), {"backend": "cuda", "requests": 5, "piece": 28, "table": "card",
                                                     "sp1": said, "card_memory": "all", "R_from": "saved"})]
    lines = []
    if order == "after" and not change.get("interleaved"):
        for k in range(5):
            lines += tensor[k]
        lines += head
        for k in range(5):
            lines += [sp1[k], req[k]]
    else:
        lines += head
        for k in range(5):
            lines += tensor[k] + [sp1[k], req[k]]
    lines.append(render(one(fmts, "card_session", "{backend}"), {"backend": "cuda", "requests": 5, "sp1": said}))
    return files, lines


def verify_line(ok=True):
    return render(one(formats(), "card_sp1_verify"), {"kind": "compressed", "verdict": "VERIFIED" if ok else "REFUSED",
                                                      "public_values_equal_claim_C_description": "yes"})


FAKE = r'''
import json, os, sys
plan = json.load(open(os.environ["M40_FAKE_PLAN"], encoding="utf-8"))
args = sys.argv[1:]
if args[0] == "card-session":
    order = os.environ.get("CARD_SP1", "beside")
    s = plan[order]
    os.makedirs(args[3], exist_ok=True)
    for name, body in s["files"].items():
        open(os.path.join(args[3], name), "w", encoding="utf-8").write(body)
    print("\n".join(s["lines"]))
elif args[0] == "card-sp1-verify":
    order = "after" if "/after/" in args[2] else "beside"
    print(plan["verify"][order])
    sys.exit(0 if " verdict=VERIFIED " in plan["verify"][order] else 1)
else:
    sys.exit("the stand-in does not know " + args[0])
'''


def samples(path):
    """Made-up samples, one a second, of the two made-up sessions: the tensor process holds the engine's memory from its
    first tensor proof (beside, to the end; after, to the moment it gives the card back), SP1's server from a few
    seconds after the session's line before it."""
    rows = ["# UNIX,USE_%,MEMORY_MIB,PID,PROCESS,MIB;... (made up for tests/m20/test_m40.py)"]
    for t in range(CLOCK[0] - 5, CLOCK[3] + 5):
        procs = []
        for order in ("beside", "after"):
            b = BASE[order]
            if not b <= t <= b + 320:
                continue
            if order == "beside":
                tensor = TENSOR_MIB if t >= b + 10 else CONTEXT_MIB
                server = SP1_MIB if t >= b + 5 else 0
            else:
                tensor = TENSOR_MIB if b + 10 <= t < b + 160 else CONTEXT_MIB
                server = SP1_MIB if t >= b + 165 else 0
            procs.append(f"11,/root/zkvm-inference/crates/tensor-host/target/release/tensor,{tensor}")
            if server:
                procs.append(f"12,/root/.sp1/bin/sp1-gpu-server,{server}")
        used = sum(int(p.rsplit(",", 1)[1]) for p in procs)
        rows.append(f"{t}.000,50,{used}," + ";".join(procs))
    rows.append(f"{CLOCK[3]}.500,[N/A],x,")   # an unreadable line, counted and left out
    with open(path, "w", encoding="utf-8") as f:
        f.write("\n".join(rows) + "\n")


def stand_in(folder, name, body):
    path = os.path.join(folder, name)
    with open(path, "w", encoding="utf-8") as f:
        f.write("#!/bin/bash\n" + body)
    os.chmod(path, 0o755)


def rehearse(change=None, verified=True):
    """Runs `m40_sessions` in a made-up repository with the stand-ins; (exit code, output, the folder of results)."""
    top = tempfile.mkdtemp(prefix="m40-")
    repo, res, bundle, fake = (os.path.join(top, n) for n in ("repo", "results", "bundle", "fake"))
    for d in (os.path.join(repo, "scripts"), os.path.join(repo, "out"), res, os.path.join(bundle, "requests"), fake):
        os.makedirs(d)
    shutil.copy(PEAKS, os.path.join(repo, "scripts", "m40-peaks.py"))
    for k in range(5):
        open(os.path.join(bundle, "requests", f"request-{k}.txt"), "w").close()
    plan = {"verify": {"beside": verify_line(), "after": verify_line(verified)}}
    for order in ("beside", "after"):
        files, lines = session(order, f"out/m40/{order}", change)
        plan[order] = {"files": {n: b.decode() for n, b in files.items()}, "lines": lines}
    with open(os.path.join(fake, "plan.json"), "w", encoding="utf-8") as f:
        json.dump(plan, f)
    with open(os.path.join(fake, "tensor.py"), "w", encoding="utf-8") as f:
        f.write(FAKE)
    stand_in(fake, "tensor", f'exec "{sys.executable}" -I "{fake}/tensor.py" "$@"\n')
    stand_in(fake, "taskset", 'shift 2\nexec "$@"\n')
    stand_in(fake, "time", '[ "$1" = -v ] && shift\nexec "$@"\n')
    clock = " ".join(str(c) for c in CLOCK)
    stand_in(fake, "date", f'n="$(cat "{fake}/clock" 2> /dev/null || echo 0)"\necho $((n + 1)) > "{fake}/clock"\n'
                           f'c=({clock})\necho "${{c[$n]}}.000000000"\n')
    samples(os.path.join(res, "samples.csv"))
    call = f'''set -euo pipefail
export PATH="{fake}:$PATH" M40_FAKE_PLAN="{fake}/plan.json" M40_TIME="{fake}/time"
cd "{repo}"
TENSOR="{fake}/tensor" RES="{res}" LIST=0 PIECE=28 BUNDLE="{bundle}" SAMPLES="{res}/samples.csv"
stop() {{ echo "STOPPED: $*"; exit 1; }}
pack() {{ :; }}
sha() {{ shasum -a 256 "$1" | cut -d' ' -f1; }}
source "{STEP}"
m40_sessions
'''
    out = subprocess.run(["bash", "-c", call], capture_output=True, text=True, timeout=120)
    return out.returncode, out.stdout + out.stderr, res, top


class Step(unittest.TestCase):
    def tearDown(self):
        for top in getattr(self, "tops", []):
            shutil.rmtree(top, ignore_errors=True)

    def run_step(self, change=None, verified=True):
        code, out, res, top = rehearse(change, verified)
        self.tops = getattr(self, "tops", []) + [top]
        return code, out, res

    def test_they_parse(self):
        for cmd in (["bash", "-n", STEP], [sys.executable, "-I", "-c", "import ast, sys; ast.parse(open(sys.argv[1]).read())", PEAKS]):
            out = subprocess.run(cmd, capture_output=True, text=True)
            self.assertEqual(out.returncode, 0, out.stderr)

    def test_the_lines_it_renders_are_the_codes(self):
        # Each kind the step and the peaks read has one format in card.rs, and its rendering keeps every field.
        fmts = formats()
        for kind in ("card_session_setup", "card_session_before_sp1", "card_session_request", "card_sp1_prove",
                     "card_witness_by", "card_memory", "card_prove", "card_sp1_verify"):
            self.assertEqual(len(fmts[kind]), 1, kind)
            line = render(fmts[kind][0], {})
            self.assertNotRegex(line, r"[{}]", kind)
            self.assertNotRegex(line, r"\s\S*=(\s|$)", f"{kind}: a field with no value")
        self.assertIn("sp1={}", one(fmts, "card_session_setup"))
        self.assertIn("public_values_sha256={}", one(fmts, "card_sp1_prove"))

    def test_the_step_passes_on_the_lines_the_code_prints(self):
        code, out, res = self.run_step()
        self.assertEqual(code, 0, out)
        self.assertIn("M40 SESSIONS DONE", out)
        proofs = read(os.path.join(res, "m40-proofs.txt")).splitlines()
        self.assertEqual(len(proofs), 5)
        for k, line in enumerate(proofs):
            self.assertTrue(line.startswith(f"PROOF request={k} "), line)
            self.assertIn(" proof_same=yes claim_same=yes public_values_same=yes ", line)
            self.assertTrue(line.endswith(" sp1_same=no"), line)   # the stand-in's SP1 files differ: reported only
        sessions = read(os.path.join(res, "m40-sessions.txt"))
        self.assertEqual(len(re.findall(r"^SESSION way=(beside|after) .* exit=0$", sessions, re.M)), 2)

    def test_the_peaks_of_each_order(self):
        code, out, res = self.run_step()
        self.assertEqual(code, 0, out)
        peaks = read(os.path.join(res, "m40-peaks.txt"))
        got = {(m.group(1), m.group(2)): (int(m.group(3)), int(m.group(4)), int(m.group(5)))
               for m in re.finditer(r"^PEAK session=(\w+) part=(\w+) rows=\d+ card_max_mib=(\d+) tensor_max_mib=(\d+) "
                                    r"sp1_server_max_mib=(\d+) others_max_mib=0$", peaks, re.M)}
        both = TENSOR_MIB + SP1_MIB
        self.assertEqual(got, {
            ("beside", "session"): (both, TENSOR_MIB, SP1_MIB), ("beside", "tensor"): (both, TENSOR_MIB, SP1_MIB),
            ("beside", "sp1"): (both, TENSOR_MIB, SP1_MIB),
            ("after", "session"): (TENSOR_MIB, TENSOR_MIB, SP1_MIB), ("after", "tensor"): (TENSOR_MIB, TENSOR_MIB, 0),
            ("after", "sp1"): (CONTEXT_MIB + SP1_MIB, CONTEXT_MIB, SP1_MIB)})
        self.assertRegex(peaks, r"(?m)^SAMPLES rows=\d+ unreadable=1$")
        before = {m.group(1): m.group(0) for m in re.finditer(r"^BEFORE session=(\w+) .*$", peaks, re.M)}
        self.assertRegex(before["after"], rf" given_back=yes .* rows=5 card_max_mib={CONTEXT_MIB} tensor_max_mib={CONTEXT_MIB} sp1_server_max_mib=0$")
        self.assertRegex(before["beside"], rf" given_back=no .* rows=4 card_max_mib={CONTEXT_MIB} tensor_max_mib={CONTEXT_MIB} sp1_server_max_mib=0$")

    def stopped(self, why, change=None, verified=True):
        code, out, _ = self.run_step(change, verified)
        self.assertEqual(code, 1, out)
        self.assertIn(f"STOPPED: {why}", out)
        self.assertNotIn("M40 SESSIONS DONE", out)

    def test_a_tensor_proof_that_differs(self):
        self.stopped("request 2: the two orders did not give the same tensor proof, claim and SP1 public values", {"proof": 2})

    def test_public_values_that_differ(self):
        self.stopped("request 1: the two orders did not give the same tensor proof, claim and SP1 public values", {"values": 1})

    def test_a_session_that_does_not_say_its_order(self):
        self.stopped("the session after did not say its order", {"said": "beside"})

    def test_a_session_at_after_that_keeps_the_card(self):
        self.stopped("the session after did not give the card back", {"given": "no"})

    def test_an_sp1_proof_before_the_last_tensor_proof(self):
        self.stopped("the session after made an SP1 proof before its last tensor proof", {"interleaved": True})

    def test_an_sp1_proof_not_verified(self):
        self.stopped("request 0's SP1 proof of the session after was not verified", verified=False)


class Peaks(unittest.TestCase):
    def test_a_session_with_no_sample_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            p = os.path.join(d, "samples.csv")
            with open(p, "w", encoding="utf-8") as f:
                f.write("# none\n")
            files = []
            for order in ("beside", "after"):
                _, lines = session(order, f"out/m40/{order}")
                files.append(os.path.join(d, f"{order}.txt"))
                with open(files[-1], "w", encoding="utf-8") as f:
                    f.write("\n".join(lines) + "\n")
            s = os.path.join(d, "sessions.txt")
            with open(s, "w", encoding="utf-8") as f:
                for order, (a, b) in (("beside", CLOCK[:2]), ("after", CLOCK[2:])):
                    f.write(f"SESSION way={order} from_unix={a}.000\nSESSION way={order} to_unix={b}.000 exit=0\n")
            out = subprocess.run([sys.executable, "-I", PEAKS, p, s, *files], capture_output=True, text=True)
            self.assertEqual(out.returncode, 1)
            self.assertIn("m40-peaks: the session beside: no sample inside its whole time", out.stderr)


if __name__ == "__main__":
    unittest.main()
