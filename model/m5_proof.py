#!/usr/bin/env python3
"""Figures derived from proofs of the checked guest (milestones M5 and M6): the integer GPT-2 of SPEC-0003
proved with SP1's prover (design 2, specs/SPEC-0002-checked-matmul.md).

Run: python3 -I model/m5_proof.py [file...] [--bases file]
     python3 -I model/m5_proof.py --m6

Nothing measured is typed in here. The measured inputs are read from a file, by default the
recorded transcript research/runs/M5-exit-test.md; the file may also be the output of
scripts/m5-exit-test.sh or the log of scripts/m5-gpu-run.sh alone, and after it the files of samples
(gpu-*.samples.csv) that the latter leaves beside its log. They are the lines `RESULT
prove` and `RESULT prove-elf` that `intgpt2-sp1` prints about one proof, the lines `SAMPLES` of
scripts/m5-gpu-run.sh and its tables of samples, and the lines of /usr/bin/time. "measured" marks a value copied from the
file or from the record of milestone M3; "derived" marks arithmetic done here; "projected" marks
the rate of one proof applied to a request that was not proved (grades: README.md).

--bases file: the proofs of GPT-2 124M made on a GPU in that file are used as the starting points of
projections as well, and nothing else of it: they are not listed, and its samples and timed commands
are left out. --m6 reads the record of milestone M6, research/runs/M6-exit-test.md, with the record of
milestone M5 as bases, so that the proof of the full request of 512 + 512 tokens stands beside what the
proofs of 16 + 16 and 64 + 64 tokens of part B of M5 project for it. Without either option the output
is what it was at milestone M5, which its record quotes.

Where the cycles and the prover gas of a proof come from. SP1's provers report neither. A proof
made with `--count` has both in its line, from SP1's executor on the same inputs in the same
command. For a proof of GPT-2 124M made without it they are those of the recorded run of its own
program for a request of that size: the same program on the same request executes the same cycles.
The program of a proof is the hash of its verifying key (`vkey=` in its line); the records that print
the text of crates/verifier/program.txt pair that hash with the guest's file. The program of milestone
M3, which milestones M5 and M6 proved, has its runs in research/runs/M3-exit-test.md (model/m2_guest.py
parses it); the programs of milestone M7 have theirs in research/runs/M7-exit-test.md (model/m7_guest.py
parses it). Both are imported, not copied.

What it prints:
- every proof of the file with its times, sizes and memory;
- for each, cycles and PGU per second of proving;
- from each request of GPT-2 124M that the file has a proof of made on a GPU, the larger ones of 64 + 64
  and 512 + 512 tokens projected, at the rate in cycles and at the rate in PGU, and beside them the proofs
  of these requests, if the file has them;
- if the file has a proof of the full request of 512 + 512 tokens and a smaller request projects to it:
  the measured proving time over each of those projections;
- the largest samples, for a whole table of samples how busy the GPU was and, for a table that has the CPU
  columns of milestone M8, how busy the CPUs were while the GPU was idle, partly busy and busy, and the wall
  time and memory of the commands shown under /usr/bin/time.

A proof of a synthetic model on a CPU gives no projection: its rate is that of another machine, of
another prover and of a run so short that the fixed work of the prover is most of it.
"""

import importlib.util
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
DEFAULT_TRANSCRIPT = os.path.join(HERE, "..", "research", "runs", "M5-exit-test.md")
M6_TRANSCRIPT = os.path.join(HERE, "..", "research", "runs", "M6-exit-test.md")
M3_TRANSCRIPT = os.path.join(HERE, "..", "research", "runs", "M3-exit-test.md")
M7_TRANSCRIPT = os.path.join(HERE, "..", "research", "runs", "M7-exit-test.md")
# The records that print the text of crates/verifier/program.txt, which pairs a key with a guest file.
KEY_RECORDS = [os.path.join(HERE, "..", "research", "runs", n) for n in ("M5-exit-test.md", "M7-exit-test.md")]
GB = 1e9
GPT2_WEIGHTS_BYTES = "128057104"        # the integer weights file of GPT-2 124M (measured at M1)
TARGETS = [(64, 64), (512, 512)]        # the larger requests: 64 + 64 (M5, part B), 512 + 512 (M6)
FULL = (512, 512)                       # the full request of the yardstick (docs/00-question.md)

