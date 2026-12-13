#!/usr/bin/env python3
"""Tests of model/m32_plan.py: on the record of milestone M32 (research/runs/M32-h200.md), the census is held to what
was measured, every model fits the card and the host, and the GPU-hours are the sum of their steps; on copies of the
record changed in a temporary file, each change refused: a census at 16 + 16 tokens that is not tensor card-prove's
count, a census of GPT-2 124M at 512 + 512 tokens that is not the H200's pool, a part of a model missing; and a model
made too large for the card is reported as not fitting. With --again, the run again with M33's program is M32's run,
part for part, without M27's build and its try in float32, with the try made again by the assumptions alone; a record
without the line where M27's build began, or with its parts out of order, is refused. With --gpt2, GPT-2 124M's run
alone is the machine's part and GPT-2 124M's of the run again, and its stop at the card's check is M32's run to the end
of that check, then M32's release; a record without the end of that check is refused. With --m34, M34's run as the
maintainer chose it is M32's parts for GPT-2 124M without the inputs' upload, with the card's check of this commit's
build (its line CHECK, less its tests' time in the record's log) followed by GPT-2's tests as long as the check of
M27's build took for them on the same machine, and the serving in 32-bit floats by the assumptions alone; a record
whose checks have no results of their tests, or whose check of M27's build ran other tests than GPT-2's, is refused.
The changed copies say in their first line that they are made up; no number of them is a measurement.

Run: python3 -I tests/stage4/test_m32_plan.py
"""
import io
import os
import re
import sys
import tempfile
import unittest
from contextlib import redirect_stdout

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..", "..")
sys.path.insert(0, os.path.join(ROOT, "model"))
import m32_plan as s  # noqa: E402

MADE_UP = "MADE UP for tests/stage4/test_m32_plan.py from the record of M32: no number here is a measurement\n"


def text():
    with open(s.RECORD, encoding="utf-8") as f:
        return f.read()


def part(t, title):
    """(start, end) of the part `### title` of the census's section."""
    i = t.index(s.SECTION)
    j = t.index(f"### {title}\n", i)
    k = t.find("\n### ", j + 1)
    end = t.find("\n## ", j + 1)
    stops = [x for x in (k, end) if x != -1]
    return j, min(stops) if stops else len(t)


def in_part(t, title, pattern, new):
    """The record with the first match of `pattern` in the part of `title` replaced by `new`."""
    a, b = part(t, title)
    m = re.compile(pattern).search(t, a, b)
    assert m is not None, (title, pattern)
    return t[:m.start()] + new + t[m.end():]


class Record(unittest.TestCase):
    def run_main(self, path):
        out = io.StringIO()
        with redirect_stdout(out):
            code = s.main(["m32_plan.py", path])
        return code, out.getvalue()

    def changed(self, t):
        f = tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8")
        f.write(MADE_UP + t)
        f.close()
        self.addCleanup(os.unlink, f.name)
        return f.name

    def test_the_record_fits_and_its_hours_are_the_sum_of_their_steps(self):
        code, out = self.run_main(s.RECORD)
        self.assertEqual(code, 0, out)
        self.assertIn("EVERY MODEL FITS", out)
        c, base = s.census(s.RECORD), s.m27()
        steps, stop = s.gpu_hours(c, base, s.roots(), s.serving_ratio())
        total = sum(x[2] for x in steps)
        self.assertIn(f"TOTAL {total / 3600:.2f} GPU-hours", out)
        self.assertLess(stop, total)
        self.assertEqual({x[0] for x in steps}, {"machine", "gpt2", "gpt2-m27", "gemma3", "llama3"})

    def test_the_census_of_gpt2_is_the_h200s_pool(self):
        c, base = s.census(s.RECORD), s.m27()
        peak = int(s.at(c, "gpt2", 1024)["peak"]["bytes"])
        self.assertLessEqual(abs(peak / s.MB - int(base["prove"]["card_peak_MB"])), 1)

    def test_the_census_at_16_tokens_is_card_proves_count(self):
        c = s.census(s.RECORD)
        for key, _ in s.MODELS:
            self.assertLessEqual(abs(int(s.at(c, key, 32)["peak"]["bytes"]) / s.MB - c[key]["bufs"][32]), 1, key)

    def test_a_census_at_16_tokens_not_card_proves_count_is_refused(self):
        t = in_part(text(), "Gemma 3 270M", r"bufs_peak_MB=\d+", "bufs_peak_MB=7000")
        with self.assertRaises(SystemExit) as e, redirect_stdout(io.StringIO()):
            s.checks(s.census(self.changed(t)), s.m27())
        self.assertIn("is not card-prove's count", str(e.exception))

    def test_a_census_of_gpt2_not_the_h200s_pool_is_refused(self):
        t = text()
        a, b = part(t, "GPT-2 124M")
        m = re.compile(r"(RESULT memory_peak T=1024 piece=28 bytes=)(\d+)").search(t, a, b)
        t = t[:m.start(2)] + str(int(m.group(2)) + 50_000_000) + t[m.end(2):]
        with self.assertRaises(SystemExit) as e, redirect_stdout(io.StringIO()):
            s.checks(s.census(self.changed(t)), s.m27())
        self.assertIn("is not the H200's card_peak_MB", str(e.exception))

    def test_a_model_too_large_for_the_card_does_not_fit(self):
        t = text()
        a, b = part(t, "Llama 3.2 1B")
        m = re.compile(r"(RESULT memory_peak T=1024 piece=28 bytes=)(\d+)").search(t, a, b)
        t = t[:m.start(2)] + str(160_000_000_000) + t[m.end(2):]
        code, out = self.run_main(self.changed(t))
        self.assertEqual(code, 1)
        self.assertIn("A MODEL DOES NOT FIT", out)

    def test_a_missing_part_leaves_no_gpu_hours(self):
        t = text()
        a, b = part(t, "Llama 3.2 1B")
        code, out = self.run_main(self.changed(t[:a] + t[b:]))
        self.assertEqual(code, 0)
        self.assertIn("The GPU-hours need the census of the three models", out)
        self.assertNotIn("TOTAL", out)

    def test_gemmas_serving_ratio_is_m12s(self):
        r = s.serving_ratio()
        self.assertAlmostEqual(r, (80.046 + 344.649) / (55.681 + 216.757), places=6)


