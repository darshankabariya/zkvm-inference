#!/usr/bin/env python3
"""The four figures of README.md, as SVG files under docs/figures/ (milestone M11).

Run: python3 -I model/figures.py            writes the four files
     python3 -I model/figures.py --check    writes nothing; fails unless the tracked files are what this
                                               script writes, are well-formed, and hold nothing a figure in a
                                               README must not hold

The figures are drawn by a script so that the numbers in them cannot drift from the records: every number
comes from `model/public.py`, which reads it from `research/runs/`. Three of the four hold numbers (the
size of a proof; the two parameters of the check, which are a design and not a result; the multiples of
serving cost), and README.md states each with its grade.

What each file keeps to (plan/BUILD-PLAN.md, "Milestone M11", requirement 3):
- animation by CSS inside the file: no script, no external font, image or stylesheet, no link;
- its own background and its own colours for a light and for a dark colour scheme, so that it reads on
  either page whatever the reader's system says;
- the first frame of every animation is the still picture, and with `prefers-reduced-motion` nothing moves:
  the still picture is complete and says everything the moving one does.
"""

import math
import os
import sys
import xml.dom.minidom

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "..", "docs", "figures")

sys.path.insert(0, HERE)
import public  # noqa: E402

sci = public.serving.sci

FONT = "-apple-system, BlinkMacSystemFont, 'Segoe UI', 'Noto Sans', Helvetica, Arial, sans-serif"

# Colours for the two schemes. `swap` marks what changes from model to model or machine to machine.
STYLE = f"""
  svg {{ --bg: #ffffff; --panel: #f6f8fa; --ink: #1f2328; --muted: #59636e; --line: #6e7781;
        --accent: #0969da; --accentfill: #ddf4ff; --ok: #1a7f37; --okfill: #dafbe1;
        --swap: #8250df; --swapfill: #fbefff; }}
  @media (prefers-color-scheme: dark) {{
    svg {{ --bg: #0d1117; --panel: #161b22; --ink: #e6edf3; --muted: #9198a1; --line: #8b949e;
          --accent: #4493f8; --accentfill: #121d2f; --ok: #3fb950; --okfill: #12261e;
          --swap: #ab7df8; --swapfill: #231a36; }}
  }}
  text {{ font-family: {FONT}; fill: var(--ink); font-size: 14px; }}
  .bg {{ fill: var(--bg); stroke: var(--line); stroke-opacity: 0.35; }}
  .title {{ font-size: 18px; font-weight: 600; }}
  .b {{ font-weight: 600; }}
  .small {{ font-size: 12.5px; }}
  .muted {{ fill: var(--muted); }}
  .mid {{ text-anchor: middle; }}
  .end {{ text-anchor: end; }}
  .fixed {{ fill: var(--panel); stroke: var(--ink); stroke-width: 2; }}
  .inner {{ fill: var(--bg); stroke: var(--line); stroke-width: 1.5; }}
  .check {{ fill: var(--accentfill); stroke: var(--accent); stroke-width: 2; }}
  .zone {{ fill: none; stroke: var(--line); stroke-width: 1.5; }}
  .arrow {{ fill: none; stroke: var(--ink); stroke-width: 2; }}
  .head {{ fill: var(--ink); }}
  .swapped {{ fill: var(--panel); stroke: var(--swap); stroke-width: 1.5; stroke-dasharray: 7 5; }}
  .link {{ fill: none; stroke: var(--swap); stroke-width: 1.5; stroke-dasharray: 5 5; }}
  .swaptext {{ fill: var(--swap); }}
  .ok {{ fill: var(--okfill); stroke: var(--ok); stroke-width: 2; }}
  .tick {{ fill: none; stroke: var(--ok); stroke-width: 3; stroke-linecap: round; stroke-linejoin: round; }}
  .oktext {{ fill: var(--ok); }}
  .accenttext {{ fill: var(--accent); }}
  .flow {{ fill: none; stroke: var(--accent); stroke-width: 3; stroke-dasharray: 3 21; stroke-linecap: round;
           animation: flow 1.6s linear infinite; }}
  @keyframes flow {{ from {{ stroke-dashoffset: 24; }} to {{ stroke-dashoffset: 0; }} }}
  @media (prefers-reduced-motion: reduce) {{
    * {{ animation: none !important; }}
    .flow {{ display: none; }}
  }}
"""