RE_PROVE = re.compile(r"^RESULT (prove|prove-elf) (.*)$")
RE_SAMPLES = re.compile(r"^SAMPLES (.*)$")
RE_MEMORY = re.compile(r"^\s*(\d+)\s+(maximum resident set size|peak memory footprint)\s*$")
RE_REAL = re.compile(r"^\s*([0-9.]+) real\s")
SAMPLES_HEADER = "seconds,gpu_mem_mib,gpu_util_percent,gpu_server_rss_kib,prove_rss_kib"
RE_SAMPLES_ROW = re.compile(r"^(\d+),(\d+),(\d+),(\d+),(\d*)$")
# Since milestone M8 three columns of CPU use follow, each empty where it was not taken.
SAMPLES_HEADER_CPU = SAMPLES_HEADER + ",cpu_busy_percent,gpu_server_cpu_percent,prove_cpu_percent"
RE_SAMPLES_ROW_CPU = re.compile(r"^(\d+),(\d+),(\d+),(\d+),(\d*),([0-9.]*),([0-9.]*),([0-9.]*)$")
RE_SAMPLES_FILE = re.compile(r"([^\s/]+)\.samples\.csv")


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def fields(text):
    return dict(item.split("=", 1) for item in text.split())


def parse(paths):
    """(proofs, samples) of the files, each in order. The log of scripts/m5-gpu-run.sh prints the line
    of a proof twice, in the output of the proof and at the end; a line that is the same as an
    earlier one, to the last digit of its times, is the same proof and is taken once."""
    proofs, samples, seen = [], [], set()
    for path in paths:
        if not os.path.exists(path):
            sys.exit(f"{path} does not exist; scripts/m5-exit-test.sh makes a run")
        with open(path, encoding="utf-8") as f:
            for line in f:
                line = line.rstrip("\n")
                m = RE_PROVE.match(line)
                if m and line not in seen:
                    seen.add(line)
                    proofs.append(dict(fields(m.group(2)), command=m.group(1)))
                    continue
                m = RE_SAMPLES.match(line)
                if m and line not in seen:
                    seen.add(line)
                    samples.append(fields(m.group(1)))
    return proofs, samples


def sample_tables(path):
    """The tables of samples of a file, [(name, rows)]: a header line and the rows below it. The name is
    that of the file itself if it is one that scripts/m5-gpu-run.sh wrote, else of the file that the
    command above the header names."""
    tables, rows = [], None
    m = RE_SAMPLES_FILE.search(os.path.basename(path))
    name = m.group(1) if m else "a table without a name"
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            if line.startswith("$ "):
                m = RE_SAMPLES_FILE.search(line)
                name, rows = m.group(1) if m else "a table without a name", None
                continue
            if line in (SAMPLES_HEADER, SAMPLES_HEADER_CPU):
                rows = []
                tables.append((name, rows))
                continue
            m = RE_SAMPLES_ROW.match(line) or RE_SAMPLES_ROW_CPU.match(line)
            if m and rows is not None:
                # The first five columns as integers; the CPU columns, if any, as numbers or None.
                g = m.groups()
                rows.append([int(x or 0) for x in g[:5]] + [float(x) if x else None for x in g[5:]])
            else:
                rows = None
    return [(n, r) for n, r in tables if r]


RE_ELF_BYTES = re.compile(r"^elf_bytes (\d+)$")
RE_ELF_SHA = re.compile(r"^elf_sha256 ([0-9a-f]{64})$")
RE_VKEY = re.compile(r"^vkey_bytes32 (0x[0-9a-f]{64})$")
RE_PROGRAM_LINE = re.compile(r"^PROGRAM bytes=(\d+) sha256=([0-9a-f]{64})$")


