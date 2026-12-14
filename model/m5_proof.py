#!/usr/bin/env python3
"""Figures derived from proofs of the checked guest (milestones M5 and M6): the integer GPT-2 of SPEC-0003
proved with SP1's prover (design 2, specs/SPEC-0002-checked-matmul.md).

Run: python3 -I model/m5_proof.py [file...] [--bases file] [--against file...] [--beside file...]
     python3 -I model/m5_proof.py --m6
     python3 -I model/m5_proof.py --m8
     python3 -I model/m5_proof.py --m9
     python3 -I model/m5_proof.py --m10
     python3 -I model/m5_proof.py --permits FILE.prove.txt...
     python3 -I model/m5_proof.py --chunks FILE.prove.txt...

Nothing measured is typed in here. The measured inputs are read from a file, by default the
recorded transcript research/runs/M5-exit-test.md; the file may also be the output of
scripts/m5-exit-test.sh (at commit cc8f146) or the log of scripts/m5-gpu-run.sh alone, and after it the files of samples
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

--against file...: each proof of GPT-2 124M on a GPU in the file stands beside the proof of the same request
by another program in these files, with the two proving times and the two shares of samples with the GPU
idle; nothing else of them is used. --m8 reads the record of milestone M8, research/runs/M8-exit-test.md,
against the records of M5 and M6: the program of milestone M7 beside the program of milestone M3, which made
the proofs of those records, on the same model of card.

Where the cycles and the prover gas of a proof come from. SP1's provers report neither. A proof
made with `--count` has both in its line, from SP1's executor on the same inputs in the same
command. For a proof of GPT-2 124M made without it they are those of the recorded run of its own
program for a request of that size: the same program on the same request executes the same cycles.
The program of a proof is the hash of its verifying key (`vkey=` in its line); the records that print
the text of crates/verifier/program.txt pair that hash with the guest's file. The program of milestone
M3, which milestones M5 and M6 proved, has its runs in research/runs/M3-exit-test.md (model/m2_guest.py
parses it); the programs of milestone M7 have theirs in research/runs/M7-exit-test.md (model/m7_guest.py
parses it); the program of M7 on 64 + 64 tokens, which milestone M7 did not run, has its run in
research/runs/M8-64x64.md, the record of the proof of that request made after milestone M8, in a section
"### Step 64x64" that the same parser reads. All are imported, not copied.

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
  time and memory of the commands shown under /usr/bin/time;
- since milestone M8: the lines that SP1 prints at the level info while a proof is made (the run's option
  --log), each with the seconds since the line before; and, if the file has the readings of the container's
  /sys/fs/cgroup/cpu.stat that the record of M8 quotes, the CPU time and the throttling of the container
  while each proof was made, for the minutes with the GPU mostly idle and for the others.

Since milestone M9 (plan/BUILD-PLAN.md, "Milestone M9"): the log of scripts/m5-gpu-run.sh has a RUN line before
each proof with the settings of its run (a label, the CPUs it was given, the container's quota, every variable it
set), and its tables of samples have five more columns: the time of the sample and, from the container's cgroup,
the CPUs its processes used, the periods counted and those it was throttled in, and the seconds of throttling. For
a file with RUN lines this prints every proof of GPT-2 124M with the configuration of its run, its proving time,
the GPU's utilisation on average over its samples, the share of samples with the GPU at 0 %, the CPUs that the
container and the GPU server used on average, the share of periods throttled, and its proving time over that of
the first proof of the same request on the same machine; the machine is the part of the label before its first
"-" (scripts/m9-gpu-runs.sh, at commit cc8f146, labels the runs of its machine N mN-R1, mN-R2, ...). --beside file...: each proof of
GPT-2 124M on a GPU in the file stands beside the proof of the same request by the same program in these files.
--m9 reads the record of milestone M9, research/runs/M9-exit-test.md, beside the record of milestone M8.

Since milestone M10 (plan/BUILD-PLAN.md, "Milestone M10") a proof may be of a second model, Gemma 3 270M as the
integer model of SPEC-0004, by a second program with its own key. A proof is told by the size of its weights file,
which model/m10_gemma3.py derives from that specification; its cycles and prover gas are those of the recorded run
of its program in research/runs/M10-exit-test.md, which the same script parses. --m10 reads that record: every
proof with its configuration, the full request beside what the proof of 16 + 16 tokens projects for it, and each
proof beside the proof of the request of the same size of GPT-2 124M with the same settings in the record of
milestone M9, another model on another machine of the same kind, so no ratio there is of one thing changed.

--chunks FILE.prove.txt... (milestone M10): the same kind of file. From the lines `tracing chunk at clk range` that
SP1's core prover prints at level debug, one for each shard of the program's execution: how many shards, how long
each is on SP1's clock, by band of length; and, with the cycles of the proof's program from the records, what a
shard of each band holds per cycle if it was cut for its trace area, which is what cuts a shard unless a table
reaches its largest height (research/evidence/sp1-findings.md, section H16). The three constants of SP1 that this
needs are written here with where they were read; they are asserted from its source, not measured.

--permits FILE.prove.txt...: the output of a proof whose run raised the GPU server's log to level debug for the
targets of research/evidence/sp1-findings.md, section H15, with the table of samples of the same name beside it
(FILE.samples.csv). From the server's lines: the time between `Proving with mode` and `Destroying key`; every
release of the GPU permit, `permit acquired for` and the time it was held, so when it was taken; the kind of proof
that held it, from the spans the line names; and in each interval the line `Proving shard`, printed once the
shard's traces are on the card. Printed: how long the permit was held and free, how much of the holding came before
`Proving shard`, and for the samples with the GPU at 0 % whether the permit was held then, and if so whether before
or after that line. These files are not tracked: the record names them with their SHA-256.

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
M8_TRANSCRIPT = os.path.join(HERE, "..", "research", "runs", "M8-exit-test.md")
M9_TRANSCRIPT = os.path.join(HERE, "..", "research", "runs", "M9-exit-test.md")
# The proof of 64 + 64 tokens made after milestone M8; its record has the run of that request in SP1's executor.
M8_64_TRANSCRIPT = os.path.join(HERE, "..", "research", "runs", "M8-64x64.md")
M10_TRANSCRIPT = os.path.join(HERE, "..", "research", "runs", "M10-exit-test.md")
# The records that print the text of crates/verifier/program.txt, which pairs a key with a guest file.
KEY_RECORDS = [os.path.join(HERE, "..", "research", "runs", n)
               for n in ("M5-exit-test.md", "M7-exit-test.md", "M10-exit-test.md")]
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
# Since milestone M9 five more: the time of the sample, and the container's CPUs, periods, throttled periods and
# seconds of throttling since the sample before.
SAMPLES_HEADER_M9 = SAMPLES_HEADER_CPU + ",time_unix,container_cpus,periods,throttled_periods,throttled_s"
RE_SAMPLES_ROW_M9 = re.compile(r"^(\d+),(\d+),(\d+),(\d+),(\d*),([0-9.]*),([0-9.]*),([0-9.]*),"
                               r"([0-9.]*),([0-9.]*),(\d*),(\d*),([0-9.]*)$")
RE_RUN = re.compile(r"^RUN (proof=.*)$")
RE_SAMPLES_FILE = re.compile(r"([^\s/]+)\.samples\.csv")
# The lines of scripts/m5-gpu-run.sh around a proof, and SP1's own lines (with --log), whose colours the
# terminal codes of its logger may still be in.
RE_ANSI = re.compile(r"\x1b\[[0-9;]*m")
RE_RUN_START = re.compile(r"^start (\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d)Z: proof (\S+), prover \S+, compressed$")
RE_RUN_END = re.compile(r"^end   (\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d)Z: proof (\S+), exit code (\d+), (\d+) s by the clock")
RE_SP1_LINE = re.compile(r"^(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\.\d+)Z\s+(INFO|WARN|ERROR)\s+(?:sp1_gpu_server::server: )?(.*)$")
# One reading of /sys/fs/cgroup/cpu.stat: the time (seconds since 1970, UTC) and the counters of the file.
RE_CGROUP = re.compile(r"^(\d{9,11}) usage_usec (\d+) user_usec \d+ system_usec \d+ nr_periods (\d+) "
                       r"nr_throttled (\d+) throttled_usec (\d+)\b")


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
            sys.exit(f"{path} does not exist; scripts/m5-exit-test.sh at commit cc8f146 makes a run")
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
            if line in (SAMPLES_HEADER, SAMPLES_HEADER_CPU, SAMPLES_HEADER_M9):
                rows = []
                tables.append((name, rows))
                continue
            m = RE_SAMPLES_ROW.match(line) or RE_SAMPLES_ROW_CPU.match(line) or RE_SAMPLES_ROW_M9.match(line)
            if m and rows is not None:
                # The first five columns as integers; the others, if any, as numbers or None.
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
    milestone M3 from its record, each program of milestone M7 from the record of M7, and the program of M7
    on 64 + 64 tokens from the record of its proof made after milestone M8. A program is (bytes, sha256) of its
    guest file."""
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
    if os.path.exists(M8_64_TRANSCRIPT):
        for name, _, runs in load("m7_guest").parse(M8_64_TRANSCRIPT):
            for r in runs:
                out.setdefault((r["program"], r["size"]),
                               (r["cycles"], r["gas"], f"research/runs/M8-64x64.md, step {name}"))
    if os.path.exists(M10_TRANSCRIPT):
        # The second model, by the second program: the runs of the exit test of part A of milestone M10.
        for size, r in load("m10_gemma3").parse_runs(M10_TRANSCRIPT).items():
            if r["program"]:
                out.setdefault((r["program"], size), (r["cycles"], r["gas"], "the record of milestone M10"))
    return out