def svg(width, height, title, desc, extra_style, body):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" '
            f'height="{height}" role="img" aria-labelledby="t d">\n'
            f'<title id="t">{title}</title>\n<desc id="d">{desc}</desc>\n'
            f'<style>{STYLE}{extra_style}</style>\n'
            f'<rect class="bg" x="0.5" y="0.5" width="{width - 1}" height="{height - 1}" rx="12"/>\n'
            f'{body}</svg>\n')


def box(cls, x, y, w, h, rx=8, extra=""):
    return f'<rect class="{cls}" x="{x}" y="{y}" width="{w}" height="{h}" rx="{rx}"{extra}/>\n'


def text(x, y, s, cls=""):
    c = f' class="{cls}"' if cls else ""
    return f'<text x="{x}" y="{y}"{c}>{s}</text>\n'


def arrow(x1, y1, x2, y2, flow=False):
    """A straight arrow with a head at its end; with `flow`, moving dots over it."""
    angle = math.atan2(y2 - y1, x2 - x1)
    ex, ey = x2 - 9 * math.cos(angle), y2 - 9 * math.sin(angle)
    left = (x2 - 11 * math.cos(angle - 0.42), y2 - 11 * math.sin(angle - 0.42))
    right = (x2 - 11 * math.cos(angle + 0.42), y2 - 11 * math.sin(angle + 0.42))
    out = f'<path class="arrow" d="M{x1:.1f} {y1:.1f} L{ex:.1f} {ey:.1f}"/>\n'
    out += (f'<path class="head" d="M{x2:.1f} {y2:.1f} L{left[0]:.1f} {left[1]:.1f} '
            f'L{right[0]:.1f} {right[1]:.1f} Z"/>\n')
    if flow:
        out += f'<path class="flow" d="M{x1:.1f} {y1:.1f} L{ex:.1f} {ey:.1f}"/>\n'
    return out


def tick(cx, cy, r=13):
    return (f'<circle class="ok" cx="{cx}" cy="{cy}" r="{r}"/>\n'
            f'<path class="tick" d="M{cx - 6} {cy} L{cx - 1.5} {cy + 5} L{cx + 6.5} {cy - 5}"/>\n')


# ---------------------------------------------------------------- figure 1: one prover, swappable ends

def one_prover():
    style = """
  .m1, .m2, .m3 { animation: pick3 9s infinite; }
  .m2 { animation-delay: 3s; } .m3 { animation-delay: 6s; }
  .h1, .h2 { animation: pick2 6s infinite; }
  .h2 { animation-delay: 3s; }
  @keyframes pick3 {
    0%, 34%, 100% { fill: var(--panel); stroke-width: 1.5; }
    4%, 30% { fill: var(--swapfill); stroke-width: 3.5; }
  }
  @keyframes pick2 {
    0%, 50%, 100% { fill: var(--panel); stroke-width: 1.5; }
    5%, 45% { fill: var(--swapfill); stroke-width: 3.5; }
  }
"""
    b = text(24, 36, "One prover, swappable ends", "title")
    # --- the fixed spine, solid
    b += box("fixed", 344, 56, 192, 44)
    b += text(440, 83, "the request: prompt + reply", "mid")
    b += arrow(440, 100, 440, 130)
    b += box("fixed", 300, 130, 280, 152, 10)
    b += text(440, 155, "SP1's RISC-V zkVM, unmodified", "mid b")
    b += box("swapped", 322, 170, 236, 44, 6)
    b += text(440, 197, "the model's own guest program", "mid small")
    b += box("check", 322, 224, 236, 44, 6)
    b += text(440, 251, "the check of every matrix product", "mid small b")
    b += arrow(580, 206, 642, 206)
    b += text(611, 196, "prove", "mid small muted")
    b += box("fixed", 642, 178, 108, 56)
    b += text(696, 211, "one proof", "mid b")
    b += arrow(750, 206, 802, 206)
    b += box("fixed", 802, 160, 154, 92)
    b += text(818, 190, "verifier", "b")
    b += text(818, 212, "a laptop,")
    b += text(818, 232, "no GPU")
    b += tick(928, 184)
    # --- the model, swapped
    b += text(24, 120, "THE MODEL", "small b swaptext")
    for k, (y, name, sub) in enumerate([(130, "GPT-2 124M", "full request proved"),
                                        (194, "Gemma 3 270M", "full request proved"),
                                        (258, "your model", "see ADDING-A-MODEL.md")], 1):
        b += box(f"swapped m{k}", 24, y, 200, 52)
        b += text(40, y + 22, name, "b")
        b += text(40, y + 41, sub, "small muted")
        b += f'<path class="link" d="M224 {y + 26} L322 {182 + (k - 1) * 10}"/>\n'
    # --- the proving hardware, swapped
    b += text(386, 362, "THE PROVING", "small b swaptext end")
    b += text(386, 379, "HARDWARE", "small b swaptext end")
    b += box("swapped h1", 396, 340, 184, 56)
    b += text(412, 363, "CPU", "b")
    b += text(412, 383, "small models proved", "small muted")
    b += '<path class="link" d="M488 340 L607 216"/>\n'
    b += box("swapped h2", 600, 340, 232, 56)
    b += text(616, 363, "NVIDIA GPU", "b")
    b += text(616, 383, "both full requests, on one L40S", "small muted")
    b += '<path class="link" d="M716 340 L615 216"/>\n'
    # --- legend
    b += '<path class="arrow" d="M24 330 L64 330"/>\n'
    b += text(74, 334, "fixed: the same for both models", "small")
    b += '<path class="link" d="M24 354 L64 354"/>\n'
    b += text(74, 358, "swapped: per model, per machine", "small")
    return svg(980, 420, "One prover, swappable ends",
               "Drawn solid, the parts that were the same for both models: the request, SP1's RISC-V zkVM, "
               "unmodified, the check of every matrix product inside it, one proof, and the verifier on a laptop "
               "with no GPU, with a tick. Drawn dashed, the parts that are swapped: the model (GPT-2 124M, Gemma "
               "3 270M, or your model), which brings its own guest program into the zkVM, and the proving "
               "hardware (a CPU, on which small models were proved, or an NVIDIA GPU, on which both models' full "
               "requests were proved, on one L40S).", style, b)


