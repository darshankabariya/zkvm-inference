#!/usr/bin/env python3
"""Figures derived from runs of the checked guest (milestone M3): the integer GPT-2 of SPEC-0003
inside SP1's executor with every matrix product taken from a hint and checked by a random
projection (design 2, specs/SPEC-0002-checked-matmul.md).

Run: python3 -I model/m3_checked.py [file]            figures of the recorded runs
     python3 -I model/m3_checked.py --project [file]  the request of 512 + 512 tokens projected from
                                                      the first run in mode checked of the file

Nothing measured is typed in here. The measured inputs are read from a file, by default the
recorded transcript research/runs/M3-exit-test.md; the file may also be the output of
scripts/m3-exit-test.sh (at commit cc8f146) alone, which calls this script on its own output. They are the lines that
crates/sp1 prints about one execution (RESULT, REGION, OPCODE, SYSCALL, CHECKED) and the memory
lines of /usr/bin/time. "measured" marks a value copied from the file; "derived" marks arithmetic
done here; "projected" marks a rate of one run applied to a request that was not run, or a rate
of another milestone applied to this run (grades: README.md).

Counts that follow from the dimensions of GPT-2 124M come from model/designs.py; the parsing of a
run file, and the figures of the plain guest of milestone M2, from model/m2_guest.py; the rates of
the M0 run from model/m0_sp1.py. Each is imported, not copied.

ONE MULTIPLY-ACCUMULATE OF THE CHECK is one term of one sum of a check, taken with both of the
two challenge vectors: one integer (an int8 weight, or a 32-bit word that holds a hinted result or
an operand) multiplied by two field elements, each product added to its own running sum. It is the
unit that SPEC-0002 and model/designs.py count. One field multiplication is half of it.

What it prints, for the run it analyses (the first run in mode checked of the file, which in the
recorded transcript is the exit test's request of 16 + 16 tokens):
- the request: hinted values, challenges and multiply-accumulates, from the dimensions, and the
  same counts as the native run of the check reported them;
- cycles and prover gas, beside mode plain on the same request;
- where the cycles go;
- cycles per multiply-accumulate: the pass over the weight matrices, the per-token sums, the
  attention checks; cycles per hinted value and per challenge;
- cycles per nonlinear value outside checks, hashing and loading (open question Q1);
- what binding weights and hints by SHA-256 costs in cycles and in prover gas (decision P-8);
- the request of 512 + 512 tokens projected from this run, and, if the file has that run, the
  same figures measured on it;
- every execution of the file with its wall time and memory.
`recorded_rates` hands the rates to model/designs.py.
"""

import importlib.util
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
DEFAULT_TRANSCRIPT = os.path.join(HERE, "..", "research", "runs", "M3-exit-test.md")
GB = 1e9
FULL = (512, 512)               # the request of the yardstick
STOP_RULE_CYCLES = 2.6e11       # plan/BUILD-PLAN.md, stop rule of M3: ten times the estimate
TWO_HOURS_S = 2 * 3600

# SP1 6.10.0, crates/zkvm/entrypoint/build.rs at commit d83ed91: the defaults of the memory of a
# guest (SP1_ZKVM_MAX_MEMORY) and of the part of it that holds the input (SP1_ZKVM_INPUT_REGION_SIZE).
SP1_GUEST_MEMORY_BYTES = 1 << 37
SP1_INPUT_REGION_BYTES = 1 << 34

# The seven kinds of matrix product (SPEC-0003, section 7): number, suffix of the regions of the
# cycle tracker, what the check of one is.
KINDS = [
    (1, "1-attn", "query-key-value matrix"),
    (2, "2-scores", "attention scores"),
    (3, "3-mix", "attention weights x values"),
    (4, "4-proj", "attention projection"),
    (5, "5-fc", "first MLP matrix"),
    (6, "6-mlp-proj", "second MLP matrix"),
    (7, "7-head", "output head"),
]
LINEAR = (1, 4, 5, 6, 7)        # an int8 matrix times activations
# The stretches between two products, with what each holds and what its cost grows with.
OTHER = [
    ("other-embedding", "embedding, first LayerNorm, quantise", "positions"),
    ("other-after-1-attn", "requantise queries, keys and values; clamp", "positions"),
    ("other-after-2-scores", "requantise scores, exp table, normalise (softmax)", "pairs"),
    ("other-after-3-mix", "collect the heads; quantise the attention output", "positions"),
    ("other-after-4-proj", "requantise, residual add, LayerNorm, quantise", "positions"),
    ("other-after-5-fc", "requantise, GELU table, quantise", "positions"),
    ("other-after-6-mlp-proj", "requantise, residual add, next LayerNorm, quantise", "positions"),
    ("other-after-7-head", "requantise the logits", "logits"),
]


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def is_checked(run):
    return run.get("mode") == "checked" and run.get("gas") != "off"