def is_gpt2(p):
    return p.get("weights_bytes") == GPT2_WEIGHTS_BYTES


_models = {}


def models():
    """{size of the integer weights file, as the RESULT lines print it: name of the model}. The size of the
    second model's file is derived from its specification by model/m10_gemma3.py, not typed here."""
    if not _models:
        _models[GPT2_WEIGHTS_BYTES] = "GPT-2 124M"
        _models[str(sum(load("m10_gemma3").weights_file_bytes()))] = "Gemma 3 270M"
    return _models


def is_model(p):
    """A proof of one of the models that have recorded runs, not of a synthetic model."""
    return p.get("weights_bytes") in models()


def model_name(p):
    return models()[p["weights_bytes"]]


def names_of(proofs):
    """The models of these proofs, for a heading: "GPT-2 124M" if there is none of another."""
    names = sorted({model_name(p) for p in proofs if is_model(p)}, key=list(models().values()).index)
    return " and ".join(names) if names else "GPT-2 124M"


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
    if is_model(p) and program and (program, request_of(p)) in recorded:
        return recorded[(program, request_of(p))]
    return None


def title(p):
    if p["command"] == "prove-elf":
        return f"another program, prover {p['prover']}, {p['kind']}"
    model = model_name(p) if is_model(p) else f"a synthetic model ({int(p['weights_bytes']):,d} bytes of weights)"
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
        if (is_model(p) and p["prover"] == "cuda" and p["kind"] == "compressed" and p["public_values_bytes"] != "0"
                and counts_of(p, recorded, keys)):
            base.setdefault((program_of(p, keys), request_of(p)), p)
    return base


def print_projections(proofs, recorded, bases=()):
    """One block for each request that was proved, the first proof of it, and that a larger request follows.
    The proofs of `bases` may start a projection; only those of `proofs` stand beside one."""
    base = projection_bases(list(bases) + proofs, recorded)
    if not base:
        print("== projections")
        uncounted = [p for p in proofs if is_model(p) and p["prover"] == "cuda" and p["kind"] == "compressed"]
        if uncounted:
            print(f"  none: no compressed proof of {names_of(uncounted)} made with SP1's CUDA prover in the file has the "
                  f"cycles of its program on record (the hash of its key is paired with no guest file by a record)")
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
            if (is_model(p) and request_of(p) == target and p["prover"] == "cuda" and p["kind"] == "compressed"
                    and program_of(p) == program):
                t = float(p["prove_s"])
                print(f"    proved in {t:,.3f} s (measured): {t / by_cycles:.3f} times the projection by cycles, "
                      f"{t / by_gas:.3f} times the one by PGU (derived)")


def print_full_request(proofs, recorded, bases=()):
    """The proof of the full request beside what each proof of a smaller request projects for it: the same
    arithmetic as print_projection, gathered in one place for the request that the yardstick is about."""
    full = [p for p in proofs if is_model(p) and request_of(p) == FULL and p["prover"] == "cuda" and p["kind"] == "compressed"]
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


def epoch(text):
    """Seconds since 1970 of a UTC time written as 2026-11-24T02:03:58 or with a fraction of a second."""
    import calendar
    whole, _, fraction = text.partition(".")
    seconds = calendar.timegm(tuple(int(x) for x in re.split(r"[-T:]", whole)) + (0, 0, 0))
    return seconds + float("0." + fraction) if fraction else seconds