# ---------------------------------------------------------------- figure 2: how one reply is proved

def how_a_reply_is_proved(numbers):
    sizes = {f"{r['proof_bytes'] / 1e6:.1f}" for r in numbers["headline"]}
    if len(sizes) != 1:
        sys.exit("the two proofs no longer have the same size in MB to one decimal: say which is drawn")
    proof_size = f"about {sizes.pop()} MB"
    b = text(24, 36, "How one reply is proved", "title")
    # --- the host
    b += box("zone", 24, 56, 262, 318, 10, ' stroke-dasharray="2 5"')
    b += text(40, 82, "Host, the provider's machine", "b")
    b += text(40, 101, "not trusted by the verifier", "small muted")
    b += box("fixed", 40, 118, 230, 62)
    b += text(155, 144, "runs the integer model", "mid")
    b += text(155, 164, "natively, on the prompt", "mid")
    b += arrow(155, 180, 155, 210)
    b += box("fixed", 40, 210, 230, 62)
    b += text(155, 236, "writes down every matrix", "mid")
    b += text(155, 256, "product: the hints", "mid")
    b += text(40, 306, "The weights and the hints stay", "small muted")
    b += text(40, 324, "here. Only the proof leaves.", "small muted")
    # --- the guest
    b += arrow(270, 241, 340, 241, True)
    b += text(305, 230, "hints", "mid small muted")
    b += box("fixed", 340, 56, 340, 318, 10)
    b += text(356, 82, "Guest program in SP1's zkVM", "b")
    b += text(356, 101, "every step below is proved", "small muted")
    steps = [("inner", "the weights file must hash to the", "published model commitment"),
             ("inner", "hash all the hints, then derive", "the challenges from that hash"),
             ("check", "check every hinted product", "by a projection onto the challenges"),
             ("inner", "compute the rest; each reply token", "must be the model's top token")]
    for k, (cls, one, two) in enumerate(steps):
        y = 114 + k * 63
        b += box(cls, 356, y, 308, 52, 6)
        b += text(372, y + 22, f"{k + 1}", "b accenttext")
        b += text(392, y + 22, one, "small")
        b += text(392, y + 40, two, "small")
    # --- the proof and the verifier
    b += arrow(680, 110, 724, 110, True)
    b += box("fixed", 724, 78, 232, 64)
    b += text(840, 105, "one proof", "mid b")
    b += text(840, 126, proof_size, "mid small")
    b += arrow(840, 142, 840, 186, True)
    b += box("fixed", 724, 186, 232, 188)
    b += text(740, 212, "Verifier", "b")
    b += text(740, 232, "a laptop, no GPU, no weights", "small muted")
    b += text(740, 262, "takes the proof, the prompt", "small")
    b += text(740, 280, "and reply, and the published", "small")
    b += text(740, 298, "model commitment", "small")
    b += tick(752, 334, 11)
    b += text(772, 339, "VERIFIED,", "small b oktext")
    b += text(740, 362, "or REFUSED, with the reason", "small")
    return svg(980, 394, "How one reply is proved",
               "The host, which the verifier does not trust, runs the integer model natively on the prompt and "
               "writes down every matrix product as a hint. The guest program in SP1's zkVM, every step of which "
               "is proved, requires the weights file to hash to the published model commitment, hashes all the "
               "hints and derives its challenges from that hash, checks every hinted product by a projection "
               "onto the challenges, and computes the rest, requiring each reply token to be the model's top token. The "
               f"result is one proof of {proof_size}. The verifier, on a laptop with no GPU and no "
               "weights, takes the proof, the prompt and reply and the published model commitment, and answers "
               "VERIFIED, or REFUSED with the reason.", "", b)


