# M7 exit test: transcript

Date: 24 Nov 2026. Milestone M7 of `plan/BUILD-PLAN.md`, section "Milestones M7 and M8": a cheaper guest,
measured in SP1's executor. **Result: passed.** The stop rules of M7 did not fire: D-011's condition is met, no change broke bit-exactness, and the gas of the full request is below that of M3. Two verifiers that did not build it then checked it (section 5).

Everything below ran in SP1's local executor on a laptop. Nothing was proved and no GPU was used. These
figures are measurements of this project's guest program; they are not a benchmark of SP1. **No security
claim is made** for the check of mode checked or for either digest: `specs/SPEC-0002-checked-matmul.md` is a
draft that nobody has reviewed, and its section 9 is a sketch.

**What M7 did.** The three changes of the plan, in its order, each in its own commit and each measured on
the requests of 16 + 16 and 512 + 512 tokens with the `PROGRAM` line of the guest that ran (section 2):

| Step | Commit | Change | 512 + 512: cycles | 512 + 512: PGU | 16 + 16: cycles | 16 + 16: PGU |
|---|---|---|---|---|---|---|
| m3 | `14b2a54` | none: the program of milestone M3, run again as the baseline | 22,108,731,834 | 31,330,818,140 | 3,260,186,740 | 4,557,022,592 |
| 1 | `15a583a` | the digest of the hints by SP1's Poseidon2 precompile (D-011) | 20,746,999,757 | 23,956,494,510 | 3,233,533,379 | 4,412,468,639 |
| 1k | `01917f5` | beside step 1, never recorded: the digest of the hints by Keccak-256 | 20,156,138,835 | 30,832,432,214 | 3,221,970,207 | 4,548,278,730 |
| 2 | `55e4ca3` | the digest of the logits by the same Poseidon2 sponge | 20,046,518,233 | 22,470,606,623 | 3,211,618,346 | 4,367,110,985 |
| 3a | `99c8d65` | tuned: the rows of attention scores | 19,531,123,396 | 22,177,257,859 | 3,211,033,601 | 4,366,862,002 |
| 3b | `a4c2789` | tuned: the rows of the MLP's hidden values | 19,342,294,776 | 22,103,651,958 | 3,205,130,418 | 4,362,702,643 |
| 3c | `cfb3e57` | tuned: queries, keys and values | 19,127,354,717 | 21,782,056,135 | 3,197,951,402 | 4,354,353,949 |
| 3d | `7282fb1` | tuned: the residual add and LayerNorm | 18,897,739,479 | 21,634,382,527 | 3,190,775,300 | 4,349,156,689 |
| 3e | `0ebad70` | tuned: the arg-max | 18,836,985,890 | 21,618,071,690 | 3,188,878,237 | 4,347,023,801 |

All measured: `RESULT execute` lines of section 2. What follows is derived by `python3 -I model/m7_guest.py`
(section 3):

- **D-011's condition is met.** With Poseidon2 the full request takes 23.54 % less gas than with SHA-256 over
  the same hints (step 1 against step m3); the condition is at least 10 %. So the hints stay on Poseidon2.
- **Keccak-256 does not measure better.** Over the same hints it takes 28.70 % more gas than Poseidon2 on the
  full request (step 1k against step 1), 1.59 % less than SHA-256, though 2.85 % fewer cycles than Poseidon2.
  Nothing had to go to the owner before going on.
- **The stop rule of M7 did not fire.** After all three changes the full request takes 21,618,071,690 PGU, 31.00 %
  less than the 31,330,818,140 of M3, and 18,836,985,890 cycles, 14.80 % fewer. The request of 16 + 16
  tokens takes 4.61 % less gas: the SHA-256 of the weights file, which stays, weighs most there.
- **The integer model did not change.** In every step the native logits of each request have the SHA-256 that
  the record of M3 has for it, `83a80919...1ecb` for 16 + 16 and `fd1ede60...5c43` for 512 + 512 (the lines
  `native: sha256 of the logits` of section 2), and the guest's digest of its logits is the native one (the
  `check:` lines). Every reply is the recorded one.
- **Change 3 was time-boxed and stopped by the plan's rule.** Five regions were tuned from the largest down,
  in well under the working day the plan allows; the fifth, the arg-max, was estimated at about 1 % of the
  cycles of the full request and saved 0.32 %, and each region after it is under 1.8 % of the cycles, of
  which a pass fewer would save a fraction: the tuning stopped there.

The exit test of the plan, clause by clause (section 4):