def program_keys():
    """{key: (bytes, sha256) of the guest file}, from the records that print crates/verifier/program.txt."""
    keys = {}
    for path in KEY_RECORDS:
        if not os.path.exists(path):
            continue
        size = sha = None
        with open(path, encoding="utf-8") as f:
            for line in f:
                line = line.rstrip("\n")
                m = RE_ELF_BYTES.match(line)
                if m:
                    size, sha = int(m.group(1)), None
                    continue
                m = RE_ELF_SHA.match(line)
                if m:
                    sha = m.group(1)
                    continue
                m = RE_VKEY.match(line)
                if m and size is not None and sha is not None:
                    keys[m.group(1)] = (size, sha)
    return keys


def recorded_counts():
    """{(program, (prompt, reply)): (cycles, gas, record)} of GPT-2 124M in mode checked: the program of
    milestone M3 from its record, and each program of milestone M7 from the record of M7. A program is
    (bytes, sha256) of its guest file."""
    out = {}
    m3_program = None
    with open(M3_TRANSCRIPT, encoding="utf-8") as f:
        for line in f:
            m = RE_PROGRAM_LINE.match(line.rstrip("\n"))
            if m:
                m3_program = (int(m.group(1)), m.group(2))
    runs, _ = load("m2_guest").parse(M3_TRANSCRIPT)
    for r in runs:
        if r.get("mode") == "checked" and r.get("weights_bytes") == GPT2_WEIGHTS_BYTES and "cycles" in r:
            out.setdefault((m3_program, (int(r["prompt"]), int(r["reply"]))),
                           (int(r["cycles"]), int(r["gas"]), "the record of milestone M3"))
    if os.path.exists(M7_TRANSCRIPT):
        for name, _, m7_runs in load("m7_guest").parse(M7_TRANSCRIPT):
            for r in m7_runs:
                out.setdefault((r["program"], r["size"]),
                               (r["cycles"], r["gas"], f"the record of milestone M7, step {name}"))
    return out


def is_gpt2(p):
    return p.get("weights_bytes") == GPT2_WEIGHTS_BYTES


def is_mock(p):
    return p["prover"] == "mock"


def request_of(p):
    return (int(p["prompt"]), int(p["reply"])) if "prompt" in p else None


def counts_of(p, recorded, keys=None):
    """(cycles, gas, where from) of a proof, or None. A proof of GPT-2 124M whose key no record pairs
    with a guest file has none: its counts would be a guess."""
    if p.get("cycles", "not-counted") != "not-counted":
        return int(p["cycles"]), int(p["gas"]), "SP1's executor in the same command"
    keys = program_keys() if keys is None else keys
    program = keys.get(p.get("vkey"))
    if is_gpt2(p) and program and (program, request_of(p)) in recorded:
        return recorded[(program, request_of(p))]
    return None


def title(p):
    if p["command"] == "prove-elf":
        return f"another program, prover {p['prover']}, {p['kind']}"
    model = "GPT-2 124M" if is_gpt2(p) else f"a synthetic model ({int(p['weights_bytes']):,d} bytes of weights)"
    stopped = ", a run that stopped (no public values)" if p["public_values_bytes"] == "0" else ""
    return (f"{model}, {p['prompt']} + {p['reply']} tokens, mode {p['mode']}, prover {p['prover']}, "
            f"{p['kind']}{stopped}")


def print_proofs(proofs, recorded):
    print("== every proof of the file (times, bytes and memory measured; GB = 10^9 bytes, derived)")
    for i, p in enumerate(proofs, 1):
        print(f"  {i}. {title(p)}")
        if is_mock(p):
            print("     a mock: no proof, nothing is derived from its times")
            continue
        rss = int(p["peak_rss_bytes"])
        server = p["gpu_server_peak_rss_bytes"]
        print(f"     proving {float(p['prove_s']):.3f} s; setting up the key {float(p['setup_s']):.3f} s; building SP1's "
              f"client {float(p['client_s']):.3f} s; one verification by SP1's client {float(p['sp1_verify_s']):.3f} s")
        print(f"     proof {int(p['proof_bytes']):,d} bytes; public values {int(p['public_values_bytes']):,d} bytes; peak "
              f"resident memory of the proving process {rss:,d} bytes = {rss / GB:.2f} GB")
        if server != "none":
            print(f"     peak resident memory of the GPU server, another process: {int(server):,d} bytes = "
                  f"{int(server) / GB:.2f} GB")
        counts = counts_of(p, recorded)
        if counts is None:
            print("     cycles not counted")
            continue
        cycles, gas, source = counts
        seconds = float(p["prove_s"])
        print(f"     {cycles:,d} cycles and {gas:,d} PGU (measured, {source}): {cycles / seconds:,.0f} cycles and "
              f"{gas / seconds:,.0f} PGU per second of proving (derived)")


