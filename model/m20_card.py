#!/usr/bin/env python3
"""Milestones M20 and M21 (roadmap items 14 and 15; docs/07-stage4-build-b.md, section 12): GPT-2 124M's full request
(tests/requests/gpt2-512x512.txt, 512 + 512 tokens) proved with build B on a rented card, the passes of
crates/tensor-card on the card and the witness and the rest of the prover on 15 CPUs, and SP1's compressed proof of
the whole request's verifier (crates/tensor-model-guest) made on the same card. The figures of the records
research/runs/M20-card.md (the L40S) and research/runs/M21-card.md (the H200), derived from the RESULT lines that
scripts/m20-gpu.sh saved on the card and that the laptop printed after it.

Run: python3 -I model/m20_card.py [RECORD ...]    the figures of each RECORD (default: each of the two records there
                                                  is); B's stop rule is read on the cards of the records given
     python3 -I model/m20_card.py --next HOURS    the GPU-hours used so far, and whether HOURS more fit the cap

What it checks and derives, for the card of a record:

1. The machine: the card and its compute capability, the CPUs the timed runs were bound to (15, the exit test's).
2. The card's check (step 4 of scripts/m20-gpu.sh): crates/tensor-card's tests passed with the card's table, each
   proof made with the card's passes equal word for word to the CPU prover's.
3. The full request at its piece, proved with the card's table (not the host's): the reply equal to the request
   file's, the witness's outputs equal to crates/model's, the proof accepted natively for R of the whole weights file
   (`tensor model-root` on the laptop, the R of M19's record); the witness, the proof by phase, the host's part of
   the card's passes, the card's peak memory and the process's.
4. SP1's compressed proof of the whole request's verifier on that proof, made on the card: its public values the claim
   of SPEC-0001, section 10 (encoded again here from the request file and R), then C and the nine sizes; accepted by
   SP1 6.10.0's verifier on the card's machine and on the laptop, the same file (its SHA-256). A proof of SP1 6.10.0
   carries SP1's circuit version, `v6.1.0`, which its verifier compares with its own and refuses if they differ
   (research/evidence/sp1-findings.md, H22): the lines name that version, not the crates' 6.10.0.
5. The guest on the laptop, in SP1's executor, on the card's proof: exit code 0 at every stage, the same public
   values; its prover gas in all with the input rows SP1's report leaves out (derived as model/m19_full.py adds
   them), with the form of the lookup arguments (one tree an argument, Q35's) and the piece, which it depends on.
6. The request's time on the card: the witness and the proof, and SP1's compressed proof; over the serving time of a
   reply: for the L40S that of M12's third machine (measured; another machine of the same card), beside the control,
   SP1's smallest compressed proof on this machine over that of M12's third machine (both measured); for the H200 the
   benchmark's (asserted), with no serving run of this project beside it, and the smallest proof here over M16's H200's. The goal: at most 10,000 times serving; B's stop rule (D-025): over
   20,000 times on every card timed.
7. Beside the projections (projected): M16's for a card of the same kind (model/m16_cards.py: the tensor proof from
   the units its bench measured on that card, the work it did not time at the serving run's share, and SP1's own
   part with that machine's smallest proof), in the form these runs prove (one tree a lookup argument, Q35's); and
   item 14's plan at the run's piece (model/item14_plan.py): the arguments, the verifier's gas and the proof's
   bytes. And the CPUs' part of the request: the witness and the host's work inside the card's passes.
8. The GPU-hours: each machine from its creation to its release (the records' MACHINE lines, as the laptop's clock
   read them; derived, not a billed figure), the two records together, against the cap of 10 (the maintainer, 8 Dec
   2026), and each record's machines apart when there are two.

Grades: the times, the memory and the gas are measured; the sums, ratios and multiples derived; the H200's serving
time asserted. No security claim: VERIFIED means that SP1's verifier accepts the proof for the program it names and
that the public values are the claim, C and the sizes. Nothing here compares the speed of two provers or of two
systems; a card's time is set beside serving on a card of the same model only. Only GPT-2 124M (the maintainer's
decision of 8 Dec 2026).

A record holds, for each machine rented, a line `MACHINE card="..." created=... released=... run=...`; one section
`## Card N: NAME` with the lines the card's run saved (the CSV of nvidia-smi's query, the CPUS line, the control's
`RESULT prove`, the CHECK line, and the lines `RESULT card_...`); and one section `## The laptop` with the lines of
`tensor model-root`, `tensor card-sp1-verify` and `tensor model-guest` run on the laptop on the card's files.
"""
import datetime
import importlib.util
import os
import re
import shlex
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
RECORDS = {"L40S": os.path.join(ROOT, "research", "runs", "M20-card.md"),
           "H200": os.path.join(ROOT, "research", "runs", "M21-card.md")}


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


