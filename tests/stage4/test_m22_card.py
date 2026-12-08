#!/usr/bin/env python3
"""Tests of model/m22_card.py, the figures of roadmap item 16's record, on records made up here: the record of
tests/stage4/test_m20_card.py (the exit test's lines, the laptop's), with the fields `tensor card-prove` prints since
M22 (`lay`, `profile`, `recounted`), and sections `## Time run: NAME` in the line formats of
crates/tensor-host/src/card.rs.

Every time is made up, each a different number; a profiled run's split of each phase into the card's work, the
moving and the host's work is worked out here by hand and compared with what the script prints. Then the rules of a
run of step 7, each broken in a copy and refused, and the cap of items 16 to 19. The records say in their first line
that they are made up; no number of them is a measurement.

Run: python3 -I tests/stage4/test_m22_card.py
"""
import io
import os
import sys
import tempfile
import unittest
from contextlib import redirect_stdout

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..", "..")
sys.path.insert(0, os.path.join(ROOT, "model"))
sys.path.insert(0, HERE)
import m22_card as m  # noqa: E402
import test_m20_card as base  # noqa: E402

LAY = "table=card lay=card profile=no recounted=0"
# A made-up run with the profile: phase -> (seconds, {function: (calls, seconds)}).
PHASES = {
    "commitment of the request": (20.0, {"encode": (4, 9.5), "sha_rows": (1, 2.25), "put": (3, 1.125), "free": (9, 0.5)}),
    "the trees' leaves": (11.0, {"leaves": (200, 3.0), "gather_in": (5000, 1.5), "alloc": (70, 0.25)}),
    "lookup arguments": (6.0, {"gkr_round": (6000, 4.0), "fold": (30000, 1.0)}),
    "zero-checks": (40.0, {"zero_round": (2300, 12.0), "gather_in": (7400, 3.5), "get": (8000, 0.75),
                           "alloc": (72000, 0.125)}),
    "products": (4.5, {}),
    "batching": (3.0, {"add_eq": (25000, 1.75)}),
    "opening of the request": (7.0, {"encode": (6, 2.0)}),
    "opening of R": (5.0, {"encode": (6, 1.5), "get": (26, 0.0625)}),
}
SCOPE_OF = {"commitment of the request": "commitment", "the trees' leaves": "trees' leaves",
            "lookup arguments": "lookup arguments", "zero-checks": "zero-checks", "batching": "batching",
            "opening of the request": "openings", "opening of R": "openings"}
WITNESS = (30.0, {"collect": (197, 6.0), "gather_in": (7460, 2.0), "put": (9000, 4.0), "zero": (985, 0.5)})


def main_lines(**change):
    return [x.replace("table=card", LAY) if x.startswith("RESULT card_prove") else x
            for x in base.card_lines(**change)]


def run_lines(name, witness=WITNESS, phases=None, sha=base.PROOF_SHA, **fields):
    """The lines of results/time-NAME.txt, made up."""
    phases = PHASES if phases is None else phases
    words = name.split("-")
    profile = "profile" in words
    lay = "card" if "card" in words else "host"
    out = [f'RESULT card_witness T=1024 piece=28 part="the uses of the tables\' rows" seconds={witness[0]:.3f}']
    out += [f'RESULT card_phase T=1024 piece=28 phase="{p}" seconds={s:.3f}' for p, (s, _) in phases.items()]
    out += ['RESULT card_part T=1024 piece=28 part="zero-checks: the inputs laid out by the host" seconds=9.000',
            'RESULT card_host T=1024 piece=28 part="trees" seconds=12.000']
    if profile:
        merged = {"witness": dict(witness[1])}
        for p, (_, funcs) in phases.items():
            for fn, (calls, s) in funcs.items():
                c0, s0 = merged.setdefault(SCOPE_OF[p], {}).get(fn, (0, 0.0))
                merged[SCOPE_OF[p]][fn] = (c0 + calls, s0 + s)
        for scope, funcs in merged.items():
            out += [f'RESULT card_func T=1024 piece=28 scope="{scope}" func={fn} calls={calls} seconds={s:.3f}'
                    for fn, (calls, s) in funcs.items()]
    proof = sum(s for s, _ in phases.values())
    kv = {"T": "1024", "P": "512", "R": "512", "piece": "28", "table": "card", "lay": lay,
          "profile": "yes" if profile else "no", "recounted": "0", "card": '"NVIDIA L40S"',
          "card_memory_MB": "46068", "card_peak_MB": "36000", "threads": "15", "arguments": "27",
          "cut_sumchecks": "1", "R_values_s": "0.500", "witness_s": f"{witness[0]:.3f}", "commit_R_s": "3.000",
          "proof_s": f"{proof:.3f}", "request_s": f"{witness[0] + proof:.3f}", "verify_native_s": "0.250",
          "proof_bytes": "6000000", "proof_sha256": sha, "peak_rss_MB": "45000.0"}
    kv.update(fields)
    out.append("RESULT card_prove " + " ".join(f"{k}={v}" for k, v in kv.items()))
    return out