def figures(run, designs):
    """Everything derived from one execution in mode checked."""
    prompt, reply = int(run["prompt"]), int(run["reply"])
    g = designs.gpt2(prompt, reply)
    regions = run["regions"]
    cycles, gas = int(run["cycles"]), int(run["gas"])
    if sum(run["opcodes"].values()) != cycles:
        sys.exit("the opcode lines do not add up to the cycle count")
    missing = [f"product-{name}" for _, name, _ in KINDS if f"product-{name}" not in regions]
    if missing:
        sys.exit(f"no REGION line for {missing} (the host needs the feature profiling of sp1-sdk)")

    def c(name):
        return regions.get(name, (0, 0))[0]

    product = {k: c(f"product-{name}") for k, name, _ in KINDS}
    take = {k: c(f"take-{name}") for k, name, _ in KINDS}
    challenges = {k: c(f"challenges-{name}") for k, name, _ in KINDS}
    weight_pass = {k: c(f"weight-pass-{name}") for k, name, _ in KINDS if k in LINEAR}
    # What is left of a product region: the sums over hinted values and operands, the comparisons.
    sums = {k: product[k] - take[k] - challenges[k] - weight_pass.get(k, 0) for k, _, _ in KINDS}

    hints_bytes = int(run["hints_bytes"])
    counted = run.get("checked")
    expected = {"hints": g["hinted"], "challenges": g["challenge_pairs"], "weight_pass": g["weight_pass_macs"],
                "linear_rows": g["per_token_macs"], "attention": g["attention_macs"]}
    if counted is not None and counted != expected:
        sys.exit(f"the counts of the native check {counted} are not those of the dimensions {expected}")
    if hints_bytes != 4 * g["hinted"]:
        sys.exit("the hints of the run are not those of the request")

    hash_w, load_w = c("hash-weights"), c("load-weights")
    hash_h, seed, digest = c("hash-hints"), c("derive-seed"), c("logits-digest")
    argmax, commit, forward = c("argmax"), c("commit"), c("forward")
    in_products = sum(product.values())
    other = {name: c(name) for name, _, _ in OTHER}
    between = forward - in_products - sum(other.values())
    startup = cycles - forward - hash_w - load_w - hash_h - seed - digest - argmax - commit
    outside = cycles - in_products - hash_w - load_w - hash_h - digest
    rows = sum(sums[k] for k in LINEAR)
    rates = {
        "weight_pass": sum(weight_pass.values()) / g["weight_pass_macs"],
        "linear_rows": rows / g["per_token_macs"],
        "attention": (sums[2] + sums[3]) / g["attention_macs"],
        "scores": sums[2] / (g["attention_macs"] / 2),
        "mix": sums[3] / (g["attention_macs"] / 2),
        "challenge_pair": sum(challenges.values()) / g["challenge_pairs"],
        "hash_byte": hash_h / hints_bytes,
        "take_value": sum(take.values()) / g["hinted"],
        "per_value": outside / g["values"],
    }
    rates["hint_value"] = 4 * rates["hash_byte"] + rates["take_value"]
    return {"run": run, "prompt": prompt, "reply": reply, "g": g, "cycles": cycles, "gas": gas,
            "product": product, "take": take, "challenges": challenges, "weight_pass": weight_pass, "sums": sums,
            "hash_w": hash_w, "load_w": load_w, "hash_h": hash_h, "seed": seed, "digest": digest,
            "argmax": argmax, "commit": commit, "forward": forward, "in_products": in_products, "other": other,
            "between": between, "startup": startup, "outside": outside, "rates": rates,
            "hints_bytes": hints_bytes, "weights_bytes": int(run["weights_bytes"]), "counted": counted,
            "wall": float(run["wall_s"])}


def project(f, designs, prompt, reply):
    """The cycles of a request of `prompt` + `reply` tokens in mode checked, from the rates of the
    run `f`: the checks and the hints by their counts; the forward pass outside the products
    stretch by stretch, each scaled by what it grows with; what does not depend on the request
    as measured. Without the test aid (the digest of the logits)."""
    g, src, r = designs.gpt2(prompt, reply), f["g"], f["rates"]
    scale = {"positions": g["positions"] / src["positions"], "pairs": g["pairs"] / src["pairs"],
             "logits": g["logits"] / src["logits"]}
    parts = {
        "the pass over the weight matrices": f["g"]["weight_pass_macs"] * r["weight_pass"],
        "the per-token sums of the checks": g["per_token_macs"] * r["linear_rows"],
        "the attention checks": g["attention_macs"] * r["attention"],
        "deriving the challenges": g["challenge_pairs"] * r["challenge_pair"],
        "hashing the hints": 4 * g["hinted"] * r["hash_byte"],
        "copying the hints": g["hinted"] * r["take_value"],
        "hashing and loading the weights": f["hash_w"] + f["load_w"],
        "forward pass outside the products": sum(f["other"][name] * scale[d] for name, _, d in OTHER)
                                             + f["between"] * scale["positions"],
        "arg-max": f["argmax"] * scale["logits"],
        "start-up, seed, commit, exit": f["startup"] + f["seed"] + f["commit"],
    }
    return g, parts, sum(parts.values()), f["digest"] * scale["logits"]


