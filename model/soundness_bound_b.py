#!/usr/bin/env python3
"""Build B's conjectured soundness bound for the program recorded at milestone M33, as one expression with every
term as 2^-t (research/soundness-bound-build-b.md, which quotes this script's output). Written as a draft for the
maintainer's decision (P-12) and taken on 14 Dec 2026 as drafted (plan/DECISIONS.md, D-026): SECURITY.md and the draft
notes of v0.2.0 quote it, in its own words and marked conjectured. The note keeps the word "draft" for its own text.

Run: python3 -I model/soundness_bound_b.py            prints the bound and its terms; exits 1 if a check fails
     python3 -I model/soundness_bound_b.py --check    fails if the draft's copy of the output is not this output

The terms are model/soundness_b.py's (research/soundness-terms-build-b.md, section 4), on its census (that note's
section 10, a line at each number of exceptions a proof may name), each at its largest over those numbers and over
the pieces the verifier accepts, at the parameters of M33's program, each read from the code, which the script
refuses if it is not M33's:
- a challenge (crates/tensor/model/src/draw.rs, `challenge`): each coordinate from three words of one squeeze,
  w0 + q w1 + q^2 w2 reduced modulo p, so that no value of a challenge has probability above mu = 2^-128.00; the whole
  request's verifier draws through crate::draw only, never through the slice's four-word draws;
- a proof of work (draw.rs, `grind`, GRIND_BITS and GRIND_MASK): a nonce passes when the low g bits of the first word
  of a squeeze are zero; that word is uniform below q if the permutation is a random one, so a nonce passes with
  probability (floor((q - 1) / 2^g) + 1) / q, which is 2^-15.99996 at g = 16, not 2^-16. One stands just before the
  lookups' challenges (crates/tensor/model/src/verify.rs) and one just before each opening's queries
  (crates/tensor/model/src/opening.rs);
- the queries: QUERIES of crates/tensor/verify/src/layout.rs, on a code of rate 1/2 (opening.rs: 2^(h+1) positions
  for 2^h values).
M33 changed the draws and added the proofs of work; the statement is the one of commit 61a87bc, and the draft's
section 6 holds the census made again at M33's commit, which this script compares with the note's line for line.

The expression: a classical prover that makes at most Q calls to the hash functions is accepted on a false statement
with probability about Q times the largest error of one round (the round-by-round errors, as soundcalc counts them),
with each proof of work's 2^-g credited to the round after it, plus the chance that two of its digests agree, of the
order of Q^2 2^-247.9 (a digest and the transcript's capacity are eight KoalaBear words), plus SP1's part. Every
round other than the queries errs at most by the sum of the terms besides the queries, which the script computes, so
the largest round is the queries'. The small constant factors of the step are not checked here (the draft's
section 2).

Grades (README.md): the census is measured (a program's output at a commit); every term and every figure printed is
derived here; the formulas are conjectured as bounds of build B's protocol (research/soundness-terms-build-b.md,
section 5); SP1's part is asserted, as SP1 6.10.0's code states it. No security claim: build B states one conjectured
bound (D-026), on a heuristic basis and with no written argument for its protocol as composed.

Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms); Llama 3.2
1B is Meta's model, released under Meta's Llama 3.2 Community License Agreement; whoever runs scripts/m10-setup.sh or
scripts/m30-setup.sh is bound by them. Only the models' descriptions are read here, through the census.
"""
import importlib.util
import math
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
DRAFT = os.path.join(ROOT, "research", "soundness-bound-build-b.md")
OUTPUT = "## 1. The bound, as this script gives it"
CENSUS = "## 6. The census at M33's commit"


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


S = load("soundness_b")
Q, P, MODELS, QUERIES = S.Q, S.P, S.MODELS, S.QUERIES
DIGEST_BITS = 8 * math.log2(Q)  # a digest of the trees and the transcript's capacity: eight KoalaBear words


def code(path):
    try:
        with open(os.path.join(ROOT, path), encoding="utf-8") as f:
            return f.read()
    except FileNotFoundError:
        sys.exit("soundness_bound_b: no %s: not M33's code" % path)


def strip_comments(text):
    """Rust code without its comments, so that a guard reads the code and not what a comment says of it."""
    return "\n".join(line.split("//", 1)[0] for line in text.splitlines())


