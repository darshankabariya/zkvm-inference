"""Shared by the tests: where the tracked fixtures and vectors are."""

import os

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
FIXTURES = os.path.join(ROOT, "tests", "fixtures")
VECTORS = os.path.join(ROOT, "tests", "vectors")
SYNTH = ("synth-a", "synth-b", "synth-c")


def vector_lines(name):
    """The lines of a vector file as lists of words, comments left out."""
    with open(os.path.join(VECTORS, name), encoding="ascii") as f:
        return [line.split() for line in f if line.strip() and not line.startswith("#")]


def ints(words):
    return [int(w) for w in words]
