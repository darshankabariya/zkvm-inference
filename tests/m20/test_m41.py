#!/usr/bin/env python3
"""Tests of milestone M41's card's check, scripts/m41-card.sh, on the laptop: it parses; every line it matches is a line
the code prints, rendered from the code's own format strings (crates/tensor-host/src/card.rs; the phase's name from
crates/tensor/model-prove/src/prover.rs, the step's from crates/tensor-card/src/engine.rs): M38's first rental
stopped on a line that the code did not print so. Then the function `m41_card_check`, sourced into a shell with
`set -euo pipefail` as a rental's script runs it, with a stand-in for the command `tensor` that prints those lines and
writes the proofs: it goes on and prints its lines where the sessions are the code's and the proofs the same bytes,
says whether the goal was met, and stops, with its reason, where a session fails, a request's proof differs, a
session holds another setting, a request's batching or step is missing, or the session at off makes the claims'
tables. Nothing of a card is rehearsed here; the times are made up.

Run: python3 -I tests/m20/test_m41.py
"""
import os
import re
import subprocess
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..", "..")
SCRIPT = os.path.join(ROOT, "scripts", "m41-card.sh")
PIECE, N = 28, 5


def read(*parts):
    with open(os.path.join(ROOT, *parts), encoding="utf-8") as f:
        return f.read()


def rust_format(source, start):
    """The format string of the println! whose text starts with `start`, as the source writes it (the same wherever the
    source writes it more than once)."""
    m = set(re.findall(r'"(' + re.escape(start) + r'(?:[^"\\]|\\.)*)"', source))
    assert len(m) == 1, (start, m)
    return m.pop().replace('\\"', '"')


def render(fmt, named, positional):
    """A Rust format string with its named arguments from `named` (by the name before any `:`) and its `{}` and `{:..}`
    in order from `positional`."""
    it = iter(positional)

    def one(m):
        name = m.group(1).split(":", 1)[0]
        return str(named[name]) if name else str(next(it))
    out = re.sub(r"\{([^{}]*)\}", one, fmt)
    assert next(it, None) is None, ("arguments left over", fmt)
    return out


def names():
    """The phase's name and the step's, as the code writes them."""
    phases = re.search(r"(?s)pub const PHASES: \[&str; \d+\] = \[(.*?)\];", read("crates", "tensor", "model-prove", "src", "prover.rs"))
    assert phases and re.findall(r'"([^"]+)"', phases.group(1)).count("batching") == 1, "the prover names a phase batching"
    step = re.findall(r'self\.lap\("(batching: [^"]+)"', read("crates", "tensor-card", "src", "engine.rs"))
    assert step == ["batching: the claims' tables"], step
    return "batching", step[0]


def session_lines(way, out, batching, step, setting=None, missing=None):
    """The lines of `tensor card-session` that the check reads, rendered from card.rs, for a session of N requests at
    `way` whose proofs go to `out`; `setting` overrides the setting a request prints, `missing` leaves out one kind."""
    src = read("crates", "tensor-host", "src", "card.rs")
    phase_name, step_name = names()
    tt = 1024
    lines = [render(rust_format(src, "RESULT card_session_setup "),
                    {"backend": "cuda", "client_s": "0.684", "sp1_setup_s": "12.594", "setup_s": "15.266"},
                    [N, PIECE, "card", 16, "load_s=0.065 R_values_s=0.889 commit_R_s=0.752", "saved",
                     "96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777", way, "beside", "0.811"])]
    for k in range(N):
        if missing != "batching":
            lines.append(render(rust_format(src, "RESULT card_phase "), {"tt": tt, "piece": PIECE, "name": phase_name},
                                [f"{batching[k]:.3f}"]))
        if way == "all" or missing == "off-step":
            if missing != "step":
                lines.append(render(rust_format(src, "RESULT card_host "), {"tt": tt, "piece": PIECE, "name": step_name},
                                    [f"{step[k]:.3f}"]))
        lines.append(render(rust_format(src, "RESULT card_memory "), {"tt": tt, "piece": PIECE},
                            [setting or way, "", 0, 0, "witness:0,commitment:0"]))
        lines.append(render(rust_format(src, "RESULT card_session_request "),
                            {"k": k, "path": f"/root/bundle/requests/request-{k}.txt", "sp1_s": "26.506",
                             "seconds": "48.987", "sp1_from": "1797623834.081", "sp1_to": "1797623860.587"},
                            ["22.481", f"{out}/{k}.proof", f"{out}/{k}.claim", f"{out}/{k}.sp1", "1797623811.600",
                             "1797623834.081"]))
    lines.append(render(rust_format(src, "RESULT card_session "), {"backend": "cuda", "setup_s": "15.266"},
                        [N, "268.558", "beside"]))
    return lines


