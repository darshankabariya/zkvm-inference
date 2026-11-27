"""The check of the matrix products (specs/SPEC-0002-checked-matmul.md) a second time, in Python.

A test oracle for crates/check, as refint.py is one for the forward pass. Field arithmetic, the
seed, the challenges and every sum of a check are plain Python integers and hashlib, and share no
code with the Rust crate. Section numbers in the comments are those of SPEC-0002.

It has three uses:
- `reduce`, `seed`, `challenge`: what tests/vectors/check.txt is written from (checkvec.py);
- `witness`: the hints of a request, made with the NumPy forward pass of forward.py, in the order of
  section 8. Its SHA-256 must be the one of the hints the Rust command `intgpt2 witness` writes;
- `check`: mode checked as a whole, for small models. The NumPy forward pass runs with every matrix
  product taken from the hints and checked here, as the guest does it.

The digest of the hints (section 6) is SP1's Poseidon2 since milestone M7 (plan/DECISIONS.md, D-011).
This oracle does not compute it: that would mean copying the constants of SP1's permutation into
this repository. It reads the digest from tests/vectors/digests.txt, which crates/sp1 writes with
SP1's own permutation and holds to the guest's precompile (`hints_digest`). So it can derive the
seed only for hints whose digest is recorded there: the hints of the requests of the synthetic
models. Everything after the digest is computed here, as before.

Since milestone M10 the oracle also serves the integer Gemma 3 (SPEC-0004): its NumPy forward pass
(gemma3/forward.py) asks for the same seven kinds of product in the same order, with other sizes, so
`witness` and `check` take a model of either architecture. What differs is the number of hints
(`hint_len`), which is written here from each specification.

Nothing here is a security claim, and nothing here runs inside a zkVM.
"""

import hashlib
import os
import struct
import sys

import numpy as np

from . import forward as F

P = (1 << 61) - 1                 # the field (section 3)
TAG = b"intgpt2-check-v3"         # first bytes of the message that gives the seed (section 6); v3 since M12
DIGESTS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "tests", "vectors", "digests.txt")
ATTN, SCORES, MIX, PROJ, FC, MLP_PROJ, HEAD = 1, 2, 3, 4, 5, 6, 7   # the kinds of product, SPEC-0003 section 7


def reduce(x):
    """The field element of an integer."""
    return x % P


def hints_bytes(hints):
    """Hints as bytes: each value a little-endian int32, in order (section 8)."""
    return np.asarray(hints, dtype="<i4").tobytes()


def hints_sha256(hints):
    """SHA-256 of the hints as bytes: a name for them, which tests/vectors/digests.txt is keyed by.
    Not the digest of section 6."""
    return hashlib.sha256(hints_bytes(hints)).digest()


_RECORDED = {}


def recorded_digests(path=DIGESTS):
    """{SHA-256 of the values: their digest} from the lines 'digest NAME values N sha256 S poseidon2 D'
    of tests/vectors/digests.txt."""
    if path not in _RECORDED:
        table = {}
        with open(path, encoding="ascii") as f:
            for line in f:
                w = line.split()
                if w and w[0] == "digest":
                    assert w[2] == "values" and w[4] == "sha256" and w[6] == "poseidon2", line
                    table[bytes.fromhex(w[5])] = bytes.fromhex(w[7])
        _RECORDED[path] = table
    return _RECORDED[path]


def hints_digest(hints, path=DIGESTS):
    """The digest of the hints (section 6), as crates/sp1 recorded it in tests/vectors/digests.txt.
    Raises KeyError for hints whose digest is not recorded there: this oracle does not compute
    Poseidon2."""
    key = hints_sha256(hints)
    table = recorded_digests(path)
    if key not in table:
        raise KeyError(f"no digest is recorded for the hints with SHA-256 {key.hex()} in {path}; "
                       "crates/sp1 writes it (intgpt2-sp1 digests)")
    return table[key]


def u32(v):
    return struct.pack("<I", v)


def seed_batch(commitment, semantics, requests, digest):
    """Section 6: SHA-256 of the tag, the model commitment, the semantics identifier, the number of
    requests, the prompt and the reply of each request in order, and the digest of the hints of all
    of them. Lengths are little-endian uint32, as are token ids. `requests`: (prompt, reply) pairs."""
    assert len(commitment) == 32 and len(digest) == 32
    msg = TAG + commitment + u32(len(semantics)) + semantics + u32(len(requests))
    for prompt, reply in requests:
        for tokens in (prompt, reply):
            msg += u32(len(tokens)) + b"".join(u32(t) for t in tokens)
    return hashlib.sha256(msg + digest).digest()


def seed(commitment, semantics, prompt, reply, digest):
    """The seed of a run on one request: that of the batch of this one request."""
    return seed_batch(commitment, semantics, [(prompt, reply)], digest)


def challenge(seed_, kind, block, head, copy, e):
    """Section 6: entry `e` of copy `copy` (0 or 1) of the challenge vector with that label."""
    block_no, word = divmod(e, 4)
    d = hashlib.sha256(seed_ + bytes([kind, block, head, copy]) + u32(block_no)).digest()
    v = int.from_bytes(d[8 * word:8 * word + 8], "little") & P
    return 0 if v == P else v