def run_lines(path):
    """The lines of a file with the terminal codes of colours taken out."""
    with open(path, encoding="utf-8") as f:
        return [RE_ANSI.sub("", line.rstrip("\n")) for line in f]


def windows(paths):
    """[(name, start, end)] of each proof that scripts/m5-gpu-run.sh started and ended, in seconds since
    1970, from its lines `start` and `end` (whole seconds, as the script prints them). Every run makes the
    smallest proof first, so a name may come more than once."""
    starts, out = {}, []
    for path in paths:
        for line in run_lines(path):
            m = RE_RUN_START.match(line)
            if m:
                starts[m.group(2)] = epoch(m.group(1))
                continue
            m = RE_RUN_END.match(line)
            if m and m.group(2) in starts:
                out.append((m.group(2), starts.pop(m.group(2)), epoch(m.group(1))))
    return out


RE_TABLE_NAME = re.compile(r"^gpu-(\S+)-(\d{8})T(\d{6})Z$")


def window_of(table, spans):
    """The proof that a table of samples belongs to: its file is named gpu-NAME-STAMP, STAMP the time its
    run started, a moment before the line `start` of the first proof of the run. The first proof of that
    name that started at that time or after it."""
    m = RE_TABLE_NAME.match(table)
    if not m:
        return None
    d, t = m.group(2), m.group(3)
    stamp = epoch(f"{d[:4]}-{d[4:6]}-{d[6:]}T{t[:2]}:{t[2:4]}:{t[4:]}")
    later = [w for w in spans if w[0] == m.group(1) and w[1] >= stamp]
    return min(later, key=lambda w: w[1]) if later else None


def stage_lines(path):
    """[(proof, [(time, text)])]: SP1's lines at the level info or above, by proof. The script prints the
    output of a proof after its line `end`, so a line of SP1 belongs to the proof of the last line `start`
    or `end` above it. A line that is the same as one before it, to the digit, is taken once."""
    out, name, seen = [], None, set()
    for line in run_lines(path):
        m = RE_RUN_START.match(line) or RE_RUN_END.match(line)
        if m:
            name = m.group(2)
            continue
        m = RE_SP1_LINE.match(line)
        if m and name and line not in seen:
            seen.add(line)
            if not out or out[-1][0] != name:
                out.append((name, []))
            out[-1][1].append((epoch(m.group(1)), m.group(3)))
    return out


def print_stages(paths):
    groups = [g for path in paths for g in stage_lines(path)]
    if not groups:
        return
    print("== SP1's own lines while each proof was made (the option --log; level info), with the seconds since the "
          "line before (times measured, differences derived)")
    print("  Between two of these lines SP1 prints nothing at this level.")
    for name, lines in groups:
        print(f"  {name}: {len(lines)} lines over {lines[-1][0] - lines[0][0]:,.3f} s")
        before = lines[0][0]
        for t, text in lines:
            print(f"    {t - before:10.3f}  {text}")
            before = t


def cgroup_quota(paths):
    """(quota, period) in microseconds from a quoted reading of /sys/fs/cgroup/cpu.max: the line after
    `== /sys/fs/cgroup/cpu.max`; None if the files have none, or if the quota is `max`, no limit."""
    for path in paths:
        lines = run_lines(path)
        for here, after in zip(lines, lines[1:]):
            m = re.match(r"^(\d+) (\d+)$", after)
            if here == "== /sys/fs/cgroup/cpu.max" and m:
                return int(m.group(1)), int(m.group(2))
    return None


def cgroup_readings(paths):
    rows = []
    for path in paths:
        for line in run_lines(path):
            m = RE_CGROUP.match(line)
            if m:
                rows.append(tuple(int(x) for x in m.groups()))
    return sorted(set(rows))


def idle_share(rows, start, a, b):
    """The samples of a table taken between a and b (seconds since 1970) and how many had the GPU at 0 %; a
    sample's time is the start of its proof plus its first column."""
    inside = [r for r in rows if a <= start + r[0] < b]
    return len(inside), sum(r[2] == 0 for r in inside)


def print_throttling(paths, tables):
    readings = cgroup_readings(paths)
    if len(readings) < 2:
        return
    spans = windows(paths)
    print("== the container's CPU time and throttling while each proof was made: readings of /sys/fs/cgroup/cpu.stat "
          "about once a minute (counters measured; CPUs, shares and seconds derived)")
    print("  A period is the 0.1 s over which the container's quota of CPU time is counted (cpu.max, quoted in the "
          "record); a throttled period is one in which it used up its quota and its processes waited.")
    quota = cgroup_quota(paths)
    if quota:
        print(f"  the quota: {quota[0]:,d} microseconds of CPU time in every period of {quota[1]:,d} (measured), that is "
              f"{quota[0] / quota[1]:.2f} CPUs (derived)")
    for name, rows in tables:
        span = window_of(name, spans)
        if span is None:
            continue
        proof, start, end = span
        inside = [r for r in readings if start <= r[0] <= end]
        if len(inside) < 2:
            print(f"  {proof}: fewer than two readings while it was made")
            continue
        def summary(pairs):
            seconds = sum(b[0] - a[0] for a, b in pairs)
            used = sum(b[1] - a[1] for a, b in pairs) / 1e6
            periods = sum(b[2] - a[2] for a, b in pairs)
            throttled = sum(b[3] - a[3] for a, b in pairs)
            waited = sum(b[4] - a[4] for a, b in pairs) / 1e6
            return (f"{used:,.0f} s of CPU time in {seconds:,d} s, {used / seconds:.2f} CPUs on average; throttled in "
                    f"{throttled:,d} of {periods:,d} periods ({100 * throttled / max(periods, 1):.1f} %), {waited:,.1f} s "
                    f"of throttling")
        pairs = list(zip(inside, inside[1:]))
        print(f"  {proof}: {len(inside)} readings from {inside[0][0] - start:,d} s to {inside[-1][0] - start:,d} s after its "
              f"start: {summary(pairs)}")
        idle, other = [], []
        for a, b in pairs:
            n, zero = idle_share(rows, start, a[0], b[0])
            if n:
                (idle if 2 * zero > n else other).append((a, b))
        for what, group in [("more than half of the samples with the GPU at 0 %", idle),
                            ("half of the samples or fewer with the GPU at 0 %", other)]:
            if group:
                print(f"    the {len(group)} intervals with {what}: {summary(group)}")
            else:
                print(f"    no interval with {what}")


def run_fields(text):
    """The fields of a RUN line: every `key=value`, the settings `env=NAME=VALUE` in a list of their own."""
    out = {"env": []}
    for item in text.split():
        key, _, value = item.partition("=")
        if key == "env":
            out["env"].append(value)
        else:
            out[key] = value
    return out