def stand_in(box, ways, code=0, proofs=None):
    """A stand-in for `tensor card-session WEIGHTS PIECE OUT cuda REQUEST...`: prints the lines of `ways[CARD_MEMORY]`
    and writes each request's proof (`proofs[way][k]`, the same bytes at both by default) into OUT."""
    bin_ = os.path.join(box, "bin")
    os.makedirs(bin_, exist_ok=True)
    body = ["#!/bin/bash", "set -euo pipefail", '[ "$1" = card-session ] || exit 9', 'out="$4"', 'mkdir -p "$out"',
            '[ "$CARD_TREES/$CARD_WITNESS/$CARD_SP1" = card/card/beside ] || { echo "switches $CARD_TREES $CARD_WITNESS $CARD_SP1"; exit 8; }',
            'case "$CARD_MEMORY" in']
    for way, lines in ways.items():
        body.append(f"  {way})")
        for k in range(N):
            data = (proofs or {}).get(way, ["same"] * N)[k]
            body.append(f'    printf "%s\\n" "{data} {k}" > "$out/{k}.proof"')
        body.append("    cat <<'EOF'")
        body.extend(lines)
        body.append("EOF")
        body.append(f"    exit {code if way == 'all' else 0} ;;")
    body += ["  *) exit 7 ;;", "esac"]
    path = os.path.join(bin_, "tensor")
    with open(path, "w", encoding="utf-8") as f:
        f.write("\n".join(body) + "\n")
    os.chmod(path, 0o755)
    return path


def run(box, tensor):
    """The check, sourced into a shell with `set -euo pipefail`: its exit code, its output, its file of lines."""
    out, res = os.path.join(box, "out"), os.path.join(box, "res")
    requests = [os.path.join(box, f"request-{k}.txt") for k in range(N)]
    script = (f'set -euo pipefail\nsource "{SCRIPT}"\n'
              f'm41_card_check "{tensor}" "{box}/gpt2-int.bin" {PIECE} "{out}" "{res}" {" ".join(requests)}\n'
              'echo "CARD_MEMORY=${CARD_MEMORY:-unset}"\n')
    p = subprocess.run(["bash", "-c", script], capture_output=True, text=True, timeout=60)
    path = os.path.join(res, "m41-check.txt")
    kept = ""
    if os.path.exists(path):
        with open(path, encoding="utf-8") as f:
            kept = f.read()
    return p.returncode, p.stdout + p.stderr, kept


OFF = [3.067, 3.139, 3.104, 3.107, 3.106]
ALL = [0.512, 0.498, 0.503, 0.507, 0.501]
STEP = [0.201, 0.199, 0.200, 0.202, 0.198]