| Clause | Evidence |
|---|---|
| The requests of 16 + 16 and 512 + 512 tokens give the recorded replies in mode checked with every check passing, with the M7 program | section 4, step 16: `scripts/m7-exit-test.sh` in a fresh clone; for each request `IDENTICAL` (the native logits have the SHA-256 of the record of M3, the guest's digest of its logits is the native one) and `ACCEPTED`, with `checks_passed=5`; and section 2, step 3e |
| Mode plain still agrees with native on 16 + 16 | section 4, step 16 of the suite (`RESULT execute mode=plain ... checks_passed=3`, `IDENTICAL`), and step 12, the exit test of M2, which runs mode plain on the same request with the program of M7 |
| A table of cycles and gas for M3 and after each of the three changes | the table above and section 3 (`python3 -I model/m7_guest.py`), from the runs of section 2 |
| The tamper cases of M4 on 16 + 16 each refused for their reason, the control and the other-model case accepted | section 4, step 14: `scripts/m4-exit-test.sh` with the program of M7: `TAMPER cases=29 passed=29 failed=0`, the four clauses hold, and the control executed the cycles and gas of step 3e |
| The CPU proof of `synth-c` (M5, part A) made and accepted with the new key, and its changed cases refused | section 4, step 15: `scripts/m5-exit-test.sh` with the program of M7: the proof carries the key `0x007b46b3...73b5` of `crates/verifier/program.txt`, `VERIFIED`, and every changed case `REFUSED` for its reason |
| `scripts/test-all.sh` passes | section 4: `ALL TESTS PASSED` in a fresh clone, 2484.95 s |

| | |
|---|---|
| Machine | Apple M4 Pro, 14 cores, 24 GB of memory (`hw.memsize` 25,769,803,776 bytes); macOS 15.6.1 (Darwin 24.6.0), arm64 |
| Rust | rustc 1.99.0 (b940084d7 2026-09-28) |
| SP1 | release `v6.10.0`, commit `d83ed91`; crates `sp1-sdk` (feature `profiling`), `sp1-build`, `sp1-zkvm`, `sp1-primitives`, `slop-algebra` and `slop-symmetric` 6.10.0 from crates.io; `tiny-keccak` 2.0.2 for the native Keccak-256 of step 1k |
| Guest compiler | the `succinct` toolchain, rustc 1.96.0-dev, target `riscv64im-succinct-zkvm-elf`, as at milestone M3 |
| Guest program of M7 | 202,456 bytes, SHA-256 `c6460347...4a5c` (in full in section 2, step 3e, and in `crates/verifier/program.txt`, with the hash of its verifying key) |
| Model | GPT-2 124M converted by `scripts/m1-setup.sh` into `out/gpt2-int.bin`, 128,057,104 bytes, commitment `9143b1e2...500a` (section 1); not tracked |

How to read it:

- **Where it was run.** Sections 1 and 2 were run in the working folder of this branch, one commit after the
  other as the commits of the table were made; each run prints the commit (`git rev-parse HEAD`) and what was
  not committed (`git status --short`), which at some steps was a file of the next step that no run uses.
  Section 4 was run in a fresh clone, at the commit it names.
- **`PROGRAM` lines** are printed by `intgpt2-sp1 program` about the guest program that the command was built
  with: the size and the SHA-256 of its ELF file (`crates/README.md`, "The guest program and the folder of the
  checkout"). Cycle counts and PGU are figures of that program. `model/m7_guest.py` takes the program of a run
  from the `PROGRAM` line that the same command printed.
- **Cycles** are RISC-V instructions executed, `ecall` included (`ExecutionReport::total_instruction_count()`);
  **PGU** is SP1's prover gas (`ExecutionReport::gas()`), which SP1 computes from the rows each chip would
  have (`research/evidence/sp1-findings.md`, section H14). Both are deterministic for a program and its
  input; wall times and memory are single runs and differ as single runs do.
- **Regions** are the totals of SP1's cycle tracker for the regions the guest marks (`crates/README.md`,
  "Cycle tracking"); they are the same regions as at M3. `hash-hints` holds the digest of the hints, by
  SHA-256 at step m3 and by Poseidon2 from step 1 on; `logits-digest` the digest of the logits, by SHA-256 up
  to step 1 and by Poseidon2 from step 2 on.
- **The digests.** The digest of the hints of `SPEC-0002`, section 6, and since step 2 the digest of the
  logits, are SP1's Poseidon2 sponge; the guest writes the first on its standard error (`guest standard error:
  hints digest ...`), commits the second, and `execute` compares both with the native ones. The lines
  `hints values N bytes B sha256 S` name the hints by the SHA-256 of their file, and `native: sha256 of the
  logits` names the logits as the earlier records do.
- Commands are shown as run from the repository root; `<repo>` and `~` stand for the repository root and the
  home directory (`scrub` in `scripts/env.sh`).
- **Grades** (defined in `README.md`). *Measured*: a figure a command printed about its own run. *Derived*:
  arithmetic on measured figures, done by `model/m7_guest.py`. No figure here is projected or estimated, except
  the estimate before step 3e, which is labelled as one.

## 1. Before any change: the set-up and the quick suite

Run at commit `d23dee9`, the head of `main` with the plan's last commit carried over, before any file was
changed; their output was kept, as the prompt of the session asks. `scripts/m1-setup.sh` in full;
`scripts/test-all.sh --quick` cut down to its steps, the result lines of the tests and its end, because the
full output (648 lines) is the output of the same suite as at milestone M6.

```
$ scripts/m1-setup.sh

=== 1/3 Python environment convert/.venv (uv sync)
   Building intgpt2 @ file://<repo>/convert
      Built intgpt2 @ file://<repo>/convert
Prepared 1 package in 1.16s
Uninstalled 1 package in 1ms
Installed 1 package in 0.99ms
 ~ intgpt2==0.1.0 (from file://<repo>/convert)
python 3.14.7 numpy 2.5.5 torch 2.15.0 transformers 5.24.0 safetensors 0.8.0 tokenizers 0.23.3

=== 2/3 GPT-2 124M, openai-community/gpt2 at revision 607a30d783dfa663caf39e06633721c8d4cfcd7e, into attachments/raw/gpt2
config.json                   665 bytes  sha256 0daed7749b4f02b8f76240d5444551d7b08712dab4d0adb8239c56ba823bb7b4  (already there)
merges.txt                 456318 bytes  sha256 1ce1664773c50f3e0cc8842619a93edc4624525b728b188a9e0be33b7726adc5  (already there)
model.safetensors       548105171 bytes  sha256 248dfc3911869ec493c76e65bf2fcf7f615828b0254c12b473182f0f81d3a707  (already there)
tokenizer.json            1355256 bytes  sha256 8414cab924d8b9b33013f0d221c5862f365ee9be39c5c2bfae8a5a9e970478a6  (already there)
tokenizer_config.json          26 bytes  sha256 5e04eb606e3a1583530a42e36c2a6b6615c86f34fe77e44d9ddeb43ff940931f  (already there)
vocab.json                1042301 bytes  sha256 196139668be63f3b5d6574427317ae82f612a97c5d1cdaf36ed2256dbf636783  (already there)

=== 3/3 conversion to the integer weights file out/gpt2-int.bin
ok: convert/calibration/calibration.tokens.txt holds the token ids of convert/calibration/calibration.json: 12 texts, 761 tokens, shortest 51, longest 87
wrote out/gpt2-int.bin: 128057104 bytes, semantics intgpt2-v1, head matrix equalised
model commitment (SHA-256 of the file): 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
calibration: 12 texts, 761 tokens
report: out/convert-report.json
the commitment equals the one recorded in tests/expected/gpt2-int.digests.txt

=== what is on disk now (du counts in powers of 1024)
815M	convert/.venv
525M	attachments/raw/gpt2
 128057104 out/gpt2-int.bin
uv keeps the packages it downloaded in its own cache, outside this checkout (uv cache dir).

M1 SET-UP DONE (wall time of this script: 7 s)
scripts/m1-setup.sh  3.96s user 1.80s system 75% cpu 7.662 total
```

```
$ /usr/bin/time -l scripts/test-all.sh --quick
=== 1/15 cost model scripts run (model/model.py, designs.py, m0_sp1.py, m1_products.py, m1_runs.py, m2_guest.py, m3_bounds.py, m3_checked.py, m4_tamper.py, m5_proof.py, serving.py)
ok
=== 2/15 packed kernel equals the plain loop (model/kernels)
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 3/15 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 4/15 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.71s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 5/15 integer GPT-2, Python: primitives against the test vectors, synthetic models against plain integers; the check of the matrix products a second time in Python, on the synthetic models (convert/tests)
=== 6/15 integer GPT-2, Rust: the same vectors and synthetic models, the claim encoding, the native reference of a request, the check of the matrix products and the witness, and the native side of the tamper cases with a sweep over every hint of a request (crates/model, claim, check, host), first with overflow checks, then optimised
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.24s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.38s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.58s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.21s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.30s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.22s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 7/15 crates/model and crates/check have no floating point and compile for SP1's guest target
no f32 or f64 in crates/model/src and crates/check/src
=== 8/15 the guest in SP1's executor, in mode plain and in mode checked, equals the native forward pass on the synthetic models; claims and hints it must refuse; the tamper cases, each refused for its reason; the guest program holds no path of this machine and is the one the verifier accepts proofs of; its inner loops can be read; the command prove with SP1's mock prover (crates/sp1, crates/guest)
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.83s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.82s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.47s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.90s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ok: model/guest_loops.py reads the guest's disassembly
=== 9/15 the verifier on files that are no proofs and on forged ones, and its comparison of claims; the scripts of milestone M5 on made-up input; model/m5_proof.py on made-up lines; model/serving.py on made-up lines and the serving scripts (crates/verifier, tests/m5, tests/serving)
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.24s
test result: ok. 0 passed; 0 failed; 10 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 10/15 full-size M0 exit test: skipped (--quick)
=== 11/15 M1 exit test on GPT-2 124M: skipped (--quick)
=== 12/15 M2 exit test, GPT-2 124M in the guest, mode plain: skipped (--quick)
=== 13/15 M3 exit test, GPT-2 124M in the guest, mode checked: skipped (--quick)
=== 14/15 M4 exit test, the tamper cases on GPT-2 124M in the guest: skipped (--quick)
=== 15/15 M5 exit test, part A, real proofs with SP1's CPU prover: skipped (--quick)
wall time of this script: 89 s
ALL TESTS PASSED
       89.31 real       101.32 user         7.70 sys
exit 0
```

## 2. The runs of each step

`scripts/m7-runs.sh` at each commit of the table above, its output in full; `scripts/m7-keccak.sh` for step 1k.
Each run of `execute` is preceded by the command that made its hints (`intgpt2 witness`), and the lines of
`execute` are those that carry figures (the pattern `KEEP` of the script). A step's heading is what
`model/m7_guest.py` cuts the file at.

### Step m3: the program of milestone M3, the baseline

Commit `14b2a54`, which adds `scripts/m7-runs.sh` and nothing else: the guest program is the one of milestone M3. The run reproduces the record of M3 (`research/runs/M3-exit-test.md`, sections 2 and 4) in every cycle count, region and prover gas.

```
    Finished `release` profile [optimized] target(s) in 0.04s
    Finished `release` profile [optimized] target(s) in 0.59s

## The guest program of these runs: the size and SHA-256 of its file, which do not depend on the folder of the checkout
$ crates/sp1/target/release/intgpt2-sp1 program
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
$ git rev-parse HEAD
14b2a5404b6f9a4d83228e87759502948a5bdf18
$ git status --short | head -20

## Mode checked, request tests/requests/gpt2-16x16.txt
$ target/release/intgpt2 witness --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --out out/m7/hints-16x16.bin 2>&1
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 16 reply 16 logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb values 804112
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
reply is the greedy reply: yes
intgpt2 witness: 32 positions, 14 threads, 0.48 s (weights file read before the clock started; writing out/m7/hints-16x16.bin included)
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --mode checked --hints out/m7/hints-16x16.bin
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
native check of the hints, as the guest makes it:
seed 134f37d28b3953af0c0d3d619560549bf8239cd5487ce91ef2676b222b6699a1
checked logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
CHECKED hints=3829264 challenges=147025 weight_pass=123532032 linear_rows=5534992 attention=1331712
guest: exit code 0, 218 bytes of public values
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: sha256 of the logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
native: sha256 of the logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
native: attention weights 76032 zero 2581
check: public values are the claim as given: 186 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 16 tokens
check: sha256 of the logits equals native: 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
check: sha256 of the logits of the native run with hinted products equals both: 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
REGION argmax cycles=11257689 calls=1
REGION challenges-1-attn cycles=10758933 calls=12
REGION challenges-2-scores cycles=1841512 calls=144
REGION challenges-3-mix cycles=3634756 calls=144
REGION challenges-4-proj cycles=3589084 calls=12
REGION challenges-5-fc cycles=14344263 calls=12
REGION challenges-6-mlp-proj cycles=3589155 calls=12
REGION challenges-7-head cycles=19551489 calls=1
REGION commit cycles=1516 calls=1
REGION derive-seed cycles=3941 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=2716743135 calls=1
REGION hash-hints cycles=52174890 calls=1
REGION hash-weights cycles=436195654 calls=1
REGION load-weights cycles=16349300 calls=1
REGION logits-digest cycles=27251036 calls=1
REGION other-after-1-attn cycles=29117080 calls=36
REGION other-after-2-scores cycles=3150070 calls=432
REGION other-after-3-mix cycles=10259536 calls=432
REGION other-after-4-proj cycles=24704538 calls=36
REGION other-after-5-fc cycles=63955540 calls=36
REGION other-after-6-mlp-proj cycles=24645179 calls=36
REGION other-after-7-head cycles=10454246 calls=1
REGION other-embedding cycles=2056003 calls=3
REGION product-1-attn cycles=437224698 calls=36
REGION product-2-scores cycles=24211297 calls=432
REGION product-3-mix cycles=17218438 calls=432
REGION product-4-proj cycles=149593648 calls=36
REGION product-5-fc cycles=581040706 calls=36
REGION product-6-mlp-proj cycles=570258039 calls=36
REGION product-7-head cycles=768840539 calls=1
REGION take-1-attn cycles=1328796 calls=36
REGION take-2-scores cycles=134352 calls=432
REGION take-3-mix cycles=461376 calls=432
REGION take-4-proj cycles=444060 calls=36
REGION take-5-fc cycles=1771164 calls=36
REGION take-6-mlp-proj cycles=444060 calls=36
REGION take-7-head cycles=1206215 calls=1
REGION weight-pass-1-attn cycles=403876377 calls=12
REGION weight-pass-4-proj cycles=134916708 calls=12
REGION weight-pass-5-fc cycles=538356235 calls=12
REGION weight-pass-6-mlp-proj cycles=539655780 calls=12
REGION weight-pass-7-head cycles=733386547 calls=1
OPCODE ADD 931448785
OPCODE ADDI 341943068
OPCODE LD 292732150
OPCODE MUL 266336702
OPCODE SLTU 261913963
OPCODE MULHSU 260797472
OPCODE BLTU 140492686
OPCODE LB 123556608
OPCODE OR 121405494
OPCODE AND 100057091
OPCODE SRL 98088172
OPCODE SD 74459435
OPCODE SLL 69258498
OPCODE SW 24650731
OPCODE LW 24277897
OPCODE LWU 20089088
OPCODE SRLW 19701946
OPCODE BNE 17171133
OPCODE BEQ 11480403
OPCODE SRA 9744448
OPCODE BLT 9708372
OPCODE LBU 6141569
OPCODE JAL 5517320
OPCODE SUB 5265370
OPCODE SB 4761714
OPCODE ECALL 4734881
OPCODE BGE 4726214
OPCODE LUI 3589820
OPCODE XOR 2110290
OPCODE BGEU 1638575
OPCODE ADDW 855302
OPCODE JALR 672123
OPCODE SLLW 402002
OPCODE AUIPC 368262
OPCODE MULHU 77808
OPCODE DIV 6176
OPCODE DIVU 1702
OPCODE SUBW 1552
OPCODE REMU 1047
OPCODE SH 869
OPCODE LH 2
SYSCALL SHA_COMPRESS 2364003
SYSCALL SHA_EXTEND 2364003
RESULT execute mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=3260186740 gas=4557022592 wall_s=38.544 checks_passed=4
       39.23 real        67.02 user         4.62 sys
          5369790464  maximum resident set size
          5821780888  peak memory footprint

## Mode checked, request tests/requests/gpt2-512x512.txt
$ target/release/intgpt2 witness --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt --out out/m7/hints-512x512.bin 2>&1
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 512 reply 512 logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43 values 25731584
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
reply is the greedy reply: yes
intgpt2 witness: 1024 positions, 14 threads, 3.31 s (weights file read before the clock started; writing out/m7/hints-512x512.bin included)
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt --mode checked --hints out/m7/hints-512x512.bin
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
native check of the hints, as the guest makes it:
seed 92be2c12fa779e663e6b6a3d4a15fd640ab52722d3dad793b812dd2d404d1341
checked logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
CHECKED hints=195674624 challenges=289873 weight_pass=123532032 linear_rows=177119744 attention=188891136
guest: exit code 0, 4186 bytes of public values
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 512 tokens reply 512 tokens
committed: sha256 of the logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
native: sha256 of the logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
native: attention weights 75571200 zero 38404921
check: public values are the claim as given: 4154 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 512 tokens
check: sha256 of the logits equals native: fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
check: sha256 of the logits of the native run with hinted products equals both: fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
REGION argmax cycles=360244973 calls=1
REGION challenges-1-attn cycles=10759201 calls=12
REGION challenges-2-scores cycles=57409512 calls=144
REGION challenges-3-mix cycles=3634064 calls=144
REGION challenges-4-proj cycles=3589169 calls=12
REGION challenges-5-fc cycles=14344281 calls=12
REGION challenges-6-mlp-proj cycles=3589196 calls=12
REGION challenges-7-head cycles=19551489 calls=1
REGION commit cycles=15032 calls=1
REGION derive-seed cycles=41549 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=17757583200 calls=1
REGION hash-hints cycles=2666067920 calls=1
REGION hash-weights cycles=436195654 calls=1
REGION load-weights cycles=16349300 calls=1
REGION logits-digest cycles=872001056 calls=1
REGION other-after-1-attn cycles=909397678 calls=36
REGION other-after-2-scores cycles=2817517722 calls=432
REGION other-after-3-mix cycles=327494987 calls=432
REGION other-after-4-proj cycles=784699226 calls=36
REGION other-after-5-fc cycles=2035262514 calls=36
REGION other-after-6-mlp-proj cycles=783528961 calls=36
REGION other-after-7-head cycles=334520309 calls=1
REGION other-embedding cycles=65404359 calls=3
REGION product-1-attn cycles=1137334963 calls=36
REGION product-2-scores cycles=2194464330 calls=432
REGION product-3-mix cycles=1746049283 calls=432
REGION product-4-proj cycles=493155049 calls=36
REGION product-5-fc cycles=1459424993 calls=36
REGION product-6-mlp-proj cycles=1407502078 calls=36
REGION product-7-head cycles=1261813170 calls=1
REGION take-1-attn cycles=42469020 calls=36
REGION take-2-scores cycles=113377104 calls=432
REGION take-3-mix cycles=14174784 calls=432
REGION take-4-proj cycles=14157468 calls=36
REGION take-5-fc cycles=56624796 calls=36
REGION take-6-mlp-proj cycles=14157468 calls=36
REGION take-7-head cycles=38597423 calls=1
REGION weight-pass-1-attn cycles=403876422 calls=12
REGION weight-pass-4-proj cycles=134916680 calls=12
REGION weight-pass-5-fc cycles=538356248 calls=12
REGION weight-pass-6-mlp-proj cycles=539655746 calls=12
REGION weight-pass-7-head cycles=733386514 calls=1
OPCODE ADD 4036644876
OPCODE ADDI 3657094052
OPCODE LD 1635973316
OPCODE MUL 1301532936
OPCODE LW 1125052401
OPCODE SLTU 1001768571
OPCODE MULHSU 979085824
OPCODE OR 834928555
OPCODE SD 820925608
OPCODE SRL 728817363
OPCODE AND 707933386
OPCODE BNE 698053750
OPCODE SLL 647808872
OPCODE BLTU 520464849
OPCODE BEQ 501386069
OPCODE SRA 454051328
OPCODE SW 420499155
OPCODE BLT 383804468
OPCODE JAL 303868615
OPCODE SUB 230313593
OPCODE BGE 224375141
OPCODE SRLW 135486946
OPCODE LWU 130200352
OPCODE LB 124318464
OPCODE SB 105990850
OPCODE LUI 102122178
OPCODE BGEU 98839546
OPCODE XOR 66599465
OPCODE LBU 56008104
OPCODE ECALL 31974581
OPCODE ADDW 25783270
OPCODE SLLW 12863010
OPCODE JALR 2461285
OPCODE AUIPC 1273481
OPCODE DIV 197632
OPCODE MULHU 152354
OPCODE SUBW 49664
OPCODE DIVU 26006
OPCODE REMU 1047
OPCODE SH 869
OPCODE LH 2
SYSCALL SHA_COMPRESS 15983853
SYSCALL SHA_EXTEND 15983853
RESULT execute mode=checked prompt=512 reply=512 weights_bytes=128057104 hints_bytes=782698496 cycles=22108731834 gas=31330818140 wall_s=225.730 checks_passed=4
      231.16 real       463.03 user        26.00 sys
          6303203328  maximum resident set size
         12251653600  peak memory footprint

wall time of this script: 276 s
exit 0
```

### Step 1: change 1, the digest of the hints by SP1's Poseidon2 (D-011)

Commit `15a583a`. The guest hashes its hints with the sponge of `SPEC-0002`, section 6, over SP1's Poseidon2 precompile, and writes the digest on its standard error; the native check computes the same digest with SP1's permutation (`crates/sp1/src/digest.rs`), and `execute` requires the two to be equal (the line `check: digest of the hints of the guest ...`). The seed, the challenges and the model commitment stay SHA-256.

```
    Finished `release` profile [optimized] target(s) in 0.01s
    Finished `release` profile [optimized] target(s) in 0.15s

## The guest program of these runs: the size and SHA-256 of its file, which do not depend on the folder of the checkout
$ crates/sp1/target/release/intgpt2-sp1 program
PROGRAM bytes=204464 sha256=de0bfe92dad2c0c435436d26d5928a5358c1b30cd8a05aa07bdf30ab4b45ac6f
$ git rev-parse HEAD
15a583a99e31c24fea9278d708ae6390123dda59
$ git status --short | head -20

## Mode checked, request tests/requests/gpt2-16x16.txt
$ target/release/intgpt2 witness --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --out out/m7/hints-16x16.bin 2>&1
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 16 reply 16 logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb values 804112
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
reply is the greedy reply: yes
intgpt2 witness: 32 positions, 14 threads, 0.52 s (weights file read before the clock started; writing out/m7/hints-16x16.bin included)
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --mode checked --hints out/m7/hints-16x16.bin
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
native check of the hints, as the guest makes it:
hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
seed 62b5ce3e4270aa46e3249019e7c2c05eabf9506a15dc4658ae151a5a0ab294d7
checked logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
CHECKED hints=3829264 challenges=147025 weight_pass=123532032 linear_rows=5534992 attention=1331712
guest: exit code 0, 218 bytes of public values
guest standard error: hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: sha256 of the logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
native: sha256 of the logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
native: attention weights 76032 zero 2581
check: public values are the claim as given: 186 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 16 tokens
check: sha256 of the logits equals native: 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
check: sha256 of the logits of the native run with hinted products equals both: 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
REGION argmax cycles=11257689 calls=1
REGION challenges-1-attn cycles=10758933 calls=12
REGION challenges-2-scores cycles=1841512 calls=144
REGION challenges-3-mix cycles=3634756 calls=144
REGION challenges-4-proj cycles=3589084 calls=12
REGION challenges-5-fc cycles=14344263 calls=12
REGION challenges-6-mlp-proj cycles=3589155 calls=12
REGION challenges-7-head cycles=19551489 calls=1
REGION commit cycles=1516 calls=1
REGION derive-seed cycles=3925 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=2716735602 calls=1
REGION hash-hints cycles=25528581 calls=1
REGION hash-weights cycles=436195654 calls=1
REGION load-weights cycles=16349300 calls=1
REGION logits-digest cycles=27251035 calls=1
REGION other-after-1-attn cycles=29116972 calls=36
REGION other-after-2-scores cycles=3150070 calls=432
REGION other-after-3-mix cycles=10259152 calls=432
REGION other-after-4-proj cycles=24704538 calls=36
REGION other-after-5-fc cycles=63955540 calls=36
REGION other-after-6-mlp-proj cycles=24645187 calls=36
REGION other-after-7-head cycles=10454251 calls=1
REGION other-embedding cycles=2056000 calls=3
REGION product-1-attn cycles=437224698 calls=36
REGION product-2-scores cycles=24205969 calls=432
REGION product-3-mix cycles=17216710 calls=432
REGION product-4-proj cycles=149593648 calls=36
REGION product-5-fc cycles=581040706 calls=36
REGION product-6-mlp-proj cycles=570258039 calls=36
REGION product-7-head cycles=768840539 calls=1
REGION take-1-attn cycles=1328796 calls=36
REGION take-2-scores cycles=134352 calls=432
REGION take-3-mix cycles=460512 calls=432
REGION take-4-proj cycles=444060 calls=36
REGION take-5-fc cycles=1771164 calls=36
REGION take-6-mlp-proj cycles=444060 calls=36
REGION take-7-head cycles=1206215 calls=1
REGION weight-pass-1-attn cycles=403876377 calls=12
REGION weight-pass-4-proj cycles=134916708 calls=12
REGION weight-pass-5-fc cycles=538356235 calls=12
REGION weight-pass-6-mlp-proj cycles=539655780 calls=12
REGION weight-pass-7-head cycles=733386547 calls=1
OPCODE ADD 931448843
OPCODE ADDI 342818806
OPCODE LD 290811629
OPCODE MUL 266336702
OPCODE SLTU 261913963
OPCODE MULHSU 260797472
OPCODE BLTU 140492545
OPCODE LB 123556608
OPCODE OR 112470463
OPCODE AND 93036729
OPCODE SRL 89791417
OPCODE SD 68715321
OPCODE SLL 66067391
OPCODE LW 28107163
OPCODE SW 27841788
OPCODE SRLW 21616562
OPCODE LWU 18174432
OPCODE BNE 17570049
OPCODE BEQ 11480399
OPCODE SRA 9744448
OPCODE BLT 9708372
OPCODE LBU 6141664
OPCODE JAL 5517317
OPCODE SUB 5265366
OPCODE ECALL 4894434
OPCODE SB 4761786
OPCODE BGE 4726214
OPCODE LUI 3589811
OPCODE XOR 2110288
OPCODE BGEU 1638565
OPCODE ADDW 855302
OPCODE JALR 672113
OPCODE SLLW 402002
OPCODE AUIPC 368260
OPCODE MULHU 77807
OPCODE DIV 6176
OPCODE DIVU 1702
OPCODE SUBW 1552
OPCODE REMU 1047
OPCODE SH 869
OPCODE LH 2
SYSCALL POSEIDON2 638212
SYSCALL SHA_COMPRESS 2124673
SYSCALL SHA_EXTEND 2124673
RESULT execute mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=3233533379 gas=4412468639 wall_s=37.645 checks_passed=5
       38.71 real        66.47 user         1.81 sys
          6063669248  maximum resident set size
          5777789848  peak memory footprint

## Mode checked, request tests/requests/gpt2-512x512.txt
$ target/release/intgpt2 witness --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt --out out/m7/hints-512x512.bin 2>&1
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 512 reply 512 logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43 values 25731584
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
reply is the greedy reply: yes
intgpt2 witness: 1024 positions, 14 threads, 3.21 s (weights file read before the clock started; writing out/m7/hints-512x512.bin included)
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt --mode checked --hints out/m7/hints-512x512.bin
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
native check of the hints, as the guest makes it:
hints digest 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
seed 7b2cf30868490e086e4a8cc8f60db58b29ca1a1a0f47eaa52c505b4f930f417a
checked logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
CHECKED hints=195674624 challenges=289873 weight_pass=123532032 linear_rows=177119744 attention=188891136
guest: exit code 0, 4186 bytes of public values
guest standard error: hints digest 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 512 tokens reply 512 tokens
committed: sha256 of the logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
native: sha256 of the logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
native: attention weights 75571200 zero 38404921
check: public values are the claim as given: 4154 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 512 tokens
check: sha256 of the logits equals native: fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
check: sha256 of the logits of the native run with hinted products equals both: fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
REGION argmax cycles=360244973 calls=1
REGION challenges-1-attn cycles=10759201 calls=12
REGION challenges-2-scores cycles=57409512 calls=144
REGION challenges-3-mix cycles=3634064 calls=144
REGION challenges-4-proj cycles=3589169 calls=12
REGION challenges-5-fc cycles=14344281 calls=12
REGION challenges-6-mlp-proj cycles=3589196 calls=12
REGION challenges-7-head cycles=19551489 calls=1
REGION commit cycles=15032 calls=1
REGION derive-seed cycles=41533 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=17757420915 calls=1
REGION hash-hints cycles=1304497647 calls=1
REGION hash-weights cycles=436195654 calls=1
REGION load-weights cycles=16349300 calls=1
REGION logits-digest cycles=872001055 calls=1
REGION other-after-1-attn cycles=909397570 calls=36
REGION other-after-2-scores cycles=2817517722 calls=432
REGION other-after-3-mix cycles=327482699 calls=432
REGION other-after-4-proj cycles=784699226 calls=36
REGION other-after-5-fc cycles=2035262514 calls=36
REGION other-after-6-mlp-proj cycles=783528969 calls=36
REGION other-after-7-head cycles=334520314 calls=1
REGION other-embedding cycles=65404356 calls=3
REGION product-1-attn cycles=1137334963 calls=36
REGION product-2-scores cycles=2194316154 calls=432
REGION product-3-mix cycles=1746047555 calls=432
REGION product-4-proj cycles=493155049 calls=36
REGION product-5-fc cycles=1459424993 calls=36
REGION product-6-mlp-proj cycles=1407502078 calls=36
REGION product-7-head cycles=1261813170 calls=1
REGION take-1-attn cycles=42469020 calls=36
REGION take-2-scores cycles=113377104 calls=432
REGION take-3-mix cycles=14173920 calls=432
REGION take-4-proj cycles=14157468 calls=36
REGION take-5-fc cycles=56624796 calls=36
REGION take-6-mlp-proj cycles=14157468 calls=36
REGION take-7-head cycles=38597423 calls=1
REGION weight-pass-1-attn cycles=403876422 calls=12
REGION weight-pass-4-proj cycles=134916680 calls=12
REGION weight-pass-5-fc cycles=538356248 calls=12
REGION weight-pass-6-mlp-proj cycles=539655746 calls=12
REGION weight-pass-7-head cycles=733386514 calls=1
OPCODE ADD 4036644936
OPCODE ADDI 3701910531
OPCODE LD 1537999170
OPCODE LW 1320727029
OPCODE MUL 1301532936
OPCODE SLTU 1001768571
OPCODE MULHSU 979085824
OPCODE BNE 718436550
OPCODE SW 583561348
OPCODE SD 527413455
OPCODE BLTU 520464709
OPCODE BEQ 501386065
OPCODE SLL 484746636
OPCODE SRA 454051328
OPCODE BLT 383804468
OPCODE OR 378354353
OPCODE AND 349196535
OPCODE SRL 304855662
OPCODE JAL 303868611
OPCODE SRLW 233324244
OPCODE SUB 230313591
OPCODE BGE 224375141
OPCODE LB 124318464
OPCODE SB 105990914
OPCODE LUI 102122170
OPCODE BGEU 98839539
OPCODE XOR 66599463
OPCODE LBU 56008199
OPCODE ECALL 40127691
OPCODE LWU 32363016
OPCODE ADDW 25783270
OPCODE SLLW 12863010
OPCODE JALR 2461275
OPCODE AUIPC 1273479
OPCODE DIV 197632
OPCODE MULHU 152354
OPCODE SUBW 49664
OPCODE DIVU 26006
OPCODE REMU 1047
OPCODE SH 869
OPCODE LH 2
SYSCALL POSEIDON2 32612439
SYSCALL SHA_COMPRESS 3754188
SYSCALL SHA_EXTEND 3754188
RESULT execute mode=checked prompt=512 reply=512 weights_bytes=128057104 hints_bytes=782698496 cycles=20746999757 gas=23956494510 wall_s=213.211 checks_passed=5
      238.11 real       449.37 user        11.71 sys
          7408386048  maximum resident set size
         12367144464  peak memory footprint

wall time of this script: 282 s
exit 0
```

### Step 1k: the same program with the digest of the hints by Keccak-256, the second candidate of D-011; never the recorded program

Commit `01917f5`, the commit of step 1 with `scripts/m7-keccak.sh` added; `scripts/m7-keccak.sh`. The guest is built with the feature `hints-keccak` (`crates/guest/Cargo.toml`), which replaces the digest of the hints by Keccak-256 through SP1's Keccak precompile and changes nothing else; the native check computes Keccak-256 with `tiny-keccak` (`crates/sp1/src/digest.rs`, `Keccak256`), and `execute` requires the guest's digest to be the native one. The script builds the recorded program again afterwards and requires its `PROGRAM` line to come back. The edits of change 2 were made in the working tree while the two runs of this step ran, after both builds; they did not reach the command that ran, which is the copy `out/m7/keccak/intgpt2-sp1-keccak`.

```

## The recorded program of this commit, before
$ (cd crates/sp1 && cargo build --release 2>&1 | grep -E '^(error|    Finished)')
    Finished `release` profile [optimized] target(s) in 0.54s
$ crates/sp1/target/release/intgpt2-sp1 program | tee out/m7/keccak/recorded-before.txt
PROGRAM bytes=204464 sha256=de0bfe92dad2c0c435436d26d5928a5358c1b30cd8a05aa07bdf30ab4b45ac6f

## The variant: the same guest with the feature hints-keccak, the digest of the hints by Keccak-256
$ (cd crates/sp1 && INTGPT2_GUEST_FEATURES=hints-keccak cargo build --release 2>&1 | grep -E '^(error|    Finished)')
    Finished `release` profile [optimized] target(s) in 38.22s
$ cp crates/sp1/target/release/intgpt2-sp1 out/m7/keccak/intgpt2-sp1-keccak
$ out/m7/keccak/intgpt2-sp1-keccak program
PROGRAM bytes=204984 sha256=d6f7862744d5f7cae54a5cab02e9ddf28965b9d0b3f519be391681ff73a36072

## The recorded program built again: its PROGRAM line must be the one before
$ (cd crates/sp1 && cargo build --release 2>&1 | grep -E '^(error|    Finished)')
    Finished `release` profile [optimized] target(s) in 35.15s
$ crates/sp1/target/release/intgpt2-sp1 program | tee out/m7/keccak/recorded-after.txt
PROGRAM bytes=204464 sha256=de0bfe92dad2c0c435436d26d5928a5358c1b30cd8a05aa07bdf30ab4b45ac6f
IDENTICAL: the recorded program is built again

## The variant, mode checked, request tests/requests/gpt2-16x16.txt
$ out/m7/keccak/intgpt2-sp1-keccak execute --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --mode checked --hints out/m7/hints-16x16.bin
native check of the hints, as the guest makes it:
guest: exit code 0, 218 bytes of public values
guest standard error: hints digest 2908b56baea1177d24dced98def4786e858ce57320bdd0e2499e4aa456dbc33f
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: sha256 of the logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
check: public values are the claim as given: 186 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 16 tokens
check: sha256 of the logits equals native: 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
check: digest of the hints of the guest (Keccak-256, the variant of milestone M7 (feature hints-keccak)) equals the native one: 2908b56baea1177d24dced98def4786e858ce57320bdd0e2499e4aa456dbc33f
check: sha256 of the logits of the native run with hinted products equals both: 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
REGION hash-hints cycles=13965848 calls=1
SYSCALL KECCAK_PERMUTE 112626
SYSCALL SHA_COMPRESS 2124673
SYSCALL SHA_EXTEND 2124673
RESULT execute mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=3221970207 gas=4548278730 wall_s=38.260 checks_passed=5
       38.98 real        66.79 user         1.49 sys
          6055837696  maximum resident set size
          5764158456  peak memory footprint

## The variant, mode checked, request tests/requests/gpt2-512x512.txt
$ out/m7/keccak/intgpt2-sp1-keccak execute --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt --mode checked --hints out/m7/hints-512x512.bin
native check of the hints, as the guest makes it:
guest: exit code 0, 4186 bytes of public values
guest standard error: hints digest 7d5f6627b237d0539cbda88c8803cfb56310d0f587cfc7ff6a862c8bc79f6673
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 512 tokens reply 512 tokens
committed: sha256 of the logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
check: public values are the claim as given: 4154 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 512 tokens
check: sha256 of the logits equals native: fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
check: digest of the hints of the guest (Keccak-256, the variant of milestone M7 (feature hints-keccak)) equals the native one: 7d5f6627b237d0539cbda88c8803cfb56310d0f587cfc7ff6a862c8bc79f6673
check: sha256 of the logits of the native run with hinted products equals both: fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
REGION hash-hints cycles=713637164 calls=1
SYSCALL KECCAK_PERMUTE 5755137
SYSCALL SHA_COMPRESS 3754188
SYSCALL SHA_EXTEND 3754188
RESULT execute mode=checked prompt=512 reply=512 weights_bytes=128057104 hints_bytes=782698496 cycles=20156138835 gas=30832432214 wall_s=186.152 checks_passed=5
      191.17 real       398.26 user        10.93 sys
          7733755904  maximum resident set size
         12267038224  peak memory footprint

wall time of this script: 305 s
exit 0
```

### Step 2: change 2, the digest of the logits by the same Poseidon2 sponge

Commit `55e4ca3`. The test aid that the guest commits after the claim is the sponge of step 1 over the logits; `execute` prints the guest's digest, the native one and the SHA-256 of the native logits, which is how the records name the logits, and requires the first two to be equal.

```
    Finished `release` profile [optimized] target(s) in 0.00s
    Finished `release` profile [optimized] target(s) in 0.14s

## The guest program of these runs: the size and SHA-256 of its file, which do not depend on the folder of the checkout
$ crates/sp1/target/release/intgpt2-sp1 program
PROGRAM bytes=202496 sha256=548ee567be1b8283b7f847d933ac267110832219a7a5fb117b6737fa9a6fdd75
$ git rev-parse HEAD
55e4ca3e2592b9e351f9faac4127c00603a45b63
$ git status --short | head -20
?? model/m7_guest.py

## Mode checked, request tests/requests/gpt2-16x16.txt
$ target/release/intgpt2 witness --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --out out/m7/hints-16x16.bin 2>&1
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 16 reply 16 logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb values 804112
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
reply is the greedy reply: yes
intgpt2 witness: 32 positions, 14 threads, 0.52 s (weights file read before the clock started; writing out/m7/hints-16x16.bin included)
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --mode checked --hints out/m7/hints-16x16.bin
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
native check of the hints, as the guest makes it:
hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
seed 62b5ce3e4270aa46e3249019e7c2c05eabf9506a15dc4658ae151a5a0ab294d7
checked logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
CHECKED hints=3829264 challenges=147025 weight_pass=123532032 linear_rows=5534992 attention=1331712
guest: exit code 0, 218 bytes of public values
guest standard error: hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
native: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
native: sha256 of the logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
native: attention weights 76032 zero 2581
check: public values are the claim as given: 186 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 16 tokens
check: digest of the logits equals native: 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466; the native logits have the sha256 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
check: the logits of the native run with hinted products are those of the native run: sha256 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
REGION argmax cycles=11257688 calls=1
REGION challenges-1-attn cycles=10758933 calls=12
REGION challenges-2-scores cycles=1841368 calls=144
REGION challenges-3-mix cycles=3634900 calls=144
REGION challenges-4-proj cycles=3589084 calls=12
REGION challenges-5-fc cycles=14344263 calls=12
REGION challenges-6-mlp-proj cycles=3589155 calls=12
REGION challenges-7-head cycles=19551489 calls=1
REGION commit cycles=1516 calls=1
REGION derive-seed cycles=3928 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=2716710674 calls=1
REGION hash-hints cycles=25528651 calls=1
REGION hash-weights cycles=436195650 calls=1
REGION load-weights cycles=16349376 calls=1
REGION logits-digest cycles=5360976 calls=1
REGION other-after-1-attn cycles=29093860 calls=36
REGION other-after-2-scores cycles=3149638 calls=432
REGION other-after-3-mix cycles=10259536 calls=432
REGION other-after-4-proj cycles=24704610 calls=36
REGION other-after-5-fc cycles=63955540 calls=36
REGION other-after-6-mlp-proj cycles=24645051 calls=36
REGION other-after-7-head cycles=10454250 calls=1
REGION other-embedding cycles=2056009 calls=3
REGION product-1-attn cycles=437224698 calls=36
REGION product-2-scores cycles=24205969 calls=432
REGION product-3-mix cycles=17214550 calls=432
REGION product-4-proj cycles=149593648 calls=36
REGION product-5-fc cycles=581040706 calls=36
REGION product-6-mlp-proj cycles=570258039 calls=36
REGION product-7-head cycles=768840539 calls=1
REGION take-1-attn cycles=1328796 calls=36
REGION take-2-scores cycles=133920 calls=432
REGION take-3-mix cycles=461376 calls=432
REGION take-4-proj cycles=444060 calls=36
REGION take-5-fc cycles=1771164 calls=36
REGION take-6-mlp-proj cycles=444060 calls=36
REGION take-7-head cycles=1206215 calls=1
REGION weight-pass-1-attn cycles=403876377 calls=12
REGION weight-pass-4-proj cycles=134916708 calls=12
REGION weight-pass-5-fc cycles=538356235 calls=12
REGION weight-pass-6-mlp-proj cycles=539655780 calls=12
REGION weight-pass-7-head cycles=733386547 calls=1
OPCODE ADD 930644732
OPCODE ADDI 340573777
OPCODE LD 289800245
OPCODE MUL 266331223
OPCODE SLTU 261913962
OPCODE MULHSU 260797472
OPCODE BLTU 140490329
OPCODE LB 123556608
OPCODE OR 109388277
OPCODE AND 92164906
OPCODE SRL 86647374
OPCODE SD 66696404
OPCODE SLL 64394838
OPCODE SW 28511860
OPCODE LW 28107157
OPCODE SRLW 21817634
OPCODE LWU 17772112
OPCODE BNE 16849341
OPCODE BEQ 11480122
OPCODE SRA 9744448
OPCODE BLT 9708372
OPCODE JAL 5520156
OPCODE ECALL 4927938
OPCODE BGE 4726213
OPCODE LBU 4533453
OPCODE SUB 4458240
OPCODE LUI 3589928
OPCODE XOR 2110277
OPCODE SB 1544905
OPCODE ADDW 855302
OPCODE BGEU 834356
OPCODE JALR 671921
OPCODE AUIPC 368157
OPCODE MULHU 74893
OPCODE DIV 6176
OPCODE DIVU 1702
OPCODE SUBW 1552
OPCODE REMU 1047
OPCODE SH 869
OPCODE SLLW 66
OPCODE LH 2
SYSCALL POSEIDON2 772232
SYSCALL SHA_COMPRESS 2074415
SYSCALL SHA_EXTEND 2074415
RESULT execute mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=3211618346 gas=4367110985 wall_s=37.900 checks_passed=5
       39.15 real        66.70 user         1.64 sys
          6078447616  maximum resident set size
          5791568792  peak memory footprint

## Mode checked, request tests/requests/gpt2-512x512.txt
$ target/release/intgpt2 witness --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt --out out/m7/hints-512x512.bin 2>&1
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 512 reply 512 logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43 values 25731584
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
reply is the greedy reply: yes
intgpt2 witness: 1024 positions, 14 threads, 3.32 s (weights file read before the clock started; writing out/m7/hints-512x512.bin included)
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt --mode checked --hints out/m7/hints-512x512.bin
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
native check of the hints, as the guest makes it:
hints digest 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
seed 7b2cf30868490e086e4a8cc8f60db58b29ca1a1a0f47eaa52c505b4f930f417a
checked logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
CHECKED hints=195674624 challenges=289873 weight_pass=123532032 linear_rows=177119744 attention=188891136
guest: exit code 0, 4186 bytes of public values
guest standard error: hints digest 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 512 tokens reply 512 tokens
committed: digest of the logits 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f
native: digest of the logits 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f
native: sha256 of the logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
native: attention weights 75571200 zero 38404921
check: public values are the claim as given: 4154 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 512 tokens
check: digest of the logits equals native: 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f; the native logits have the sha256 fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
check: the logits of the native run with hinted products are those of the native run: sha256 fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
REGION argmax cycles=360244972 calls=1
REGION challenges-1-attn cycles=10759201 calls=12
REGION challenges-2-scores cycles=57409368 calls=144
REGION challenges-3-mix cycles=3634208 calls=144
REGION challenges-4-proj cycles=3589169 calls=12
REGION challenges-5-fc cycles=14344281 calls=12
REGION challenges-6-mlp-proj cycles=3589196 calls=12
REGION challenges-7-head cycles=19551489 calls=1
REGION commit cycles=15032 calls=1
REGION derive-seed cycles=41536 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=17757396371 calls=1
REGION hash-hints cycles=1304497717 calls=1
REGION hash-weights cycles=436195650 calls=1
REGION load-weights cycles=16349376 calls=1
REGION logits-digest cycles=171544122 calls=1
REGION other-after-1-attn cycles=909362938 calls=36
REGION other-after-2-scores cycles=2817517290 calls=432
REGION other-after-3-mix cycles=327494987 calls=432
REGION other-after-4-proj cycles=784699298 calls=36
REGION other-after-5-fc cycles=2035262514 calls=36
REGION other-after-6-mlp-proj cycles=783528833 calls=36
REGION other-after-7-head cycles=334520313 calls=1
REGION other-embedding cycles=65404365 calls=3
REGION product-1-attn cycles=1137334963 calls=36
REGION product-2-scores cycles=2194316154 calls=432
REGION product-3-mix cycles=1746045395 calls=432
REGION product-4-proj cycles=493155049 calls=36
REGION product-5-fc cycles=1459424993 calls=36
REGION product-6-mlp-proj cycles=1407502078 calls=36
REGION product-7-head cycles=1261813170 calls=1
REGION take-1-attn cycles=42469020 calls=36
REGION take-2-scores cycles=113376672 calls=432
REGION take-3-mix cycles=14174784 calls=432
REGION take-4-proj cycles=14157468 calls=36
REGION take-5-fc cycles=56624796 calls=36
REGION take-6-mlp-proj cycles=14157468 calls=36
REGION take-7-head cycles=38597423 calls=1
REGION weight-pass-1-attn cycles=403876422 calls=12
REGION weight-pass-4-proj cycles=134916680 calls=12
REGION weight-pass-5-fc cycles=538356248 calls=12
REGION weight-pass-6-mlp-proj cycles=539655746 calls=12
REGION weight-pass-7-head cycles=733386514 calls=1
OPCODE ADD 4010907099
OPCODE ADDI 3630505048
OPCODE LD 1505808489
OPCODE LW 1320726777
OPCODE MUL 1301524578
OPCODE SLTU 1001768570
OPCODE MULHSU 979085824
OPCODE BNE 695380914
OPCODE SW 605004068
OPCODE BLTU 520398790
OPCODE BEQ 501379900
OPCODE SD 462989062
OPCODE SRA 454051328
OPCODE SLL 431148042
OPCODE BLT 383804468
OPCODE AND 321301482
OPCODE JAL 303871773
OPCODE OR 279727059
OPCODE SRLW 239759046
OPCODE BGE 224375140
OPCODE SUB 204574177
OPCODE SRL 204072107
OPCODE LB 124318464
OPCODE LUI 102118695
OPCODE BGEU 73103057
OPCODE XOR 66599454
OPCODE ECALL 41199840
OPCODE ADDW 25783270
OPCODE LWU 19489272
OPCODE LBU 4544549
OPCODE SB 3048761
OPCODE JALR 2455317
OPCODE AUIPC 1270495
OPCODE DIV 197632
OPCODE MULHU 147040
OPCODE SUBW 49664
OPCODE DIVU 26006
OPCODE SLLW 1058
OPCODE REMU 1047
OPCODE SH 869
OPCODE LH 2
SYSCALL POSEIDON2 36901038
SYSCALL SHA_COMPRESS 2145963
SYSCALL SHA_EXTEND 2145963
RESULT execute mode=checked prompt=512 reply=512 weights_bytes=128057104 hints_bytes=782698496 cycles=20046518233 gas=22470606623 wall_s=205.035 checks_passed=5
      235.82 real       439.54 user         8.99 sys
          7328235520  maximum resident set size
          9716522544  peak memory footprint

wall time of this script: 279 s
exit 0
```

### Step 3a: change 3a, one pass fewer over each row of attention scores

Commit `99c8d65`. Region `other-after-2-scores`: the requantisation of a row of scores and the search for its largest logit in one pass (`prim::attention_row`), and the lookup of the `exp` table with one comparison.

```
    Finished `release` profile [optimized] target(s) in 0.00s
    Finished `release` profile [optimized] target(s) in 0.14s

## The guest program of these runs: the size and SHA-256 of its file, which do not depend on the folder of the checkout
$ crates/sp1/target/release/intgpt2-sp1 program
PROGRAM bytes=201840 sha256=34db19d09d345882e61169aa8b74a2623c803370b244e4b23523cd0dfe3fb472
$ git rev-parse HEAD
99c8d65a1be64618373bfbe50e32a4b7e97a9f96
$ git status --short | head -20
?? model/m7_guest.py

## Mode checked, request tests/requests/gpt2-16x16.txt
$ target/release/intgpt2 witness --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --out out/m7/hints-16x16.bin 2>&1
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 16 reply 16 logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb values 804112
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
reply is the greedy reply: yes
intgpt2 witness: 32 positions, 14 threads, 0.52 s (weights file read before the clock started; writing out/m7/hints-16x16.bin included)
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --mode checked --hints out/m7/hints-16x16.bin
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
native check of the hints, as the guest makes it:
hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
seed 62b5ce3e4270aa46e3249019e7c2c05eabf9506a15dc4658ae151a5a0ab294d7
checked logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
CHECKED hints=3829264 challenges=147025 weight_pass=123532032 linear_rows=5534992 attention=1331712
guest: exit code 0, 218 bytes of public values
guest standard error: hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
native: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
native: sha256 of the logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
native: attention weights 76032 zero 2581
check: public values are the claim as given: 186 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 16 tokens
check: digest of the logits equals native: 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466; the native logits have the sha256 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
check: the logits of the native run with hinted products are those of the native run: sha256 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
REGION argmax cycles=11257688 calls=1
REGION challenges-1-attn cycles=10758933 calls=12
REGION challenges-2-scores cycles=1841656 calls=144
REGION challenges-3-mix cycles=3634756 calls=144
REGION challenges-4-proj cycles=3589084 calls=12
REGION challenges-5-fc cycles=14344263 calls=12
REGION challenges-6-mlp-proj cycles=3589155 calls=12
REGION challenges-7-head cycles=19551489 calls=1
REGION commit cycles=1516 calls=1
REGION derive-seed cycles=3933 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=2716125935 calls=1
REGION hash-hints cycles=25528651 calls=1
REGION hash-weights cycles=436195650 calls=1
REGION load-weights cycles=16349369 calls=1
REGION logits-digest cycles=5360976 calls=1
REGION other-after-1-attn cycles=29089252 calls=36
REGION other-after-2-scores cycles=2577446 calls=432
REGION other-after-3-mix cycles=10259536 calls=432
REGION other-after-4-proj cycles=24704358 calls=36
REGION other-after-5-fc cycles=63955504 calls=36
REGION other-after-6-mlp-proj cycles=24645021 calls=36
REGION other-after-7-head cycles=10454250 calls=1
REGION other-embedding cycles=2056012 calls=3
REGION product-1-attn cycles=437224698 calls=36
REGION product-2-scores cycles=24202369 calls=432
REGION product-3-mix cycles=17210950 calls=432
REGION product-4-proj cycles=149593648 calls=36
REGION product-5-fc cycles=581040706 calls=36
REGION product-6-mlp-proj cycles=570258039 calls=36
REGION product-7-head cycles=768840539 calls=1
REGION take-1-attn cycles=1328796 calls=36
REGION take-2-scores cycles=133488 calls=432
REGION take-3-mix cycles=461808 calls=432
REGION take-4-proj cycles=444060 calls=36
REGION take-5-fc cycles=1771164 calls=36
REGION take-6-mlp-proj cycles=444060 calls=36
REGION take-7-head cycles=1206215 calls=1
REGION weight-pass-1-attn cycles=403876377 calls=12
REGION weight-pass-4-proj cycles=134916708 calls=12
REGION weight-pass-5-fc cycles=538356235 calls=12
REGION weight-pass-6-mlp-proj cycles=539655780 calls=12
REGION weight-pass-7-head cycles=733386547 calls=1
OPCODE ADD 930644377
OPCODE ADDI 340327929
OPCODE LD 289700256
OPCODE MUL 266331223
OPCODE SLTU 261913962
OPCODE MULHSU 260797472
OPCODE BLTU 140566361
OPCODE LB 123556608
OPCODE OR 109388277
OPCODE AND 92169082
OPCODE SRL 86642766
OPCODE SD 66695830
OPCODE SLL 64403550
OPCODE SW 28511860
OPCODE LW 28107589
OPCODE SRLW 21817634
OPCODE LWU 17771680
OPCODE BNE 16778269
OPCODE BEQ 11470554
OPCODE SRA 9744448
OPCODE BLT 9708372
OPCODE JAL 5434828
OPCODE ECALL 4927938
OPCODE BGE 4650181
OPCODE LBU 4533453
OPCODE SUB 4458240
OPCODE LUI 3589925
OPCODE XOR 2110277
OPCODE SB 1544905
OPCODE ADDW 855302
OPCODE BGEU 754068
OPCODE JALR 671921
OPCODE AUIPC 368157
OPCODE MULHU 74893
OPCODE DIV 6176
OPCODE DIVU 1702
OPCODE SUBW 1552
OPCODE REMU 1047
OPCODE SH 869
OPCODE SLLW 66
OPCODE LH 2
SYSCALL POSEIDON2 772232
SYSCALL SHA_COMPRESS 2074415
SYSCALL SHA_EXTEND 2074415
RESULT execute mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=3211033601 gas=4366862002 wall_s=37.675 checks_passed=5
       38.97 real        66.46 user         1.69 sys
          6100402176  maximum resident set size
          5815702424  peak memory footprint

## Mode checked, request tests/requests/gpt2-512x512.txt
$ target/release/intgpt2 witness --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt --out out/m7/hints-512x512.bin 2>&1
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 512 reply 512 logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43 values 25731584
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
reply is the greedy reply: yes
intgpt2 witness: 1024 positions, 14 threads, 3.16 s (weights file read before the clock started; writing out/m7/hints-512x512.bin included)
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt --mode checked --hints out/m7/hints-512x512.bin
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
native check of the hints, as the guest makes it:
hints digest 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
seed 7b2cf30868490e086e4a8cc8f60db58b29ca1a1a0f47eaa52c505b4f930f417a
checked logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
CHECKED hints=195674624 challenges=289873 weight_pass=123532032 linear_rows=177119744 attention=188891136
guest: exit code 0, 4186 bytes of public values
guest standard error: hints digest 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 512 tokens reply 512 tokens
committed: digest of the logits 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f
native: digest of the logits 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f
native: sha256 of the logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
native: attention weights 75571200 zero 38404921
check: public values are the claim as given: 4154 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 512 tokens
check: digest of the logits equals native: 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f; the native logits have the sha256 fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
check: the logits of the native run with hinted products are those of the native run: sha256 fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
REGION argmax cycles=360244972 calls=1
REGION challenges-1-attn cycles=10759201 calls=12
REGION challenges-2-scores cycles=57409656 calls=144
REGION challenges-3-mix cycles=3634064 calls=144
REGION challenges-4-proj cycles=3589169 calls=12
REGION challenges-5-fc cycles=14344281 calls=12
REGION challenges-6-mlp-proj cycles=3589196 calls=12
REGION challenges-7-head cycles=19551489 calls=1
REGION commit cycles=15032 calls=1
REGION derive-seed cycles=41541 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=17242001540 calls=1
REGION hash-hints cycles=1304497717 calls=1
REGION hash-weights cycles=436195650 calls=1
REGION load-weights cycles=16349369 calls=1
REGION logits-digest cycles=171544122 calls=1
REGION other-after-1-attn cycles=909215482 calls=36
REGION other-after-2-scores cycles=2302563550 calls=432
REGION other-after-3-mix cycles=327494987 calls=432
REGION other-after-4-proj cycles=784699046 calls=36
REGION other-after-5-fc cycles=2035262478 calls=36
REGION other-after-6-mlp-proj cycles=783528803 calls=36
REGION other-after-7-head cycles=334520313 calls=1
REGION other-embedding cycles=65404368 calls=3
REGION product-1-attn cycles=1137334963 calls=36
REGION product-2-scores cycles=2194169706 calls=432
REGION product-3-mix cycles=1745898947 calls=432
REGION product-4-proj cycles=493155049 calls=36
REGION product-5-fc cycles=1459424993 calls=36
REGION product-6-mlp-proj cycles=1407502078 calls=36
REGION product-7-head cycles=1261813170 calls=1
REGION take-1-attn cycles=42469020 calls=36
REGION take-2-scores cycles=113376240 calls=432
REGION take-3-mix cycles=14175216 calls=432
REGION take-4-proj cycles=14157468 calls=36
REGION take-5-fc cycles=56624796 calls=36
REGION take-6-mlp-proj cycles=14157468 calls=36
REGION take-7-head cycles=38597423 calls=1
REGION weight-pass-1-attn cycles=403876422 calls=12
REGION weight-pass-4-proj cycles=134916680 calls=12
REGION weight-pass-5-fc cycles=538356248 calls=12
REGION weight-pass-6-mlp-proj cycles=539655746 calls=12
REGION weight-pass-7-head cycles=733386514 calls=1
OPCODE ADD 3995679332
OPCODE ADDI 3403214208
OPCODE LD 1429487188
OPCODE LW 1320727209
OPCODE MUL 1301524578
OPCODE SLTU 1001768570
OPCODE MULHSU 979085824
OPCODE BNE 635184934
OPCODE SW 605004068
OPCODE BLTU 595969990
OPCODE BEQ 485857224
OPCODE SD 462988488
OPCODE SRA 454051328
OPCODE SLL 431442450
OPCODE BLT 383804468
OPCODE AND 321448506
OPCODE OR 279727059
OPCODE JAL 243232993
OPCODE SRLW 239759046
OPCODE SUB 204574177
OPCODE SRL 203924651
OPCODE BGE 148803940
OPCODE LB 124318464
OPCODE LUI 102118692
OPCODE XOR 66599454
OPCODE ECALL 41199840
OPCODE ADDW 25783270
OPCODE LWU 19488840
OPCODE BGEU 12612165
OPCODE LBU 4544549
OPCODE SB 3048761
OPCODE JALR 2455317
OPCODE AUIPC 1270495
OPCODE DIV 197632
OPCODE MULHU 147040
OPCODE SUBW 49664
OPCODE DIVU 26006
OPCODE SLLW 1058
OPCODE REMU 1047
OPCODE SH 869
OPCODE LH 2
SYSCALL POSEIDON2 36901038
SYSCALL SHA_COMPRESS 2145963
SYSCALL SHA_EXTEND 2145963
RESULT execute mode=checked prompt=512 reply=512 weights_bytes=128057104 hints_bytes=782698496 cycles=19531123396 gas=22177257859 wall_s=203.705 checks_passed=5
      234.38 real       436.72 user         9.61 sys
          7595425792  maximum resident set size
         10091765560  peak memory footprint

wall time of this script: 278 s
exit 0
```

### Step 3b: change 3b, one pass fewer over each row of the MLP's hidden values

Commit `a4c2789`. Region `other-after-5-fc`: the largest magnitude of a row of hidden values found while the row is made (`prim::quantise_with_max`).

```
    Finished `release` profile [optimized] target(s) in 0.01s
    Finished `release` profile [optimized] target(s) in 0.15s

## The guest program of these runs: the size and SHA-256 of its file, which do not depend on the folder of the checkout
$ crates/sp1/target/release/intgpt2-sp1 program
PROGRAM bytes=202400 sha256=85368c608fe9488dc565a5e70199efa7a9f272f7d5f4a9bcceb271576f17eaca
$ git rev-parse HEAD
a4c2789688f2275633c2b6d498240250632df20d
$ git status --short | head -20
?? model/m7_guest.py
?? scripts/m7-exit-test.sh

## Mode checked, request tests/requests/gpt2-16x16.txt
$ target/release/intgpt2 witness --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --out out/m7/hints-16x16.bin 2>&1
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 16 reply 16 logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb values 804112
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
reply is the greedy reply: yes
intgpt2 witness: 32 positions, 14 threads, 0.52 s (weights file read before the clock started; writing out/m7/hints-16x16.bin included)
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --mode checked --hints out/m7/hints-16x16.bin
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
native check of the hints, as the guest makes it:
hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
seed 62b5ce3e4270aa46e3249019e7c2c05eabf9506a15dc4658ae151a5a0ab294d7
checked logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
CHECKED hints=3829264 challenges=147025 weight_pass=123532032 linear_rows=5534992 attention=1331712
guest: exit code 0, 218 bytes of public values
guest standard error: hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
native: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
native: sha256 of the logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
native: attention weights 76032 zero 2581
check: public values are the claim as given: 186 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 16 tokens
check: digest of the logits equals native: 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466; the native logits have the sha256 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
check: the logits of the native run with hinted products are those of the native run: sha256 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
REGION argmax cycles=11257688 calls=1
REGION challenges-1-attn cycles=10758933 calls=12
REGION challenges-2-scores cycles=1841656 calls=144
REGION challenges-3-mix cycles=3634900 calls=144
REGION challenges-4-proj cycles=3589084 calls=12
REGION challenges-5-fc cycles=14344263 calls=12
REGION challenges-6-mlp-proj cycles=3589155 calls=12
REGION challenges-7-head cycles=19551489 calls=1
REGION commit cycles=1516 calls=1
REGION derive-seed cycles=3930 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=2710222753 calls=1
REGION hash-hints cycles=25528651 calls=1
REGION hash-weights cycles=436195650 calls=1
REGION load-weights cycles=16349369 calls=1
REGION logits-digest cycles=5360976 calls=1
REGION other-after-1-attn cycles=29088688 calls=36
REGION other-after-2-scores cycles=2577446 calls=432
REGION other-after-3-mix cycles=10259536 calls=432
REGION other-after-4-proj cycles=24704322 calls=36
REGION other-after-5-fc cycles=58055211 calls=36
REGION other-after-6-mlp-proj cycles=24644910 calls=36
REGION other-after-7-head cycles=10454250 calls=1
REGION other-embedding cycles=2055997 calls=3
REGION product-1-attn cycles=437224698 calls=36
REGION product-2-scores cycles=24202513 calls=432
REGION product-3-mix cycles=17208646 calls=432
REGION product-4-proj cycles=149593648 calls=36
REGION product-5-fc cycles=581040706 calls=36
REGION product-6-mlp-proj cycles=570258039 calls=36
REGION product-7-head cycles=768840539 calls=1
REGION take-1-attn cycles=1328796 calls=36
REGION take-2-scores cycles=132624 calls=432
REGION take-3-mix cycles=461376 calls=432
REGION take-4-proj cycles=444060 calls=36
REGION take-5-fc cycles=1771164 calls=36
REGION take-6-mlp-proj cycles=444060 calls=36
REGION take-7-head cycles=1206215 calls=1
REGION weight-pass-1-attn cycles=403876377 calls=12
REGION weight-pass-4-proj cycles=134916708 calls=12
REGION weight-pass-5-fc cycles=538356235 calls=12
REGION weight-pass-6-mlp-proj cycles=539655780 calls=12
REGION weight-pass-7-head cycles=733386547 calls=1
OPCODE ADD 930644377
OPCODE ADDI 337964989
OPCODE LD 288519854
OPCODE MUL 266331223
OPCODE SLTU 261913962
OPCODE MULHSU 260797472
OPCODE BLTU 140566360
OPCODE LB 123556608
OPCODE OR 109388277
OPCODE AND 92169082
OPCODE SRL 86642766
OPCODE SD 66696222
OPCODE SLL 64403166
OPCODE SW 28511860
OPCODE LW 28107589
OPCODE SRLW 21817634
OPCODE LWU 17771680
OPCODE BNE 16778270
OPCODE BEQ 10290905
OPCODE SRA 9744309
OPCODE BLT 8528724
OPCODE BGE 5829829
OPCODE ECALL 4927938
OPCODE LBU 4533453
OPCODE SUB 4458101
OPCODE JAL 4255044
OPCODE LUI 3589925
OPCODE XOR 2110138
OPCODE SB 1544905
OPCODE ADDW 855302
OPCODE BGEU 754069
OPCODE JALR 671921
OPCODE AUIPC 368157
OPCODE MULHU 74893
OPCODE DIV 6176
OPCODE DIVU 1702
OPCODE SUBW 1552
OPCODE REMU 1047
OPCODE SH 869
OPCODE SLLW 66
OPCODE LH 2
SYSCALL POSEIDON2 772232
SYSCALL SHA_COMPRESS 2074415
SYSCALL SHA_EXTEND 2074415
RESULT execute mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=3205130418 gas=4362702643 wall_s=37.747 checks_passed=5
       39.02 real        66.60 user         1.60 sys
          6137102336  maximum resident set size
          5854991280  peak memory footprint

## Mode checked, request tests/requests/gpt2-512x512.txt
$ target/release/intgpt2 witness --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt --out out/m7/hints-512x512.bin 2>&1
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 512 reply 512 logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43 values 25731584
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
reply is the greedy reply: yes
intgpt2 witness: 1024 positions, 14 threads, 3.39 s (weights file read before the clock started; writing out/m7/hints-512x512.bin included)
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt --mode checked --hints out/m7/hints-512x512.bin
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
native check of the hints, as the guest makes it:
hints digest 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
seed 7b2cf30868490e086e4a8cc8f60db58b29ca1a1a0f47eaa52c505b4f930f417a
checked logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
CHECKED hints=195674624 challenges=289873 weight_pass=123532032 linear_rows=177119744 attention=188891136
guest: exit code 0, 4186 bytes of public values
guest standard error: hints digest 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 512 tokens reply 512 tokens
committed: digest of the logits 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f
native: digest of the logits 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f
native: sha256 of the logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
native: attention weights 75571200 zero 38404921
check: public values are the claim as given: 4154 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 512 tokens
check: digest of the logits equals native: 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f; the native logits have the sha256 fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
check: the logits of the native run with hinted products are those of the native run: sha256 fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
REGION argmax cycles=360244972 calls=1
REGION challenges-1-attn cycles=10759201 calls=12
REGION challenges-2-scores cycles=57409656 calls=144
REGION challenges-3-mix cycles=3634208 calls=144
REGION challenges-4-proj cycles=3589169 calls=12
REGION challenges-5-fc cycles=14344281 calls=12
REGION challenges-6-mlp-proj cycles=3589196 calls=12
REGION challenges-7-head cycles=19551489 calls=1
REGION commit cycles=15032 calls=1
REGION derive-seed cycles=41538 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=17053172921 calls=1
REGION hash-hints cycles=1304497717 calls=1
REGION hash-weights cycles=436195650 calls=1
REGION load-weights cycles=16349369 calls=1
REGION logits-digest cycles=171544122 calls=1
REGION other-after-1-attn cycles=909203014 calls=36
REGION other-after-2-scores cycles=2302563550 calls=432
REGION other-after-3-mix cycles=327494987 calls=432
REGION other-after-4-proj cycles=784699010 calls=36
REGION other-after-5-fc cycles=1846448652 calls=36
REGION other-after-6-mlp-proj cycles=783528692 calls=36
REGION other-after-7-head cycles=334520313 calls=1
REGION other-embedding cycles=65404353 calls=3
REGION product-1-attn cycles=1137334963 calls=36
REGION product-2-scores cycles=2194169850 calls=432
REGION product-3-mix cycles=1745896643 calls=432
REGION product-4-proj cycles=493155049 calls=36
REGION product-5-fc cycles=1459424993 calls=36
REGION product-6-mlp-proj cycles=1407502078 calls=36
REGION product-7-head cycles=1261813170 calls=1
REGION take-1-attn cycles=42469020 calls=36
REGION take-2-scores cycles=113375376 calls=432
REGION take-3-mix cycles=14174784 calls=432
REGION take-4-proj cycles=14157468 calls=36
REGION take-5-fc cycles=56624796 calls=36
REGION take-6-mlp-proj cycles=14157468 calls=36
REGION take-7-head cycles=38597423 calls=1
REGION weight-pass-1-attn cycles=403876422 calls=12
REGION weight-pass-4-proj cycles=134916680 calls=12
REGION weight-pass-5-fc cycles=538356248 calls=12
REGION weight-pass-6-mlp-proj cycles=539655746 calls=12
REGION weight-pass-7-head cycles=733386514 calls=1
OPCODE ADD 3995679332
OPCODE ADDI 3327665476
OPCODE LD 1391737698
OPCODE LW 1320727209
OPCODE MUL 1301524578
OPCODE SLTU 1001768570
OPCODE MULHSU 979085824
OPCODE BNE 635184935
OPCODE SW 605004068
OPCODE BLTU 595969989
OPCODE SD 462988880
OPCODE SRA 454045913
OPCODE BEQ 448108487
OPCODE SLL 431430162
OPCODE BLT 346055732
OPCODE AND 321448506
OPCODE OR 279727059
OPCODE SRLW 239759046
OPCODE JAL 205479472
OPCODE SUB 204568762
OPCODE SRL 203924651
OPCODE BGE 186552676
OPCODE LB 124318464
OPCODE LUI 102118692
OPCODE XOR 66594039
OPCODE ECALL 41199840
OPCODE ADDW 25783270
OPCODE LWU 19488840
OPCODE BGEU 12612166
OPCODE LBU 4544549
OPCODE SB 3048761
OPCODE JALR 2455317
OPCODE AUIPC 1270495
OPCODE DIV 197632
OPCODE MULHU 147040
OPCODE SUBW 49664
OPCODE DIVU 26006
OPCODE SLLW 1058
OPCODE REMU 1047
OPCODE SH 869
OPCODE LH 2
SYSCALL POSEIDON2 36901038
SYSCALL SHA_COMPRESS 2145963
SYSCALL SHA_EXTEND 2145963
RESULT execute mode=checked prompt=512 reply=512 weights_bytes=128057104 hints_bytes=782698496 cycles=19342294776 gas=22103651958 wall_s=201.256 checks_passed=5
      231.96 real       430.44 user         8.82 sys
          7505477632  maximum resident set size
          9731038768  peak memory footprint

wall time of this script: 276 s
exit 0
```

### Step 3c: change 3c, queries, keys and values requantised over slices

Commit `cfb3e57`. Region `other-after-1-attn`: each head's run of values taken as one run of each slice, and the keys and values grown by one `extend` per head and row.

```
    Finished `release` profile [optimized] target(s) in 0.00s
    Finished `release` profile [optimized] target(s) in 0.15s

## The guest program of these runs: the size and SHA-256 of its file, which do not depend on the folder of the checkout
$ crates/sp1/target/release/intgpt2-sp1 program
PROGRAM bytes=202680 sha256=7f21ce5d4e2c747fa925088e29a2bc7967cc4483dbaa5c2a83864c481ca9082e
$ git rev-parse HEAD
cfb3e570082dea8486accbdf7e08aa73dba4fed7
$ git status --short | head -20
?? model/m7_guest.py
?? scripts/m7-exit-test.sh

## Mode checked, request tests/requests/gpt2-16x16.txt
$ target/release/intgpt2 witness --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --out out/m7/hints-16x16.bin 2>&1
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 16 reply 16 logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb values 804112
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
reply is the greedy reply: yes
intgpt2 witness: 32 positions, 14 threads, 0.52 s (weights file read before the clock started; writing out/m7/hints-16x16.bin included)
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --mode checked --hints out/m7/hints-16x16.bin
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
native check of the hints, as the guest makes it:
hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
seed 62b5ce3e4270aa46e3249019e7c2c05eabf9506a15dc4658ae151a5a0ab294d7
checked logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
CHECKED hints=3829264 challenges=147025 weight_pass=123532032 linear_rows=5534992 attention=1331712
guest: exit code 0, 218 bytes of public values
guest standard error: hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
native: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
native: sha256 of the logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
native: attention weights 76032 zero 2581
check: public values are the claim as given: 186 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 16 tokens
check: digest of the logits equals native: 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466; the native logits have the sha256 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
check: the logits of the native run with hinted products are those of the native run: sha256 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
REGION argmax cycles=11257687 calls=1
REGION challenges-1-attn cycles=10758933 calls=12
REGION challenges-2-scores cycles=1841763 calls=144
REGION challenges-3-mix cycles=3634959 calls=144
REGION challenges-4-proj cycles=3589112 calls=12
REGION challenges-5-fc cycles=14344296 calls=12
REGION challenges-6-mlp-proj cycles=3589140 calls=12
REGION challenges-7-head cycles=19551489 calls=1
REGION commit cycles=1516 calls=1
REGION derive-seed cycles=3928 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=2703043589 calls=1
REGION hash-hints cycles=25528651 calls=1
REGION hash-weights cycles=436195650 calls=1
REGION load-weights cycles=16349366 calls=1
REGION logits-digest cycles=5360976 calls=1
REGION other-after-1-attn cycles=21905167 calls=36
REGION other-after-2-scores cycles=2586230 calls=432
REGION other-after-3-mix cycles=10258768 calls=432
REGION other-after-4-proj cycles=24702999 calls=36
REGION other-after-5-fc cycles=58055590 calls=36
REGION other-after-6-mlp-proj cycles=24644865 calls=36
REGION other-after-7-head cycles=10454248 calls=1
REGION other-embedding cycles=2056044 calls=3
REGION product-1-attn cycles=437224717 calls=36
REGION product-2-scores cycles=24205303 calls=432
REGION product-3-mix cycles=17203083 calls=432
REGION product-4-proj cycles=149593676 calls=36
REGION product-5-fc cycles=581040743 calls=36
REGION product-6-mlp-proj cycles=570258024 calls=36
REGION product-7-head cycles=768840539 calls=1
REGION take-1-attn cycles=1328796 calls=36
REGION take-2-scores cycles=133056 calls=432
REGION take-3-mix cycles=460512 calls=432
REGION take-4-proj cycles=444060 calls=36
REGION take-5-fc cycles=1771164 calls=36
REGION take-6-mlp-proj cycles=444060 calls=36
REGION take-7-head cycles=1206215 calls=1
REGION weight-pass-1-attn cycles=403876396 calls=12
REGION weight-pass-4-proj cycles=134916708 calls=12
REGION weight-pass-5-fc cycles=538356239 calls=12
REGION weight-pass-6-mlp-proj cycles=539655780 calls=12
REGION weight-pass-7-head cycles=733386547 calls=1
OPCODE ADD 928920718
OPCODE ADDI 340276857
OPCODE LD 285906056
OPCODE MUL 266326936
OPCODE SLTU 261912810
OPCODE MULHSU 260797472
OPCODE BLTU 137616338
OPCODE LB 123556608
OPCODE OR 109365426
OPCODE AND 92137507
OPCODE SRL 86602827
OPCODE SD 66055358
OPCODE SLL 63513754
OPCODE SW 28511860
OPCODE LW 28107589
OPCODE SRLW 21817634
OPCODE LWU 17771680
OPCODE BNE 16773831
OPCODE SRA 9744309
OPCODE BEQ 9692992
OPCODE BLT 8823636
OPCODE BGE 5534917
OPCODE ECALL 4927938
OPCODE LBU 4532011
OPCODE SUB 4451875
OPCODE JAL 4254101
OPCODE LUI 3584377
OPCODE XOR 2105810
OPCODE SB 1544905
OPCODE ADDW 855302
OPCODE BGEU 824051
OPCODE JALR 660401
OPCODE AUIPC 357209
OPCODE MULHU 74893
OPCODE DIV 6176
OPCODE DIVU 1702
OPCODE SUBW 1552
OPCODE REMU 1047
OPCODE SH 869
OPCODE SLLW 66
OPCODE LH 2
SYSCALL POSEIDON2 772232
SYSCALL SHA_COMPRESS 2074415
SYSCALL SHA_EXTEND 2074415
RESULT execute mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=3197951402 gas=4354353949 wall_s=37.990 checks_passed=5
       39.25 real        66.54 user         1.77 sys
          6096125952  maximum resident set size
          5810934776  peak memory footprint

## Mode checked, request tests/requests/gpt2-512x512.txt
$ target/release/intgpt2 witness --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt --out out/m7/hints-512x512.bin 2>&1
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 512 reply 512 logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43 values 25731584
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
reply is the greedy reply: yes
intgpt2 witness: 1024 positions, 14 threads, 3.23 s (weights file read before the clock started; writing out/m7/hints-512x512.bin included)
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt --mode checked --hints out/m7/hints-512x512.bin
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
native check of the hints, as the guest makes it:
hints digest 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
seed 7b2cf30868490e086e4a8cc8f60db58b29ca1a1a0f47eaa52c505b4f930f417a
checked logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
CHECKED hints=195674624 challenges=289873 weight_pass=123532032 linear_rows=177119744 attention=188891136
guest: exit code 0, 4186 bytes of public values
guest standard error: hints digest 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 512 tokens reply 512 tokens
committed: digest of the logits 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f
native: digest of the logits 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f
native: sha256 of the logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
native: attention weights 75571200 zero 38404921
check: public values are the claim as given: 4154 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 512 tokens
check: digest of the logits equals native: 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f; the native logits have the sha256 fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
check: the logits of the native run with hinted products are those of the native run: sha256 fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
REGION argmax cycles=360244971 calls=1
REGION challenges-1-attn cycles=10759224 calls=12
REGION challenges-2-scores cycles=57409538 calls=144
REGION challenges-3-mix cycles=3634429 calls=144
REGION challenges-4-proj cycles=3589197 calls=12
REGION challenges-5-fc cycles=14344267 calls=12
REGION challenges-6-mlp-proj cycles=3589219 calls=12
REGION challenges-7-head cycles=19551484 calls=1
REGION commit cycles=15032 calls=1
REGION derive-seed cycles=41536 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=16838233625 calls=1
REGION hash-hints cycles=1304497717 calls=1
REGION hash-weights cycles=436195650 calls=1
REGION load-weights cycles=16349366 calls=1
REGION logits-digest cycles=171544122 calls=1
REGION other-after-1-attn cycles=693704163 calls=36
REGION other-after-2-scores cycles=2302858030 calls=432
REGION other-after-3-mix cycles=327494027 calls=432
REGION other-after-4-proj cycles=784701617 calls=36
REGION other-after-5-fc cycles=1846461221 calls=36
REGION other-after-6-mlp-proj cycles=783530413 calls=36
REGION other-after-7-head cycles=334520387 calls=1
REGION other-embedding cycles=65404460 calls=3
REGION product-1-attn cycles=1137334981 calls=36
REGION product-2-scores cycles=2194315453 calls=432
REGION product-3-mix cycles=1745999928 calls=432
REGION product-4-proj cycles=493155058 calls=36
REGION product-5-fc cycles=1459425018 calls=36
REGION product-6-mlp-proj cycles=1407502111 calls=36
REGION product-7-head cycles=1261813165 calls=1
REGION take-1-attn cycles=42469020 calls=36
REGION take-2-scores cycles=113375808 calls=432
REGION take-3-mix cycles=14173920 calls=432
REGION take-4-proj cycles=14157468 calls=36
REGION take-5-fc cycles=56624796 calls=36
REGION take-6-mlp-proj cycles=14157468 calls=36
REGION take-7-head cycles=38597423 calls=1
REGION weight-pass-1-attn cycles=403876417 calls=12
REGION weight-pass-4-proj cycles=134916661 calls=12
REGION weight-pass-5-fc cycles=538356287 calls=12
REGION weight-pass-6-mlp-proj cycles=539655756 calls=12
REGION weight-pass-7-head cycles=733386514 calls=1
OPCODE ADD 3941669396
OPCODE ADDI 3404234385
OPCODE LW 1320727209
OPCODE LD 1310285203
OPCODE MUL 1301519939
OPCODE SLTU 1001767418
OPCODE MULHSU 979085824
OPCODE BNE 635464619
OPCODE SW 605004068
OPCODE BLTU 501884402
OPCODE SRA 454045913
OPCODE SD 443895944
OPCODE BEQ 429368887
OPCODE SLL 403966344
OPCODE BLT 355492916
OPCODE AND 321413855
OPCODE OR 279701233
OPCODE SRLW 239759046
OPCODE JAL 205762928
OPCODE SUB 204846578
OPCODE SRL 203880669
OPCODE BGE 177115492
OPCODE LB 124318464
OPCODE LUI 102396534
OPCODE XOR 66588459
OPCODE ECALL 41199840
OPCODE ADDW 25783270
OPCODE LWU 19488840
OPCODE BGEU 14968455
OPCODE LBU 4543126
OPCODE SB 3048761
OPCODE JALR 2443797
OPCODE AUIPC 1259585
OPCODE DIV 197632
OPCODE MULHU 147040
OPCODE SUBW 49664
OPCODE DIVU 26006
OPCODE SLLW 1058
OPCODE REMU 1047
OPCODE SH 869
OPCODE LH 2
SYSCALL POSEIDON2 36901038
SYSCALL SHA_COMPRESS 2145963
SYSCALL SHA_EXTEND 2145963
RESULT execute mode=checked prompt=512 reply=512 weights_bytes=128057104 hints_bytes=782698496 cycles=19127354717 gas=21782056135 wall_s=199.206 checks_passed=5
      229.89 real       427.26 user        10.39 sys
          7432421376  maximum resident set size
          9933299464  peak memory footprint

wall time of this script: 273 s
exit 0
```

### Step 3d: change 3d, the residual add and LayerNorm over slices, one pass fewer

Commit `7282fb1`. Regions `other-after-4-proj` and `other-after-6-mlp-proj`, which run the same code: the loops over the slices together, and LayerNorm returns the largest magnitude of its row for the quantisation.

```
    Finished `release` profile [optimized] target(s) in 0.00s
    Finished `release` profile [optimized] target(s) in 0.14s

## The guest program of these runs: the size and SHA-256 of its file, which do not depend on the folder of the checkout
$ crates/sp1/target/release/intgpt2-sp1 program
PROGRAM bytes=202632 sha256=511f81dfec37cde153dda365a5af22211647d924d7b0d5b44de99af14c4b5ba8
$ git rev-parse HEAD
7282fb1475b226e5d24784f1db7d9a5bc9882415
$ git status --short | head -20
 M model/m4_tamper.py
 M scripts/m4-exit-test.sh
 M scripts/m5-exit-test.sh
?? model/m7_guest.py
?? scripts/m7-exit-test.sh

## Mode checked, request tests/requests/gpt2-16x16.txt
$ target/release/intgpt2 witness --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --out out/m7/hints-16x16.bin 2>&1
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 16 reply 16 logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb values 804112
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
reply is the greedy reply: yes
intgpt2 witness: 32 positions, 14 threads, 0.52 s (weights file read before the clock started; writing out/m7/hints-16x16.bin included)
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --mode checked --hints out/m7/hints-16x16.bin
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
native check of the hints, as the guest makes it:
hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
seed 62b5ce3e4270aa46e3249019e7c2c05eabf9506a15dc4658ae151a5a0ab294d7
checked logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
CHECKED hints=3829264 challenges=147025 weight_pass=123532032 linear_rows=5534992 attention=1331712
guest: exit code 0, 218 bytes of public values
guest standard error: hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
native: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
native: sha256 of the logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
native: attention weights 76032 zero 2581
check: public values are the claim as given: 186 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 16 tokens
check: digest of the logits equals native: 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466; the native logits have the sha256 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
check: the logits of the native run with hinted products are those of the native run: sha256 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
REGION argmax cycles=11257687 calls=1
REGION challenges-1-attn cycles=10758933 calls=12
REGION challenges-2-scores cycles=1841763 calls=144
REGION challenges-3-mix cycles=3634959 calls=144
REGION challenges-4-proj cycles=3589112 calls=12
REGION challenges-5-fc cycles=14344296 calls=12
REGION challenges-6-mlp-proj cycles=3589140 calls=12
REGION challenges-7-head cycles=19551489 calls=1
REGION commit cycles=1516 calls=1
REGION derive-seed cycles=3928 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=2695867487 calls=1
REGION hash-hints cycles=25528651 calls=1
REGION hash-weights cycles=436195650 calls=1
REGION load-weights cycles=16349366 calls=1
REGION logits-digest cycles=5360976 calls=1
REGION other-after-1-attn cycles=21905167 calls=36
REGION other-after-2-scores cycles=2586230 calls=432
REGION other-after-3-mix cycles=10258768 calls=432
REGION other-after-4-proj cycles=21164115 calls=36
REGION other-after-5-fc cycles=58055590 calls=36
REGION other-after-6-mlp-proj cycles=21204313 calls=36
REGION other-after-7-head cycles=10454248 calls=1
REGION other-embedding cycles=1859378 calls=3
REGION product-1-attn cycles=437224717 calls=36
REGION product-2-scores cycles=24205303 calls=432
REGION product-3-mix cycles=17203083 calls=432
REGION product-4-proj cycles=149593676 calls=36
REGION product-5-fc cycles=581040743 calls=36
REGION product-6-mlp-proj cycles=570258024 calls=36
REGION product-7-head cycles=768840539 calls=1
REGION take-1-attn cycles=1328796 calls=36
REGION take-2-scores cycles=133056 calls=432
REGION take-3-mix cycles=460512 calls=432
REGION take-4-proj cycles=444060 calls=36
REGION take-5-fc cycles=1771164 calls=36
REGION take-6-mlp-proj cycles=444060 calls=36
REGION take-7-head cycles=1206215 calls=1
REGION weight-pass-1-attn cycles=403876396 calls=12
REGION weight-pass-4-proj cycles=134916708 calls=12
REGION weight-pass-5-fc cycles=538356239 calls=12
REGION weight-pass-6-mlp-proj cycles=539655780 calls=12
REGION weight-pass-7-head cycles=733386547 calls=1
OPCODE ADD 928920718
OPCODE ADDI 336098455
OPCODE LD 285304294
OPCODE MUL 266326936
OPCODE SLTU 261912883
OPCODE MULHSU 260797472
OPCODE BLTU 137616120
OPCODE LB 123556608
OPCODE OR 109365499
OPCODE AND 92137507
OPCODE SRL 86602827
OPCODE SD 66054576
OPCODE SLL 63513828
OPCODE SW 28511860
OPCODE LW 28107589
OPCODE SRLW 21817634
OPCODE LWU 17771680
OPCODE BNE 16171023
OPCODE SRA 9744309
OPCODE BLT 8233812
OPCODE BEQ 7900496
OPCODE BGE 6124741
OPCODE ECALL 4927938
OPCODE LBU 4532011
OPCODE SUB 4451875
OPCODE JAL 4254101
OPCODE LUI 3584377
OPCODE XOR 2105956
OPCODE SB 1544905
OPCODE ADDW 855302
OPCODE BGEU 824051
OPCODE JALR 660401
OPCODE AUIPC 357209
OPCODE MULHU 74893
OPCODE DIV 6176
OPCODE DIVU 1702
OPCODE SUBW 1552
OPCODE REMU 1047
OPCODE SH 869
OPCODE SLLW 66
OPCODE LH 2
SYSCALL POSEIDON2 772232
SYSCALL SHA_COMPRESS 2074415
SYSCALL SHA_EXTEND 2074415
RESULT execute mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=3190775300 gas=4349156689 wall_s=37.944 checks_passed=5
       39.21 real        66.20 user         1.68 sys
          6084329472  maximum resident set size
          5801595872  peak memory footprint

## Mode checked, request tests/requests/gpt2-512x512.txt
$ target/release/intgpt2 witness --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt --out out/m7/hints-512x512.bin 2>&1
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 512 reply 512 logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43 values 25731584
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
reply is the greedy reply: yes
intgpt2 witness: 1024 positions, 14 threads, 3.30 s (weights file read before the clock started; writing out/m7/hints-512x512.bin included)
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt --mode checked --hints out/m7/hints-512x512.bin
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
native check of the hints, as the guest makes it:
hints digest 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
seed 7b2cf30868490e086e4a8cc8f60db58b29ca1a1a0f47eaa52c505b4f930f417a
checked logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
CHECKED hints=195674624 challenges=289873 weight_pass=123532032 linear_rows=177119744 attention=188891136
guest: exit code 0, 4186 bytes of public values
guest standard error: hints digest 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 512 tokens reply 512 tokens
committed: digest of the logits 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f
native: digest of the logits 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f
native: sha256 of the logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
native: attention weights 75571200 zero 38404921
check: public values are the claim as given: 4154 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 512 tokens
check: digest of the logits equals native: 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f; the native logits have the sha256 fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
check: the logits of the native run with hinted products are those of the native run: sha256 fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
REGION argmax cycles=360244971 calls=1
REGION challenges-1-attn cycles=10759224 calls=12
REGION challenges-2-scores cycles=57409538 calls=144
REGION challenges-3-mix cycles=3634429 calls=144
REGION challenges-4-proj cycles=3589197 calls=12
REGION challenges-5-fc cycles=14344267 calls=12
REGION challenges-6-mlp-proj cycles=3589219 calls=12
REGION challenges-7-head cycles=19551484 calls=1
REGION commit cycles=15032 calls=1
REGION derive-seed cycles=41536 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=16608618387 calls=1
REGION hash-hints cycles=1304497717 calls=1
REGION hash-weights cycles=436195650 calls=1
REGION load-weights cycles=16349366 calls=1
REGION logits-digest cycles=171544122 calls=1
REGION other-after-1-attn cycles=693704163 calls=36
REGION other-after-2-scores cycles=2302858030 calls=432
REGION other-after-3-mix cycles=327494027 calls=432
REGION other-after-4-proj cycles=671467373 calls=36
REGION other-after-5-fc cycles=1846461221 calls=36
REGION other-after-6-mlp-proj cycles=673442917 calls=36
REGION other-after-7-head cycles=334520387 calls=1
REGION other-embedding cycles=59110962 calls=3
REGION product-1-attn cycles=1137334981 calls=36
REGION product-2-scores cycles=2194315453 calls=432
REGION product-3-mix cycles=1745999928 calls=432
REGION product-4-proj cycles=493155058 calls=36
REGION product-5-fc cycles=1459425018 calls=36
REGION product-6-mlp-proj cycles=1407502111 calls=36
REGION product-7-head cycles=1261813165 calls=1
REGION take-1-attn cycles=42469020 calls=36
REGION take-2-scores cycles=113375808 calls=432
REGION take-3-mix cycles=14173920 calls=432
REGION take-4-proj cycles=14157468 calls=36
REGION take-5-fc cycles=56624796 calls=36
REGION take-6-mlp-proj cycles=14157468 calls=36
REGION take-7-head cycles=38597423 calls=1
REGION weight-pass-1-attn cycles=403876417 calls=12
REGION weight-pass-4-proj cycles=134916661 calls=12
REGION weight-pass-5-fc cycles=538356287 calls=12
REGION weight-pass-6-mlp-proj cycles=539655756 calls=12
REGION weight-pass-7-head cycles=733386514 calls=1
OPCODE ADD 3941669396
OPCODE ADDI 3270538975
OPCODE LW 1320727209
OPCODE MUL 1301519939
OPCODE LD 1291042273
OPCODE SLTU 1001767491
OPCODE MULHSU 979085824
OPCODE BNE 616172531
OPCODE SW 605004068
OPCODE BLTU 501884184
OPCODE SRA 454045913
OPCODE SD 443870858
OPCODE SLL 403966418
OPCODE BEQ 372009015
OPCODE BLT 336618548
OPCODE AND 321413855
OPCODE OR 279701306
OPCODE SRLW 239759046
OPCODE JAL 205762928
OPCODE SUB 204846578
OPCODE SRL 203880669
OPCODE BGE 195989860
OPCODE LB 124318464
OPCODE LUI 102396534
OPCODE XOR 66588605
OPCODE ECALL 41199840
OPCODE ADDW 25783270
OPCODE LWU 19488840
OPCODE BGEU 14968455
OPCODE LBU 4543126
OPCODE SB 3048761
OPCODE JALR 2443797
OPCODE AUIPC 1259585
OPCODE DIV 197632
OPCODE MULHU 147040
OPCODE SUBW 49664
OPCODE DIVU 26006
OPCODE SLLW 1058
OPCODE REMU 1047
OPCODE SH 869
OPCODE LH 2
SYSCALL POSEIDON2 36901038
SYSCALL SHA_COMPRESS 2145963
SYSCALL SHA_EXTEND 2145963
RESULT execute mode=checked prompt=512 reply=512 weights_bytes=128057104 hints_bytes=782698496 cycles=18897739479 gas=21634382527 wall_s=197.214 checks_passed=5
      227.88 real       421.56 user         8.88 sys
          7834746880  maximum resident set size
          9857556208  peak memory footprint

wall time of this script: 272 s
exit 0
```

### Step 3e: change 3e, the arg-max keeps its largest entry

Commit `0ebad70`. Region `argmax`. The estimate before it was about 1 % of the cycles of the full request; it saved 0.32 % (derived, section 3), and the regions after it in size would each save less: the tuning stopped here (section 3).

```
    Finished `release` profile [optimized] target(s) in 0.00s
    Finished `release` profile [optimized] target(s) in 0.14s

## The guest program of these runs: the size and SHA-256 of its file, which do not depend on the folder of the checkout
$ crates/sp1/target/release/intgpt2-sp1 program
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
$ git rev-parse HEAD
0ebad703443eeeee744ead1ce758f05cfd5dd550
$ git status --short | head -20
 M model/m4_tamper.py
 M scripts/m4-exit-test.sh
 M scripts/m5-exit-test.sh
?? model/m7_guest.py
?? scripts/m7-exit-test.sh

## Mode checked, request tests/requests/gpt2-16x16.txt
$ target/release/intgpt2 witness --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --out out/m7/hints-16x16.bin 2>&1
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 16 reply 16 logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb values 804112
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
reply is the greedy reply: yes
intgpt2 witness: 32 positions, 14 threads, 0.52 s (weights file read before the clock started; writing out/m7/hints-16x16.bin included)
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --mode checked --hints out/m7/hints-16x16.bin
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
native check of the hints, as the guest makes it:
hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
seed 62b5ce3e4270aa46e3249019e7c2c05eabf9506a15dc4658ae151a5a0ab294d7
checked logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
CHECKED hints=3829264 challenges=147025 weight_pass=123532032 linear_rows=5534992 attention=1331712
guest: exit code 0, 218 bytes of public values
guest standard error: hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
native: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
native: sha256 of the logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
native: attention weights 76032 zero 2581
check: public values are the claim as given: 186 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 16 tokens
check: digest of the logits equals native: 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466; the native logits have the sha256 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
check: the logits of the native run with hinted products are those of the native run: sha256 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
REGION argmax cycles=9649379 calls=1
REGION challenges-1-attn cycles=10758933 calls=12
REGION challenges-2-scores cycles=1841763 calls=144
REGION challenges-3-mix cycles=3634815 calls=144
REGION challenges-4-proj cycles=3589112 calls=12
REGION challenges-5-fc cycles=14344296 calls=12
REGION challenges-6-mlp-proj cycles=3589140 calls=12
REGION challenges-7-head cycles=19551489 calls=1
REGION commit cycles=1516 calls=1
REGION derive-seed cycles=3927 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=2695578734 calls=1
REGION hash-hints cycles=25528651 calls=1
REGION hash-weights cycles=436195650 calls=1
REGION load-weights cycles=16349367 calls=1
REGION logits-digest cycles=5360976 calls=1
REGION other-after-1-attn cycles=21611191 calls=36
REGION other-after-2-scores cycles=2585798 calls=432
REGION other-after-3-mix cycles=10258768 calls=432
REGION other-after-4-proj cycles=21164115 calls=36
REGION other-after-5-fc cycles=58055590 calls=36
REGION other-after-6-mlp-proj cycles=21204204 calls=36
REGION other-after-7-head cycles=10454247 calls=1
REGION other-embedding cycles=1859378 calls=3
REGION product-1-attn cycles=437224717 calls=36
REGION product-2-scores cycles=24211351 calls=432
REGION product-3-mix cycles=17202795 calls=432
REGION product-4-proj cycles=149593676 calls=36
REGION product-5-fc cycles=581040743 calls=36
REGION product-6-mlp-proj cycles=570258024 calls=36
REGION product-7-head cycles=768840539 calls=1
REGION take-1-attn cycles=1328796 calls=36
REGION take-2-scores cycles=133920 calls=432
REGION take-3-mix cycles=460944 calls=432
REGION take-4-proj cycles=444060 calls=36
REGION take-5-fc cycles=1771164 calls=36
REGION take-6-mlp-proj cycles=444060 calls=36
REGION take-7-head cycles=1206215 calls=1
REGION weight-pass-1-attn cycles=403876396 calls=12
REGION weight-pass-4-proj cycles=134916708 calls=12
REGION weight-pass-5-fc cycles=538356239 calls=12
REGION weight-pass-6-mlp-proj cycles=539655780 calls=12
REGION weight-pass-7-head cycles=733386547 calls=1
OPCODE ADD 928116606
OPCODE ADDI 336902881
OPCODE LD 285015107
OPCODE MUL 266326936
OPCODE SLTU 261912883
OPCODE MULHSU 260797472
OPCODE BLTU 136812008
OPCODE LB 123556608
OPCODE OR 109365499
OPCODE AND 92137507
OPCODE SRL 86602827
OPCODE SD 66054609
OPCODE SLL 62709716
OPCODE SW 28511860
OPCODE LW 27303493
OPCODE SRLW 21817634
OPCODE LWU 17771680
OPCODE BNE 16171023
OPCODE SRA 9744309
OPCODE BLT 8233812
OPCODE BEQ 7900496
OPCODE BGE 6124741
OPCODE ECALL 4927938
OPCODE LBU 4532011
OPCODE SUB 4451875
OPCODE JAL 4254102
OPCODE LUI 3584377
OPCODE XOR 2105956
OPCODE ADDW 1659398
OPCODE SB 1544905
OPCODE BGEU 824051
OPCODE JALR 660401
OPCODE AUIPC 357209
OPCODE MULHU 74893
OPCODE DIV 6176
OPCODE DIVU 1702
OPCODE SUBW 1552
OPCODE REMU 1047
OPCODE SH 869
OPCODE SLLW 66
OPCODE LH 2
SYSCALL POSEIDON2 772232
SYSCALL SHA_COMPRESS 2074415
SYSCALL SHA_EXTEND 2074415
RESULT execute mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=3188878237 gas=4347023801 wall_s=37.728 checks_passed=5
       38.99 real        65.81 user         1.67 sys
          6107545600  maximum resident set size
          5821158368  peak memory footprint

## Mode checked, request tests/requests/gpt2-512x512.txt
$ target/release/intgpt2 witness --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt --out out/m7/hints-512x512.bin 2>&1
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 512 reply 512 logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43 values 25731584
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
reply is the greedy reply: yes
intgpt2 witness: 1024 positions, 14 threads, 3.25 s (weights file read before the clock started; writing out/m7/hints-512x512.bin included)
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt --mode checked --hints out/m7/hints-512x512.bin
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
native check of the hints, as the guest makes it:
hints digest 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
seed 7b2cf30868490e086e4a8cc8f60db58b29ca1a1a0f47eaa52c505b4f930f417a
checked logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
CHECKED hints=195674624 challenges=289873 weight_pass=123532032 linear_rows=177119744 attention=188891136
guest: exit code 0, 4186 bytes of public values
guest standard error: hints digest 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 512 tokens reply 512 tokens
committed: digest of the logits 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f
native: digest of the logits 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f
native: sha256 of the logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
native: attention weights 75571200 zero 38404921
check: public values are the claim as given: 4154 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 512 tokens
check: digest of the logits equals native: 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f; the native logits have the sha256 fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
check: the logits of the native run with hinted products are those of the native run: sha256 fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
REGION argmax cycles=308778841 calls=1
REGION challenges-1-attn cycles=10759224 calls=12
REGION challenges-2-scores cycles=57409538 calls=144
REGION challenges-3-mix cycles=3634285 calls=144
REGION challenges-4-proj cycles=3589197 calls=12
REGION challenges-5-fc cycles=14344267 calls=12
REGION challenges-6-mlp-proj cycles=3589219 calls=12
REGION challenges-7-head cycles=19551484 calls=1
REGION commit cycles=15032 calls=1
REGION derive-seed cycles=41535 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=16599330930 calls=1
REGION hash-hints cycles=1304497717 calls=1
REGION hash-weights cycles=436195650 calls=1
REGION load-weights cycles=16349367 calls=1
REGION logits-digest cycles=171544122 calls=1
REGION other-after-1-attn cycles=684268635 calls=36
REGION other-after-2-scores cycles=2302857598 calls=432
REGION other-after-3-mix cycles=327494027 calls=432
REGION other-after-4-proj cycles=671467373 calls=36
REGION other-after-5-fc cycles=1846461221 calls=36
REGION other-after-6-mlp-proj cycles=673442808 calls=36
REGION other-after-7-head cycles=334520386 calls=1
REGION other-embedding cycles=59110962 calls=3
REGION product-1-attn cycles=1137334981 calls=36
REGION product-2-scores cycles=2194464349 calls=432
REGION product-3-mix cycles=1745999640 calls=432
REGION product-4-proj cycles=493155058 calls=36
REGION product-5-fc cycles=1459425018 calls=36
REGION product-6-mlp-proj cycles=1407502111 calls=36
REGION product-7-head cycles=1261813165 calls=1
REGION take-1-attn cycles=42469020 calls=36
REGION take-2-scores cycles=113376672 calls=432
REGION take-3-mix cycles=14174352 calls=432
REGION take-4-proj cycles=14157468 calls=36
REGION take-5-fc cycles=56624796 calls=36
REGION take-6-mlp-proj cycles=14157468 calls=36
REGION take-7-head cycles=38597423 calls=1
REGION weight-pass-1-attn cycles=403876417 calls=12
REGION weight-pass-4-proj cycles=134916661 calls=12
REGION weight-pass-5-fc cycles=538356287 calls=12
REGION weight-pass-6-mlp-proj cycles=539655756 calls=12
REGION weight-pass-7-head cycles=733386514 calls=1
OPCODE ADD 3915937812
OPCODE ADDI 3296267995
OPCODE MUL 1301519939
OPCODE LW 1294996137
OPCODE LD 1281754382
OPCODE SLTU 1001767491
OPCODE MULHSU 979085824
OPCODE BNE 616172531
OPCODE SW 605004068
OPCODE BLTU 476152600
OPCODE SRA 454045913
OPCODE SD 443870891
OPCODE SLL 378234834
OPCODE BEQ 372009015
OPCODE BLT 336618548
OPCODE AND 321413855
OPCODE OR 279701306
OPCODE SRLW 239759046
OPCODE JAL 205762929
OPCODE SUB 204846578
OPCODE SRL 203880669
OPCODE BGE 195989860
OPCODE LB 124318464
OPCODE LUI 102396534
OPCODE XOR 66588605
OPCODE ADDW 51514342
OPCODE ECALL 41199840
OPCODE LWU 19488840
OPCODE BGEU 14968455
OPCODE LBU 4543126
OPCODE SB 3048761
OPCODE JALR 2443797
OPCODE AUIPC 1259585
OPCODE DIV 197632
OPCODE MULHU 147040
OPCODE SUBW 49664
OPCODE DIVU 26006
OPCODE SLLW 1058
OPCODE REMU 1047
OPCODE SH 869
OPCODE LH 2
SYSCALL POSEIDON2 36901038
SYSCALL SHA_COMPRESS 2145963
SYSCALL SHA_EXTEND 2145963
RESULT execute mode=checked prompt=512 reply=512 weights_bytes=128057104 hints_bytes=782698496 cycles=18836985890 gas=21618071690 wall_s=195.782 checks_passed=5
      226.47 real       418.72 user         8.68 sys
          7503773696  maximum resident set size
          9677626904  peak memory footprint

wall time of this script: 271 s
exit 0
```

## 3. The derived figures

```
$ python3 -I model/m7_guest.py
== the runs, mode checked (program, cycles and PGU measured)
   step  program                     16 + 16 cycles     16 + 16 PGU  512 + 512 cycles    512 + 512 PGU
   m3    204,360 bytes 8b2b9942...bf06   3,260,186,740   4,557,022,592    22,108,731,834   31,330,818,140
   1     204,464 bytes de0bfe92...ac6f   3,233,533,379   4,412,468,639    20,746,999,757   23,956,494,510
   1k    204,984 bytes d6f78627...6072   3,221,970,207   4,548,278,730    20,156,138,835   30,832,432,214
   2     202,496 bytes 548ee567...dd75   3,211,618,346   4,367,110,985    20,046,518,233   22,470,606,623
   3a    201,840 bytes 34db19d0...b472   3,211,033,601   4,366,862,002    19,531,123,396   22,177,257,859
   3b    202,400 bytes 85368c60...eaca   3,205,130,418   4,362,702,643    19,342,294,776   22,103,651,958
   3c    202,680 bytes 7f21ce5d...082e   3,197,951,402   4,354,353,949    19,127,354,717   21,782,056,135
   3d    202,632 bytes 511f81df...5ba8   3,190,775,300   4,349,156,689    18,897,739,479   21,634,382,527
   3e    202,456 bytes c6460347...4a5c   3,188,878,237   4,347,023,801    18,836,985,890   21,618,071,690
   m3: the program of milestone M3, the baseline
   1: change 1, the digest of the hints by SP1's Poseidon2 (D-011)
   1k: the same program with the digest of the hints by Keccak-256, the second candidate of D-011; never the recorded program
   2: change 2, the digest of the logits by the same Poseidon2 sponge
   3a: change 3a, one pass fewer over each row of attention scores
   3b: change 3b, one pass fewer over each row of the MLP's hidden values
   3c: change 3c, queries, keys and values requantised over slices
   3d: change 3d, the residual add and LayerNorm over slices, one pass fewer
   3e: change 3e, the arg-max keeps its largest entry

== each change against the step it changed, and against the program of M3 (derived)
   1: 16 + 16: cycles -0.82 %, gas -3.17 % against m3
      512 + 512: cycles -6.16 %, gas -23.54 % against m3
   1k: 16 + 16: cycles -1.17 %, gas -0.19 % against m3
      512 + 512: cycles -8.83 %, gas -1.59 % against m3
   2: 16 + 16: cycles -0.68 %, gas -1.03 % against 1; cycles -1.49 %, gas -4.17 % against m3
      512 + 512: cycles -3.38 %, gas -6.20 % against 1; cycles -9.33 %, gas -28.28 % against m3
   3a: 16 + 16: cycles -0.02 %, gas -0.01 % against 2; cycles -1.51 %, gas -4.17 % against m3
      512 + 512: cycles -2.57 %, gas -1.31 % against 2; cycles -11.66 %, gas -29.22 % against m3
   3b: 16 + 16: cycles -0.18 %, gas -0.10 % against 3a; cycles -1.69 %, gas -4.26 % against m3
      512 + 512: cycles -0.97 %, gas -0.33 % against 3a; cycles -12.51 %, gas -29.45 % against m3
   3c: 16 + 16: cycles -0.22 %, gas -0.19 % against 3b; cycles -1.91 %, gas -4.45 % against m3
      512 + 512: cycles -1.11 %, gas -1.45 % against 3b; cycles -13.49 %, gas -30.48 % against m3
   3d: 16 + 16: cycles -0.22 %, gas -0.12 % against 3c; cycles -2.13 %, gas -4.56 % against m3
      512 + 512: cycles -1.20 %, gas -0.68 % against 3c; cycles -14.52 %, gas -30.95 % against m3
   3e: 16 + 16: cycles -0.06 %, gas -0.05 % against 3d; cycles -2.19 %, gas -4.61 % against m3
      512 + 512: cycles -0.32 %, gas -0.08 % against 3d; cycles -14.80 %, gas -31.00 % against m3

== the program of M3 against its record
   step m3, 512 + 512: 22,108,731,834 cycles, 31,330,818,140 PGU (measured); research/runs/M3-exit-test.md: 22,108,731,834 cycles, 31,330,818,140 PGU (measured): the same

== D-011: the digest of the hints by Poseidon2 against SHA-256 over the same hints, request of 512 + 512 tokens
   gas: 31,330,818,140 PGU with SHA-256 (step m3), 23,956,494,510 with Poseidon2 (step 1): 23.54 % less (derived)
   D-011's condition, at least 10 % less: met
   per byte of hints (782,698,496 bytes): 9.422 PGU and 1.740 cycles less (derived; the whole run's difference over the bytes of the hints, the only thing that changed)
   beside milestone M0, where SHA-256 of 100 MB took 12.685 PGU per byte (model/m0_sp1.py): 3.264 PGU per byte left for Poseidon2, 0.257 of SHA-256 (derived from two runs, so an estimate of the hash alone, not a measurement of it)
   region hash-hints: 2,666,067,920 cycles with SHA-256, 1,304,497,647 with Poseidon2 (measured): 3.406 and 1.667 cycles per byte (derived)
   POSEIDON2 calls: 32,612,439 (measured); 1 + bytes / 24 rounded up = 32,612,439 (derived)

== Keccak-256 against Poseidon2 over the same hints (step 1k against step 1), request of 512 + 512 tokens
   gas: 30,832,432,214 PGU with Keccak-256, 23,956,494,510 with Poseidon2: Keccak-256 +28.70 % (derived); cycles -2.85 %
   against SHA-256 (step m3): Keccak-256 -1.59 % gas
   region hash-hints: 713,637,164 cycles with Keccak-256 (measured): 0.912 cycles per byte (derived)
   Keccak-256 measures better than Poseidon2: no

== change 3 as a whole: step 3e against step 2 (derived)
   16 + 16: cycles -0.71 %, gas -0.46 %
   512 + 512: cycles -6.03 %, gas -3.79 %

== the stop rule of M7: the gas of the full request after the changes (step 3e) below that of M3
   21,618,071,690 PGU against 31,330,818,140: -31.00 % (derived): below
   cycles: 18,836,985,890 against 22,108,731,834: -14.80 % (derived)

== where the cycles of the full request go, step 3e beside step m3 (regions measured, shares derived)
   region                         m3 cycles   share       3e cycles   share
   hash-weights                 436,195,654   1.97%     436,195,650   2.32%
   load-weights                  16,349,300   0.07%      16,349,367   0.09%
   hash-hints                 2,666,067,920  12.06%   1,304,497,717   6.93%
   derive-seed                       41,549   0.00%          41,535   0.00%
   forward                   17,757,583,200  80.32%  16,599,330,930  88.12%
   argmax                       360,244,973   1.63%     308,778,841   1.64%
   logits-digest                872,001,056   3.94%     171,544,122   0.91%
   commit                            15,032   0.00%          15,032   0.00%
   inside forward, the code outside the products, largest first:
   other-after-2-scores       2,817,517,722  12.74%   2,302,857,598  12.23%
   other-after-5-fc           2,035,262,514   9.21%   1,846,461,221   9.80%
   other-after-1-attn           909,397,678   4.11%     684,268,635   3.63%
   other-after-6-mlp-proj       783,528,961   3.54%     673,442,808   3.58%
   other-after-4-proj           784,699,226   3.55%     671,467,373   3.56%
   other-after-7-head           334,520,309   1.51%     334,520,386   1.78%
   other-after-3-mix            327,494,987   1.48%     327,494,027   1.74%
   other-embedding               65,404,359   0.30%      59,110,962   0.31%
   the regions above          8,057,825,756  36.45%   6,899,623,010  36.63%
```

What the figures show, besides the summary at the top:

- Poseidon2 saved 9.422 PGU per byte of hints on the full request: the difference of the two runs over the bytes
  of the hints, the only thing that changed. Set beside the 12.685 PGU per byte that SHA-256 of 100 MB took at
  milestone M0 (`model/m0_sp1.py`), that leaves 3.264 PGU per byte, 0.257 of SHA-256, for Poseidon2. That is
  a rate of one pair of runs set beside a rate of another run, an estimate of the hash alone and not a
  measurement of it (all from the script's output above).
- In cycles Poseidon2 is less of a gain: 1.667 cycles per byte of hints against 3.406 for SHA-256 in the region
  `hash-hints`. Keccak-256 takes fewer cycles still, 0.912 per byte, and far more gas: in SP1's gas a Keccak
  permutation is 24 rows of a large chip (section H14 of the SP1 findings), so its cycles are not what it
  costs.
- The changes of step 3 together saved 6.03 % of the cycles of the full request and 3.79 % of its gas (step 3e
  against step 2). The code outside the products is still the largest part of `forward` that is not a check:
  `other-after-2-scores` alone is 12.23 % of the cycles.

## 4. The exit test

`scripts/test-all.sh`, the whole suite, in a fresh clone of the branch at commit `aa832d9` (the commit that
added sections 1 to 3 of this file and the exit test of M7), in a folder whose path has 125 characters, not
the folder of sections 1 and 2. Since M7 the suite runs the exit test of M7 as its step 16, and those of M2 to M5
with the program of M7. Before it, the clone was set up with `scripts/m1-setup.sh`; the GPT-2 files were copied
into it from the working folder, not downloaded again, and the set-up checked each against the SHA-256 it pins;
`protoc`, one of the tools of `README.md`, "Set up", was the working folder's (`PROTOC`). The driver of the run
is not part of the repository; what it ran is the lines that start with `$`.

The output is cut: the set-up and step 16 whole, and of steps 1 to 15 the step headings and the lines that say
what passed or what a run measured. The command that cuts it, on the whole log (4,166 lines; kept outside git):

```
awk '!setup_done { print; if ($0 ~ /^M1 SET-UP DONE/) setup_done = 1; next }
     /^=== 16\/16/ { whole = 1 }
     whole { print; next }
     /^=== |^test result:|PASSED|^IDENTICAL|^ACCEPTED|^CLAUSE|^MISMATCH|^CASE |^NATIVE cases|^TAMPER cases|^SWEEP total|^RESULT |^VERIFIED|^REFUSED|^wall time|^PROGRAM |^ALL TESTS|^exit |real .* user/ { print }' log
```

```
$ git clone <repo> clean-m7 --branch m7-cheaper-guest-2026-11-24
PROTOC: the working folder's .tools/protoc-29.4/bin/protoc (libprotoc 29.4)
$ git rev-parse HEAD
aa832d904f3b00120d2cf7b7abe09b635aca2aef
$ git status --short
folder of this clone: a path of 125 characters
$ scripts/m1-setup.sh

=== 1/3 Python environment convert/.venv (uv sync)
Using CPython 3.14.7 interpreter at: /opt/homebrew/opt/python@3.14/bin/python3.14
Creating virtual environment at: convert/.venv
   Building intgpt2 @ file://<repo>/convert
      Built intgpt2 @ file://<repo>/convert
Prepared 1 package in 191ms
Installed 39 packages in 306ms
 + annotated-doc==0.0.7
 + annotated-types==0.8.0
 + anyio==4.16.0
 + click==8.5.1
 + filelock==4.2.12
 + fsspec==2026.9.0
 + h11==0.16.0
 + hf-xet==1.8.0
 + httpcore2==2.16.2
 + httpx2==2.16.2
 + huggingface-hub==2.4.0
 + idna==3.20
 + intgpt2==0.1.0 (from file://<repo>/convert)
 + jinja2==3.1.6
 + markdown-it-py==4.3.0
 + markupsafe==3.0.4
 + mdurl==0.1.2
 + mpmath==1.3.0
 + networkx==3.7
 + numpy==2.5.5
 + packaging==26.3
 + pydantic==2.14.4
 + pydantic-core==2.50.5
 + pygments==2.21.0
 + pyyaml==6.0.4
 + regex==2026.11.19
 + rich==15.0.0
 + safetensors==0.8.0
 + setuptools==84.2.1
 + shellingham==1.5.4
 + sympy==1.14.0
 + tokenizers==0.23.3
 + torch==2.15.0
 + tqdm==4.70.1
 + transformers==5.24.0
 + truststore==0.10.5
 + typer==0.29.2
 + typing-extensions==4.16.0
 + typing-inspection==0.4.5
python 3.14.7 numpy 2.5.5 torch 2.15.0 transformers 5.24.0 safetensors 0.8.0 tokenizers 0.23.3

=== 2/3 GPT-2 124M, openai-community/gpt2 at revision 607a30d783dfa663caf39e06633721c8d4cfcd7e, into attachments/raw/gpt2
config.json                   665 bytes  sha256 0daed7749b4f02b8f76240d5444551d7b08712dab4d0adb8239c56ba823bb7b4  (already there)
merges.txt                 456318 bytes  sha256 1ce1664773c50f3e0cc8842619a93edc4624525b728b188a9e0be33b7726adc5  (already there)
model.safetensors       548105171 bytes  sha256 248dfc3911869ec493c76e65bf2fcf7f615828b0254c12b473182f0f81d3a707  (already there)
tokenizer.json            1355256 bytes  sha256 8414cab924d8b9b33013f0d221c5862f365ee9be39c5c2bfae8a5a9e970478a6  (already there)
tokenizer_config.json          26 bytes  sha256 5e04eb606e3a1583530a42e36c2a6b6615c86f34fe77e44d9ddeb43ff940931f  (already there)
vocab.json                1042301 bytes  sha256 196139668be63f3b5d6574427317ae82f612a97c5d1cdaf36ed2256dbf636783  (already there)

=== 3/3 conversion to the integer weights file out/gpt2-int.bin
ok: convert/calibration/calibration.tokens.txt holds the token ids of convert/calibration/calibration.json: 12 texts, 761 tokens, shortest 51, longest 87
wrote out/gpt2-int.bin: 128057104 bytes, semantics intgpt2-v1, head matrix equalised
model commitment (SHA-256 of the file): 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
calibration: 12 texts, 761 tokens
report: out/convert-report.json
the commitment equals the one recorded in tests/expected/gpt2-int.digests.txt

=== what is on disk now (du counts in powers of 1024)
780M	convert/.venv
525M	attachments/raw/gpt2
 128057104 out/gpt2-int.bin
uv keeps the packages it downloaded in its own cache, outside this checkout (uv cache dir).

M1 SET-UP DONE (wall time of this script: 11 s)
=== 1/16 cost model scripts run (model/model.py, designs.py, m0_sp1.py, m1_products.py, m1_runs.py, m2_guest.py, m3_bounds.py, m3_checked.py, m4_tamper.py, m5_proof.py, serving.py, m7_guest.py)
=== 2/16 packed kernel equals the plain loop (model/kernels)
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 3/16 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 4/16 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.78s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 5/16 integer GPT-2, Python: primitives against the test vectors, synthetic models against plain integers; the check of the matrix products a second time in Python, on the synthetic models (convert/tests)
=== 6/16 integer GPT-2, Rust: the same vectors and synthetic models, the claim encoding, the native reference of a request, the check of the matrix products and the witness, and the native side of the tamper cases with a sweep over every hint of a request (crates/model, claim, check, host), first with overflow checks, then optimised
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.58s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.34s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.75s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.54s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.66s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 7/16 crates/model and crates/check have no floating point and compile for SP1's guest target
=== 8/16 the guest in SP1's executor, in mode plain and in mode checked, equals the native forward pass on the synthetic models; claims and hints it must refuse; the tamper cases, each refused for its reason; the guest program holds no path of this machine and is the one the verifier accepts proofs of; its inner loops can be read; the command prove with SP1's mock prover (crates/sp1, crates/guest)
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.55s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.95s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.51s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.85s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.98s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.60s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 9/16 the verifier on files that are no proofs and on forged ones, and its comparison of claims; the scripts of milestone M5 on made-up input; model/m5_proof.py on made-up lines; model/serving.py on made-up lines and the serving scripts (crates/verifier, tests/m5, tests/serving)
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.33s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.26s
test result: ok. 0 passed; 0 failed; 10 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 10/16 full-size M0 exit test (scripts/m0-exit-test.sh)
RESULT io mode=none bytes=0 cycles=1112 gas=3191 wall_s=0.005 cycles_per_s=2.259e5 peak_rss_mb=61 checks_passed=0
RESULT io mode=read bytes=100000000 cycles=1208 gas=3267 wall_s=0.084 cycles_per_s=1.443e4 peak_rss_mb=656 checks_passed=1
RESULT io mode=sum bytes=100000000 cycles=400001273 gas=429193487 wall_s=5.412 cycles_per_s=7.391e7 peak_rss_mb=2256 checks_passed=2
RESULT io mode=hash bytes=100000000 cycles=340627428 gas=1268524322 wall_s=5.643 cycles_per_s=6.037e7 peak_rss_mb=5596 checks_passed=2
RESULT io mode=both bytes=100000000 cycles=740627505 gas=1691151270 wall_s=7.871 cycles_per_s=9.409e7 peak_rss_mb=7723 checks_passed=3
RESULT io mode=read bytes=100000000 gas=off wall_s=0.083 peak_rss_mb=654 checks_passed=1
RESULT io mode=sum bytes=100000000 gas=off wall_s=1.694 peak_rss_mb=654 checks_passed=2
RESULT io mode=hash bytes=100000000 gas=off wall_s=4.013 peak_rss_mb=654 checks_passed=2
RESULT io mode=both bytes=100000000 gas=off wall_s=5.531 peak_rss_mb=654 checks_passed=3
RESULT hint honest=true exit_code=0 cycles=1522
RESULT hint honest=false exit_code=1 cycles=3966
RESULT field loop=ff_each n=1000000 cycles_n=22001464 cycles_0=1457 cycles_per_mac=22.000 gas_n=40993177 gas_0=3553 gas_per_mac=40.990
RESULT field loop=ff_lazy n=1000000 cycles_n=8595258 cycles_0=1499 cycles_per_mac=8.594 gas_n=28287007 gas_0=3588 gas_per_mac=28.283
RESULT field loop=i8f_each n=1000000 cycles_n=24001465 cycles_0=1457 cycles_per_mac=24.000 gas_n=33295543 gas_0=3553 gas_per_mac=33.292
RESULT field loop=i8f_lazy n=1000000 cycles_n=11001489 cycles_0=1475 cycles_per_mac=11.000 gas_n=21080851 gas_0=3568 gas_per_mac=21.077
RESULT field loop=i32f_each n=1000000 cycles_n=24001464 cycles_0=1456 cycles_per_mac=24.000 gas_n=37066485 gas_0=3552 gas_per_mac=37.063
RESULT field loop=i32f_lazy n=1000000 cycles_n=11001480 cycles_0=1473 cycles_per_mac=11.000 gas_n=24851788 gas_0=3567 gas_per_mac=24.848
RESULT field loop=i8f2_lazy n=1000000 cycles_n=19001582 cycles_0=1560 cycles_per_mac=19.000 gas_n=38468393 gas_0=3635 gas_per_mac=38.465
wall time of this script: 37 s
M0 EXIT TEST PASSED
=== 11/16 M1 exit test on GPT-2 124M (scripts/m1-exit-test.sh)
IDENTICAL: every digest of the NumPy run equals that of the Rust run
IDENTICAL: the greedy replies of the NumPy run equal those of the Rust run
IDENTICAL: every digest of the NumPy run equals that of the Rust run
wall time of this script: 118 s
M1 EXIT TEST PASSED
=== 12/16 M2 exit test, GPT-2 124M in the guest, mode plain (scripts/m2-exit-test.sh)
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.55s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.81s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.50s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.83s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.99s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.49s
IDENTICAL: the request made from this weights file is the tracked request
RESULT execute mode=plain prompt=16 reply=16 weights_bytes=128057104 cycles=24071732364 gas=22957875889 wall_s=245.155 checks_passed=3
      245.59 real       472.52 user         9.25 sys
IDENTICAL: the digest of the logits the guest committed is the one of the native logits, 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466, whose SHA-256 is the one the native command printed: 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
ACCEPTED: the guest ran to its end, so every reply token is the top token of the logits before it; the native command says the same
wall time of this script: 268 s
M2 EXIT TEST PASSED
=== 13/16 M3 exit test, GPT-2 124M in the guest, mode checked (scripts/m3-exit-test.sh)
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.54s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.54s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.89s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.50s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.83s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.00s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.63s
IDENTICAL: the request made from this weights file is the tracked request
ACCEPTED: every product of the request was taken from the hints and passed its check, every hint was used, and the reply is the greedy reply
RESULT execute mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=3188878237 gas=4347023801 wall_s=37.591 checks_passed=5
       38.87 real        65.82 user         1.51 sys
IDENTICAL: the digest of the logits the guest committed in mode checked is the one of the native logits, 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466, whose SHA-256 is the one the native command printed: 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
ACCEPTED: the guest ran to its end in mode checked: the hints have the length the request implies, every check passed, every hint was used, and every reply token is the top token of the logits before it
wall time of this script: 70 s
M3 EXIT TEST PASSED
=== 14/16 M4 exit test, the tamper cases on GPT-2 124M in the guest (scripts/m4-exit-test.sh)
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
IDENTICAL: the guest program is the recorded one (crates/verifier/program.txt)
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.63s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.56s
SWEEP total tried=13520 rejected_by_the_expected_check=13520 otherwise=0
SWEEP total tried=22452 rejected_by_the_expected_check=22452 otherwise=0
SWEEP total tried=8144 rejected_by_the_expected_check=8144 otherwise=0
IDENTICAL: the request made from this weights file is the tracked request
NATIVE cases=29 passed=29 failed=0
SWEEP total tried=56 rejected_by_the_expected_check=56 otherwise=0
CASE 01 pass weight-first-byte | change: the first byte of the weights file (offset 0 of 128057104) has its lowest bit flipped; claim and hints as they were | expected: commitment: the SHA-256 of the weights file is not the commitment of the claim | native: commitment: the SHA-256 of the weights file is not the commitment of the claim | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:352:5: the SHA-256 of the weights file is not the model commitment | cycles=436201316 gas=1624441122 wall_s=9.1
CASE 02 pass weight-middle-byte | change: the byte in the middle of the weights file (offset 64028552 of 128057104) has its lowest bit flipped; claim and hints as they were | expected: commitment: the SHA-256 of the weights file is not the commitment of the claim | native: commitment: the SHA-256 of the weights file is not the commitment of the claim | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:352:5: the SHA-256 of the weights file is not the model commitment | cycles=436201316 gas=1624441122 wall_s=9.1
CASE 03 pass weight-last-byte | change: the last byte of the weights file (offset 128057103 of 128057104) has its lowest bit flipped; claim and hints as they were | expected: commitment: the SHA-256 of the weights file is not the commitment of the claim | native: commitment: the SHA-256 of the weights file is not the commitment of the claim | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:352:5: the SHA-256 of the weights file is not the model commitment | cycles=436201316 gas=1624441122 wall_s=9.1
CASE 04 pass hints-one-byte-short | change: the last byte of the hints left out: 15317055 bytes | expected: hints: not a whole number of 32-bit values | native: hints: not a whole number of 32-bit values | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:321:5: the hints are not a whole number of aligned 32-bit values | cycles=452550957 gas=1651498484 wall_s=9.1
CASE 05 pass hints-one-value-short | change: the last hinted value left out: 3829263 values | expected: length of the hints: 3829263 values where the request implies 3829264 | native: length of the hints: 3829263 values where the request implies 3829264 | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:398:14: the hints do not have the length the request implies: Length { expected: Some(3829264), found: 3829263 } | cycles=478087150 gas=1702434342 wall_s=10.3
CASE 06 pass hints-one-value-long | change: one value more, a zero, after the last: 3829265 values | expected: length of the hints: 3829265 values where the request implies 3829264 | native: length of the hints: 3829265 values where the request implies 3829264 | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:398:14: the hints do not have the length the request implies: Length { expected: Some(3829264), found: 3829265 } | cycles=478087120 gas=1702434339 wall_s=10.3
CASE 07 pass hint-first-value | change: the first hinted value (hint 0: product 1 (query, key and value), block 0, head 0, position 0, entry 0) plus 1 | expected: check: product 1 (query, key and value), block 0, head 0, position 0 | native: check: product 1 (query, key and value), block 0, head 0, position 0 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 0 } | cycles=513622673 gas=1737200744 wall_s=10.9
CASE 08 pass hint-absorbed | change: hint 17281 (product 1 (query, key and value), block 0, head 0, position 7, entry 1153) plus 1, a change that the requantisation rounds away: the operands of every product, the residual stream and every logit stay as they were, so nothing but the check can notice it | expected: check: product 1 (query, key and value), block 0, head 0, position 7 | native: check: product 1 (query, key and value), block 0, head 0, position 7 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 7 } | cycles=514010173 gas=1737550905 wall_s=10.9
CASE 09 pass hints-neighbours-exchanged | change: hints 1152 and 1153 exchanged, two neighbours among the results of one position (product 1 (query, key and value), block 0, head 0, position 0, entry 1152) | expected: check: product 1 (query, key and value), block 0, head 0, position 0 | native: check: product 1 (query, key and value), block 0, head 0, position 0 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 0 } | cycles=513622673 gas=1737200744 wall_s=10.9
CASE 10 pass hints-far-apart-exchanged | change: hints 2 and 3829261 exchanged (product 1 (query, key and value), block 0, head 0, position 0, entry 2; and product 6 (second MLP matrix), block 11, head 0, position 31, entry 765): the first of the two is the first check to fail | expected: check: product 1 (query, key and value), block 0, head 0, position 0 | native: check: product 1 (query, key and value), block 0, head 0, position 0 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 0 } | cycles=513622673 gas=1737200744 wall_s=10.9
CASE 11 pass prompt-first-token-old-hints | change: prompt token 0 changed from 464 to 465; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 0 | native: check: product 1 (query, key and value), block 0, head 0, position 0 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 0 } | cycles=513622671 gas=1737200743 wall_s=10.9
CASE 12 pass hint-product-1 | change: hint 119944 (product 1 (query, key and value), block 1, head 0, position 1, entry 1000) plus 1 | expected: check: product 1 (query, key and value), block 1, head 0, position 1 | native: check: product 1 (query, key and value), block 1, head 0, position 1 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 1, head: 0, position: 1 } | cycles=661611035 gas=1880472566 wall_s=13.5
CASE 13 pass hint-product-2 | change: hint 392047 (product 2 (scores), block 3, head 7, position 3, entry 1) minus 1 | expected: check: product 2 (scores), block 3, head 7, position 3 | native: check: product 2 (scores), block 3, head 7, position 3 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Scores, block: 3, head: 7, position: 3 } | cycles=960313226 gas=2169469216 wall_s=16.4
CASE 14 pass hint-product-3 | change: hint 620456 (product 3 (mix), block 5, head 2, position 6, entry 32) plus 1 | expected: check: product 3 (mix), block 5, head 2, position 6 | native: check: product 3 (mix), block 5, head 2, position 6 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Mix, block: 5, head: 2, position: 6 } | cycles=1255409204 gas=2455478931 wall_s=19.4
CASE 15 pass hint-product-4 | change: hint 870844 (product 4 (projection), block 7, head 0, position 8, entry 700) minus 1 | expected: check: product 4 (projection), block 7, head 0, position 8 | native: check: product 4 (projection), block 7, head 0, position 8 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Proj, block: 7, head: 0, position: 8 } | cycles=1564852684 gas=2755754080 wall_s=24.8
CASE 16 pass hint-product-5 | change: hint 1145663 (product 5 (first MLP matrix), block 9, head 0, position 11, entry 3071) plus 1 | expected: check: product 5 (first MLP matrix), block 9, head 0, position 11 | native: check: product 5 (first MLP matrix), block 9, head 0, position 11 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Fc, block: 9, head: 0, position: 11 } | cycles=1908660540 gas=3090304615 wall_s=25.6
CASE 17 pass hint-product-6 | change: hint 1398149 (product 6 (second MLP matrix), block 11, head 0, position 13, entry 5) minus 1 | expected: check: product 6 (second MLP matrix), block 11, head 0, position 13 | native: check: product 6 (second MLP matrix), block 11, head 0, position 13 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: MlpProj, block: 11, head: 0, position: 13 } | cycles=2253247482 gas=3423864437 wall_s=29.0
CASE 18 pass prompt-last-token-old-hints | change: prompt token 15 (the last) changed from 257 to 258; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 15 | native: check: product 1 (query, key and value), block 0, head 0, position 15 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 15 } | cycles=2254552358 gas=3425297155 wall_s=29.0
CASE 19 pass reply-first-token-old-hints | change: reply token 0 (the first; it is the input of position 16) changed from 1588 to 1589; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 16 | native: check: product 1 (query, key and value), block 0, head 0, position 16 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 16 } | cycles=2254607693 gas=3425347164 wall_s=41.6
CASE 20 pass reply-middle-token-old-hints | change: reply token 8 (the middle; it is the input of position 24) changed from 40 to 41; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 24 | native: check: product 1 (query, key and value), block 0, head 0, position 24 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 24 } | cycles=2255050559 gas=3425747350 wall_s=29.0
CASE 21 pass hint-product-7 | change: hint 3355568 (product 7 (output head), block 12, head 0, position 23, entry 25128) with its top bit flipped | expected: check: product 7 (output head), block 12, head 0, position 23 | native: check: product 7 (output head), block 12, head 0, position 23 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Head, block: 12, head: 0, position: 23 } | cycles=3148283112 gas=4300709176 wall_s=37.8
CASE 22 pass reply-last-token-old-hints | change: reply token 15 (the last; it is the input of position 31) changed from 553 to 554; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 31 | native: check: product 1 (query, key and value), block 0, head 0, position 31 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 31 } | cycles=3165287738 gas=4321404933 wall_s=37.6
CASE 23 pass hint-last-value | change: the last hinted value (hint 3829263: product 6 (second MLP matrix), block 11, head 0, position 31, entry 767) minus 1 | expected: check: product 6 (second MLP matrix), block 11, head 0, position 31 | native: check: product 6 (second MLP matrix), block 11, head 0, position 31 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: MlpProj, block: 11, head: 0, position: 31 } | cycles=3173656305 gas=4333807328 wall_s=37.5
CASE 24 pass prompt-token-hints-made-again | change: prompt token 15 changed from 257 to 258; the hints made again by the witness for the changed prompt and the old reply. The greedy reply to the changed prompt has token 13 where the old reply has 1588, at reply token 0 | expected: top-token rule: reply token 0 is not the top token of the logits before it | native: top-token rule: reply token 0 is not the top token of the logits before it | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:273:9: a reply token is not the top token of the logits before it | cycles=3174270612 gas=4334221352 wall_s=37.6
CASE 25 pass reply-first-token-hints-made-again | change: reply token 0 (the first) changed from 1588 to 1589; the hints made again by the witness for the changed reply | expected: top-token rule: reply token 0 is not the top token of the logits before it | native: top-token rule: reply token 0 is not the top token of the logits before it | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:273:9: a reply token is not the top token of the logits before it | cycles=3174270576 gas=4334221019 wall_s=37.8
CASE 26 pass reply-middle-token-hints-made-again | change: reply token 8 (the middle) changed from 40 to 41; the hints made again by the witness for the changed reply | expected: top-token rule: reply token 8 is not the top token of the logits before it | native: top-token rule: reply token 8 is not the top token of the logits before it | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:273:9: a reply token is not the top token of the logits before it | cycles=3179095241 gas=4337408811 wall_s=37.6
CASE 27 pass reply-last-token-hints-made-again | change: reply token 15 (the last) changed from 553 to 554; the hints made again by the witness for the changed reply | expected: top-token rule: reply token 15 is not the top token of the logits before it | native: top-token rule: reply token 15 is not the top token of the logits before it | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:273:9: a reply token is not the top token of the logits before it | cycles=3183316737 gas=4340197824 wall_s=37.5
CASE 28 pass another-model-with-its-own-commitment | change: the byte at offset 128057103 of the weights file has its lowest bit flipped, the commitment of the claim is the SHA-256 of the changed file, and the hints are made again: a request about another model, whose greedy reply to this prompt is the same reply. Not a rejection: this shows what the guest cannot refuse | expected: accepted | native: accepted | guest: exit code 0, 218 bytes of public values, no panic | cycles=3188878237 gas=4347023801 wall_s=37.7
CASE 29 pass control | change: nothing changed: the honest request under the same harness | expected: accepted | native: accepted | guest: exit code 0, 218 bytes of public values, no panic | cycles=3188878237 gas=4347023801 wall_s=37.6
TAMPER cases=29 passed=29 failed=0 guest_wall_s=678.7
      712.73 real      1144.04 user        34.03 sys