# ---------------------------------------------------------------- figure 3: the check of one product

def grid(x, y, rows, cols, cell, cls):
    out = ""
    for r in range(rows):
        for c in range(cols):
            out += (f'<rect class="{cls}" x="{x + c * cell}" y="{y + r * cell}" width="{cell - 3}" '
                    f'height="{cell - 3}" rx="2"/>\n')
    return out


def the_check():
    rows, cols, cell = 6, 6, 20
    style = """
  .cell { fill: var(--panel); stroke: var(--line); stroke-width: 1; }
  .xcell { fill: var(--accentfill); stroke: var(--accent); stroke-width: 1; }
  .ycell { fill: var(--okfill); stroke: var(--ok); stroke-width: 1; }
  .rcell { fill: var(--swapfill); stroke: var(--swap); stroke-width: 1; }
  .sweep { fill: var(--accent); opacity: 0; }
  .again { animation: sweep 1.8s linear infinite; }
  .once { animation: once 9s linear infinite; }
  @keyframes sweep { 0%, 100% { opacity: 0; } 4%, 12% { opacity: 0.45; } 17% { opacity: 0; } }
  @keyframes once { 0%, 100% { opacity: 0; } 1%, 3% { opacity: 0.45; } 4.5% { opacity: 0; } }
  .pulse { animation: pulse 9s ease-in-out infinite; }
  @keyframes pulse { 0%, 30%, 55%, 100% { stroke-width: 2; } 40%, 45% { stroke-width: 5; } }
"""
    b = text(24, 36, "Checking one matrix product instead of computing it", "title")
    # --- left: computing it
    b += box("zone", 24, 56, 452, 268, 10)
    b += text(40, 82, "Computed inside the VM", "b")
    b += text(40, 101, "y = W x, redone for every token position", "small muted")
    gx, gy = 60, 128
    b += text(gx + cols * cell / 2, gy - 8, "W: m rows, n columns", "mid small muted")
    b += grid(gx, gy, rows, cols, cell, "cell")
    for r in range(rows):
        b += (f'<rect class="sweep again" style="animation-delay: {r * 0.3:.1f}s" x="{gx}" y="{gy + r * cell}" '
              f'width="{cols * cell - 3}" height="{cell - 3}" rx="2"/>\n')
    b += text(gx + cols * cell + 14, gy + 66, "×", "b")
    b += grid(gx + cols * cell + 36, gy, cols, 1, cell, "xcell")
    b += text(gx + cols * cell + 45, gy - 8, "x", "mid small b accenttext")
    b += text(gx + cols * cell + 72, gy + 66, "=", "b")
    b += grid(gx + cols * cell + 96, gy, rows, 1, cell, "ycell")
    b += text(gx + cols * cell + 105, gy - 8, "y", "mid small b oktext")
    b += text(40, 288, "m × n multiply-adds per position,", "small")
    b += text(40, 306, "each one a step the zkVM has to prove", "small")
    # --- right: checking it
    b += box("fixed", 504, 56, 452, 268, 10)
    b += text(520, 82, "Checked inside the VM", "b")
    b += text(520, 101, "the host hands over y; the guest never multiplies W by x", "small muted")
    gx = 568
    b += text(gx - 22, gy - 8, "r", "mid small b swaptext")
    b += grid(gx - 31, gy, rows, 1, cell, "rcell")
    b += text(gx + cols * cell / 2, gy - 8, "W", "mid small muted")
    b += grid(gx, gy, rows, cols, cell, "cell")
    for r in range(rows):
        b += (f'<rect class="sweep once" style="animation-delay: {r * 0.3:.1f}s" x="{gx}" y="{gy + r * cell}" '
              f'width="{cols * cell - 3}" height="{cell - 3}" rx="2"/>\n')
    tx = gx + cols * cell + 22
    b += text(tx, gy + 14, "once per matrix", "small b")
    b += text(tx, gy + 34, "v = r · W", "accenttext b")
    b += text(tx, gy + 52, "one pass: m × n", "small muted")
    b += text(tx, gy + 84, "then, per position", "small b")
    b += f'<rect class="check pulse" x="{tx - 8}" y="{gy + 92}" width="148" height="30" rx="6"/>\n'
    b += text(tx + 66, gy + 112, "r · y  =  v · x ?", "mid b")
    b += text(520, 288, "m + n multiply-accumulates per position instead of m × n.", "small")
    b += text(520, 306, "r is not picked by a verifier: the guest derives it from a hash of the hints.", "small")
    # --- footer
    b += text(24, 350, "As built: every check is made twice, with two challenge vectors, in the integers "
              "modulo 2^61 − 1.", "small")
    b += text(24, 370, "Honest hints pass, and every changed hint the tests tried was refused. The "
              "specification is a draft: no security claim.", "small muted")
    return svg(980, 388, "Checking one matrix product instead of computing it",
               "Left: computed inside the VM, y equals W times x is redone for every token position, m times n "
               "multiply-adds each time, each one a step the zkVM has to prove. Right: checked inside the VM, "
               "the host hands over y and the guest never multiplies W by x. Once per matrix it computes v "
               "equals r times W, one pass of m times n; then for each position it asks whether r times y "
               "equals v times x, which is m plus n multiply-accumulates. r is not picked by a verifier: the "
               "guest derives it from a hash of all the hints. As built, every check is made twice, with two challenge vectors, in the "
               "integers modulo 2 to the 61 minus 1. Honest hints pass and every changed hint the tests tried "
               "was refused; the specification is a draft and no security claim is made.", style, b)


