# Record of milestone M12: Stage 2 complete

**State, 28 Nov 2026: part A passed; part B was not started.** Milestone M12 of `plan/BUILD-PLAN.md` has four
items on both architectures. Part A, on the development machine and at no cost, built and measured two of them
in SP1's executor and made a third ready. Part B, on a rented machine, makes every proof and measures the other
two; the session that did part A could not start it, for the reason given under "Part B" below. Nothing was
rented and nothing was proved on a GPU. Until part B is recorded here, **the exit test of M12 is not met**.

No security claim is made for anything in this record. `specs/SPEC-0002-checked-matmul.md` is a draft that
nobody has reviewed; a tamper case that passes shows that one change was refused, and nothing about changes
that were not tried. Gemma 3 270M is Google's model, released under the Gemma Terms of Use
(https://ai.google.dev/gemma/terms) with the Gemma Prohibited Use Policy; `scripts/m10-setup.sh` downloads it,
and whoever runs that script is bound by both.

Every number below is measured, with its command in the transcript, or derived by `model/m12_stage2.py` from
the transcript, or called an estimate. The planning session's expectations in the plan were estimates; where
part A measured the same thing, the measurement stands in their place, and where it did not, they stay
estimates.

## The four items

| Item | What | State | Where |
|---|---|---|---|
| 1 | SP1's GPU server takes the card's permit only when a shard's traces are ready | **made ready, not run**: the patch is written and applies to SP1's source at the release commit; its added functions compile and behave on their own; not built (no CUDA here) | section 4 of the transcript |
| 2 | Several requests in one proof | **built and measured in the executor, not proved on a GPU**: both models; CPU proofs of a batch on a synthetic model of each architecture | sections 2 and 6 |
| 3 | The check's pass over a weight matrix in an order that reuses memory | **built and measured in the executor**: every value the same as in the old order; cycles and prover gas of both models; its effect on the shards of a proof not measured | sections 2 and 6 |
| 4 | A control on the machine of the proofs | **not done**: it is part B. The baseline commit builds the programs of M9 and M10 byte for byte, in a fresh clone | section 3 |

## Part A, on the laptop: passed

The baseline is commit `69d6616ee1dc97ba6e3f56a92dd45eb7362d6438`, the last of `main` before M12: its code is
what verifies the proofs of M9 and M10 (section 3). Part A's exit test, `scripts/m12-exit-test.sh`, ran at
commit `ef7ba9b77d55f38dac9998954a25e5ebf38e9a54` in 3,433 s and ended with `M12 EXIT TEST, PART A: PASSED` (section 2). The tree was
clean when it started (its first `git status` prints nothing). While it ran, the session wrote documents and
changed three older exit-test scripts, which the second `git status`, inside `scripts/m12-runs.sh`, lists;
nothing under `crates/` or `convert/`, and no script that the test runs, changed during the run, and the two
`PROGRAM` lines are the same at its start and inside it.

**The two guest programs of M12** (measured: the lines `PROGRAM` and the files `program.txt`):

| | GPT-2 124M | Gemma 3 270M |
|---|---|---|
| Guest program file | 206,464 bytes, SHA-256 `7a0edb4884947c4f130abf306d0d6824838587b7113274ca730d7afe5b2b08ae` | 223,344 bytes, SHA-256 `452ebb60747c0d6c26af8822b7df122c86e9073560834ae8d6f6898621e420db` |
| Hash of its verifying key | `0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82` | `0x006ff692da2f58b3aa0599fff3a8b2e7a315734b055e694649bb6ab498cf61e3` |
| Before M12 | 202,456 bytes, SHA-256 `c6460347...4a5c` (M7) | 218,040 bytes, SHA-256 `186a2761...ff63` (M10) |

**One request alone, SP1's executor** (measured, one run each; the changes derived):

| | GPT-2 124M, 16 + 16 | GPT-2 124M, 512 + 512 | Gemma 3 270M, 16 + 16 | Gemma 3 270M, 512 + 512 |
|---|---|---|---|---|
| Cycles | 3,008,618,984 | 18,647,821,305 | 6,493,188,096 | 29,966,891,601 |
| Against the program before | -5.65 % | -1.00 % | -5.72 % | -1.53 % |
| Prover gas (PGU) | 4,223,989,121 | 21,435,735,219 | 9,133,693,194 | 38,160,813,209 |
| Against the program before | -2.83 % | -0.84 % | -3.13 % | -1.03 % |

The plan's stop rule, "a new program costs more cycles or prover gas than the old one on any request", **did not
fire**.

**Item 3, the same values in both orders.** The check of a request prints, for every weight matrix of the model,
the values of the pass block after block and those of the pass column after column, with the challenge vector
the check derives for that matrix in that run: 49 matrices and 65,280 values of GPT-2 124M and 73 matrices and
78,976 values of Gemma 3 270M, in each of seven recorded runs, with none differing (measured: the lines
`PASS-ORDERS`). The same on every matrix of the six synthetic models, on matrices of rows around the two of a
step and the 1,024 of a block, and at the largest terms (the tests of section 2). The sums of the checks after
the pass are the same code as before. Every tamper case of one request keeps its result: 29 of
29 for GPT-2 124M and 29 of 29 for Gemma 3 270M ended as expected, as at M4
and M10.

**Item 2, several requests in one run** (measured, one run each; per request and ratios derived):

| | GPT-2 124M | Gemma 3 270M |
|---|---|---|
| Eight requests of 16 + 16 tokens: cycles; prover gas | 5,304,891,025; 6,593,252,486 PGU | 11,226,390,825; 14,308,624,935 PGU |
| Per request | 663,111,378; 824,156,561 PGU | 1,403,298,853; 1,788,578,117 PGU |
| Against one such request alone | 4.537 times fewer cycles, 5.125 times less gas | 4.627 times fewer cycles, 5.107 times less gas |
| Two requests of 512 + 512 tokens: cycles; prover gas | 34,558,620,423; 38,746,818,382 PGU | not run here: more memory than the laptop has |
| Per request, against one alone | 1.079 times fewer cycles, 1.106 times less gas | |
| The part of a run that does not grow with its requests, 16 + 16 tokens | 2,680,580,121 cycles, 89.1 % of one request alone | 5,817,016,278 cycles, 89.6 % |
| The same, 512 + 512 tokens | 2,737,022,187 cycles, 14.7 % | |

The tamper cases of a batch of eight requests, in the guest: 8 of 8 for GPT-2 124M and
8 of 8 for Gemma 3 270M ended as expected: the number of requests changed in the bytes
of the claim, a request repeated, a request left out, two requests exchanged, a token of one request changed,
and the control.

**Real proofs of a batch, on the CPU, of synthetic models** (measured; they say nothing about the real models
and predict no GPU): a batch of two requests of 4 + 5 tokens on `synth-c` proved in 37.228 s and on
`gemma3-synth-c` in 39.526 s, each a compressed proof of 1,272,779 and 1,272,781
bytes, each accepted by its own build of the verifier, which printed both requests; each verifier refused the
requests exchanged, one left out, one repeated and one token changed, and the proof of the other program. One
request proved alone is accepted as a batch of one, and refused where two are expected.

**What the benchmark's documents say about proving a session's requests together**
(`research/evidence/benchmark-batching.md`, read before item 2 was built): they do not require one proof per
request ("A system may emit one proof per request (as both v0.1 systems do) or multiple proofs per request."),
they hand a session's requests to the prover in one call, and they count a proof that covers several replies
once ("a proof covering multiple replies is counted once"). They do not say in so many words that one proof may
cover several requests, and one sentence can be read two ways. Both forms were built: one request is a batch of
one.

**Gemma's own code, a measurement only** (part A, step 4; measured regions, shares derived): on the full
request the models' own code between the products is 36.95 % of GPT-2 124M's cycles and 31.72 % of Gemma 3
270M's. Per position Gemma's takes 1.38 times as many cycles, for a model of other sizes, which is not a
comparison of one thing changed. Nothing was changed for it.

## Part B, on a rented machine: not started

The prompt of M12 gives the owner's go-ahead for the rentals in advance, within a cap, and tells the session not
to wait for a yes. The session wrote the cost statement and issued the command that rents a machine. **The tool
the session runs in refused that command**: its permission layer does not let a session rent on its own. The
session did not look for a way round it. This is the case the prompt provides for ("something needs my
decision ... stop that part, leave the work committed on its branch ... write the question down").

- **Nothing was rented, and nothing was spent.** No instance existed before or after (checked with the rental
  tool's own listing).
- **The cost statement** (part A, step 8), in machine-hours, since no price is recorded in a tracked file
  (`plan/DECISIONS.md`, D-014): the list of part B is estimated at **6.34 machine-hours, 8.24 with a margin of
  30 %** (`python3 -I model/m12_stage2.py`, last table; projected from the executor's prover gas at the seconds
  per unit of gas of the proofs of M9 and M10, with estimates for the set-up, the executor run and the serving
  runs). At the hourly price of the offers seen that day the estimate with its margin was inside the cap; the
  figures are in the session's report, not here.
- **What is ready**: `scripts/m12-bundle.sh` packs both checkouts' programs, both weights files and the
  machine's script; `scripts/m12-gpu-all.sh` runs on the machine by itself: the set-up of two checkouts, the
  patched server's build with a limit of 45 minutes, the smallest proof, the control (item 4), the new programs
  with the released and the patched server (item 1), a batch of eight for both models, two full requests of the
  second model in the executor, the full requests, and both serving runs, with one archive of results after
  every step. It was read through and its syntax checked; it has not run.
- **The question for the owner**: allow the session to rent (and to reach the machine), or rent the machine
  yourself and hand the session its address; then part B, the verification of every proof on the laptop, the
  results in `RESULTS.md` and the README, the release's files, the two verifier agents and the pull request
  follow.

## What the exit test asks, and where it is shown

| The exit test of `plan/BUILD-PLAN.md`, "Milestone M12" | State | Where |
|---|---|---|
| Each of the four items done and measured, or stopped by a stop rule with its reason | items 2 and 3 built and measured in the executor; item 1 made ready; item 4 not done. No stop rule of the plan fired; part B stopped on the permission above | this page |
| Both models on new programs: the full request proved and verified with the new keys | **not done** (part B) | |
| The proving times and multiples beside M9's and M10's | **not done** (part B) | |
| The cost per request of a batch of 8 short requests | in the executor: section 6. As a proof: **not done** (part B) | section 6 |
| The A/B of the GPU server | **not done** (part B) | |
| The control on the same machine | **not done** (part B) | |
| The test that the new order of item 3 computes every value the old one did; the tamper cases of both models, batches included | done | section 2 |
| The proofs of M9 and M10 still verify with the code of the baseline commit, in a fresh clone | done | section 3 |
| A table of what M12 touched, by area | done, for part A | section 6 |
| The new results in `RESULTS.md`, the README, `plan/ROADMAP.md` | part A's, in `RESULTS.md` and `plan/ROADMAP.md`; the README's results and figures wait for the proofs | |
| The release `v0.1.0` prepared with M12's proofs | **not done** (part B) | |
| `PUBLIC-RELEASE-CHECKLIST.md` re-checked on everything M12 added | done for part A | the checklist, "Re-checked at milestone M12" |
| `scripts/test-all.sh --quick` passes in a fresh clone | done | section 5 |
| Two verifier agents, each in a fresh clone | **not done**: they read the whole of M12, after part B | |

## Open, for the owner

1. **Part B**, above.
2. **Item 3 is more than a reordering.** The plan says that item 3 only reorders memory reads. With the loop as
   it was, the new order adds a few instructions for each block and column and would have cost slightly more
   cycles than the old one, which the plan's stop rule forbids. The pass was therefore also written two rows a
   step: 35 instructions for two steps where there were 19 for one. Every value is the same integer, and the
   test compares them; the mathematics of the check did not change. If the owner wants the pure reordering, it
   is one function (`block_column` in `crates/check/src/field.rs`), and both programs change again.
3. **The attention checks of a batch share their challenge vectors.** The plan says that the attention checks
   stay per request. They do, in their sums; the challenge vector of a check is, as before, a function of the
   seed and the label alone, so the requests of a batch use the same vector, as the positions of one request
   always did. Giving each request its own vectors would change the derivation of SPEC-0002, section 6. No
   security claim is made either way; the sketch of section 9 does not cover batches.
4. **Whether the benchmark counts a proof of several requests** is not settled by its documents
   (`research/evidence/benchmark-batching.md`). It matters to an adapter, which this repository does not have.
5. **The README's "Check a real proof yourself"** names the proofs of M9 and M10, which the verifiers of this
   branch refuse for their program (section 2, step 6); they verify at commit `69d6616`. It is rewritten when
   M12's proofs exist.

## How to read it

- Lines starting with `$` are commands, typed at the root of the repository; what follows is their output,
  with this machine's paths replaced (`scrub` in `scripts/env.sh`).
- `RESULT execute` lines give the cycles and the prover gas of one run of a guest in SP1's executor;
  `requests=N` at their end is the number of requests of the run, and `prompt=` and `reply=` the tokens of all
  of them. `REGION` lines are the totals of SP1's cycle tracker (`crates/README.md`, "Cycle tracking").
  `PASS-ORDERS` lines compare the two orders of the pass over every weight matrix. `CASE` lines are tamper
  cases, and `TAMPER` their count.
- The sections `## Mode checked, MODEL-WHAT-SIZE` inside section 2 are what `model/m12_stage2.py` reads.

## Transcript

### 1. The baseline: `scripts/test-all.sh --quick` on the unchanged tree, commit `69d6616`, before anything was changed

The steps and the end of its output (the whole output is kept outside git):

```
=== 1/17 cost model scripts run (model/model.py, designs.py, m0_sp1.py, m1_products.py, m1_runs.py, m2_guest.py, m3_bounds.py, m3_checked.py, m4_tamper.py, m5_proof.py, serving.py, m7_guest.py, m10_gemma3.py, m10_touched.py); the figures of README.md and INTEGRATION.md are those of the records (model/public.py --check), and the four figures of README.md are what model/figures.py draws from them
=== 2/17 packed kernel equals the plain loop (model/kernels)
=== 3/17 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
=== 4/17 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
=== 5/17 integer GPT-2 and integer Gemma 3, Python: primitives against the test vectors, synthetic models against plain integers; the check of the matrix products a second time in Python, on the synthetic models (convert/tests)
=== 6/17 integer GPT-2 and integer Gemma 3, Rust: the same vectors and synthetic models, the claim encoding, the native reference of a request, the check of the matrix products and the witness, and the native side of the tamper cases with a sweep over every hint of a request (crates/model, gemma3, claim, check, host), first with overflow checks, then optimised
=== 7/17 crates/model, crates/gemma3 and crates/check have no floating point and compile for SP1's guest target
=== 8/17 the guest in SP1's executor, in mode plain and in mode checked, equals the native forward pass on the synthetic models; claims and hints it must refuse; the tamper cases, each refused for its reason; the guest program holds no path of this machine and is the one the verifier accepts proofs of; its inner loops can be read; the command prove with SP1's mock prover (crates/sp1, crates/guest)
=== 9/17 the verifier on files that are no proofs and on forged ones, and its comparison of claims; the scripts of milestone M5 on made-up input; model/m5_proof.py on made-up lines; model/serving.py on made-up lines and the serving scripts (crates/verifier, tests/m5, tests/serving)
=== 10/17 full-size M0 exit test: skipped (--quick)
=== 11/17 M1 exit test on GPT-2 124M: skipped (--quick)
=== 12/17 M2 exit test, GPT-2 124M in the guest, mode plain: skipped (--quick)
=== 13/17 M3 exit test, GPT-2 124M in the guest, mode checked: skipped (--quick)
=== 14/17 M4 exit test, the tamper cases on GPT-2 124M in the guest: skipped (--quick)
=== 15/17 M5 exit test, part A, real proofs with SP1's CPU prover: skipped (--quick)
=== 16/17 M7 exit test, GPT-2 124M in the guest with the program of M7: skipped (--quick)
=== 17/17 M10 exit test, part A, the integer Gemma 3 270M: skipped (--quick)
wall time of this script: 262 s
ALL TESTS PASSED
EXIT 0
```

### 2. Part A: the exit test `scripts/m12-exit-test.sh`

```
$ scripts/m12-exit-test.sh

## 1. Machine, tools, commit
$ sysctl -n machdep.cpu.brand_string
Apple M4 Pro
$ sysctl -n hw.ncpu
14
$ sysctl -n hw.memsize
25769803776
$ sw_vers -productVersion
15.6.1
$ uname -srm
Darwin 24.6.0 arm64
$ rustc --version
rustc 1.100.0 (0ef1bc386 2026-11-09)
$ cargo prove --version
cargo-prove sp1 (d83ed91 2026-10-23T15:22:23.918277000Z)
$ rustc +succinct --version
rustc 1.96.0-dev
$ git rev-parse HEAD
ef7ba9b77d55f38dac9998954a25e5ebf38e9a54
$ git status --short | head -20

## Build, and the two guest programs, which must be the recorded ones, with their verifying keys
$ cargo build --release 2>&1 | grep -E '^(error|    Finished)'
    Finished `release` profile [optimized] target(s) in 3.24s
$ (cd crates/sp1 && cargo build --release 2>&1) | grep -E '^(error|    Finished)'
    Finished `release` profile [optimized] target(s) in 35.93s
$ (cd crates/verifier && cargo build --release --locked 2>&1) | grep -E '^(error|    Finished)'
    Finished `release` profile [optimized] target(s) in 0.88s
$ (cd crates/verifier-gemma3 && cargo build --release --locked 2>&1) | grep -E '^(error|    Finished)'
    Finished `release` profile [optimized] target(s) in 0.88s
$ crates/sp1/target/release/intgpt2-sp1 program
PROGRAM bytes=206464 sha256=7a0edb4884947c4f130abf306d0d6824838587b7113274ca730d7afe5b2b08ae
$ crates/sp1/target/release/intgpt2-sp1 program --arch gemma3
PROGRAM bytes=223344 sha256=452ebb60747c0d6c26af8822b7df122c86e9073560834ae8d6f6898621e420db
$ crates/sp1/target/release/intgpt2-sp1 vkey > out/m12/vkey-gpt2.txt && cmp out/m12/vkey-gpt2.txt crates/verifier/program.txt && grep -v '^#' out/m12/vkey-gpt2.txt && echo 'IDENTICAL: the first program and its verifying key are the recorded ones'
sp1 6.10.0
circuit v6.1.0
elf_bytes 206464
elf_sha256 7a0edb4884947c4f130abf306d0d6824838587b7113274ca730d7afe5b2b08ae
vkey_hash 1b3de433 0c4a8974 1a2714ae 76958151 184407a5 6a046c0f 638255cf 36dada82
vkey_bytes32 0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82
IDENTICAL: the first program and its verifying key are the recorded ones
$ crates/sp1/target/release/intgpt2-sp1 vkey --arch gemma3 > out/m12/vkey-gemma3.txt && cmp out/m12/vkey-gemma3.txt crates/verifier-gemma3/program.txt && grep -v '^#' out/m12/vkey-gemma3.txt && echo 'IDENTICAL: the second program and its verifying key are the recorded ones'
sp1 6.10.0
circuit v6.1.0
elf_bytes 223344
elf_sha256 452ebb60747c0d6c26af8822b7df122c86e9073560834ae8d6f6898621e420db
vkey_hash 37fb496d 0bd62cea 40b33ffe 3a8b2e7a 18ab9a58 1579a519 1376d569 18cf61e3
vkey_bytes32 0x006ff692da2f58b3aa0599fff3a8b2e7a315734b055e694649bb6ab498cf61e3
IDENTICAL: the second program and its verifying key are the recorded ones
$ python3 -I model/guest_loops.py | sed -n '/mode checked: the check of products/,/mode checked: the scores check/p'
   mode checked: the check of products 1, 4, 5, 6, 7 (intgpt2_check::Checked::linear): 5 such loops
      73 instructions at 780114b4 to 780115d4: ld, addi, ld, ld, add, sd, lui, add, ld, add, ld, addi, ld, ld, ld, beq, li, mv, sd, bgeu, mul, sub, mv, bgeu, slli, ld, sub, bgeu, divu, srli, bltu, mv, sd, slli, ld, add, andi, addi, slli, add, sd, beqz, li, ld, add, sd, mul, sd, mv, ld, ld, j, ld, ld, ld, ld, add, sltu, add, add, add, sltu, add, add, sd, sd, sd, sd, addi, addi, mv, mv, beq
      35 instructions at 7801160c to 78011694: lb, lb, ld, ld, ld, ld, mulhsu, mul, add, mulhsu, mul, add, mulhsu, add, addi, add, sltu, add, sltu, mul, add, sltu, add, add, mulhsu, mul, add, sltu, add, add, add, add, addi, add, bltu
      29 instructions at 78011740 to 780117b0: bgeu, ld, add, lb, ld, ld, mul, mulhsu, mul, mulhsu, ld, ld, ld, ld, add, add, sltu, add, add, add, sltu, add, sd, sd, sd, sd, addi, addi, bne
      18 instructions at 78011ab4 to 78011af8: lw, ld, ld, mulhsu, add, mul, add, sltu, add, mulhsu, mul, add, sltu, add, add, addi, addi, bne
      18 instructions at 78011b14 to 78011b58: lw, ld, ld, mulhsu, add, mul, add, sltu, add, mulhsu, mul, add, sltu, add, add, addi, addi, bne
   mode checked: the scores check (intgpt2_check::checks::Scores::row): 3 such loops

## 2. The tests of M12. Item 3: the pass over a weight matrix block after block gives the values of the pass column after column
$ cargo test --release -p intgpt2-check --lib 2>&1 | grep -E '^test [a-z_0-9:]+ \.\.\.|^test result: .* [1-9][0-9]* passed|FAILED|panicked at'
test challenge::tests::the_digest_is_the_output_as_little_endian_words ... ok
test challenge::tests::the_sponge_gets_the_length_then_the_values_in_blocks_padded_with_zeros ... ok
test challenge::tests::a_block_has_the_elements_of_its_bytes_and_each_is_below_2_to_the_24 ... ok
test field::tests::the_largest_sums_do_not_overflow ... ok
test field::tests::the_pass_in_blocks_at_the_largest_terms ... ok
test request::shape_tests::the_count_from_the_shape_of_the_integer_gpt2_is_the_count_of_its_config ... ok
test request::shape_tests::the_count_of_another_shape ... ok
test request::tests::the_calls_cover_every_position_once ... ok
test request::tests::the_number_of_hints_does_not_depend_on_the_cut ... ok
test field::tests::reduce_equals_the_remainder ... ok
test field::tests::the_pass_in_blocks_gives_the_values_of_the_pass_by_columns ... ok
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
$ cargo test --release -p intgpt2-host --test pass_orders 2>&1 | grep -E '^test [a-z_0-9:]+ \.\.\.|^test result: .* [1-9][0-9]* passed|FAILED|panicked at'
test both_orders_give_the_same_values_on_every_matrix_of_the_synthetic_models ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

## Item 2: the claim of a batch; the seed of a batch against the Python oracle; batches natively on the six synthetic models
$ cargo test --release -p intgpt2-claim 2>&1 | grep -E '^test [a-z_0-9:]+ \.\.\.|^test result: .* [1-9][0-9]* passed|FAILED|panicked at'
test tests::a_claim_of_the_encoding_before_the_version_field_is_refused ... ok
test tests::a_batch_is_its_header_and_then_request_after_request ... ok
test tests::decode_inverts_encode ... ok
test tests::encoding_is_the_documented_layout ... ok
test tests::claims_that_differ_in_what_a_batch_shares_make_no_batch ... ok
test tests::every_other_length_is_rejected ... ok
test tests::malformed_fields_are_rejected ... ok
test tests::public_values_are_the_claim_then_the_digest ... ok
test tests::public_values_of_a_batch_are_the_batch_then_one_digest_for_each_request ... ok
test tests::the_order_and_the_number_of_the_requests_are_part_of_the_bytes ... ok
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
$ cargo test --release -p intgpt2-check --test vectors 2>&1 | grep -E '^test [a-z_0-9:]+ \.\.\.|^test result: .* [1-9][0-9]* passed|FAILED|panicked at'
test a_check_with_no_challenge_would_accept_anything ... ok
test labels_ignore_what_a_product_does_not_have ... ok
test the_seed_depends_on_every_input ... ok
test mix_check_equals_python_accepts_the_product_and_rejects_a_changed_value ... ok
test the_seed_of_a_batch_equals_python ... ok
test dot_equals_python ... ok
test reduce_equals_python ... ok
test seed_equals_python ... ok
test linear_check_equals_python_accepts_the_product_and_rejects_a_changed_value ... ok
test scores_check_equals_python_accepts_the_product_and_rejects_a_changed_value ... ok
test challenges_equal_python ... ok
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
$ cargo test --release -p intgpt2-host --test batch 2>&1 | grep -E '^test [a-z_0-9:]+ \.\.\.|^test result: .* [1-9][0-9]* passed|FAILED|panicked at'
test a_reply_that_is_not_the_greedy_reply_is_refused_in_its_request ... ok
test the_order_of_the_requests_is_part_of_what_is_checked ... ok
test the_hints_of_a_batch_are_those_of_its_requests_and_the_check_accepts_them ... ok
test a_changed_hint_is_refused_by_the_check_of_its_request ... ok
test the_tamper_cases_of_a_batch_end_as_expected_natively ... ok
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s

## Batches in the guest, in SP1's executor, on the six synthetic models: both modes, a batch against its requests alone, the tamper cases of a batch, a claim of the old encoding
$ (cd crates/sp1 && cargo test --release --test batch 2>&1) | grep -E '^test [a-z_0-9:]+ \.\.\.|^test result: .* [1-9][0-9]* passed|FAILED|panicked at'
test a_claim_of_the_encoding_before_the_version_field_is_refused_by_both_guests ... ok
test the_guest_accepts_a_batch_in_both_modes_and_commits_a_digest_for_each_request ... ok
test the_tamper_cases_of_a_batch_stop_the_guest_for_their_reason ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.33s

## The verifier's comparison of a batch, in both builds; the Python oracle on a batch
$ (cd crates/verifier && cargo test --release --test compare 2>&1) | grep -E '^test [a-z_0-9:]+ \.\.\.|^test result: .* [1-9][0-9]* passed|FAILED|panicked at'
test a_batch_is_accepted_with_one_digest_for_each_request ... ok
test another_length_is_refused_also_if_the_tokens_run_on ... ok
test a_change_in_each_field_is_refused_and_named ... ok
test the_claim_and_any_digest_are_accepted_and_the_digest_is_returned ... ok
test another_order_number_or_token_of_the_requests_is_refused_and_named ... ok
test the_number_of_requests_changed_in_the_bytes_is_not_a_claim ... ok
test values_that_are_no_claim_are_refused ... ok
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
$ (cd crates/verifier-gemma3 && cargo test --release --test compare 2>&1) | grep -E '^test [a-z_0-9:]+ \.\.\.|^test result: .* [1-9][0-9]* passed|FAILED|panicked at'
test a_batch_is_accepted_with_one_digest_for_each_request ... ok
test a_change_in_each_field_is_refused_and_named ... ok
test another_length_is_refused_also_if_the_tokens_run_on ... ok
test the_claim_and_any_digest_are_accepted_and_the_digest_is_returned ... ok
test another_order_number_or_token_of_the_requests_is_refused_and_named ... ok
test the_number_of_requests_changed_in_the_bytes_is_not_a_claim ... ok
test values_that_are_no_claim_are_refused ... ok
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
$ convert/.venv/bin/python -I -m unittest discover -s convert/tests -p 'test_check.py' 2>&1 | tail -4
----------------------------------------------------------------------
Ran 6 tests in 1.338s

OK

## 3. The tamper cases on the real models, in the guest. One request of 16 + 16 tokens: the 29 cases of milestone M4, each model
$ /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 tamper --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt 2>&1 | grep -E '^(CASE|TAMPER|request|hints)| real |footprint'
request prompt 16 reply 16 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
CASE 01 pass weight-first-byte | change: the first byte of the weights file (offset 0 of 128057104) has its lowest bit flipped; claim and hints as they were | expected: commitment: the SHA-256 of the weights file is not the commitment of the claim | native: commitment: the SHA-256 of the weights file is not the commitment of the claim | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:360:5: the SHA-256 of the weights file is not the model commitment | cycles=436201916 gas=1624441790 wall_s=6.8
CASE 02 pass weight-middle-byte | change: the byte in the middle of the weights file (offset 64028552 of 128057104) has its lowest bit flipped; claim and hints as they were | expected: commitment: the SHA-256 of the weights file is not the commitment of the claim | native: commitment: the SHA-256 of the weights file is not the commitment of the claim | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:360:5: the SHA-256 of the weights file is not the model commitment | cycles=436201916 gas=1624441790 wall_s=6.8
CASE 03 pass weight-last-byte | change: the last byte of the weights file (offset 128057103 of 128057104) has its lowest bit flipped; claim and hints as they were | expected: commitment: the SHA-256 of the weights file is not the commitment of the claim | native: commitment: the SHA-256 of the weights file is not the commitment of the claim | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:360:5: the SHA-256 of the weights file is not the model commitment | cycles=436201916 gas=1624441790 wall_s=6.7
CASE 04 pass hints-one-byte-short | change: the last byte of the hints left out: 15317055 bytes | expected: hints: not a whole number of 32-bit values | native: hints: not a whole number of 32-bit values | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:328:5: the hints are not a whole number of aligned 32-bit values | cycles=452551583 gas=1651499172 wall_s=6.7
CASE 05 pass hints-one-value-short | change: the last hinted value left out: 3829263 values | expected: length of the hints: 3829263 values where the request implies 3829264 | native: length of the hints: 3829263 values where the request implies 3829264 | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:415:14: the hints do not have the length the request implies: Length { expected: Some(3829264), found: 3829263 } | cycles=478090636 gas=1702437731 wall_s=7.6
CASE 06 pass hints-one-value-long | change: one value more, a zero, after the last: 3829265 values | expected: length of the hints: 3829265 values where the request implies 3829264 | native: length of the hints: 3829265 values where the request implies 3829264 | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:415:14: the hints do not have the length the request implies: Length { expected: Some(3829264), found: 3829265 } | cycles=478090606 gas=1702437729 wall_s=7.5
CASE 07 pass hint-first-value | change: the first hinted value (hint 0: product 1 (query, key and value), block 0, head 0, position 0, entry 0) plus 1 | expected: check: request 0, product 1 (query, key and value), block 0, head 0, position 0 | native: check: request 0, product 1 (query, key and value), block 0, head 0, position 0 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Attn, block: 0, head: 0, position: 0 } | cycles=511060477 gas=1735471933 wall_s=8.0
CASE 08 pass hint-absorbed | change: hint 17281 (product 1 (query, key and value), block 0, head 0, position 7, entry 1153) plus 1, a change that the requantisation rounds away: the operands of every product, the residual stream and every logit stay as they were, so nothing but the check can notice it | expected: check: request 0, product 1 (query, key and value), block 0, head 0, position 7 | native: check: request 0, product 1 (query, key and value), block 0, head 0, position 7 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Attn, block: 0, head: 0, position: 7 } | cycles=511448026 gas=1735822119 wall_s=8.0
CASE 09 pass hints-neighbours-exchanged | change: hints 1152 and 1153 exchanged, two neighbours among the results of one position (product 1 (query, key and value), block 0, head 0, position 0, entry 1152) | expected: check: request 0, product 1 (query, key and value), block 0, head 0, position 0 | native: check: request 0, product 1 (query, key and value), block 0, head 0, position 0 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Attn, block: 0, head: 0, position: 0 } | cycles=511060477 gas=1735471933 wall_s=8.1
CASE 10 pass hints-far-apart-exchanged | change: hints 2 and 3829261 exchanged (product 1 (query, key and value), block 0, head 0, position 0, entry 2; and product 6 (second MLP matrix), block 11, head 0, position 31, entry 765): the first of the two is the first check to fail | expected: check: request 0, product 1 (query, key and value), block 0, head 0, position 0 | native: check: request 0, product 1 (query, key and value), block 0, head 0, position 0 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Attn, block: 0, head: 0, position: 0 } | cycles=511060477 gas=1735471933 wall_s=8.0
CASE 11 pass prompt-first-token-old-hints | change: prompt token 0 changed from 464 to 465; the hints as they were | expected: check: request 0, product 1 (query, key and value), block 0, head 0, position 0 | native: check: request 0, product 1 (query, key and value), block 0, head 0, position 0 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Attn, block: 0, head: 0, position: 0 } | cycles=511060475 gas=1735471932 wall_s=8.0
CASE 12 pass hint-product-1 | change: hint 119944 (product 1 (query, key and value), block 1, head 0, position 1, entry 1000) plus 1 | expected: check: request 0, product 1 (query, key and value), block 1, head 0, position 1 | native: check: request 0, product 1 (query, key and value), block 1, head 0, position 1 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Attn, block: 1, head: 0, position: 1 } | cycles=648751613 gas=1871792642 wall_s=10.0
CASE 13 pass hint-product-2 | change: hint 392047 (product 2 (scores), block 3, head 7, position 3, entry 1) minus 1 | expected: check: request 0, product 2 (scores), block 3, head 7, position 3 | native: check: request 0, product 2 (scores), block 3, head 7, position 3 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Scores, block: 3, head: 7, position: 3 } | cycles=926845654 gas=2146946982 wall_s=12.3
CASE 14 pass hint-product-3 | change: hint 620456 (product 3 (mix), block 5, head 2, position 6, entry 32) plus 1 | expected: check: request 0, product 3 (mix), block 5, head 2, position 6 | native: check: request 0, product 3 (mix), block 5, head 2, position 6 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Mix, block: 5, head: 2, position: 6 } | cycles=1201346774 gas=2418945724 wall_s=14.0
CASE 15 pass hint-product-4 | change: hint 870844 (product 4 (projection), block 7, head 0, position 8, entry 700) minus 1 | expected: check: request 0, product 4 (projection), block 7, head 0, position 8 | native: check: request 0, product 4 (projection), block 7, head 0, position 8 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Proj, block: 7, head: 0, position: 8 } | cycles=1489342578 gas=2704378473 wall_s=18.2
CASE 16 pass hint-product-5 | change: hint 1145663 (product 5 (first MLP matrix), block 9, head 0, position 11, entry 3071) plus 1 | expected: check: request 0, product 5 (first MLP matrix), block 9, head 0, position 11 | native: check: request 0, product 5 (first MLP matrix), block 9, head 0, position 11 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Fc, block: 9, head: 0, position: 11 } | cycles=1809102732 gas=3022171455 wall_s=18.8
CASE 17 pass hint-product-6 | change: hint 1398149 (product 6 (second MLP matrix), block 11, head 0, position 13, entry 5) minus 1 | expected: check: request 0, product 6 (second MLP matrix), block 11, head 0, position 13 | native: check: request 0, product 6 (second MLP matrix), block 11, head 0, position 13 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: MlpProj, block: 11, head: 0, position: 13 } | cycles=2129682178 gas=3339232269 wall_s=20.2
CASE 18 pass prompt-last-token-old-hints | change: prompt token 15 (the last) changed from 257 to 258; the hints as they were | expected: check: request 0, product 1 (query, key and value), block 0, head 0, position 15 | native: check: request 0, product 1 (query, key and value), block 0, head 0, position 15 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Attn, block: 0, head: 0, position: 15 } | cycles=2130986645 gas=3340664641 wall_s=20.2
CASE 19 pass reply-first-token-old-hints | change: reply token 0 (the first; it is the input of position 16) changed from 1588 to 1589; the hints as they were | expected: check: request 0, product 1 (query, key and value), block 0, head 0, position 16 | native: check: request 0, product 1 (query, key and value), block 0, head 0, position 16 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Attn, block: 0, head: 0, position: 16 } | cycles=2131041987 gas=3340714654 wall_s=20.2
CASE 20 pass reply-middle-token-old-hints | change: reply token 8 (the middle; it is the input of position 24) changed from 40 to 41; the hints as they were | expected: check: request 0, product 1 (query, key and value), block 0, head 0, position 24 | native: check: request 0, product 1 (query, key and value), block 0, head 0, position 24 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Attn, block: 0, head: 0, position: 24 } | cycles=2131484909 gas=3341114870 wall_s=20.2
CASE 21 pass hint-product-7 | change: hint 3355568 (product 7 (output head), block 12, head 0, position 23, entry 25128) with its top bit flipped | expected: check: request 0, product 7 (output head), block 12, head 0, position 23 | native: check: request 0, product 7 (output head), block 12, head 0, position 23 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Head, block: 12, head: 0, position: 23 } | cycles=2968032213 gas=4180573412 wall_s=26.2
CASE 22 pass reply-last-token-old-hints | change: reply token 15 (the last; it is the input of position 31) changed from 553 to 554; the hints as they were | expected: check: request 0, product 1 (query, key and value), block 0, head 0, position 31 | native: check: request 0, product 1 (query, key and value), block 0, head 0, position 31 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Attn, block: 0, head: 0, position: 31 } | cycles=2985036797 gas=4198362797 wall_s=26.1
CASE 23 pass hint-last-value | change: the last hinted value (hint 3829263: product 6 (second MLP matrix), block 11, head 0, position 31, entry 767) minus 1 | expected: check: request 0, product 6 (second MLP matrix), block 11, head 0, position 31 | native: check: request 0, product 6 (second MLP matrix), block 11, head 0, position 31 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: MlpProj, block: 11, head: 0, position: 31 } | cycles=2993395548 gas=4210769732 wall_s=26.1
CASE 24 pass prompt-token-hints-made-again | change: prompt token 15 changed from 257 to 258; the hints made again by the witness for the changed prompt and the old reply. The greedy reply to the changed prompt has token 13 where the old reply has 1588, at reply token 0 | expected: top-token rule: reply token 0 is not the top token of the logits before it | native: top-token rule: reply token 0 is not the top token of the logits before it | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:280:9: a reply token is not the top token of the logits before it | cycles=2994008831 gas=4211181047 wall_s=26.2
CASE 25 pass reply-first-token-hints-made-again | change: reply token 0 (the first) changed from 1588 to 1589; the hints made again by the witness for the changed reply | expected: top-token rule: reply token 0 is not the top token of the logits before it | native: top-token rule: reply token 0 is not the top token of the logits before it | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:280:9: a reply token is not the top token of the logits before it | cycles=2994008795 gas=4211181527 wall_s=26.2
CASE 26 pass reply-middle-token-hints-made-again | change: reply token 8 (the middle) changed from 40 to 41; the hints made again by the witness for the changed reply | expected: top-token rule: reply token 8 is not the top token of the logits before it | native: top-token rule: reply token 8 is not the top token of the logits before it | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:280:9: a reply token is not the top token of the logits before it | cycles=2998833460 gas=4214370194 wall_s=26.6
CASE 27 pass reply-last-token-hints-made-again | change: reply token 15 (the last) changed from 553 to 554; the hints made again by the witness for the changed reply | expected: top-token rule: reply token 15 is not the top token of the logits before it | native: top-token rule: reply token 15 is not the top token of the logits before it | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:280:9: a reply token is not the top token of the logits before it | cycles=3003054956 gas=4217159035 wall_s=26.2
CASE 28 pass another-model-with-its-own-commitment | change: the byte at offset 128057103 of the weights file has its lowest bit flipped, the commitment of the claim is the SHA-256 of the changed file, and the hints are made again: a request about another model, whose greedy reply to this prompt is the same reply. Not a rejection: this shows what the guest cannot refuse | expected: accepted | native: accepted | guest: exit code 0, 226 bytes of public values, no panic | cycles=3008618984 gas=4223989121 wall_s=26.2
CASE 29 pass control | change: nothing changed: the honest request under the same harness | expected: accepted | native: accepted | guest: exit code 0, 226 bytes of public values, no panic | cycles=3008618984 gas=4223989121 wall_s=26.2
TAMPER cases=29 passed=29 failed=0 guest_wall_s=472.3
      505.08 real       917.03 user        31.04 sys
          6961896048  peak memory footprint
$ /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 tamper --weights out/gemma3-int.bin --request tests/requests/gemma3-16x16.txt 2>&1 | grep -E '^(CASE|TAMPER|request|hints)| real |footprint'
request prompt 16 reply 16 commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df
hints values 8803456 bytes 35213824 sha256 20618a4d5f8ce6aacdebe4d52f8b5d2fe2072e4ff8b145ff1cee3d68fe16e93a
CASE 01 pass weight-first-byte | change: the first byte of the weights file (offset 0 of 273120524) has its lowest bit flipped; claim and hints as they were | expected: commitment: the SHA-256 of the weights file is not the commitment of the claim | native: commitment: the SHA-256 of the weights file is not the commitment of the claim | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:367:5: the SHA-256 of the weights file is not the model commitment | cycles=930324262 gas=3464599921 wall_s=13.4
CASE 02 pass weight-middle-byte | change: the byte in the middle of the weights file (offset 136560262 of 273120524) has its lowest bit flipped; claim and hints as they were | expected: commitment: the SHA-256 of the weights file is not the commitment of the claim | native: commitment: the SHA-256 of the weights file is not the commitment of the claim | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:367:5: the SHA-256 of the weights file is not the model commitment | cycles=930324262 gas=3464599921 wall_s=13.3
CASE 03 pass weight-last-byte | change: the last byte of the weights file (offset 273120523 of 273120524) has its lowest bit flipped; claim and hints as they were | expected: commitment: the SHA-256 of the weights file is not the commitment of the claim | native: commitment: the SHA-256 of the weights file is not the commitment of the claim | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:367:5: the SHA-256 of the weights file is not the model commitment | cycles=930324262 gas=3464599921 wall_s=13.3
CASE 04 pass hints-one-byte-short | change: the last byte of the hints left out: 35213823 bytes | expected: hints: not a whole number of 32-bit values | native: hints: not a whole number of 32-bit values | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:335:5: the hints are not a whole number of aligned 32-bit values | cycles=953148262 gas=3498386568 wall_s=13.6
CASE 05 pass hints-one-value-short | change: the last hinted value left out: 8803455 values | expected: length of the hints: 8803455 values where the request implies 8803456 | native: length of the hints: 8803455 values where the request implies 8803456 | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:419:14: the hints do not have the length the request implies: Length { expected: Some(8803456), found: 8803455 } | cycles=1011848283 gas=3615478305 wall_s=15.8
CASE 06 pass hints-one-value-long | change: one value more, a zero, after the last: 8803457 values | expected: length of the hints: 8803457 values where the request implies 8803456 | native: length of the hints: 8803457 values where the request implies 8803456 | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:419:14: the hints do not have the length the request implies: Length { expected: Some(8803456), found: 8803457 } | cycles=1011848253 gas=3615478303 wall_s=15.9
CASE 07 pass hint-first-value | change: the first hinted value (hint 0: product 1 (query, key and value), block 0, head 0, position 0, entry 0) plus 1 | expected: check: request 0, product 1 (query, key and value), block 0, head 0, position 0 | native: check: request 0, product 1 (query, key and value), block 0, head 0, position 0 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Attn, block: 0, head: 0, position: 0 } | cycles=1030381944 gas=3634172303 wall_s=16.1
CASE 08 pass hint-absorbed | change: hint 11521 (product 1 (query, key and value), block 0, head 0, position 7, entry 769) plus 1, a change that the requantisation rounds away: the operands of every product, the residual stream and every logit stay as they were, so nothing but the check can notice it | expected: check: request 0, product 1 (query, key and value), block 0, head 0, position 7 | native: check: request 0, product 1 (query, key and value), block 0, head 0, position 7 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Attn, block: 0, head: 0, position: 7 } | cycles=1030656597 gas=3634420471 wall_s=16.2
CASE 09 pass hints-neighbours-exchanged | change: hints 768 and 769 exchanged, two neighbours among the results of one position (product 1 (query, key and value), block 0, head 0, position 0, entry 768) | expected: check: request 0, product 1 (query, key and value), block 0, head 0, position 0 | native: check: request 0, product 1 (query, key and value), block 0, head 0, position 0 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Attn, block: 0, head: 0, position: 0 } | cycles=1030381944 gas=3634172303 wall_s=16.2
CASE 10 pass hints-far-apart-exchanged | change: hints 2 and 8803453 exchanged (product 1 (query, key and value), block 0, head 0, position 0, entry 2; and product 6 (second MLP matrix), block 17, head 0, position 31, entry 637): the first of the two is the first check to fail | expected: check: request 0, product 1 (query, key and value), block 0, head 0, position 0 | native: check: request 0, product 1 (query, key and value), block 0, head 0, position 0 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Attn, block: 0, head: 0, position: 0 } | cycles=1030381944 gas=3634172303 wall_s=16.1
CASE 11 pass prompt-first-token-old-hints | change: prompt token 0 changed from 2 to 3; the hints as they were | expected: check: request 0, product 1 (query, key and value), block 0, head 0, position 0 | native: check: request 0, product 1 (query, key and value), block 0, head 0, position 0 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Attn, block: 0, head: 0, position: 0 } | cycles=1030381944 gas=3634172303 wall_s=16.1
CASE 12 pass hint-product-1 | change: hint 122056 (product 1 (query, key and value), block 1, head 0, position 1, entry 1000) plus 1 | expected: check: request 0, product 1 (query, key and value), block 1, head 0, position 1 | native: check: request 0, product 1 (query, key and value), block 1, head 0, position 1 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Attn, block: 1, head: 0, position: 1 } | cycles=1141791734 gas=3745911514 wall_s=16.3
CASE 13 pass hint-product-2 | change: hint 509047 (product 2 (scores), block 4, head 2, position 3, entry 1) minus 1 | expected: check: request 0, product 2 (scores), block 4, head 2, position 3 | native: check: request 0, product 2 (scores), block 4, head 2, position 3 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Scores, block: 4, head: 2, position: 3 } | cycles=1479087718 gas=4080954962 wall_s=20.7
CASE 14 pass hint-product-3 | change: hint 861464 (product 3 (mix), block 7, head 0, position 6, entry 128) plus 1 | expected: check: request 0, product 3 (mix), block 7, head 0, position 6 | native: check: request 0, product 3 (mix), block 7, head 0, position 6 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Mix, block: 7, head: 0, position: 6 } | cycles=1812335802 gas=4413246308 wall_s=24.8
CASE 15 pass hint-product-4 | change: hint 1239260 (product 4 (projection), block 10, head 0, position 8, entry 60) minus 1 | expected: check: request 0, product 4 (projection), block 10, head 0, position 8 | native: check: request 0, product 4 (projection), block 10, head 0, position 8 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Proj, block: 10, head: 0, position: 8 } | cycles=2160574873 gas=4759160420 wall_s=24.9
CASE 16 pass hint-product-5 | change: hint 1651391 (product 5 (first MLP matrix), block 13, head 0, position 11, entry 4095) plus 1 | expected: check: request 0, product 5 (first MLP matrix), block 13, head 0, position 11 | native: check: request 0, product 5 (first MLP matrix), block 13, head 0, position 11 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Fc, block: 13, head: 0, position: 11 } | cycles=2544536674 gas=5141799041 wall_s=28.0
CASE 17 pass hint-product-6 | change: hint 2030565 (product 6 (second MLP matrix), block 16, head 0, position 13, entry 5) minus 1 | expected: check: request 0, product 6 (second MLP matrix), block 16, head 0, position 13 | native: check: request 0, product 6 (second MLP matrix), block 16, head 0, position 13 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: MlpProj, block: 16, head: 0, position: 13 } | cycles=2904703147 gas=5499533411 wall_s=29.6
CASE 18 pass prompt-last-token-old-hints | change: prompt token 15 (the last) changed from 607 to 608; the hints as they were | expected: check: request 0, product 1 (query, key and value), block 0, head 0, position 15 | native: check: request 0, product 1 (query, key and value), block 0, head 0, position 15 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Attn, block: 0, head: 0, position: 15 } | cycles=3017317274 gas=5611448389 wall_s=30.6
CASE 19 pass reply-first-token-old-hints | change: reply token 0 (the first; it is the input of position 16) changed from 496 to 497; the hints as they were | expected: check: request 0, product 1 (query, key and value), block 0, head 0, position 16 | native: check: request 0, product 1 (query, key and value), block 0, head 0, position 16 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Attn, block: 0, head: 0, position: 16 } | cycles=3017356506 gas=5611483836 wall_s=31.4
CASE 20 pass reply-middle-token-old-hints | change: reply token 8 (the middle; it is the input of position 24) changed from 236777 to 236778; the hints as they were | expected: check: request 0, product 1 (query, key and value), block 0, head 0, position 24 | native: check: request 0, product 1 (query, key and value), block 0, head 0, position 24 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Attn, block: 0, head: 0, position: 24 } | cycles=3017670400 gas=5611767448 wall_s=31.4
CASE 21 pass hint-product-7 | change: hint 6692224 (product 7 (output head), block 18, head 0, position 23, entry 131072) with its top bit flipped | expected: check: request 0, product 7 (output head), block 18, head 0, position 23 | native: check: request 0, product 7 (output head), block 18, head 0, position 23 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Head, block: 18, head: 0, position: 23 } | cycles=6314179586 gas=8958815840 wall_s=49.8
CASE 22 pass reply-last-token-old-hints | change: reply token 15 (the last; it is the input of position 31) changed from 2130 to 2131; the hints as they were | expected: check: request 0, product 1 (query, key and value), block 0, head 0, position 31 | native: check: request 0, product 1 (query, key and value), block 0, head 0, position 31 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Attn, block: 0, head: 0, position: 31 } | cycles=6401900873 gas=9047872709 wall_s=50.0
CASE 23 pass hint-last-value | change: the last hinted value (hint 8803455: product 6 (second MLP matrix), block 17, head 0, position 31, entry 639) minus 1 | expected: check: request 0, product 6 (second MLP matrix), block 17, head 0, position 31 | native: check: request 0, product 6 (second MLP matrix), block 17, head 0, position 31 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: MlpProj, block: 17, head: 0, position: 31 } | cycles=6414723736 gas=9065802179 wall_s=49.9
CASE 24 pass prompt-token-hints-made-again | change: prompt token 15 changed from 607 to 608; the hints made again by the witness for the changed prompt and the old reply. The greedy reply to the changed prompt has token 2560 where the old reply has 496, at reply token 0 | expected: top-token rule: reply token 0 is not the top token of the logits before it | native: top-token rule: reply token 0 is not the top token of the logits before it | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:287:9: a reply token is not the top token of the logits before it | cycles=6417904028 gas=9067914735 wall_s=50.0
CASE 25 pass reply-first-token-hints-made-again | change: reply token 0 (the first) changed from 496 to 497; the hints made again by the witness for the changed reply | expected: top-token rule: reply token 0 is not the top token of the logits before it | native: top-token rule: reply token 0 is not the top token of the logits before it | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:287:9: a reply token is not the top token of the logits before it | cycles=6417904285 gas=9067914110 wall_s=49.9
CASE 26 pass reply-middle-token-hints-made-again | change: reply token 8 (the middle) changed from 236777 to 236778; the hints made again by the witness for the changed reply | expected: top-token rule: reply token 8 is not the top token of the logits before it | native: top-token rule: reply token 8 is not the top token of the logits before it | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:287:9: a reply token is not the top token of the logits before it | cycles=6443070271 gas=9084537834 wall_s=50.2
CASE 27 pass reply-last-token-hints-made-again | change: reply token 15 (the last) changed from 2130 to 2131; the hints made again by the witness for the changed reply | expected: top-token rule: reply token 15 is not the top token of the logits before it | native: top-token rule: reply token 15 is not the top token of the logits before it | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:287:9: a reply token is not the top token of the logits before it | cycles=6465089920 gas=9099082385 wall_s=50.6
CASE 28 pass another-model-with-its-own-commitment | change: the byte at offset 273120523 of the weights file has its lowest bit flipped, the commitment of the claim is the SHA-256 of the changed file, and the hints are made again: a request about another model, whose greedy reply to this prompt is the same reply. Not a rejection: this shows what the guest cannot refuse | expected: accepted | native: accepted | guest: exit code 0, 228 bytes of public values, no panic | cycles=6493188096 gas=9133693194 wall_s=50.7
CASE 29 pass control | change: nothing changed: the honest request under the same harness | expected: accepted | native: accepted | guest: exit code 0, 228 bytes of public values, no panic | cycles=6493188096 gas=9133693194 wall_s=50.4
TAMPER cases=29 passed=29 failed=0 guest_wall_s=855.2
      927.99 real      1867.24 user        64.78 sys
         10022937216  peak memory footprint

## A batch of eight requests of 16 + 16 tokens: the 8 cases of a batch, each model
$ /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 tamper --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --request tests/requests/gpt2-16x16-p02.txt --request tests/requests/gpt2-16x16-p03.txt --request tests/requests/gpt2-16x16-p04.txt --request tests/requests/gpt2-16x16-p05.txt --request tests/requests/gpt2-16x16-p06.txt --request tests/requests/gpt2-16x16-p07.txt --request tests/requests/gpt2-16x16-p08.txt 2>&1 | grep -E '^(CASE|TAMPER|batch|hints)| real |footprint'
batch requests 8 prompt 128 reply 128 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
hints values 30634112 bytes 122536448 sha256 e1c948d02a127a14aef50b0c20b493208d07b6a77186d99b187bada2ec6433fb
CASE 01 pass batch-count-one-more | change: the number of requests in the bytes of the claim set to 9, one more than there are; the requests and the hints as they were | expected: claim: the first input is not a claim: Short | native: claim: the first input is not a claim: Short | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:349:45: the first input is not a claim: Short | cycles=19144 gas=25103 wall_s=0.0
CASE 02 pass batch-count-one-fewer | change: the number of requests in the bytes of the claim set to 7, one fewer than there are; the requests and the hints as they were | expected: claim: the first input is not a claim: Trailing | native: claim: the first input is not a claim: Trailing | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:349:45: the first input is not a claim: Trailing | cycles=17483 gas=23250 wall_s=0.0
CASE 03 pass batch-request-repeated | change: request 0 a second time, after request 7: 9 requests; the hints as they were | expected: length of the hints: 30634112 values where the request implies 34463376 | native: length of the hints: 30634112 values where the request implies 34463376 | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:415:14: the hints do not have the length the request implies: Length { expected: Some(34463376), found: 30634112 } | cycles=656818327 gas=2058966926 wall_s=13.0
CASE 04 pass batch-request-dropped | change: request 7, the last, left out: 7 requests; the hints as they were | expected: length of the hints: 30634112 values where the request implies 26804848 | native: length of the hints: 30634112 values where the request implies 26804848 | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:415:14: the hints do not have the length the request implies: Length { expected: Some(26804848), found: 30634112 } | cycles=656811471 gas=2058957416 wall_s=13.0
CASE 05 pass batch-requests-swapped | change: requests 0 and 1 exchanged in the claim; the hints as they were | expected: check: request 0, product 1 (query, key and value), block 0, head 0, position 0 | native: check: request 0, product 1 (query, key and value), block 0, head 0, position 0 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Attn, block: 0, head: 0, position: 0 } | cycles=689783979 gas=2092245092 wall_s=13.5
CASE 06 pass batch-first-request-reply-token | change: reply token 8 of request 0 (the input of its position 24) changed from 40 to 41; the hints as they were | expected: check: request 0, product 1 (query, key and value), block 0, head 0, position 24 | native: check: request 0, product 1 (query, key and value), block 0, head 0, position 24 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Attn, block: 0, head: 0, position: 24 } | cycles=2310212423 gas=3700624044 wall_s=25.8
CASE 07 pass batch-last-request-prompt-token | change: prompt token 0 of request 7, the last, changed from 20266 to 20267; the hints as they were | expected: check: request 7, product 1 (query, key and value), block 0, head 0, position 0 | native: check: request 7, product 1 (query, key and value), block 0, head 0, position 0 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 7, kind: Attn, block: 0, head: 0, position: 0 } | cycles=5003265787 gas=6302529088 wall_s=40.0
CASE 08 pass batch-control | change: nothing: the batch of 8 requests as it is | expected: accepted | native: accepted | guest: exit code 0, 1402 bytes of public values, no panic | cycles=5304891025 gas=6593252486 wall_s=40.6
TAMPER cases=8 passed=8 failed=0 guest_wall_s=146.1
      192.03 real       334.22 user         8.74 sys
          9394921752  peak memory footprint
$ /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 tamper --weights out/gemma3-int.bin --request tests/requests/gemma3-16x16.txt --request tests/requests/gemma3-16x16-p02.txt --request tests/requests/gemma3-16x16-p03.txt --request tests/requests/gemma3-16x16-p04.txt --request tests/requests/gemma3-16x16-p05.txt --request tests/requests/gemma3-16x16-p06.txt --request tests/requests/gemma3-16x16-p07.txt --request tests/requests/gemma3-16x16-p08.txt 2>&1 | grep -E '^(CASE|TAMPER|batch|hints)| real |footprint'
batch requests 8 prompt 128 reply 128 commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df
hints values 70427648 bytes 281710592 sha256 3d42c5aa8e113180de2f657c3e56acff8ef392581528222ca6a4074912fdd3d0
CASE 01 pass batch-count-one-more | change: the number of requests in the bytes of the claim set to 9, one more than there are; the requests and the hints as they were | expected: claim: the first input is not a claim: Short | native: claim: the first input is not a claim: Short | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:356:45: the first input is not a claim: Short | cycles=19297 gas=25194 wall_s=0.0
CASE 02 pass batch-count-one-fewer | change: the number of requests in the bytes of the claim set to 7, one fewer than there are; the requests and the hints as they were | expected: claim: the first input is not a claim: Trailing | native: claim: the first input is not a claim: Trailing | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:356:45: the first input is not a claim: Trailing | cycles=17635 gas=23342 wall_s=0.0
CASE 03 pass batch-request-repeated | change: request 0 a second time, after request 7: 9 requests; the hints as they were | expected: length of the hints: 70427648 values where the request implies 79231104 | native: length of the hints: 70427648 values where the request implies 79231104 | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:419:14: the hints do not have the length the request implies: Length { expected: Some(79231104), found: 70427648 } | cycles=1422704111 gas=4435081808 wall_s=26.8
CASE 04 pass batch-request-dropped | change: request 7, the last, left out: 7 requests; the hints as they were | expected: length of the hints: 70427648 values where the request implies 61624192 | native: length of the hints: 70427648 values where the request implies 61624192 | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:419:14: the hints do not have the length the request implies: Length { expected: Some(61624192), found: 70427648 } | cycles=1422697566 gas=4435072547 wall_s=26.7
CASE 05 pass batch-requests-swapped | change: requests 0 and 1 exchanged in the claim; the hints as they were | expected: check: request 0, product 1 (query, key and value), block 0, head 0, position 1 | native: check: request 0, product 1 (query, key and value), block 0, head 0, position 1 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Attn, block: 0, head: 0, position: 1 } | cycles=1441273359 gas=4453937647 wall_s=27.0
CASE 06 pass batch-first-request-reply-token | change: reply token 8 of request 0 (the input of its position 24) changed from 236777 to 236778; the hints as they were | expected: check: request 0, product 1 (query, key and value), block 0, head 0, position 24 | native: check: request 0, product 1 (query, key and value), block 0, head 0, position 24 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 0, kind: Attn, block: 0, head: 0, position: 24 } | cycles=3428534913 gas=6431621997 wall_s=41.0
CASE 07 pass batch-last-request-prompt-token | change: prompt token 0 of request 7, the last, changed from 2 to 3; the hints as they were | expected: check: request 7, product 1 (query, key and value), block 0, head 0, position 0 | native: check: request 7, product 1 (query, key and value), block 0, head 0, position 0 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:233:13: mode checked rejects: Check { request: 7, kind: Attn, block: 0, head: 0, position: 0 } | cycles=10609542657 gas=13687000121 wall_s=79.8
CASE 08 pass batch-control | change: nothing: the batch of 8 requests as it is | expected: accepted | native: accepted | guest: exit code 0, 1404 bytes of public values, no panic | cycles=11226390825 gas=14308624935 wall_s=85.0
TAMPER cases=8 passed=8 failed=0 guest_wall_s=286.4
      393.74 real       710.96 user        21.54 sys
         15101406896  peak memory footprint

## 4. scripts/m12-runs.sh: each model alone and in batches, in SP1's executor
    Finished `release` profile [optimized] target(s) in 0.04s
    Finished `release` profile [optimized] target(s) in 0.66s

## The guest programs of these runs: the size and SHA-256 of each file, which do not depend on the folder of the checkout
$ crates/sp1/target/release/intgpt2-sp1 program
PROGRAM bytes=206464 sha256=7a0edb4884947c4f130abf306d0d6824838587b7113274ca730d7afe5b2b08ae
$ crates/sp1/target/release/intgpt2-sp1 program --arch gemma3
PROGRAM bytes=223344 sha256=452ebb60747c0d6c26af8822b7df122c86e9073560834ae8d6f6898621e420db
$ git rev-parse HEAD
ef7ba9b77d55f38dac9998954a25e5ebf38e9a54
$ git status --short | head -20
 M ADDING-A-MODEL.md
 M BUILDING.md
 M CLAUDE.md
 M INTEGRATION.md
 M README.md
 M RESULTS.md
 M docs/02-designs.md
 M docs/05-open-questions.md
 M model/m12_stage2.py
 M model/public.py
 M plan/BUILD-PLAN.md
 M plan/BUILD-SESSION-PROMPT.md
 M plan/ROADMAP.md
 M research/log.md
 M scripts/m10-exit-test.sh
 M scripts/m4-exit-test.sh
 M scripts/m5-exit-test.sh
 M scripts/test-all.sh
 M specs/SPEC-0002-checked-matmul.md
?? scripts/m12-patch-check.sh

## Mode checked, gpt2-one-16x16: tests/requests/gpt2-16x16.txt
$ target/release/intgpt2 witness --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --out out/m12/hints-gpt2-one-16x16.bin 2>&1
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 16 reply 16 logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb values 804112
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
reply is the greedy reply: yes
intgpt2 witness: 32 positions, 14 threads, 0.52 s (weights file read before the clock started; writing out/m12/hints-gpt2-one-16x16.bin included)
$ crates/sp1/target/release/intgpt2-sp1 check --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --hints out/m12/hints-gpt2-one-16x16.bin
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
seed b5f4cd2473e60293bb4e342b1db2cb36e3f912c6fa3f0dea61a584a3c74b5bba
checked logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
CHECKED hints=3829264 challenges=147025 weight_pass=123532032 linear_rows=5534992 attention=1331712
ACCEPTED: every product of the request was taken from the hints and passed its check, every hint was used, and the reply is the greedy reply
PASS-ORDERS matrices=49 values=65280 differing=0 sha256=c2ede514717dec20a45491739dd60b8804bf047b22fae04469117630ad7a6e85
intgpt2-sp1 check: 32 positions, 1 thread, 1.09 s (weights file read before the clock started; reading out/m12/hints-gpt2-one-16x16.bin included)
        1.54 real         1.67 user         0.04 sys
           195428352  maximum resident set size
           185844528  peak memory footprint
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --mode checked --hints out/m12/hints-gpt2-one-16x16.bin
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
native check of the hints, as the guest makes it:
hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
seed b5f4cd2473e60293bb4e342b1db2cb36e3f912c6fa3f0dea61a584a3c74b5bba
checked logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
CHECKED hints=3829264 challenges=147025 weight_pass=123532032 linear_rows=5534992 attention=1331712
guest: exit code 0, 226 bytes of public values
guest standard error: hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
native: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
native: sha256 of the logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
native: attention weights 76032 zero 2581
check: public values are the claim as given: 194 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 16 tokens
check: digest of the logits equals native: 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466; the native logits have the sha256 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
check: the logits of the native run with hinted products are those of the native run: sha256 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
REGION argmax cycles=9649379 calls=1
REGION challenges-1-attn cycles=10758895 calls=12
REGION challenges-2-scores cycles=1841242 calls=144
REGION challenges-3-mix cycles=3634535 calls=144
REGION challenges-4-proj cycles=3589214 calls=12
REGION challenges-5-fc cycles=14344296 calls=12
REGION challenges-6-mlp-proj cycles=3589165 calls=12
REGION challenges-7-head cycles=19551488 calls=1
REGION commit cycles=1153 calls=1
REGION derive-seed cycles=6608 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=2515311546 calls=1
REGION hash-hints cycles=25528651 calls=1
REGION hash-weights cycles=436195642 calls=1
REGION load-weights cycles=16349390 calls=1
REGION logits-digest cycles=5360974 calls=1
REGION other-after-1-attn cycles=21311148 calls=36
REGION other-after-2-scores cycles=2586230 calls=432
REGION other-after-3-mix cycles=10259220 calls=432
REGION other-after-4-proj cycles=21163180 calls=36
REGION other-after-5-fc cycles=58055546 calls=36
REGION other-after-6-mlp-proj cycles=21203403 calls=36
REGION other-after-7-head cycles=10454235 calls=1
REGION other-embedding cycles=1859285 calls=3
REGION product-1-attn cycles=406407483 calls=36
REGION product-2-scores cycles=24215864 calls=432
REGION product-3-mix cycles=17201675 calls=432
REGION product-4-proj cycles=139363811 calls=36
REGION product-5-fc cycles=539606555 calls=36
REGION product-6-mlp-proj cycles=529311343 calls=36
REGION product-7-head cycles=712299028 calls=1
REGION take-1-attn cycles=1328904 calls=36
REGION take-2-scores cycles=133920 calls=432
REGION take-3-mix cycles=461376 calls=432
REGION take-4-proj cycles=444168 calls=36
REGION take-5-fc cycles=1771272 calls=36
REGION take-6-mlp-proj cycles=444168 calls=36
REGION take-7-head cycles=1206218 calls=1
REGION weight-pass-1-attn cycles=373056464 calls=12
REGION weight-pass-4-proj cycles=124684005 calls=12
REGION weight-pass-5-fc cycles=496919315 calls=12
REGION weight-pass-6-mlp-proj cycles=498706338 calls=12
REGION weight-pass-7-head cycles=676844923 calls=1
SYSCALL POSEIDON2 772232
SYSCALL SHA_COMPRESS 2074415
SYSCALL SHA_EXTEND 2074415
RESULT execute mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=3008618984 gas=4223989121 wall_s=26.294 checks_passed=5 requests=1
       27.49 real        52.87 user         1.21 sys
          7613169664  maximum resident set size
          7330715672  peak memory footprint

## Mode checked, gpt2-one-512x512: tests/requests/gpt2-512x512.txt
$ target/release/intgpt2 witness --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt --out out/m12/hints-gpt2-one-512x512.bin 2>&1
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 512 reply 512 logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43 values 25731584
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
reply is the greedy reply: yes
intgpt2 witness: 1024 positions, 14 threads, 3.21 s (weights file read before the clock started; writing out/m12/hints-gpt2-one-512x512.bin included)
$ crates/sp1/target/release/intgpt2-sp1 check --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt --hints out/m12/hints-gpt2-one-512x512.bin
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
hints digest 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
seed 6097c4ba6b74f1ab97b169a8821b1a6ebfa9bbfc37d816adf5ee5c72bddc7116
checked logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
CHECKED hints=195674624 challenges=289873 weight_pass=123532032 linear_rows=177119744 attention=188891136
ACCEPTED: every product of the request was taken from the hints and passed its check, every hint was used, and the reply is the greedy reply
PASS-ORDERS matrices=49 values=65280 differing=0 sha256=24f97232d8896a9a28025e80e5e40bccd4798f6ff94011b3d26961bcba95ae08
intgpt2-sp1 check: 1024 positions, 1 thread, 23.76 s (weights file read before the clock started; reading out/m12/hints-gpt2-one-512x512.bin included)
       24.22 real        29.20 user         0.40 sys
          1703198720  maximum resident set size
          1698743928  peak memory footprint
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt --mode checked --hints out/m12/hints-gpt2-one-512x512.bin
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
native check of the hints, as the guest makes it:
hints digest 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
seed 6097c4ba6b74f1ab97b169a8821b1a6ebfa9bbfc37d816adf5ee5c72bddc7116
checked logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
CHECKED hints=195674624 challenges=289873 weight_pass=123532032 linear_rows=177119744 attention=188891136
guest: exit code 0, 4194 bytes of public values
guest standard error: hints digest 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 512 tokens reply 512 tokens
committed: digest of the logits 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f
native: digest of the logits 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f
native: sha256 of the logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
native: attention weights 75571200 zero 38404921
check: public values are the claim as given: 4162 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 512 tokens
check: digest of the logits equals native: 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f; the native logits have the sha256 fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
check: the logits of the native run with hinted products are those of the native run: sha256 fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
REGION argmax cycles=308778841 calls=1
REGION challenges-1-attn cycles=10759119 calls=12
REGION challenges-2-scores cycles=57409561 calls=144
REGION challenges-3-mix cycles=3634235 calls=144
REGION challenges-4-proj cycles=3589224 calls=12
REGION challenges-5-fc cycles=14344215 calls=12
REGION challenges-6-mlp-proj cycles=3589170 calls=12
REGION challenges-7-head cycles=19551488 calls=1
REGION commit cycles=14669 calls=1
REGION derive-seed cycles=49165 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=16410154470 calls=1
REGION hash-hints cycles=1304497717 calls=1
REGION hash-weights cycles=436195642 calls=1
REGION load-weights cycles=16349390 calls=1
REGION logits-digest cycles=171544120 calls=1
REGION other-after-1-attn cycles=674423493 calls=36
REGION other-after-2-scores cycles=2302858030 calls=432
REGION other-after-3-mix cycles=327482539 calls=432
REGION other-after-4-proj cycles=671465257 calls=36
REGION other-after-5-fc cycles=1846461493 calls=36
REGION other-after-6-mlp-proj cycles=673441814 calls=36
REGION other-after-7-head cycles=334520386 calls=1
REGION other-embedding cycles=59110801 calls=3
REGION product-1-attn cycles=1106601340 calls=36
REGION product-2-scores cycles=2194612855 calls=432
REGION product-3-mix cycles=1746165899 calls=432
REGION product-4-proj cycles=483008601 calls=36
REGION product-5-fc cycles=1418074448 calls=36
REGION product-6-mlp-proj cycles=1366638766 calls=36
REGION product-7-head cycles=1205275208 calls=1
REGION take-1-attn cycles=42469128 calls=36
REGION take-2-scores cycles=113376672 calls=432
REGION take-3-mix cycles=14174784 calls=432
REGION take-4-proj cycles=14157576 calls=36
REGION take-5-fc cycles=56624904 calls=36
REGION take-6-mlp-proj cycles=14157576 calls=36
REGION take-7-head cycles=38597426 calls=1
REGION weight-pass-1-attn cycles=373056817 calls=12
REGION weight-pass-4-proj cycles=124684113 calls=12
REGION weight-pass-5-fc cycles=496919705 calls=12
REGION weight-pass-6-mlp-proj cycles=498706396 calls=12
REGION weight-pass-7-head cycles=676844967 calls=1
SYSCALL POSEIDON2 36901038
SYSCALL SHA_COMPRESS 2145963
SYSCALL SHA_EXTEND 2145963
RESULT execute mode=checked prompt=512 reply=512 weights_bytes=128057104 hints_bytes=782698496 cycles=18647821305 gas=21435735219 wall_s=135.421 checks_passed=5 requests=1
      164.82 real       358.54 user         8.69 sys
         13506789376  maximum resident set size
         15338712680  peak memory footprint

## Mode checked, gpt2-batch8-16x16: tests/requests/gpt2-16x16.txt tests/requests/gpt2-16x16-p02.txt tests/requests/gpt2-16x16-p03.txt tests/requests/gpt2-16x16-p04.txt tests/requests/gpt2-16x16-p05.txt tests/requests/gpt2-16x16-p06.txt tests/requests/gpt2-16x16-p07.txt tests/requests/gpt2-16x16-p08.txt
$ target/release/intgpt2 witness --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --request tests/requests/gpt2-16x16-p02.txt --request tests/requests/gpt2-16x16-p03.txt --request tests/requests/gpt2-16x16-p04.txt --request tests/requests/gpt2-16x16-p05.txt --request tests/requests/gpt2-16x16-p06.txt --request tests/requests/gpt2-16x16-p07.txt --request tests/requests/gpt2-16x16-p08.txt --out out/m12/hints-gpt2-batch8-16x16.bin 2>&1
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 16 reply 16 logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb values 804112
request prompt 16 reply 16 logits 79da9c35bd666a992aa0ddad316948bcf8c1b0dcaabf62cb7f7a3529755cec37 values 804112
request prompt 16 reply 16 logits b540951f553fa405b223c18eaeb40aba8642ae69f241b41ae68c81f9ca884750 values 804112
request prompt 16 reply 16 logits fc9d12815b4a855bb588ece389a22be0f001a1a41827da2fadab3006e055625a values 804112
request prompt 16 reply 16 logits d3c1cccda165d5f4ec51ff3428e86278b33b85a6f7a3d4cf43b10d6ecf685015 values 804112
request prompt 16 reply 16 logits 3b4ff3e8ee5d6982ae1704369b9d5ffbd15852e9609feae1a87d187a3ef363ae values 804112
request prompt 16 reply 16 logits 53c258b52b0c412b5ad76bf5cc04f20563a2b409200e03c2671f6a3152b37d49 values 804112
request prompt 16 reply 16 logits 71995242ac956da5ad7a7a0facdb3748f3618c775c2f24f8e4ec93eaaefc12a9 values 804112
hints values 30634112 bytes 122536448 sha256 e1c948d02a127a14aef50b0c20b493208d07b6a77186d99b187bada2ec6433fb
every reply of the 8 requests is the greedy reply: yes
intgpt2 witness: 256 positions, 14 threads, 2.59 s (weights file read before the clock started; writing out/m12/hints-gpt2-batch8-16x16.bin included)
$ crates/sp1/target/release/intgpt2-sp1 check --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --request tests/requests/gpt2-16x16-p02.txt --request tests/requests/gpt2-16x16-p03.txt --request tests/requests/gpt2-16x16-p04.txt --request tests/requests/gpt2-16x16-p05.txt --request tests/requests/gpt2-16x16-p06.txt --request tests/requests/gpt2-16x16-p07.txt --request tests/requests/gpt2-16x16-p08.txt --hints out/m12/hints-gpt2-batch8-16x16.bin
hints values 30634112 bytes 122536448 sha256 e1c948d02a127a14aef50b0c20b493208d07b6a77186d99b187bada2ec6433fb
hints digest ac4db832ee9e104d6f888277b14c8429d4f18f14331af07d1051a93fc0fc9465
seed c2e2e6f631daf377c710663da90875ba95a8acdd732ffa3b1c0ac85c73a3dd33
checked logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
checked logits 79da9c35bd666a992aa0ddad316948bcf8c1b0dcaabf62cb7f7a3529755cec37
checked logits b540951f553fa405b223c18eaeb40aba8642ae69f241b41ae68c81f9ca884750
checked logits fc9d12815b4a855bb588ece389a22be0f001a1a41827da2fadab3006e055625a
checked logits d3c1cccda165d5f4ec51ff3428e86278b33b85a6f7a3d4cf43b10d6ecf685015
checked logits 3b4ff3e8ee5d6982ae1704369b9d5ffbd15852e9609feae1a87d187a3ef363ae
checked logits 53c258b52b0c412b5ad76bf5cc04f20563a2b409200e03c2671f6a3152b37d49
checked logits 71995242ac956da5ad7a7a0facdb3748f3618c775c2f24f8e4ec93eaaefc12a9
CHECKED hints=30634112 challenges=147025 weight_pass=123532032 linear_rows=44279936 attention=10653696
ACCEPTED: every product of each of the 8 requests was taken from the hints and passed its check, every hint was used, and every reply is the greedy reply
PASS-ORDERS matrices=49 values=65280 differing=0 sha256=cd0dd2726bcabecce1094d57c0dcf0a66f396fe7b5f1d67ad168461a6bcca4e7
intgpt2-sp1 check: 256 positions, 1 thread, 4.17 s (weights file read before the clock started; reading out/m12/hints-gpt2-batch8-16x16.bin included)
        4.62 real         4.72 user         0.06 sys
           429621248  maximum resident set size
           377701048  peak memory footprint
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --request tests/requests/gpt2-16x16-p02.txt --request tests/requests/gpt2-16x16-p03.txt --request tests/requests/gpt2-16x16-p04.txt --request tests/requests/gpt2-16x16-p05.txt --request tests/requests/gpt2-16x16-p06.txt --request tests/requests/gpt2-16x16-p07.txt --request tests/requests/gpt2-16x16-p08.txt --mode checked --hints out/m12/hints-gpt2-batch8-16x16.bin
hints values 30634112 bytes 122536448 sha256 e1c948d02a127a14aef50b0c20b493208d07b6a77186d99b187bada2ec6433fb
native check of the hints, as the guest makes it:
hints digest ac4db832ee9e104d6f888277b14c8429d4f18f14331af07d1051a93fc0fc9465
seed c2e2e6f631daf377c710663da90875ba95a8acdd732ffa3b1c0ac85c73a3dd33
checked logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
checked logits 79da9c35bd666a992aa0ddad316948bcf8c1b0dcaabf62cb7f7a3529755cec37
checked logits b540951f553fa405b223c18eaeb40aba8642ae69f241b41ae68c81f9ca884750
checked logits fc9d12815b4a855bb588ece389a22be0f001a1a41827da2fadab3006e055625a
checked logits d3c1cccda165d5f4ec51ff3428e86278b33b85a6f7a3d4cf43b10d6ecf685015
checked logits 3b4ff3e8ee5d6982ae1704369b9d5ffbd15852e9609feae1a87d187a3ef363ae
checked logits 53c258b52b0c412b5ad76bf5cc04f20563a2b409200e03c2671f6a3152b37d49
checked logits 71995242ac956da5ad7a7a0facdb3748f3618c775c2f24f8e4ec93eaaefc12a9
CHECKED hints=30634112 challenges=147025 weight_pass=123532032 linear_rows=44279936 attention=10653696
guest: exit code 0, 1402 bytes of public values
guest standard error: hints digest ac4db832ee9e104d6f888277b14c8429d4f18f14331af07d1051a93fc0fc9465
committed: request 0 of 8: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: request 0 of 8: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
committed: request 1 of 8: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: request 1 of 8: digest of the logits 35154f54b4eb9b4327f94f0b04764d5b6f4bbe552ef8b33172b3007438406c23
committed: request 2 of 8: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: request 2 of 8: digest of the logits 132b2a725f773729fa6cd629c821c22e9be25226a670d8199e6cb020091f3a1a
committed: request 3 of 8: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: request 3 of 8: digest of the logits 07834a53a8bea4698719bb49cb0fb30e2d7dc75d9c40656643c5686dbfdce943
committed: request 4 of 8: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: request 4 of 8: digest of the logits 5b40b017df07077ebeca132017eee140e9d07736db106e68f564fb3295e76737
committed: request 5 of 8: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: request 5 of 8: digest of the logits 122dca0e0858f32254ce7f169d4668597001b101a45498287dc40d1bae363e4b
committed: request 6 of 8: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: request 6 of 8: digest of the logits e4c4e515846eb40ec98f5d25512d04517588562d452a1460ea98d7367e5f5447
committed: request 7 of 8: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: request 7 of 8: digest of the logits 1d77ca14d5061017dbc3ab36e54dd542ef3a914e0d679d57c579105484075164
native: request 0 of 8: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
native: request 0 of 8: sha256 of the logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
native: request 0 of 8: attention weights 76032 zero 2581
native: request 1 of 8: digest of the logits 35154f54b4eb9b4327f94f0b04764d5b6f4bbe552ef8b33172b3007438406c23
native: request 1 of 8: sha256 of the logits 79da9c35bd666a992aa0ddad316948bcf8c1b0dcaabf62cb7f7a3529755cec37
native: request 1 of 8: attention weights 76032 zero 3000
native: request 2 of 8: digest of the logits 132b2a725f773729fa6cd629c821c22e9be25226a670d8199e6cb020091f3a1a
native: request 2 of 8: sha256 of the logits b540951f553fa405b223c18eaeb40aba8642ae69f241b41ae68c81f9ca884750
native: request 2 of 8: attention weights 76032 zero 2506
native: request 3 of 8: digest of the logits 07834a53a8bea4698719bb49cb0fb30e2d7dc75d9c40656643c5686dbfdce943
native: request 3 of 8: sha256 of the logits fc9d12815b4a855bb588ece389a22be0f001a1a41827da2fadab3006e055625a
native: request 3 of 8: attention weights 76032 zero 2197
native: request 4 of 8: digest of the logits 5b40b017df07077ebeca132017eee140e9d07736db106e68f564fb3295e76737
native: request 4 of 8: sha256 of the logits d3c1cccda165d5f4ec51ff3428e86278b33b85a6f7a3d4cf43b10d6ecf685015
native: request 4 of 8: attention weights 76032 zero 2430
native: request 5 of 8: digest of the logits 122dca0e0858f32254ce7f169d4668597001b101a45498287dc40d1bae363e4b
native: request 5 of 8: sha256 of the logits 3b4ff3e8ee5d6982ae1704369b9d5ffbd15852e9609feae1a87d187a3ef363ae
native: request 5 of 8: attention weights 76032 zero 2847
native: request 6 of 8: digest of the logits e4c4e515846eb40ec98f5d25512d04517588562d452a1460ea98d7367e5f5447
native: request 6 of 8: sha256 of the logits 53c258b52b0c412b5ad76bf5cc04f20563a2b409200e03c2671f6a3152b37d49
native: request 6 of 8: attention weights 76032 zero 2449
native: request 7 of 8: digest of the logits 1d77ca14d5061017dbc3ab36e54dd542ef3a914e0d679d57c579105484075164
native: request 7 of 8: sha256 of the logits 71995242ac956da5ad7a7a0facdb3748f3618c775c2f24f8e4ec93eaaefc12a9
native: request 7 of 8: attention weights 76032 zero 2633
check: public values are the claim as given: 1146 bytes, then 8 digests of 32 bytes, one for each request
check: request 0 of 8: reply accepted by the guest is the native greedy reply: 16 tokens
check: request 0 of 8: digest of the logits equals native: 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466; the native logits have the sha256 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
check: request 1 of 8: reply accepted by the guest is the native greedy reply: 16 tokens
check: request 1 of 8: digest of the logits equals native: 35154f54b4eb9b4327f94f0b04764d5b6f4bbe552ef8b33172b3007438406c23; the native logits have the sha256 79da9c35bd666a992aa0ddad316948bcf8c1b0dcaabf62cb7f7a3529755cec37
check: request 2 of 8: reply accepted by the guest is the native greedy reply: 16 tokens
check: request 2 of 8: digest of the logits equals native: 132b2a725f773729fa6cd629c821c22e9be25226a670d8199e6cb020091f3a1a; the native logits have the sha256 b540951f553fa405b223c18eaeb40aba8642ae69f241b41ae68c81f9ca884750
check: request 3 of 8: reply accepted by the guest is the native greedy reply: 16 tokens
check: request 3 of 8: digest of the logits equals native: 07834a53a8bea4698719bb49cb0fb30e2d7dc75d9c40656643c5686dbfdce943; the native logits have the sha256 fc9d12815b4a855bb588ece389a22be0f001a1a41827da2fadab3006e055625a
check: request 4 of 8: reply accepted by the guest is the native greedy reply: 16 tokens
check: request 4 of 8: digest of the logits equals native: 5b40b017df07077ebeca132017eee140e9d07736db106e68f564fb3295e76737; the native logits have the sha256 d3c1cccda165d5f4ec51ff3428e86278b33b85a6f7a3d4cf43b10d6ecf685015
check: request 5 of 8: reply accepted by the guest is the native greedy reply: 16 tokens
check: request 5 of 8: digest of the logits equals native: 122dca0e0858f32254ce7f169d4668597001b101a45498287dc40d1bae363e4b; the native logits have the sha256 3b4ff3e8ee5d6982ae1704369b9d5ffbd15852e9609feae1a87d187a3ef363ae
check: request 6 of 8: reply accepted by the guest is the native greedy reply: 16 tokens
check: request 6 of 8: digest of the logits equals native: e4c4e515846eb40ec98f5d25512d04517588562d452a1460ea98d7367e5f5447; the native logits have the sha256 53c258b52b0c412b5ad76bf5cc04f20563a2b409200e03c2671f6a3152b37d49
check: request 7 of 8: reply accepted by the guest is the native greedy reply: 16 tokens
check: request 7 of 8: digest of the logits equals native: 1d77ca14d5061017dbc3ab36e54dd542ef3a914e0d679d57c579105484075164; the native logits have the sha256 71995242ac956da5ad7a7a0facdb3748f3618c775c2f24f8e4ec93eaaefc12a9
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: ac4db832ee9e104d6f888277b14c8429d4f18f14331af07d1051a93fc0fc9465
check: request 0 of 8: the logits of the native run with hinted products are those of the native run: sha256 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
check: request 1 of 8: the logits of the native run with hinted products are those of the native run: sha256 79da9c35bd666a992aa0ddad316948bcf8c1b0dcaabf62cb7f7a3529755cec37
check: request 2 of 8: the logits of the native run with hinted products are those of the native run: sha256 b540951f553fa405b223c18eaeb40aba8642ae69f241b41ae68c81f9ca884750
check: request 3 of 8: the logits of the native run with hinted products are those of the native run: sha256 fc9d12815b4a855bb588ece389a22be0f001a1a41827da2fadab3006e055625a
check: request 4 of 8: the logits of the native run with hinted products are those of the native run: sha256 d3c1cccda165d5f4ec51ff3428e86278b33b85a6f7a3d4cf43b10d6ecf685015
check: request 5 of 8: the logits of the native run with hinted products are those of the native run: sha256 3b4ff3e8ee5d6982ae1704369b9d5ffbd15852e9609feae1a87d187a3ef363ae
check: request 6 of 8: the logits of the native run with hinted products are those of the native run: sha256 53c258b52b0c412b5ad76bf5cc04f20563a2b409200e03c2671f6a3152b37d49
check: request 7 of 8: the logits of the native run with hinted products are those of the native run: sha256 71995242ac956da5ad7a7a0facdb3748f3618c775c2f24f8e4ec93eaaefc12a9
REGION argmax cycles=77194552 calls=8
REGION challenges-1-attn cycles=10758909 calls=12
REGION challenges-2-scores cycles=1841349 calls=144
REGION challenges-3-mix cycles=3634644 calls=144
REGION challenges-4-proj cycles=3589224 calls=12
REGION challenges-5-fc cycles=14344187 calls=12
REGION challenges-6-mlp-proj cycles=3589185 calls=12
REGION challenges-7-head cycles=19551488 calls=1
REGION commit cycles=7403 calls=1
REGION derive-seed cycles=21862 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=4526989166 calls=8
REGION hash-hints cycles=204227637 calls=1
REGION hash-weights cycles=436195642 calls=1
REGION load-weights cycles=16349390 calls=1
REGION logits-digest cycles=42887792 calls=8
REGION other-after-1-attn cycles=170025818 calls=288
REGION other-after-2-scores cycles=20681863 calls=3456
REGION other-after-3-mix cycles=82074112 calls=3456
REGION other-after-4-proj cycles=169325798 calls=288
REGION other-after-5-fc cycles=464442951 calls=288
REGION other-after-6-mlp-proj cycles=169638572 calls=288
REGION other-after-7-head cycles=83633887 calls=8
REGION other-embedding cycles=14873596 calls=24
REGION product-1-attn cycles=564550296 calls=288
REGION product-2-scores cycles=180104059 calls=3456
REGION product-3-mix cycles=110491574 calls=3456
REGION product-4-proj cycles=216996020 calls=288
REGION product-5-fc cycles=738004950 calls=288
REGION product-6-mlp-proj cycles=718420109 calls=288
REGION product-7-head cycles=823617241 calls=8
REGION take-1-attn cycles=10631232 calls=288
REGION take-2-scores cycles=1071360 calls=3456
REGION take-3-mix cycles=3691008 calls=3456
REGION take-4-proj cycles=3553344 calls=288
REGION take-5-fc cycles=14170176 calls=288
REGION take-6-mlp-proj cycles=3553344 calls=288
REGION take-7-head cycles=9649744 calls=8
REGION weight-pass-1-attn cycles=373056579 calls=12
REGION weight-pass-4-proj cycles=124684244 calls=12
REGION weight-pass-5-fc cycles=496919395 calls=12
REGION weight-pass-6-mlp-proj cycles=498706388 calls=12
REGION weight-pass-7-head cycles=676844999 calls=1
SYSCALL POSEIDON2 6177847
SYSCALL SHA_COMPRESS 2074449
SYSCALL SHA_EXTEND 2074449
RESULT execute mode=checked prompt=128 reply=128 weights_bytes=128057104 hints_bytes=122536448 cycles=5304891025 gas=6593252486 wall_s=40.654 checks_passed=26 requests=8
       46.37 real        98.53 user         1.95 sys
          9170141184  maximum resident set size
          8637291600  peak memory footprint

## Mode checked, gpt2-batch2-512x512: tests/requests/gpt2-512x512.txt tests/requests/gpt2-512x512-b.txt
$ target/release/intgpt2 witness --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt --request tests/requests/gpt2-512x512-b.txt --out out/m12/hints-gpt2-batch2-512x512.bin 2>&1
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 512 reply 512 logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43 values 25731584
request prompt 512 reply 512 logits 1bd69ca2efbf3ced7e588ea8220334fe63cc83037c6eaf3d3255f371afd06a58 values 25731584
hints values 391349248 bytes 1565396992 sha256 e4c075dcddebfef8a37949a4fd96dd6f574659984c0dc0601c963124298cfa37
every reply of the 2 requests is the greedy reply: yes
intgpt2 witness: 2048 positions, 14 threads, 6.21 s (weights file read before the clock started; writing out/m12/hints-gpt2-batch2-512x512.bin included)
$ crates/sp1/target/release/intgpt2-sp1 check --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt --request tests/requests/gpt2-512x512-b.txt --hints out/m12/hints-gpt2-batch2-512x512.bin
hints values 391349248 bytes 1565396992 sha256 e4c075dcddebfef8a37949a4fd96dd6f574659984c0dc0601c963124298cfa37
hints digest 4cc6613e496eb3068a9d4d3450830d20c1e2d001fee2d3674b1e9a7c680f7478
seed 77d1b0c44ebf3a86358f6b0faceba0e5879fb81e3e7378bea41d2e7f93b283dc
checked logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
checked logits 1bd69ca2efbf3ced7e588ea8220334fe63cc83037c6eaf3d3255f371afd06a58
CHECKED hints=391349248 challenges=289873 weight_pass=123532032 linear_rows=354239488 attention=377782272
ACCEPTED: every product of each of the 2 requests was taken from the hints and passed its check, every hint was used, and every reply is the greedy reply
PASS-ORDERS matrices=49 values=65280 differing=0 sha256=8824c8c9015230d132d4ceb67bbd5060fa16f33dccaeb0b7e113c91c90955180
intgpt2-sp1 check: 2048 positions, 1 thread, 45.96 s (weights file read before the clock started; reading out/m12/hints-gpt2-batch2-512x512.bin included)
       46.42 real        51.18 user         0.54 sys
          3268689920  maximum resident set size
          3265006304  peak memory footprint
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt --request tests/requests/gpt2-512x512-b.txt --mode checked --hints out/m12/hints-gpt2-batch2-512x512.bin
hints values 391349248 bytes 1565396992 sha256 e4c075dcddebfef8a37949a4fd96dd6f574659984c0dc0601c963124298cfa37
native check of the hints, as the guest makes it:
hints digest 4cc6613e496eb3068a9d4d3450830d20c1e2d001fee2d3674b1e9a7c680f7478
seed 77d1b0c44ebf3a86358f6b0faceba0e5879fb81e3e7378bea41d2e7f93b283dc
checked logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
checked logits 1bd69ca2efbf3ced7e588ea8220334fe63cc83037c6eaf3d3255f371afd06a58
CHECKED hints=391349248 challenges=289873 weight_pass=123532032 linear_rows=354239488 attention=377782272
guest: exit code 0, 8330 bytes of public values
guest standard error: hints digest 4cc6613e496eb3068a9d4d3450830d20c1e2d001fee2d3674b1e9a7c680f7478
committed: request 0 of 2: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 512 tokens reply 512 tokens
committed: request 0 of 2: digest of the logits 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f
committed: request 1 of 2: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 512 tokens reply 512 tokens
committed: request 1 of 2: digest of the logits 8d0c682240bb8d6b7b92512b26378b0769f8935bf9c5145e7006a42416246039
native: request 0 of 2: digest of the logits 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f
native: request 0 of 2: sha256 of the logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
native: request 0 of 2: attention weights 75571200 zero 38404921
native: request 1 of 2: digest of the logits 8d0c682240bb8d6b7b92512b26378b0769f8935bf9c5145e7006a42416246039
native: request 1 of 2: sha256 of the logits 1bd69ca2efbf3ced7e588ea8220334fe63cc83037c6eaf3d3255f371afd06a58
native: request 1 of 2: attention weights 75571200 zero 38132575
check: public values are the claim as given: 8266 bytes, then 2 digests of 32 bytes, one for each request
check: request 0 of 2: reply accepted by the guest is the native greedy reply: 512 tokens
check: request 0 of 2: digest of the logits equals native: 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f; the native logits have the sha256 fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
check: request 1 of 2: reply accepted by the guest is the native greedy reply: 512 tokens
check: request 1 of 2: digest of the logits equals native: 8d0c682240bb8d6b7b92512b26378b0769f8935bf9c5145e7006a42416246039; the native logits have the sha256 1bd69ca2efbf3ced7e588ea8220334fe63cc83037c6eaf3d3255f371afd06a58
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 4cc6613e496eb3068a9d4d3450830d20c1e2d001fee2d3674b1e9a7c680f7478
check: request 0 of 2: the logits of the native run with hinted products are those of the native run: sha256 fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
check: request 1 of 2: the logits of the native run with hinted products are those of the native run: sha256 1bd69ca2efbf3ced7e588ea8220334fe63cc83037c6eaf3d3255f371afd06a58
REGION argmax cycles=617556527 calls=2
REGION challenges-1-attn cycles=10759197 calls=12
REGION challenges-2-scores cycles=57409620 calls=144
REGION challenges-3-mix cycles=3634379 calls=144
REGION challenges-4-proj cycles=3589219 calls=12
REGION challenges-5-fc cycles=14344272 calls=12
REGION challenges-6-mlp-proj cycles=3589200 calls=12
REGION challenges-7-head cycles=19551460 calls=1
REGION commit cycles=29319 calls=1
REGION derive-seed cycles=89598 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=30535944560 calls=2
REGION hash-hints cycles=2608995211 calls=1
REGION hash-weights cycles=436195642 calls=1
REGION load-weights cycles=16349390 calls=1
REGION logits-digest cycles=343088240 calls=2
REGION other-after-1-attn cycles=1348787983 calls=72
REGION other-after-2-scores cycles=4606051067 calls=864
REGION other-after-3-mix cycles=654960508 calls=864
REGION other-after-4-proj cycles=1342932534 calls=72
REGION other-after-5-fc cycles=3692922594 calls=72
REGION other-after-6-mlp-proj cycles=1346889274 calls=72
REGION other-after-7-head cycles=669040524 calls=2
REGION other-embedding cycles=118221087 calls=6
REGION product-1-attn cycles=1829386670 calls=72
REGION product-2-scores cycles=4331711633 calls=864
REGION product-3-mix cycles=3487249694 calls=864
REGION product-4-proj cycles=837743500 calls=72
REGION product-5-fc cycles=2324884847 calls=72
REGION product-6-mlp-proj cycles=2230981653 calls=72
REGION product-7-head cycles=1714153912 calls=2
REGION take-1-attn cycles=84938256 calls=72
REGION take-2-scores cycles=226753344 calls=864
REGION take-3-mix cycles=28349568 calls=864
REGION take-4-proj cycles=28315152 calls=72
REGION take-5-fc cycles=113249808 calls=72
REGION take-6-mlp-proj cycles=28315152 calls=72
REGION take-7-head cycles=77194852 calls=2
REGION weight-pass-1-attn cycles=373056977 calls=12
REGION weight-pass-4-proj cycles=124684065 calls=12
REGION weight-pass-5-fc cycles=496919831 calls=12
REGION weight-pass-6-mlp-proj cycles=498706365 calls=12
REGION weight-pass-7-head cycles=676844972 calls=1
SYSCALL POSEIDON2 73802074
SYSCALL SHA_COMPRESS 2146092
SYSCALL SHA_EXTEND 2146092
RESULT execute mode=checked prompt=1024 reply=1024 weights_bytes=128057104 hints_bytes=1565396992 cycles=34558620423 gas=38746818382 wall_s=255.726 checks_passed=8 requests=2
      313.94 real       681.14 user        23.48 sys
         13552369664  maximum resident set size
         18586138520  peak memory footprint

## Mode checked, gemma3-one-16x16: tests/requests/gemma3-16x16.txt
$ target/release/intgpt2 witness --weights out/gemma3-int.bin --request tests/requests/gemma3-16x16.txt --out out/m12/hints-gemma3-one-16x16.bin 2>&1
commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df
semantics intgemma3-v1
config n_layer=18 n_head=4 n_kv_head=1 d_head=256 n_embd=640 n_ctx=1024 vocab=262144 d_mlp=2048 window=512
request prompt 16 reply 16 logits 0594e7b11437f1c6e00567c3a978a4105d22a29ba07044b415d42a598c516225 values 4194304
hints values 8803456 bytes 35213824 sha256 20618a4d5f8ce6aacdebe4d52f8b5d2fe2072e4ff8b145ff1cee3d68fe16e93a
reply is the greedy reply: yes
intgpt2 witness: 32 positions, 14 threads, 1.12 s (weights file read before the clock started; writing out/m12/hints-gemma3-one-16x16.bin included)
$ crates/sp1/target/release/intgpt2-sp1 check --weights out/gemma3-int.bin --request tests/requests/gemma3-16x16.txt --hints out/m12/hints-gemma3-one-16x16.bin
hints values 8803456 bytes 35213824 sha256 20618a4d5f8ce6aacdebe4d52f8b5d2fe2072e4ff8b145ff1cee3d68fe16e93a
hints digest 5947ed1f8cfb6014e8869f7459bc6d3820ab1a1b2709f57b5fb77b5b2070596d
seed 5774924931ed1967be176d6c3ea4a530f6b0a317fee8fbeb301cce1efb9f993c
checked logits 0594e7b11437f1c6e00567c3a978a4105d22a29ba07044b415d42a598c516225
CHECKED hints=8803456 challenges=407296 weight_pass=268042240 linear_rows=10692608 attention=2435328
ACCEPTED: every product of the request was taken from the hints and passed its check, every hint was used, and the reply is the greedy reply
PASS-ORDERS matrices=73 values=78976 differing=0 sha256=d4ec3923f2a19a9ce69908d093a6708ec81271e74fbdc2ec789b855931740007
intgpt2-sp1 check: 32 positions, 1 thread, 3.18 s (weights file read before the clock started; reading out/m12/hints-gemma3-one-16x16.bin included)
        4.13 real         4.36 user         0.08 sys
           414154752  maximum resident set size
           362742696  peak memory footprint
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gemma3-int.bin --request tests/requests/gemma3-16x16.txt --mode checked --hints out/m12/hints-gemma3-one-16x16.bin
hints values 8803456 bytes 35213824 sha256 20618a4d5f8ce6aacdebe4d52f8b5d2fe2072e4ff8b145ff1cee3d68fe16e93a
native check of the hints, as the guest makes it:
hints digest 5947ed1f8cfb6014e8869f7459bc6d3820ab1a1b2709f57b5fb77b5b2070596d
seed 5774924931ed1967be176d6c3ea4a530f6b0a317fee8fbeb301cce1efb9f993c
checked logits 0594e7b11437f1c6e00567c3a978a4105d22a29ba07044b415d42a598c516225
CHECKED hints=8803456 challenges=407296 weight_pass=268042240 linear_rows=10692608 attention=2435328
guest: exit code 0, 228 bytes of public values
guest standard error: hints digest 5947ed1f8cfb6014e8869f7459bc6d3820ab1a1b2709f57b5fb77b5b2070596d
committed: mode 1 commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 16 tokens reply 16 tokens
committed: digest of the logits e6257d1cb4949b422521616a653315468c33da5a66796e129cf3bc641ed00d1c
native: digest of the logits e6257d1cb4949b422521616a653315468c33da5a66796e129cf3bc641ed00d1c
native: sha256 of the logits 0594e7b11437f1c6e00567c3a978a4105d22a29ba07044b415d42a598c516225
native: attention weights 38016 zero 1197
check: public values are the claim as given: 196 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 16 tokens
check: digest of the logits equals native: e6257d1cb4949b422521616a653315468c33da5a66796e129cf3bc641ed00d1c; the native logits have the sha256 0594e7b11437f1c6e00567c3a978a4105d22a29ba07044b415d42a598c516225
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 5947ed1f8cfb6014e8869f7459bc6d3820ab1a1b2709f57b5fb77b5b2070596d
check: the logits of the native run with hinted products are those of the native run: sha256 0594e7b11437f1c6e00567c3a978a4105d22a29ba07044b415d42a598c516225
REGION argmax cycles=50331555 calls=1
REGION challenges-1-attn cycles=10761134 calls=18
REGION challenges-2-scores cycles=920232 calls=72
REGION challenges-3-mix cycles=7194536 calls=72
REGION challenges-4-proj cycles=4487471 calls=18
REGION challenges-5-fc cycles=28686167 calls=18
REGION challenges-6-mlp-proj cycles=4487443 calls=18
REGION challenges-7-head cycles=101974364 calls=1
REGION commit cycles=1151 calls=1
REGION derive-seed cycles=6355 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=5402908661 calls=1
REGION hash-hints cycles=58689943 calls=1
REGION hash-weights cycles=930317918 calls=1
REGION load-weights cycles=22823726 calls=1
REGION logits-digest cycles=27962255 calls=1
REGION other-after-1-attn cycles=49433246 calls=54
REGION other-after-2-scores cycles=1351265 calls=216
REGION other-after-3-mix cycles=16879968 calls=216
REGION other-after-4-proj cycles=37534200 calls=54
REGION other-after-5-fc cycles=67611409 calls=54
REGION other-after-6-mlp-proj cycles=41079041 calls=54
REGION other-after-7-head cycles=54526706 calls=1
REGION other-embedding cycles=1226887 calls=3
REGION product-1-attn cycles=345786503 calls=54
REGION product-2-scores cycles=42269576 calls=216
REGION product-3-mix cycles=30578419 calls=216
REGION product-4-proj cycles=230415198 calls=54
REGION product-5-fc cycles=909369812 calls=54
REGION product-6-mlp-proj cycles=449092218 calls=54
REGION product-7-head cycles=3125744568 calls=1
REGION take-1-attn cycles=1329804 calls=54
REGION take-2-scores cycles=69336 calls=216
REGION take-3-mix cycles=896832 calls=216
REGION take-4-proj cycles=555660 calls=54
REGION take-5-fc cycles=3541644 calls=54
REGION take-6-mlp-proj cycles=555660 calls=54
REGION take-7-head cycles=6291506 calls=1
REGION weight-pass-1-attn cycles=311090463 calls=18
REGION weight-pass-4-proj cycles=208075327 calls=18
REGION weight-pass-5-fc cycles=827994765 calls=18
REGION weight-pass-6-mlp-proj cycles=416135543 calls=18
REGION weight-pass-7-head cycles=2941795707 calls=1
SYSCALL POSEIDON2 2166296
SYSCALL SHA_COMPRESS 4471165
SYSCALL SHA_EXTEND 4471165
RESULT execute mode=checked prompt=16 reply=16 weights_bytes=273120524 hints_bytes=35213824 cycles=6493188096 gas=9133693194 wall_s=50.283 checks_passed=5 requests=1
       53.23 real       118.96 user         2.72 sys
         10058399744  maximum resident set size
          9955663672  peak memory footprint

## Mode checked, gemma3-one-512x512: tests/requests/gemma3-512x512.txt
$ target/release/intgpt2 witness --weights out/gemma3-int.bin --request tests/requests/gemma3-512x512.txt --out out/m12/hints-gemma3-one-512x512.bin 2>&1
commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df
semantics intgemma3-v1
config n_layer=18 n_head=4 n_kv_head=1 d_head=256 n_embd=640 n_ctx=1024 vocab=262144 d_mlp=2048 window=512
request prompt 512 reply 512 logits 775a6e1af9455a2e25c99ca6812ce77ed86c805431071a9353ebb55b541f3e97 values 134217728
hints values 318279680 bytes 1273118720 sha256 649d654a580510c8c03424f96a8d5e82cbc0372c49e6c70eaf4b3dd80039697b
reply is the greedy reply: yes
intgpt2 witness: 1024 positions, 14 threads, 6.22 s (weights file read before the clock started; writing out/m12/hints-gemma3-one-512x512.bin included)
$ crates/sp1/target/release/intgpt2-sp1 check --weights out/gemma3-int.bin --request tests/requests/gemma3-512x512.txt --hints out/m12/hints-gemma3-one-512x512.bin
hints values 318279680 bytes 1273118720 sha256 649d654a580510c8c03424f96a8d5e82cbc0372c49e6c70eaf4b3dd80039697b
hints digest 02c6d6610bfa6c6a3a70917d92010c0140c21831ccac0b486f2d0570ad351628
seed 25391df047d5b9eb20aa137c009130d87362daca47bdb2b5f60a6e1aa058dc8f
checked logits 775a6e1af9455a2e25c99ca6812ce77ed86c805431071a9353ebb55b541f3e97
CHECKED hints=318279680 challenges=478720 weight_pass=268042240 linear_rows=342163456 attention=151068672
ACCEPTED: every product of the request was taken from the hints and passed its check, every hint was used, and the reply is the greedy reply
PASS-ORDERS matrices=73 values=78976 differing=0 sha256=13f400efdaf2ca7ea45ef5adafc2c17dd36681b07f3c08e80ae7e97f6e3732a2
intgpt2-sp1 check: 1024 positions, 1 thread, 40.27 s (weights file read before the clock started; reading out/m12/hints-gemma3-one-512x512.bin included)
       41.23 real        50.64 user         0.49 sys
          2833416192  maximum resident set size
          2825718160  peak memory footprint
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gemma3-int.bin --request tests/requests/gemma3-512x512.txt --mode checked --hints out/m12/hints-gemma3-one-512x512.bin
hints values 318279680 bytes 1273118720 sha256 649d654a580510c8c03424f96a8d5e82cbc0372c49e6c70eaf4b3dd80039697b
native check of the hints, as the guest makes it:
hints digest 02c6d6610bfa6c6a3a70917d92010c0140c21831ccac0b486f2d0570ad351628
seed 25391df047d5b9eb20aa137c009130d87362daca47bdb2b5f60a6e1aa058dc8f
checked logits 775a6e1af9455a2e25c99ca6812ce77ed86c805431071a9353ebb55b541f3e97
CHECKED hints=318279680 challenges=478720 weight_pass=268042240 linear_rows=342163456 attention=151068672
guest: exit code 0, 4196 bytes of public values
guest standard error: hints digest 02c6d6610bfa6c6a3a70917d92010c0140c21831ccac0b486f2d0570ad351628
committed: mode 1 commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 512 tokens reply 512 tokens
committed: digest of the logits 3f0fde64b808ca4f77b41a73ed10786e9799db620eecab5652feb64f3cc97d1a
native: digest of the logits 3f0fde64b808ca4f77b41a73ed10786e9799db620eecab5652feb64f3cc97d1a
native: sha256 of the logits 775a6e1af9455a2e25c99ca6812ce77ed86c805431071a9353ebb55b541f3e97
native: attention weights 37785600 zero 17593766
check: public values are the claim as given: 4164 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 512 tokens
check: digest of the logits equals native: 3f0fde64b808ca4f77b41a73ed10786e9799db620eecab5652feb64f3cc97d1a; the native logits have the sha256 775a6e1af9455a2e25c99ca6812ce77ed86c805431071a9353ebb55b541f3e97
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 02c6d6610bfa6c6a3a70917d92010c0140c21831ccac0b486f2d0570ad351628
check: the logits of the native run with hinted products are those of the native run: sha256 775a6e1af9455a2e25c99ca6812ce77ed86c805431071a9353ebb55b541f3e97
REGION argmax cycles=1610613377 calls=1
REGION challenges-1-attn cycles=10761324 calls=18
REGION challenges-2-scores cycles=28705072 calls=72
REGION challenges-3-mix cycles=7194950 calls=72
REGION challenges-4-proj cycles=4487546 calls=18
REGION challenges-5-fc cycles=28686355 calls=18
REGION challenges-6-mlp-proj cycles=4487565 calls=18
REGION challenges-7-head cycles=101974364 calls=1
REGION commit cycles=14667 calls=1
REGION derive-seed cycles=45716 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=24386258823 calls=1
REGION hash-hints cycles=2121864769 calls=1
REGION hash-weights cycles=930317918 calls=1
REGION load-weights cycles=22823726 calls=1
REGION logits-digest cycles=894785081 calls=1
REGION other-after-1-attn cycles=1600211122 calls=54
REGION other-after-2-scores cycles=943297586 calls=216
REGION other-after-3-mix cycles=538767206 calls=216
REGION other-after-4-proj cycles=1185685804 calls=54
REGION other-after-5-fc cycles=2152336948 calls=54
REGION other-after-6-mlp-proj cycles=1301240470 calls=54
REGION other-after-7-head cycles=1744839225 calls=1
REGION other-embedding cycles=38911171 calls=3
REGION product-1-attn cycles=1087525186 calls=54
REGION product-2-scores cycles=2059695315 calls=216
REGION product-3-mix cycles=1409324086 calls=216
REGION product-4-proj cycles=783593838 calls=54
REGION product-5-fc cycles=2542479228 calls=54
REGION product-6-mlp-proj cycles=1331392980 calls=54
REGION product-7-head cycles=5666949013 calls=1
REGION take-1-attn cycles=42470028 calls=54
REGION take-2-scores cycles=56690712 calls=216
REGION take-3-mix cycles=28323648 calls=216
REGION take-4-proj cycles=17697420 calls=54
REGION take-5-fc cycles=113248908 calls=54
REGION take-6-mlp-proj cycles=17697420 calls=54
REGION take-7-head cycles=201326642 calls=1
REGION weight-pass-1-attn cycles=311090716 calls=18
REGION weight-pass-4-proj cycles=208075012 calls=18
REGION weight-pass-5-fc cycles=827994233 calls=18
REGION weight-pass-6-mlp-proj cycles=416135511 calls=18
REGION weight-pass-7-head cycles=2941795736 calls=1
SYSCALL POSEIDON2 75416238
SYSCALL SHA_COMPRESS 4507001
SYSCALL SHA_EXTEND 4507001
RESULT execute mode=checked prompt=512 reply=512 weights_bytes=273120524 hints_bytes=1273118720 cycles=29966891601 gas=38160813209 wall_s=229.631 checks_passed=5 requests=1
      298.18 real       626.02 user        19.70 sys
         15002238976  maximum resident set size
         19690109520  peak memory footprint

## Mode checked, gemma3-batch8-16x16: tests/requests/gemma3-16x16.txt tests/requests/gemma3-16x16-p02.txt tests/requests/gemma3-16x16-p03.txt tests/requests/gemma3-16x16-p04.txt tests/requests/gemma3-16x16-p05.txt tests/requests/gemma3-16x16-p06.txt tests/requests/gemma3-16x16-p07.txt tests/requests/gemma3-16x16-p08.txt
$ target/release/intgpt2 witness --weights out/gemma3-int.bin --request tests/requests/gemma3-16x16.txt --request tests/requests/gemma3-16x16-p02.txt --request tests/requests/gemma3-16x16-p03.txt --request tests/requests/gemma3-16x16-p04.txt --request tests/requests/gemma3-16x16-p05.txt --request tests/requests/gemma3-16x16-p06.txt --request tests/requests/gemma3-16x16-p07.txt --request tests/requests/gemma3-16x16-p08.txt --out out/m12/hints-gemma3-batch8-16x16.bin 2>&1
commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df
semantics intgemma3-v1
config n_layer=18 n_head=4 n_kv_head=1 d_head=256 n_embd=640 n_ctx=1024 vocab=262144 d_mlp=2048 window=512
request prompt 16 reply 16 logits 0594e7b11437f1c6e00567c3a978a4105d22a29ba07044b415d42a598c516225 values 4194304
request prompt 16 reply 16 logits d843ea8c18ac3c6726eb634ba87f9933d43865c4e232b683eab67ec8696519f6 values 4194304
request prompt 16 reply 16 logits 2fce77224d34d83447a48260d5a8795cf1ab48ff2b4a88422e6a7d9401cd16ca values 4194304
request prompt 16 reply 16 logits 0d26810ec8485ab39e74c01b87490b1a4741a74c8769651a798b4f68218fb764 values 4194304
request prompt 16 reply 16 logits f283025fdedcb8bd421a60e7128be0efcd80746c178a61d10e122f28def5c54d values 4194304
request prompt 16 reply 16 logits ea485bff2e0b18c94ccd82c6eb0559bdd7b4919292cee24493919fc8bdca4e77 values 4194304
request prompt 16 reply 16 logits 82f24dd9a8672f67ae234ac16beed816fb2de1e2050bd97f22837d4825ee9f69 values 4194304
request prompt 16 reply 16 logits 4e5bdf4b2655f72acf1338a167ac0a3b4f8f24c38a8d74a860e3c1975cd2d510 values 4194304
hints values 70427648 bytes 281710592 sha256 3d42c5aa8e113180de2f657c3e56acff8ef392581528222ca6a4074912fdd3d0
every reply of the 8 requests is the greedy reply: yes
intgpt2 witness: 256 positions, 14 threads, 5.74 s (weights file read before the clock started; writing out/m12/hints-gemma3-batch8-16x16.bin included)
$ crates/sp1/target/release/intgpt2-sp1 check --weights out/gemma3-int.bin --request tests/requests/gemma3-16x16.txt --request tests/requests/gemma3-16x16-p02.txt --request tests/requests/gemma3-16x16-p03.txt --request tests/requests/gemma3-16x16-p04.txt --request tests/requests/gemma3-16x16-p05.txt --request tests/requests/gemma3-16x16-p06.txt --request tests/requests/gemma3-16x16-p07.txt --request tests/requests/gemma3-16x16-p08.txt --hints out/m12/hints-gemma3-batch8-16x16.bin
hints values 70427648 bytes 281710592 sha256 3d42c5aa8e113180de2f657c3e56acff8ef392581528222ca6a4074912fdd3d0
hints digest 164fc86a8229eb01d1ac0f745cac8b3b1f3b717c6d17f51df830281da05c4d23
seed 6ec503a09d1111816f2aec99c14149c5031adc1c9c71a17ff232b14473aa1029
checked logits 0594e7b11437f1c6e00567c3a978a4105d22a29ba07044b415d42a598c516225
checked logits d843ea8c18ac3c6726eb634ba87f9933d43865c4e232b683eab67ec8696519f6
checked logits 2fce77224d34d83447a48260d5a8795cf1ab48ff2b4a88422e6a7d9401cd16ca
checked logits 0d26810ec8485ab39e74c01b87490b1a4741a74c8769651a798b4f68218fb764
checked logits f283025fdedcb8bd421a60e7128be0efcd80746c178a61d10e122f28def5c54d
checked logits ea485bff2e0b18c94ccd82c6eb0559bdd7b4919292cee24493919fc8bdca4e77
checked logits 82f24dd9a8672f67ae234ac16beed816fb2de1e2050bd97f22837d4825ee9f69
checked logits 4e5bdf4b2655f72acf1338a167ac0a3b4f8f24c38a8d74a860e3c1975cd2d510
CHECKED hints=70427648 challenges=407296 weight_pass=268042240 linear_rows=85540864 attention=19482624
ACCEPTED: every product of each of the 8 requests was taken from the hints and passed its check, every hint was used, and every reply is the greedy reply
PASS-ORDERS matrices=73 values=78976 differing=0 sha256=3976369880ce2fa8660d0bf1ea241c065adeae8abde78352ca8f2f0743eb5a8a
intgpt2-sp1 check: 256 positions, 1 thread, 10.32 s (weights file read before the clock started; reading out/m12/hints-gemma3-batch8-16x16.bin included)
       11.29 real        11.47 user         0.12 sys
           846823424  maximum resident set size
           841974816  peak memory footprint
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gemma3-int.bin --request tests/requests/gemma3-16x16.txt --request tests/requests/gemma3-16x16-p02.txt --request tests/requests/gemma3-16x16-p03.txt --request tests/requests/gemma3-16x16-p04.txt --request tests/requests/gemma3-16x16-p05.txt --request tests/requests/gemma3-16x16-p06.txt --request tests/requests/gemma3-16x16-p07.txt --request tests/requests/gemma3-16x16-p08.txt --mode checked --hints out/m12/hints-gemma3-batch8-16x16.bin
hints values 70427648 bytes 281710592 sha256 3d42c5aa8e113180de2f657c3e56acff8ef392581528222ca6a4074912fdd3d0
native check of the hints, as the guest makes it:
hints digest 164fc86a8229eb01d1ac0f745cac8b3b1f3b717c6d17f51df830281da05c4d23
seed 6ec503a09d1111816f2aec99c14149c5031adc1c9c71a17ff232b14473aa1029
checked logits 0594e7b11437f1c6e00567c3a978a4105d22a29ba07044b415d42a598c516225
checked logits d843ea8c18ac3c6726eb634ba87f9933d43865c4e232b683eab67ec8696519f6
checked logits 2fce77224d34d83447a48260d5a8795cf1ab48ff2b4a88422e6a7d9401cd16ca
checked logits 0d26810ec8485ab39e74c01b87490b1a4741a74c8769651a798b4f68218fb764
checked logits f283025fdedcb8bd421a60e7128be0efcd80746c178a61d10e122f28def5c54d
checked logits ea485bff2e0b18c94ccd82c6eb0559bdd7b4919292cee24493919fc8bdca4e77
checked logits 82f24dd9a8672f67ae234ac16beed816fb2de1e2050bd97f22837d4825ee9f69
checked logits 4e5bdf4b2655f72acf1338a167ac0a3b4f8f24c38a8d74a860e3c1975cd2d510
CHECKED hints=70427648 challenges=407296 weight_pass=268042240 linear_rows=85540864 attention=19482624
guest: exit code 0, 1404 bytes of public values
guest standard error: hints digest 164fc86a8229eb01d1ac0f745cac8b3b1f3b717c6d17f51df830281da05c4d23
committed: request 0 of 8: mode 1 commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 16 tokens reply 16 tokens
committed: request 0 of 8: digest of the logits e6257d1cb4949b422521616a653315468c33da5a66796e129cf3bc641ed00d1c
committed: request 1 of 8: mode 1 commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 16 tokens reply 16 tokens
committed: request 1 of 8: digest of the logits b4bf4c466578cf3f521eea5f2fcf7d3dbabe724daa92ce225057a263bca41f41
committed: request 2 of 8: mode 1 commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 16 tokens reply 16 tokens
committed: request 2 of 8: digest of the logits 70d02272c33bf50e436b164503ddd0152ddc2b026a388a15eb34a11806cb1353
committed: request 3 of 8: mode 1 commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 16 tokens reply 16 tokens
committed: request 3 of 8: digest of the logits adb3d81d17064370d718126cf33a7a639168aa5d41bdc37c433a267ba3794944
committed: request 4 of 8: mode 1 commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 16 tokens reply 16 tokens
committed: request 4 of 8: digest of the logits 7adc143df3d24c48dabc2733a167590ba3892d2e23f3562fd970883d5a53fb50
committed: request 5 of 8: mode 1 commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 16 tokens reply 16 tokens
committed: request 5 of 8: digest of the logits 29ed4921144daf30d98f65123937e310cd18db331a9ff85835f773103fadfd6f
committed: request 6 of 8: mode 1 commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 16 tokens reply 16 tokens
committed: request 6 of 8: digest of the logits dbd1065dfe74d55b7b1b3d5264f484422db2d5797646c2449eed851517d88c0f
committed: request 7 of 8: mode 1 commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 16 tokens reply 16 tokens
committed: request 7 of 8: digest of the logits 0e6d462f93102e70fd99507e4bad475c39e7c1097ea7621bb60be859a9d2f114
native: request 0 of 8: digest of the logits e6257d1cb4949b422521616a653315468c33da5a66796e129cf3bc641ed00d1c
native: request 0 of 8: sha256 of the logits 0594e7b11437f1c6e00567c3a978a4105d22a29ba07044b415d42a598c516225
native: request 0 of 8: attention weights 38016 zero 1197
native: request 1 of 8: digest of the logits b4bf4c466578cf3f521eea5f2fcf7d3dbabe724daa92ce225057a263bca41f41
native: request 1 of 8: sha256 of the logits d843ea8c18ac3c6726eb634ba87f9933d43865c4e232b683eab67ec8696519f6
native: request 1 of 8: attention weights 38016 zero 1280
native: request 2 of 8: digest of the logits 70d02272c33bf50e436b164503ddd0152ddc2b026a388a15eb34a11806cb1353
native: request 2 of 8: sha256 of the logits 2fce77224d34d83447a48260d5a8795cf1ab48ff2b4a88422e6a7d9401cd16ca
native: request 2 of 8: attention weights 38016 zero 1415
native: request 3 of 8: digest of the logits adb3d81d17064370d718126cf33a7a639168aa5d41bdc37c433a267ba3794944
native: request 3 of 8: sha256 of the logits 0d26810ec8485ab39e74c01b87490b1a4741a74c8769651a798b4f68218fb764
native: request 3 of 8: attention weights 38016 zero 1311
native: request 4 of 8: digest of the logits 7adc143df3d24c48dabc2733a167590ba3892d2e23f3562fd970883d5a53fb50
native: request 4 of 8: sha256 of the logits f283025fdedcb8bd421a60e7128be0efcd80746c178a61d10e122f28def5c54d
native: request 4 of 8: attention weights 38016 zero 1067
native: request 5 of 8: digest of the logits 29ed4921144daf30d98f65123937e310cd18db331a9ff85835f773103fadfd6f
native: request 5 of 8: sha256 of the logits ea485bff2e0b18c94ccd82c6eb0559bdd7b4919292cee24493919fc8bdca4e77
native: request 5 of 8: attention weights 38016 zero 1366
native: request 6 of 8: digest of the logits dbd1065dfe74d55b7b1b3d5264f484422db2d5797646c2449eed851517d88c0f
native: request 6 of 8: sha256 of the logits 82f24dd9a8672f67ae234ac16beed816fb2de1e2050bd97f22837d4825ee9f69
native: request 6 of 8: attention weights 38016 zero 1180
native: request 7 of 8: digest of the logits 0e6d462f93102e70fd99507e4bad475c39e7c1097ea7621bb60be859a9d2f114
native: request 7 of 8: sha256 of the logits 4e5bdf4b2655f72acf1338a167ac0a3b4f8f24c38a8d74a860e3c1975cd2d510
native: request 7 of 8: attention weights 38016 zero 1249
check: public values are the claim as given: 1148 bytes, then 8 digests of 32 bytes, one for each request
check: request 0 of 8: reply accepted by the guest is the native greedy reply: 16 tokens
check: request 0 of 8: digest of the logits equals native: e6257d1cb4949b422521616a653315468c33da5a66796e129cf3bc641ed00d1c; the native logits have the sha256 0594e7b11437f1c6e00567c3a978a4105d22a29ba07044b415d42a598c516225
check: request 1 of 8: reply accepted by the guest is the native greedy reply: 16 tokens
check: request 1 of 8: digest of the logits equals native: b4bf4c466578cf3f521eea5f2fcf7d3dbabe724daa92ce225057a263bca41f41; the native logits have the sha256 d843ea8c18ac3c6726eb634ba87f9933d43865c4e232b683eab67ec8696519f6
check: request 2 of 8: reply accepted by the guest is the native greedy reply: 16 tokens
check: request 2 of 8: digest of the logits equals native: 70d02272c33bf50e436b164503ddd0152ddc2b026a388a15eb34a11806cb1353; the native logits have the sha256 2fce77224d34d83447a48260d5a8795cf1ab48ff2b4a88422e6a7d9401cd16ca
check: request 3 of 8: reply accepted by the guest is the native greedy reply: 16 tokens
check: request 3 of 8: digest of the logits equals native: adb3d81d17064370d718126cf33a7a639168aa5d41bdc37c433a267ba3794944; the native logits have the sha256 0d26810ec8485ab39e74c01b87490b1a4741a74c8769651a798b4f68218fb764
check: request 4 of 8: reply accepted by the guest is the native greedy reply: 16 tokens
check: request 4 of 8: digest of the logits equals native: 7adc143df3d24c48dabc2733a167590ba3892d2e23f3562fd970883d5a53fb50; the native logits have the sha256 f283025fdedcb8bd421a60e7128be0efcd80746c178a61d10e122f28def5c54d
check: request 5 of 8: reply accepted by the guest is the native greedy reply: 16 tokens
check: request 5 of 8: digest of the logits equals native: 29ed4921144daf30d98f65123937e310cd18db331a9ff85835f773103fadfd6f; the native logits have the sha256 ea485bff2e0b18c94ccd82c6eb0559bdd7b4919292cee24493919fc8bdca4e77
check: request 6 of 8: reply accepted by the guest is the native greedy reply: 16 tokens
check: request 6 of 8: digest of the logits equals native: dbd1065dfe74d55b7b1b3d5264f484422db2d5797646c2449eed851517d88c0f; the native logits have the sha256 82f24dd9a8672f67ae234ac16beed816fb2de1e2050bd97f22837d4825ee9f69
check: request 7 of 8: reply accepted by the guest is the native greedy reply: 16 tokens
check: request 7 of 8: digest of the logits equals native: 0e6d462f93102e70fd99507e4bad475c39e7c1097ea7621bb60be859a9d2f114; the native logits have the sha256 4e5bdf4b2655f72acf1338a167ac0a3b4f8f24c38a8d74a860e3c1975cd2d510
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 164fc86a8229eb01d1ac0f745cac8b3b1f3b717c6d17f51df830281da05c4d23
check: request 0 of 8: the logits of the native run with hinted products are those of the native run: sha256 0594e7b11437f1c6e00567c3a978a4105d22a29ba07044b415d42a598c516225
check: request 1 of 8: the logits of the native run with hinted products are those of the native run: sha256 d843ea8c18ac3c6726eb634ba87f9933d43865c4e232b683eab67ec8696519f6
check: request 2 of 8: the logits of the native run with hinted products are those of the native run: sha256 2fce77224d34d83447a48260d5a8795cf1ab48ff2b4a88422e6a7d9401cd16ca
check: request 3 of 8: the logits of the native run with hinted products are those of the native run: sha256 0d26810ec8485ab39e74c01b87490b1a4741a74c8769651a798b4f68218fb764
check: request 4 of 8: the logits of the native run with hinted products are those of the native run: sha256 f283025fdedcb8bd421a60e7128be0efcd80746c178a61d10e122f28def5c54d
check: request 5 of 8: the logits of the native run with hinted products are those of the native run: sha256 ea485bff2e0b18c94ccd82c6eb0559bdd7b4919292cee24493919fc8bdca4e77
check: request 6 of 8: the logits of the native run with hinted products are those of the native run: sha256 82f24dd9a8672f67ae234ac16beed816fb2de1e2050bd97f22837d4825ee9f69
check: request 7 of 8: the logits of the native run with hinted products are those of the native run: sha256 4e5bdf4b2655f72acf1338a167ac0a3b4f8f24c38a8d74a860e3c1975cd2d510
REGION argmax cycles=402652713 calls=8
REGION challenges-1-attn cycles=10761134 calls=18
REGION challenges-2-scores cycles=920254 calls=72
REGION challenges-3-mix cycles=7194507 calls=72
REGION challenges-4-proj cycles=4487472 calls=18
REGION challenges-5-fc cycles=28686167 calls=18
REGION challenges-6-mlp-proj cycles=4487443 calls=18
REGION challenges-7-head cycles=101974364 calls=1
REGION commit cycles=7454 calls=1
REGION derive-seed cycles=20521 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=9176335146 calls=8
REGION hash-hints cycles=469517889 calls=1
REGION hash-weights cycles=930317918 calls=1
REGION load-weights cycles=22823726 calls=1
REGION logits-digest cycles=223698040 calls=8
REGION other-after-1-attn cycles=395497870 calls=432
REGION other-after-2-scores cycles=10807225 calls=1728
REGION other-after-3-mix cycles=135036842 calls=1728
REGION other-after-4-proj cycles=300357276 calls=432
REGION other-after-5-fc cycles=540891321 calls=432
REGION other-after-6-mlp-proj cycles=328640648 calls=432
REGION other-after-7-head cycles=436214152 calls=8
REGION other-embedding cycles=9813947 calls=24
REGION product-1-attn cycles=513327569 calls=432
REGION product-2-scores cycles=330761714 calls=1728
REGION product-3-mix cycles=193402577 calls=1728
REGION product-4-proj cycles=355378723 calls=432
REGION product-5-fc cycles=1278188691 calls=432
REGION product-6-mlp-proj cycles=648373566 calls=432
REGION product-7-head cycles=3699565865 calls=8
REGION take-1-attn cycles=10638432 calls=432
REGION take-2-scores cycles=554688 calls=1728
REGION take-3-mix cycles=7174656 calls=1728
REGION take-4-proj cycles=4445280 calls=432
REGION take-5-fc cycles=28333152 calls=432
REGION take-6-mlp-proj cycles=4445280 calls=432
REGION take-7-head cycles=50332048 calls=8
REGION weight-pass-1-attn cycles=311090463 calls=18
REGION weight-pass-4-proj cycles=208075327 calls=18
REGION weight-pass-5-fc cycles=827994760 calls=18
REGION weight-pass-6-mlp-proj cycles=416135543 calls=18
REGION weight-pass-7-head cycles=2941795707 calls=1
SYSCALL POSEIDON2 17330359
SYSCALL SHA_COMPRESS 4471199
SYSCALL SHA_EXTEND 4471199
RESULT execute mode=checked prompt=128 reply=128 weights_bytes=273120524 hints_bytes=281710592 cycles=11226390825 gas=14308624935 wall_s=83.729 checks_passed=26 requests=8
      100.58 real       218.60 user         4.28 sys
         12321652736  maximum resident set size
         12282783128  peak memory footprint

## NOT RUN HERE: gemma3-batch2-512x512. Two requests of 512 + 512 tokens of the second model in SP1's executor need more memory than this machine has; one alone has a peak memory footprint of about 20 GB of its 24. M12_FORCE=1 tries it

wall time of this script: 1165 s

## 5. Real proofs with SP1's CPU prover: a batch of two requests on a synthetic model of each architecture

## synth-c: the two requests, the hints of the batch, the proof
$ target/release/intgpt2 make-request --weights tests/fixtures/synth-c.bin --tokens tests/fixtures/synth-c.tokens.txt --id s0 --prompt 4 --new 5 > out/m12/proofs/synth-c-a.txt && target/release/intgpt2 make-request --weights tests/fixtures/synth-c.bin --tokens tests/fixtures/synth-c.tokens.txt --id s2 --prompt 4 --new 5 > out/m12/proofs/synth-c-b.txt && grep -h -E '^(prompt|reply)' out/m12/proofs/synth-c-a.txt out/m12/proofs/synth-c-b.txt
prompt 13 35 13 13
reply 29 29 29 29 29
prompt 18 16 22 20
reply 29 29 29 29 29
$ target/release/intgpt2 witness --weights tests/fixtures/synth-c.bin --request out/m12/proofs/synth-c-a.txt --request out/m12/proofs/synth-c-b.txt --out out/m12/proofs/synth-c-batch.hints.bin 2>&1 | grep -E '^(request|hints|every)'
request prompt 4 reply 5 logits 5e88f50a40f32321b431f9b2acadda60003e32570aa6518580fa83505b149895 values 200
request prompt 4 reply 5 logits 5e88f50a40f32321b431f9b2acadda60003e32570aa6518580fa83505b149895 values 200
hints values 4072 bytes 16288 sha256 8d8b409d3d67c4f78c7859a718a265f78fa345391fc4776bc15ca43658e269e8
every reply of the 2 requests is the greedy reply: yes
$ env SP1_WORKER_NUM_CORE_WORKERS=1 SP1_WORKER_NUM_RECURSION_PROVER_WORKERS=1 SP1_WORKER_NUM_RECURSION_EXECUTOR_WORKERS=1 SP1_WORKER_NUM_PREPARE_REDUCE_WORKERS=1 SP1_WORKER_NUM_SPLICING_WORKERS=1 SP1_WORKER_NUM_SETUP_WORKERS=1 scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 prove --weights tests/fixtures/synth-c.bin --request out/m12/proofs/synth-c-a.txt --request out/m12/proofs/synth-c-b.txt --hints out/m12/proofs/synth-c-batch.hints.bin --proof out/m12/proofs/synth-c-batch.proof --prover cpu --kind compressed --count 2>&1 | grep -E '^(PROGRAM|the guest program|proving|executor|SP1|proof file|check|committed|RESULT|GUARD|MISMATCH|REJECTED)| real |maximum resident|footprint'
PROGRAM bytes=206464 sha256=7a0edb4884947c4f130abf306d0d6824838587b7113274ca730d7afe5b2b08ae
the guest program is the recorded one (crates/verifier/program.txt)
checked logits 5e88f50a40f32321b431f9b2acadda60003e32570aa6518580fa83505b149895
checked logits 5e88f50a40f32321b431f9b2acadda60003e32570aa6518580fa83505b149895
executor: exit code 0, 210 bytes of public values, 881391 cycles, 961768 PGU, 0.020 s
proving: prover cpu, kind compressed, 2 requests in one proof, prompt 8 reply 10
proof file: 1272779 bytes, sha256 a3da1535256a301073433ab04775358af060984b8764fd8cdbcd4b419ffbabfa, a compressed proof for SP1 circuit version v6.1.0
check: the public values are the claim and the digest of the native logits of each request
SP1's client: the proof verifies, with exit code 0
committed: request 0 of 2: mode 1 commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 semantics intgpt2-v1 prompt 4 tokens reply 5 tokens
committed: request 0 of 2: digest of the logits bc3385612cee950d06b707667671472e73ddbf13d70ca732446b044f71370519
committed: request 1 of 2: mode 1 commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 semantics intgpt2-v1 prompt 4 tokens reply 5 tokens
committed: request 1 of 2: digest of the logits bc3385612cee950d06b707667671472e73ddbf13d70ca732446b044f71370519
RESULT prove prover=cpu kind=compressed mode=checked prompt=8 reply=10 weights_bytes=5944 hints_bytes=16288 cycles=881391 gas=961768 client_s=8.092 setup_s=0.682 prove_s=37.228 sp1_verify_s=0.027 peak_rss_bytes=13683982336 gpu_server_peak_rss_bytes=none proof_bytes=1272779 public_values_bytes=210 vkey=0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82 requests=2
       46.51 real       342.91 user        67.22 sys
         13683982336  maximum resident set size
         12705184072  peak memory footprint
GUARD: not stopped, the command ended after 47 s; largest resident memory seen 12435456 KiB; limits 1200 s and 17 GiB

## synth-c: accepted by its own build of the verifier, which prints both requests
$ crates/verifier/target/release/intgpt2-verify --proof out/m12/proofs/synth-c-batch.proof --request out/m12/proofs/synth-c-a.txt --request out/m12/proofs/synth-c-b.txt --commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 --semantics intgpt2-v1
expected program: verifying key hash 0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82, guest file of 206464 bytes with sha256 7a0edb4884947c4f130abf306d0d6824838587b7113274ca730d7afe5b2b08ae, SP1 6.10.0
expected claim: request 0 of 2: mode checked commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 semantics intgpt2-v1 prompt 4 tokens reply 5 tokens
expected claim: request 1 of 2: mode checked commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 semantics intgpt2-v1 prompt 4 tokens reply 5 tokens
proof file: 1272779 bytes, sha256 a3da1535256a301073433ab04775358af060984b8764fd8cdbcd4b419ffbabfa
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 210 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, a batch of 2 requests in this order, 146 bytes, followed by 2 digests of 32 bytes each
accepted: request 0 of 2: prompt 4 tokens, reply 5 tokens; reported, not required: the digest of its logits bc3385612cee950d06b707667671472e73ddbf13d70ca732446b044f71370519 (a test aid)
accepted: request 1 of 2: prompt 4 tokens, reply 5 tokens; reported, not required: the digest of its logits bc3385612cee950d06b707667671472e73ddbf13d70ca732446b044f71370519 (a test aid)
VERIFIED

## synth-c: what the verifier must refuse of this proof. The requests exchanged; one left out; one repeated; one token changed; and, by the other build, the program
$ crates/verifier/target/release/intgpt2-verify --proof out/m12/proofs/synth-c-batch.proof --request out/m12/proofs/synth-c-b.txt --request out/m12/proofs/synth-c-a.txt --commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 --semantics intgpt2-v1
REFUSED claim-prompt: the proof is about another claim: in request 0, prompt token 0 is 13, expected 18
$ crates/verifier/target/release/intgpt2-verify --proof out/m12/proofs/synth-c-batch.proof --request out/m12/proofs/synth-c-a.txt --commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 --semantics intgpt2-v1
REFUSED claim-requests: the proof is about another claim: a batch of 2 requests, expected 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m12/proofs/synth-c-batch.proof --request out/m12/proofs/synth-c-a.txt --request out/m12/proofs/synth-c-b.txt --request out/m12/proofs/synth-c-a.txt --commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 --semantics intgpt2-v1
REFUSED claim-requests: the proof is about another claim: a batch of 2 requests, expected 3
$ crates/verifier/target/release/intgpt2-verify --proof out/m12/proofs/synth-c-batch.proof --request out/m12/proofs/synth-c-a.txt --request out/m12/proofs/synth-c-b-changed.txt --commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 --semantics intgpt2-v1
REFUSED claim-reply: the proof is about another claim: in request 1, reply token 4 is 29, expected 0
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m12/proofs/synth-c-batch.proof --request out/m12/proofs/synth-c-a.txt --request out/m12/proofs/synth-c-b.txt --commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 --semantics intgpt2-v1
REFUSED program: the proof is about another program: verifying key hash 0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82

## synth-c: one request, proved alone: a batch of one, accepted; and refused where a batch of two is expected
$ target/release/intgpt2 witness --weights tests/fixtures/synth-c.bin --request out/m12/proofs/synth-c-a.txt --out out/m12/proofs/synth-c-one.hints.bin 2>&1 | grep -E '^(hints|reply)'
hints values 2036 bytes 8144 sha256 218e0b28d20edb0dc917772e30256b0aa57ee435fd83e296257bbf2366b2e84a
reply is the greedy reply: yes
$ env SP1_WORKER_NUM_CORE_WORKERS=1 SP1_WORKER_NUM_RECURSION_PROVER_WORKERS=1 SP1_WORKER_NUM_RECURSION_EXECUTOR_WORKERS=1 SP1_WORKER_NUM_PREPARE_REDUCE_WORKERS=1 SP1_WORKER_NUM_SPLICING_WORKERS=1 SP1_WORKER_NUM_SETUP_WORKERS=1 scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 prove --weights tests/fixtures/synth-c.bin --request out/m12/proofs/synth-c-a.txt --hints out/m12/proofs/synth-c-one.hints.bin --proof out/m12/proofs/synth-c-one.proof --prover cpu --kind compressed --count 2>&1 | grep -E '^(proving|executor|SP1|proof file|check|RESULT|GUARD|MISMATCH|REJECTED)| real |maximum resident|footprint'
checked logits 5e88f50a40f32321b431f9b2acadda60003e32570aa6518580fa83505b149895
executor: exit code 0, 134 bytes of public values, 571928 cycles, 678052 PGU, 0.016 s
proving: prover cpu, kind compressed, 1 request in one proof, prompt 4 reply 5
proof file: 1272703 bytes, sha256 a1a4b340779fe08b42d73b73e3e4cfdaedf1649023f7c7c35c3fea1b9f7d0006, a compressed proof for SP1 circuit version v6.1.0
check: the public values are the claim and the digest of the native logits of each request
SP1's client: the proof verifies, with exit code 0
RESULT prove prover=cpu kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=571928 gas=678052 client_s=8.158 setup_s=0.686 prove_s=36.684 sp1_verify_s=0.027 peak_rss_bytes=14160986112 gpu_server_peak_rss_bytes=none proof_bytes=1272703 public_values_bytes=134 vkey=0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82 requests=1
       46.04 real       345.88 user        65.51 sys
         14160986112  maximum resident set size
         12604471384  peak memory footprint
GUARD: not stopped, the command ended after 46 s; largest resident memory seen 13597712 KiB; limits 1200 s and 17 GiB
$ crates/verifier/target/release/intgpt2-verify --proof out/m12/proofs/synth-c-one.proof --request out/m12/proofs/synth-c-a.txt --commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 --semantics intgpt2-v1 | tail -3
reported, not required: the digest of the logits in the public values bc3385612cee950d06b707667671472e73ddbf13d70ca732446b044f71370519 (a test aid)
accepted: request 0 of 1: prompt 4 tokens, reply 5 tokens; reported, not required: the digest of its logits bc3385612cee950d06b707667671472e73ddbf13d70ca732446b044f71370519 (a test aid)
VERIFIED
$ crates/verifier/target/release/intgpt2-verify --proof out/m12/proofs/synth-c-one.proof --request out/m12/proofs/synth-c-a.txt --request out/m12/proofs/synth-c-b.txt --commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 --semantics intgpt2-v1
REFUSED claim-requests: the proof is about another claim: a batch of 1 requests, expected 2

## gemma3-synth-c: the two requests, the hints of the batch, the proof
$ target/release/intgpt2 make-request --weights tests/fixtures/gemma3-synth-c.bin --tokens tests/fixtures/gemma3-synth-c.tokens.txt --id s0 --prompt 4 --new 5 > out/m12/proofs/gemma3-synth-c-a.txt && target/release/intgpt2 make-request --weights tests/fixtures/gemma3-synth-c.bin --tokens tests/fixtures/gemma3-synth-c.tokens.txt --id s2 --prompt 4 --new 5 > out/m12/proofs/gemma3-synth-c-b.txt && grep -h -E '^(prompt|reply)' out/m12/proofs/gemma3-synth-c-a.txt out/m12/proofs/gemma3-synth-c-b.txt
prompt 11 0 30 17
reply 0 0 0 0 0
prompt 30 23 2 30
reply 0 0 0 0 0
$ target/release/intgpt2 witness --weights tests/fixtures/gemma3-synth-c.bin --request out/m12/proofs/gemma3-synth-c-a.txt --request out/m12/proofs/gemma3-synth-c-b.txt --out out/m12/proofs/gemma3-synth-c-batch.hints.bin 2>&1 | grep -E '^(request|hints|every)'
request prompt 4 reply 5 logits 67042dfda5683aead81b6055d19c4dba238341f9dd82f49c0e7cc0c19c5f10d1 values 200
request prompt 4 reply 5 logits 67042dfda5683aead81b6055d19c4dba238341f9dd82f49c0e7cc0c19c5f10d1 values 200
hints values 5440 bytes 21760 sha256 c61ab72e8b85d8f0a0002794f76116be443905b8c76e882d75ea7fa4851583dc
every reply of the 2 requests is the greedy reply: yes
$ env SP1_WORKER_NUM_CORE_WORKERS=1 SP1_WORKER_NUM_RECURSION_PROVER_WORKERS=1 SP1_WORKER_NUM_RECURSION_EXECUTOR_WORKERS=1 SP1_WORKER_NUM_PREPARE_REDUCE_WORKERS=1 SP1_WORKER_NUM_SPLICING_WORKERS=1 SP1_WORKER_NUM_SETUP_WORKERS=1 scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 prove --weights tests/fixtures/gemma3-synth-c.bin --request out/m12/proofs/gemma3-synth-c-a.txt --request out/m12/proofs/gemma3-synth-c-b.txt --hints out/m12/proofs/gemma3-synth-c-batch.hints.bin --proof out/m12/proofs/gemma3-synth-c-batch.proof --prover cpu --kind compressed --count 2>&1 | grep -E '^(PROGRAM|the guest program|proving|executor|SP1|proof file|check|committed|RESULT|GUARD|MISMATCH|REJECTED)| real |maximum resident|footprint'
PROGRAM bytes=223344 sha256=452ebb60747c0d6c26af8822b7df122c86e9073560834ae8d6f6898621e420db
the guest program is the recorded one (crates/verifier-gemma3/program.txt)
checked logits 67042dfda5683aead81b6055d19c4dba238341f9dd82f49c0e7cc0c19c5f10d1
checked logits 67042dfda5683aead81b6055d19c4dba238341f9dd82f49c0e7cc0c19c5f10d1
executor: exit code 0, 212 bytes of public values, 1320419 cycles, 1395342 PGU, 0.027 s
proving: prover cpu, kind compressed, 2 requests in one proof, prompt 8 reply 10
proof file: 1272781 bytes, sha256 4f553f9cd2580aace5ba077c4d1e52919ada8c9f0dbc9f26ace4afa341cad588, a compressed proof for SP1 circuit version v6.1.0
check: the public values are the claim and the digest of the native logits of each request
SP1's client: the proof verifies, with exit code 0
committed: request 0 of 2: mode 1 commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad semantics intgemma3-v1 prompt 4 tokens reply 5 tokens
committed: request 0 of 2: digest of the logits 0e82c278dc454c7240480207d36ea9130f67a84251459d4eaf2c4928be359078
committed: request 1 of 2: mode 1 commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad semantics intgemma3-v1 prompt 4 tokens reply 5 tokens
committed: request 1 of 2: digest of the logits 0e82c278dc454c7240480207d36ea9130f67a84251459d4eaf2c4928be359078
RESULT prove prover=cpu kind=compressed mode=checked prompt=8 reply=10 weights_bytes=5668 hints_bytes=21760 cycles=1320419 gas=1395342 client_s=8.205 setup_s=0.691 prove_s=39.526 sp1_verify_s=0.027 peak_rss_bytes=14150221824 gpu_server_peak_rss_bytes=none proof_bytes=1272781 public_values_bytes=212 vkey=0x006ff692da2f58b3aa0599fff3a8b2e7a315734b055e694649bb6ab498cf61e3 requests=2
       48.94 real       367.90 user        70.15 sys
         14150221824  maximum resident set size
         12591806840  peak memory footprint
GUARD: not stopped, the command ended after 49 s; largest resident memory seen 13689232 KiB; limits 1200 s and 17 GiB

## gemma3-synth-c: accepted by its own build of the verifier, which prints both requests
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m12/proofs/gemma3-synth-c-batch.proof --request out/m12/proofs/gemma3-synth-c-a.txt --request out/m12/proofs/gemma3-synth-c-b.txt --commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad --semantics intgemma3-v1
expected program: verifying key hash 0x006ff692da2f58b3aa0599fff3a8b2e7a315734b055e694649bb6ab498cf61e3, guest file of 223344 bytes with sha256 452ebb60747c0d6c26af8822b7df122c86e9073560834ae8d6f6898621e420db, SP1 6.10.0
expected claim: request 0 of 2: mode checked commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad semantics intgemma3-v1 prompt 4 tokens reply 5 tokens
expected claim: request 1 of 2: mode checked commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad semantics intgemma3-v1 prompt 4 tokens reply 5 tokens
proof file: 1272781 bytes, sha256 4f553f9cd2580aace5ba077c4d1e52919ada8c9f0dbc9f26ace4afa341cad588
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 212 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, a batch of 2 requests in this order, 148 bytes, followed by 2 digests of 32 bytes each
accepted: request 0 of 2: prompt 4 tokens, reply 5 tokens; reported, not required: the digest of its logits 0e82c278dc454c7240480207d36ea9130f67a84251459d4eaf2c4928be359078 (a test aid)
accepted: request 1 of 2: prompt 4 tokens, reply 5 tokens; reported, not required: the digest of its logits 0e82c278dc454c7240480207d36ea9130f67a84251459d4eaf2c4928be359078 (a test aid)
VERIFIED

## gemma3-synth-c: what the verifier must refuse of this proof. The requests exchanged; one left out; one repeated; one token changed; and, by the other build, the program
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m12/proofs/gemma3-synth-c-batch.proof --request out/m12/proofs/gemma3-synth-c-b.txt --request out/m12/proofs/gemma3-synth-c-a.txt --commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad --semantics intgemma3-v1
REFUSED claim-prompt: the proof is about another claim: in request 0, prompt token 0 is 11, expected 30
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m12/proofs/gemma3-synth-c-batch.proof --request out/m12/proofs/gemma3-synth-c-a.txt --commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad --semantics intgemma3-v1
REFUSED claim-requests: the proof is about another claim: a batch of 2 requests, expected 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m12/proofs/gemma3-synth-c-batch.proof --request out/m12/proofs/gemma3-synth-c-a.txt --request out/m12/proofs/gemma3-synth-c-b.txt --request out/m12/proofs/gemma3-synth-c-a.txt --commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad --semantics intgemma3-v1
REFUSED claim-requests: the proof is about another claim: a batch of 2 requests, expected 3
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m12/proofs/gemma3-synth-c-batch.proof --request out/m12/proofs/gemma3-synth-c-a.txt --request out/m12/proofs/gemma3-synth-c-b-changed.txt --commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad --semantics intgemma3-v1
REFUSED claim-reply: the proof is about another claim: in request 1, reply token 4 is 0, expected 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m12/proofs/gemma3-synth-c-batch.proof --request out/m12/proofs/gemma3-synth-c-a.txt --request out/m12/proofs/gemma3-synth-c-b.txt --commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad --semantics intgemma3-v1
REFUSED program: the proof is about another program: verifying key hash 0x006ff692da2f58b3aa0599fff3a8b2e7a315734b055e694649bb6ab498cf61e3

## gemma3-synth-c: one request, proved alone: a batch of one, accepted; and refused where a batch of two is expected
$ target/release/intgpt2 witness --weights tests/fixtures/gemma3-synth-c.bin --request out/m12/proofs/gemma3-synth-c-a.txt --out out/m12/proofs/gemma3-synth-c-one.hints.bin 2>&1 | grep -E '^(hints|reply)'
hints values 2720 bytes 10880 sha256 3ecf24d491f5a5bd8c1a99f01b016785d363aec85552ccaa0375c920200876b3
reply is the greedy reply: yes
$ env SP1_WORKER_NUM_CORE_WORKERS=1 SP1_WORKER_NUM_RECURSION_PROVER_WORKERS=1 SP1_WORKER_NUM_RECURSION_EXECUTOR_WORKERS=1 SP1_WORKER_NUM_PREPARE_REDUCE_WORKERS=1 SP1_WORKER_NUM_SPLICING_WORKERS=1 SP1_WORKER_NUM_SETUP_WORKERS=1 scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 prove --weights tests/fixtures/gemma3-synth-c.bin --request out/m12/proofs/gemma3-synth-c-a.txt --hints out/m12/proofs/gemma3-synth-c-one.hints.bin --proof out/m12/proofs/gemma3-synth-c-one.proof --prover cpu --kind compressed --count 2>&1 | grep -E '^(proving|executor|SP1|proof file|check|RESULT|GUARD|MISMATCH|REJECTED)| real |maximum resident|footprint'
checked logits 67042dfda5683aead81b6055d19c4dba238341f9dd82f49c0e7cc0c19c5f10d1
executor: exit code 0, 136 bytes of public values, 826690 cycles, 941764 PGU, 0.020 s
proving: prover cpu, kind compressed, 1 request in one proof, prompt 4 reply 5
proof file: 1272705 bytes, sha256 b148a08c71ce803d717ee6bee6491e56670491f0557d65882e1b6d4f7215ab84, a compressed proof for SP1 circuit version v6.1.0
check: the public values are the claim and the digest of the native logits of each request
SP1's client: the proof verifies, with exit code 0
RESULT prove prover=cpu kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5668 hints_bytes=10880 cycles=826690 gas=941764 client_s=7.974 setup_s=0.656 prove_s=36.611 sp1_verify_s=0.028 peak_rss_bytes=14216314880 gpu_server_peak_rss_bytes=none proof_bytes=1272705 public_values_bytes=136 vkey=0x006ff692da2f58b3aa0599fff3a8b2e7a315734b055e694649bb6ab498cf61e3 requests=1
       45.74 real       343.24 user        66.56 sys
         14216314880  maximum resident set size
         12425017504  peak memory footprint
GUARD: not stopped, the command ended after 46 s; largest resident memory seen 13321488 KiB; limits 1200 s and 17 GiB
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m12/proofs/gemma3-synth-c-one.proof --request out/m12/proofs/gemma3-synth-c-a.txt --commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad --semantics intgemma3-v1 | tail -3
reported, not required: the digest of the logits in the public values 0e82c278dc454c7240480207d36ea9130f67a84251459d4eaf2c4928be359078 (a test aid)
accepted: request 0 of 1: prompt 4 tokens, reply 5 tokens; reported, not required: the digest of its logits 0e82c278dc454c7240480207d36ea9130f67a84251459d4eaf2c4928be359078 (a test aid)
VERIFIED
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m12/proofs/gemma3-synth-c-one.proof --request out/m12/proofs/gemma3-synth-c-a.txt --request out/m12/proofs/gemma3-synth-c-b.txt --commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad --semantics intgemma3-v1
REFUSED claim-requests: the proof is about another claim: a batch of 1 requests, expected 2

## 6. The proofs of milestones M9 and M10: refused by the verifiers of this checkout, for their program
$ shasum -a 256 out/release-v0.1.0/gpt2-124m-512x512.proof out/release-v0.1.0/gemma3-270m-512x512.proof
bbc4fb706bdd59bcca8702a4d243aa4f111bc6786826526e4087581e1fac9b35  out/release-v0.1.0/gpt2-124m-512x512.proof
47e5e4e01c070e2e2271a72d464a335289c452d81c0957b0caaa5b75e52d54c8  out/release-v0.1.0/gemma3-270m-512x512.proof
$ crates/verifier/target/release/intgpt2-verify --proof out/release-v0.1.0/gpt2-124m-512x512.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED program: the proof is about another program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/release-v0.1.0/gemma3-270m-512x512.proof --request tests/requests/gemma3-512x512.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED program: the proof is about another program: verifying key hash 0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181

## 7. Derived figures
$ python3 -I model/m12_stage2.py out/m12/runs-all.txt
== the guest programs of milestone M12 in SP1's executor (out/m12/runs-all.txt); one run each (measured), the rest derived
   program: 206,464 bytes, sha256 7a0edb4884947c4f130abf306d0d6824838587b7113274ca730d7afe5b2b08ae
   program: 223,344 bytes, sha256 452ebb60747c0d6c26af8822b7df122c86e9073560834ae8d6f6898621e420db
-- one request, beside the program before M12 (GPT-2 124M: M7; Gemma 3 270M: M10)
   model         request         cycles, M12           before   change     gas, M12 (PGU)           before   change
   GPT-2 124M    16x16         3,008,618,984    3,188,878,237   -5.65%      4,223,989,121    4,347,023,801   -2.83%
   GPT-2 124M    512x512      18,647,821,305   18,836,985,890   -1.00%     21,435,735,219   21,618,071,690   -0.84%
   Gemma 3 270M  16x16         6,493,188,096    6,886,962,470   -5.72%      9,133,693,194    9,429,216,220   -3.13%
   Gemma 3 270M  512x512      29,966,891,601   30,433,454,400   -1.53%     38,160,813,209   38,556,036,711   -1.03%
   the plan's stop rule (a new program costs more cycles or prover gas than the old one on any request): did not fire
-- the pass over every weight matrix in both orders (item 3), with the challenges of each run: matrices, values, values that differ
   Gemma 3 270M  batch8 16x16         73   78,976    0
   Gemma 3 270M  one 16x16            73   78,976    0
   Gemma 3 270M  one 512x512          73   78,976    0
   GPT-2 124M    batch2 512x512       49   65,280    0
   GPT-2 124M    batch8 16x16         49   65,280    0
   GPT-2 124M    one 16x16            49   65,280    0
   GPT-2 124M    one 512x512          49   65,280    0
-- several requests in one run (item 2): the run, and what one request costs in it
   model         run                requests           cycles      per request        gas (PGU)      per request
   GPT-2 124M    one 16x16                 1    3,008,618,984    3,008,618,984    4,223,989,121    4,223,989,121
   GPT-2 124M    batch8 16x16              8    5,304,891,025      663,111,378    6,593,252,486      824,156,561
   GPT-2 124M    one 512x512               1   18,647,821,305   18,647,821,305   21,435,735,219   21,435,735,219
   GPT-2 124M    batch2 512x512            2   34,558,620,423   17,279,310,212   38,746,818,382   19,373,409,191
   Gemma 3 270M  one 16x16                 1    6,493,188,096    6,493,188,096    9,133,693,194    9,133,693,194
   Gemma 3 270M  batch8 16x16              8   11,226,390,825    1,403,298,853   14,308,624,935    1,788,578,117
   Gemma 3 270M  one 512x512               1   29,966,891,601   29,966,891,601   38,160,813,209   38,160,813,209
-- one request of a batch against one request alone (derived): how many times cheaper
   GPT-2 124M    8 requests of 16x16: 4.537 times fewer cycles, 5.125 times less prover gas, per request
   GPT-2 124M    2 requests of 512x512: 1.079 times fewer cycles, 1.106 times less prover gas, per request
   Gemma 3 270M  8 requests of 16x16: 4.627 times fewer cycles, 5.107 times less prover gas, per request
-- the part of a run that does not grow with its requests, F, and what one request adds, m (derived from the two runs of each size; see the top of this script)
   GPT-2 124M    16x16: F = 2,680,580,121 cycles, 89.1 % of one request alone; m = 328,038,863 cycles
                        F = 3,885,522,926 PGU, 92.0 % of one request alone; m = 338,466,195 PGU
                        the regions a run enters once (hash and load of the weights, weight passes, challenges): 2,680,064,912 cycles, 89.1 %
   GPT-2 124M    512x512: F = 2,737,022,187 cycles, 14.7 % of one request alone; m = 15,910,799,118 cycles
                          F = 4,124,652,056 PGU, 19.2 % of one request alone; m = 17,311,083,163 PGU
                          the regions a run enters once (hash and load of the weights, weight passes, challenges): 2,735,634,042 cycles, 14.7 %
   Gemma 3 270M  16x16: F = 5,817,016,278 cycles, 89.6 % of one request alone; m = 676,171,818 cycles
                        F = 8,394,417,231 PGU, 91.9 % of one request alone; m = 739,275,963 PGU
                        the regions a run enters once (hash and load of the weights, weight passes, challenges): 5,816,744,796 cycles, 89.6 %
   GPT-2 124M    a straight line through 16 + 16 and 512 + 512 tokens leaves 2,504,128,587 cycles at no tokens: a lower bound of F, because attention grows faster than the tokens
   Gemma 3 270M  a straight line through 16 + 16 and 512 + 512 tokens leaves 5,735,971,854 cycles at no tokens: a lower bound of F, because attention grows faster than the tokens
-- the cost per request of a batch of N requests of 16 + 16 tokens, F / N + m (derived; N = 1 and 8 measured)
   model                N   cycles per request    PGU per request  against N = 1
   GPT-2 124M           1        3,008,618,984      4,223,989,121       1.00 x (measured)
   GPT-2 124M           2        1,668,328,924      2,281,227,658       1.85 x
   GPT-2 124M           4          998,183,893      1,309,846,926       3.22 x
   GPT-2 124M           8          663,111,378        824,156,561       5.13 x (measured)
   GPT-2 124M      no end          328,038,863        338,466,195      12.48 x
   Gemma 3 270M         1        6,493,188,096      9,133,693,194       1.00 x (measured)
   Gemma 3 270M         2        3,584,679,957      4,936,484,578       1.85 x
   Gemma 3 270M         4        2,130,425,888      2,837,880,271       3.22 x
   Gemma 3 270M         8        1,403,298,853      1,788,578,117       5.11 x (measured)
   Gemma 3 270M    no end          676,171,818        739,275,963      12.35 x
== where the cycles of one request go (measured regions, shares derived); "between the products" is the models' own code: normalisation, requantisation, the tables, the residual stream
-- one request of 16x16 tokens
   part                                             GPT-2 124M   share     Gemma 3 270M   share
   hashing the weights file (SHA-256)              436,195,642  14.50%      930,317,918  14.33%
   loading the weights file                         16,349,390   0.54%       22,823,726   0.35%
   the digest of the hints (Poseidon2)              25,528,651   0.85%       58,689,943   0.90%
   the one pass over every weight matrix         2,170,211,045  72.13%    4,705,091,805  72.46%
   deriving the challenges                          57,308,835   1.90%      158,511,347   2.44%
   taking the hinted values                          5,790,026   0.19%       13,240,442   0.20%
   the sums of the checks                          135,095,853   4.49%      256,412,700   3.95%
   everything between the products                 146,892,247   4.88%      269,642,722   4.15%
   arg-max at the reply positions                    9,649,379   0.32%       50,331,555   0.78%
   the digest of the logits (a test aid)             5,360,974   0.18%       27,962,255   0.43%
   outside the matrix products and their checks, the models' own code: 4.88 % of GPT-2 124M's cycles (tuned at milestone M7), 4.15 % of Gemma 3 270M's (not tuned)
   per position: 4,590,383 cycles for GPT-2 124M, 8,426,335 for Gemma 3 270M, 1.84 times as many, for a model with other sizes: not a comparison of one thing changed
-- one request of 512x512 tokens
   part                                             GPT-2 124M   share     Gemma 3 270M   share
   hashing the weights file (SHA-256)              436,195,642   2.34%      930,317,918   3.10%
   loading the weights file                         16,349,390   0.09%       22,823,726   0.08%
   the digest of the hints (Poseidon2)           1,304,497,717   7.00%    2,121,864,769   7.08%
   the one pass over every weight matrix         2,170,211,998  11.64%    4,705,091,208  15.70%
   deriving the challenges                         112,877,012   0.61%      186,297,176   0.62%
   taking the hinted values                        293,558,066   1.57%      477,454,778   1.59%
   the sums of the checks                        6,943,730,041  37.24%    9,512,116,484  31.74%
   everything between the products               6,889,763,813  36.95%    9,505,289,532  31.72%
   arg-max at the reply positions                  308,778,841   1.66%    1,610,613,377   5.37%
   the digest of the logits (a test aid)           171,544,120   0.92%      894,785,081   2.99%
   outside the matrix products and their checks, the models' own code: 36.95 % of GPT-2 124M's cycles (tuned at milestone M7), 31.72 % of Gemma 3 270M's (not tuned)
   per position: 6,728,285 cycles for GPT-2 124M, 9,282,509 for Gemma 3 270M, 1.38 times as many, for a model with other sizes: not a comparison of one thing changed
== expected proving times on one NVIDIA L40S with M9's configuration R5 (projected: prover gas times the seconds per PGU of the proof of the same model and size at M9 or M10, another machine and another program)
   model         run                       gas (PGU)  s per 10^9 PGU  expected s  per request  M9 or M10, s
   GPT-2 124M    one 16x16             4,223,989,121          98.202         415          415       426.886
   GPT-2 124M    batch8 16x16          6,593,252,486          98.202         647           81       426.886
   GPT-2 124M    one 512x512          21,435,735,219         114.936       2,464        2,464     2,484.701
   GPT-2 124M    batch2 512x512       38,746,818,382         114.936       4,453        2,227     2,484.701
   Gemma 3 270M  one 16x16             9,133,693,194         147.124       1,344        1,344     1,387.265
   Gemma 3 270M  batch8 16x16         14,308,624,935         147.124       2,105          263     1,387.265
   Gemma 3 270M  one 512x512          38,160,813,209         136.278       5,200        5,200     5,254.337
== the list of part B in seconds on the machine (projected and estimated; see print_expected)
      2,700 s  set-up of two checkouts and the patched GPU server (an estimate; the build is cut off at 45 minutes)
         60 s  the smallest proof (an estimate)
      1,814 s  control: the programs of M9 and M10 on 16 + 16 tokens (their times at M9 and M10)
      1,759 s  the programs of M12 on 16 + 16 tokens, the released server
      2,588 s  the same with the patched server, and GPT-2 124M twice more (no change assumed)
      2,753 s  a batch of 8 requests of 16 + 16 tokens, both models
        900 s  the executor: two requests of 512 + 512 tokens of the second model (an estimate)
      7,664 s  the full request, both models
      1,800 s  serving both models with vLLM (an estimate, from the runs of M10)
        780 s  between the proofs: starting each run, verifying, packing (an estimate, 60 s for each of 13 runs)
     22,818 s  in all: 6.34 machine-hours; with a margin of 30 %: 8.24
$ python3 -I model/m3_bounds.py | sed -n 1,16p
== the field: p = 2^61 - 1 = 2,305,843,009,213,693,951; a signed 128-bit integer holds magnitudes below 2^127
   largest model a weights file may describe (SPEC-0003, section 5.1): a weight matrix of up to 16,777,216 rows (the vocabulary) and 16,384 inputs, 65,536 positions, 4,096 entries per head (one head)
== the largest magnitude of each accumulation of crates/check (derived)
   sum                                                   any file  GPT-2 124M   where
   pass over a weight matrix: sum_i W[i][j] * r[i]     below 2^92  below 2^84   field::pass, field::dot_column
   weight product, hinted side: sum_i Y[i] * r[i]     below 2^116 below 2^108   field::dot in checks::Linear::row
   weight product, operand side: sum_j X[j] * v[j]    below 2^106  below 2^87   field::dot in checks::Linear::row
   scores, running sum: u[c] + K[i][c] * r[i]          below 2^93  below 2^73   checks::Scores::row
   scores, hinted side: sum_{j<=i} S[i][j] * r[j]     below 2^108 below 2^101   field::dot in checks::Scores::row
   scores, operand side: sum_c Q[i][c] * u[c]         below 2^104  below 2^79   field::dot in checks::Scores::row
   mix, per position: z[j] = sum_c V[j][c] * r[c]     below 2^104  below 2^81   field::dot in checks::Mix::value
   mix, hinted side: sum_c O[i][c] * r[c]             below 2^104  below 2^97   field::dot in checks::Mix::row
   mix, operand side: sum_{j<=i} P[i][j] * z[j]       below 2^108  below 2^77   field::dot in checks::Mix::row
   difference of the two sides of a check             below 2^117 below 2^109   field::agree
   all 10 are below 2^127; the largest is below 2^117, 10 bits to spare
   the mix weights of a row are not negative and sum to at most 2^16, so for GPT-2 124M the operand side of the mix is bounded by that sum, not by the number of positions

M12 EXIT TEST, PART A: PASSED
wall time of this script: 3433 s
EXIT 0
```

### 3. The proofs of M9 and M10 with the code of the baseline commit, in a fresh clone; and the baseline's two programs

A clone of the repository made for this (`git clone`, then `git checkout 69d6616ee1dc97ba6e3f56a92dd45eb7362d6438`),
with the two proof files of `release/v0.1.0/SHA256SUMS` copied into its folder `out/release-v0.1.0`, and its own
`scripts/verify-release.sh`:

```
$ git rev-parse HEAD
69d6616ee1dc97ba6e3f56a92dd45eb7362d6438
$ scripts/verify-release.sh

## The two proof files, in out/release-v0.1.0, against release/v0.1.0/SHA256SUMS
bbc4fb706bdd59bcca8702a4d243aa4f111bc6786826526e4087581e1fac9b35  gpt2-124m-512x512.proof  (1276755 bytes) OK
47e5e4e01c070e2e2271a72d464a335289c452d81c0957b0caaa5b75e52d54c8  gemma3-270m-512x512.proof  (1276757 bytes) OK

# GPT-2 124M, the full request of 512 + 512 tokens

## Machine and tool versions
$ sysctl -n machdep.cpu.brand_string
Apple M4 Pro
$ uname -srm
Darwin 24.6.0 arm64
$ rustc --version
rustc 1.100.0 (0ef1bc386 2026-11-09)
$ python3 --version
Python 3.14.7

## Build of the verifier, which needs neither the SP1 SDK nor protoc nor the Succinct toolchain
$ /usr/bin/time -l env -u PROTOC cargo build --release --locked --manifest-path crates/verifier/Cargo.toml 2>&1 | grep -E '^(warning|error|    Finished)| real |maximum resident'
    Finished `release` profile [optimized] target(s) in 21.73s
       21.74 real        88.47 user         7.68 sys
           716357632  maximum resident set size

## The proof made on the GPU machine, verified here against the recorded model commitment
$ /usr/bin/time -l crates/verifier/target/release/intgpt2-verify --proof out/release-v0.1.0/gpt2-124m-512x512.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a 2>&1 && echo 'exit code 0'
expected program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5, guest file of 202456 bytes with sha256 c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c, SP1 6.10.0
expected claim: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 512 tokens reply 512 tokens
proof file: 1276755 bytes, sha256 bbc4fb706bdd59bcca8702a4d243aa4f111bc6786826526e4087581e1fac9b35
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 4186 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 4154 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f (a test aid)
VERIFIED
        0.31 real         0.03 user         0.00 sys
             7831552  maximum resident set size
             6586704  peak memory footprint
exit code 0

## The changed copies, each with one thing changed
$ python3 -I tests/m5/change.py out/release-v0.1.0/gpt2-124m-512x512.proof tests/requests/gpt2-512x512.txt out/release-v0.1.0/changed-gpt2
in out/release-v0.1.0/changed-gpt2:
  commitment.txt: the request with the first digit of the commitment changed
  semantics.txt: the request with another semantics identifier
  prompt.txt: the request with prompt token 0 changed from 464 to 465
  reply.txt: the request with reply token 511 changed from 373 to 374
  public-values.proof: the proof file with the last reply token changed in its public values, as in reply.txt
  flipped.proof: the proof file with one bit of byte 638377 of 1276755 changed
  half.proof: the first 638377 bytes of the proof file
  short.proof: the proof file without its last byte

## The verifier on the proof, on changed claims, changed public values, a changed and two truncated proofs, and a caller who contradicts the request
$ crates/verifier/target/release/intgpt2-verify --proof out/release-v0.1.0/gpt2-124m-512x512.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v1 --mode checked
VERIFIED
CASE 1 pass: accepted, exit code 0
$ crates/verifier/target/release/intgpt2-verify --proof out/release-v0.1.0/gpt2-124m-512x512.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --mode plain
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
CASE 2 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/release-v0.1.0/gpt2-124m-512x512.proof --request out/release-v0.1.0/changed-gpt2/commitment.txt --commitment 0143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-commitment: the proof is about another claim: another model commitment
CASE 3 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/release-v0.1.0/gpt2-124m-512x512.proof --request out/release-v0.1.0/changed-gpt2/semantics.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v2
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
CASE 4 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/release-v0.1.0/gpt2-124m-512x512.proof --request out/release-v0.1.0/changed-gpt2/prompt.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 464, expected 465
CASE 5 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/release-v0.1.0/gpt2-124m-512x512.proof --request out/release-v0.1.0/changed-gpt2/reply.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-reply: the proof is about another claim: reply token 511 is 373, expected 374
CASE 6 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/release-v0.1.0/changed-gpt2/public-values.proof --request out/release-v0.1.0/changed-gpt2/reply.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED public-values: the public values in the file are not those the proof commits to
CASE 7 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/release-v0.1.0/changed-gpt2/flipped.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
CASE 8 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/release-v0.1.0/changed-gpt2/half.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED file: not a proof file: io error: unexpected end of file
CASE 9 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/release-v0.1.0/changed-gpt2/short.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED file: not a proof file: io error: unexpected end of file
CASE 10 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/release-v0.1.0/gpt2-124m-512x512.proof --request tests/requests/gpt2-512x512.txt --commitment 0143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED request: the request file names another model commitment than --commitment
CASE 11 pass: refused for the expected reason, exit code 1
VERIFIER cases=11 faults=0

M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED

# Gemma 3 270M, the full request of 512 + 512 tokens

## Machine and tool versions
$ sysctl -n machdep.cpu.brand_string
Apple M4 Pro
$ uname -srm
Darwin 24.6.0 arm64
$ rustc --version
rustc 1.100.0 (0ef1bc386 2026-11-09)
$ python3 --version
Python 3.14.7

## Build of the verifier, which needs neither the SP1 SDK nor protoc nor the Succinct toolchain
$ /usr/bin/time -l env -u PROTOC cargo build --release --locked --manifest-path crates/verifier-gemma3/Cargo.toml 2>&1 | grep -E '^(warning|error|    Finished)| real |maximum resident'
    Finished `release` profile [optimized] target(s) in 16.76s
       16.78 real        98.41 user         8.40 sys
           712720384  maximum resident set size

## The proof made on the GPU machine, verified here against the recorded model commitment
$ /usr/bin/time -l crates/verifier-gemma3/target/release/intgpt2-verify --proof out/release-v0.1.0/gemma3-270m-512x512.proof --request tests/requests/gemma3-512x512.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1 2>&1 && echo 'exit code 0'
expected program: verifying key hash 0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181, guest file of 218040 bytes with sha256 186a2761088478185817a846cc39c687b6b23c17bfcc4ddb66506af92a96ff63, SP1 6.10.0
expected claim: mode checked commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 512 tokens reply 512 tokens
proof file: 1276757 bytes, sha256 47e5e4e01c070e2e2271a72d464a335289c452d81c0957b0caaa5b75e52d54c8
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 4188 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 4156 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 3f0fde64b808ca4f77b41a73ed10786e9799db620eecab5652feb64f3cc97d1a (a test aid)
VERIFIED
        0.31 real         0.03 user         0.00 sys
             7864320  maximum resident set size
             6635880  peak memory footprint
exit code 0

## The changed copies, each with one thing changed
$ python3 -I tests/m5/change.py out/release-v0.1.0/gemma3-270m-512x512.proof tests/requests/gemma3-512x512.txt out/release-v0.1.0/changed-gemma3
in out/release-v0.1.0/changed-gemma3:
  commitment.txt: the request with the first digit of the commitment changed
  semantics.txt: the request with another semantics identifier
  prompt.txt: the request with prompt token 0 changed from 2 to 3
  reply.txt: the request with reply token 511 changed from 1699 to 1700
  public-values.proof: the proof file with the last reply token changed in its public values, as in reply.txt
  flipped.proof: the proof file with one bit of byte 638378 of 1276757 changed
  half.proof: the first 638378 bytes of the proof file
  short.proof: the proof file without its last byte

## The verifier on the proof, on changed claims, changed public values, a changed and two truncated proofs, and a caller who contradicts the request
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/release-v0.1.0/gemma3-270m-512x512.proof --request tests/requests/gemma3-512x512.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1 --mode checked
VERIFIED
CASE 1 pass: accepted, exit code 0
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/release-v0.1.0/gemma3-270m-512x512.proof --request tests/requests/gemma3-512x512.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1 --mode plain
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
CASE 2 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/release-v0.1.0/gemma3-270m-512x512.proof --request out/release-v0.1.0/changed-gemma3/commitment.txt --commitment 017470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED claim-commitment: the proof is about another claim: another model commitment
CASE 3 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/release-v0.1.0/gemma3-270m-512x512.proof --request out/release-v0.1.0/changed-gemma3/semantics.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgpt2-v2
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
CASE 4 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/release-v0.1.0/gemma3-270m-512x512.proof --request out/release-v0.1.0/changed-gemma3/prompt.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 2, expected 3
CASE 5 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/release-v0.1.0/gemma3-270m-512x512.proof --request out/release-v0.1.0/changed-gemma3/reply.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED claim-reply: the proof is about another claim: reply token 511 is 1699, expected 1700
CASE 6 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/release-v0.1.0/changed-gemma3/public-values.proof --request out/release-v0.1.0/changed-gemma3/reply.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED public-values: the public values in the file are not those the proof commits to
CASE 7 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/release-v0.1.0/changed-gemma3/flipped.proof --request tests/requests/gemma3-512x512.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
CASE 8 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/release-v0.1.0/changed-gemma3/half.proof --request tests/requests/gemma3-512x512.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED file: not a proof file: io error: unexpected end of file
CASE 9 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/release-v0.1.0/changed-gemma3/short.proof --request tests/requests/gemma3-512x512.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED file: not a proof file: io error: unexpected end of file
CASE 10 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/release-v0.1.0/gemma3-270m-512x512.proof --request tests/requests/gemma3-512x512.txt --commitment 017470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED request: the request file names another model commitment than --commitment
CASE 11 pass: refused for the expected reason, exit code 1
VERIFIER cases=11 faults=0

M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED

BOTH PROOFS VERIFIED, 10 CHANGED CASES REFUSED FOR EACH
EXIT 0
```

In the same clone, `(cd crates/sp1 && cargo build --release)` and the two `PROGRAM` lines: the baseline's guest
programs are the recorded programs of milestones M7 and M10, byte for byte. These are the files that the control
of part B proves again.

```
$ (cd crates/sp1 && cargo build --release) && crates/sp1/target/release/intgpt2-sp1 program && crates/sp1/target/release/intgpt2-sp1 program --arch gemma3
warning: the following packages contain code that will be rejected by a future version of Rust: proc-macro-error2 v2.0.1
note: to see what the problems were, use the option `--future-incompat-report`, or run `cargo report future-incompatibilities --id 1`
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
PROGRAM bytes=218040 sha256=186a2761088478185817a846cc39c687b6b23c17bfcc4ddb66506af92a96ff63
EXIT 0
```

### 4. Item 1 made ready: the patch applies to SP1's source, and its added functions compile and behave on their own

`SP1` below is a shallow clone of SP1's repository at tag `v6.10.0`, kept outside git; nothing in it was built
or run.

```
$ scripts/m12-patch-check.sh SP1
patch: 126 lines, sha256 6d03359efa4e95ac6ca6b9780f1863d5b7be48b2da5900f91bbac2c25bd145d4
 sp1-gpu/crates/jagged_tracegen/src/lib.rs       |   40 +++++++++++++++++++++++
 sp1-gpu/crates/prover_components/src/builder.rs |   16 +++++++++
 2 files changed, 55 insertions(+), 1 deletion(-)
APPLIES: git apply --check accepts the patch on SP1 at d83ed91f96701209613720708f36ffce0e98ed33
lines of the three added functions: 48
    Finished `release` profile [optimized] target(s) in 3.46s
ok: permit after host traces = true; wait_for_host_traces returned after all the traces were made; 5 of 5 traces handed on, the stream ends; core pinned buffers = 4
ok: permit after host traces = false; wait_for_host_traces returned after none of the traces were made; 5 of 5 traces handed on, the stream ends; core pinned buffers = 8
ok: permit after host traces = false; wait_for_host_traces returned after none of the traces were made; 5 of 5 traces handed on, the stream ends; core pinned buffers = 4
PATCH CHECK PASSED: the added functions compile and behave on their own; nothing of SP1 was built
```

Not shown, because it cannot be shown here: that SP1 builds with the patch, that the patched server runs, and
what it does to a proving time.

### 5. `scripts/test-all.sh --quick` with the programs of M12, in a fresh clone

```
$ git clone -q <the working copy of this repository> clone && cd clone && git checkout -q m12-stage2-2026-11-28 && git rev-parse HEAD
38bdb4b9901c96952f06c9a7b9a278425085bedf
$ git status --short | wc -l
0
$ scripts/install-protoc.sh
$ scripts/m1-setup.sh --env-only
$ scripts/test-all.sh --quick
=== 1/18 cost model scripts run (model/model.py, designs.py, m0_sp1.py, m1_products.py, m1_runs.py, m2_guest.py, m3_bounds.py, m3_checked.py, m4_tamper.py, m5_proof.py, serving.py, m7_guest.py, m10_gemma3.py, m10_touched.py, m12_stage2.py); the figures of README.md and INTEGRATION.md are those of the records (model/public.py --check), and the four figures of README.md are what model/figures.py draws from them
=== 2/18 packed kernel equals the plain loop (model/kernels)
=== 3/18 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
=== 4/18 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
=== 5/18 integer GPT-2 and integer Gemma 3, Python: primitives against the test vectors, synthetic models against plain integers; the check of the matrix products a second time in Python, on the synthetic models (convert/tests)
=== 6/18 integer GPT-2 and integer Gemma 3, Rust: the same vectors and synthetic models, the claim encoding, the native reference of a request, the check of the matrix products and the witness, and the native side of the tamper cases with a sweep over every hint of a request (crates/model, gemma3, claim, check, host), first with overflow checks, then optimised
=== 7/18 crates/model, crates/gemma3 and crates/check have no floating point and compile for SP1's guest target
=== 8/18 the guest in SP1's executor, in mode plain and in mode checked, equals the native forward pass on the synthetic models; claims and hints it must refuse; the tamper cases, each refused for its reason; the guest program holds no path of this machine and is the one the verifier accepts proofs of; its inner loops can be read; the command prove with SP1's mock prover (crates/sp1, crates/guest)
=== 9/18 the verifier on files that are no proofs and on forged ones, and its comparison of claims; the scripts of milestone M5 on made-up input; model/m5_proof.py on made-up lines; model/serving.py on made-up lines and the serving scripts (crates/verifier, tests/m5, tests/serving)
=== 10/18 full-size M0 exit test: skipped (--quick)
=== 11/18 M1 exit test on GPT-2 124M: skipped (--quick)
=== 12/18 M2 exit test, GPT-2 124M in the guest, mode plain: skipped (--quick)
=== 13/18 M3 exit test, GPT-2 124M in the guest, mode checked: skipped (--quick)
=== 14/18 M4 exit test, the tamper cases on GPT-2 124M in the guest: skipped (--quick)
=== 15/18 M5 exit test, part A, real proofs with SP1's CPU prover: skipped (--quick)
=== 16/18 M7 exit test, GPT-2 124M in the guest with the program of M7: skipped (--quick)
=== 17/18 M10 exit test, part A, the integer Gemma 3 270M: skipped (--quick)
=== 18/18 M12 exit test, part A, the new pass and several requests in one proof: skipped (--quick)
wall time of this script: 443 s
ALL TESTS PASSED
EXIT 0
```

### 6. The figures derived

The first block is derived from section 2 of this record. The second counts what M12 touched up to the commit
named in its command, the last one before this record's final edit; the record itself is in it as it stood
then.

```
$ python3 -I model/m12_stage2.py
== the guest programs of milestone M12 in SP1's executor (research/runs/M12-exit-test.md); one run each (measured), the rest derived
   program: 206,464 bytes, sha256 7a0edb4884947c4f130abf306d0d6824838587b7113274ca730d7afe5b2b08ae
   program: 223,344 bytes, sha256 452ebb60747c0d6c26af8822b7df122c86e9073560834ae8d6f6898621e420db
-- one request, beside the program before M12 (GPT-2 124M: M7; Gemma 3 270M: M10)
   model         request         cycles, M12           before   change     gas, M12 (PGU)           before   change
   GPT-2 124M    16x16         3,008,618,984    3,188,878,237   -5.65%      4,223,989,121    4,347,023,801   -2.83%
   GPT-2 124M    512x512      18,647,821,305   18,836,985,890   -1.00%     21,435,735,219   21,618,071,690   -0.84%
   Gemma 3 270M  16x16         6,493,188,096    6,886,962,470   -5.72%      9,133,693,194    9,429,216,220   -3.13%
   Gemma 3 270M  512x512      29,966,891,601   30,433,454,400   -1.53%     38,160,813,209   38,556,036,711   -1.03%
   the plan's stop rule (a new program costs more cycles or prover gas than the old one on any request): did not fire
-- the pass over every weight matrix in both orders (item 3), with the challenges of each run: matrices, values, values that differ
   Gemma 3 270M  batch8 16x16         73   78,976    0
   Gemma 3 270M  one 16x16            73   78,976    0
   Gemma 3 270M  one 512x512          73   78,976    0
   GPT-2 124M    batch2 512x512       49   65,280    0
   GPT-2 124M    batch8 16x16         49   65,280    0
   GPT-2 124M    one 16x16            49   65,280    0
   GPT-2 124M    one 512x512          49   65,280    0
-- several requests in one run (item 2): the run, and what one request costs in it
   model         run                requests           cycles      per request        gas (PGU)      per request
   GPT-2 124M    one 16x16                 1    3,008,618,984    3,008,618,984    4,223,989,121    4,223,989,121
   GPT-2 124M    batch8 16x16              8    5,304,891,025      663,111,378    6,593,252,486      824,156,561
   GPT-2 124M    one 512x512               1   18,647,821,305   18,647,821,305   21,435,735,219   21,435,735,219
   GPT-2 124M    batch2 512x512            2   34,558,620,423   17,279,310,212   38,746,818,382   19,373,409,191
   Gemma 3 270M  one 16x16                 1    6,493,188,096    6,493,188,096    9,133,693,194    9,133,693,194
   Gemma 3 270M  batch8 16x16              8   11,226,390,825    1,403,298,853   14,308,624,935    1,788,578,117
   Gemma 3 270M  one 512x512               1   29,966,891,601   29,966,891,601   38,160,813,209   38,160,813,209
-- one request of a batch against one request alone (derived): how many times cheaper
   GPT-2 124M    8 requests of 16x16: 4.537 times fewer cycles, 5.125 times less prover gas, per request
   GPT-2 124M    2 requests of 512x512: 1.079 times fewer cycles, 1.106 times less prover gas, per request
   Gemma 3 270M  8 requests of 16x16: 4.627 times fewer cycles, 5.107 times less prover gas, per request
-- the part of a run that does not grow with its requests, F, and what one request adds, m (derived from the two runs of each size; see the top of this script)
   GPT-2 124M    16x16: F = 2,680,580,121 cycles, 89.1 % of one request alone; m = 328,038,863 cycles
                        F = 3,885,522,926 PGU, 92.0 % of one request alone; m = 338,466,195 PGU
                        the regions a run enters once (hash and load of the weights, weight passes, challenges): 2,680,064,912 cycles, 89.1 %
   GPT-2 124M    512x512: F = 2,737,022,187 cycles, 14.7 % of one request alone; m = 15,910,799,118 cycles
                          F = 4,124,652,056 PGU, 19.2 % of one request alone; m = 17,311,083,163 PGU
                          the regions a run enters once (hash and load of the weights, weight passes, challenges): 2,735,634,042 cycles, 14.7 %
   Gemma 3 270M  16x16: F = 5,817,016,278 cycles, 89.6 % of one request alone; m = 676,171,818 cycles
                        F = 8,394,417,231 PGU, 91.9 % of one request alone; m = 739,275,963 PGU
                        the regions a run enters once (hash and load of the weights, weight passes, challenges): 5,816,744,796 cycles, 89.6 %
   GPT-2 124M    a straight line through 16 + 16 and 512 + 512 tokens leaves 2,504,128,587 cycles at no tokens: a lower bound of F, because attention grows faster than the tokens
   Gemma 3 270M  a straight line through 16 + 16 and 512 + 512 tokens leaves 5,735,971,854 cycles at no tokens: a lower bound of F, because attention grows faster than the tokens
-- the cost per request of a batch of N requests of 16 + 16 tokens, F / N + m (derived; N = 1 and 8 measured)
   model                N   cycles per request    PGU per request  against N = 1
   GPT-2 124M           1        3,008,618,984      4,223,989,121       1.00 x (measured)
   GPT-2 124M           2        1,668,328,924      2,281,227,658       1.85 x
   GPT-2 124M           4          998,183,893      1,309,846,926       3.22 x
   GPT-2 124M           8          663,111,378        824,156,561       5.13 x (measured)
   GPT-2 124M      no end          328,038,863        338,466,195      12.48 x
   Gemma 3 270M         1        6,493,188,096      9,133,693,194       1.00 x (measured)
   Gemma 3 270M         2        3,584,679,957      4,936,484,578       1.85 x
   Gemma 3 270M         4        2,130,425,888      2,837,880,271       3.22 x
   Gemma 3 270M         8        1,403,298,853      1,788,578,117       5.11 x (measured)
   Gemma 3 270M    no end          676,171,818        739,275,963      12.35 x
== where the cycles of one request go (measured regions, shares derived); "between the products" is the models' own code: normalisation, requantisation, the tables, the residual stream
-- one request of 16x16 tokens
   part                                             GPT-2 124M   share     Gemma 3 270M   share
   hashing the weights file (SHA-256)              436,195,642  14.50%      930,317,918  14.33%
   loading the weights file                         16,349,390   0.54%       22,823,726   0.35%
   the digest of the hints (Poseidon2)              25,528,651   0.85%       58,689,943   0.90%
   the one pass over every weight matrix         2,170,211,045  72.13%    4,705,091,805  72.46%
   deriving the challenges                          57,308,835   1.90%      158,511,347   2.44%
   taking the hinted values                          5,790,026   0.19%       13,240,442   0.20%
   the sums of the checks                          135,095,853   4.49%      256,412,700   3.95%
   everything between the products                 146,892,247   4.88%      269,642,722   4.15%
   arg-max at the reply positions                    9,649,379   0.32%       50,331,555   0.78%
   the digest of the logits (a test aid)             5,360,974   0.18%       27,962,255   0.43%
   outside the matrix products and their checks, the models' own code: 4.88 % of GPT-2 124M's cycles (tuned at milestone M7), 4.15 % of Gemma 3 270M's (not tuned)
   per position: 4,590,383 cycles for GPT-2 124M, 8,426,335 for Gemma 3 270M, 1.84 times as many, for a model with other sizes: not a comparison of one thing changed
-- one request of 512x512 tokens
   part                                             GPT-2 124M   share     Gemma 3 270M   share
   hashing the weights file (SHA-256)              436,195,642   2.34%      930,317,918   3.10%
   loading the weights file                         16,349,390   0.09%       22,823,726   0.08%
   the digest of the hints (Poseidon2)           1,304,497,717   7.00%    2,121,864,769   7.08%
   the one pass over every weight matrix         2,170,211,998  11.64%    4,705,091,208  15.70%
   deriving the challenges                         112,877,012   0.61%      186,297,176   0.62%
   taking the hinted values                        293,558,066   1.57%      477,454,778   1.59%
   the sums of the checks                        6,943,730,041  37.24%    9,512,116,484  31.74%
   everything between the products               6,889,763,813  36.95%    9,505,289,532  31.72%
   arg-max at the reply positions                  308,778,841   1.66%    1,610,613,377   5.37%
   the digest of the logits (a test aid)           171,544,120   0.92%      894,785,081   2.99%
   outside the matrix products and their checks, the models' own code: 36.95 % of GPT-2 124M's cycles (tuned at milestone M7), 31.72 % of Gemma 3 270M's (not tuned)
   per position: 6,728,285 cycles for GPT-2 124M, 9,282,509 for Gemma 3 270M, 1.38 times as many, for a model with other sizes: not a comparison of one thing changed
== expected proving times on one NVIDIA L40S with M9's configuration R5 (projected: prover gas times the seconds per PGU of the proof of the same model and size at M9 or M10, another machine and another program)
   model         run                       gas (PGU)  s per 10^9 PGU  expected s  per request  M9 or M10, s
   GPT-2 124M    one 16x16             4,223,989,121          98.202         415          415       426.886
   GPT-2 124M    batch8 16x16          6,593,252,486          98.202         647           81       426.886
   GPT-2 124M    one 512x512          21,435,735,219         114.936       2,464        2,464     2,484.701
   GPT-2 124M    batch2 512x512       38,746,818,382         114.936       4,453        2,227     2,484.701
   Gemma 3 270M  one 16x16             9,133,693,194         147.124       1,344        1,344     1,387.265
   Gemma 3 270M  batch8 16x16         14,308,624,935         147.124       2,105          263     1,387.265
   Gemma 3 270M  one 512x512          38,160,813,209         136.278       5,200        5,200     5,254.337
== the list of part B in seconds on the machine (projected and estimated; see print_expected)
      2,700 s  set-up of two checkouts and the patched GPU server (an estimate; the build is cut off at 45 minutes)
         60 s  the smallest proof (an estimate)
      1,814 s  control: the programs of M9 and M10 on 16 + 16 tokens (their times at M9 and M10)
      1,759 s  the programs of M12 on 16 + 16 tokens, the released server
      2,588 s  the same with the patched server, and GPT-2 124M twice more (no change assumed)
      2,753 s  a batch of 8 requests of 16 + 16 tokens, both models
        900 s  the executor: two requests of 512 + 512 tokens of the second model (an estimate)
      7,664 s  the full request, both models
      1,800 s  serving both models with vLLM (an estimate, from the runs of M10)
        780 s  between the proofs: starting each run, verifying, packing (an estimate, 60 s for each of 13 runs)
     22,818 s  in all: 6.34 machine-hours; with a margin of 30 %: 8.24
```

```
$ python3 -I model/m12_stage2.py --touched 38bdb4b9901c96952f06c9a7b9a278425085bedf
== what milestone M12 touched, by area: git diff --numstat 69d6616..38bdb4b9901c96952f06c9a7b9a278425085bedf (derived)
   area                                                  files  lines added   removed
   the check: its code                                       4          292        62
   the check: its tests                                      2           35         1
   the claim                                                 1          356        70
   the two guest programs                                    2          132        83
   the host side, natively                                   8          914        77
   the SP1 side: commands and tests                          8          657       141
   the verifier: its code                                    2          179        39
   the verifier: its tests and the two program files         3          152        10
   the Python side                                           3          118        24
   specifications                                            2          145        22
   the patch to SP1's GPU server                             1          126         0
   scripts                                                  11        1,256        43
   the cost model                                            4          450         5
   tracked test data                                        26          680       549
   records, evidence and the log                             3        2,133         0
   planning                                                  4           79         6
   documents at the top and under docs/                      9          246        17
   in all                                                   93        7,950     1,149
   nothing under SP1: its crates are pinned at =6.10.0 as before; the patch to its GPU server is a file of this repository, applied on the rented machine only
```