def print_request(f):
    g, prompt, reply = f["g"], f["prompt"], f["reply"]
    print(f"== the request of {prompt} + {reply} tokens in mode checked: counts from the dimensions of GPT-2 124M "
          f"(derived, model/designs.py)")
    print(f"   positions: {g['positions']}; positions with the output head: {reply}; attention pairs per head and "
          f"block: {g['pairs']:,d}")
    print(f"   hinted values, the results of every matrix product: {g['hinted']:,d} = {4 * g['hinted']:,d} bytes as "
          f"int32")
    print(f"   pairs of challenges: {g['challenge_pairs']:,d}")
    print("   multiply-accumulates of the check, each one term of a sum taken with both challenges:")
    print(f"     the pass over the weight matrices, once per matrix: {g['weight_pass_macs']:>15,d}   (rows x inputs "
          f"of every int8 matrix: an int8 weight x two field elements)")
    print(f"     the per-token sums of products 1, 4, 5, 6, 7:       {g['per_token_macs']:>15,d}   (per position and "
          f"matrix one term per result and one per input: a 32-bit word x two field elements)")
    print(f"     the two attention checks:                           {g['attention_macs']:>15,d}   (per head and "
          f"check 2 x positions x 64 + pairs)")
    total = g["weight_pass_macs"] + g["per_token_macs"] + g["attention_macs"]
    print(f"     together: {total:,d}, against {g['macs']:,d} integer multiply-adds for computing the products "
          f"(design 1): {g['macs'] / total:.1f} times fewer")
    if f["counted"] is not None:
        print("   the native run of the check counted the same hints, challenges and multiply-accumulates as it "
              "made them (measured: the CHECKED line; this script stops if they differ)")
    print(f"   nonlinear values, as model/designs.py counts them: {g['values']:,d}")