CLAUSE holds: a changed weight makes the guest fail: 3 of 3 cases refused for the expected reason
CLAUSE holds: a changed prompt token makes the guest fail: 3 of 3 cases refused for the expected reason
CLAUSE holds: a changed reply token makes the guest fail: 6 of 6 cases refused for the expected reason
CLAUSE holds: a changed hint makes the guest fail: 15 of 15 cases refused for the expected reason
ACCEPTED, as it must be: control
ACCEPTED, as it must be: another-model-with-its-own-commitment
IDENTICAL: the control executed the cycles and reported the prover gas of the recorded run of the same program on the same request
wall time of this script: 840 s
M4 EXIT TEST PASSED
=== 15/16 M5 exit test, part A, real proofs with SP1's CPU prover and the bundle for the GPU machine (scripts/m5-exit-test.sh)
        0.17 real         0.03 user         0.04 sys
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
IDENTICAL: the guest program is the recorded one (crates/verifier/program.txt)
IDENTICAL: the verifying key of this guest is the one the verifier has
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.32s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.25s
test result: ok. 0 passed; 0 failed; 10 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.83s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.46s
RESULT execute mode=checked prompt=4 reply=5 weights_bytes=168008 hints_bytes=13520 cycles=2057043 gas=3840916 wall_s=0.056 checks_passed=5
RESULT execute mode=checked prompt=4 reply=5 weights_bytes=177248 hints_bytes=22452 cycles=2656354 gas=4560120 wall_s=0.068 checks_passed=5
RESULT execute mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=562586 gas=670750 wall_s=0.017 checks_passed=5
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
RESULT prove prover=cpu kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=562586 gas=670750 client_s=7.980 setup_s=0.669 prove_s=37.449 sp1_verify_s=0.027 peak_rss_bytes=7048724480 gpu_server_peak_rss_bytes=none proof_bytes=1272695 public_values_bytes=126 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
       46.70 real       330.19 user        73.23 sys
