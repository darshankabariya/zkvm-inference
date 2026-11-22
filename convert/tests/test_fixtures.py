"""The tracked fixtures and vectors are what the generators write now."""

import os
import tempfile
import unittest

from common import FIXTURES, VECTORS
from intgpt2 import synth, vectors


class Tracked(unittest.TestCase):
    def compare(self, tmp, tracked_dir, names):
        for name in names:
            with open(os.path.join(tmp, name), "rb") as f1, open(os.path.join(tracked_dir, name), "rb") as f2:
                self.assertEqual(f1.read(), f2.read(), name)

    def test_synthetic_models(self):
        with tempfile.TemporaryDirectory() as tmp:
            for name in synth.MODELS:
                synth.build(tmp, name)
            self.compare(tmp, FIXTURES, [n + e for n in synth.MODELS for e in synth.EXTENSIONS])

    def test_vectors(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.compare(tmp, VECTORS, list(vectors.build(tmp)))


if __name__ == "__main__":
    unittest.main()
