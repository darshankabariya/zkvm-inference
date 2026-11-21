#!/usr/bin/env python3
"""The inner loops of the matrix products and of their checks, as the compiler left them in the
guest program: for each, the instructions of one iteration.

Run: python3 -I model/guest_loops.py [ELF]

ELF is the guest built by crates/sp1 (default: crates/guest/target/elf-compilation/
riscv64im-succinct-zkvm-elf/release/intgpt2-guest; build it with `(cd crates/sp1 && cargo build
--release)`). The script disassembles it with the llvm-objdump that the Succinct Rust toolchain
ships (`rustc +succinct --print sysroot`, then lib/rustlib/*/bin/llvm-objdump) and prints every
innermost loop that multiplies, in the functions of the matrix products (crates/model, mode plain)
and of their checks (crates/check, mode checked).

A loop is found from the disassembly alone: a conditional branch to an earlier address in the same
function closes a loop from that address to the branch; it is innermost if no other such loop lies
inside it. The count printed is the number of instructions of one iteration, a static count read
from the program ("measured" in the sense of README.md: a count read from compiler output). The
cycles per multiply-add that the runs give are in model/m2_guest.py and model/m3_checked.py; this
script shows where they come from.
"""

import glob
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
DEFAULT_ELF = os.path.join(HERE, "..", "crates", "guest", "target", "elf-compilation",
                           "riscv64im-succinct-zkvm-elf", "release", "intgpt2-guest")
RE_FUNCTION = re.compile(r"^[0-9a-f]+ <(.+)>:$")
RE_LINE = re.compile(r"^\s*([0-9a-f]+):\s+(\S+)\s*(.*)$")
RE_TARGET = re.compile(r"0x([0-9a-f]+) <")     # the address a branch goes to, before its symbol
BRANCHES = {"beq", "bne", "blt", "bge", "bltu", "bgeu", "beqz", "bnez", "blez", "bgez", "bltz", "bgtz"}
MULTIPLIES = {"mul", "mulh", "mulhsu", "mulhu", "mulw"}
# Parts of the mangled names of the functions looked at, and what each is.
FUNCTIONS = [
    (("Direct", "Products6linear"), "mode plain: products 1, 4, 5, 6, 7 (intgpt2_model::Direct::linear)"),
    (("Direct", "Products6scores"), "mode plain: product 2 (intgpt2_model::Direct::scores)"),
    (("Direct", "Products3mix"), "mode plain: product 3 (intgpt2_model::Direct::mix)"),
    (("Checked", "Products6linear"), "mode checked: the check of products 1, 4, 5, 6, 7 (intgpt2_check::Checked::linear)"),
    (("checks", "Scores3row"), "mode checked: the scores check (intgpt2_check::checks::Scores::row)"),
    (("checks", "Mix5value"), "mode checked: the mix check, per value (intgpt2_check::checks::Mix::value)"),
    (("checks", "Mix3row"), "mode checked: the mix check, per position (intgpt2_check::checks::Mix::row)"),
]


def objdump():
    sysroot = subprocess.run(["rustc", "+succinct", "--print", "sysroot"], check=True, capture_output=True,
                             text=True).stdout.strip()
    found = glob.glob(os.path.join(sysroot, "lib", "rustlib", "*", "bin", "llvm-objdump"))
    if not found:
        sys.exit("no llvm-objdump in the 'succinct' Rust toolchain (README.md, 'Set up')")
    return found[0]


def functions(elf):
    """name -> list of (address, mnemonic, operands)."""
    text = subprocess.run([objdump(), "-d", "--no-show-raw-insn", elf], check=True, capture_output=True,
                          text=True).stdout
    out, current = {}, None
    for line in text.splitlines():
        m = RE_FUNCTION.match(line)
        if m:
            if not m.group(1).startswith(".L"):     # a local label inside a function, not a function
                current = out.setdefault(m.group(1), [])
            continue
        m = RE_LINE.match(line)
        if m and current is not None:
            current.append((int(m.group(1), 16), m.group(2), m.group(3)))
    return out


def inner_loops(body):
    """Innermost loops of a function: (first address, last address, mnemonics)."""
    start, end = body[0][0], body[-1][0]
    loops = []
    for addr, op, operands in body:
        targets = RE_TARGET.findall(operands)
        if op in BRANCHES and targets:
            target = int(targets[-1], 16)
            if start <= target <= addr:
                loops.append((target, addr))
    inner = [l for l in loops if not any(o != l and l[0] <= o[0] and o[1] <= l[1] for o in loops)]
    return [(a, b, [op for addr, op, _ in body if a <= addr <= b]) for a, b in sorted(inner)]


def main():
    elf = sys.argv[1] if len(sys.argv) > 1 else DEFAULT_ELF
    if not os.path.exists(elf):
        sys.exit(f"{elf}: not built ((cd crates/sp1 && cargo build --release) builds the guest)")
    funcs = functions(elf)
    print("== innermost loops that multiply, in the guest program (static counts read from its disassembly)")
    for parts, what in FUNCTIONS:
        names = [n for n in funcs if all(p in n for p in parts) and (parts[0] != "Direct" or "Checked" not in n)]
        if not names:
            print(f"   {what}: no function of that name in this program (inlined elsewhere, or not built)")
            continue
        for name in names:
            loops = [l for l in inner_loops(funcs[name]) if MULTIPLIES & set(l[2])]
            print(f"   {what}: {len(loops)} such loop{'s' if len(loops) != 1 else ''}")
            for a, b, ops in loops:
                print(f"      {len(ops):>2} instructions at {a:x} to {b:x}: {', '.join(ops)}")


if __name__ == "__main__":
    main()
