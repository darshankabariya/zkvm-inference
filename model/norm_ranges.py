#!/usr/bin/env python3
"""Build B's row relations in which an equation in the field stands for an equation in the integers: for each, the
ranges its cells are held to, the condition under which the equation modulo Goldilocks' p implies the integer one
for every value those ranges and the specifications allow, the largest size that meets the condition, and whether
each model's size and each template's cap meet it.

Run: python3 -I model/norm_ranges.py            the table and the rows with a second quotient
     python3 -I model/norm_ranges.py --check    the same, and fails if a template's cap is above a relation's
                                                largest size (scripts/test-all.sh, step 1)

Read from the code of this checkout: the widths of the cells (crates/tensor/full/src/block.rs, `lnrow`;
crates/tensor/model/src/kinds.rs, `rms`), the bounds of the values (`RES_MAX`, `g::RES_MAX`, `g::RN_MAX`), and the
caps on the sizes that the guest takes from a description (crates/tensor/model/src/gpt2.rs, `Sizes::check`;
crates/tensor/model/src/rotary.rs, `Sizes::in_range`). The models' sizes are those of descriptions/. The widths
8,192 and 10,240 are columns only: this repository describes and proves no model of those widths.

The argument. An equation A = B in the field, A and B integers, implies A = B in the integers when |A - B| < p for
every value the cells allow. For a quotient q held to [0, 2^Q) and a remainder r held to [0, n - 1] with
n q + r = S, S an integer from 0 to below p: n q + r takes every integer from 0 to n 2^Q - 1, so where
S + p <= n 2^Q - 1 the pair ((S + p) div n, (S + p) mod n) meets the same checks as the integer quotient and
remainder of S. The equation implies the integer one for every S iff n 2^Q - 1 < p, that is n 2^Q <= p. The sum
S is itself a sum in the field (of the squares, each the image of its integer); where the honest quotient fits its
cells (the largest square below 2^Q), n 2^Q <= p also keeps S below p, so the sum needs no line of its own.

Grades (README.md): every figure here is derived, by exact integer arithmetic, from the code and the descriptions
read. The list of relations was made by reading the code; the script checks the arithmetic of each line, not that
the list is complete. A line is a condition on the arithmetic of one relation; it says nothing of what a proof as
a whole shows (SECURITY.md).

Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms); Llama
3.2 1B and Llama 3.1 8B are Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community License
Agreements; whoever runs scripts/m10-setup.sh or scripts/m30-setup.sh is bound by them. Only the models'
descriptions are read here.
"""
import math
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
BLOCK = os.path.join(ROOT, "crates", "tensor", "full", "src", "block.rs")
KINDS = os.path.join(ROOT, "crates", "tensor", "model", "src", "kinds.rs")
GPT2 = os.path.join(ROOT, "crates", "tensor", "model", "src", "gpt2.rs")
ROTARY = os.path.join(ROOT, "crates", "tensor", "model", "src", "rotary.rs")
DESCRIPTIONS = os.path.join(ROOT, "descriptions")

P = (1 << 64) - (1 << 32) + 1       # Goldilocks
ROUND_ROOM = (1 << 63) - (1 << 32)  # the rounding gadget: |expr + half| at most this (docs/07, section 1)
EXP_MAX = 1 << 30                   # SPEC-0003 and SPEC-0005, validity: 0 <= EXP[u] <= 2^30
INT32 = 1 << 31                     # a gain, a multiplier or eps is an int32: magnitude at most 2^31
NRM_FRAC_LN = 14                    # SPEC-0003, 4.3: LayerNorm's normalised value in units of 2^-14
WIDER = (8192, 10240)               # columns only: no model of these widths is described here
MODELS = (("GPT-2 124M", "gpt2-124m.txt"), ("Gemma 3 270M", "gemma-3-270m.txt"), ("Llama 3.2 1B", "llama-3.2-1b.txt"),
          ("Llama 3.1 8B", "llama-3.1-8b.txt"))