VERIFIED
        0.03 real         0.03 user         0.00 sys
RESULT prove prover=cpu kind=core mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=562586 gas=670750 client_s=8.028 setup_s=0.667 prove_s=15.244 sp1_verify_s=0.068 peak_rss_bytes=11205394432 gpu_server_peak_rss_bytes=none proof_bytes=2922499 public_values_bytes=126 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
       24.37 real       171.66 user        40.61 sys
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
RESULT prove prover=cpu kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=112552 gas=200143 client_s=8.195 setup_s=0.683 prove_s=36.023 sp1_verify_s=0.000 peak_rss_bytes=10960715776 gpu_server_peak_rss_bytes=none proof_bytes=1272569 public_values_bytes=0 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
       45.49 real       332.64 user        68.96 sys
RESULT prove-elf prover=cpu kind=compressed client_s=8.305 setup_s=0.692 prove_s=33.873 sp1_verify_s=0.028 peak_rss_bytes=11404623872 gpu_server_peak_rss_bytes=none proof_bytes=1272569 public_values_bytes=0 vkey=0x006546d5b6036287116325efcb9a5bcd2b143a6d384834bb72d82ac530b20174
       43.26 real       324.07 user        61.42 sys
RESULT prove prover=mock kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=0.189 setup_s=0.671 prove_s=0.017 sp1_verify_s=0.000 peak_rss_bytes=636223488 gpu_server_peak_rss_bytes=none proof_bytes=701 public_values_bytes=126 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
VERIFIED
CASE 1 pass: accepted, exit code 0
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
CASE 2 pass: refused for the expected reason, exit code 1
REFUSED claim-commitment: the proof is about another claim: another model commitment
CASE 3 pass: refused for the expected reason, exit code 1
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
CASE 4 pass: refused for the expected reason, exit code 1
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 13, expected 14
CASE 5 pass: refused for the expected reason, exit code 1
REFUSED claim-reply: the proof is about another claim: reply token 4 is 29, expected 30
CASE 6 pass: refused for the expected reason, exit code 1
REFUSED public-values: the public values in the file are not those the proof commits to
CASE 7 pass: refused for the expected reason, exit code 1
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
CASE 8 pass: refused for the expected reason, exit code 1
REFUSED file: not a proof file: io error: unexpected end of file
CASE 9 pass: refused for the expected reason, exit code 1
REFUSED file: not a proof file: io error: unexpected end of file
CASE 10 pass: refused for the expected reason, exit code 1
REFUSED program: the proof is about another program: verifying key hash 0x006546d5b6036287116325efcb9a5bcd2b143a6d384834bb72d82ac530b20174
CASE 11 pass: refused for the expected reason, exit code 1
REFUSED exit-code: the run that was proved ended with exit code 1, expected 0
CASE 12 pass: refused for the expected reason, exit code 1
REFUSED kind: a core proof, expected a compressed one
CASE 13 pass: refused for the expected reason, exit code 1
REFUSED shape: the proof holds 0 recursion public values, expected 187
CASE 14 pass: refused for the expected reason, exit code 1
REFUSED request: the request file names another model commitment than --commitment
CASE 15 pass: refused for the expected reason, exit code 1
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.13s
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
IDENTICAL: the program of the build from the bundle is the recorded one
ACCEPTED: 1 card(s), none GeForce or Titan, CUDA 12.8
REFUSED: CUDA 12.6 is below 12.8, with which SP1's GPU server was built
REFUSED: NVIDIA GeForce RTX 5090 is a GeForce or Titan card: section 2.8 of NVIDIA's driver licence
REFUSED: NVIDIA TITAN RTX is a GeForce or Titan card: section 2.8 of NVIDIA's driver licence
REFUSED: /dev/shm has 65536 KiB, below 4194304: start the container with a larger one
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
RESULT prove prover=cpu kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=8.008 setup_s=0.754 prove_s=37.370 sp1_verify_s=0.027 peak_rss_bytes=10677747712 gpu_server_peak_rss_bytes=none proof_bytes=1272695 public_values_bytes=126 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
VERIFIED
RESULT prove prover=cpu kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=8.008 setup_s=0.754 prove_s=37.370 sp1_verify_s=0.027 peak_rss_bytes=10677747712 gpu_server_peak_rss_bytes=none proof_bytes=1272695 public_values_bytes=126 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
wall time of this script: 360 s
M5 EXIT TEST, PART A, PASSED
=== 16/16 M7 exit test, GPT-2 124M in the guest with the program of M7, both requests, and mode plain (scripts/m7-exit-test.sh)