M19 = load("m19_full")
M18, B, V, M13 = M19.M18, M19.B, M19.V, M19.M13
M16 = load("m16_cards")

FULL_T = M19.FULL_T               # 512 + 512 positions
CPUS = 15                         # the CPUs the timed runs are bound to (the exit test of items 14 and 15)
CAP_GPU_HOURS = 10                # items 14 and 15 together (the maintainer, 8 Dec 2026): a limit, not a result
GOAL, LINE = B.GOAL, B.LINE       # 10,000 and 20,000 times serving
SMALLEST = {"prompt": "4", "reply": "5", "weights_bytes": "5944"}   # the smallest proof's RESULT prove line
CARD_WORDS = ("L40S", "H200")
CAPABILITY = {"L40S": "8.9", "H200": "9.0"}
CIRCUIT = "v6.1.0"                # SP1_CIRCUIT_VERSION of sp1-prover 6.10.0, which a proof carries (sp1-findings, H22)
FORM = "one tree an argument (the form the slice's verifier runs since Q35)"


def fields(line):
    """The words of a RESULT line: {"what": its kind, key: value for each key=value}."""
    words = shlex.split(line)
    if len(words) < 2 or words[0] != "RESULT":
        raise ValueError(f"not a RESULT line: {line!r}")
    out = {"what": words[1]}
    for w in words[2:]:
        if "=" in w:
            k, v = w.split("=", 1)
            out[k] = v
    return out


def machines(path):
    """[(card, seconds, run)] from the lines `MACHINE card="..." created=... released=... run=...` of a record."""
    out = []
    with open(path, encoding="utf-8") as f:
        for line in f:
            if not line.startswith("MACHINE "):
                continue
            kv = dict(x.split("=", 1) for x in shlex.split(line)[1:])
            t = [datetime.datetime.strptime(kv[k], "%Y-%m-%dT%H:%M:%SZ") for k in ("created", "released")]
            if t[1] <= t[0]:
                sys.exit(f"{path}: a MACHINE line released before it was created: {line.strip()}")
            out.append((kv["card"], (t[1] - t[0]).total_seconds(), kv["run"]))
    return out


def parse(path):
    """{"card": {...}, "laptop": {...}} from the record's two sections."""
    rec = {"card": None, "laptop": {"guest": [], "public": None, "root": [], "verify": []}}
    where, header = None, None
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            m = re.match(r"## Card (\d+): (.+)$", line)
            if m:
                words = [w for w in CARD_WORDS if w in m.group(2)]
                if len(words) != 1:
                    sys.exit(f"{path}: the section '{line}' names none of the cards {', '.join(CARD_WORDS)}")
                if rec["card"] is not None:
                    sys.exit(f"{path}: two sections of a card; a record holds the run it uses")
                rec["card"] = {"word": words[0], "title": m.group(2).strip(), "lines": [], "smi": None,
                               "cpus": None, "check": []}
                where = "card"
                continue
            if line.startswith("## The laptop"):
                where = "laptop"
                continue
            if line.startswith("## "):
                where = None
                continue
            if where == "card":
                c = rec["card"]
                if line.startswith("CPUS "):
                    c["cpus"] = dict(x.split("=", 1) for x in shlex.split(line)[1:])
                elif line.startswith("CHECK "):
                    c["check"].append(line)
                elif line.startswith("RESULT "):
                    c["lines"].append(fields(line))
                elif line.startswith("name, compute_cap"):
                    header = [h.strip() for h in line.split(",")]
                elif header is not None and c["smi"] is None and line.count(",") == len(header) - 1:
                    c["smi"] = dict(zip(header, (v.strip() for v in line.split(","))))
            elif where == "laptop" and line.startswith("RESULT "):
                x, lap = fields(line), rec["laptop"]
                if x["what"] == "model_guest" and "public_values" in x:
                    if lap["public"] is not None:
                        sys.exit(f"{path}: two lines of the guest's public values")
                    lap["public"] = x
                elif x["what"] == "model_guest":
                    lap["guest"].append(x)
                elif x["what"] == "model_root":
                    lap["root"].append(x)
                elif x["what"] == "card_sp1_verify":
                    lap["verify"].append(x)
    if rec["card"] is None:
        sys.exit(f"{path}: no section `## Card N: NAME`")
    return rec