def configurations(paths):
    """[dict] of every proof of the files that a RUN line names, in order: the RUN line's fields (`run`), the
    proof's name, start and end (seconds since 1970, as the lines `start` and `end` print them) and its RESULT
    line's fields (`result`), which comes after its line `end`. The lines at the end of a run repeat RUN and
    RESULT; a proof is taken once, at its line `start`."""
    out = []
    for path in paths:
        pending = None
        for line in run_lines(path):
            m = RE_RUN.match(line)
            if m:
                pending = run_fields(m.group(1))
                continue
            m = RE_RUN_START.match(line)
            if m:
                if pending and pending.get("proof") == m.group(2):
                    out.append({"run": pending, "name": m.group(2), "start": epoch(m.group(1)), "end": None,
                                "result": None, "path": path})
                pending = None
                continue
            m = RE_RUN_END.match(line)
            if m and out and out[-1]["name"] == m.group(2) and out[-1]["end"] is None and out[-1]["path"] == path:
                out[-1]["end"] = epoch(m.group(1))
                continue
            m = RE_PROVE.match(line)
            if m and out and out[-1]["end"] is not None and out[-1]["result"] is None and out[-1]["path"] == path:
                out[-1]["result"] = dict(fields(m.group(2)), command=m.group(1))
    return out


def table_stats(rows):
    """Averages and shares of a table of samples: GPU utilisation, samples at 0 %, and where the columns are
    there, the CPUs of the GPU server and of the container and the share of periods throttled."""
    mean = lambda xs: sum(xs) / len(xs) if xs else None
    util = [r[2] for r in rows]
    server = [r[6] / 100 for r in rows if len(r) > 6 and r[6] is not None]
    container = [r[9] for r in rows if len(r) > 9 and r[9] is not None]
    periods = int(sum(r[10] for r in rows if len(r) > 11 and r[10] is not None and r[11] is not None))
    throttled = int(sum(r[11] for r in rows if len(r) > 11 and r[10] is not None and r[11] is not None))
    return {"samples": len(rows), "util": mean(util), "zero": util.count(0), "server": mean(server),
            "container": mean(container), "periods": periods, "throttled": throttled}


def describe_run(run):
    cpus = run.get("cpus", "all")
    where = "every CPU" if cpus == "all" else f"{cpus} CPUs ({run.get('cpu_list', '?')})"
    quota = run.get("cpu_quota", "none")
    where += f"; the container's quota {quota} CPUs" if quota not in ("none", "max") else "; no quota of CPUs"
    settings = [e for e in run["env"] if not e.startswith("RUST_LOG=")]
    return where, ", ".join(settings) if settings else "SP1's defaults"


def print_configurations(paths, tables):
    configs = [c for c in configurations(paths) if c["result"] and is_model(c["result"])
               and c["result"].get("prover") == "cuda"]
    if not configs:
        return
    of = names_of([c["result"] for c in configs])
    spans = [(c["name"], c["start"], c["end"]) for c in configs if c["end"] is not None]
    stats = {}
    for name, rows in tables:
        span = window_of(name, spans)
        if span is not None:
            stats.setdefault(span, table_stats(rows))
    print(f"== every proof of {of} with the configuration of its run (its RUN line; proving times, samples and "
          "counters measured; averages, shares and ratios derived). One proof of each configuration: a ratio between "
          "two of them is of two runs, not of two configurations")
    first = {}
    rows_out = []
    for c in configs:
        run, result = c["run"], c["result"]
        label = run.get("label", "-")
        machine = label.split("-", 1)[0] if "-" in label else label
        t = float(result["prove_s"])
        key = (machine, request_of(result))
        base = first.setdefault(key, (label, t))
        where, settings = describe_run(run)
        st = stats.get((c["name"], c["start"], c["end"]))
        log = "; SP1's log raised by RUST_LOG" if any(e.startswith("RUST_LOG=") for e in run["env"]) else ""
        print(f"  {label}, {result['prompt']} + {result['reply']} tokens: {where}; {settings}{log}")
        line = (f"     proving {t:,.3f} s, {t / base[1]:.3f} times the first proof of this request on machine {machine} "
                f"({base[0]})")
        cells = [label, f"{result['prompt']} + {result['reply']}", run.get("cpus", "all"), settings,
                 f"{t:,.3f}", f"{t / base[1]:.3f}"]
        if st:
            line += (f"; {st['samples']} samples: the GPU {st['util']:.1f} % on average, at 0 % in {st['zero']} of them "
                     f"({100 * st['zero'] / st['samples']:.1f} %)")
            cells += [f"{st['util']:.1f}", f"{100 * st['zero'] / st['samples']:.1f}"]
            cpus = []
            if st["container"] is not None:
                cpus.append(f"the container {st['container']:.2f}")
            if st["server"] is not None:
                cpus.append(f"the GPU server {st['server']:.2f}")
            if cpus:
                line += "; CPUs used on average: " + ", ".join(cpus)
            if st["periods"]:
                line += f"; throttled in {st['throttled']:,d} of {st['periods']:,d} periods ({100 * st['throttled'] / st['periods']:.1f} %)"
            cells += [f"{st['container']:.2f}" if st["container"] is not None else "-",
                      f"{st['server']:.2f}" if st["server"] is not None else "-",
                      f"{100 * st['throttled'] / st['periods']:.1f} %" if st["periods"] else "-"]
        else:
            line += "; no table of samples"
            cells += ["-"] * 5
        print(line)
        rows_out.append(cells)
    # The first proof of a request on each machine beside the first on the machine before it in the file: the same
    # configuration only if their RUN lines say so, which the line names.
    seen = {}
    for c in configs:
        label = c["run"].get("label", "-")
        machine = label.split("-", 1)[0] if "-" in label else label
        key = request_of(c["result"])
        seen.setdefault(key, {}).setdefault(machine, (label, float(c["result"]["prove_s"]), describe_run(c["run"])[1]))
    for key, machines in seen.items():
        items = list(machines.values())
        for (la, ta, sa), (lb, tb, sb) in zip(items, items[1:]):
            same = "the same settings" if sa == sb else "other settings"
            print(f"  {key[0]} + {key[1]} tokens, the first proof on each of two machines, with {same}: {la} {ta:,.3f} s, "
                  f"{lb} {tb:,.3f} s; {la} over {lb} {ta / tb:.3f}, {lb} over {la} {tb / ta:.3f}")
    print("  As a table:")
    print("  | Run | Tokens | CPUs | Settings | Proving, s | Over the first on its machine | GPU, mean % | Samples at 0 %, "
          "% | Container CPUs, mean | GPU server CPUs, mean | Periods throttled |")
    print("  |---|---|---|---|---|---|---|---|---|---|---|")
    for cells in rows_out:
        print("  | " + " | ".join(cells) + " |")