def print_cpu_note(proofs):
    if any(p["prover"] == "cpu" for p in proofs):
        print("== what the proofs made with SP1's CPU prover are")
        print("  They were made on the development machine's CPU, of a synthetic model with random weights or of a "
              "trivial program.")
        print("  They say nothing about GPT-2 and do not predict a GPU: no rate is projected from them.")


def program_of(p, keys=None):
    """(bytes, sha256) of the guest file of a proof, by the hash of its key; None if no record pairs them."""
    keys = program_keys() if keys is None else keys
    return keys.get(p.get("vkey"))


def projection_bases(proofs, recorded):
    """{(program, request): the first proof of it} for the proofs that a projection may start from."""
    base = {}
    keys = program_keys()
    for p in proofs:
        if (is_gpt2(p) and p["prover"] == "cuda" and p["kind"] == "compressed" and p["public_values_bytes"] != "0"
                and counts_of(p, recorded, keys)):
            base.setdefault((program_of(p, keys), request_of(p)), p)
    return base


def print_projections(proofs, recorded, bases=()):
    """One block for each request that was proved, the first proof of it, and that a larger request follows.
    The proofs of `bases` may start a projection; only those of `proofs` stand beside one."""
    base = projection_bases(list(bases) + proofs, recorded)
    if not base:
        print("== projections")
        uncounted = [p for p in proofs if is_gpt2(p) and p["prover"] == "cuda" and p["kind"] == "compressed"]
        if uncounted:
            print("  none: no compressed proof of GPT-2 124M made with SP1's CUDA prover in the file has the cycles of "
                  "its program on record (the hash of its key is paired with no guest file by a record)")
        else:
            print("  none: the file has no compressed proof of GPT-2 124M made with SP1's CUDA prover")
        return
    for (program, request), b in base.items():
        # A projection stays inside one program: the rate of a proof applied to runs of the same program.
        targets = [t for t in TARGETS if (program, t) in recorded and sum(t) > sum(request)]
        if targets:
            print_projection(b, targets, proofs, recorded)


def print_projection(b, targets, proofs, recorded):
    cycles, gas, source = counts_of(b, recorded)
    seconds = float(b["prove_s"])
    print(f"== projections from the proof of {b['prompt']} + {b['reply']} tokens: {seconds:.3f} s of proving (measured), "
          f"{cycles:,d} cycles and {gas:,d} PGU (measured, {source})")
    print(f"  {cycles / seconds:,.0f} cycles per second and {gas / seconds:,.0f} PGU per second (derived)")
    print("  The rate of one proof, applied to the recorded cycles and PGU of another request. The fixed part of a "
          "proof is inside the rate, and proving need not grow in proportion to either.")
    program = program_of(b)
    for target in targets:
        c, g, where = recorded[(program, target)]
        at = "at milestone M3" if where == "the record of milestone M3" else f"in {where}"
        by_cycles, by_gas = c * seconds / cycles, g * seconds / gas
        print(f"  {target[0]} + {target[1]} tokens, {c:,d} cycles and {g:,d} PGU (measured {at}): "
              f"{by_cycles:,.0f} s by cycles, {by_gas:,.0f} s by PGU, that is {by_cycles / 60:,.1f} and "
              f"{by_gas / 60:,.1f} minutes (projected)")
        for p in proofs:
            if (is_gpt2(p) and request_of(p) == target and p["prover"] == "cuda" and p["kind"] == "compressed"
                    and program_of(p) == program):
                t = float(p["prove_s"])
                print(f"    proved in {t:,.3f} s (measured): {t / by_cycles:.3f} times the projection by cycles, "
                      f"{t / by_gas:.3f} times the one by PGU (derived)")


