"""The Python oracle of the check of the matrix products (intgpt2/checkref.py, SPEC-0002): its
tracked vectors are what the generator writes now, and on the synthetic models it accepts the honest
hints of every request and rejects changed ones."""

import os
import tempfile
import unittest

import numpy as np

from common import FIXTURES, ROOT, SYNTH
from intgpt2 import checkref as C
from intgpt2 import checkvec, forward, weights


class Tracked(unittest.TestCase):
    def test_vectors_and_hint_digests(self):
        tests_dir = os.path.join(ROOT, "tests")
        with tempfile.TemporaryDirectory() as tmp:
            for rel in checkvec.build(tests_dir, tmp):
                with open(os.path.join(tmp, rel), "rb") as f1, open(os.path.join(tests_dir, rel), "rb") as f2:
                    self.assertEqual(f1.read(), f2.read(), rel)


class Field(unittest.TestCase):
    def test_a_challenge_is_a_field_element_made_of_61_bits_of_a_hash(self):
        seed = bytes(range(32))
        for e in range(40):
            for copy in (0, 1):
                v = C.challenge(seed, 2, 3, 1, copy, e)
                self.assertTrue(0 <= v < C.P)
        # Four entries come from one hash, and the two copies differ.
        self.assertNotEqual(C.challenge(seed, 2, 3, 1, 0, 0), C.challenge(seed, 2, 3, 1, 1, 0))
        self.assertNotEqual(C.challenge(seed, 2, 3, 1, 0, 0), C.challenge(seed, 2, 3, 1, 0, 4))


class Requests(unittest.TestCase):
    def setUp(self):
        self.models = {}
        for name in SYNTH:
            path = os.path.join(FIXTURES, name + ".bin")
            cfg, arrays = weights.read(path)
            self.models[name] = (forward.Model(cfg, arrays), bytes.fromhex(weights.commitment(path)),
                                 checkvec.requests(FIXTURES, name))
        self.semantics = weights.SEMANTICS_ID.encode()

    def plain_logits(self, model, prompt, reply):
        model.reset()
        logits = model.extend(prompt + reply)
        return logits[len(prompt) - 1:len(prompt) + len(reply) - 1]

    def test_honest_hints_are_accepted_and_give_the_plain_logits(self):
        for name, (model, commitment, requests) in self.models.items():
            for ident, prompt, reply in requests:
                hints, logits = C.witness(model, prompt, reply)
                self.assertEqual(len(hints), C.hint_len(model.cfg, len(prompt), len(reply)), f"{name} {ident}")
                want = self.plain_logits(model, prompt, reply)
                self.assertTrue(np.array_equal(logits, want), f"{name} {ident}")
                got = C.check(model, commitment, self.semantics, prompt, reply, hints)
                self.assertTrue(np.array_equal(got, want), f"{name} {ident}")

    def test_one_changed_hint_is_rejected(self):
        for name, (model, commitment, requests) in self.models.items():
            ident, prompt, reply = requests[0]
            hints, _ = C.witness(model, prompt, reply)
            # The digest of changed hints is not recorded (this oracle does not compute Poseidon2), so
            # the check runs with the challenges of the honest request: the digest of the honest hints.
            honest = C.hints_digest(hints)
            # The first and the last hint, and a spread of the others: every kind of product is hit.
            for at in sorted({0, len(hints) - 1} | set(range(3, len(hints), max(1, len(hints) // 23)))):
                for delta in (1, -1):
                    changed = list(hints)
                    changed[at] += delta
                    with self.assertRaises(KeyError):
                        C.hints_digest(changed)
                    with self.assertRaises(C.Rejected, msg=f"{name} {ident} hint {at} {delta:+d}"):
                        C.check(model, commitment, self.semantics, prompt, reply, changed, digest=honest)

    def test_hints_of_another_length_or_another_request_are_rejected(self):
        model, commitment, requests = self.models["synth-a"]
        ident, prompt, reply = requests[0]
        hints, _ = C.witness(model, prompt, reply)
        for other in (hints[:-1], hints + [0], []):
            with self.assertRaises(C.Rejected):
                C.check(model, commitment, self.semantics, prompt, reply, other)
        # The same hints under another commitment: other challenges, but honest hints still pass,
        # because the check does not depend on which challenges are drawn.
        C.check(model, bytes(32), self.semantics, prompt, reply, hints)

    def test_a_batch_is_accepted_and_gives_each_request_its_plain_logits(self):
        # Milestone M12: several requests in one run. The hints of the batch are those of the
        # requests one after the other. Their digest is in no tracked file, so the check runs with
        # a stand-in: other challenges than the guest derives, which honest hints pass all the same.
        stand_in = bytes(range(32))
        for name, (model, commitment, requests) in self.models.items():
            pairs = [(prompt, reply) for _, prompt, reply in requests]
            hints, lens = [], []
            for prompt, reply in pairs:
                h, _ = C.witness(model, prompt, reply)
                hints += h
                lens.append(len(h))
            got = C.check_batch(model, commitment, self.semantics, pairs, hints, digest=stand_in)
            self.assertEqual(len(got), len(pairs), name)
            for (prompt, reply), logits in zip(pairs, got):
                self.assertTrue(np.array_equal(logits, self.plain_logits(model, prompt, reply)), name)
            # A batch of one is the request alone, with its recorded digest and its seed.
            prompt, reply = pairs[0]
            one = C.check_batch(model, commitment, self.semantics, [pairs[0]], hints[:lens[0]])
            self.assertTrue(np.array_equal(one[0], got[0]), name)
            self.assertEqual(C.seed_batch(commitment, self.semantics, [pairs[0]], stand_in),
                             C.seed(commitment, self.semantics, prompt, reply, stand_in), name)
            self.assertNotEqual(C.seed_batch(commitment, self.semantics, pairs, stand_in),
                                C.seed_batch(commitment, self.semantics, pairs[::-1], stand_in), name)
            # The first and the last hint of every request, changed: refused, in that request.
            start = 0
            for n, length in enumerate(lens):
                for at in (start, start + length - 1):
                    changed = list(hints)
                    changed[at] += 1
                    with self.assertRaises(C.Rejected, msg=f"{name} hint {at}") as caught:
                        C.check_batch(model, commitment, self.semantics, pairs, changed, digest=stand_in)
                    self.assertTrue(str(caught.exception).startswith(f"request {n}, "), f"{name}: {caught.exception}")
                start += length
            # Another number of hints, no request, and the requests in another order with these hints.
            for other in (hints[:-1], hints + [0], hints[:lens[0]]):
                with self.assertRaises(C.Rejected):
                    C.check_batch(model, commitment, self.semantics, pairs, other, digest=stand_in)
            with self.assertRaises(C.Rejected):
                C.check_batch(model, commitment, self.semantics, [], [], digest=stand_in)
            if pairs[0] != pairs[2] and lens[0] == lens[2]:
                swapped = [pairs[2], pairs[1], pairs[0]] + pairs[3:]
                with self.assertRaises(C.Rejected):
                    C.check_batch(model, commitment, self.semantics, swapped, hints, digest=stand_in)


if __name__ == "__main__":
    unittest.main()
