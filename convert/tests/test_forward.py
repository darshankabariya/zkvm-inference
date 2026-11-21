"""The NumPy forward pass on the synthetic models: against the tracked logits, against the
plain-integer oracle, and in pieces (a position must not depend on later tokens)."""

import unittest

import numpy as np

from common import FIXTURES, SYNTH
from intgpt2 import forward, refint, weights
from intgpt2.tokens import read_token_file


def load(name):
    cfg, arrays = weights.read(f"{FIXTURES}/{name}.bin")
    return cfg, arrays, read_token_file(f"{FIXTURES}/{name}.tokens.txt")


class Forward(unittest.TestCase):
    def test_tracked_logits_and_trace(self):
        for name in SYNTH:
            cfg, arrays, seqs = load(name)
            model = forward.Model(cfg, arrays)
            logit_lines, trace_lines = [], []
            for ident, ids in seqs:
                model.reset()
                stages = []
                logits = model.extend(ids, observe=lambda n, a: stages.append((n, a.copy())))
                logit_lines += [f"{ident} {t} " + " ".join(map(str, logits[t].tolist())) for t in range(len(ids))]
                trace_lines += [f"{ident} {n} {t} " + " ".join(map(str, a[t].tolist()))
                                for n, a in stages for t in range(len(ids))]
            for ext, lines in ((".logits.txt", logit_lines), (".trace.txt", trace_lines)):
                with open(f"{FIXTURES}/{name}{ext}", encoding="ascii") as f:
                    tracked = [l.rstrip("\n") for l in f if not l.startswith("#")]
                self.assertEqual(lines, tracked, name + ext)

    def test_against_plain_integers(self):
        for name in SYNTH:
            cfg, arrays, seqs = load(name)
            model = forward.Model(cfg, arrays)
            for ident, ids in seqs:
                model.reset()
                self.assertEqual(model.extend(ids).tolist(), refint.logits(cfg, arrays, ids), f"{name} {ident}")

    def test_a_position_does_not_depend_on_later_tokens(self):
        for name in SYNTH:
            cfg, arrays, seqs = load(name)
            model = forward.Model(cfg, arrays)
            ident, ids = seqs[0]
            model.reset()
            whole = model.extend(ids)
            # the same tokens in pieces of 1, 2, 3, ... positions
            model.reset()
            parts, at, step = [], 0, 1
            while at < len(ids):
                parts.append(model.extend(ids[at:at + step]))
                at, step = at + step, step + 1
            self.assertTrue(np.array_equal(np.concatenate(parts), whole), name)
            # a prefix followed by other tokens: the prefix positions keep their logits
            other = [(t + 1) % cfg["vocab"] for t in ids]
            cut = len(ids) // 2
            model.reset()
            mixed = model.extend(ids[:cut] + other[cut:])
            self.assertTrue(np.array_equal(mixed[:cut], whole[:cut]), name)
            if name == "synth-a":
                # in the two stress models the clamps can make every position look alike
                self.assertFalse(np.array_equal(mixed[cut:], whole[cut:]), name)

    def test_greedy_equals_repeated_full_passes(self):
        cfg, arrays, seqs = load("synth-a")
        model = forward.Model(cfg, arrays)
        prompt = seqs[0][1][:5]
        reply = forward.greedy(model, prompt, 6)
        seq = list(prompt)
        for tok in reply:
            model.reset()
            self.assertEqual(int(forward.argmax_lowest(model.extend(seq)[-1])), tok)
            seq.append(tok)

    def test_rejects_bad_input(self):
        cfg, arrays, _ = load("synth-a")
        model = forward.Model(cfg, arrays)
        for bad in ([], [cfg["vocab"]], [-1], [0] * (cfg["n_ctx"] + 1)):
            model.reset()
            with self.assertRaises(ValueError):
                model.extend(bad)


if __name__ == "__main__":
    unittest.main()