## Machine
$ uname -mrs; sysctl -n machdep.cpu.brand_string hw.memsize 2>/dev/null || true
Darwin 24.6.0 arm64
Apple M4 Pro
25769803776

## Tool versions
$ rustc --version; cargo --version; cargo prove --version; rustc +succinct --version
rustc 1.99.0 (b940084d7 2026-09-28)
cargo 1.99.0 (5f94df478 2026-08-27)
cargo-prove sp1 (d83ed91 2026-10-23T15:22:23.918277000Z)
rustc 1.96.0-dev

## Build: the native command, then the SP1 side, which compiles the guest for RISC-V; the guest program must be the one crates/verifier/program.txt names
$ cargo build --release 2>&1 | tail -1
    Finished `release` profile [optimized] target(s) in 0.04s
$ (cd crates/sp1 && cargo build --release 2>&1 | grep -E '^(warning: intgpt2-sp1|error|    Finished)')
warning: intgpt2-sp1@0.1.0: rustc +succinct --version: "rustc 1.96.0-dev\n"
warning: intgpt2-sp1@0.1.0: intgpt2-guest built at 2026-11-24 05:01:16
    Finished `release` profile [optimized] target(s) in 0.54s
$ crates/sp1/target/release/intgpt2-sp1 program | tee out/m7/exit/program.txt
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
IDENTICAL: the guest program is the one of crates/verifier/program.txt, whose key the verifier has