# ---------------------------------------------------------------- figure 4: the stages on one scale

def stages(numbers):
    lo_exp, hi_exp, x0, x1 = 3, 7, 130, 930

    def x(value):
        return x0 + (math.log10(value) - lo_exp) * (x1 - x0) / (hi_exp - lo_exp)

    s1 = numbers["stage1"]
    rows = numbers["rows"]
    gpt2 = [r for r in rows if r["model"] == "GPT-2 124M"]
    gemma = [r for r in rows if r["model"] == "Gemma 3 270M"]
    target = numbers["target"]
    style = """
  .axis { stroke: var(--line); stroke-width: 1.5; fill: none; }
  .gridline { stroke: var(--line); stroke-width: 1; stroke-opacity: 0.3; }
  .target { fill: var(--okfill); stroke: var(--ok); stroke-width: 1.5; stroke-dasharray: 6 4; }
  .projected { fill: var(--panel); stroke: var(--ink); stroke-width: 1.5; stroke-dasharray: 4 3; }
  .past { fill: var(--bg); stroke: var(--accent); stroke-width: 2; }
  .now { fill: var(--accent); stroke: var(--accent); stroke-width: 2; }
  .step { stroke: var(--accent); stroke-width: 2; fill: none; }
  .ring { fill: none; stroke: var(--accent); stroke-width: 2; opacity: 0; transform-box: fill-box;
          transform-origin: center; animation: ring 3s ease-out infinite; }
  @keyframes ring { 0% { opacity: 0; transform: scale(1); } 15% { opacity: 0.8; }
                    70%, 100% { opacity: 0; transform: scale(3.2); } }
"""
    top, base = 56, 362

    def proofs(y, rs, delay):
        """The proofs of one model, oldest first: a mark for each on the axis, the one with the lowest
        multiple filled (the row of the README's first table), and under them their multiples in the order
        the proofs were made. The lowest is not always the newest: a multiple is of one machine."""
        marks = [x(r["multiple"]) for r in rs]
        best = min(range(len(rs)), key=lambda i: rs[i]["multiple"])
        out = ""
        if len(rs) > 1:
            out += f'<path class="step" d="M{min(marks):.1f} {y} L{max(marks):.1f} {y}"/>\n'
        for i, m in enumerate(marks):
            if i != best:
                out += f'<circle class="past" cx="{m:.1f}" cy="{y}" r="6"/>\n'
        style = f' style="animation-delay: {delay}s"' if delay else ""
        out += f'<circle class="ring"{style} cx="{marks[best]:.1f}" cy="{y}" r="7"/>\n'
        out += f'<circle class="now" cx="{marks[best]:.1f}" cy="{y}" r="7"/>\n'
        out += text(x1, y + 24, ", then ".join(sci(r["multiple"]) for r in rs) + " (derived)", "small end")
        return out

    b = text(24, 36, "The stages on one scale: GPU time to prove one reply over GPU time to serve it", "title")
    b += box("target", x(target[0]), top, x(target[1]) - x(target[0]), base - top, 6)
    b += text((x(target[0]) + x(target[1])) / 2, base - 12, "the question's target", "mid small b oktext")
    for e in range(lo_exp, hi_exp + 1):
        px = x0 + (e - lo_exp) * (x1 - x0) / (hi_exp - lo_exp)
        b += f'<path class="gridline" d="M{px:.1f} {top} L{px:.1f} {base}"/>\n'
        b += f'<path class="axis" d="M{px:.1f} {base} L{px:.1f} {base + 6}"/>\n'
        b += text(f"{px:.1f}", base + 24, f"10^{e}", "mid small")
    b += f'<path class="axis" d="M{x0} {base} L{x1} {base}"/>\n'
    b += text(x1, base + 46, "multiple of serving cost, 512 + 512 tokens, logarithmic; lower is better",
              "end small muted")
    # Which mark is filled, and what the mark before the newest of each model is: said in the picture, not
    # only in its description.
    b += text(30, base + 46, "filled: the lowest multiple of each model", "small muted")
    b += text(30, base + 64, "the proof before each model&#39;s newest: a slower machine than its neighbours&#39;; SP1&#39;s GPU server patched",
              "small muted")
    # --- stage 1
    b += text(350, 78, "Stage 1 · the whole model as ordinary code · GPT-2 124M", "small b")
    b += (f'<rect class="projected" x="{x(s1["lo_multiple"]):.1f}" y="88" '
          f'width="{x(s1["hi_multiple"]) - x(s1["lo_multiple"]):.1f}" height="16" rx="3"/>\n')
    b += text(f'{x(s1["lo_multiple"]) - 10:.1f}', 101,
              f"projected: {sci(s1['lo_multiple'])} to {sci(s1['hi_multiple'])}", "small end")
    # --- stage 2, each model with its proofs in the order they were made
    b += text(350, 138, "Stage 2 · check the matrix products · GPT-2 124M", "small b")
    b += proofs(156, gpt2, 0)
    b += text(350, 214, "Stage 2 · the same prover, a second architecture · Gemma 3 270M", "small b")
    b += proofs(232, gemma, 1.5)
    # --- stages 3 and 4. Stage 3 since milestone M13: the projected range of a dedicated inner-product table on
    # the full request of each model (model/m13_precompile.py through model/public.py), as the README states it.
    s3 = numbers.get("stage3") or []
    if s3:
        b += text(350, 284, "Stage 3 · an inner-product precompile in a fork of SP1 · not built · projected", "small b")
        for i, n in enumerate(s3):
            y = 294 + 18 * i
            lo, hi = sorted((n["m_lo"], n["m_hi"]))
            b += (f'<rect class="projected" x="{x(lo):.1f}" y="{y}" width="{max(x(hi) - x(lo), 3):.1f}" '
                  f'height="12" rx="3"/>\n')
            b += text(f"{x(hi) + 10:.1f}", y + 10, f"{n['model']}: {sci(lo)} to {sci(hi)} (projected)", "small")
    else:
        b += text(350, 296, "Stage 3 · an inner-product precompile in the zkVM · planned · not estimated yet",
                  "small muted")
    b += text(350, 342 if s3 else 328, "Stage 4 · a tensor unit, weights outside the VM · research · not estimated yet",
              "small muted")
    return svg(980, 442, "The stages on one logarithmic scale of the multiple of serving cost",
               "A logarithmic axis from 10^3 to 10^7 of the GPU time to prove one reply of 512 + 512 tokens over "
               f"the GPU time to serve it. The question's target is the band from 10^3 to 10^4. Stage 1, the "
               f"whole model as ordinary code, GPT-2 124M, projected: {sci(s1['lo_multiple'])} to "
               f"{sci(s1['hi_multiple'])}. Stage 2, check the matrix products, GPT-2 124M, derived from measured "
               f"proofs: {', then '.join(sci(r['multiple']) for r in gpt2)}. Stage 2, the same prover on a "
               f"second architecture, Gemma 3 270M, derived: {', then '.join(sci(r['multiple']) for r in gemma)}. "
               "The lowest of each model is filled. The one before the last of each model was proved on a machine "
               "that proved more slowly than the machines of the proofs just before and after it, with a patched "
               "build of SP1's GPU server; the last of each with SP1's released GPU server. " + (
                   "Stage 3, an inner-product precompile in a fork of SP1, not built, projected on the full request: "
                   + "; ".join(f"{n['model']} {sci(min(n['m_lo'], n['m_hi']))} to {sci(max(n['m_lo'], n['m_hi']))}"
                               for n in s3)
                   + ". Stage 4, a tensor unit with the weights outside the VM, research: not estimated yet, so it "
                   "has no mark on the axis." if s3 else
                   "Stage 3, an inner-product precompile, planned, and stage 4, a tensor unit with the weights "
                   "outside the VM, research: not estimated yet, so they have no mark on the axis."), style, b)