class CardCheck(unittest.TestCase):
    def test_it_parses(self):
        p = subprocess.run(["bash", "-n", SCRIPT], capture_output=True, text=True)
        self.assertEqual(p.returncode, 0, p.stderr)

    def test_every_pattern_it_matches_is_a_line_the_code_prints(self):
        script = read("scripts", "m41-card.sh")
        with tempfile.TemporaryDirectory() as box:
            lines = session_lines("all", box, ALL, STEP) + session_lines("off", box, OFF, STEP)
        # Each grep of the script, its variables put in, matches lines rendered from the code.
        for pattern in re.findall(r'grep -cE "(\^RESULT [^"\\]*(?:\\.[^"\\]*)*)"', script):
            for way in ("off", "all"):
                rx = pattern.replace('\\"', '"').replace("$n", str(N)).replace("$piece", str(PIECE)).replace("$way", way)
                self.assertTrue(any(re.search(rx, l) for l in lines), (pattern, way))
        self.assertEqual(len(re.findall(r"grep -cE ", script)), 6)

    def test_it_goes_on_and_says_the_goal_where_the_sessions_are_the_codes(self):
        with tempfile.TemporaryDirectory() as box:
            out = os.path.join(box, "out")
            t = stand_in(box, {"off": session_lines("off", f"{out}/off", OFF, STEP),
                               "all": session_lines("all", f"{out}/all", ALL, STEP)})
            code, text, kept = run(box, t)
            self.assertEqual(code, 0, text)
            self.assertIn("CARD_MEMORY=unset", text, "the check leaked a switch into the caller's shell")
            self.assertRegex(kept, r"(?m)^M41CHECK way=off requests=5 batching_s=15\.523 batching_a_request_s=3\.105 "
                                   r"step_a_request_s=- session_s=268\.558 setup_s=15\.266$")
            self.assertRegex(kept, r"(?m)^M41CHECK way=all requests=5 batching_s=2\.521 batching_a_request_s=0\.504 "
                                   r"step_a_request_s=0\.200 session_s=268\.558 setup_s=15\.266$")
            self.assertRegex(kept, r"(?m)^M41CHECK proofs_same=yes requests=5$")
            self.assertRegex(kept, r"(?m)^M41CHECK goal=met all_a_request_s=0\.504 off_a_request_s=3\.105$")
            # The goal not met is said, and the check still passes: the record says which.
            t = stand_in(box, {"off": session_lines("off", f"{out}/off", ALL, STEP),
                               "all": session_lines("all", f"{out}/all", OFF, STEP)})
            code, text, kept = run(box, t)
            self.assertEqual(code, 0, text)
            self.assertRegex(kept, r"(?m)^M41CHECK goal=not_met all_a_request_s=3\.105 off_a_request_s=0\.504$")

    def test_it_stops_for_its_reason(self):
        cases = {
            "the session at all failed (exit code 1)": dict(code=1),
            "request 3's tensor proof at all is not the one at off": dict(proofs={"all": ["same"] * 3 + ["other"] + ["same"]}),
            "the session at all held another setting, or not 5 requests": dict(setting="2"),
            "the session at all did not give 5 requests' batching": dict(missing="batching"),
            "the session at all did not give 5 requests' step": dict(missing="step"),
            "the session at off made the claims' tables": dict(missing="off-step"),
        }
        for why, kw in cases.items():
            with self.subTest(why=why), tempfile.TemporaryDirectory() as box:
                out = os.path.join(box, "out")
                off_kw = {"missing": "off-step"} if kw.get("missing") == "off-step" else {}
                all_kw = {k: v for k, v in kw.items() if k in ("setting", "missing") and v != "off-step"}
                t = stand_in(box, {"off": session_lines("off", f"{out}/off", OFF, STEP, **off_kw),
                                   "all": session_lines("all", f"{out}/all", ALL, STEP, **all_kw)},
                             code=kw.get("code", 0), proofs=kw.get("proofs"))
                code, text, kept = run(box, t)
                self.assertEqual(code, 1, text)
                self.assertIn(f"M41CHECK STOPPED: {why}", kept + text)
                self.assertNotIn("proofs_same=yes", kept)

    def test_a_wrong_call_is_refused(self):
        p = subprocess.run(["bash", "-c", f'set -euo pipefail\nsource "{SCRIPT}"\nm41_card_check a b c || echo "code $?"'],
                           capture_output=True, text=True, timeout=60)
        self.assertIn("M41CHECK STOPPED: usage:", p.stdout)
        self.assertIn("code 1", p.stdout)


if __name__ == "__main__":
    unittest.main()