def record(runs=None, same=None, card=None, machines=(("2026-12-08T10:00:00Z", "2026-12-08T10:45:00Z", "m22-l40s"),)):
    runs = {n: run_lines(n) for n in ("host", "host-profile", "card-profile")} if runs is None else runs
    same = {n: "yes" for n in runs} if same is None else same
    text = base.record(card=main_lines() if card is None else card, machines=machines)
    text = text.replace(base.MADE_UP, "MADE UP for tests/stage4/test_m22_card.py: no number here is a measurement\n")
    for name, lines in runs.items():
        text += f"\n## Time run: {name}\n\n```text\n" + "\n".join(lines) + "\n```\n"
    text += "\n## The runs' proofs\n\n```text\n" + "\n".join(
        f"TIMES run={n} same_bytes_as_full={v}" for n, v in same.items()) + "\n```\n"
    return text


class Figures(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()

    def tearDown(self):
        self.tmp.cleanup()

    def path(self, text, name="record.md"):
        p = os.path.join(self.tmp.name, name)
        with open(p, "w", encoding="utf-8") as f:
            f.write(text)
        return p

    def run_main(self, *args):
        out = io.StringIO()
        with redirect_stdout(out):
            code = m.main(list(args))
        return code, out.getvalue()

    def refused(self, text, why):
        with self.assertRaises(SystemExit) as e:
            self.run_main(self.path(text))
        self.assertIn(why, str(e.exception))

    def test_a_profiled_runs_split_worked_out_by_hand(self):
        code, out = self.run_main(self.path(record()))
        self.assertEqual(code, 0)
        # The zero-checks: 40 s; the card's work 12 + 3.5, moving 0.75 + 0.125, the host's the rest.
        self.assertIn("| zero-checks | 40.000 | 15.500 | 0.875 | 23.625 | zero_round 12.00 s (2,300); ", out)
        # The witness: 30 s; the card's work 6 + 2, moving 4 + 0.5.
        self.assertIn("| witness | 30.000 | 8.000 | 4.500 | 17.500 | collect 6.00 s (197); ", out)
        # The two openings are one scope: 12 s, encode 3.5, get 0.0625.
        self.assertIn("| openings | 12.000 | 3.500 | 0.062 | 8.438 | encode 3.50 s (12); ", out)
        self.assertIn("| products | 4.500 | 0.000 | 0.000 | 4.500 | no call of the table |", out)
        # In all: the witness 30 and the proof 96.5.
        work = 8 + (9.5 + 2.25) + (3 + 1.5) + 5 + 15.5 + 1.75 + 3.5
        moving = 4.5 + (1.125 + 0.5) + 0.25 + 0.875 + 0.0625
        host = 126.5 - work - moving
        self.assertIn(f"in all 126.500 s: the card's work {work:.3f} s ({work / 126.5 * 100:.1f} %), moving "
                      f"{moving:.3f} s ({moving / 126.5 * 100:.1f} %), the host's work {host:.3f} s", out)
        self.assertIn("the run host-profile 126.500 s, the run card-profile 126.500 s, 1.000 of it", out)
        # The exit test: 41.25 + 97.5 + 63.125 s over serving.
        total = base.WITNESS_S + base.PROOF_S + base.SP1_S
        self.assertIn(f"{total:.3f} s over {base.SERVING_L40S:.6f} GPU-seconds of serving", out)
        self.assertIn(f"{total / base.SERVING_L40S:,.0f} times serving (derived)", out)
        self.assertIn("NVIDIA L40S 0.750 (m22-l40s", out)

    def test_two_ways_on_one_machine_are_set_side_by_side(self):
        slower = dict(PHASES)
        slower["zero-checks"] = (140.0, PHASES["zero-checks"][1])
        runs = {"host": run_lines("host", phases=slower), "card": run_lines("card")}
        code, out = self.run_main(self.path(record(runs=runs)))
        self.assertEqual(code, 0)
        self.assertIn(f"the run host 226.500 s, the run card 126.500 s, {126.5 / 226.5:.3f} of it", out)
        request = base.WITNESS_S + base.PROOF_S
        self.assertIn(f"the run host 226.500 s, the exit test {request:.3f} s, {request / 226.5:.3f} of it", out)
        self.assertIn(f"the host's way would be {(226.5 + base.SP1_S) / base.SERVING_L40S:,.0f} times serving", out)

    def test_each_rule_of_a_run_broken_is_refused(self):
        ok = {n: run_lines(n) for n in ("host", "host-profile", "card-profile")}
        cases = [
            ({**ok, "host": run_lines("host", sha="11" * 32)}, None, "not the exit test's byte for byte"),
            (ok, {"host": "yes", "host-profile": "no", "card-profile": "yes"}, "not the exit test's byte for byte"),
            (ok, {"host": "yes", "host-profile": "yes"}, "name other runs than the sections"),
            ({**ok, "host": run_lines("host", lay="card")}, None, "another table, layout or profile"),
            ({**ok, "host": run_lines("host", table="host")}, None, "another table, layout or profile"),
            ({**ok, "host": run_lines("host", threads="14")}, None, "its threads is not the exit test's"),
            ({**ok, "host": run_lines("host", proof_s="50.000")}, None, "do not add up to the proof's time"),
            ({**ok, "host": [x for x in run_lines("host-profile") if "card_prove" not in x] +
              [x for x in run_lines("host") if "card_prove" in x]}, None, "there without the profile"),
            ({**ok, "card-profile": [x.replace('scope="batching"', 'scope="elsewhere"')
                                     for x in run_lines("card-profile")]}, None, "not one of the profile's"),
            ({**ok, "fast": run_lines("host")}, {**{n: "yes" for n in ok}, "fast": "yes"}, "not made of the words"),
        ]
        for runs, same, why in cases:
            with self.subTest(why=why):
                self.refused(record(runs=runs, same=same), why)
        self.refused(record(card=main_lines(**{"card_prove.threads": "14"})), "on 14 threads, not 15")
        self.refused(base.record(card=[x.replace("table=card", LAY) if x.startswith("RESULT card_prove") else x
                                       for x in base.card_lines("H200")], word="H200"), "not on the H200")

    def test_the_cap_of_items_16_to_19(self):
        hours = sum(s for _, _, s, _ in m.ledger()) / 3600
        for extra, fits in ((m.CAP_GPU_HOURS - hours - 0.25, True), (m.CAP_GPU_HOURS - hours + 0.25, False)):
            if extra < 0:
                continue
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(m.print_ledger(extra), fits)
            self.assertIn("within the cap of 4" if fits else "OVER the cap of 4", out.getvalue())

    def test_the_plans_arithmetic_is_the_projection_with_sp1s_step_as_measured(self):
        plan = m.plan_of_8_dec()
        for word, (tensor, sp1, serving, multiple) in plan.items():
            path = m.M20.RECORDS[word]
            f = m.M20.check(m.M20.parse(path), path)
            self.assertEqual(sp1, float(f["sp1"]["prove_s"]))
            self.assertAlmostEqual(multiple, (tensor + sp1) / serving)
            self.assertLess(tensor, float(f["prove"]["request_s"]))


if __name__ == "__main__":
    unittest.main()