class Again(unittest.TestCase):
    def changed(self, t):
        f = tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8")
        f.write(MADE_UP + t)
        f.close()
        self.addCleanup(os.unlink, f.name)
        return f.name

    def test_the_run_again_is_m32s_run_without_m27s_build(self):
        steps, dropped = s.again(s.RECORD)
        self.assertEqual({k for k, _, _, _ in steps}, {"machine", "gpt2", "gemma3", "llama3"})
        marks, (created, released) = s.m32_marks(s.RECORD)
        assumed = sum(sec for _, _, sec, why in steps if "ASSUMED" in why)
        measured = sum(sec for _, _, sec, why in steps if "ASSUMED" not in why)
        self.assertAlmostEqual(measured + sum(sec for _, sec in dropped), (released - created).total_seconds())
        bf16 = (marks["gemma3"] - marks["gpt2-bfloat16"]).total_seconds()
        setup = (marks["gpt2-float32"] - marks["setup"]).total_seconds()
        a = s.AGAIN_ASSUMED
        self.assertAlmostEqual(assumed, setup * a["float32_setup"] + bf16 * a["float32_factor"])
        out = io.StringIO()
        with redirect_stdout(out):
            self.assertEqual(s.main(["m32_plan.py", "--again"]), 0)
        total = sum(sec for _, _, sec, _ in steps)
        self.assertIn(f"TOTAL {total / 3600:.2f} GPU-hours", out.getvalue())

    def test_gpt2_alone_is_the_machines_and_gpt2s_parts_of_the_run_again(self):
        steps, stop = s.gpt2_alone(s.RECORD)
        again, _ = s.again(s.RECORD)
        self.assertEqual(steps, [x for x in again if x[0] in ("machine", "gpt2")])
        marks, (created, released) = s.m32_marks(s.RECORD)
        self.assertLess(marks["gpt2"], marks["gpt2-check"])
        self.assertLess(marks["gpt2-check"], marks["gpt2-m27"])
        self.assertAlmostEqual(stop, (marks["gpt2-check"] - created).total_seconds()
                               + (released - marks["end"]).total_seconds())
        total = sum(sec for _, _, sec, _ in steps)
        self.assertLess(stop, total)
        out = io.StringIO()
        with redirect_stdout(out):
            self.assertEqual(s.main(["m32_plan.py", "--gpt2"]), 0)
        self.assertIn(f"TOTAL {total / 3600:.2f} GPU-hours", out.getvalue())
        self.assertIn(f"A STOP at GPT-2 124M's card check: {stop / 3600:.2f} GPU-hours", out.getvalue())
        self.assertNotIn("gemma3", out.getvalue())
        self.assertNotIn("llama3", out.getvalue())

    def test_a_record_without_the_end_of_gpt2s_check_is_refused(self):
        t = text().replace(" the full request at a piece of 2^28", " the full request, elsewhere")
        with self.assertRaises(SystemExit) as e:
            s.gpt2_alone(self.changed(t))
        self.assertIn("no line of gpt2-check", str(e.exception))

    def log_check(self, t, n):
        """(start, end) of the log's copy of the record's n-th card check (0: this commit's build, 1: M27's), up to its
        line CHECK: the second of the two places where its title stands."""
        stamps = []
        for m in re.finditer(r"^== (\S+) the card's check: its passes against the CPU prover.*$", t, re.M):
            if m.group(1) not in stamps:
                stamps.append(m.group(1))
        first = t.index(f"== {stamps[n]} the card's check")
        log = t.index(f"== {stamps[n]} the card's check", first + 1)
        return log, t.index("\nCHECK ", log)

    def test_m34_is_m32s_parts_for_gpt2_with_the_check_of_gpt2s_tests(self):
        marks, (created, released) = s.m32_marks(s.RECORD)
        (wall, tests, ran), (_, gpt2_tests, gpt2_ran) = s.m34_check(s.RECORD)
        # this commit's build: the first line CHECK, and its test binaries' times from the log's copy
        t = text()
        self.assertEqual(wall, float(re.search(r"^CHECK exit=0 wall_s=(\d+)", t, re.M).group(1)))
        for n, (want, names) in enumerate(((tests, ran), (gpt2_tests, gpt2_ran))):
            a, b = self.log_check(t, n)
            self.assertAlmostEqual(want, sum(float(x) for x in re.findall(r"finished in ([\d.]+)s$", t[a:b], re.M)))
            self.assertEqual(sorted(names), sorted(re.findall(r"^test (\S+) \.\.\. ok$", t[a:b], re.M)))
        self.assertEqual(sorted(gpt2_ran), sorted(s.M34_GPT2_TESTS))
        self.assertTrue(set(s.M34_GPT2_TESTS) < set(ran), ran)            # GPT-2's tests among the others
        self.assertLess(gpt2_tests, tests)
        steps, stop, options = s.m34(s.RECORD)
        self.assertEqual({k for k, _, _, _ in steps}, {"machine", "gpt2"})
        sec = {name: x for _, name, x, _ in steps}
        a, aa = s.M34_ASSUMED, s.AGAIN_ASSUMED
        self.assertAlmostEqual(sec["made and checked, the bundle's upload"],
                               (marks["gpt2"] - created).total_seconds() - a["inputs_upload_s"])
        self.assertAlmostEqual(sec["the card's check on GPT-2's tests alone"], wall - tests + gpt2_tests)
        self.assertAlmostEqual(sec["the full request, SP1's compressed proof, SP1's verifier"],
                               (marks["gpt2-root"] - marks["gpt2-check"]).total_seconds())
        bf16 = (marks["gemma3"] - marks["gpt2-bfloat16"]).total_seconds()
        self.assertAlmostEqual(sec["served in float32 the benchmark's way"], bf16 * aa["float32_factor"])
        self.assertNotIn("served in bfloat16", sec)
        total = sum(sec.values())
        self.assertAlmostEqual(stop, sec["made and checked, the bundle's upload"]
                               + (marks["gpt2-checking"] - marks["gpt2"]).total_seconds()
                               + sec["the card's check on GPT-2's tests alone"]
                               + (released - marks["end"]).total_seconds())
        self.assertLess(stop, total)
        # what the options would add: bfloat16's serving, the other tests of the check, R and 16 + 16 tokens
        self.assertEqual([o for o, _ in options], ["--serve bfloat16,float32", "--check all", "--extra"])
        self.assertAlmostEqual(dict(options)["--check all"], tests - gpt2_tests)
        gpt2_alone, _ = s.gpt2_alone(s.RECORD)
        self.assertLess(total, sum(x for _, _, x, _ in gpt2_alone))
        out = io.StringIO()
        with redirect_stdout(out):
            self.assertEqual(s.main(["m32_plan.py", "--m34"]), 0)
        self.assertIn(f"TOTAL {total / 3600:.2f} GPU-hours", out.getvalue())
        self.assertIn(f"A STOP at GPT-2 124M's card check: {stop / 3600:.2f} GPU-hours", out.getvalue())
        self.assertIn("each option of scripts/m34-gpu.sh would add: --serve bfloat16,float32 ", out.getvalue())
        self.assertNotIn("gemma3", out.getvalue())
        self.assertNotIn("llama3", out.getvalue())

    def test_a_record_whose_checks_have_no_results_of_their_tests_is_refused(self):
        t = re.sub(r"^test result: .*\n", "", text(), flags=re.M)
        with self.assertRaises(SystemExit) as e:
            s.m34(self.changed(t))
        self.assertIn("no card check of M32's run that passed with its tests' results after gpt2", str(e.exception))

    def test_a_check_of_m27s_build_that_ran_other_tests_is_refused(self):
        t = text()
        a, b = self.log_check(t, 1)
        other = "test the_tables_passes_give_the_cpus_proof_on_the_synthetic_gemma3_models ... ok\n"
        t = t[:b + 1] + other + t[b + 1:]
        with self.assertRaises(SystemExit) as e:
            s.m34(self.changed(t))
        self.assertIn("the check of M27's build did not run GPT-2's tests alone", str(e.exception))

    def test_a_record_without_m27s_build_is_refused(self):
        t = text().replace(" GPT-2 124M, M27's build", " GPT-2 124M, another build")
        with self.assertRaises(SystemExit) as e:
            s.again(self.changed(t))
        self.assertIn("no line of gpt2-m27", str(e.exception))

    def test_parts_out_of_order_are_refused(self):
        t = text()
        m = re.search(r"^== (\S+) the end$", t, re.M)
        self.assertIsNotNone(m)
        t = t[:m.start(1)] + "2026-12-12T07:20:00Z" + t[m.end(1):]
        with self.assertRaises(SystemExit) as e:
            s.again(self.changed(t))
        self.assertIn("not in their order", str(e.exception))


if __name__ == "__main__":
    unittest.main()
