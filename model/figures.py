#!/usr/bin/env python3
"""The four figures of the blog, as SVG files under docs/figures/ (milestone M11); README.md showed them until
14 Dec 2026.

Run: python3 -I model/figures.py            writes the four files
     python3 -I model/figures.py --check    writes nothing; fails unless the tracked files are what this
                                               script writes, are well-formed, and hold nothing a figure in a
                                               README must not hold

The figures are drawn by a script so that the numbers in them cannot drift from the records: every number
comes from `model/public.py`, which reads it from `research/runs/`. Three of the four hold numbers (the
size of a proof; the two parameters of the check, which are a design and not a result; the multiples of
serving cost), and the documents that show them state each with its grade. Since 14 Dec 2026 (plan/DECISIONS.md,
D-028) the README shows none: the blog (docs/blog/index.html) shows all four, and docs/02-designs.md the two of the
check. The figure of the stages numbers them as before that day: its stage 3 is the inner-product precompile, dropped
on 14 Dec 2026, and its stage 4 build B, stage 3 since (D-027).

What each file keeps to (plan/BUILD-PLAN.md, "Milestone M11", requirement 3):
- animation by CSS inside the file: no script, no external font, image or stylesheet, no link;
- its own white background and light colours only, so that it reads the same on a light or a dark page,
  whatever the reader's system says (until 1 Dec 2026 it also had colours for a dark scheme, which followed
  the reader's system and not the page around it);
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

# The colours, light only. `swap` marks what changes from model to model or machine to machine.
STYLE = f"""
  svg {{ --bg: #ffffff; --panel: #f6f8fa; --ink: #1f2328; --muted: #59636e; --line: #6e7781;
        --accent: #0969da; --accentfill: #ddf4ff; --ok: #1a7f37; --okfill: #dafbe1;
        --swap: #8250df; --swapfill: #fbefff; }}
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
    # The model is swapped in purple, the proving hardware in amber, so that the two kinds of swap read apart.
    style = """
  svg { --hw: #9a6700; --hwfill: #fff8c5; }
  .hw { fill: var(--panel); stroke: var(--hw); stroke-width: 1.5; stroke-dasharray: 7 5; }
  .hwlink { fill: none; stroke: var(--hw); stroke-width: 1.5; stroke-dasharray: 5 5; }
  .hwtext { fill: var(--hw); }
  .mono { font-family: ui-monospace, SFMono-Regular, 'SF Mono', Menlo, Consolas, 'Liberation Mono', monospace;
          font-size: 12px; }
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
    5%, 45% { fill: var(--hwfill); stroke-width: 3.5; }
  }
"""
    b = text(24, 36, "One prover, swappable ends", "title")
    # --- legend, top right, clear of the spine
    b += '<path class="arrow" d="M612 28 L648 28"/>\n'
    b += text(658, 32, "shared by both models", "small")
    b += '<path class="link" d="M612 50 L648 50"/>\n'
    b += text(658, 54, "swapped: per model", "small")
    b += '<path class="hwlink" d="M612 72 L648 72"/>\n'
    b += text(658, 76, "swapped: per machine", "small")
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
                                        (258, "your model", 'see <tspan class="mono">ADDING-A-MODEL.md</tspan>')],
                                       1):
        b += box(f"swapped m{k}", 24, y, 200, 52)
        b += text(40, y + 22, name, "b")
        b += text(40, y + 41, sub, "small muted")
        b += f'<path class="link" d="M224 {y + 26} L322 {182 + (k - 1) * 10}"/>\n'
    # --- the proving hardware, swapped: one line down from the "prove" arrow, then a branch to each box, so
    # that no line crosses a box or another line
    b += '<path class="hwlink" d="M611 212 L611 326 M450 326 L786 326 M450 326 L450 348 M786 326 L786 348"/>\n'
    b += text(288, 372, "THE PROVING", "small b hwtext end")
    b += text(288, 389, "HARDWARE", "small b hwtext end")
    b += box("hw h1", 300, 348, 300, 60)
    b += text(316, 372, "CPU: for testing", "b")
    b += text(316, 393, "small synthetic models, proved on a laptop", "small muted")
    b += box("hw h2", 616, 348, 340, 60)
    b += text(632, 372, "NVIDIA GPU: for the real models", "b")
    b += text(632, 393, "both full requests proved, on one L40S", "small muted")
    return svg(980, 436, "One prover, swappable ends",
               "Drawn solid, the parts shared by both models: the request, SP1's RISC-V zkVM, "
               "unmodified, the check of every matrix product inside it, one proof, and the verifier on a laptop "
               "with no GPU, with a tick. Drawn dashed, the parts that are swapped: in purple the model (GPT-2 "
               "124M, Gemma 3 270M, or your model), which brings its own guest program into the zkVM, and in amber "
               "the proving hardware: a CPU for testing, on which small synthetic models were proved on a laptop, "
               "or an NVIDIA GPU for the real models, on which both models' full requests were proved, on one "
               "L40S.", style, b)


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
    """Where it stands: each stage on one logarithmic scale of the multiple of serving cost, with only the numbers
    of README.md's table of the stages (from 29 Nov 2026, plan/DECISIONS.md, D-021, to 14 Dec 2026; plan/ROADMAP.md's
    since, numbered anew, D-027): stage 1's projected range,
    each model's first proof of the full request and its lowest multiple, stage 3's best case, the target; since
    9 Dec 2026 stage 4's build B on one H200, its first proof and its newest over the benchmark's serving time for an
    H200 (asserted), with the newest over serving measured on the same machine beside it."""
    lo_exp, hi_exp, x0, x1 = 3, 7, 340, 920

    def x(value):
        return x0 + (math.log10(value) - lo_exp) * (x1 - x0) / (hi_exp - lo_exp)

    plain = public.plain
    s1 = numbers["stage1"]
    ends = public.first_and_lowest(numbers["rows"])
    s3 = numbers.get("stage3") or []
    b4 = numbers.get("build_b")
    target = numbers["target"]
    style = """
  .axis { stroke: var(--line); stroke-width: 1.5; fill: none; }
  .gridline { stroke: var(--line); stroke-width: 1; stroke-opacity: 0.25; }
  .target { fill: var(--okfill); stroke: var(--ok); stroke-width: 1.5; stroke-dasharray: 6 4; }
  .projected { fill: var(--panel); stroke: var(--ink); stroke-width: 1.5; stroke-dasharray: 4 3; }
  .first { fill: var(--bg); stroke: var(--accent); stroke-width: 2; }
  .best { fill: var(--accent); stroke: var(--accent); stroke-width: 2; }
  .step { stroke: var(--accent); stroke-width: 2; fill: none; }
  .stephead { fill: var(--accent); }
  .open { fill: var(--bg); stroke: var(--line); stroke-width: 2; }
  .ring { fill: none; stroke: var(--accent); stroke-width: 2; opacity: 0; transform-box: fill-box;
          transform-origin: center; animation: ring 3s ease-out infinite; }
  @keyframes ring { 0% { opacity: 0; transform: scale(1); } 15% { opacity: 0.8; }
                    70%, 100% { opacity: 0; transform: scale(3.2); } }
"""
    top, base = 78, 318
    b = text(24, 36, "Where it stands: the cost of a proof, as a multiple of serving cost", "title")
    b += text(24, 58, "GPU time to prove one reply of 512 + 512 tokens over GPU time to serve it; lower is better",
              "small muted")
    # the target, then the scale
    b += box("target", x(target[0]), top, x(target[1]) - x(target[0]), base - top, 6)
    b += text((x(target[0]) + x(target[1])) / 2, top + 18, "target", "mid small b oktext")
    b += text((x(target[0]) + x(target[1])) / 2, top + 34, f"{plain(target[1])} or less", "mid small oktext")
    for e in range(lo_exp, hi_exp + 1):
        px = x(10 ** e)
        b += f'<path class="gridline" d="M{px:.1f} {top} L{px:.1f} {base}"/>\n'
        b += f'<path class="axis" d="M{px:.1f} {base} L{px:.1f} {base + 6}"/>\n'
        b += text(f"{px:.1f}", base + 24, plain(10 ** e), "mid small muted")
    b += f'<path class="axis" d="M{x0} {base} L{x1} {base}"/>\n'

    def stage(y, n, name, state, done):
        out = tick(36, y - 5, 11) if done else f'<circle class="open" cx="36" cy="{y - 5}" r="10"/>\n'
        out += text(56, y, f"{n} · {name}", "b")
        out += text(56, y + 18, state, "small muted")
        return out

    # stage 1: projected, never proved
    y = 118
    b += stage(y, 1, "The whole model as plain code", "done · the baseline", True)
    b += (f'<rect class="projected" x="{x(s1["lo_multiple"]):.1f}" y="{y - 12}" '
          f'width="{x(s1["hi_multiple"]) - x(s1["lo_multiple"]):.1f}" height="14" rx="3"/>\n')
    b += text(f'{x(s1["lo_multiple"]) - 10:.1f}', y,
              f"{plain(s1['lo_multiple'])} to {plain(s1['hi_multiple'])}, projected", "small end")
    # stage 2: each model's first proof and its best so far
    y = 172
    b += stage(y, 2, "Check the matrix products", "done · two models", True)
    for i, (first, best) in enumerate(ends):
        yy = y - 8 + 30 * i
        fx, bx = x(first["multiple"]), x(best["multiple"])
        if fx - bx > 24:
            b += f'<path class="step" d="M{fx - 7:.1f} {yy} L{bx + 12:.1f} {yy}"/>\n'
            b += f'<path class="stephead" d="M{bx + 8:.1f} {yy} L{bx + 15:.1f} {yy - 4.5} L{bx + 15:.1f} {yy + 4.5} Z"/>\n'
        b += f'<circle class="first" cx="{fx:.1f}" cy="{yy}" r="6"/>\n'
        delay = f' style="animation-delay: {1.5 * i}s"' if i else ""
        b += f'<circle class="ring"{delay} cx="{bx:.1f}" cy="{yy}" r="7"/>\n'
        b += f'<circle class="best" cx="{bx:.1f}" cy="{yy}" r="7"/>\n'
        b += text(f"{max(fx, bx) + 16:.1f}", yy + 4.5,
                  f"{best['model']}: {plain(first['multiple'])} → {plain(best['multiple'])}", "small")
    # stage 3: the best case of the projection
    y = 242
    b += stage(y, 3, "An inner-product precompile", "costed, not built" if s3 else "planned", False)
    if s3:
        for n in s3:
            b += f'<circle class="projected" cx="{x(n["m_lo"]):.1f}" cy="{y - 5}" r="6"/>\n'
        far = max(x(n["m_lo"]) for n in s3)
        b += text(f"{far + 16:.1f}", y - 0.5, " and ".join(plain(n["m_lo"]) for n in s3) + ", best case, projected",
                  "small")
    else:
        b += text(x0 + 12, y - 0.5, "not estimated yet", "small muted")
    # stage 4: build B on one H200, its first proof and its newest, over the benchmark's serving time for an H200
    y = 292
    if b4:
        first, new = b4["first"], b4["newest"]
        b += stage(y, 4, "A tensor unit", f"built for GPT-2 124M · one {new['card']}", False)
        yy = y - 8
        fx, bx = x(first["multiple"]), x(new["multiple"])
        if fx - bx > 24:
            b += f'<path class="step" d="M{fx - 7:.1f} {yy} L{bx + 12:.1f} {yy}"/>\n'
            b += f'<path class="stephead" d="M{bx + 8:.1f} {yy} L{bx + 15:.1f} {yy - 4.5} L{bx + 15:.1f} {yy + 4.5} Z"/>\n'
        b += f'<circle class="first" cx="{fx:.1f}" cy="{yy}" r="6"/>\n'
        b += f'<circle class="ring" style="animation-delay: 0.75s" cx="{bx:.1f}" cy="{yy}" r="7"/>\n'
        b += f'<circle class="best" cx="{bx:.1f}" cy="{yy}" r="7"/>\n'
        b += text(f"{max(fx, bx) + 16:.1f}", yy + 4.5,
                  f"{first['multiple']:,.0f}x → {new['multiple']:,.0f}x over the benchmark's serving time", "small")
        b += text(f"{max(fx, bx) + 16:.1f}", yy + 20,
                  f"{new['same_multiple']:,.0f}x over serving on the same machine, in 32-bit floats", "small muted")
    else:
        b += stage(y, 4, "A tensor unit", "research", False)
        b += text(f"{x(target[1]) + 12:.1f}", y - 0.5, "not estimated yet", "small muted")
    # the key
    b += text(24, base + 52, "hollow: first proof · filled: best so far, for stage 4 the newest · dashed: projected, "
              "not proved", "small muted")
    s4_desc = (f"Stage 4, a tensor unit, built for GPT-2 124M, on one {b4['newest']['card']}: from its first proof to "
               f"the newest, {b4['first']['multiple']:,.0f}x to {b4['newest']['multiple']:,.0f}x over the benchmark's "
               f"serving time for an H200, which is asserted, and {b4['newest']['same_multiple']:,.0f}x over serving "
               "measured on the same machine in 32-bit floats, untuned.") if b4 else (
               "Stage 4, a tensor unit, research: not estimated yet, so it has no mark.")
    s3_desc = ("Stage 3, an inner-product precompile, costed, not built: at best "
               + " and ".join(f"{plain(n['m_lo'])} for {n['model']}" for n in s3) + ", projected. ") if s3 else (
               "Stage 3, an inner-product precompile, planned: not estimated yet. ")
    return svg(980, 382, "Where it stands: the cost of a proof, as a multiple of serving cost",
               "Each stage on one logarithmic scale, from 1,000x to 10,000,000x, of the GPU time to prove one reply "
               f"of 512 + 512 tokens over the GPU time to serve it; lower is better. The target is "
               f"{plain(target[1])} or less. Stage 1, the whole model as plain code, done, the baseline: "
               f"{plain(s1['lo_multiple'])} to {plain(s1['hi_multiple'])} for GPT-2 124M, projected, never proved. "
               "Stage 2, check the matrix products, done for two models, from the first proof of the full request "
               "to the best so far, derived: "
               + "; ".join(f"{b_['model']} {plain(f['multiple'])} to {plain(b_['multiple'])}" for f, b_ in ends)
               + ". " + s3_desc + s4_desc,
               style, b)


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
    for needed in ("prefers-reduced-motion: reduce", 'class="bg"', "<title", "<desc"):
        if needed not in body:
            out.append(f"{name}: lacks {needed!r}")
    if "prefers-color-scheme" in body:
        out.append(f"{name}: has colours for another colour scheme; the figures are light only")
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
          "external font; light only; still under reduced motion")


if __name__ == "__main__":
    main()