def print_full_request(proofs, recorded, bases=()):
    """The proof of the full request beside what each proof of a smaller request projects for it: the same
    arithmetic as print_projection, gathered in one place for the request that the yardstick is about."""
    full = [p for p in proofs if is_gpt2(p) and request_of(p) == FULL and p["prover"] == "cuda" and p["kind"] == "compressed"]
    for p in full:
        program = program_of(p)
        if (program, FULL) not in recorded:
            continue
        c, g, _ = recorded[(program, FULL)]
        smaller = [b for (pr, r), b in projection_bases(list(bases) + proofs, recorded).items()
                   if pr == program and sum(r) < sum(FULL)]
        if not smaller:
            continue
        t = float(p["prove_s"])
        print(f"== the proof of {FULL[0]} + {FULL[1]} tokens, the full request, beside what the proofs of smaller "
              f"requests project for it")
        print(f"  proved in {t:,.3f} s of proving (measured), that is {t / 60:,.1f} minutes (derived)")
        for b in smaller:
            bc, bg, _ = counts_of(b, recorded)
            s = float(b["prove_s"])
            by_cycles, by_gas = c * s / bc, g * s / bg
            print(f"  from the proof of {b['prompt']} + {b['reply']} tokens, {s:,.3f} s: {by_cycles:,.0f} s by cycles and "
                  f"{by_gas:,.0f} s by PGU, as projected above; the proof took {t / by_cycles:.3f} and {t / by_gas:.3f} "
                  f"times these (derived)")


def print_samples(samples):
    if not samples:
        return
    print("== the largest samples while a proof was made (measured every few seconds; a peak between two samples is "
          "not seen; GB derived)")
    for s in samples:
        if s["prover"] != "cuda":
            print(f"  {s['proof']}, prover {s['prover']}: no GPU took part, so the GPU columns of its samples are left out; "
                  f"the proving process {int(s['prove_rss_kib']):,d} KiB; {s['samples']} samples")
            continue
        kib = int(s["gpu_server_rss_kib"])
        print(f"  {s['proof']}: GPU memory in use {int(s['gpu_mem_mib']):,d} MiB; GPU server {kib:,d} KiB = "
              f"{kib * 1024 / GB:.2f} GB of resident memory; {s['samples']} samples")


def print_tables(tables):
    if not tables:
        return
    print("== tables of samples: how busy the GPU was, as nvidia-smi gave it at each sample, over the whole command, the "
          "set-up of the key included")
    for name, rows in tables:
        busy = [r[2] for r in rows]
        print(f"  {name}: {len(rows)} samples over {rows[-1][0] - rows[0][0]:,d} s; GPU utilisation 0 % in {busy.count(0)} of them "
              f"and 90 % or more in {sum(b >= 90 for b in busy)} (measured), {sum(busy) / len(busy):.1f} % on average over the "
              f"samples (derived); largest GPU memory in use {max(r[1] for r in rows):,d} MiB (measured)")
        print_cpu(rows)


def print_cpu(rows):
    """Since milestone M8 a sample also has the CPU use since the sample before: of the machine, in percent
    of all its CPUs, and of SP1's GPU server and of the proving command, in percent of one CPU. Shown for
    the samples with the GPU idle, at 0 %, those with it busy, at 90 % or more, and those between."""
    cpu = [r for r in rows if len(r) > 5 and r[5] is not None]
    if not cpu:
        return
    mean = lambda xs: sum(xs) / len(xs)
    for what, keep in [("the GPU at 0 %", lambda u: u == 0), ("the GPU at 1 to 89 %", lambda u: 0 < u < 90),
                       ("the GPU at 90 % or more", lambda u: u >= 90)]:
        group = [r for r in cpu if keep(r[2])]
        if not group:
            print(f"    CPU, samples with {what}: none")
            continue
        server = [r[6] for r in group if r[6] is not None]
        prove = [r[7] for r in group if r[7] is not None]
        print(f"    CPU, samples with {what}: {len(group)} of the {len(cpu)} that have CPU columns; the machine "
              f"{mean([r[5] for r in group]):.1f} % busy on average, of all its CPUs; SP1's GPU server "
              + (f"{mean(server):.1f} %" if server else "not running") + " and the proving command "
              + (f"{mean(prove):.1f} %" if prove else "not seen") + " of one CPU on average (samples measured, "
              "averages derived)")


