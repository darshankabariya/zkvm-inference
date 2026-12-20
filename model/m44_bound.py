#!/usr/bin/env python3
"""Build B's conjectured soundness bound, in the form of D-026, for Llama 3.1 8B and Llama 3.1 8B Instruct and the
program recorded on main since milestone M37 (research/runs/M44-instruct-8b.md, section 6; SECURITY.md quotes this
script's sentence).

Run: python3 -I model/m44_bound.py [RECORD]           prints the terms; exits 1 if a check fails or a term is under 100
     python3 -I model/m44_bound.py --check [RECORD]   also requires SECURITY.md to hold the sentence printed last

The terms are model/soundness_b.py's (research/soundness-terms-build-b.md, section 4), each at its largest over the
numbers of exceptions a proof may name (2^0 to 2^20) and the pieces the verifier accepts, on the census lines of the
record's section 6: the program of that note's section 10, built against this commit's crates, run on the two
descriptions at 512 + 512 tokens. The two descriptions have the same fields but the model's name
(model/m44_instruct.py checks it), and the script requires their census lines to be equal but for the description.
The parameters are read from the code by model/soundness_bound_b.py, which refuses code whose draws or proofs of work
are not milestone M33's: M37 laid the request out anew and changed neither (research/soundness-terms-build-b.md,
section 12). The expression is D-026's (research/soundness-bound-build-b.md): one proof of one request, a classical
prover that makes at most Q calls to the hash functions, Q times the largest error of one round, plus the chance that
two digests agree, plus SP1's part as SP1 6.10.0's code states it.

Grades (README.md): the census is measured (a program's output at a commit); every term and figure printed here is
derived; the formulas are conjectured as bounds of build B's protocol (research/soundness-terms-build-b.md, section 5);
SP1's part is asserted. No security claim: build B states one conjectured bound (D-026), on a heuristic basis and with
no written argument for its protocol as composed.

Llama 3.1 8B and Llama 3.1 8B Instruct are Meta's models, released under Meta's Llama 3.1 Community License Agreement;
whoever runs scripts/m30-setup.sh is bound by it. Only the models' descriptions are read here, through the census.
"""
import importlib.util
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
RECORD = os.path.join(ROOT, "research", "runs", "M44-instruct-8b.md")
SECURITY = os.path.join(ROOT, "SECURITY.md")
CENSUS = "## 6. The census of Llama 3.1 8B's statement, and the bound's terms"
KEYS = ("llama-3.1-8b", "llama-3.1-8b-instruct")


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


S = load("soundness_b")
B = load("soundness_bound_b")


def fail(msg):
    sys.exit("m44_bound: " + msg)


def census(path):
    """{key: {log_e: counts}} for the two descriptions, from the record's section CENSUS."""
    with open(path, encoding="utf-8") as f:
        text = f.read()
    out = {}
    for line in S.section(text, CENSUS):
        if not line.startswith("RESULT census "):
            continue
        kv = dict(x.split("=", 1) for x in line.split()[2:])
        key = os.path.basename(kv["description"]).rsplit(".", 1)[0]
        c = {k: (v if k == "description" else int(v)) for k, v in kv.items()}
        if key not in KEYS:
            fail("a census line of another description: %s" % kv["description"])
        if c["log_e"] in out.setdefault(key, {}):
            fail("two census lines of %s at 2^%d exceptions" % (key, c["log_e"]))
        out[key][c["log_e"]] = c
    for key in KEYS:
        if sorted(out.get(key, {})) != list(range(S.MAX_LOG_E + 1)):
            fail("the census of %s is not at each number of exceptions a proof may name, 2^0 to 2^%d"
                 % (key, S.MAX_LOG_E))
        for c in out[key].values():
            if c["T"] != 1024 or c["log_r"] != 9:
                fail("the census of %s is not of 512 + 512 tokens" % key)
            if any(int(k.split("_")[1]) > S.PIECE_MAX for k in c if k.startswith("args_")):
                fail("the census of %s has a piece above the largest" % key)
    for e in range(S.MAX_LOG_E + 1):
        a, b = ({k: v for k, v in out[key][e].items() if k != "description"} for key in KEYS)
        if a != b:
            fail("Llama 3.1 8B's census and its Instruct's differ at 2^%d exceptions" % e)
    return out