def report(path):
    m2, designs, m0 = load("m2_guest"), load("designs"), load("m0_sp1")
    every, timed = m2.parse(path)
    checked = [r for r in every if is_checked(r)]
    if not checked:
        sys.exit(f"{path}: no RESULT line of an execution in mode checked with gas estimation on")
    f = figures(checked[0], designs)        # the first run in mode checked is the one analysed
    g, r, cycles, gas = f["g"], f["rates"], f["cycles"], f["gas"]
    prompt, reply = f["prompt"], f["reply"]
    print_request(f)

    # ---- the run, beside mode plain ----
    print(f"== the run (measured): {cycles:,d} cycles, {gas:,d} PGU; prompt {prompt}, reply {reply}, weights file "
          f"{f['weights_bytes']:,d} bytes, hints {f['hints_bytes']:,d} bytes, {f['run']['checks_passed']} checks "
          f"against the native forward pass passed")
    print(f"   PGU per cycle of the whole run: {gas / cycles:.3f} (derived)")
    plain = m2.recorded()
    same = (plain["prompt"], plain["reply"]) == (prompt, reply)
    if same:
        print(f"   mode plain on the same request, the guest of milestone M2 (measured, "
              f"research/runs/M2-exit-test.md): {plain['cycles']:,d} cycles, {plain['gas']:,d} PGU, "
              f"{plain['gas'] / plain['cycles']:.3f} PGU per cycle")
        print(f"   plain over checked: {plain['cycles'] / cycles:.2f} times the cycles, {plain['gas'] / gas:.2f} times "
              f"the PGU (derived). A cycle of mode checked is reported at more gas than one of mode plain (the two "
              f"figures above). Why was not measured: SP1 reports gas for a whole run only. What this file shows is "
              f"the figure for the rest of the run without its hashes, under the cost of binding below; that "
              f"SHA-256 rows and multiplications are the cause is an explanation that fits it, not a measurement")
    here = [x for x in every if x.get("mode") == "plain" and x.get("gas") != "off"
            and (int(x["prompt"]), int(x["reply"])) == (prompt, reply)]
    # The file may hold the same run more than once (the exit test of M2 runs again inside the test
    # suite): one line per pair of counts, with the number of runs that gave it.
    seen = {}
    for x in here:
        seen[(int(x["cycles"]), int(x["gas"]))] = seen.get((int(x["cycles"]), int(x["gas"])), 0) + 1
    for (c, pgu), n in seen.items():
        runs = "one run in this file" if n == 1 else f"{n} runs in this file, the same counts in each"
        print(f"   mode plain on the same request with the guest of this milestone, same program as the checked run "
              f"(measured, {runs}): {c:,d} cycles, {pgu:,d} PGU; plain over checked "
              f"{c / cycles:.2f} times the cycles, {pgu / gas:.2f} times the PGU (derived)")

    # ---- where the cycles go ----
    print("== where the cycles of the run go (regions measured; shares, sums and differences derived)")

    def line(label, c, note="", indent=3):
        print(f"{' ' * indent}{label:<{61 - indent}} {c:>15,d}  {100.0 * c / cycles:7.3f} %{note}")

    line("the checks of the matrix products (the seven product regions)", f["in_products"])
    line("the pass over the weight matrices, once per matrix", sum(f["weight_pass"].values()), indent=6)
    line("the per-token sums of products 1, 4, 5, 6, 7", sum(f["sums"][k] for k in LINEAR), indent=6)
    line("the attention checks: scores", f["sums"][2], indent=6)
    line("the attention checks: mix", f["sums"][3], indent=6)
    line("deriving the challenge vectors", sum(f["challenges"].values()), indent=6)
    line("copying the hinted values into the outputs", sum(f["take"].values()), indent=6)
    line("SHA-256 of the hints", f["hash_h"], f"   {r['hash_byte']:.3f} cycles per byte")
    line("SHA-256 of the weights file", f["hash_w"], f"   {f['hash_w'] / f['weights_bytes']:.3f} cycles per byte")
    line("loading the weights file: validity rules, int32 arrays", f["load_w"])
    line("forward pass outside the products", sum(f["other"].values()) + f["between"])
    for name, what, _ in OTHER:
        calls = f["run"]["regions"].get(name, (0, 0))[1]
        line(what, f["other"][name], f"   (entered {calls} times)", indent=6)
    line("between the markers of neighbouring regions", f["between"], indent=6)
    line("arg-max at the reply positions", f["argmax"])
    line("test aid: SHA-256 of the logits", f["digest"])
    line("the seed of the challenges", f["seed"])
    line("committing the public values", f["commit"])
    line("everything else: start-up, reading the input, exit", f["startup"])
    empty = f["run"]["regions"].get("empty", (0, 0))[0]
    marked = sum(n for name, (_, n) in f["run"]["regions"].items()
                 if name.startswith(("product-", "take-", "challenges-", "weight-pass-")))
    print(f"   each region includes the instructions between its two markers that are not its work: an empty "
          f"region has {empty} cycles (measured), and the product regions with their parts were entered "
          f"{marked:,d} times, about {marked * empty:,d} such cycles (derived)")

    # ---- per multiply-accumulate ----
    print("== cycles per multiply-accumulate of the check (derived: measured cycles over counts from the dimensions)")
    print("   one multiply-accumulate is one term of a sum with both challenges: an integer times two field "
          "elements. One field multiplication with its addition is half of each figure")
    wp_c = sum(f["weight_pass"].values())
    print(f"   the pass over the weight matrices (int8 weight x field): {wp_c:,d} cycles (the weight-pass regions) "
          f"over {g['weight_pass_macs']:,d} = {r['weight_pass']:.3f}")
    print(f"   {'#':>4}  {'matrix':<24} {'weight pass, cycles':>20} {'multiply-accumulates':>21} {'each':>7}   "
          f"{'per-token sums, cycles':>23} {'multiply-accumulates':>21} {'each':>7}")
    for k, name, label in KINDS:
        if k in LINEAR:
            wm, pm = g["weight_macs_by_product"][k], g["per_token_macs_by_product"][k]
            print(f"   {k:>4}  {label:<24} {f['weight_pass'][k]:>20,d} {wm:>21,d} {f['weight_pass'][k] / wm:>7.3f}   "
                  f"{f['sums'][k]:>23,d} {pm:>21,d} {f['sums'][k] / pm:>7.3f}")
    rows_c = sum(f["sums"][k] for k in LINEAR)
    print(f"   the per-token sums (32-bit word x field: a hinted result, or an activation of up to 14 bits; both are "
          f"held in 32-bit words and summed by one loop, so there is one figure for the two): {rows_c:,d} cycles "
          f"(the product regions 1, 4, 5, 6, 7 less their weight pass, challenges and copying) over "
          f"{g['per_token_macs']:,d} = {r['linear_rows']:.3f}")
    half = g["attention_macs"] // 2
    print(f"   the scores check: {f['sums'][2]:,d} cycles (the region product-2-scores less its challenges and "
          f"copying) over {half:,d} = {r['scores']:.3f}; the mix check: {f['sums'][3]:,d} over {half:,d} = "
          f"{r['mix']:.3f}; the two together {r['attention']:.3f}")
    print(f"   of the multiply-accumulates of an attention check, {100.0 * 4 * g['positions'] * 64 / (4 * g['positions'] * 64 + 2 * g['pairs']):.1f} % "
          f"are per position (64 per position twice) and the rest per attention pair; the running sum of the scores "
          f"check is reduced at every step, which the other sums are not")
    all_macs = g["weight_pass_macs"] + g["per_token_macs"] + g["attention_macs"]
    all_c = wp_c + rows_c + f["sums"][2] + f["sums"][3]
    print(f"   all sums of the checks: {all_c:,d} cycles over {all_macs:,d} multiply-accumulates = {all_c / all_macs:.3f}; "
          f"with the challenges and the copying of the hints, the seven product regions: "
          f"{f['in_products'] / all_macs:.3f}")
    print(f"   model/designs.py assumed {designs.GUESS_INSTR_PER_FIELD_MAC} instructions per multiply-accumulate before "
          f"this milestone; the M0 spike measured 19 for an int8 with two field elements on a toy loop")
    print(f"   deriving the challenges: {sum(f['challenges'].values()):,d} cycles over {g['challenge_pairs']:,d} pairs = "
          f"{r['challenge_pair']:.1f} per pair; one SHA-256 of a 40-byte message gives four entries of one of the "
          f"two vectors, so four pairs take two such hashes")
    print(f"   copying the hints: {sum(f['take'].values()):,d} cycles over {g['hinted']:,d} values = "
          f"{r['take_value']:.3f} per value")

    # ---- Q1 ----
    print("== cycles outside checks, hashing and loading, per nonlinear value (open question Q1)")
    print(f"   {cycles:,d} - {f['in_products']:,d} (the product regions: checks, challenges, copying) - "
          f"{f['hash_w']:,d} (weights hash) - {f['hash_h']:,d} (hash of the hints) - {f['digest']:,d} (hash of the "
          f"logits, a test aid) - {f['load_w']:,d} (loading) = {f['outside']:,d} cycles")
    print(f"   over {g['values']:,d} nonlinear values (the count of model/designs.py) = {r['per_value']:.2f} cycles "
          f"per nonlinear value (derived)")
    if same:
        print(f"   the plain guest of milestone M2 gave {plain['outside_per_value']:.2f} on the same request: the same "
              f"source, compiled a second time for another implementation of the products")
    drivers = {"positions": g["values_per_position"] * g["positions"],
               "pairs": g["values_per_pair"] * g["pairs"], "logits": g["logits"]}
    for driver, label in (("positions", "per position"), ("pairs", "per attention pair"), ("logits", "per logit")):
        part = sum(f["other"][name] for name, _, d in OTHER if d == driver)
        extra = f["argmax"] if driver == "logits" else 0
        note = " (with the arg-max)" if extra else ""
        print(f"   stretches whose cost grows {label}: {part + extra:,d} cycles{note} over {drivers[driver]:,d} values "
              f"counted {label} = {(part + extra) / drivers[driver]:.2f} cycles per value (derived)")
    print(f"   model/designs.py assumed {designs.INSTR_PER_VALUE[0]} to {designs.INSTR_PER_VALUE[-1]} instructions per "
          f"nonlinear value before this milestone")

    # ---- binding by SHA-256 (P-8, Q3) ----
    print_binding(f, m0)

    # ---- the guess before, the projection, the full request ----
    guess = designs.guesses_gpt2(prompt, reply)
    low, high = (sum(guess.values()) + v * g["values"] for v in designs.INSTR_PER_VALUE[1:])
    without_aid = cycles - f["digest"]
    print(f"== against the guesses model/designs.py held before this milestone, for this request (estimate): "
          f"{low:.2e} to {high:.2e} cycles, with no term for hashing the weights or for the challenges; the run "
          f"without the test aid is {without_aid:,d} cycles, {without_aid / low:.2f} and {without_aid / high:.2f} "
          f"times those")
    full = [x for x in checked[1:] if (int(x["prompt"]), int(x["reply"])) == FULL]
    print_projection(f, designs, m2, [figures(x, designs) for x in full[:1]])
    print_runs(every, timed, m2)


