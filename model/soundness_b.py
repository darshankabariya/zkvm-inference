#!/usr/bin/env python3
"""Build B's soundness terms: every error term of the tensor proof of a whole request, on each model's request of
512 + 512 tokens, as the program recorded on 11 Dec 2026 (milestone M30) runs it, and as each way of mending it
would give it (research/soundness-terms-build-b.md, which quotes this script's output).

Run: python3 -I model/soundness_b.py [NOTE]            NOTE: default research/soundness-terms-build-b.md
     python3 -I model/soundness_b.py --check [NOTE]    fails if the note's copy of the output is not this output

The counts are the note's section `## 10. The census`: one line `RESULT census` a model at each number of exceptions a
proof may name, 2^0 to 2^20, from a program that reads the model's description and the repository's crates (the note
gives its source); each term is taken at its largest over the numbers. Since milestone M37 the request is laid out
block by block: the note's section `## 12. The census at M37's code` holds the same program's lines built against
that code, which must differ from section 10's in the request's columns alone, and the terms are computed again from
them. The parameters are read from the code:
the number of queries (crates/tensor/verify/src/layout.rs), the largest number of exceptions a proof may name
(crates/tensor/model/src/verify.rs), the largest piece (crates/tensor/model/src/circuit.rs), the small table's width
(crates/tensor/full/src/small.rs).

Each term bounds the probability that one round, or one set of rounds named, of the interactive protocol moves a
false statement to an accepted one, in the forms of the Ethereum Foundation's soundcalc (github.com/ethereum/soundcalc,
commit aa654545cf8ce168d08a585a0e05876580e8bb21) in its unique-decoding regime, where it has one:
- a challenge is a value that the prover cannot choose; `mu` below is the largest probability of any one value;
- the lookups' fingerprint: Schwartz-Zippel on the lookup identity with its denominators cleared (Haboeck 2022,
  ePrint 2022/1530), whose total degree is at most the sum over its leaves of max(1, the leaf's degree in delta);
  soundcalc's `logup.py` counts the same leaves (K H R / F) with a coarser factor for the columns;
- a sumcheck round of degree d: d mu; a random linear combination of k claims by powers: (k - 1) mu; a zero-check's
  point: one mu a variable (soundcalc's `math_companion/hypercube.tex`, after Gruen, ePrint 2024/108);
- the openings, rate 1/2, unique decoding (delta = 1/4): a combination of the columns by the equality polynomial of
  the point's high coordinates, (delta 2^(h+1) + 1) mu a coordinate, summed (soundcalc's `get_error_multilinear`);
  fold k, (delta 2^(h+1-k) + 1) mu, plus the round's sumcheck, 2 mu (soundcalc's commit rounds take the length after
  the fold, 2^(h-k), where this script takes the length before it: its fold terms are about one bit more cautious
  than soundcalc's); the queries,
  (1 - delta + delta/q)^t 2^-g, where delta/q is the bias of a position drawn as the low bits of a KoalaBear word.

Grades (README.md): the census's counts are measured (a program's output at a commit); every term here is derived
from them, on the formulas above, which are themselves conjectured as bounds of this protocol: no proof of build B's
protocol has been written, and the step from these rounds to a proof file needs SHA-256 to behave as a random
oracle and Poseidon2's permutation as a random permutation, against a classical prover. SP1's own figures are asserted, as SP1 6.10.0's code states them. No security claim.

Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms); Llama 3.2
1B is Meta's model, released under Meta's Llama 3.2 Community License Agreement; whoever runs scripts/m10-setup.sh or
scripts/m30-setup.sh is bound by them. Only the models' descriptions are read here.
"""
import math
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
NOTE = os.path.join(ROOT, "research", "soundness-terms-build-b.md")
CENSUS = "## 10. The census"
AGAIN = "## 12. The census at M37's code"
OUTPUT = "### The terms, as this script gives them"
MODELS = (("gpt2-124m", "GPT-2 124M"), ("gemma-3-270m", "Gemma 3 270M"), ("llama-3.2-1b", "Llama 3.2 1B"))

P = 2**64 - 2**32 + 1  # Goldilocks: the base field; challenges are in its extension of degree 2
Q = 2**31 - 2**24 + 1  # KoalaBear: the field of SP1's Poseidon2, whose words the transcript squeezes
DELTA = 0.25           # unique decoding at rate 1/2: (1 - rho) / 2