RE_DEBUG_LINE = re.compile(r"^(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\.\d+)Z\s+(TRACE|DEBUG|INFO|WARN|ERROR)\s+(.*)$")
RE_PERMIT = re.compile(r"^(.*?)sp1_hypercube::prover::permits: permit acquired for (\S+)\s*$")
RE_PROVING_SHARD = re.compile(r"^(.*?)sp1_gpu_jagged_tracegen(?:::\S+)?: Proving shard\s*$")
RE_TASK = re.compile(r"ProveShard\{[^}]*task_id=([^ }]+)[^}]*\}")
RE_TRACING_CHUNK = re.compile(r"sp1_prover::worker::prover::core: tracing chunk at clk range")
DURATION_UNITS = {"s": 1.0, "ms": 1e-3, "µs": 1e-6, "us": 1e-6, "ns": 1e-9}


def duration(text):
    """Seconds of a Duration as Rust's Debug prints it: 1.5s, 812.3ms, 45.6µs, 123ns."""
    m = re.match(r"^([0-9.]+)(s|ms|µs|us|ns)$", text)
    if not m:
        raise ValueError(f"not a duration: {text}")
    return float(m.group(1)) * DURATION_UNITS[m.group(2)]


def permit_kind(spans):
    """The kind of proof that held a permit, by the spans its line names (sp1-findings.md, H15): a core worker's
    `core setup and prove` (or `core prove with pk` with a fixed key), its `normalize prove shard`, a compress
    proof of the tree (task `RecursionReduce`, `main_tracegen`), and the set-up of a key (`setup_tracegen`)."""
    if "core setup and prove" in spans:
        return "a core shard"
    if "core prove with pk" in spans:
        return "a core shard, with the fixed key"
    if "normalize prove shard" in spans:
        return "a normalize proof"
    if "RecursionReduce" in spans:
        return "a compress proof"
    if "setup_tracegen" in spans:
        return "the set-up of a key"
    return "other"


def permit_intervals(path, tasks=None):
    """(window, intervals, shards): the proving window (start, end) from the server's lines, every permit as
    (taken, released, kind) and the times of the lines `Proving shard`, all in seconds since 1970. If `tasks` is a
    dict, it gets for every task of a core shard (its span `ProveShard`, by task id) the time of its line `tracing
    chunk at clk range` and its permits, as {"start": t, "permits": [(taken, released, kind)]}."""
    window, intervals, shards = [None, None], [], []
    for line in run_lines(path):
        m = RE_DEBUG_LINE.match(line)
        if not m:
            continue
        t, rest = epoch(m.group(1)), m.group(3)
        if rest.endswith("Proving with mode: Compressed") and window[0] is None:
            window[0] = t
        elif rest.endswith("Destroying key"):
            window[1] = t
        mp = RE_PERMIT.match(rest)
        task = RE_TASK.search(rest) if tasks is not None else None
        if mp:
            held = duration(mp.group(2))
            intervals.append((t - held, t, permit_kind(mp.group(1))))
            if task:
                tasks.setdefault(task.group(1), {"start": None, "permits": []})["permits"].append(intervals[-1])
            continue
        if task and RE_TRACING_CHUNK.search(rest):
            tasks.setdefault(task.group(1), {"start": None, "permits": []})["start"] = t
        if RE_PROVING_SHARD.match(rest):
            shards.append(t)
    return tuple(window), intervals, shards


def print_permits(paths):
    print("== the GPU permit of SP1's server while each proof was made, from its lines at level debug "
          "(research/evidence/sp1-findings.md, section H15; times measured, sums and shares derived)")
    print("  The server has one permit; a proof holds it from before its shard's traces are on the card until the "
          "shard is proved. `Proving shard` is printed once the traces are on the card.")
    import bisect
    for path in paths:
        name = os.path.basename(path).replace(".prove.txt", "")
        tasks = {}
        (start, end), intervals, shards = permit_intervals(path, tasks)
        if start is not None and end is None and intervals:
            # Seen once, in the output of a proof that ended as it should (milestone M10, the full request): the
            # server's last line is missing. The window then ends where the last permit was released.
            end = max(b for _, b, _ in intervals)
            print(f"  {name}: no line `Destroying key` in this output; the end is taken as the release of the last permit")
        if start is None or end is None:
            print(f"  {name}: no `Proving with mode` and `Destroying key` lines")
            continue
        inside = sorted((a, b, k) for a, b, k in intervals if b > start and a < end)
        shards.sort()
        span = end - start
        held = sum(min(b, end) - max(a, start) for a, b, _ in inside)
        print(f"  {name}: {span:,.3f} s from `Proving with mode` to `Destroying key`; {len(inside):,d} permits released in "
              f"it, held {held:,.1f} s in all ({100 * held / span:.1f} %), free {span - held:,.1f} s")
        # One permit (sp1-findings.md, H15): no interval may begin before the one before it ended.
        gaps = [b[0] - a[1] for a, b in zip(inside, inside[1:])]
        if gaps:
            overlaps = sum(g < 0 for g in gaps)
            print(f"    {'no two permits overlapped' if not overlaps else f'{overlaps} permits began before the one before ended'}; "
                  f"the shortest time from a release to the next taking {1000 * min(gaps):.3f} ms")
        kinds = {}
        waits = []
        for a, b, k in inside:
            i = bisect.bisect_left(shards, a)
            first = shards[i] if i < len(shards) and shards[i] <= b else None
            wait = (first - a) if first is not None else None
            e = kinds.setdefault(k, [0, 0.0, 0.0, 0])
            e[0] += 1
            e[1] += b - a
            if wait is not None:
                e[2] += wait
                e[3] += 1
                waits.append(wait)
        for k, (n, h, w, nw) in sorted(kinds.items(), key=lambda x: -x[1][1]):
            print(f"    {k}: {n:,d} permits, held {h:,.1f} s; before its `Proving shard` {w:,.1f} s of it "
                  f"({100 * w / h if h else 0:.1f} %, over the {nw:,d} with such a line)")
        if waits:
            waits.sort()
            print(f"    from taking a permit to its `Proving shard`: {sum(waits):,.1f} s in all, median {waits[len(waits) // 2]:.3f} s, "
                  f"largest {waits[-1]:.3f} s")
        # Where the permit was free: before the first permit, after the last core shard's (the end of the proof,
        # when only recursion proofs are left), and between.
        cores = [x for x in inside if x[2].startswith("a core shard")]
        if inside and cores:
            head = max(inside[0][0] - start, 0.0)
            last_core = cores[-1][1]
            tail_held = sum(min(b, end) - max(a, last_core) for a, b, _ in inside if b > last_core)
            tail = end - last_core
            middle = (span - held) - head - (tail - tail_held)
            print(f"    the permit free: {head:,.1f} s before the first permit; {tail - tail_held:,.1f} s of the "
                  f"{tail:,.1f} s after the last core shard's permit, when only recursion proofs were left; "
                  f"{middle:,.1f} s between")
        print_tasks(tasks, span)
        samples = path.replace(".prove.txt", ".samples.csv")
        if not os.path.exists(samples):
            print("    no table of samples beside it")
            continue
        rows = [r for _, rs in sample_tables(samples) for r in rs if len(r) > 8 and r[8] is not None]
        idle = [r for r in rows if r[2] == 0 and start <= r[8] <= end]
        counts = {"held, before its `Proving shard`": 0, "held, after its `Proving shard`": 0, "free": 0}
        starts = [a for a, _, _ in inside]
        for r in idle:
            t = r[8]
            j = bisect.bisect_right(starts, t) - 1
            if j >= 0 and inside[j][0] <= t <= inside[j][1]:
                a, b, _ = inside[j]
                i = bisect.bisect_left(shards, a)
                first = shards[i] if i < len(shards) and shards[i] <= b else None
                counts["held, before its `Proving shard`" if first is None or t < first else "held, after its `Proving shard`"] += 1
            else:
                counts["free"] += 1
        busy = [r for r in rows if start <= r[8] <= end]
        print(f"    samples inside that time: {len(busy)}, with the GPU at 0 % in {len(idle)}; at those moments the permit was "
              + "; ".join(f"{what} in {n}" for what, n in counts.items()))