def print_binding(f, m0):
    cycles, gas, r = f["cycles"], f["gas"], f["rates"]
    m0r = m0.recorded_rates()
    per_byte_gas = m0r["hash_gas_per_byte"]
    logits_bytes = 4 * f["g"]["logits"]
    print("== what binding the weights and the hints by SHA-256 costs (decision P-8 is pending: this is the working "
          "choice, measured, not a decision)")
    print(f"   {'hashed':<28} {'bytes':>13} {'cycles (measured)':>18} {'share':>8} {'PGU (projected)':>16} {'share':>8}")
    rows = (("the hints", f["hints_bytes"], f["hash_h"]), ("the weights file", f["weights_bytes"], f["hash_w"]),
            ("the logits (test aid)", logits_bytes, f["digest"]))
    for label, nbytes, c in rows:
        pgu = nbytes * per_byte_gas
        print(f"   {label:<28} {nbytes:>13,d} {c:>18,d} {100.0 * c / cycles:>7.2f}% {pgu:>16.3e} {100.0 * pgu / gas:>7.2f}%")
    bound = f["hints_bytes"] + f["weights_bytes"]
    bound_c, bound_pgu = f["hash_h"] + f["hash_w"], bound * per_byte_gas
    print(f"   hints and weights together: {bound_c:,d} cycles, {100.0 * bound_c / cycles:.2f} % of the run (measured, "
          f"share derived), and {bound_pgu:.3e} PGU, {100.0 * bound_pgu / gas:.2f} % of the PGU the run reported "
          f"(projected: the {per_byte_gas:.3f} PGU per byte of SHA-256 derived from the M0 run; SP1 reports gas "
          f"for a whole run only)")
    print(f"   SHA-256 in this guest: {r['hash_byte']:.3f} cycles per byte of hints, as the M0 run gave "
          f"({m0r['hash_cycles_per_byte']:.3f}); SHA_COMPRESS calls of the run: "
          f"{f['run']['syscalls'].get('SHA_COMPRESS', 0):,d} (measured)")
    rest = (gas - (bound + logits_bytes) * per_byte_gas) / (cycles - bound_c - f["digest"])
    print(f"   the rest of the run, without the three hashes: {rest:.3f} PGU per cycle (derived from the reported gas "
          f"and the projected gas of the hashes)")