## Clause 1, request tests/requests/gpt2-16x16.txt in mode checked: the native reference, the witness, then the guest
$ target/release/intgpt2 request --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt 2>&1 | tee out/m7/exit/native-16x16.txt
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 16 reply 16 logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb values 804112
reply is the greedy reply: yes
attention weights 76032 zero 2581
intgpt2 request: 32 positions, 14 threads, 0.48 s (weights file read before the clock started)
$ target/release/intgpt2 witness --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --out out/m7/exit/hints-16x16.bin 2>&1 | grep -E '^hints |greedy'
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
reply is the greedy reply: yes
$ /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --mode checked --hints out/m7/exit/hints-16x16.bin 2>&1 | grep -E 'RESULT|REGION|SYSCALL|MISMATCH|REJECTED|check:|guest|committed:|native|^hints |^seed |CHECKED|maximum resident|peak memory footprint| real ' | tee out/m7/exit/guest-16x16.txt
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
native check of the hints, as the guest makes it:
hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
seed 62b5ce3e4270aa46e3249019e7c2c05eabf9506a15dc4658ae151a5a0ab294d7
CHECKED hints=3829264 challenges=147025 weight_pass=123532032 linear_rows=5534992 attention=1331712
guest: exit code 0, 218 bytes of public values
guest standard error: hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
native: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
native: sha256 of the logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
native: attention weights 76032 zero 2581
check: public values are the claim as given: 186 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 16 tokens
check: digest of the logits equals native: 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466; the native logits have the sha256 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
check: the logits of the native run with hinted products are those of the native run: sha256 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
REGION argmax cycles=9649379 calls=1
REGION challenges-1-attn cycles=10758933 calls=12
REGION challenges-2-scores cycles=1841763 calls=144
REGION challenges-3-mix cycles=3634815 calls=144
REGION challenges-4-proj cycles=3589112 calls=12
REGION challenges-5-fc cycles=14344296 calls=12
REGION challenges-6-mlp-proj cycles=3589140 calls=12
REGION challenges-7-head cycles=19551489 calls=1
REGION commit cycles=1516 calls=1
REGION derive-seed cycles=3927 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=2695578734 calls=1
REGION hash-hints cycles=25528651 calls=1
REGION hash-weights cycles=436195650 calls=1
REGION load-weights cycles=16349367 calls=1
REGION logits-digest cycles=5360976 calls=1
REGION other-after-1-attn cycles=21611191 calls=36
REGION other-after-2-scores cycles=2585798 calls=432
REGION other-after-3-mix cycles=10258768 calls=432
REGION other-after-4-proj cycles=21164115 calls=36
REGION other-after-5-fc cycles=58055590 calls=36
REGION other-after-6-mlp-proj cycles=21204204 calls=36
REGION other-after-7-head cycles=10454247 calls=1
REGION other-embedding cycles=1859378 calls=3
REGION product-1-attn cycles=437224717 calls=36
REGION product-2-scores cycles=24211351 calls=432
REGION product-3-mix cycles=17202795 calls=432
REGION product-4-proj cycles=149593676 calls=36
REGION product-5-fc cycles=581040743 calls=36
REGION product-6-mlp-proj cycles=570258024 calls=36
REGION product-7-head cycles=768840539 calls=1
REGION take-1-attn cycles=1328796 calls=36
REGION take-2-scores cycles=133920 calls=432
REGION take-3-mix cycles=460944 calls=432
REGION take-4-proj cycles=444060 calls=36
REGION take-5-fc cycles=1771164 calls=36
REGION take-6-mlp-proj cycles=444060 calls=36
REGION take-7-head cycles=1206215 calls=1
REGION weight-pass-1-attn cycles=403876396 calls=12
REGION weight-pass-4-proj cycles=134916708 calls=12
REGION weight-pass-5-fc cycles=538356239 calls=12
REGION weight-pass-6-mlp-proj cycles=539655780 calls=12
REGION weight-pass-7-head cycles=733386547 calls=1
SYSCALL POSEIDON2 772232
SYSCALL SHA_COMPRESS 2074415
SYSCALL SHA_EXTEND 2074415
RESULT execute mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=3188878237 gas=4347023801 wall_s=37.596 checks_passed=5
       38.86 real        65.89 user         1.47 sys
          6101958656  maximum resident set size
          5817668552  peak memory footprint