def m33_parameters():
    """The proof of work's bits and the draw of a challenge, as M33's code has them; exits if the code is not M33's."""
    draw = code("crates/tensor/model/src/draw.rs")
    m = re.search(r"pub const GRIND_BITS: u32 = (\d+);", draw)
    if not m:
        sys.exit("soundness_bound_b: no GRIND_BITS in crates/tensor/model/src/draw.rs: not M33's code")
    bits = int(m.group(1))
    if "Gl2([coordinate(&w[0..3]), coordinate(&w[3..6])])" not in draw or "Q2.mul(Gl(w[2] as u64))" not in draw:
        sys.exit("soundness_bound_b: draw.rs does not draw each coordinate from three words")
    if "const GRIND_MASK: u32 = (1 << GRIND_BITS) - 1;" not in draw or \
            "assert!(t.squeeze_words()[0] & GRIND_MASK == 0" not in draw:
        sys.exit("soundness_bound_b: draw.rs does not test the low GRIND_BITS bits of the first word of a squeeze")
    verify = code("crates/tensor/model/src/verify.rs")
    opening = code("crates/tensor/model/src/opening.rs")
    if "grind(t, rd, GRIND_LOOKUPS_MSG);\n    let gamma = challenge(t);" not in verify:
        sys.exit("soundness_bound_b: verify.rs has no proof of work just before the lookups' challenges")
    if "grind(t, rd, work);\n    let indices = t.indices(QUERIES, h);" not in opening:
        sys.exit("soundness_bound_b: opening.rs has no proof of work just before the queries")
    if "use crate::draw::{challenge, grind, rounds};" not in verify or "use crate::draw::{grind, round};" not in opening:
        sys.exit("soundness_bound_b: verify.rs or opening.rs does not draw through crate::draw")
    if "let w_inv = root_of_unity(h + 1).inverse();" not in opening or "let size = 1usize << (h + 1);" not in opening:
        sys.exit("soundness_bound_b: opening.rs does not open a code of rate 1/2")
    model = "".join(strip_comments(code(os.path.join("crates/tensor/model/src", f)))
                    for f in sorted(os.listdir(os.path.join(ROOT, "crates/tensor/model/src"))) if f.endswith(".rs"))
    if re.search(r"\bt\.challenge\(\)|sumcheck::rounds\b|sumcheck::\{[^}]*\brounds\b|verifier::open\b|"
                 r"verifier::\{[^}]*\bopen\b", model):
        sys.exit("soundness_bound_b: the whole request draws through the slice's draws somewhere (four words)")
    return bits


