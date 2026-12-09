#!/usr/bin/env python3
"""Tests of model/m26_card.py, the figures of roadmap item 20's record, on records made up here with the builders of
tests/stage4/test_m20_card.py and test_m22_card.py: an exit test whose trees took 16 states of the permutation a
call, built for the machine's own CPU, with the times of the parts of the witness's cells; a run `single` on the
same machine; and, in place of M23's exit test, another made-up record with the same parts.

Every time is made up; the trees' two times, the table of the two exit tests part by part and what is left to the
CPUs are worked out here by hand and compared with what the script prints. Then the record's rules, each broken in a
copy and refused. The records say in their first line that they are made up; no number of them is a measurement.

Run: python3 -I tests/stage4/test_m26_card.py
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
import m26_card as m  # noqa: E402
import test_m20_card as base  # noqa: E402
import test_m22_card as t22  # noqa: E402
import test_m25_h200 as t25  # noqa: E402

NATIVE = "-C target-cpu=native"
CELLS = (("the embedding", 0.5), ("block 0", 9.0), ("block 1", 7.0), ("the head", 11.0))
# The run `single` on the made-up machine: the exit test's witness, and two phases of 70 s and 48.75 s.
SINGLE_PHASES = {"commitment of the request": (70.0, {}), "lookup arguments": (48.75, {})}


def exit_lines(word="L40S", states=16, flags=NATIVE, build=True, **change):
    lines = [x.replace("table=card", t22.LAY) if x.startswith("RESULT card_prove") else x
             for x in base.card_lines(word, **change)]
    lines.append(f"RESULT card_trees T=1024 piece=28 states_a_call={states}")
    lines += [f'RESULT card_witness_part T=1024 piece=28 part="{p}" seconds={s:.3f}' for p, s in CELLS]
    if build:
        lines.append(f'BUILD sm_89 build_s=100 tensor_sha256={"ab" * 32} rustflags="{flags}"')
    return lines


def single_run(word="L40S", trees=30.0, states=0):
    lines = t22.run_lines("single", witness=(base.WITNESS_S, {}), phases=SINGLE_PHASES, lay="card",
                          card=f'"{base.SMI[word][0]}"')
    lines = [x.replace('part="trees" seconds=12.000', f'part="trees" seconds={trees:.3f}') for x in lines]
    return lines + [f"RESULT card_trees T=1024 piece=28 states_a_call={states}"]


def record(runs=None, card=None, word="L40S", serving=None):
    runs = {"single": single_run(word)} if runs is None else runs
    text = base.record(card=exit_lines(word) if card is None else card, word=word,
                       machines=(("2026-12-09T01:00:00Z", "2026-12-09T01:45:00Z", "m26-" + word.lower()),))
    if serving is not None:
        text += "\n## The serving run on the same machine\n\n```text\n" + "\n".join(serving) + "\n```\n"
    text = text.replace(base.MADE_UP, "MADE UP for tests/stage4/test_m26_card.py: no number here is a measurement\n")
    for name, lines in runs.items():
        text += f"\n## Time run: {name}\n\n```text\n" + "\n".join(lines) + "\n```\n"
    text += "\n## The runs' proofs\n\n```text\n" + "\n".join(
        f"TIMES run={n} same_bytes_as_full=yes" for n in runs) + "\n```\n"
    return text


class Figures(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        # In place of M23's exit test: a made-up one of 80 s of witness and 120 s of proof, with the same parts.
        self.before, self.ledger = m.BEFORE, m.LEDGER
        made = {w: self.path(base.record(card=[x.replace("table=card", t22.LAY) if x.startswith("RESULT card_prove")
                                               else x for x in base.card_lines(w, witness=80.0, proof=120.0)],
                                         word=w), f"before-{w}.md") for w in ("L40S", "H200")}
        m.BEFORE = {"L40S": (made["L40S"], "M23"), "H200": (made["H200"], "M25")}
        m.LEDGER = [os.path.join(self.tmp.name, "record.md"), os.path.join(self.tmp.name, "other.md")]

    def tearDown(self):
        m.BEFORE, m.LEDGER = self.before, self.ledger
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

    def test_the_trees_and_the_two_exit_tests_worked_out_by_hand(self):
        code, out = self.run_main(self.path(record()))
        self.assertEqual(code, 0)
        total = base.WITNESS_S + base.PROOF_S + base.SP1_S
        self.assertIn(f"in all {total:.3f} s (measured), over {base.SERVING_L40S:.6f} GPU-seconds", out)
        self.assertIn(f"{total / base.SERVING_L40S:,.0f} times serving (derived), within the goal of 10,000", out)
        self.assertIn("== M26's exit test, roadmap item 20 (", out)
        self.assertIn("a call of the trees' permutation took 16 states", out)
        # The run single: 41.25 s of witness and 118.75 s of proof, 160 s; the exit test 138.75 s; trees 30 s and 12 s.
        self.assertIn("a state at a time (the run single) 30.000 s of a request of 160.000 s; 16 states a call (the "
                      "exit test) 12.000 s of 138.750 s: 0.400 of the trees' time, and 21.250 s less for the request, "
                      "of which the trees are 18.000 s", out)
        # The exit test's parts are test_m20_card's: the witness 41.25 s in 1/4, 1/2, 1/8, 1/8; the proof 97.5 s in halves.
        self.assertIn("| witness: the forward pass of crates/model | 20.000 s | 10.312 s | 0.516 |", out)
        self.assertIn("| witness: the cells and the products' outputs | 40.000 s | 20.625 s | 0.516 |", out)
        self.assertIn("| proof: lookup arguments | 60.000 s | 48.750 s | 0.812 |", out)
        self.assertIn("| the witness | 80.000 s | 41.250 s | 0.516 |", out)
        self.assertIn("| the proof | 120.000 s | 97.500 s | 0.812 |", out)
        self.assertIn(f"| the witness and the proof | 200.000 s | 138.750 s | {138.75 / 200:.3f} |", out)
        self.assertIn("the longest the head 11.000 s, the shortest the embedding 0.500 s; their sum 27.500 s "
                      "(derived) on 15 CPUs. The whole took 20.625 s: 9.625 s more than its longest part", out)
        # The sum is of the times as the lines give them, to three places: 12 + 10.312 + 20.625.
        left = 12.0 + 10.312 + 20.625
        self.assertIn("the Merkle trees 12.000 s; witness: the forward pass of crates/model 10.312 s; witness: the "
                      f"cells and the products' outputs 20.625 s; in all {left:.3f} s of the request's 138.750 s", out)
        self.assertIn("| SP1's compressed proof | 63.125 s | 63.125 s | 1.000 |", out)
        self.assertIn(f"| in all | 263.125 s | {total:.3f} s | {total / 263.125:.3f} |", out)
        self.assertIn("SP1's smallest compressed proof took 2.500 s here and 2.500 s there, 1.000 times", out)
        self.assertIn("not met on this L40S", out)
        # One machine of 45 minutes in this record, none in the other: 0.750 GPU-hours of the ceiling of 3.
        self.assertIn("NVIDIA L40S 0.750 (m26-l40s, ", out)
        self.assertIn(": 0.750 of the ceiling of 3, within it", out)

    def test_on_an_h200_m25s_exit_test_stands_beside_it_and_the_serving_run_gives_the_measured_multiple(self):
        code, out = self.run_main(self.path(record(word="H200")))
        self.assertEqual(code, 0)
        self.assertIn("M25's exit test, on another machine with an H200", out)
        self.assertIn("| Part | M25 | M26 | M26 over M25 |", out)
        self.assertIn("16 states a call (the exit test) 12.000 s", out)
        self.assertIn("no serving run in this record", out)
        self.assertIn("over the benchmark's serving time, asserted)", out)
        code, out = self.run_main(self.path(record(word="H200", serving=t25.serving_lines())))
        self.assertEqual(code, 0)
        # test_m25_h200's serving run: the faster level's three runs of 80, 82 and 84 s for 8,192 replies.
        b = 82.0 / 8192
        total = base.WITNESS_S + base.PROOF_S + base.SP1_S
        self.assertIn(f"a reply of 512 tokens took {b:.6f} GPU-seconds at max_num_seqs 1024", out)
        self.assertIn(f"{total:.3f} s over {b:.6f} GPU-seconds: {total / b:,.0f} times serving (derived)", out)
        self.assertIn(f"; {total / b:,.0f} times over the serving time measured on this machine)", out)

    def test_each_rule_broken_is_refused(self):
        self.refused(record(runs={}), "no run single")
        self.refused(record(card=exit_lines(flags="-C opt-level=3")), "the build's flags are not")
        self.refused(record(card=exit_lines(build=False)), "0 lines `BUILD`")
        self.refused(record(card=exit_lines(states=0)), "were not made with the permutation applied to states together")
        self.refused(record(runs={"single": single_run(states=16)}), "or the run single's were")
        self.refused(record(runs={"single": single_run()[:-1]}), "the run single: 0 lines `RESULT card_trees`")
        self.refused(record(card=[x.replace("lay=card", "lay=host") for x in exit_lines()]),
                     "did not read the lookups' inputs on the card")

    def test_without_a_record_it_says_so(self):
        code, out = self.run_main(os.path.join(self.tmp.name, "none.md"))
        self.assertEqual(code, 0)
        self.assertIn("no record yet", out)


if __name__ == "__main__":
    unittest.main()