def timed_commands(path):
    """The commands of a file that are shown with `/usr/bin/time -l` somewhere in them, in order,
    with the wall time, the maximum resident set size and, where it is shown, the peak memory
    footprint that the tool printed. A timed command may contain another (the exit test inside the
    test suite); the inner one ends first, so the lines go to the last command that lacks them."""
    commands, open_commands, last = [], [], None
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            if line.startswith("$ ") and "/usr/bin/time -l " in line:
                commands.append({"command": line[2:]})
                open_commands.append(commands[-1])
                continue
            m = RE_REAL.match(line)
            if m and open_commands:
                open_commands[-1].setdefault("real", float(m.group(1)))
                continue
            m = RE_MEMORY.match(line)
            if m and m.group(2) == "maximum resident set size" and open_commands:
                last = open_commands.pop()
                last["rss"] = int(m.group(1))
            elif m and last is not None:
                last.setdefault("footprint", int(m.group(1)))
    return commands


def print_timed(paths):
    timed = [t for path in paths for t in timed_commands(path) if "real" in t and "rss" in t]
    if not timed:
        return
    print("== wall time, largest resident set and, where shown, peak memory footprint of every command shown with "
          "/usr/bin/time -l (measured; GB = 10^9 bytes, derived)")
    for t in timed:
        # The settings of SP1's workers in front of a command are left out here; the file has them.
        command = re.sub(r"\bSP1_WORKER_\w+=\S+ ", "", t["command"])
        command = command if len(command) <= 120 else command[:60] + " ... " + command[-55:]
        footprint = f"; footprint {t['footprint'] / GB:.2f} GB" if "footprint" in t else ""
        print(f"  {t['real']:8.2f} s  {t['rss']:>14,d} bytes = {t['rss'] / GB:5.2f} GB{footprint}  {command}")


def report(paths, shown, bases=(), bases_shown=""):
    proofs, samples = parse(paths)
    if not proofs:
        sys.exit(f"{shown}: no RESULT prove line")
    base_proofs = parse(bases)[0] if bases else []
    recorded = recorded_counts()
    starts = f"projected from the proofs of GPT-2 124M on a GPU in: {bases_shown}; " if bases else ""
    print(f"measured inputs: {shown}; {starts}cycles and PGU of GPT-2 124M: research/runs/M3-exit-test.md")
    print_proofs(proofs, recorded)
    print_cpu_note(proofs)
    print_projections(proofs, recorded, base_proofs)
    print_full_request(proofs, recorded, base_proofs)
    print_samples(samples)
    print_tables([t for path in paths for t in sample_tables(path)])
    print_timed(paths)


USAGE = "usage: python3 -I model/m5_proof.py [file...] [--bases file], or python3 -I model/m5_proof.py --m6"


def main():
    args = sys.argv[1:]
    if args == ["--m6"]:
        report([M6_TRANSCRIPT], "research/runs/M6-exit-test.md", [DEFAULT_TRANSCRIPT], "research/runs/M5-exit-test.md")
        return
    bases = []
    if "--bases" in args:
        at = args.index("--bases")
        if at + 1 >= len(args) or args[at + 1].startswith("--"):
            sys.exit(USAGE)
        bases = [args[at + 1]]
        del args[at:at + 2]
    if any(a.startswith("--") for a in args) or (bases and not args):
        sys.exit(USAGE)
    # The files are named as they were given, so that a script that scrubs its own paths finds them.
    if args:
        report(args, ", ".join(args), bases, ", ".join(bases))
    else:
        report([DEFAULT_TRANSCRIPT], "research/runs/M5-exit-test.md")


if __name__ == "__main__":
    main()