# SP1 6.10.0's own parameters, as its code states them (asserted, not reproduced here).
SP1 = (
    ("target bits of security, used only to set the number of queries", "100",
     "sp1-primitives 6.10.0, src/fri_params.rs:44, SP1_TARGET_BITS_OF_SECURITY, used at :57"),
    ("grinding before the queries", "16 bits", "src/fri_params.rs:45, SP1_PROOF_OF_WORK_BITS"),
    ("queries of the core and recursion proofs", "124 at rate 1/4",
     "src/fri_params.rs:5-6 and 47-58: ceil((100 - 16) / -log2(1/2 + rate/2))"),
    ("grinding before the lookups' challenges", "12 bits",
     "sp1-hypercube 6.10.0, src/verifier/shard.rs:41, GKR_GRINDING_BITS; checked in src/logup_gkr/verifier.rs:131-135"),
    ("grinding before the batching's point", "5 bits", "slop-basefold 6.10.0, src/verifier.rs:16 and 142-145"),
)


def const(path, name):
    """A constant of the code, `pub const NAME: TYPE = VALUE;`."""
    text = open(os.path.join(ROOT, path)).read()
    m = re.search(r"pub const %s: \w+ = (\d+);" % name, text)
    if not m:
        sys.exit("soundness_b: no constant %s in %s" % (name, path))
    return int(m.group(1))


QUERIES = const("crates/tensor/verify/src/layout.rs", "QUERIES")
MAX_LOG_E = const("crates/tensor/model/src/verify.rs", "MAX_LOG_E")
PIECE_MAX = const("crates/tensor/model/src/circuit.rs", "PIECE_MAX")
WIDTH = const("crates/tensor/full/src/small.rs", "WIDTH")


def section(text, heading):
    """The lines of a section, to the next heading of its level."""
    level = len(heading.split(" ")[0])
    out, inside = [], False
    for line in text.splitlines():
        head = len(line) - len(line.lstrip("#")) if line.startswith("#") else 0
        if inside and 0 < head <= level:
            break
        if line.strip() == heading:
            inside = True
            continue
        if inside:
            out.append(line)
    if not inside and not out:
        sys.exit("soundness_b: no section %r in the note" % heading)
    return out


def census_lines(note, heading=CENSUS):
    """Every line of the census: {model: {log_e: counts}}, one line at each number of exceptions a proof may name."""
    out = {}
    with open(note) as f:
        text = f.read()
    for line in section(text, heading):
        if line.startswith("RESULT census "):
            kv = dict(x.split("=", 1) for x in line.split()[2:])
            key = os.path.basename(kv["description"]).rsplit(".", 1)[0]
            c = {k: (v if k == "description" else int(v)) for k, v in kv.items()}
            if c["log_e"] in out.setdefault(key, {}):
                sys.exit("soundness_b: the census has two lines for %s at 2^%d exceptions" % (key, c["log_e"]))
            out[key][c["log_e"]] = c
    for key, _ in MODELS:
        if sorted(out.get(key, {})) != list(range(MAX_LOG_E + 1)):
            sys.exit("soundness_b: the census of %s is not at each number of exceptions a proof may name, 2^0 to 2^%d"
                     % (key, MAX_LOG_E))
        for c in out[key].values():
            if c["T"] != 1024 or c["log_r"] != 9:
                sys.exit("soundness_b: the census of %s is not of 512 + 512 tokens" % key)
            if any(int(k.split("_")[1]) > PIECE_MAX for k in c if k.startswith("args_")):
                sys.exit("soundness_b: the census of %s has a piece above the largest" % key)
    return out


def census_again(note, sweep):
    """The census at M37's code (the note's section AGAIN): the same program, built against the crates of milestone
    M37, whose lines must be section 10's but for the request's columns (its layout block by block)."""
    again = census_lines(note, AGAIN)
    for key, by_e in sweep.items():
        for e, c in by_e.items():
            other = [k for k in c if k != "request_columns" and again[key][e].get(k) != c[k]]
            if other or sorted(again[key][e]) != sorted(c):
                sys.exit("soundness_b: the census at M37's code differs from section 10's in more than the request's "
                         "columns: %s at 2^%d exceptions, %s" % (key, e, ", ".join(other) or "its fields"))
    return again