def pass_probability(bits):
    """The probability that a nonce passes: the low `bits` bits of a word uniform below q are zero."""
    return ((Q - 1) // 2 ** bits + 1) / Q


def bound(sweep, bits):
    """Each model's terms at M33's parameters, each at its largest over the exceptions a proof may name."""
    g = -math.log2(pass_probability(bits))
    kw = dict(mu=S.mu_uniform(), g_lookup=g, g_query=g)
    return [S.worst(sweep[key], **kw) for key, _ in MODELS], g, kw


def census_at_m33(path):
    """The census lines of the draft's section CENSUS: the same program built at M33's commit."""
    return [line for line in S.section(open(path, encoding="utf-8").read(), CENSUS) if line.startswith("RESULT census ")]


def t(x):
    return -math.log2(x)


def report(note, draft):
    sweep = S.census_lines(note)
    bits = m33_parameters()
    table, g, kw = bound(sweep, bits)
    sp1_target = int(S.SP1[0][1])
    lines = []
    w = lines.append
    w("Parameters of M33's program, read from the code: %d queries at rate 1/2; a proof of work of %d bits before the"
      % (QUERIES, bits))
    w("lookups' challenges and before each opening's queries, which a nonce passes with probability %s/q = 2^-%.5f;"
      % ("{:,}".format((Q - 1) // 2 ** bits + 1), g))
    w("each coordinate of a challenge from three words, mu = 2^-%.2f." % t(S.mu_uniform()))
    w("")
    w("For one proof of one request of 512 + 512 tokens of model M, by any classical prover that makes at most Q calls")
    w("to the hash functions (SHA-256, and SP1's Poseidon2 permutation forwards or backwards), the probability that the")
    w("verifier of M33's program accepts while the statement's relations or lookups do not hold for the claim, R and C:")
    w("")
    w("    e(M) <= Q x 2^-t(M) + Q^2 x 2^-%.1f + e_SP1" % DIGEST_BITS)
    w("")
    w("t(M): the smallest exponent of the terms below, so 2^-t(M) is the largest term; each term is the error of one")
    w("round, or of one named set of rounds, per call to the hash functions, and each is taken at its largest over the")
    w("exceptions a proof may name (2^0 to 2^%d) and the pieces the verifier accepts." % S.MAX_LOG_E)
    w("e_SP1: SP1 6.10.0's part, as its code states it (asserted): its queries are set for a target of %d bits with %s"
      % (sp1_target, S.SP1[1][1]))
    w("of proof of work, Q x 2^-%d in these terms; its code states no figure for its other rounds or its recursion."
      % sp1_target)
    w("")
    w("| Term | Formula | " + " | ".join(name for _, name in MODELS) + " |")
    w("|---|---|" + "---:|" * len(MODELS))
    for i, (name, formula, _) in enumerate(table[0]):
        w("| %s | %s | %s |" % (name, formula, " | ".join("%.2f" % t(m[i][2]) for m in table)))
    smallest = [min(t(x[2]) for x in m) for m in table]
    w("| t(M), the largest term | | %s |" % " | ".join("%.2f" % v for v in smallest))
    w("")
    for (key, name), m in zip(MODELS, table):
        low = max(m, key=lambda x: x[2])
        rest = max((x for x in m if not x[0].endswith("queries")), key=lambda x: x[2])
        under = [x[0] for x in m if t(x[2]) < 100]
        w("%s: t(M) = %.2f, %s; besides the queries, %s, %.2f; terms under 100: %s."
          % (name, t(low[2]), low[0], rest[0], t(rest[2]), "; ".join(under) if under else "none"))
    w("")
    others = [sum(x[2] for x in m if not x[0].endswith("queries")) for m in table]
    queries = [max(x[2] for x in m if x[0].endswith("queries")) for m in table]
    w("The largest error of one round: each opening's queries, a round of its own, 2^-%.2f. Any other round, one whose"
      % t(max(queries)))
    w("challenge serves two sets of rounds included, errs at most by the sum of every term besides the queries:")
    w(", ".join("%s 2^-%.2f" % (name, t(o)) for (_, name), o in zip(MODELS, others))
      + "; each below the queries' term, so the largest round is the queries'.")
    w("")
    w("Every term of the tensor proof at 2^-100 or smaller for every model: %s." % ("yes" if min(smallest) >= 100 else "NO"))
    w("With SP1's query term: Q x 2^-%.2f (2^-%.2f + 2^-%d), plus SP1's other rounds, which its code does not state."
      % (t(2 ** -min(smallest) + 2.0 ** -sp1_target), min(smallest), sp1_target))
    w("The same terms for the program before M33 (M30's, which M32's proofs are of): the largest 2^-%.2f"
      % min(min(t(x[2]) for x in S.worst(sweep[key], mu=S.mu_packed())) for key, _ in MODELS))
    w("(research/soundness-terms-build-b.md, section 4).")
    held_lines = [line for line in S.section(open(note).read(), S.CENSUS) if line.startswith("RESULT census ")]
    again = census_at_m33(draft)
    w("The census made again at M33's commit (section 6): %d lines, %s." % (
        len(again), "each equal to the note's" if again and sorted(again) == sorted(held_lines) else "NOT the note's"))
    laid = S.census_again(note, sweep)
    same = [S.worst(laid[key], **kw) for key, _ in MODELS] == table
    w("The census at M37's code, the request laid out block by block (the terms note, section 12), which differs from")
    w("the note's in the request's columns alone: %s." % ("each term above the same" if same else "NOT the same terms"))
    ok = min(smallest) >= 100 and max(others) < min(queries) and again and sorted(again) == sorted(held_lines)
    return "\n".join(lines) + "\n", ok


def held(path):
    """The draft's copy of the output: the fenced block of its section OUTPUT."""
    body = S.section(open(path, encoding="utf-8").read(), OUTPUT)
    try:
        start = body.index("```") + 1
        end = body.index("```", start)
    except ValueError:
        sys.exit("soundness_bound_b: the draft's section %r has no fenced block" % OUTPUT)
    return "\n".join(body[start:end]) + "\n"


def main(argv):
    check = "--check" in argv
    out, ok = report(S.NOTE, DRAFT)
    if check:
        if held(DRAFT) != out:
            sys.stderr.write("soundness_bound_b: the draft's copy of the output is not this output; run the script and "
                             "copy it\n")
            return 1
        print("soundness_bound_b: the draft holds this output")
        return 0
    sys.stdout.write(out)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