def t(x):
    return -math.log2(x)


def report(path):
    sweep = census(path)
    bits = B.m33_parameters()
    g = -math.log2(B.pass_probability(bits))
    kw = dict(mu=S.mu_uniform(), g_lookup=g, g_query=g)
    terms = S.worst(sweep["llama-3.1-8b-instruct"], **kw)
    c = sweep["llama-3.1-8b-instruct"][S.MAX_LOG_E]
    pieces = sorted(int(k.split("_")[1]) for k in c if k.startswith("args_"))
    sp1_target = int(S.SP1[0][1])
    smallest = min(t(x[2]) for x in terms)
    low = max(terms, key=lambda x: x[2])
    under = [x[0] for x in terms if t(x[2]) < 100]
    others = sum(x[2] for x in terms if not x[0].endswith("queries"))
    queries = max(x[2] for x in terms if x[0].endswith("queries"))
    lines = []
    w = lines.append
    w("Llama 3.1 8B and Llama 3.1 8B Instruct (one description but for the model's name; their census lines equal but")
    w("for the description), one proof of one request of 512 + 512 tokens, the program recorded on main since M37:")
    w("%d queries at rate 1/2; a proof of work of %d bits before the lookups' challenges and before each opening's"
      % (S.QUERIES, bits))
    w("queries (a nonce passes with probability 2^-%.5f); each coordinate of a challenge from three words, mu = 2^-%.2f."
      % (g, t(S.mu_uniform())))
    w("The request: 2^%d values in columns of 2^%d; R: 2^%d values in columns of 2^%d; the verifier accepts pieces of"
      % (c["request_log_n"], c["request_h"], c["r_log_n"], c["r_h"]))
    w("2^%d to 2^%d (each term below at its largest over them and over 2^0 to 2^%d exceptions)."
      % (pieces[0], pieces[-1], S.MAX_LOG_E))
    w("")
    w("| Term | Formula | t, the term 2^-t |")
    w("|---|---|---:|")
    for name, formula, err in terms:
        w("| %s | %s | %.2f |" % (name, formula, t(err)))
    w("")
    w("t(M) = %.2f, %s; besides the queries the largest is %s, %.2f; terms under 100: %s."
      % (smallest, low[0], max((x for x in terms if not x[0].endswith("queries")), key=lambda x: x[2])[0],
         t(max(x[2] for x in terms if not x[0].endswith("queries"))), "; ".join(under) if under else "none"))
    w("Every term besides the queries, summed: 2^-%.2f, below the queries' term 2^-%.2f, so the largest round is the"
      % (t(others), t(queries)))
    w("queries'. With SP1's query term: Q x 2^-%.2f (2^-%.2f + 2^-%d), plus SP1's other rounds, which its code does not"
      % (t(2 ** -smallest + 2.0 ** -sp1_target), smallest, sp1_target))
    w("state.")
    w("")
    sentence = ("For Llama 3.1 8B and Llama 3.1 8B Instruct, whose description is Llama 3.1 8B's but for the model's "
                "name, and the program recorded on `main` since milestone M37, the same expression is "
                "Q x 2^-%.2f + Q^2 x 2^-%.1f + e_SP1: its largest term each opening's queries, no term under 100 bits, "
                "and every other term summed 2^-%.2f" % (smallest, B.DIGEST_BITS, t(others)))
    w("As SECURITY.md states it: " + sentence)
    ok = not under and others < queries
    return "\n".join(lines) + "\n", sentence, ok


def main(argv):
    check = "--check" in argv
    rest = [a for a in argv if a != "--check"]
    out, sentence, ok = report(rest[0] if rest else RECORD)
    sys.stdout.write(out)
    if check:
        with open(SECURITY, encoding="utf-8") as f:
            body = " ".join(f.read().split())
        if sentence not in body:
            sys.stderr.write("m44_bound: SECURITY.md does not hold the sentence printed last\n")
            return 1
        print("m44_bound: SECURITY.md holds it")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