IDENTICAL: the native logits have the SHA-256 that the record of milestone M3 has for this request, 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb, and the guest's digest of its logits is the native one, 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
ACCEPTED: the guest ran to its end in mode checked: the hints have the length the request implies, their digest is the native one, every check passed, every hint was used, and every reply token is the top token of the logits before it

## Clause 1, request tests/requests/gpt2-512x512.txt in mode checked: the native reference, the witness, then the guest
$ target/release/intgpt2 request --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt 2>&1 | tee out/m7/exit/native-512x512.txt
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 512 reply 512 logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43 values 25731584
reply is the greedy reply: yes
attention weights 75571200 zero 38404921
intgpt2 request: 1024 positions, 14 threads, 1.50 s (weights file read before the clock started)
$ target/release/intgpt2 witness --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt --out out/m7/exit/hints-512x512.bin 2>&1 | grep -E '^hints |greedy'
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
reply is the greedy reply: yes
$ /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt --mode checked --hints out/m7/exit/hints-512x512.bin 2>&1 | grep -E 'RESULT|REGION|SYSCALL|MISMATCH|REJECTED|check:|guest|committed:|native|^hints |^seed |CHECKED|maximum resident|peak memory footprint| real ' | tee out/m7/exit/guest-512x512.txt
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
native check of the hints, as the guest makes it:
hints digest 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
seed 7b2cf30868490e086e4a8cc8f60db58b29ca1a1a0f47eaa52c505b4f930f417a
CHECKED hints=195674624 challenges=289873 weight_pass=123532032 linear_rows=177119744 attention=188891136
guest: exit code 0, 4186 bytes of public values
guest standard error: hints digest 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 512 tokens reply 512 tokens
committed: digest of the logits 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f
native: digest of the logits 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f
native: sha256 of the logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
native: attention weights 75571200 zero 38404921
check: public values are the claim as given: 4154 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 512 tokens
check: digest of the logits equals native: 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f; the native logits have the sha256 fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
check: the logits of the native run with hinted products are those of the native run: sha256 fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
REGION argmax cycles=308778841 calls=1
REGION challenges-1-attn cycles=10759224 calls=12
REGION challenges-2-scores cycles=57409538 calls=144
REGION challenges-3-mix cycles=3634285 calls=144
REGION challenges-4-proj cycles=3589197 calls=12
REGION challenges-5-fc cycles=14344267 calls=12
REGION challenges-6-mlp-proj cycles=3589219 calls=12
REGION challenges-7-head cycles=19551484 calls=1
REGION commit cycles=15032 calls=1
REGION derive-seed cycles=41535 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=16599330930 calls=1
REGION hash-hints cycles=1304497717 calls=1
REGION hash-weights cycles=436195650 calls=1
REGION load-weights cycles=16349367 calls=1
REGION logits-digest cycles=171544122 calls=1
REGION other-after-1-attn cycles=684268635 calls=36
REGION other-after-2-scores cycles=2302857598 calls=432
REGION other-after-3-mix cycles=327494027 calls=432
REGION other-after-4-proj cycles=671467373 calls=36
REGION other-after-5-fc cycles=1846461221 calls=36
REGION other-after-6-mlp-proj cycles=673442808 calls=36
REGION other-after-7-head cycles=334520386 calls=1
REGION other-embedding cycles=59110962 calls=3
REGION product-1-attn cycles=1137334981 calls=36
REGION product-2-scores cycles=2194464349 calls=432
REGION product-3-mix cycles=1745999640 calls=432
REGION product-4-proj cycles=493155058 calls=36
REGION product-5-fc cycles=1459425018 calls=36
REGION product-6-mlp-proj cycles=1407502111 calls=36
REGION product-7-head cycles=1261813165 calls=1
REGION take-1-attn cycles=42469020 calls=36
REGION take-2-scores cycles=113376672 calls=432
REGION take-3-mix cycles=14174352 calls=432
REGION take-4-proj cycles=14157468 calls=36
REGION take-5-fc cycles=56624796 calls=36
REGION take-6-mlp-proj cycles=14157468 calls=36
REGION take-7-head cycles=38597423 calls=1
REGION weight-pass-1-attn cycles=403876417 calls=12
REGION weight-pass-4-proj cycles=134916661 calls=12
REGION weight-pass-5-fc cycles=538356287 calls=12
REGION weight-pass-6-mlp-proj cycles=539655756 calls=12
REGION weight-pass-7-head cycles=733386514 calls=1
SYSCALL POSEIDON2 36901038
SYSCALL SHA_COMPRESS 2145963
SYSCALL SHA_EXTEND 2145963
RESULT execute mode=checked prompt=512 reply=512 weights_bytes=128057104 hints_bytes=782698496 cycles=18836985890 gas=21618071690 wall_s=194.333 checks_passed=5
      224.87 real       417.73 user         6.37 sys
          9803284480  maximum resident set size
          9331645928  peak memory footprint