def census(note):
    """The census at the most exceptions a proof may name, 2^MAX_LOG_E: {model: counts}."""
    return {key: by_e[MAX_LOG_E] for key, by_e in census_lines(note).items()}


def worst(by_e, **kw):
    """Each term at its largest over the numbers of exceptions a proof may name, [(name, formula, error)]: a proof
    names its own number (crates/tensor/model/src/verify.rs), so the terms must hold at each."""
    each = [terms(by_e[e], **kw) for e in sorted(by_e)]
    return [(name, formula, max(t[i][2] for t in each)) for i, (name, formula, _) in enumerate(each[0])]


def elsewhere(by_e, **kw):
    """The terms whose largest value is not at the most exceptions: [(name, log_e)]."""
    each = {e: terms(c, **kw) for e, c in by_e.items()}
    out = []
    for i, (name, _, _) in enumerate(each[MAX_LOG_E]):
        top = max(t[i][2] for t in each.values())
        if each[MAX_LOG_E][i][2] < top:
            out.append((name, min(e for e, t in each.items() if t[i][2] == top)))
    return out


# How a challenge is drawn, as the largest probability of one value of it.
def mu_packed():
    """Today's draw (crates/tensor/verify/src/field.rs, from_p2): four KoalaBear words, two to a coordinate, each pair
    packed as w0 2^32 + w1: uniform on a set of q^4 values of the p^2."""
    return Q ** -4.0