def challenges(seed_, kind, block, head, n):
    """The first n entries of both copies: a list of pairs."""
    return [(challenge(seed_, kind, block, head, 0, e), challenge(seed_, kind, block, head, 1, e))
            for e in range(n)]


def dot(a, r):
    """The pair of sums of a[i] * r[i][c], over the integers."""
    return (sum(int(x) * y[0] for x, y in zip(a, r)), sum(int(x) * y[1] for x, y in zip(a, r)))


def same(a, b):
    return reduce(a[0] - b[0]) == 0 and reduce(a[1] - b[1]) == 0


def weight_pass(w, r):
    """Section 4.1: v[j] = sum_i w[i][j] * r[i] in the field, both copies. w: rows of int8."""
    n = len(w[0])
    return [tuple(reduce(sum(int(w[i][j]) * r[i][c] for i in range(len(w)))) for c in (0, 1)) for j in range(n)]


def calls(p, r):
    """Section 8: the calls of the forward pass for a request of p prompt and r reply tokens, as
    (first position, one past the last, whether the output head is evaluated)."""
    out = [(0, p - 1, False)] if p > 1 else []
    return out + [(p - 1, p + r - 1, True), (p + r - 1, p + r, False)]


def packed_len(first, new):
    return new * first + new * (new + 1) // 2


def hint_len(cfg, p, r):
    """Section 8: the number of hinted values of a request. For a configuration of the integer
    Gemma 3, which has the field `n_kv_head`: SPEC-0004, section 7.3."""
    L, H, d, f, v = cfg["n_layer"], cfg["n_head"], cfg["n_embd"], cfg["d_mlp"], cfg["vocab"]
    if "n_kv_head" in cfg:
        dh = cfg["d_head"]
        r1 = (H + 2 * cfg["n_kv_head"]) * dh
        linear, mixes = r1 + d + 2 * f + d, H * dh
    else:
        linear, mixes = 3 * d + d + f + d, d
    total = 0
    for first, end, head in calls(p, r):
        new = end - first
        total += L * (new * linear + H * packed_len(first, new) + new * mixes)
        total += new * v if head else 0
    return total


class Rejected(Exception):
    """A check failed, or the hints do not have the length the request implies."""


class _Products:
    """Stands in for the three product functions of forward.py during one request. It follows the
    order in which forward.py calls them: per block linear (1), scores of all heads, mix of all
    heads, linear (4), (5), (6); after the last block the head (7), if the call evaluates it."""

    def __init__(self, cfg, mode, hints=None, seed_=None, positions=0, module=F):
        self.cfg, self.mode = cfg, mode             # mode: "record" or "check"
        self.module = module                        # the forward pass whose products are replaced
        self.hints = [] if mode == "record" else np.asarray(hints, dtype=np.int64)
        self.at = 0
        self.seed, self.positions = seed_, positions
        self.linear_state, self.u, self.z, self.r = {}, {}, {}, {}
        self.step, self.first = 0, 0

    def begin(self, first):
        self.step, self.first = 0, first

    def begin_request(self, positions=None):
        """The next request of a batch (milestone M12): the checks of the products with a weight
        matrix keep their challenges and their pass; the attention checks keep their challenge
        vectors, `self.r`, and start their sums again."""
        self.u, self.z = {}, {}

    def where(self):
        """(kind, block) of the next call of a product function."""
        block, slot = divmod(self.step, 6)
        self.step += 1
        return (HEAD, 0) if block == self.cfg["n_layer"] else ((ATTN, SCORES, MIX, PROJ, FC, MLP_PROJ)[slot], block)

    def take(self, n, at=None):
        start = self.at if at is None else at
        if start + n > len(self.hints):
            raise Rejected("the hints end too early")
        if at is None:
            self.at += n
        return self.hints[start:start + n]

    def linear(self, a, w32):
        kind, block = self.where()
        if self.mode == "record":
            y = self.real["linear"](a, w32)
            self.hints.extend(int(e) for e in y.ravel())
            return y
        rows = w32.shape[0]
        y = self.take(a.shape[0] * rows).reshape(a.shape[0], rows)
        if (kind, block) not in self.linear_state:
            r = challenges(self.seed, kind, block, 0, rows)
            self.linear_state[kind, block] = (r, weight_pass(w32.tolist(), r))
        r, v = self.linear_state[kind, block]
        for t in range(a.shape[0]):
            if not same(dot(y[t], r), dot(a[t], v)):
                raise Rejected(f"product {kind}, block {block}, position {self.first + t}")
        return y.astype(np.int32)

    def scores(self, q, k):
        kind, block = self.where()
        heads, new, dh = q.shape
        if self.mode == "record":
            self.pending = self.real["scores"](q, k)
            return self.pending
        tri = packed_len(self.first, new)
        sc = np.zeros((heads, new, k.shape[1]), dtype=np.int64)
        for h in range(heads):
            # The scores of head h are followed by its mix; the scores of head h + 1 come after both.
            s = self.take(tri, self.at + h * (tri + new * dh))
            key = (block, h)
            if key not in self.r:
                self.r[key] = challenges(self.seed, SCORES, block, h, self.positions)
            self.u.setdefault(key, [(0, 0)] * dh)
            r, at = self.r[key], 0
            for row in range(new):
                i = self.first + row
                self.u[key] = [tuple(reduce(u[c] + int(kv) * r[i][c]) for c in (0, 1))
                               for u, kv in zip(self.u[key], k[h][i])]
                if not same(dot(s[at:at + i + 1], r), dot(q[h][row], self.u[key])):
                    raise Rejected(f"product {kind}, block {block}, head {h}, position {i}")
                sc[h][row][:i + 1] = s[at:at + i + 1]
                at += i + 1
        return sc.astype(np.int32)

    def mix(self, p, v):
        kind, block = self.where()
        heads, new, dh = p.shape[0], p.shape[1], v.shape[2]
        tri = packed_len(self.first, new)
        if self.mode == "record":
            o, sc = self.real["mix"](p, v), self.pending
            for h in range(heads):
                for row in range(new):
                    self.hints.extend(int(e) for e in sc[h][row][:self.first + row + 1])
                self.hints.extend(int(e) for e in o[h].ravel())
            return o
        out = np.zeros((heads, new, dh), dtype=np.int64)
        for h in range(heads):
            self.take(tri)                                      # the scores, checked already
            o = self.take(new * dh).reshape(new, dh)
            key = (block, h)
            r = challenges(self.seed, MIX, block, h, dh)
            z = self.z.setdefault(key, [])
            for j in range(self.first, self.first + new):
                z.append(tuple(reduce(s) for s in dot(v[h][j], r)))
            for row in range(new):
                i = self.first + row
                if not same(dot(o[row], r), dot(p[h][row][:i + 1], z)):
                    raise Rejected(f"product {kind}, block {block}, head {h}, position {i}")
            out[h] = o
        return out.astype(np.int32)

    def __enter__(self):
        m = self.module
        self.real = {"linear": m.product_linear, "scores": m.product_scores, "mix": m.product_mix}
        m.product_linear, m.product_scores, m.product_mix = self.linear, self.scores, self.mix
        return self

    def __exit__(self, *exc):
        m = self.module
        m.product_linear, m.product_scores, m.product_mix = (self.real[k] for k in ("linear", "scores", "mix"))