def one(path, lines, what, **want):
    """The one line of a kind (with the given fields), or exit."""
    got = [x for x in lines if x["what"] == what and all(x.get(k) == v for k, v in want.items())]
    if len(got) != 1:
        sys.exit(f"{path}: {len(got)} lines `RESULT {what}`{' with ' + str(want) if want else ''}; one expected")
    return got[0]


def m19_root():
    """R of the whole weights file in M19's record (`tensor model-root` on the laptop)."""
    rec = M19.parse(M19.DEFAULT_RECORD)
    roots = {r["R"] for r in rec["root"]}
    if len(roots) != 1:
        sys.exit(f"{M19.DEFAULT_RECORD}: R {sorted(roots)}")
    return roots.pop()


def check(rec, path):
    """Exits naming what does not hold; returns the figures of the card's run."""
    fail = lambda why: sys.exit(f"{path}: {why}")       # noqa: E731
    c, lap = rec["card"], rec["laptop"]
    word, lines = c["word"], c["lines"]
    if c["smi"] is None or word not in c["smi"].get("name", "") \
            or c["smi"].get("compute_cap") != CAPABILITY[word]:
        fail(f"no line of nvidia-smi's query naming the {word} with compute capability {CAPABILITY[word]}")
    if c["cpus"] is None or int(c["cpus"]["n"]) != CPUS or len(c["cpus"]["list"].split(",")) != CPUS:
        fail(f"the timed runs were not bound to {CPUS} CPUs")
    if not c["check"] or not c["check"][-1].startswith("CHECK exit=0 "):
        fail("the card's check did not pass, or its line is not in the record: no time of the card is used")
    full = M18.request_file(M19.FULL_REQUEST)
    prove = one(path, lines, "card_prove")
    claim = one(path, lines, "card_claim")
    if (prove["table"], int(prove["T"]), int(prove["P"]), int(prove["R"])) != ("card", FULL_T, FULL_T // 2,
                                                                              FULL_T // 2):
        fail("the full request was not proved with the card's table at 512 + 512 positions")
    if word not in prove["card"]:
        fail(f"the prover's card is not the {word}: {prove['card']}")
    if int(prove["threads"]) != CPUS:
        fail(f"the prover ran on {prove['threads']} threads, not {CPUS}")
    roots = {r["R"] for r in lap["root"]}
    if len(roots) != 1:
        fail(f"the laptop's R: {sorted(roots)}")
    (r_hex,) = roots
    if r_hex != m19_root():
        fail("the laptop's R is not the one of M19's record")
    if lap["root"][-1]["sha256"] != full["commitment"]:
        fail("the weights file's SHA-256 is not the request file's commitment")
    if (claim["accepted"], claim["reply_equal_request"], claim["outputs_equal_crates_model"], claim["R"],
            int(claim["reply_tokens"]), int(claim["piece"])) != ("yes", "yes", "yes", r_hex, len(full["reply"]),
                                                                int(prove["piece"])):
        fail("the card's proof is not accepted, its reply or outputs not the model's, or its R not the file's")
    want = M18.claim_bytes(r_hex, full)
    if int(claim["claim_bytes"]) != len(want):
        fail("the claim's bytes are not of the length SPEC-0001's section 10 gives")
    sp1 = one(path, lines, "card_sp1_prove")
    if (sp1["backend"], sp1["kind"], equal_values(sp1)) != ("cuda", "compressed", "yes"):
        fail("SP1's proof was not a compressed proof made on the card with the claim, C and the sizes or the "
             "description's SHA-256")
    here = one(path, lines, "card_sp1_verify")
    if len(lap["verify"]) != 1:
        fail("no line, or more than one, of SP1's verifier on the laptop")
    there = lap["verify"][0]
    for who, v in (("the card's machine", here), ("the laptop", there)):
        if (v["verdict"], v["kind"], equal_values(v)) != ("VERIFIED", "compressed", "yes") \
                or v["sp1_version"] != CIRCUIT:
            fail(f"SP1 6.10.0's verifier on {who} did not accept the compressed proof with its public values")
        if v["proof_sha256"] != sp1["proof_sha256"]:
            fail(f"SP1's verifier on {who} read another file than the proof made on the card")
    if here["vkey"] != there["vkey"]:
        fail("the verifying key on the card's machine is not the laptop's")
    stages = lap["guest"]
    if [g["stage"] for g in stages] != list(M19.STAGES) or any(g["exit"] != "0" for g in stages) \
            or any(int(g["T"]) != FULL_T for g in stages):
        fail("the guest on the card's proof: not every stage ran with exit code 0")
    if any(int(g["public_values_bytes"]) != 0 for g in stages[:-1]):
        fail("the guest committed values before its last stage")
    if lap["public"] is None:
        fail("no public values of the guest on the laptop")
    described = "description_sha256" in lap["public"]
    if described and lap["public"]["description_sha256"] != M19.description()[0]:
        fail("the description the guest read is not GPT-2 124M's")
    third = (bytes.fromhex(lap["public"]["description_sha256"]) if described
             else b"".join(x.to_bytes(8, "little") for x in M19.SIZES))
    values = want + bytes.fromhex(claim["C"]) + third
    if bytes.fromhex(lap["public"]["public_values"]) != values:
        fail("the guest's public values are not the claim, C and the sizes or the description's SHA-256")
    if int(sp1["public_values_bytes"]) != len(values):
        fail("SP1's public values are not of the length of the claim's, C's and the sizes' or the description's")
    small = [float(x["prove_s"]) for x in lines if x["what"] == "prove" and all(x.get(k) == v for k, v in SMALLEST.items())]
    if len(small) > 1:
        fail("more than one smallest proof")
    reported = int(stages[-1]["gas"])
    input_bytes = int(prove["proof_bytes"]) + len(want) + (M19.description()[1] if described else 8 * len(M19.SIZES))
    return {"word": word, "prove": prove, "claim": claim, "sp1": sp1, "verify": there,
            "witness": [x for x in lines if x["what"] == "card_witness"],
            "phases": [x for x in lines if x["what"] == "card_phase"],
            "host": [x for x in lines if x["what"] == "card_host"],
            "smallest": small[0] if small else None,
            "gas": (reported, reported + input_bytes * V.omitted_per_byte()), "stages": stages}


def equal_values(line):
    """Whether SP1's prover or verifier found the public values as expected: the claim, C and the sizes (the key
    of milestones M20 to M27) or the description's SHA-256 (milestone M28 on)."""
    return line.get("public_values_equal_claim_C_description", line.get("public_values_equal_claim_C_sizes"))


def serving(word):
    """(GPU-seconds a reply of GPT-2 124M on 512 + 512 tokens, how it is known) on the card."""
    if word == "L40S":
        return M13.machine3()["gpt2"][1], "measured, M12's third machine, another machine with an L40S"
    return B.SERVING_H200["gpt2"], "asserted: the inference-proofs benchmark, release v1.0, 4 Dec 2026; not reproduced"


def control(word, small):
    """(ratio or None, sentence): SP1's smallest proof here over that of M12's third machine, for the L40S."""
    if word != "L40S":
        if small is None:
            return None, "NO CONTROL: no smallest proof was made on this machine"
        m16 = M16.parse(M16.DEFAULT_RECORD)[word]["smallest"]
        return None, (f"the control: SP1's smallest compressed proof took {small:.3f} s on this machine, "
                      f"{small / m16:.3f} times the {m16:.3f} s of M16's {word} (both measured), whose units M16's "
                      f"projection takes; the serving time is the benchmark's (asserted), of a machine this project did "
                      f"not run, so no serving run of this project is set beside this {word}")
    base = B.smallest_proof()
    if small is None:
        return None, "NO CONTROL: no smallest proof was made on this machine"
    ratio = small / base
    m16 = M16.parse(M16.DEFAULT_RECORD)[word]["smallest"]
    return ratio, (f"the control: SP1's smallest compressed proof took {small:.3f} s on this machine, {ratio:.3f} "
                   f"times the {base:.3f} s of M12's third machine, whose serving time the multiple divides by (both "
                   f"measured; the multiple is not changed by it), and {small / m16:.3f} times the {m16:.3f} s of "
                   f"M16's {word}, whose units M16's projection takes")


def figures(f):
    """The request's seconds on the card, SP1's part and the multiple of serving."""
    request = float(f["prove"]["request_s"])
    sp1 = float(f["sp1"]["prove_s"])
    b, how = serving(f["word"])
    return {"request": request, "sp1": sp1, "total": request + sp1, "serving": b, "serving_how": how,
            "multiple": (request + sp1) / b}


def projected(word, piece):
    """The projections beside a card's run (projected): M16's for GPT-2 124M on a card of this kind, in the form of
    one tree a lookup argument (model/m16_cards.py, its record's card of that kind), and item 14's plan at `piece`
    (model/item14_plan.py, through model/m19_full.py)."""
    base = M16.baseline()
    card = M16.parse(M16.DEFAULT_RECORD)[word]
    M16.require(M16.DEFAULT_RECORD, word, card)
    parts = M16.project(base, "gpt2", word, M16.unit_times(card), M16.gemm_rate(card, "gpt2"))
    tensor = sum(m + n for _, m, n in parts)
    sp1, _, _ = M16.sp1_part(base, "gpt2", word, card)
    b, _ = base["serving"][word, "gpt2"]
    plan, _ = M19.projection(piece)
    return {"tensor": tensor, "sp1": sp1, "multiple": (tensor + sp1) / b, "plan": plan}


def ledger(paths=()):
    """[(record, card, seconds, run)] of every machine of the records given and of both records there are."""
    out, seen = [], set()
    for path in list(paths) + list(RECORDS.values()):
        real = os.path.realpath(path)
        if real in seen or not os.path.exists(path):
            continue
        seen.add(real)
        out += [(os.path.relpath(path, ROOT),) + m for m in machines(path)]
    return out


def print_ledger(extra=None, paths=()):
    rented = ledger(paths)
    used = sum(s for _, _, s, _ in rented) / 3600
    parts = "; ".join(f"{card} {s / 3600:.3f} ({run}, {rec})" for rec, card, s, run in rented) or "none yet"
    each = {}
    for rec, _, s, _ in rented:
        each[rec] = each.get(rec, 0) + s / 3600
    records = f" ({', '.join(f'{rec} {h:.3f}' for rec, h in each.items())})" if len(each) > 1 else ""
    print(f"== GPU-hours of items 14 and 15 (derived from the records' MACHINE lines: each machine from its creation "
          f"to its release, as the laptop's clock read them; not a billed figure): {parts}; in all {used:.3f} of the "
          f"cap of {CAP_GPU_HOURS}{records}")
    if extra is not None:
        fits = used + extra <= CAP_GPU_HOURS
        print(f"   the next rental, {extra:.2f} GPU-hours expected: {used + extra:.3f} in all, "
              f"{'within' if fits else 'OVER'} the cap of {CAP_GPU_HOURS}")
        return fits
    return True


def report(path):
    rec = parse(path)
    f = check(rec, path)
    x = figures(f)
    p, c = f["prove"], rec["card"]
    print(f"== {os.path.relpath(path, ROOT)}: {c['smi']['name']}, compute capability {c['smi']['compute_cap']}, "
          f"{c['smi'].get('memory.total [MiB]', '?')} of memory; {CPUS} CPUs ({c['cpus'].get('model', '?')}); "
          f"the card's check passed")
    print(f"   the full request, {FULL_T} positions at a piece of 2^{p['piece']}: {p['arguments']} lookup arguments, "
          f"{p['cut_sumchecks']} sumchecks of cut domains; the reply the request file's, accepted natively for R, "
          f"SP1's compressed proof VERIFIED on the card's machine and on the laptop (SP1 6.10.0, its circuit version "
          f"{f['verify']['sp1_version']}), "
          f"its public values the claim, C and the sizes")
    print("   the witness (measured, on the CPUs): "
          + "; ".join(f"{w['part']} {float(w['seconds']):.3f} s" for w in f["witness"])
          + f"; in all {float(p['witness_s']):.3f} s")
    print("   the proof by phase (measured): " + "; ".join(f"{q['phase']} {float(q['seconds']):.3f} s"
                                                         for q in f["phases"])
          + f"; in all {float(p['proof_s']):.3f} s")
    if f["host"]:
        print("   of which on the host, in the card's passes (measured): "
              + "; ".join(f"{h['part']} {float(h['seconds']):.3f} s" for h in f["host"]))
    print(f"   R's commitment, once per model, {float(p['commit_R_s']):.3f} s and its values {float(p['R_values_s']):.3f} "
          f"s (not part of a request); the verifier natively {float(p['verify_native_s']):.3f} s; the proof "
          f"{int(p['proof_bytes']):,d} bytes; the card's peak {float(p['card_peak_MB']):,.0f} MB of "
          f"{float(p['card_memory_MB']):,.0f} MB; the process's peak {float(p['peak_rss_MB']):,.1f} MB")
    reported, total = f["gas"]
    print(f"   the verifier's gas in SP1's executor on the laptop (measured): {reported:,d} reported, {total:,.0f} with "
          f"the input rows SP1's report leaves out (derived), with the lookup arguments in {FORM}, at a piece of "
          f"2^{p['piece']}: {total / V.BANDS[0]:.2f} of D-024's line ({V.sci(V.BANDS[0])} PGU) in this form and at "
          f"this piece")
    cpu = float(p["witness_s"]) + sum(float(h["seconds"]) for h in f["host"])
    print(f"   on the CPUs (measured, their sum derived): the witness and the host's work inside the card's passes, "
          f"{cpu:.3f} s, {cpu / x['request'] * 100:.1f} % of the witness and the proof; the rest, "
          f"{x['request'] - cpu:.3f} s, the card's work and what waits for it, with the CPUs' work that the passes "
          f"do not time apart (the products' sumchecks among it)")
    pr = projected(f["word"], int(p["piece"]))
    plan = pr["plan"]
    print(f"   beside item 14's plan at 2^{p['piece']} (model/item14_plan.py, projected): {plan['arguments']} lookup "
          f"arguments, {int(p['arguments'])} here; the verifier's gas {plan['gas']:,.0f} PGU, {total / plan['gas']:.2f} "
          f"times it here with the input rows; the proof {plan['bytes']:,d} bytes, {int(p['proof_bytes']) / plan['bytes']:.2f} "
          f"times it here")
    print(f"   beside M16's projection for this card, one tree a lookup argument (model/m16_cards.py, projected): the "
          f"tensor proof {pr['tensor']:.2f} s, SP1's own part {pr['sp1']:.2f} s, {pr['multiple']:,.0f} times serving; "
          f"here {x['request'] / pr['tensor']:.1f}, {x['sp1'] / pr['sp1']:.2f} and {x['multiple'] / pr['multiple']:.1f} "
          f"times those")
    print(f"   SP1's compressed proof of it on the card (measured): {x['sp1']:.3f} s, its key's set-up "
          f"{float(f['sp1']['setup_s']):.3f} s once per program; {x['sp1'] / x['total'] * 100:.1f} % of the request's "
          f"time")
    print(f"   {control(f['word'], f['smallest'])[1]}")
    print(f"-- the request on this {f['word']}: the witness and the proof {x['request']:.3f} s, and SP1's part "
          f"{x['sp1']:.3f} s: {x['total']:.3f} s; serving {x['serving']:.6f} GPU-seconds a reply ({x['serving_how']}); "
          f"{x['multiple']:,.0f} times serving (derived), {'within' if x['multiple'] <= GOAL else 'over'} the goal of "
          f"{GOAL:,d}")
    return f["word"], x["multiple"]


def main(argv):
    if argv[:1] == ["--next"]:
        if len(argv) != 2:
            sys.exit("usage: python3 -I model/m20_card.py --next HOURS")
        return 0 if print_ledger(float(argv[1])) else 1
    if any(a.startswith("-") for a in argv):
        sys.exit("usage: python3 -I model/m20_card.py [RECORD ...] | --next HOURS")
    paths = argv or [p for p in RECORDS.values() if os.path.exists(p)]
    if not paths:
        print(f"== no record of a card yet ({', '.join(os.path.relpath(p, ROOT) for p in RECORDS.values())})")
        for word in CARD_WORDS:
            b, how = serving(word)
            print(f"   the {word}: serving {b:.6f} GPU-seconds a reply ({how}); the goal, {GOAL:,d} times, is "
                  f"{GOAL * b:,.1f} s a request; B's stop rule, over {LINE:,d} times, {LINE * b:,.1f} s")
        print_ledger()
        return 0
    multiples = {}
    for path in paths:
        if not os.path.exists(path):
            sys.exit(f"no record at {path}")
        word, m = report(path)
        if word in multiples:
            sys.exit(f"two records of the {word}")
        multiples[word] = m
    over = all(v > LINE for v in multiples.values())
    print(f"== B's stop rule (D-025), GPT-2 124M over {LINE:,d} times serving on every card timed: "
          f"{'met' if over else 'not met'} on the cards timed so far ("
          + "; ".join(f"the {w} {v:,.0f} times" for w, v in multiples.items()) + ")")
    print_ledger(paths=paths)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
