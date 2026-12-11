#!/usr/bin/env python3
"""Tests of model/m20_card.py, the figures of a card's run for roadmap items 14 and 15, on records made up here in
the line formats of `tensor card-prove`, `card-sp1-prove` and `card-sp1-verify` (crates/tensor-host/src/card.rs), of
`tensor model-root` and `model-guest` (crates/tensor-host/src/model.rs), and of scripts/m20-gpu.sh.

The claim, R and the public values are the real ones' forms: R is M19's (its record), the claim is encoded from the
request file, and the public values are the claim, a made-up C and GPT-2 124M's nine sizes. Every time is made up,
each a different number, and the request's time, SP1's part, the multiple, the control and the GPU-hours are worked
out here by hand and compared with what the script prints. Then the record's rules, each broken in a copy and
refused, and the stop rule and the cap. The records say in their first line that they are made up; no number of
them is a measurement.

Run: python3 -I tests/stage4/test_m20_card.py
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
import m20_card as m  # noqa: E402

MADE_UP = "MADE UP for tests/stage4/test_m20_card.py: no number here is a measurement\n"
SERVING_L40S = 0.026459554036458333           # GPU-seconds a reply of GPT-2 124M, M12's third machine (measured)
SERVING_H200 = 0.013805526826822916           # the benchmark's (asserted), its run of 9 Dec 2026
SMALLEST_M12 = 1.606                          # SP1's smallest proof on M12's third machine, seconds (measured)
SMALLEST_LINE = ("RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 "
                 "prove_s={seconds} requests=1")
C_HEX = "ab" * 32                             # a made-up C
PROOF_SHA = "cd" * 32
SP1_SHA = "ef" * 32
VKEY = "0x00" + "12" * 31
SMI = {"L40S": ("NVIDIA L40S", "8.9", "46068 MiB"), "H200": ("NVIDIA H200", "9.0", "143771 MiB")}
# Made-up seconds, each different: the witness, the proof, SP1's proof, the smallest proof.
WITNESS_S, PROOF_S, SP1_S, SMALL_S = 41.25, 97.5, 63.125, 2.5


def r_hex():
    return m.m19_root()


def card_lines(word="L40S", witness=WITNESS_S, proof=PROOF_S, sp1=SP1_S, small=SMALL_S, **change):
    """What scripts/m20-gpu.sh saves of a run, made up: nvidia-smi's query, the CPUs, the control, the check, and
    the lines of the three commands; `change` replaces a field of a line: {"what.field": value}."""
    full = m.M18.request_file(m.M19.FULL_REQUEST)
    claim = m.M18.claim_bytes(r_hex(), full)
    values = len(claim) + 32 + 8 * len(m.M19.SIZES)
    name, cc, memory = SMI[word]
    lines = [
        "name, compute_cap, memory.total [MiB], driver_version",
        f"{name}, {cc}, {memory}, 580.95.05",
        'CPUS n=15 list=0,1,2,3,4,5,6,7,8,9,10,11,12,13,14 allowed=32 model="Stand-in CPU" memory_kib=263000000',
    ]
    if small is not None:
        lines.append(SMALLEST_LINE.format(seconds=f"{small:.3f}"))
    lines += [
        "CHECK exit=0 wall_s=301",
        f'RESULT card_witness T=1024 piece=28 part="the forward pass of crates/model" seconds={witness / 4:.3f}',
        f'RESULT card_witness T=1024 piece=28 part="the cells and the products\' outputs" seconds={witness / 2:.3f}',
        f'RESULT card_witness T=1024 piece=28 part="the uses of the tables\' rows" seconds={witness / 8:.3f}',
        f'RESULT card_witness T=1024 piece=28 part="the table of exceptions" seconds={witness / 8:.3f}',
        f'RESULT card_phase T=1024 piece=28 phase="commitment of the request" seconds={proof / 2:.3f}',
        f'RESULT card_phase T=1024 piece=28 phase="lookup arguments" seconds={proof / 2:.3f}',
        'RESULT card_host T=1024 piece=28 part="trees" seconds=12.000',
        f'RESULT card_prove T=1024 P=512 R=512 piece=28 table=card card="{name}" card_memory_MB=46068 '
        f'card_peak_MB=35000 threads=15 arguments=27 cut_sumchecks=1 R_values_s=0.500 witness_s={witness:.3f} '
        f'commit_R_s=3.000 proof_s={proof:.3f} request_s={witness + proof:.3f} verify_native_s=0.250 '
        f'proof_bytes=6000000 proof_sha256={PROOF_SHA} peak_rss_MB=45000.0',
        f'RESULT card_claim T=1024 piece=28 accepted=yes reply_equal_request=yes reply_tokens=512 '
        f'outputs_equal_crates_model=yes R={r_hex()} C={C_HEX} claim_bytes={len(claim)} claim_sha256={"00" * 32}',
        "RESULT card_sp1_client backend=cuda client_s=1.500",
        f"RESULT card_sp1_prove backend=cuda kind=compressed setup_s=20.000 prove_s={sp1:.3f} proof_bytes=1500000 "
        f"proof_sha256={SP1_SHA} public_values_bytes={values} public_values_equal_claim_C_sizes=yes",
        f"RESULT card_sp1_verify kind=compressed sp1_version=v6.1.0 vkey={VKEY} proof_bytes=1500000 "
        f"proof_sha256={SP1_SHA} verify_s=0.800 verdict=VERIFIED public_values_equal_claim_C_sizes=yes",
    ]
    return [changed(x, change) for x in lines]


def changed(line, change):
    if not line.startswith("RESULT "):
        return change.get("line." + line.split()[0], line)
    what = line.split()[1]
    for key, value in change.items():
        w, field = key.split(".", 1)
        if w == what and f" {field}=" in line:
            head, tail = line.split(f" {field}=", 1)
            rest = tail.split(" ", 1)[1] if " " in tail else ""
            line = f"{head} {field}={value}" + (f" {rest}" if rest else "")
    return line


def laptop_lines(**change):
    """What the laptop prints after a run, made up: R, SP1's verifier, and the guest's eight stages."""
    full = m.M18.request_file(m.M19.FULL_REQUEST)
    values = m.M18.claim_bytes(r_hex(), full) + bytes.fromhex(C_HEX) + b"".join(
        x.to_bytes(8, "little") for x in m.M19.SIZES)
    lines = [
        f"RESULT model_root R={r_hex()} sha256={full['commitment']} file_bytes=128057104 elements=134217728 "
        f"log_n=27 columns=8 values_s=0.242 commit_s=15.798",
        f"RESULT card_sp1_verify kind=compressed sp1_version=v6.1.0 vkey={VKEY} proof_bytes=1500000 "
        f"proof_sha256={SP1_SHA} verify_s=0.900 verdict=VERIFIED public_values_equal_claim_C_sizes=yes",
    ]
    gas = 0
    for i, stage in enumerate(m.M19.STAGES):
        gas += 10_000_000 + i
        last = i == len(m.M19.STAGES) - 1
        lines.append(f'RESULT model_guest T=1024 stop={i} stage="{stage}" exit=0 cycles={gas} gas={gas} '
                     f'gas_of_stage={10_000_000 + i} poseidon2=1 sha_compress=1 '
                     f'public_values_bytes={len(values) if last else 0} wall_s=0.1')
    lines.append(f"RESULT model_guest public_values_bytes={len(values)} begin_with_claim=yes "
                 f"equal_claim_C_sizes=yes public_values={values.hex()}")
    return [changed(x, change) for x in lines]


def record(card=None, laptop=None, word="L40S", machines=(("2026-12-08T10:00:00Z", "2026-12-08T11:30:00Z", "M20"),)):
    card = card_lines(word) if card is None else card
    laptop = laptop_lines() if laptop is None else laptop
    text = MADE_UP + "\n# Made up\n\n"
    for created, released, run in machines:
        text += f'MACHINE card="{SMI[word][0]}" created={created} released={released} run={run}\n'
    text += f"\n## Card 1: {SMI[word][0]}\n\n```text\n" + "\n".join(card) + "\n```\n"
    text += "\n## The laptop\n\n```text\n" + "\n".join(laptop) + "\n```\n"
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

    def test_the_constants_are_the_scripts_sources(self):
        self.assertEqual((m.GOAL, m.LINE, m.CPUS, m.CAP_GPU_HOURS), (10_000, 20_000, 15, 10))
        self.assertAlmostEqual(m.serving("L40S")[0], SERVING_L40S, places=15)
        self.assertAlmostEqual(m.serving("H200")[0], SERVING_H200, places=15)
        self.assertAlmostEqual(m.B.smallest_proof(), SMALLEST_M12, places=9)

    def test_the_l40s_figures_worked_out_by_hand(self):
        code, out = self.run_main(self.path(record()))
        self.assertEqual(code, 0)
        total = WITNESS_S + PROOF_S + SP1_S
        self.assertIn(f"the witness and the proof {WITNESS_S + PROOF_S:.3f} s, and SP1's part {SP1_S:.3f} s: "
                      f"{total:.3f} s", out)
        self.assertIn(f"{total / SERVING_L40S:,.0f} times serving (derived), within the goal of 10,000", out)
        self.assertIn(f"{SP1_S / total * 100:.1f} % of the request's time", out)
        self.assertIn(f"SP1's smallest compressed proof took {SMALL_S:.3f} s on this machine, "
                      f"{SMALL_S / SMALLEST_M12:.3f} times the {SMALLEST_M12:.3f} s of M12's third machine", out)
        gas = sum(10_000_000 + i for i in range(len(m.M19.STAGES)))
        self.assertIn(f"{gas:,d} reported", out)
        self.assertIn("one tree an argument", out)
        self.assertIn("at a piece of 2^28", out)
        self.assertIn("not met on the cards timed so far (the L40S", out)
        self.assertIn("NVIDIA L40S 1.500 (M20", out)

    def test_the_h200_has_the_benchmarks_serving_time_and_its_smallest_proof_beside_m16s_h200(self):
        code, out = self.run_main(self.path(record(word="H200")))
        self.assertEqual(code, 0)
        total = WITNESS_S + PROOF_S + SP1_S
        self.assertIn(f"{total / SERVING_H200:,.0f} times serving (derived), over the goal of 10,000", out)
        self.assertIn("the serving time is the benchmark's (asserted), of a machine this project did not run", out)
        m16 = m.M16.parse(m.M16.DEFAULT_RECORD)["H200"]["smallest"]
        self.assertIn(f"{SMALL_S:.3f} s on this machine, {SMALL_S / m16:.3f} times the {m16:.3f} s of M16's H200", out)

    def test_the_stop_rule_is_read_on_every_card_timed(self):
        slow = card_lines(proof=PROOF_S * 100)           # the L40S over 20,000 times: about 372,000
        slow_l40s = self.path(record(card=slow), "a.md")
        code, out = self.run_main(slow_l40s)
        self.assertIn("over 20,000 times serving on every card timed: met on the cards timed so far (the L40S", out)
        h200 = self.path(record(word="H200"), "b.md")   # about 19,756 times: under the line
        code, out = self.run_main(slow_l40s, h200)
        self.assertIn("not met on the cards timed so far (the L40S", out)
        slow_h200 = self.path(record(card=card_lines("H200", proof=PROOF_S * 2), word="H200"), "c.md")
        code, out = self.run_main(slow_l40s, slow_h200)
        self.assertIn(": met on the cards timed so far", out)
        with self.assertRaises(SystemExit) as e:
            self.run_main(slow_l40s, slow_l40s)
        self.assertIn("two records of the L40S", str(e.exception))

    def test_the_ledger_counts_every_machine_and_refuses_the_cap(self):
        machines = (("2026-12-08T10:00:00Z", "2026-12-08T10:45:00Z", "none"),
                    ("2026-12-08T11:00:00Z", "2026-12-08T12:30:00Z", "M20"))
        p = self.path(record(machines=machines))
        rented = m.ledger([p])
        mine = [r for r in rented if r[0].endswith("record.md")]
        self.assertEqual([round(s / 3600, 3) for _, _, s, _ in mine], [0.75, 1.5])
        code, out = self.run_main(p)
        self.assertIn("NVIDIA L40S 0.750 (none", out)
        if len({r[0] for r in rented}) > 1:
            self.assertRegex(out, r"of the cap of 10 \(.*record\.md 2\.250")
        used = sum(s for _, _, s, _ in rented) / 3600
        for extra, fits in ((10 - used - 0.25, True), (10 - used + 0.25, False)):
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(m.print_ledger(extra, paths=[p]), fits)
            self.assertIn(f"the next rental, {extra:.2f} GPU-hours expected", out.getvalue())
            self.assertIn("within the cap of 10" if fits else "OVER the cap of 10", out.getvalue())

    def test_each_rule_broken_is_refused(self):
        cases = [
            (card_lines(**{"card_prove.table": "host"}), None, "not proved with the card's table"),
            (card_lines(**{"card_prove.threads": "14"}), None, "on 14 threads, not 15"),
            (card_lines(**{"card_claim.reply_equal_request": "no"}), None, "its reply or outputs not the model's"),
            (card_lines(**{"card_claim.R": "00" * 32}), None, "its R not the file's"),
            (card_lines(**{"card_claim.claim_bytes": "7"}), None, "the length SPEC-0001's section 10 gives"),
            (card_lines(**{"card_sp1_prove.backend": "cpu"}), None, "made on the card"),
            (card_lines(**{"card_sp1_verify.verdict": "REFUSED"}), None, "on the card's machine did not accept"),
            (card_lines(**{"card_sp1_prove.public_values_bytes": "9"}), None, "of the claim's, C's and the sizes'"),
            (card_lines(**{"line.CHECK": "CHECK exit=101 wall_s=40"}), None, "the card's check did not pass"),
            (card_lines(**{"line.CPUS": 'CPUS n=8 list=0,1,2,3,4,5,6,7 allowed=8 model="x" memory_kib=1'}), None,
             "not bound to 15 CPUs"),
            (None, laptop_lines(**{"card_sp1_verify.verdict": "REFUSED"}), "on the laptop did not accept"),
            (None, laptop_lines(**{"card_sp1_verify.proof_sha256": "11" * 32}), "the laptop read another file"),
            (None, laptop_lines(**{"card_sp1_verify.vkey": "0x01"}), "not the laptop's"),
            (None, laptop_lines(**{"card_sp1_verify.sp1_version": "v6.9.0"}), "SP1 6.10.0's verifier on the laptop"),
            (None, laptop_lines(**{"model_root.R": "00" * 32}), "not the one of M19's record"),
            (None, laptop_lines(**{"model_guest.exit": "1"}), "not every stage ran with exit code 0"),
            (None, [x for x in laptop_lines() if "card_sp1_verify" not in x], "of SP1's verifier on the laptop"),
            (None, laptop_lines(**{"model_guest.public_values": "00"}), "the claim, C and the sizes"),
        ]
        for card, laptop, why in cases:
            with self.subTest(why=why):
                self.refused(record(card=card, laptop=laptop), why)
        smi = [x for x in card_lines() if not x.startswith("NVIDIA")] + ["NVIDIA L40S, 8.6, 46068 MiB, 1"]
        self.refused(record(card=smi), "compute capability 8.9")
        twice = record() + "\n## Card 2: NVIDIA L40S\n\n```text\n" + "\n".join(card_lines()) + "\n```\n"
        self.refused(twice, "two sections of a card")
        backwards = record(machines=(("2026-12-08T12:00:00Z", "2026-12-08T11:00:00Z", "M20"),))
        self.refused(backwards, "released before it was created")

    def test_without_a_record_it_prints_the_budget_and_ends_with_code_0(self):
        if any(os.path.exists(p) for p in m.RECORDS.values()):
            self.skipTest("a record of a card exists")
        code, out = self.run_main()
        self.assertEqual(code, 0)
        self.assertIn(f"the goal, 10,000 times, is {10_000 * SERVING_L40S:,.1f} s a request", out)


if __name__ == "__main__":
    unittest.main()