def figures():
    numbers = public.figure_numbers()
    return {"one-prover.svg": one_prover(), "how-a-reply-is-proved.svg": how_a_reply_is_proved(numbers),
            "the-check.svg": the_check(), "stages.svg": stages(numbers)}


FORBIDDEN = ["<script", "href", "http://", "https://", "@import", "@font-face", "url(", "<image",
             "<foreignObject", "<animate", "<set ", "onload", "onclick"]


def problems(name, body):
    """What is wrong with a figure as a file for a README; nothing, if it is as the header says."""
    out = []
    inner = body.replace('xmlns="http://www.w3.org/2000/svg"', "")
    out += [f"{name}: holds {f!r}" for f in FORBIDDEN if f in inner]
    for needed in ("prefers-color-scheme: dark", "prefers-reduced-motion: reduce", 'class="bg"', "<title", "<desc"):
        if needed not in body:
            out.append(f"{name}: lacks {needed!r}")
    try:
        xml.dom.minidom.parseString(body)
    except Exception as e:      # noqa: BLE001
        out.append(f"{name}: not well-formed XML: {e}")
    return out


def main():
    args = sys.argv[1:]
    if args not in ([], ["--check"]):
        sys.exit("usage: python3 -I model/figures.py [--check]")
    made = figures()
    if len(made) > 4:
        sys.exit("more than four figures")
    wrong = [p for name, body in made.items() for p in problems(name, body)]
    if not args:
        if wrong:
            sys.exit("\n".join(wrong))
        os.makedirs(OUT, exist_ok=True)
        for name, body in made.items():
            with open(os.path.join(OUT, name), "w", encoding="utf-8") as f:
                f.write(body)
            print(f"wrote docs/figures/{name}: {len(body.encode('utf-8')):,d} bytes")
        return
    tracked = sorted(n for n in os.listdir(OUT) if n.endswith(".svg")) if os.path.isdir(OUT) else []
    if tracked != sorted(made):
        wrong.append(f"docs/figures holds {tracked}, this script makes {sorted(made)}")
    for name, body in made.items():
        path = os.path.join(OUT, name)
        if os.path.exists(path):
            with open(path, encoding="utf-8") as f:
                if f.read() != body:
                    wrong.append(f"docs/figures/{name} is not what this script writes: run it without --check")
    if wrong:
        sys.exit("\n".join(wrong))
    print(f"docs/figures: {len(made)} figures, each what model/figures.py writes; no script, no link, no "
          "external font; light and dark; still under reduced motion")


if __name__ == "__main__":
    main()