def print_projection(f, designs, m2, others):
    prompt, reply, cycles = f["prompt"], f["reply"], f["cycles"]
    g, parts, total, aid = project(f, designs, *FULL)
    plain = m2.recorded()
    rate = cycles / f["wall"]
    if (prompt, reply) != FULL:
        print(f"== the request of {FULL[0]} + {FULL[1]} tokens in mode checked, projected from this run of "
              f"{prompt} + {reply} (projected)")
        for label, c in parts.items():
            print(f"   {label:<38} {c:>18,.0f}  {100.0 * c / total:6.2f} %")
        print(f"   total: {total:.3e} cycles without the test aid; hashing the logits would add {aid:.2e}: "
              f"{total + aid:.3e} as the guest runs")
        print("   assumptions: the cycles per multiply-accumulate, per hinted value and per challenge do not depend on "
              "the length of the request; each stretch outside the products grows with the positions, the attention "
              "pairs or the logits alone")
        print(f"   executor time at the rate of this run, {rate:.2e} cycles per second: {(total + aid) / rate:.0f} s = "
              f"{(total + aid) / rate / 60:.1f} minutes; the two-hour limit of plan/BUILD-PLAN.md is "
              f"{TWO_HOURS_S * rate:.1e} cycles at that rate")
        print(f"   stop rule of M3: {STOP_RULE_CYCLES:.1e} cycles; the projection is {(total + aid) / STOP_RULE_CYCLES:.3f} "
              f"times that")
    hints, weights = 4 * g["hinted"], f["weights_bytes"]
    print(f"== the request of {FULL[0]} + {FULL[1]} tokens: the size of its input against the limits of a guest")
    print(f"   {weights:,d} bytes of weights and {hints:,d} bytes of hints, "
          f"{(weights + hints) / GB:.2f} GB. A guest of SP1 6.10.0 has {SP1_INPUT_REGION_BYTES:,d} bytes for its input "
          f"by default (2^34) inside {SP1_GUEST_MEMORY_BYTES:,d} bytes of memory (2^37): the input is "
          f"{100.0 * (weights + hints) / SP1_INPUT_REGION_BYTES:.1f} % of that region (derived; the limits as read in "
          f"crates/zkvm/entrypoint/build.rs at commit d83ed91)")
    print("   the executor's memory on the host is not projected: it is measured run by run, below")
    full = [x for x in [f] + others if (x["prompt"], x["reply"]) == FULL]
    if not full:
        return
    x = full[0]
    print(f"== the request of {FULL[0]} + {FULL[1]} tokens in mode checked, as run (measured; the rest derived)")
    print(f"   {x['cycles']:,d} cycles, {x['gas']:,d} PGU, {x['gas'] / x['cycles']:.3f} PGU per cycle; the execute call "
          f"took {x['wall']:.1f} s, {x['cycles'] / x['wall']:.3e} cycles per second")
    without = x["cycles"] - x["digest"]
    print(f"   without the test aid: {without:,d} cycles; the projection from {prompt} + {reply} tokens was "
          f"{total:.3e}, {total / without:.3f} times the run")
    print(f"   stop rule of M3: {STOP_RULE_CYCLES:.1e} cycles; the run is {x['cycles'] / STOP_RULE_CYCLES:.3f} times "
          f"that. The rule does not fire")
    guess = designs.guesses_gpt2(*FULL)
    low, high = (sum(guess.values()) + v * x["g"]["values"] for v in designs.INSTR_PER_VALUE[1:])
    where = "inside" if low <= without <= high else "outside"
    print(f"   the estimate model/designs.py held before this milestone: {low:.2e} to {high:.2e} cycles, with no term "
          f"for hashing the weights or for the challenges; the run without the test aid is {where} that range")
    p1 = plain["full_request_projected"]
    print(f"   design 1 on the same request: {p1:.3e} cycles, projected from the plain guest's run of 16 + 16 tokens "
          f"(model/m2_guest.py; not run: over two hours). Design 1 projected over design 2 measured: "
          f"{p1 / x['cycles']:.1f} times the cycles, {p1 / without:.1f} without the test aid (derived)")
    print(f"   {'part':<45} {'cycles':>15} {'share':>8}   {'rate'}")
    xr, xg = x["rates"], x["g"]
    rows = (
        ("the pass over the weight matrices", sum(x["weight_pass"].values()),
         f"{xr['weight_pass']:.3f} per multiply-accumulate"),
        ("the per-token sums of products 1, 4, 5, 6, 7", sum(x["sums"][k] for k in LINEAR),
         f"{xr['linear_rows']:.3f} per multiply-accumulate"),
        ("the scores check", x["sums"][2], f"{xr['scores']:.3f} per multiply-accumulate"),
        ("the mix check", x["sums"][3], f"{xr['mix']:.3f} per multiply-accumulate"),
        ("deriving the challenges", sum(x["challenges"].values()), f"{xr['challenge_pair']:.1f} per pair"),
        ("copying the hints", sum(x["take"].values()), f"{xr['take_value']:.3f} per value"),
        ("SHA-256 of the hints", x["hash_h"], f"{xr['hash_byte']:.3f} per byte"),
        ("SHA-256 of the weights file, and loading it", x["hash_w"] + x["load_w"], ""),
        ("everything that is not a product", x["outside"], f"{xr['per_value']:.2f} per nonlinear value "
         f"({xg['values']:,d} of them)"),
        ("test aid: SHA-256 of the logits", x["digest"], ""),
    )
    for label, c, note in rows:
        print(f"   {label:<45} {c:>15,d} {100.0 * c / x['cycles']:>7.2f}%   {note}")
    if sum(c for _, c, _ in rows) != x["cycles"]:
        sys.exit("the parts of the full request do not add up to its cycle count")
    print(f"   the two attention checks together: {xr['attention']:.3f} cycles per multiply-accumulate; one hinted "
          f"value, hashed and copied: {xr['hint_value']:.3f} cycles")
    outside = x["outside"]
    print("   everything that is not a product, by what it grows with:")
    drivers = {"positions": xg["values_per_position"] * xg["positions"],
               "pairs": xg["values_per_pair"] * xg["pairs"], "logits": xg["logits"]}
    for driver, label in (("positions", "per position"), ("pairs", "per attention pair"), ("logits", "per logit")):
        part = sum(x["other"][name] for name, _, d in OTHER if d == driver)
        extra = x["argmax"] if driver == "logits" else 0
        print(f"     {label}: {part + extra:,d} cycles, {100.0 * (part + extra) / outside:.1f} % of it, over "
              f"{drivers[driver]:,d} values counted {label} = {(part + extra) / drivers[driver]:.2f} cycles per value")
    print_binding_short(x)