def read(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


def find(text, pattern, what, path):
    m = re.search(pattern, text, re.S)
    if not m:
        sys.exit(f"{os.path.relpath(path, ROOT)}: {what} not found (pattern {pattern!r})")
    return m


def widths(text, pattern, what, path):
    return [int(x) for x in find(text, pattern, what, path).group(1).split(",")]


def bits_of(ws):
    """Cells of 16 bits but the last: the number below 2^this."""
    return 16 * (len(ws) - 1) + ws[-1]


def code():
    """The constants, widths and caps the relations take, read from the code."""
    block, kinds, gpt2, rotary = read(BLOCK), read(KINDS), read(GPT2), read(ROTARY)
    k = {}
    k["res_max"] = (1 << int(find(block, r"pub const RES_MAX: u64 = \(1 << (\d+)\) - 1;", "RES_MAX", BLOCK).group(1))) - 1
    k["ln_q2"] = bits_of(widths(block, r"pub mod lnrow \{.*?pub const Q2_W: \[u32; 4\] = \[([\d, ]+)\];", "lnrow::Q2_W", BLOCK))
    mc = widths(block, r"pub mod lnrow \{.*?pub const MC_W: \[u32; 2\] = \[([\d, ]+)\];", "lnrow::MC_W", BLOCK)
    k["ln_mean_lo"] = 1 << (bits_of(mc) - 1)            # mean + 2^24 is below 2^25: mean from -2^24 to 2^24 - 1
    k["g_res"] = (1 << int(find(kinds, r"pub const RES_MAX: u64 = \(1 << (\d+)\) - 1;", "g::RES_MAX", KINDS).group(1))) - 1
    k["g_rn"] = (1 << int(find(kinds, r"pub const RN_MAX: u64 = \(1 << (\d+)\) - 1;", "g::RN_MAX", KINDS).group(1))) - 1
    k["nrm_frac"] = int(find(kinds, r"pub const NRM_FRAC: u32 = (\d+);", "g::NRM_FRAC", KINDS).group(1))
    # RMSNorm's quotient: one width for every form (before 18 Dec 2026), or the bits for a bound (`q2_bits`).
    one = re.search(r"pub mod rms \{.*?pub const Q2_W: \[u32; 4\] = \[([\d, ]+)\];", kinds, re.S)
    per_bound = re.search(r"pub const fn q2_bits\(bound: u64\) -> u32", kinds)
    if one:
        q = bits_of([int(x) for x in one.group(1).split(",")])
        k["rms_q2"] = lambda bound: q
    elif per_bound:
        k["rms_q2"] = lambda bound: (bound * bound).bit_length()
    else:
        sys.exit(f"{os.path.relpath(KINDS, ROOT)}: RMSNorm's quotient's cells (rms::Q2_W or rms::q2_bits) not found")
    k["gpt2_cap"] = gpt2_cap(gpt2)
    k["gemma_cap"] = int(find(rotary, r"Form::Gemma3 => \(1\.\.=(\d+)\)\.contains\(&self\.d\)", "Gemma 3's width cap", ROTARY).group(1))
    k["llama_cap"] = int(find(rotary, r"Form::Llama3 \{ \.\. \} => \(1\.\.=(\d+)\)\.contains\(&self\.d\)", "Llama 3's width cap", ROTARY).group(1))
    k["dh_cap"] = int(find(rotary, r"\(2\.\.=(\d+)\)\.contains\(&self\.dh\)", "a head's size cap", ROTARY).group(1))
    return k


def gpt2_cap(text):
    """The widest n_embd GPT-2's template takes: in_range's bound on `d`, and check's on its log."""
    m = find(text, r"pub fn in_range\(&self\) -> bool \{.*?small\(self\.d, (\d+)\)", "GPT-2's in_range on d", GPT2)
    cap = (1 << int(m.group(1))) - 1
    log = re.search(r"self\.d_log\(\) <= (\d+)", text)
    if log:
        cap = min(cap, 1 << int(log.group(1)))
    return cap


def description(name):
    out = {}
    for line in read(os.path.join(DESCRIPTIONS, name)).splitlines():
        if line and not line.startswith("#"):
            key, _, value = line.partition(" ")
            out[key] = value
    return out


def largest(ok, hi=1 << 40):
    """The largest n >= 1 with ok(n), ok decreasing; 0 if none; hi if ok(hi)."""
    if not ok(1):
        return 0
    if ok(hi):
        return hi
    lo, top = 1, hi
    while top - lo > 1:
        mid = (lo + top) // 2
        if ok(mid):
            lo = mid
        else:
            top = mid
    return lo


def m_bound(n, frac):
    """The normalised value's magnitude: |x| / sqrt(var) < sqrt(n) when var = floor(ss / n) + eps, eps >= 1, and
    the roots and reciprocals of the rows lose at most 2^-29 of it (s >= 2^30): 2^frac sqrt(n) (1 + 2^-29) + 1."""
    return math.isqrt(n * (1 << (2 * frac))) + (math.isqrt(n * (1 << (2 * frac))) >> 29) + 2


class Rel:
    def __init__(self, key, template, where, equation, cells, condition, ok, size):
        self.key, self.template, self.where, self.equation = key, template, where, equation
        self.cells, self.condition, self.ok, self.size = cells, condition, ok, size
        self.limit = largest(ok)


def relations(k):
    rm, lq = k["res_max"], k["ln_q2"]
    out = []
    # GPT-2's template: LayerNorm's row (tensor-full's LnRow).
    out.append(Rel("L1", "gpt2", "LnRow", "n mean + rem1 = sum_j x[j] + floor(n/2)",
                   f"mean from -{k['ln_mean_lo']:,d} to {k['ln_mean_lo'] - 1:,d}; rem1 from 0 to n - 1; |x[j]| <= {rm:,d}",
                   "n 2^24 + n RES_MAX + floor(n/2) < p",
                   lambda n: n * k["ln_mean_lo"] + n * rm + n // 2 < P, "d"))
    out.append(Rel("L2", "gpt2", "LnRow", "n q2 + rem2 = SDSQ",
                   f"q2 below 2^{lq} (Q2_W); rem2 from 0 to n - 1; the honest q2 is at most (2 RES_MAX)^2, "
                   f"{'below' if (2 * rm) ** 2 < 1 << lq else 'NOT below'} 2^{lq}",
                   f"n 2^{lq} <= p",
                   lambda n: n << lq <= P, "d"))
    out.append(Rel("L3", "gpt2", "Ln", "m = rshr(c inv, 48 - h); rshr(m G, 8): the rounding gadget",
                   f"|c inv| < 2^57; |m| <= 2^{NRM_FRAC_LN} sqrt(n) + 1; |G| <= 2^31",
                   "|m G| + 2^7 <= 2^63 - 2^32",
                   lambda n: m_bound(n, NRM_FRAC_LN) * INT32 + (1 << 7) <= ROUND_ROOM, "d"))
    # The rotated decoders' template: RMSNorm's row (kinds.rs, rms_row) and its elements.
    for form, bound, size, what in (("gemma", k["g_res"], "d", "NormRow, Gemma 3's form: the residual"),
                                     ("gemma-rn", k["g_rn"], "dh / d", "StatRow, Gemma 3's form: a query, key or product within RN_MAX"),
                                     ("llama", rm, "d", "NormRow, Llama 3's form: the residual")):
        q = k["rms_q2"](bound)
        tag = {"gemma": "a", "gemma-rn": "b", "llama": "c"}[form]
        out.append(Rel(f"R1{tag}", form, what, "n q2 + rem2 = ss",
                       f"q2 below 2^{q}; rem2 from 0 to n - 1; the honest q2 is at most {bound:,d}^2, "
                       f"{'below' if bound * bound < 1 << q else 'NOT below'} 2^{q}",
                       f"n 2^{q} <= p",
                       lambda n, q=q: n << q <= P, size))
    out.append(Rel("R2", "rotary", "NormEl, QkPre, PostResid", "m = rshr(x inv, 38 - h); rshr(m G, 20): the rounding gadget",
                   f"|x inv| < 2^59; |m| <= 2^{k['nrm_frac']} sqrt(n) + 1; |G| <= 2^31",
                   "|m G| + 2^19 <= 2^63 - 2^32",
                   lambda n: m_bound(n, k["nrm_frac"]) * INT32 + (1 << 19) <= ROUND_ROOM, "d"))
    return out


def independent():
    """The relations whose condition does not depend on a model's sizes, each with its largest magnitude."""
    rows = []
    # The square root and the reciprocal of a norm's row (LnRow and rms_row alike).
    s_hi, dd_hi, inv_hi, rr_hi = 1 << 31, 1 << 32, 1 << 32, 1 << 31
    worst = max((1 << 62) + s_hi * s_hi + dd_hi, (1 << 62) + inv_hi * s_hi + rr_hi)
    rows.append(("a norm's root and reciprocal: var 4^h = s^2 + dd, 2^62 = inv s + rr",
                 "s from 2^30 to below 2^31, dd below 2^32, inv from 1 to 2^32, rr below 2^31", worst))
    # The variance's bounds: var - lo and hi - 1 - var in four cells below 2^62.
    worst = (1 << 62) + (1 << 53) + INT32
    rows.append(("the variance's bounds: var - lo, hi - 1 - var below 2^62", "var = q2 + eps, q2 below 2^53, |eps| <= 2^31", worst))
    # Softmax: a weight, and the reciprocal of a row's sum (tensor-full's Scores, SRow), at most 2^10 positions.
    rows.append(("a weight of softmax: e inv = 2^46 p + rem", "e from 0 to 2^30, inv from 1 to 2^32, p from 0 to 2^16, rem below 2^46",
                 max(EXP_MAX * inv_hi, (1 << 62) + (1 << 46))))
    total = (1 << 10) * EXP_MAX
    rows.append(("softmax's reciprocal: P1 = i1 total, 2^62 - i0 total - 2^16 P1 = rr", "total at most 2^10 2^30, i0 and i1 at most 2^16, P1 below 2^47, rr below 2^48",
                 max((1 << 16) * total, (1 << 62) + (1 << 16) * total + (1 << 63) + (1 << 48))))
    # A product's output times its multiplier: |Y| <= n 128 A(n) <= 2^31 - 1 by the bits of A(n), |M| <= 2^31.
    rows.append(("the rounding of a product's output: rshr(Y M, k)", "|Y| <= 2^31 - 1 (A(n), any n below 2^24), |M| <= 2^31",
                 (1 << 31) * INT32 + (1 << 61)))
    # The arg-max: top - logit - [v < y] in two cells.
    rows.append(("the arg-max: top - e - less below 2^32", "e and top from 0 to below 2^32", (1 << 33)))
    return rows


def second_quotient_rows(n, q, x_max):
    """At width n with q2 below 2^q: the largest ss that has a second quotient, and whether every row has one."""
    edge = (n << q) - 1 - P
    if edge < 0:
        return "none"
    if edge >= n * x_max * x_max:
        return "every row"
    return f"ss <= {edge:,d}"


def rescale(n, q, x_max, eps_max):
    """The factor sqrt((q2 + eps) / (q2' + eps)) on the normalised value, over the rows with a second quotient and
    every eps from 1 to eps_max: its least and largest."""
    edge = (n << q) - 1 - P
    if edge < 0:
        return None
    lo_ss, hi_ss = 0, min(edge, n * x_max * x_max)
    f = lambda ss, eps: math.sqrt((ss // n + eps) / ((ss + P) // n + eps))
    return f(lo_ss, 1), f(hi_ss, eps_max)


def main():
    k = code()
    rels = relations(k)
    sizes = {name: description(f) for name, f in MODELS}
    for name, d in sizes.items():
        for key in ("width", "head-size", "semantics"):
            if key not in d:
                sys.exit(f"descriptions: {name} has no {key}")

    def n_of(rel, name):
        """The size a relation takes for a model, or None where the model has no such row."""
        d = sizes[name]
        sem, width, dh = d["semantics"], int(d["width"]), int(d["head-size"])
        if rel.template == "gpt2":
            return width if sem == "intgpt2-v1" else None
        if rel.template == "gemma":
            return width if sem == "intgemma3-v1" else None
        if rel.template == "gemma-rn":
            return max(width, dh) if sem == "intgemma3-v1" else None
        if rel.template == "llama":
            return width if sem == "intllama3-v1" else None
        if rel.template == "rotary":
            return width if sem in ("intgemma3-v1", "intllama3-v1") else None
        return None

    def cap_of(rel):
        return {"gpt2": k["gpt2_cap"], "gemma": k["gemma_cap"], "gemma-rn": max(k["gemma_cap"], k["dh_cap"]),
                "llama": k["llama_cap"], "rotary": max(k["gemma_cap"], k["llama_cap"])}[rel.template]

    def wide_ok(rel, n):
        """The wider widths: under GPT-2's template, Llama 3's form, and the rotated template's elements."""
        return rel.template in ("gpt2", "llama", "rotary")

    mark = lambda ok: "yes" if ok else "NO"
    print("Build B's row relations whose equation in the field stands for one in the integers (derived)")
    print(f"p = 2^64 - 2^32 + 1 = {P:,d}; read from the code of this checkout and from descriptions/\n")
    head = ["relation", "rows", "largest n", "cap", "cap meets it"] + [n for n, _ in MODELS] + [f"{w:,d}" for w in WIDER]
    print("| " + " | ".join(head) + " |")
    print("|" + "---|" * len(head))
    holes = []
    for r in rels:
        cap = cap_of(r)
        cells = [f"{r.key} {r.equation}", r.where, f"{r.limit:,d}" if r.limit < 1 << 40 else "above 2^40", f"{cap:,d}", mark(cap <= r.limit)]
        if cap > r.limit:
            holes.append((r, cap))
        for name, _ in MODELS:
            n = n_of(r, name)
            cells.append("-" if n is None else f"{mark(r.ok(n))} ({n:,d})")
        for w in WIDER:
            cells.append(f"{mark(r.ok(w))}" if wide_ok(r, w) else "-")
        print("| " + " | ".join(cells) + " |")
    print("\nEach relation's cells and condition:")
    for r in rels:
        print(f"  {r.key} ({r.where}): {r.equation}\n      cells: {r.cells}\n      condition: {r.condition}; largest n "
              f"{r.limit:,d}" if r.limit < 1 << 40 else f"  {r.key} ({r.where}): {r.equation}\n      cells: {r.cells}\n      "
              f"condition: {r.condition}; holds for every n below 2^40")
    print("\nRelations whose condition does not depend on a model's sizes (largest magnitude of the difference, "
          "against p):")
    for what, cells, worst in independent():
        print(f"  {what}: {cells}: {worst:,d} = 2^{math.log2(worst):.2f}, {'below' if worst < P else 'NOT below'} p")
    print("\nRows with a second quotient (n q2' + rem2' = ss + p within the cells' ranges), RMSNorm's row:")
    for label, n, bound in (("Gemma 3's form at its cap", k["gemma_cap"], k["g_res"]),
                            ("Llama 3's form at its cap", k["llama_cap"], k["res_max"]),
                            ("Llama 3's form at 8,192", 8192, k["res_max"]),
                            ("Llama 3's form at 10,240", 10240, k["res_max"])):
        q = k["rms_q2"](bound)
        print(f"  {label} (n {n:,d}, q2 below 2^{q}): {second_quotient_rows(n, q, bound)}")
        f = rescale(n, q, bound, INT32 - 1)
        if f:
            print(f"      the normalised value scaled by sqrt((q2 + eps) / (q2' + eps)): from {f[0]:.3g} to {f[1]:.3g} "
                  f"over those rows and every eps of a valid file (1 to 2^31 - 1)")
    for label, n in (("GPT-2's template at its cap", k["gpt2_cap"]), ("GPT-2's template at 8,192", 8192)):
        print(f"  LayerNorm's row, {label} (n {n:,d}, q2 below 2^{k['ln_q2']}): "
              f"{second_quotient_rows(n, k['ln_q2'], 2 * k['res_max'])}")
    print()
    if holes:
        for r, cap in holes:
            print(f"RESULT cap above the largest n: {r.key} ({r.where}): {r.equation}: largest n {r.limit:,d}, cap {cap:,d}")
        if "--check" in sys.argv[1:]:
            sys.exit("a template's cap is above a relation's largest size")
    else:
        print("RESULT every cap meets every relation's condition")


if __name__ == "__main__":
    main()