def print_tasks(tasks, span):
    """The steps of a core worker's task, from its lines: from `tracing chunk at clk range` (the record of the
    shard, then its traces, made on the CPU) to taking the core shard's permit; holding it; from releasing it to
    taking the normalize proof's permit (on the CPU: the verification of the shard proof, if on, and the run of
    the recursion program); holding that one. The tasks in flight on average are the sum of their times over the
    proving time."""
    steps = {"before the core permit": [], "core permit held": [], "between the two permits": [],
             "normalize permit held": []}
    total = 0.0
    for task in tasks.values():
        core = [x for x in task["permits"] if x[2].startswith("a core shard")]
        norm = [x for x in task["permits"] if x[2] == "a normalize proof"]
        if task["start"] is None or len(core) != 1 or len(norm) != 1:
            continue
        (ca, cb, _), (na, nb, _) = core[0], norm[0]
        steps["before the core permit"].append(ca - task["start"])
        steps["core permit held"].append(cb - ca)
        steps["between the two permits"].append(na - cb)
        steps["normalize permit held"].append(nb - na)
        total += nb - task["start"]
    n = len(steps["core permit held"])
    if not n:
        return
    def median(xs):
        xs = sorted(xs)
        return xs[len(xs) // 2]
    print(f"    the {n:,d} tasks of a core shard with both permits, each from its `tracing chunk at clk range`: "
          + "; ".join(f"{what} {sum(xs):,.1f} s in all, median {median(xs):.3f} s" for what, xs in steps.items())
          + f"; {total / span:.2f} tasks in flight on average")


def print_beside(proofs, beside):
    """Each proof of GPT-2 124M on a GPU beside the proof of the same request by the same program in `beside`."""
    if not beside:
        return
    others, _ = parse(beside)
    keys = program_keys()
    print("== each proof beside the proof of the same request by the same program in the other record (proving times "
          "measured, ratios derived; one proof each, so a ratio is of two runs)")
    for p in proofs:
        if not (is_model(p) and p["prover"] == "cuda" and p["kind"] == "compressed"):
            continue
        for b in others:
            if (is_model(b) and b["prover"] == "cuda" and b["kind"] == "compressed" and request_of(b) == request_of(p)
                    and program_of(b, keys) == program_of(p, keys)):
                t, u = float(p["prove_s"]), float(b["prove_s"])
                print(f"  {p['prompt']} + {p['reply']} tokens: {t:,.3f} s of proving here, {u:,.3f} s there: {t / u:.3f} times")
                break


def print_against(proofs, against):
    """Each proof of GPT-2 124M on a GPU beside the proof of the same request by another program in `against`."""
    if not against:
        return
    others, _ = parse(against)
    tables = {}
    for path in list(against):
        for name, rows in sample_tables(path):
            tables.setdefault(name, rows)
    keys = program_keys()
    recorded = recorded_counts()
    def idle(p, table_list):
        size = f"{p['prompt']}x{p['reply']}"
        for name, rows in table_list:
            if f"-{size}-" in name:
                zero = sum(r[2] == 0 for r in rows)
                return f"GPU at 0 % in {zero} of {len(rows)} samples ({100 * zero / len(rows):.1f} %)"
        return "no table of samples"
    print("== each proof beside the proof of the same request by another program, on the same model of card (proving "
          "times and samples measured, ratios derived)")
    for p in proofs:
        if not (is_gpt2(p) and p["prover"] == "cuda" and p["kind"] == "compressed"):
            continue
        program = program_of(p, keys)
        for b in others:
            if not (is_gpt2(b) and b["prover"] == "cuda" and b["kind"] == "compressed" and request_of(b) == request_of(p)):
                continue
            other = program_of(b, keys)
            if other == program:
                continue
            t, u = float(p["prove_s"]), float(b["prove_s"])
            line = (f"  {p['prompt']} + {p['reply']} tokens: {t:,.3f} s of proving with the program of key "
                    f"{p['vkey'][:12]}, {u:,.3f} s with that of key {b['vkey'][:12]}: {t / u:.3f} times")
            mine, theirs = recorded.get((program, request_of(p))), recorded.get((other, request_of(b)))
            if mine and theirs:
                line += (f"; its cycles are {mine[0] / theirs[0]:.3f} times and its PGU {mine[1] / theirs[1]:.3f} times "
                         f"those of the other ({mine[2]}; {theirs[2]})")
            print(line)
            print(f"    samples: {idle(p, current_tables)} for the first, {idle(b, list(tables.items()))} for the second")


def print_other_model(paths, others, others_shown):
    """Each proof of a model on a GPU beside the proof of the request of the same size of another model, made
    with the same settings, in the records `others`: the two proving times, the cycles and the prover gas of the
    two programs, and what a second of proving did of each."""
    if not others:
        return
    recorded, keys = recorded_counts(), program_keys()
    mine = [c for c in configurations(paths) if c["result"] and is_model(c["result"])
            and c["result"].get("prover") == "cuda" and c["result"].get("kind") == "compressed"]
    theirs = [c for c in configurations(others) if c["result"] and is_model(c["result"])
              and c["result"].get("prover") == "cuda" and c["result"].get("kind") == "compressed"]
    print(f"== each proof beside the proof of the request of the same size of the other model, with the same settings, "
          f"in {others_shown} (proving times, cycles and PGU measured; ratios and rates derived). Two models, two "
          f"programs, two machines and one proof each: no ratio here is of one thing changed")
    for c in mine:
        p = c["result"]
        settings = describe_run(c["run"])[1]
        match = [o for o in theirs if request_of(o["result"]) == request_of(p)
                 and model_name(o["result"]) != model_name(p) and describe_run(o["run"])[1] == settings]
        if not match:
            print(f"  {p['prompt']} + {p['reply']} tokens ({settings}): no proof of another model with these settings there")
            continue
        o = match[-1]
        q = o["result"]
        t, u = float(p["prove_s"]), float(q["prove_s"])
        print(f"  {p['prompt']} + {p['reply']} tokens, {settings}:")
        print(f"     {model_name(p)}, run {c['run'].get('label', '-')}: {t:,.3f} s of proving; {model_name(q)}, run "
              f"{o['run'].get('label', '-')}: {u:,.3f} s; the first over the second {t / u:.3f}")
        a, b = counts_of(p, recorded, keys), counts_of(q, recorded, keys)
        if a and b:
            print(f"     cycles {a[0]:,d} against {b[0]:,d}, {a[0] / b[0]:.3f} times; PGU {a[1]:,d} against {b[1]:,d}, "
                  f"{a[1] / b[1]:.3f} times ({a[2]}; {b[2]})")
            print(f"     per second of proving: {a[0] / t:,.0f} cycles and {a[1] / t:,.0f} PGU against {b[0] / u:,.0f} "
                  f"and {b[1] / u:,.0f}: {(a[0] / t) / (b[0] / u):.3f} and {(a[1] / t) / (b[1] / u):.3f} times")
            print(f"     the proving time of {model_name(q)} times the ratio of PGU would be {u * a[1] / b[1]:,.0f} s; "
                  f"the proof took {t / (u * a[1] / b[1]):.3f} times that")


# What cuts a shard, read in SP1's source at release 6.10.0 (research/evidence/sp1-findings.md, section H16): a
# shard ends when its trace area reaches ELEMENT_THRESHOLD or a table reaches 2^22 rows
# (sp1-core-executor, src/opts.rs and src/vm/shapes.rs, `check_shard_limit`). A word of memory that an instruction
# touches for the first time in a shard adds one row of the table MemoryLocal and two of the table Global
# (`update_heights_and_area`), whose costs per row are in src/artifacts/rv64im_costs.json. Asserted from that source.
SP1_ELEMENT_THRESHOLD = (1 << 28) + (1 << 27)
SP1_COST_MEMORY_LOCAL, SP1_COST_GLOBAL = 20, 241
SP1_COST_FIRST_TOUCH = SP1_COST_MEMORY_LOCAL + 2 * SP1_COST_GLOBAL
RE_CHUNK = re.compile(r"tracing chunk at clk range: (\d+)\.\.(\d+)")
BAND = 2_000_000                # the width of a band of shard lengths, in units of SP1's clock


def chunk_spans(path):
    """[(first, end)] of the shards of a proof's execution, sorted, and the fields of its RESULT line if the
    file has one."""
    spans, result = [], None
    for line in run_lines(path):
        m = RE_CHUNK.search(line)
        if m:
            spans.append((int(m.group(1)), int(m.group(2))))
            continue
        m = RE_PROVE.match(line)
        if m:
            result = dict(fields(m.group(2)), command=m.group(1))
    return sorted(spans), result


def weight_pass_step():
    """Cycles of one step of the pass over a weight matrix in the checked guest of the second model: the cycles
    of its regions `weight-pass-*` over the weights of the file, from the record of milestone M10. None without
    that record."""
    if not os.path.exists(M10_TRANSCRIPT):
        return None
    m10 = load("m10_gemma3")
    run = m10.parse_runs(M10_TRANSCRIPT).get((16, 16))
    if not run:
        return None
    cycles = sum(c for name, (c, _) in run["regions"].items() if name.startswith("weight-pass-"))
    weights = m10.weights_file_bytes()[2]
    return cycles / weights, cycles, weights


def print_chunks(paths):
    print("== the shards of each proof's execution, from the lines `tracing chunk at clk range` of its output (ranges "
          "measured; counts, means and shares derived). A band is 2 million units of SP1's clock wide; bands with "
          "fewer than 1 % of the shards are left out")
    recorded, keys = recorded_counts(), program_keys()
    commonest = {}
    for path in paths:
        name = os.path.basename(path).replace(".prove.txt", "")
        spans, result = chunk_spans(path)
        if not spans:
            print(f"  {name}: no line `tracing chunk at clk range`")
            continue
        lengths = [b - a for a, b in spans]
        total = sum(lengths)
        gaps = sum(1 for (_, b), (c, _) in zip(spans, spans[1:]) if b != c)
        counts = counts_of(result, recorded, keys) if result and "prompt" in result else None
        per_cycle = total / counts[0] if counts else None
        what = f"{model_name(result)}, {result['prompt']} + {result['reply']} tokens: " if result and is_model(result) else ""
        print(f"  {name}: {what}{len(spans):,d} shards over {total:,d} units of the clock, "
              f"{'one after the other without a gap' if not gaps else f'{gaps} gaps between them'}; the shortest "
              f"{min(lengths):,d}, the longest {max(lengths):,d}")
        if per_cycle:
            print(f"    {counts[0]:,d} cycles ({counts[2]}): {per_cycle:.3f} units of the clock per cycle")
        bands = {}
        for length in lengths:
            n, c = bands.get(length // BAND, (0, 0))
            bands[length // BAND] = (n + 1, c + length)
        for band in sorted(bands):
            n, c = bands[band]
            if 100 * n < len(spans):
                continue
            line = (f"    {band * BAND // 1_000_000:>3} to {(band + 1) * BAND // 1_000_000:<3} million: {n:>5,d} shards, "
                    f"{100 * c / total:5.1f} % of the clock, mean length {c / n:,.0f}")
            if per_cycle:
                line += (f"; {c / n / per_cycle:,.0f} cycles a shard, {SP1_ELEMENT_THRESHOLD * per_cycle * n / c:6.1f} "
                         f"elements of trace per cycle if cut for its area")
            print(line)
        if per_cycle:
            most = max(bands, key=lambda b: bands[b][0])
            longest = max(b for b in bands if 100 * bands[b][0] >= len(spans))
            rate = lambda b: SP1_ELEMENT_THRESHOLD * per_cycle * bands[b][0] / bands[b][1]
            commonest[name] = (most, rate(most), longest, rate(longest), result)
    counted = [(name, len(chunk_spans(path)[0]), counts_of(chunk_spans(path)[1], recorded, keys))
               for path in paths for name in [os.path.basename(path).replace(".prove.txt", "")]
               if chunk_spans(path)[1] and "prompt" in chunk_spans(path)[1]
               and counts_of(chunk_spans(path)[1], recorded, keys)]
    for (a, na, ca), (b, nb, cb) in zip(counted, counted[1:]):
        print(f"  {a} against {b}: {na:,d} shards against {nb:,d}, {na / nb:.3f} times, for {ca[0] / cb[0]:.3f} times the "
              f"cycles and {ca[1] / cb[1]:.3f} times the PGU")
    step = weight_pass_step()
    for name, (most, dense, longest, sparse, result) in commonest.items():
        if most == longest or not step or not is_model(result) or is_gpt2(result):
            continue
        extra = (dense - sparse) * step[0]
        print(f"  {name}: the commonest band, {most * BAND // 1_000_000} to {(most + 1) * BAND // 1_000_000} million, "
              f"holds {dense:.1f} elements per cycle, the band of its longest shards {sparse:.1f}: {dense - sparse:.1f} "
              f"more per cycle")
        print(f"    one step of the pass over a weight matrix is {step[0]:.2f} cycles ({step[1]:,d} cycles of the regions "
              f"`weight-pass-*` over {step[2]:,d} weights, the record of milestone M10): {extra:,.0f} more elements a "
              f"step")
        print(f"    SP1 charges {SP1_COST_FIRST_TOUCH} elements for a word of memory first touched in a shard (one row of "
              f"MemoryLocal at {SP1_COST_MEMORY_LOCAL}, two of Global at {SP1_COST_GLOBAL}; asserted from its source, "
              f"sp1-findings.md, H16): that is {extra / SP1_COST_FIRST_TOUCH:.2f} such words a step")


current_tables = []


def report(paths, shown, bases=(), bases_shown="", against=(), beside=(), other_model=(), other_shown=""):
    proofs, samples = parse(paths)
    if not proofs:
        sys.exit(f"{shown}: no RESULT prove line")
    base_proofs = parse(bases)[0] if bases else []
    recorded = recorded_counts()
    starts = f"projected from the proofs of GPT-2 124M on a GPU in: {bases_shown}; " if bases else ""
    # The counts of a proof of a program of milestone M7 come from the record of M7, or for 64 + 64 tokens from the
    # record of that proof; each proof's line names it.
    sources = [c[2] for c in (counts_of(p, recorded) for p in proofs) if c]
    more = [record for record, mark in (("research/runs/M7-exit-test.md", "milestone M7"),
                                        ("research/runs/M8-64x64.md", "M8-64x64.md"),
                                        ("research/runs/M10-exit-test.md", "milestone M10"))
            if any(mark in s for s in sources)]
    counts_from = "research/runs/M3-exit-test.md" + (" and " + " and ".join(more) + ", as the line of each proof says"
                                                     if more else "")
    if more and not any(is_gpt2(p) for p in proofs):
        # A file with no proof of GPT-2 124M takes nothing from the record of milestone M3.
        counts_from = " and ".join(more) + ", as the line of each proof says"
    print(f"measured inputs: {shown}; {starts}cycles and PGU of {names_of(proofs)}: {counts_from}")
    print_proofs(proofs, recorded)
    print_cpu_note(proofs)
    print_projections(proofs, recorded, base_proofs)
    print_full_request(proofs, recorded, base_proofs)
    print_samples(samples)
    tables = [t for path in paths for t in sample_tables(path)]
    current_tables[:] = tables
    print_tables(tables)
    print_configurations(paths, tables)
    print_against(proofs, against)
    print_beside(proofs, beside)
    print_other_model(paths, other_model, other_shown)
    print_stages(paths)
    print_throttling(paths, tables)
    print_timed(paths)


USAGE = ("usage: python3 -I model/m5_proof.py [file...] [--bases file] [--against file...] [--beside file...], or "
         "python3 -I model/m5_proof.py --m6, --m8, --m9 or --m10, or python3 -I model/m5_proof.py --permits "
         "FILE.prove.txt..., or python3 -I model/m5_proof.py --chunks FILE.prove.txt...")


def main():
    args = sys.argv[1:]
    if args == ["--m6"]:
        report([M6_TRANSCRIPT], "research/runs/M6-exit-test.md", [DEFAULT_TRANSCRIPT], "research/runs/M5-exit-test.md")
        return
    if args == ["--m8"]:
        report([M8_TRANSCRIPT], "research/runs/M8-exit-test.md", against=[DEFAULT_TRANSCRIPT, M6_TRANSCRIPT])
        return
    if args == ["--m9"]:
        report([M9_TRANSCRIPT], "research/runs/M9-exit-test.md", beside=[M8_TRANSCRIPT])
        return
    if args == ["--m10"]:
        report([M10_TRANSCRIPT], "research/runs/M10-exit-test.md", other_model=[M9_TRANSCRIPT],
               other_shown="research/runs/M9-exit-test.md")
        return
    if args and args[0] == "--permits":
        if len(args) < 2 or any(a.startswith("--") for a in args[1:]):
            sys.exit(USAGE)
        print_permits(args[1:])
        return
    if args and args[0] == "--chunks":
        if len(args) < 2 or any(a.startswith("--") for a in args[1:]):
            sys.exit(USAGE)
        print_chunks(args[1:])
        return
    lists = {}
    for option in ("--against", "--beside"):
        lists[option] = []
        if option in args:
            at = args.index(option)
            lists[option] = [a for a in args[at + 1:] if not a.startswith("--")]
            if not lists[option]:
                sys.exit(USAGE)
            del args[at:at + 1 + len(lists[option])]
    against, beside = lists["--against"], lists["--beside"]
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
        report(args, ", ".join(args), bases, ", ".join(bases), against, beside)
    else:
        report([DEFAULT_TRANSCRIPT], "research/runs/M5-exit-test.md")


if __name__ == "__main__":
    main()