def print_binding_short(x):
    m0r = load("m0_sp1").recorded_rates()
    bound = x["hints_bytes"] + x["weights_bytes"]
    pgu = bound * m0r["hash_gas_per_byte"]
    c = x["hash_h"] + x["hash_w"]
    print(f"   binding by SHA-256 on this request: hints and weights are {bound:,d} bytes; hashing them is {c:,d} "
          f"cycles, {100.0 * c / x['cycles']:.2f} % of the run (measured, share derived), and {pgu:.3e} PGU at the "
          f"{m0r['hash_gas_per_byte']:.3f} PGU per byte of the M0 run, {100.0 * pgu / x['gas']:.2f} % of the PGU the "
          f"run reported (projected)")


def print_runs(every, timed, m2):
    print(f"== every execution in the file, in order (measured; rates and GB derived; 1 GB = 10^9 bytes): {len(every)}")
    for x in every:
        on = x.get("gas") != "off"
        text = f"   {int(x['prompt']):>3} + {int(x['reply']):<3} tokens, mode {x.get('mode', 'plain'):<7}, gas estimation {'on ' if on else 'off'}: "
        w = float(x["wall_s"])
        if on:
            c, gas = int(x["cycles"]), int(x["gas"])
            text += f"{c:>14,d} cycles, {gas:>14,d} PGU, {w:7.1f} s, {c / w:.2e} cycles/s"
        else:
            text += f"{'no cycle count':>14}, {w:35.1f} s"
        for key, label in (("maximum resident set size", "resident"), ("peak memory footprint", "footprint")):
            if key in x:
                text += f", {x[key] / GB:.2f} GB {label}"
        print(text)
    groups = {}
    for x in every:
        if x.get("gas") != "off":
            groups.setdefault((x.get("mode"), x["prompt"], x["reply"]), set()).add((x["cycles"], x["gas"]))
    for (mode, p, r_), seen in groups.items():
        n = sum(1 for x in every if x.get("gas") != "off" and (x.get("mode"), x["prompt"], x["reply"]) == (mode, p, r_))
        if n > 1:
            print(f"   the {n} executions of {p} + {r_} tokens in mode {mode} with gas estimation: cycles and PGU "
                  f"{'the same in each' if len(seen) == 1 else 'DIFFER'}")
    feet = [(int(x["hints_bytes"]), x["peak memory footprint"]) for x in every
            if is_checked(x) and "peak memory footprint" in x]
    if len(feet) > 1:
        print("   peak memory footprint of the runs in mode checked against the size of their hints: "
              + "; ".join(f"{h / 1e6:.0f} MB of hints, {m / GB:.2f} GB" for h, m in sorted(feet)))
    if timed:
        print("== wall time and largest resident set of every command shown under /usr/bin/time -l "
              "(measured; GB = 10^9 bytes, derived)")
        for t in timed:
            if "real" not in t or "rss" not in t:
                sys.exit(f"no time or memory line after: {t['command']}")
            command = t["command"] if len(t["command"]) <= 70 else t["command"][:67] + "..."
            print(f"  {t['real']:8.2f} s  {t['rss']:>13,d} bytes = {t['rss'] / GB:5.2f} GB  {command}")