def _module(model):
    """The module of the forward pass a model belongs to: forward.py, or gemma3/forward.py."""
    return sys.modules[type(model).__module__]


def _run(model, prompt, reply, products):
    """The forward pass over prompt + reply in the calls of section 8. Returns the logits at the
    positions that predict a reply token."""
    tokens = list(prompt) + list(reply)
    model.reset()
    logits = None
    with products:
        for first, end, head in calls(len(prompt), len(reply)):
            products.begin(first)
            out = model.extend(tokens[first:end], logits="all" if head else None)
            logits = out if head else logits
    return logits


def witness(model, prompt, reply):
    """(hints as a list of integers, logits at the reply positions), from the NumPy forward pass."""
    rec = _Products(model.cfg, "record", module=_module(model))
    logits = _run(model, prompt, reply, rec)
    assert len(rec.hints) == hint_len(model.cfg, len(prompt), len(reply))
    return rec.hints, logits


def check_batch(model, commitment, semantics, requests, hints, digest=None):
    """Mode checked on a batch (milestone M12; SPEC-0002, section 10): the hints are those of the
    requests one after the other, one seed gives every challenge, the pass over a weight matrix is
    made once, and for each request in order every product is taken from the hints and checked,
    then the arg-max rule. `requests`: (prompt, reply) pairs. Returns the logits at the reply
    positions of each request; raises Rejected otherwise.

    `digest` is the digest of the hints; by default the one recorded for them (`hints_digest`). A
    test that changes hints, or whose hints are those of a batch that no file records, passes
    another digest: the check then runs with other challenges, which honest hints pass and a
    changed hint must fail all the same."""
    if not requests or len(hints) != sum(hint_len(model.cfg, len(p), len(r)) for p, r in requests):
        raise Rejected("the hints do not have the length the request implies")
    if digest is None:
        digest = hints_digest(hints)
    s = seed_batch(commitment, semantics, requests, digest)
    positions = max(len(p) + len(r) for p, r in requests)
    chk = _Products(model.cfg, "check", hints, s, positions, module=_module(model))
    out = []
    for n, (prompt, reply) in enumerate(requests):
        chk.begin_request()
        try:
            logits = _run(model, prompt, reply, chk)
        except Rejected as e:
            raise Rejected(f"request {n}, {e}") from None
        if [int(t) for t in F.argmax_lowest(logits)] != list(reply):
            raise Rejected("a reply token is not the top token of the logits before it")
        out.append(logits)
    if chk.at != len(hints):
        raise Rejected("hints left over")
    return out


def check(model, commitment, semantics, prompt, reply, hints, digest=None):
    """Mode checked on one request: `check_batch` on the batch of that request. Returns the logits
    at the reply positions; raises Rejected otherwise."""
    return check_batch(model, commitment, semantics, [(prompt, reply)], hints, digest)[0]
