#!/usr/bin/env python3
"""The inner loops of the matrix products and of their checks, as the compiler left them in the
guest program: for each, the instructions of one iteration.

Run: python3 -I model/guest_loops.py [ELF]
     python3 -I model/guest_loops.py --sections [ELF]   where the data and the code of the program lie
     python3 -I model/guest_loops.py --m13 ELF          the loops of the variant of milestone M13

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

With --sections it prints the section table of the program as llvm-objdump -h gives it, and how
many multiples of 2^16 lie inside the code. SP1's gas estimation counts a row when an instruction
that is not a branch or a jump runs on into the next block of 2^16 bytes of code
(research/evidence/sp1-findings.md, section H10), which is why the place of the code matters for
the prover gas and not for the cycle count.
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


# Milestone M13: the variant whose sums go through SP1's 256-bit multiply-add (crates/check/src/wide.rs,
# built with the feature sums-uint256 and never a recorded program). Its loops have an ecall where the
# loops above multiply; --m13 prints them for an ELF of that build.
M13_FUNCTIONS = [
    (("wide", "Products6linear"), "the variant of M13: the check of products 1, 4, 5, 6, 7 (intgpt2_check::wide::Checked::linear)"),
    (("wide", "pass"), "the variant of M13: the pass over a weight matrix (intgpt2_check::wide::pass)"),
    (("_guest4main",), "the variant of M13: the two attention checks, where the compiler put them for GPT-2 "
     "(the guest's main)"),
    (("forward", "6extend", "wide"), "the variant of M13: the two attention checks, where the compiler put them "
     "for Gemma 3 (the model's Model::extend)"),
    (("wide", "Scores3row"), "the variant of M13: the scores check (intgpt2_check::wide::Scores::row)"),
    (("wide", "Mix5value"), "the variant of M13: the mix check, per value (intgpt2_check::wide::Mix::value)"),
    (("wide", "Mix3row"), "the variant of M13: the mix check, per position (intgpt2_check::wide::Mix::row)"),
]


def objdump():
    sysroot = subprocess.run(["rustc", "+succinct", "--print", "sysroot"], check=True, capture_output=True,
                             text=True).stdout.strip()
    found = glob.glob(os.path.join(sysroot, "lib", "rustlib", "*", "bin", "llvm-objdump"))
    if not found:
        sys.exit("no llvm-objdump in the 'succinct' Rust toolchain (BUILDING.md, 'Set up')")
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


def sections(elf):
    """Prints the section table of the program, and where its read-only data and its code lie."""
    text = subprocess.run([objdump(), "-h", elf], check=True, capture_output=True, text=True).stdout
    print("== the sections of the guest program (llvm-objdump -h; sizes and addresses in hexadecimal)")
    found = {}
    for line in text.splitlines():
        words = line.split()
        if len(words) >= 4 and words[0].isdigit():
            print("   " + line.strip())
            found[words[1]] = (int(words[2], 16), int(words[3], 16))
    if ".text" not in found or ".rodata" not in found:
        sys.exit("the program has no .text or no .rodata section")
    (rsize, rstart), (tsize, tstart) = found[".rodata"], found[".text"]
    tend = tstart + tsize
    print(f"   read-only data: {rsize:,d} bytes from {rstart:#x}; code: {tsize:,d} bytes from {tstart:#x} to "
          f"{tend:#x} (read from the table; the end derived)")
    print(f"   the read-only data lies {'before' if rstart < tstart else 'after'} the code")
    block = 1 << 16
    inside = [a for a in range((tstart // block + 1) * block, tend, block)]
    print(f"   multiples of 2^16 inside the code: {len(inside)}"
          + (" (" + ", ".join(f"{a:#x}" for a in inside) + ")" if inside else "") + " (derived)")


def main():
    args = sys.argv[1:]
    want_sections = bool(args) and args[0] == "--sections"
    if want_sections:
        args = args[1:]
    m13 = bool(args) and args[0] == "--m13"
    if m13:
        args = args[1:]
        if not args:
            sys.exit("--m13 needs the ELF of the variant (scripts/m13-runs.sh, at commit cc8f146, keeps it in out/m13/variant)")
    elf = args[0] if args else DEFAULT_ELF
    if not os.path.exists(elf):
        sys.exit(f"{elf}: not built ((cd crates/sp1 && cargo build --release) builds the guest)")
    if want_sections:
        sections(elf)
        return
    funcs = functions(elf)
    if m13:
        print("== innermost loops that call SP1's 256-bit multiply-add, in the variant of M13 "
              "(static counts read from its disassembly)")
        for parts, what in M13_FUNCTIONS:
            names = [n for n in funcs if all(p in n for p in parts)]
            if not names:
                print(f"   {what}: no function of that name in this program (inlined elsewhere, or not built)")
                continue
            for name in names:
                # Every sum of the variant calls the operation; a loop without an ecall is not one of them.
                loops = [l for l in inner_loops(funcs[name]) if "ecall" in l[2]]
                print(f"   {what}: {len(loops)} such loop{'s' if len(loops) != 1 else ''}")
                for a, b, ops in loops:
                    print(f"      {len(ops):>2} instructions at {a:x} to {b:x}: {', '.join(ops)}")
        return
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