IDENTICAL: the native logits have the SHA-256 that the record of milestone M3 has for this request, fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43, and the guest's digest of its logits is the native one, 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f
ACCEPTED: the guest ran to its end in mode checked: the hints have the length the request implies, their digest is the native one, every check passed, every hint was used, and every reply token is the top token of the logits before it

## Clause 2: mode plain on 16 + 16 still agrees with the native forward pass
$ /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt 2>&1 | grep -E 'RESULT|MISMATCH|check:|guest|committed:|native|maximum resident|peak memory footprint| real ' | tee out/m7/exit/plain-16x16.txt
guest: exit code 0, 218 bytes of public values
committed: mode 0 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
native: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
native: sha256 of the logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
native: attention weights 76032 zero 2581
check: public values are the claim as given: 186 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 16 tokens
check: digest of the logits equals native: 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466; the native logits have the sha256 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
RESULT execute mode=plain prompt=16 reply=16 weights_bytes=128057104 cycles=24071732364 gas=22957875889 wall_s=244.671 checks_passed=3
      245.10 real       472.06 user         8.16 sys
          5142380544  maximum resident set size
          4854567184  peak memory footprint
IDENTICAL: in mode plain the guest commits the native digest of the logits, and accepts the greedy reply

## Clause 3: cycles and prover gas of M3 and after each change, from the record
$ python3 -I model/m7_guest.py
== the runs, mode checked (program, cycles and PGU measured)
   step  program                     16 + 16 cycles     16 + 16 PGU  512 + 512 cycles    512 + 512 PGU
   m3    204,360 bytes 8b2b9942...bf06   3,260,186,740   4,557,022,592    22,108,731,834   31,330,818,140
   1     204,464 bytes de0bfe92...ac6f   3,233,533,379   4,412,468,639    20,746,999,757   23,956,494,510
   1k    204,984 bytes d6f78627...6072   3,221,970,207   4,548,278,730    20,156,138,835   30,832,432,214
   2     202,496 bytes 548ee567...dd75   3,211,618,346   4,367,110,985    20,046,518,233   22,470,606,623
   3a    201,840 bytes 34db19d0...b472   3,211,033,601   4,366,862,002    19,531,123,396   22,177,257,859
   3b    202,400 bytes 85368c60...eaca   3,205,130,418   4,362,702,643    19,342,294,776   22,103,651,958
   3c    202,680 bytes 7f21ce5d...082e   3,197,951,402   4,354,353,949    19,127,354,717   21,782,056,135
   3d    202,632 bytes 511f81df...5ba8   3,190,775,300   4,349,156,689    18,897,739,479   21,634,382,527
   3e    202,456 bytes c6460347...4a5c   3,188,878,237   4,347,023,801    18,836,985,890   21,618,071,690
   m3: the program of milestone M3, the baseline
   1: change 1, the digest of the hints by SP1's Poseidon2 (D-011)
   1k: the same program with the digest of the hints by Keccak-256, the second candidate of D-011; never the recorded program
   2: change 2, the digest of the logits by the same Poseidon2 sponge
   3a: change 3a, one pass fewer over each row of attention scores
   3b: change 3b, one pass fewer over each row of the MLP's hidden values
   3c: change 3c, queries, keys and values requantised over slices
   3d: change 3d, the residual add and LayerNorm over slices, one pass fewer
   3e: change 3e, the arg-max keeps its largest entry

== each change against the step it changed, and against the program of M3 (derived)
   1: 16 + 16: cycles -0.82 %, gas -3.17 % against m3
      512 + 512: cycles -6.16 %, gas -23.54 % against m3
   1k: 16 + 16: cycles -1.17 %, gas -0.19 % against m3
      512 + 512: cycles -8.83 %, gas -1.59 % against m3
   2: 16 + 16: cycles -0.68 %, gas -1.03 % against 1; cycles -1.49 %, gas -4.17 % against m3
      512 + 512: cycles -3.38 %, gas -6.20 % against 1; cycles -9.33 %, gas -28.28 % against m3
   3a: 16 + 16: cycles -0.02 %, gas -0.01 % against 2; cycles -1.51 %, gas -4.17 % against m3
      512 + 512: cycles -2.57 %, gas -1.31 % against 2; cycles -11.66 %, gas -29.22 % against m3
   3b: 16 + 16: cycles -0.18 %, gas -0.10 % against 3a; cycles -1.69 %, gas -4.26 % against m3
      512 + 512: cycles -0.97 %, gas -0.33 % against 3a; cycles -12.51 %, gas -29.45 % against m3
   3c: 16 + 16: cycles -0.22 %, gas -0.19 % against 3b; cycles -1.91 %, gas -4.45 % against m3
      512 + 512: cycles -1.11 %, gas -1.45 % against 3b; cycles -13.49 %, gas -30.48 % against m3
   3d: 16 + 16: cycles -0.22 %, gas -0.12 % against 3c; cycles -2.13 %, gas -4.56 % against m3
      512 + 512: cycles -1.20 %, gas -0.68 % against 3c; cycles -14.52 %, gas -30.95 % against m3
   3e: 16 + 16: cycles -0.06 %, gas -0.05 % against 3d; cycles -2.19 %, gas -4.61 % against m3
      512 + 512: cycles -0.32 %, gas -0.08 % against 3d; cycles -14.80 %, gas -31.00 % against m3

== the program of M3 against its record
   step m3, 512 + 512: 22,108,731,834 cycles, 31,330,818,140 PGU (measured); research/runs/M3-exit-test.md: 22,108,731,834 cycles, 31,330,818,140 PGU (measured): the same

== D-011: the digest of the hints by Poseidon2 against SHA-256 over the same hints, request of 512 + 512 tokens
   gas: 31,330,818,140 PGU with SHA-256 (step m3), 23,956,494,510 with Poseidon2 (step 1): 23.54 % less (derived)
   D-011's condition, at least 10 % less: met
   per byte of hints (782,698,496 bytes): 9.422 PGU and 1.740 cycles less (derived; the whole run's difference over the bytes of the hints, the only thing that changed)
   beside milestone M0, where SHA-256 of 100 MB took 12.685 PGU per byte (model/m0_sp1.py): 3.264 PGU per byte left for Poseidon2, 0.257 of SHA-256 (derived from two runs, so an estimate of the hash alone, not a measurement of it)
   region hash-hints: 2,666,067,920 cycles with SHA-256, 1,304,497,647 with Poseidon2 (measured): 3.406 and 1.667 cycles per byte (derived)
   POSEIDON2 calls: 32,612,439 (measured); 1 + bytes / 24 rounded up = 32,612,439 (derived)

== Keccak-256 against Poseidon2 over the same hints (step 1k against step 1), request of 512 + 512 tokens
   gas: 30,832,432,214 PGU with Keccak-256, 23,956,494,510 with Poseidon2: Keccak-256 +28.70 % (derived); cycles -2.85 %
   against SHA-256 (step m3): Keccak-256 -1.59 % gas
   region hash-hints: 713,637,164 cycles with Keccak-256 (measured): 0.912 cycles per byte (derived)
   Keccak-256 measures better than Poseidon2: no

== change 3 as a whole: step 3e against step 2 (derived)
   16 + 16: cycles -0.71 %, gas -0.46 %
   512 + 512: cycles -6.03 %, gas -3.79 %

== the stop rule of M7: the gas of the full request after the changes (step 3e) below that of M3
   21,618,071,690 PGU against 31,330,818,140: -31.00 % (derived): below
   cycles: 18,836,985,890 against 22,108,731,834: -14.80 % (derived)

== where the cycles of the full request go, step 3e beside step m3 (regions measured, shares derived)
   region                         m3 cycles   share       3e cycles   share
   hash-weights                 436,195,654   1.97%     436,195,650   2.32%
   load-weights                  16,349,300   0.07%      16,349,367   0.09%
   hash-hints                 2,666,067,920  12.06%   1,304,497,717   6.93%
   derive-seed                       41,549   0.00%          41,535   0.00%
   forward                   17,757,583,200  80.32%  16,599,330,930  88.12%
   argmax                       360,244,973   1.63%     308,778,841   1.64%
   logits-digest                872,001,056   3.94%     171,544,122   0.91%
   commit                            15,032   0.00%          15,032   0.00%
   inside forward, the code outside the products, largest first:
   other-after-2-scores       2,817,517,722  12.74%   2,302,857,598  12.23%
   other-after-5-fc           2,035,262,514   9.21%   1,846,461,221   9.80%
   other-after-1-attn           909,397,678   4.11%     684,268,635   3.63%
   other-after-6-mlp-proj       783,528,961   3.54%     673,442,808   3.58%
   other-after-4-proj           784,699,226   3.55%     671,467,373   3.56%
   other-after-7-head           334,520,309   1.51%     334,520,386   1.78%
   other-after-3-mix            327,494,987   1.48%     327,494,027   1.74%
   other-embedding               65,404,359   0.30%      59,110,962   0.31%

wall time of this script: 516 s

M7 EXIT TEST PASSED

wall time of this script: 2485 s

ALL TESTS PASSED
     2484.95 real      6996.11 user       543.73 sys
         11404623872  maximum resident set size
                   0  average shared memory size
                   0  average unshared data size
                   0  average unshared stack size
           123827399  page reclaims
              166705  page faults
                   0  swaps
                   0  block input operations
                   0  block output operations
                   0  messages sent
                   0  messages received
                6216  signals received
               91469  voluntary context switches
            17606812  involuntary context switches
           106804384  instructions retired
            61010036  cycles elapsed
             3522896  peak memory footprint
exit 0
```

What it shows:

- **The program is the same file in another folder**: every `PROGRAM` line of the run is `bytes=202456
  sha256=c6460347...4a5c`, the program of step 3e, and the tests of `crates/sp1/tests/program.rs` (step 8)
  require it to be the one of `crates/verifier/program.txt`.
- **Clause 1**: in step 16 both requests give the cycles and gas of step 3e to the last digit (3,188,878,237
  cycles and 4,347,023,801 PGU; 18,836,985,890 and 21,618,071,690), the native logits have the SHA-256 of the
  record of M3, and the guest ran to its end with five checks passing.
- **Mode plain** on 16 + 16 tokens: 24,071,732,364 cycles and 22,957,875,889 PGU with the program of M7
  (measured), against 24,116,716,849 cycles with the program of M3 in that mode (`research/runs/M3-exit-test.md`,
  section 4): the digest of the logits of step 2 and the tuning of step 3 run in mode plain too, where the
  products, computed, are most of the cycles.
- **The tamper cases** (step 14): 29 of 29, with every reason as expected, and the control equal to the run of
  the same program in this file.
- **The proof** (step 15): the CPU proof of `synth-c` with the key of M7, verified, and the changed cases
  refused; it says nothing about GPT-2 and predicts no GPU.
- The whole suite took 2484.95 s, with 11,404,623,872 bytes for its largest process (measured, one run).
- After this run, commit `5bdc649` added one line of output to `scripts/m7-exit-test.sh` (it prints
  `crates/verifier/program.txt`) and one to `model/m7_guest.py` (the share of the regions `other-`); the fix
  round after the verifiers (section 5) made `scripts/m4-exit-test.sh` and `scripts/m5-exit-test.sh` also
  require the `PROGRAM` line to be in this file. Verifier A ran the exit test of M7 again with the first of
  these, in a clone of its own, and got every value of this section (section 5).

The new key also means that the proofs made before M7, of the program of M3, are refused: the verifier of
M7, run in the working folder on the proof of 512 + 512 tokens of milestone M6 (kept outside git;
`research/runs/M6-exit-test.md` has its SHA-256):

```
$ crates/verifier/target/release/intgpt2-verify --proof out/m6/gpu/gpu-512x512-20261123T111732Z.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
expected program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5, guest file of 202456 bytes with sha256 c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c, SP1 6.10.0
expected claim: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 512 tokens reply 512 tokens
proof file: 1276755 bytes, sha256 00c8c139941c663fc872221b8340a3f6f68aa76e751b1d990839004df5428aa6
REFUSED program: the proof is about another program: verifying key hash 0x0071c455e117adc28cba85cb41b6203f78442c1ec57eb03b1f3fbde4ed8087fe
exit code 1
```

The same for the two proofs of part B of milestone M5, of 16 + 16 and 64 + 64 tokens (kept outside git; their
SHA-256, `f344aeb4...d8bf` and `deb1b758...296c`, are those of `research/runs/M5-exit-test.md`, part B), the
second against the request of 64 + 64 tokens that the runs of M3 made from the tracked prompts
(`out/m3/gpt2-64x64.txt`, not tracked; `research/runs/M3-exit-test.md`, section 4, has the command):

```
$ crates/verifier/target/release/intgpt2-verify --proof out/m5/gpu/gpu-16x16-20261122T201135Z.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
expected program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5, guest file of 202456 bytes with sha256 c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c, SP1 6.10.0
expected claim: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
proof file: 1272787 bytes, sha256 f344aeb43624e7669ee557d2ac054b9a16300c7c769418359aa8dc5bb42bd8bf
REFUSED program: the proof is about another program: verifying key hash 0x0071c455e117adc28cba85cb41b6203f78442c1ec57eb03b1f3fbde4ed8087fe
exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m5/gpu/gpu-64x64-20261122T203134Z.proof --request out/m3/gpt2-64x64.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
expected program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5, guest file of 202456 bytes with sha256 c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c, SP1 6.10.0
expected claim: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 64 tokens reply 64 tokens
proof file: 1273171 bytes, sha256 deb1b758aff36b2cb4d1add674465425a5c110d9f1650494f4305edb505a296c
REFUSED program: the proof is about another program: verifying key hash 0x0071c455e117adc28cba85cb41b6203f78442c1ec57eb03b1f3fbde4ed8087fe
exit code 1
```

`crates/verifier/program.txt` of this commit, which pairs the guest's file with the hash of its verifying key:

```
$ grep -v '^#' crates/verifier/program.txt
sp1 6.10.0
circuit v6.1.0
elf_bytes 202456
elf_sha256 c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
vkey_hash 3da35996 7afba135 11c4c85e 29d45213 123177c7 626d6bdc 483b4a39 2cc873b5
vkey_bytes32 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
```

## 5. Two verifiers that did not build it

Two verifier agents that had not built M7 were started at commit `58b4bc1`, each in a fresh clone of its own
outside the working folder, with no network downloads and nothing to change outside their clone. Their reports
are summarised here; they are not tracked otherwise.

**Verifier A**, the measurements: **VERDICT PASS**.

| Task | Result |
|---|---|
| `scripts/m7-exit-test.sh` in its clone | `M7 EXIT TEST PASSED`; the `PROGRAM` line, and the cycles and gas of 16 + 16 and 512 + 512 tokens in mode checked and of 16 + 16 in mode plain, equal to step 3e and section 4 to the last digit, and so is every `REGION`, `SYSCALL`, `committed:`, `native:` and `check:` line of the two checked runs; only wall times and memory differ (512 + 512: 195.696 s against 195.782 s) |
| change 1 again, at its commit `15a583a`: `scripts/m7-runs.sh 512x512` | `PROGRAM bytes=204464 sha256=de0bfe92...ac6f`, 20,746,999,757 cycles and 23,956,494,510 PGU, equal to step 1, the run that D-011's condition rests on; all 64 lines that do not depend on time equal |
| `python3 -I model/m7_guest.py`, and the figures the documents quote | the output equals section 3; every figure of M7 in the summary of this file, `SPEC-0002` sections 11 and 14, `docs/02-designs.md`, `docs/05-open-questions.md`, `plan/DECISIONS.md` (D-011), the README and the M7 row of `plan/BUILD-PLAN.md` is the script's output or a measured line of this file |

**Verifier B**, the review and the light tests, with nothing built of `crates/sp1` or `crates/guest`:
**VERDICT PASS**, "Wrong: nothing".

| Check | Result |
|---|---|
| The top-level workspace needs nothing of SP1, and no constant of SP1's permutation is in a tracked file | PASS: `cargo tree` lists 13 crates, none of SP1; none of the 480 round constants of `sp1-primitives` nor of the 149 of `slop-koala-bear` (the ones `poseidon2_init` uses) is in a tracked file |
| The digest of `SPEC-0002`, section 6, against `challenge::digest`, the guest's `Precompile` and `crates/sp1/src/digest.rs`, and SP1's sources | PASS, no disagreement found; the counts of `SYSCALL POSEIDON2` are what the encoding implies. Where they could part, noted: SP1 hashes a `usize` length and this repository a `u64`, the same 8 bytes on SP1's target; an element at or above the modulus cannot occur; whether the executor agrees with SP1's Poseidon2 chip only a proof tests (the CPU proof of `synth-c`, section 4); the Python oracle and the top-level tests cannot see a stale vector file, which only `crates/sp1/tests/digest.rs` can |
| The changes of `crates/model` keep every integer | PASS: each change read for equivalence, empty, one-element rows and ties included |
| `cargo test` and `cargo test --release` (68 tests each), the Python tests of `convert` (26), `tests/m5` (28 and 21), `tests/serving` (16), `model/m4_tamper.py --control`, `model/m7_guest.py` | PASS |
| The rules of `CLAUDE.md` on the diff: no claim of soundness or security, `SPEC-0002` Draft, nothing of the rental, dates, derived figures from scripts | PASS |
| The commits of the steps, and the table at the top against section 2 | PASS: the nine commits are on the branch; the 36 figures of the table equal the `RESULT` lines |

**The fix round.** Both verifiers passed, so no round of fixes was needed for the verdict. Their points worth a
word were taken up in one round, in the commit after `58b4bc1`; it changed no program:

- Section 5 was still empty: it is this section.
- The documents said the verifier of M7 refuses the proofs of M5 and M6, and only the proof of M6 had been run:
  the two proofs of M5 were run too (section 4), and are refused for their key.
- `CLAUDE.md` said that `scripts/m5-gpu-verify.sh` verifies the proofs of M5 and M6 here: it now says that it did,
  with the verifier of their program, and that on this branch they are refused.
- `CLAUDE.md` had "The hash is called in one module" changed into "The hashes of the check are defined in one
  module", which reads as a change of a rule: the sentence is back for SHA-256, which is still called only in
  `crates/check/src/challenge.rs`, and the digest of the hints is described beside it, its sponge in the same
  module and its permutation called, as the plan of M7 has it, in the guest and in `crates/sp1`. The owner is
  asked to confirm this reading in the pull request.
- `scripts/m4-exit-test.sh` and `scripts/m5-exit-test.sh` checked the program against
  `crates/verifier/program.txt` only; the plan says the checks pinned to M3 point at the record of M7: they now
  also require the `PROGRAM` line to be in this file.
- `SPEC-0002`, section 6, gave 32,612,439 calls of the precompile as those of "the runs"; that is step 1, and the
  section now also gives the 36,901,038 of the program of M7, which hashes its logits too.
- `docs/05-open-questions.md` called the 23.54 % measured; it is derived from measured gas, and says so.
- Two doc comments of `crates/host/src/tamper.rs` still named `intgpt2 sweep`; they name `intgpt2-sp1 sweep`.
  (`model/m4_tamper.py` keeps its labels: they describe the record of M4, which `intgpt2` made.)
- `crates/sp1/tests/digest.rs` had SP1's `Poseidon2ByteHash::hash` copied line for line as the reference of a
  test; it now has a second implementation written from section 6 of `SPEC-0002`, byte by byte, which the
  tests hold the repository's digest to as before.
- Section 4 ran at `aa832d9`, before `5bdc649` added two lines of output: said in section 4.

After that round, at its commit `208c364`, the two exit tests whose program check it changed were run again in
the working folder, `scripts/m5-exit-test.sh` and then `scripts/m4-exit-test.sh`. Their output is not recorded
here beyond these lines of it, which are the same as in section 4 but for the wall time:

```
IDENTICAL: the guest program is the recorded one (crates/verifier/program.txt), and its runs are in research/runs/M7-exit-test.md
M5 EXIT TEST, PART A, PASSED
IDENTICAL: the guest program is the recorded one (crates/verifier/program.txt), and its runs are in research/runs/M7-exit-test.md
TAMPER cases=29 passed=29 failed=0 guest_wall_s=662.3
IDENTICAL: the control executed the cycles and reported the prover gas of the recorded run of the same program on the same request
M4 EXIT TEST PASSED
```

## 6. Not done, and limits

- Nothing was proved: this is SP1's executor. Whether the lower prover gas gives a shorter proving time on a
  GPU is for milestone M8 to measure (`docs/05-open-questions.md`, Q4).
- No security claim. Changing the hash of the hints changes the argument that `SPEC-0002`, section 9 sketches;
  the sketch is still a sketch, and the sponge's construction is SP1's, read in its source and not analysed
  here.
- Keccak-256 was measured only as a variant of step 1 in the executor, with one implementation in the guest
  (`crates/guest/src/main.rs`, module `keccak`); a better implementation of it might cost less, though a
  permutation of SP1's Keccak chip costs what section H14 says whatever the code around it.
- The tuning of step 3 is of this program and this compiler; it changes no integer, and the forward pass of
  `crates/model` runs natively too, where it was not measured.
- The digest of the hints is written on the guest's standard error, which SP1's prover does not keep; it is a
  test aid of the executor's runs.