def mu_uniform(words=3):
    """Each coordinate from `words` KoalaBear words, w0 + q w1 + q^2 w2, reduced modulo p: the largest probability of
    one value is ceil(q^words / p) / q^words a coordinate."""
    top = Q ** words
    one = -(-top // P) / top
    return one * one


def log2(x):
    return math.log2(x)


def terms(c, mu, g_lookup=0, g_query=0, queries=QUERIES):
    """Each term as (name, formula, error). `c` is the census of one model."""
    pieces = sorted(int(k.split("_")[1]) for k in c if k.startswith("args_"))
    leaves = sum(c["look_" + t] + c["side_" + t] for t in ("range", "gelu", "exc", "small", "exp"))
    small = c["look_small"] + c["side_small"]
    degree = leaves + (WIDTH - 2) * small
    gkr = max(c["gkr_sum_%d" % k] for k in pieces)
    cuts = max(c["cuts_%d" % k] for k in pieces)
    zero = c["zc_rounds_sum"] + c["mu_terms_sum"] + cuts * (c["max_cut_rounds"] + c["max_mu_terms"])
    out = [
        ("lookups: the fingerprint",
         "D mu 2^-g, D = leaves + %d x small-table leaves" % (WIDTH - 2), degree * mu * 2.0 ** -g_lookup),
        ("lookups: GKR",
         "sum over arguments and layers k of (3k + 2) mu, worst piece", gkr * mu),
        ("zero-checks",
         "sum over domains of n (d + 1) mu + (terms - 1) mu, + cuts x (largest n (d + 1) + most terms) mu, worst piece",
         zero * mu),
        ("products", "sum over products of rounds x d x mu", c["prod_rounds_sum"] * mu),
    ]
    for name, cl, n in (("request", "claims_c", "request_log_n"), ("R", "claims_r", "r_log_n")):
        claims = max(c["%s_%d" % (cl, k)] for k in pieces)
        h = c[n.replace("log_n", "h")]
        high = c[n] - h
        out += [
            ("%s: batching" % name, "(claims - 1) mu + 2 n mu",
             (claims - 1 + 2 * c[n]) * mu),
            ("%s: columns' combination" % name, "(n - h) (2^(h+1) / 4 + 1) mu",
             high * (DELTA * 2 ** (h + 1) + 1) * mu),
            ("%s: fold 0, the largest fold" % name, "(2^(h+1) / 4 + 1) mu + 2 mu",
             (DELTA * 2 ** (h + 1) + 3) * mu),
            ("%s: queries" % name, "(3/4 + 1/(4q))^t 2^-g",
             (1 - DELTA + DELTA / Q) ** queries * 2.0 ** -g_query),
        ]
    return out


OPTIONS = (
    ("as recorded: no grinding, %d queries, today's draw" % QUERIES, dict(mu=mu_packed())),
    ("16 bits of grinding before each opening's queries", dict(mu=mu_packed(), g_query=16)),
    ("%d queries" % math.ceil(100 / math.log2(4 / 3)), dict(mu=mu_packed(), queries=math.ceil(100 / math.log2(4 / 3)))),
    ("16 bits before the queries and 16 before the lookups' challenges", dict(mu=mu_packed(), g_query=16, g_lookup=16)),
    ("the same, and each coordinate of a challenge from 3 words", dict(mu=mu_uniform(), g_query=16, g_lookup=16)),
    ("%d queries, 16 bits before the lookups, 3 words a coordinate" % math.ceil(100 / math.log2(4 / 3)),
     dict(mu=mu_uniform(), queries=math.ceil(100 / math.log2(4 / 3)), g_lookup=16)),
)


def term_table(w, table, formulas):
    head = "| Term | Formula | " if formulas else "| Term | "
    w(head + " | ".join(name for _, name in MODELS) + " |")
    w("|---|---|" + "---:|" * len(MODELS) if formulas else "|---|" + "---:|" * len(MODELS))
    for i, (name, formula, _) in enumerate(table[0]):
        cells = " | ".join("%.2f" % -log2(t[i][2]) for t in table)
        w("| %s | %s | %s |" % (name, formula, cells) if formulas else "| %s | %s |" % (name, cells))


def report(note):
    sweep = census_lines(note)
    rows = {key: by_e[MAX_LOG_E] for key, by_e in sweep.items()}
    lines = []
    w = lines.append
    w("Parameters read from the code: %d queries, at most 2^%d exceptions, pieces up to 2^%d, small table %d wide."
      % (QUERIES, MAX_LOG_E, PIECE_MAX, WIDTH))
    w("Today's draw: mu = q^-4 = 2^-%.2f. Three words a coordinate: mu = 2^-%.2f, %.2f bits apart."
      % (-log2(mu_packed()), -log2(mu_uniform()), log2(mu_packed()) - log2(mu_uniform())))
    w("SP1's count at rate 1/2: ceil((100 - 16) / log2(4/3)) = %d queries; with no grinding, ceil(100 / log2(4/3)) = %d."
      % (math.ceil(84 / log2(4 / 3)), math.ceil(100 / log2(4 / 3))))
    w("A digest of the trees and the transcript's capacity: eight KoalaBear words, %.1f bits." % (8 * log2(Q)))
    w("The positions' bias (1 + 1/(3q))^t costs the queries' term %.1e bit." % (QUERIES * log2(1 + 1 / (3 * Q))))
    moved = sorted({(name, e) for key, _ in MODELS for kw in [o[1] for o in OPTIONS] for name, e in elsewhere(sweep[key], **kw)})
    w("Each term is taken at its largest over the exceptions a proof may name, 2^0 to 2^%d (a census line at each): %s."
      % (MAX_LOG_E, "at 2^%d for every term, model and way" % MAX_LOG_E if not moved
         else "; ".join("%s at 2^%d" % m for m in moved)))
    w("")
    w("Each term as t in 2^-t, as recorded (no grinding, %d queries, today's draw):" % QUERIES)
    w("")
    table = [worst(sweep[key], mu=mu_packed()) for key, _ in MODELS]
    term_table(w, table, True)
    w("")
    for (key, name), t in zip(MODELS, table):
        low = max(t, key=lambda x: x[2])
        under = [x[0] for x in t if -log2(x[2]) < 100]
        w("%s: the largest is %s, 2^-%.2f; %d term(s) under 100: %s." % (name, low[0], -log2(low[2]), len(under), "; ".join(under)))
    w("")
    w("The largest term under each way of mending it, as t in 2^-t:")
    w("")
    w("| Way | " + " | ".join(name for _, name in MODELS) + " | Terms under 100 |")
    w("|---|" + "---:|" * len(MODELS) + "---|")
    for label, kw in OPTIONS:
        ts = [worst(sweep[key], **kw) for key, _ in MODELS]
        under = sorted({x[0] for t in ts for x in t if -log2(x[2]) < 100}, key=lambda s: [x[0] for x in ts[0]].index(s))
        w("| %s | %s | %s |" % (label, " | ".join("%.2f" % min(-log2(x[2]) for x in t) for t in ts),
                                "; ".join(under) if under else "none"))
    w("")
    w("Each term with the three changes together (16 bits before each opening's queries, 16 before the lookups'")
    w("challenges, three words a coordinate):")
    w("")
    fixed = [worst(sweep[key], **OPTIONS[4][1]) for key, _ in MODELS]
    term_table(w, fixed, False)
    w("")
    for (key, name), t in zip(MODELS, fixed):
        low = max(t, key=lambda x: x[2])
        rest = max((x for x in t if not x[0].endswith("queries")), key=lambda x: x[2])
        w("%s: the largest is %s, 2^-%.2f; besides the queries, %s, 2^-%.2f." % (name, low[0], -log2(low[2]), rest[0], -log2(rest[2])))
    w("")
    lay = census_again(note, sweep)
    again = [worst(lay[key], **OPTIONS[4][1]) for key, _ in MODELS]
    moved = [(name, x[0]) for (_, name), t, u in zip(MODELS, fixed, again) for x, y in zip(t, u) if x != y]
    w("The request laid out block by block (milestone M37), its census again (section 12), which differs from section")
    w("10's in the request's columns alone: %s." % ("each term the same" if not moved
                                                    else "NOT the same: " + "; ".join("%s, %s" % m for m in moved)))
    w("")
    w("Counts behind the terms, at 2^%d exceptions:" % MAX_LOG_E)
    w("")
    w("| Count | " + " | ".join(name for _, name in MODELS) + " |")
    w("|---|" + "---:|" * len(MODELS))
    def count(label, f):
        w("| %s | %s |" % (label, " | ".join(f(rows[key]) for key, _ in MODELS)))
    count("lookups' leaves and tables' rows", lambda c: "{:,}".format(sum(c["look_" + t] + c["side_" + t] for t in ("range", "gelu", "exc", "small", "exp"))))
    count("of them the small table's", lambda c: "{:,}".format(c["look_small"] + c["side_small"]))
    count("pieces the verifier accepts", lambda c: ", ".join("2^%s" % k.split("_")[1] for k in c if k.startswith("args_")))
    count("request: n, h, columns", lambda c: "%d, %d, %d" % (c["request_log_n"], c["request_h"], c["request_columns"]))
    since = {key: lay[key][MAX_LOG_E] for key, _ in MODELS}  # the census at M37's code (section 12)
    w("| request since M37: n, h, columns | %s |" % " | ".join(
        "%d, %d, %d" % (since[key]["request_log_n"], since[key]["request_h"], since[key]["request_columns"])
        for key, _ in MODELS))
    count("R: n, h, columns", lambda c: "%d, %d, %d" % (c["r_log_n"], c["r_h"], c["r_columns"]))
    count("claims on the request, most at any piece", lambda c: "{:,}".format(max(v for k, v in c.items() if k.startswith("claims_c_"))))
    count("claims on R, most at any piece", lambda c: "{:,}".format(max(v for k, v in c.items() if k.startswith("claims_r_"))))
    w("")
    w("SP1 6.10.0's own part, as its code states it (asserted):")
    w("")
    for what, value, where in SP1:
        w("- %s: %s (%s)" % (what, value, where))
    return "\n".join(lines) + "\n"


def held(note):
    """The note's copy of the output: the fenced block of its section OUTPUT."""
    body = section(open(note).read(), OUTPUT)
    try:
        start = body.index("```") + 1
        end = body.index("```", start)
    except ValueError:
        sys.exit("soundness_b: the note's section %r has no fenced block" % OUTPUT)
    return "\n".join(body[start:end]) + "\n"


def main(argv):
    check = "--check" in argv
    args = [a for a in argv if a != "--check"]
    note = args[0] if args else NOTE
    out = report(note)
    if check:
        if held(note) != out:
            sys.stderr.write("soundness_b: the note's copy of the output is not this output; run the script and copy it\n")
            return 1
        print("soundness_b: the note holds this output")
        return 0
    sys.stdout.write(out)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