def recorded_rates(path=None):
    """The measured rates of the checked guest, for model/designs.py. They are taken from the run
    in mode checked with the most positions in the file: in the recorded transcript that is the
    request of 512 + 512 tokens, the request the estimates are about. Keys: cycles per
    multiply-accumulate of the pass over the weight matrices (`weight_pass`), of the per-token
    sums (`linear_rows`) and of the attention checks (`attention`); cycles per pair of challenges;
    per byte of SHA-256 over the hints, per hinted value copied, and per hinted value in all;
    cycles outside checks, hashing and loading per nonlinear value; cycles of hashing and loading
    the weights file; the projection of design 1 on 512 + 512 tokens from the M2 run; and, if the
    file has the run of 512 + 512 tokens, its cycles, its prover gas and the cycles of its test
    aid."""
    source = "the run file named on the command line" if path else "research/runs/M3-exit-test.md"
    path = path or DEFAULT_TRANSCRIPT
    m2, designs = load("m2_guest"), load("designs")
    if not os.path.exists(path):
        sys.exit(f"{source} does not exist. The rates of model/designs.py come from the recorded run of "
                 f"milestone M3; scripts/m3-exit-test.sh at commit cc8f146 makes a run")
    every, _ = m2.parse(path)
    checked = [x for x in every if is_checked(x)]
    if not checked:
        sys.exit(f"{source}: no RESULT line of an execution in mode checked with gas estimation on. The rates "
                 f"of model/designs.py come from the recorded run of milestone M3")
    f = figures(max(checked, key=lambda x: int(x["prompt"]) + int(x["reply"])), designs)
    out = dict(f["rates"])
    out.update({"prompt": f["prompt"], "reply": f["reply"], "source": source,
                "weights_cycles": f["hash_w"] + f["load_w"],
                "design1_projected": m2.recorded()["full_request_projected"]})
    if (f["prompt"], f["reply"]) == FULL:
        out["full_request"] = {"cycles": f["cycles"], "gas": f["gas"], "test_aid": f["digest"]}
    return out


def main():
    args = sys.argv[1:]
    if args and args[0] == "--project":
        path = args[1] if len(args) > 1 else DEFAULT_TRANSCRIPT
        m2, designs = load("m2_guest"), load("designs")
        every, _ = m2.parse(path)
        checked = [x for x in every if is_checked(x)]
        if not checked:
            sys.exit(f"{path}: no RESULT line of an execution in mode checked with gas estimation on")
        print_projection(figures(checked[0], designs), designs, m2, [])
        return
    report(args[0] if args else DEFAULT_TRANSCRIPT)


if __name__ == "__main__":
    main()
