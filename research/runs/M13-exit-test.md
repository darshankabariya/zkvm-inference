# Record of milestone M13: the cost of an inner-product precompile in SP1

**State, 29 Nov 2026: done, on the development machine.** Milestone M13 of `plan/BUILD-PLAN.md` costs one
inner-product operation for SP1 without building it: SP1's precompile path read in its source (section H17 of
`research/evidence/sp1-findings.md`), the sums of the check run through SP1's existing 256-bit multiply-add in SP1's
executor, as a variant that is never the recorded program, and a projection by a script. Nothing was rented,
nothing was proved, no fork of SP1 was built, SP1 stays the pinned crates `=6.10.0`, and neither guest program of
milestone M12 changed.

No security claim is made for anything in this record. `specs/SPEC-0002-checked-matmul.md` is a draft that nobody
has reviewed. Gemma 3 270M is Google's model, released under the Gemma Terms of Use
(https://ai.google.dev/gemma/terms) with the Gemma Prohibited Use Policy; `scripts/m10-setup.sh` downloads it, and
whoever runs that script is bound by both.

Every number below is measured, with its command in the transcript, or derived by a script under `model/`, or
called an estimate or a projection.

## What was found

**SP1's source (H17).** The 256-bit multiply-add is one row of SP1's table `Uint256Ops` a call, 477 columns and 297
constraints, beside the `ecall`'s row: 10.555 PGU a call before the instructions around it (derived). Its events stay
in the shard that made them, so a call pays no `Global` row and its words are not counted again when an instruction
touches them next. A new table needs a fork of SP1's executor and core machine, a new map of recursion keys (the
release's holds 185,862, which the release's verifier file also states and the clusters of tables give: counted and
derived) and the verifier's root; SP1 counts a fixed number of rows for each call of a table; SP1's GPU prover needs no
CUDA for a new table, since it traces every core table but one on the CPU.

**Where this differs from the plan's reading.** (1) The extra rows for a word that a system call touched apply to
deferred calls, and there in the sharding and not in the gas model, not to this retained one. (2) `sp1-verifier`'s
verifier of compressed proofs reads its root from `vk-artifacts/verifier_vks.bin`; `src/lib.rs`, 21 to 28, holds the
same root for Groth16 and PLONK. (3) Not every table of the core machine has a user twin: 22 of the 72 have none;
every table that receives a call has one, but for the two that exist only for mode `mprotect`, and a twin is needed
only for that mode, which the release's map of keys is built without. And beside the plan: SP1's guide to adding a precompile is not the code of 6.10.0, and a call
has a fixed number of rows. The plan's count of keys was right.

**SP1's 256-bit multiply-add in place of the sums** (section 3; one run each, measured; ratios derived):

| | GPT-2 124M, 16 + 16 | GPT-2 124M, 512 + 512 | Gemma 3 270M, 16 + 16 | Gemma 3 270M, 512 + 512 |
|---|---|---|---|---|
| Cycles over the program of M12 | 0.723 times | 0.856 times | 0.721 times | 0.847 times |
| Prover gas over the program of M12 | 1.059 times | 1.110 times | 1.059 times | 1.087 times |
| Prover gas of the variant (PGU) | 4,471,917,109 | 23,801,167,813 | 9,670,087,275 | 41,485,868,718 |
| Calls of the operation, one a multiply-accumulate | 130,398,736 | 489,542,912 | 281,170,176 | 761,274,368 |

Every sum is the loop's: a self-test build, which makes each sum both ways and stops at the first that differs, ran
to the end on all four requests and accepted them. Fewer cycles, more gas: in the pass and the sums of the products
with a weight matrix a term takes 11 instructions where the loop takes 17.5 to 18 (11.4 to 14.2 in the attention
checks), and the call's two rows, 10.555 PGU, with the 10 other instructions, 6.764, come to 17.319 PGU a term
against the loop's 16.267 (derived from the programs' disassembly, section 4, and SP1's tables).

**A dedicated inner-product table, projected** (section 5; `python3 -I model/m13_precompile.py`):

| The full request, 512 + 512 tokens | GPT-2 124M | Gemma 3 270M |
|---|---|---|
| Prover gas of the program of M12 (measured) | 21,435,735,219 PGU | 38,160,813,209 PGU |
| With a dedicated table (projected) | 14.68 to 18.28 x 10^9 PGU: 1.17 to 1.46 times less | 27.68 to 33.28 x 10^9 PGU: 1.15 to 1.38 times less |
| The ceiling: sums that cost nothing | 1.62 times less gas with every row of memory kept (projected); 1.96 times fewer cycles (derived) | 1.51 times less gas (projected); 1.90 times fewer cycles (derived) |
| The lower bound if a table also incurred the gas the method leaves unexplained in the variant (projected) | 1.35 times less | 1.28 times less |
| Proving time at the rate of M12's third machine (projected) | 1,689 to 2,103 s, against 2,466.357 s measured | 3,148 to 3,785 s, against 4,340.115 s |
| Multiple of serving cost on that machine (projected) | 6.38 x 10^4 to 7.95 x 10^4, against 9.32 x 10^4 | 8.05 x 10^4 to 9.68 x 10^4, against 1.11 x 10^5 |

The range runs from a row a term as wide as SP1's 256-bit table, with 8 terms a call, to a row of the arithmetic alone
in limbs of 8 bits, as SP1's 256-bit table has them, with its three reads of a word, with 64 terms a call. **The main
assumption**: the table's rows are all that change, every row of memory of the recorded run stays, and proving time
follows prover gas at that machine's rate; milestone M10 found that gas did not predict time across programs. The same
method, given the variant's own loops, predicts the variant's measured gas within 1.0 % and 1.1 % on the short
requests and 5.3 % and 5.2 % on the full ones, but of the variant's change against the recorded run it explains 83 %
and 81 % on the short requests and only 50 % and 38 % on the full ones. The likely rest, a reading: the variant reads
four words a pair of challenges where the loop reads two, and a call reads or writes 20 words where the loop's term
reads 3, while SP1's gas model counts a word again in each chunk of 2^27 memory entries (`sp1-core-executor`,
`src/opts.rs`, 23 to 35). Both would be the variant's own; if a table incurred as much again, the lower bound would be 1.35
and 1.28 times.

**What a fork takes**: `docs/02-designs.md`, "From design 2 to design 3": SP1's executor, core machine, map of
recursion keys and verifier, this repository's workspaces, both programs and keys; about 6.5 to 10.5 days on the
laptop and 3 to 4 GPU-hours (estimates). Proofs made with it verify only with the fork's verifier.

## The question

**Build the inner-product table in a fork of SP1, or not?** Written down here and in `plan/DECISIONS.md`, P-11.
**Decided on 29 Nov 2026, after this record: not now** (`plan/DECISIONS.md`, D-020, which settled
P-11; the README states the projection's best case only). The figures it was decided on:

- On the full request, 1.17 to 1.46 times less prover gas for GPT-2 124M and 1.15 to 1.38 times for Gemma 3 270M
  (projected); at most about 1.62 and 1.51 times with every row of memory kept (projected). The bar set when M13
  was planned, at least 1.3 times on the full request of one model, is met at the lower bound of the projection for both
  models, and still for GPT-2 124M (1.35) but not for Gemma 3 270M (1.28) if a table incurred the gas the method leaves
  unexplained in the variant; it is not met at the upper bound.
- In proving time on M12's third machine: 1,689 to 2,103 s and 3,148 to 3,785 s against 2,466.357 s and 4,340.115 s;
  as multiples of serving cost there, 6.38 x 10^4 to 7.95 x 10^4 and 8.05 x 10^4 to 9.68 x 10^4 against 9.32 x 10^4
  and 1.11 x 10^5 (projected). The question's target is 10^3 to 10^4: the table alone does not reach it.
- What it costs: about 6.5 to 10.5 days and 3 to 4 GPU-hours (estimates); a fork of SP1 that this repository keeps,
  whose verifier alone accepts its proofs; a reviewer for the table's constraints; and the README's sentence that
  the project changes nothing in SP1's zkVM, proof system and verifier would no longer hold for those proofs.
- What else could take the same work, for comparison: the models' own code between the products is 36.95 % and
  31.72 % of the cycles of the full requests and needs no fork (`python3 -I model/m12_stage2.py`); nothing was
  estimated for it here.
- SP1's own 256-bit multiply-add is not a substitute: it costs 1.110 and 1.087 times the prover gas (gas measured,
  ratios derived).

M13 changes no program, so the release `v0.1.0`, which carries M12's proofs, is as it was; when to make it is
`plan/DECISIONS.md`, P-10.

## What the exit test asks, and where it is shown

| The exit test of M13 (`plan/BUILD-PLAN.md`) | Where |
|---|---|
| H17 written, each fact with file and line; where it disagrees with the plan's reading, the disagreement stated | `research/evidence/sp1-findings.md`, H17; section 2; "What was found" above |
| The 256-bit variant measured on both models and both requests, and the test that it gives every sum of the loop | section 3: the four requests, the self-test on each, the guests' tests on the synthetic models; `cargo test -p intgpt2-check --features sums-uint256-selftest` |
| `model/m13_precompile.py` prints the projection for both models with its assumptions; its tests in the quick suite | section 5; `tests/m13/test_m13_precompile.py`, step 9 of `scripts/test-all.sh` |
| The README's Stage 3, `plan/ROADMAP.md`, `docs/02-designs.md` and `RESULTS.md` updated; `public.py --check` and `figures.py --check` pass | those files; step 1 of the quick suite (section 6) |
| Both programs and their keys unchanged; the release's proofs verify with `main`'s verifiers | sections 1, 3 and 6 |
| No fork built, nothing rented, SP1 unchanged | this record: every build used the pinned crates; nothing was built or run from `attachments/raw/` |
| The quick suite in a fresh clone; two independent reviews in fresh clones | section 7; "Independent review" |
| Recorded here and in `research/log.md`; a pull request | this file; `research/log.md`, entry of 29 Nov 2026 on M13 |

**Incidents.** (1) A first run of `scripts/m13-runs.sh` measured a variant that cleared a 256-bit buffer before every
call; it was stopped, the variant changed, and the whole run made again (section 3). (2) Two tests of the memory
guard of M5 (`tests/m5/test_scripts.py`) failed in the quick suite on this machine: their child process filled
1,200 MiB with one byte repeated, which macOS's memory compressor kept below the guard's limit of 1 GiB resident, so
the guard rightly let it run. They passed at the baseline earlier the same night. The child now fills its memory
with random bytes, which do not compress, and the tests pass; nothing of `scripts/m5-guard.sh` changed.

## Independent review

Two independent reviews read this, each in a fresh clone, at commit `8a62463`, again at `54bf009`, and the first once more at `4f9bc48`: one the numbers and
the method, one the claims, SP1's sources and the rules of `CLAUDE.md`. Neither changed a file. The first recomputed
every printed figure (the gas of a call, the count of shapes, the twelve ratios, the loops' costs, both projections,
the times and the multiples) and found them right; the second checked about 35 citations of SP1's source with their
quotations, found both programs and the release untouched, and no rule broken. What they found, and what was done
(the first reading, then the second):

| Found | Done |
|---|---|
| The lower bound used limbs of 16 bits; a product of two reaches 2^32, past SP1's field of about 2^31, and SP1's own 256-bit table uses limbs of 8 bits | the lower bound is now in limbs of 8 bits, with the reads of a word and its bytes: 2.466 PGU a term where it was 1.576; the full requests' ranges became 1.17 to 1.45 and 1.15 to 1.37 times less gas (were 1.17 to 1.50 and 1.15 to 1.41), every document with them |
| "Within 5.3 %" hid that the method explains only 50 % and 38 % of the variant's change in gas on the full requests (83 % and 81 % on the short) | the script prints it, and the pessimistic lower bound, 1.34 and 1.28 times, if a table incurred the unexplained part too; "The question" says the 1.3 bar then holds for GPT-2 124M only |
| A likely cause of that rest was missing: SP1's gas model counts a word again in each chunk of 2^27 memory entries, not in a proving shard | added to `docs/02-designs.md` and `docs/05-open-questions.md`, as a reading; H4 and H16 had the chunk, and H17 has a row on it since the second reading |
| The ceiling in gas, 1.62 and 1.51, rests on every row of memory staying, and was graded derived | graded projected, with that condition, everywhere; the ceiling in cycles stays derived |
| A false sentence: "the call's two rows cost more than the loop's instructions" (10.555 against 16.267 PGU) | the two rows and the 10 other instructions, 6.764, come to 17.319 PGU against 16.267; the script prints the split |
| "11 instructions and 17.3 to 17.4 PGU" held for the pass and the weight-matrix sums only | qualified, with 11.4 to 14.2 instructions and 17.5 to 19.6 PGU in the attention checks |
| H17 gave the wrong reason why three hash tables have no user twin: their calls are received by control tables that do have twins; a twin is needed only for mode `mprotect`, which the release's map is built without | corrected in H17, the record, the log, the plan and the roadmap |
| `src/vm/chip_complexity.json` was listed among the cost files; no `.rs` file of SP1 6.10.0 reads it | dropped from the list; H17 says it is unused |
| The extra count of a deferred call's words holds in the sharding, not in the gas model | qualified in H17, `docs/02-designs.md` and `docs/05-open-questions.md` |
| The plan files listed "a fixed number of rows a call" as the third correction of the plan's reading; the plan gave no unit for its 1.3 to 1.7 | the plan files list the user twins, the rows beside them; "1.3 to 1.7 gave no unit" |
| `docs/02-designs.md` stated "a call takes a fixed number of terms" without H17's hedge | "unless the fork also changes how SP1 counts the rows of a call; the projection assumes the first" |
| The self-test's coverage was overstated in SPEC-0002 and `RESULTS.md`: in the guest the pass is compared as field elements, its integers only natively | said so in both |
| Grades of "1.110 and 1.087 times the prover gas (measured)"; a line rounded "1.0 %" where Gemma's is 1.1 %; a reference to a section that did not exist yet; a test comment citing the wrong place | gas measured, ratios derived; "1.0 % and 1.1 %"; this section; the comment cites "Incidents" |
| Noted, no change: the script charged attention terms at the cost of a weight-matrix sum (equal today) | it now charges each kind at its own cost; the figures did not change |
| Noted, no change: the running sum's steps are charged as terms of a call of 64 (each step is one term, reduced at once); as loop instructions the lower bound would be about 1 % lower, the review's estimate | stated here |
| Noted, no change: the README's Stage 4 line was reworded, which the plan did not ask for (its old text pointed at Stage 3's) | stated in the pull request |
| Second reading, at `54bf009`: a read of a word with its bytes is 17 columns (`MemoryAccessColsU8` holds 9 and the 4 low bytes; the high bytes are expressions), not 21 | 17; the lower bound became 2.277 PGU a term, the full requests' ranges 1.17 to 1.46 and 1.15 to 1.38 times less gas, the pessimistic lower bound 1.35 and 1.28, the times 1,689 to 2,103 s and 3,148 to 3,785 s, the multiples 6.38 x 10^4 to 7.95 x 10^4 and 8.05 x 10^4 to 9.68 x 10^4, every document with them |
| Second reading: the record said the chunk reading was added to H17, where it was not; two names of tables were wrong (`Sha256ExtendControlUser`, `Sha256CompressControlUser`); "every table that receives a call has a twin" is false for `Mprotect` and `SigReturn`, which exist only for mode `mprotect` | a row of H17 cites `src/opts.rs`, 23 to 35, and `sp1-prover`'s `src/worker/prover/execute.rs`, 184 to 190; the names corrected; the sentence narrowed in H17 and here |
| Second reading: every other figure, grade and correction of the first checked by both and found right | none |
| Third reading, at `4f9bc48`, the review of the numbers alone: every figure of the documents against the script, no superseded value left outside this table, `model/public.py --check` and `model/figures.py --check` | nothing to fix |

## How to read it

- Lines starting with `$` are commands, typed at the root of the repository; what follows is their output. The
  laptop's paths are replaced (`scrub` in `scripts/env.sh`) where a script prints them; the lines of cargo that name
  the laptop's folders are left out.
- `out/m13/` (ignored by git) holds the whole output of every command quoted here.

## Transcript

### 1. The baseline, before anything was changed

The commit of `main` at the merge of the plan of M13 (pull request #26), on the branch `m13-stage3-costing-2026-11-29`
before its first change. The development machine: Apple M4 Pro, 14 cores, 24 GiB of memory, macOS 15.6.1; rustc and
cargo 1.100.0; `cargo-prove sp1 (d83ed91 2026-10-23T15:22:23.918277000Z)`; Python 3.14.7.

**The quick suite** (the steps and the end of the output; the whole of it is `out/m13/baseline-quick.txt`):

```
$ git rev-parse HEAD
042ad5b22e1012e850b03f4b7bccd446836409cb
$ git status --short | wc -l
0
$ scripts/test-all.sh --quick
=== 1/18 cost model scripts run (model/model.py, designs.py, m0_sp1.py, m1_products.py, m1_runs.py, m2_guest.py, m3_bounds.py, m3_checked.py, m4_tamper.py, m5_proof.py, serving.py, m7_guest.py, m10_gemma3.py, m10_touched.py, m12_stage2.py); the figures of README.md and INTEGRATION.md are those of the records (model/public.py --check), and the four figures of README.md are what model/figures.py draws from them
=== 2/18 packed kernel equals the plain loop (model/kernels)
=== 3/18 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
=== 4/18 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
=== 5/18 integer GPT-2 and integer Gemma 3, Python: primitives against the test vectors, synthetic models against plain integers; the check of the matrix products a second time in Python, on the synthetic models (convert/tests)
=== 6/18 integer GPT-2 and integer Gemma 3, Rust: the same vectors and synthetic models, the claim encoding, the native reference of a request, the check of the matrix products and the witness, and the native side of the tamper cases with a sweep over every hint of a request (crates/model, gemma3, claim, check, host), first with overflow checks, then optimised
=== 7/18 crates/model, crates/gemma3 and crates/check have no floating point and compile for SP1's guest target
=== 8/18 the guest in SP1's executor, in mode plain and in mode checked, equals the native forward pass on the synthetic models; claims and hints it must refuse; the tamper cases, each refused for its reason; the guest program holds no path of this machine and is the one the verifier accepts proofs of; its inner loops can be read; the command prove with SP1's mock prover (crates/sp1, crates/guest)
=== 9/18 the verifier on files that are no proofs and on forged ones, and its comparison of claims; the scripts of milestone M5 on made-up input; model/m5_proof.py on made-up lines; model/m12_proofs.py on a made-up record; model/serving.py on made-up lines and the serving scripts (crates/verifier, tests/m5, tests/serving)
=== 10/18 full-size M0 exit test: skipped (--quick)
=== 11/18 M1 exit test on GPT-2 124M: skipped (--quick)
=== 12/18 M2 exit test, GPT-2 124M in the guest, mode plain: skipped (--quick)
=== 13/18 M3 exit test, GPT-2 124M in the guest, mode checked: skipped (--quick)
=== 14/18 M4 exit test, the tamper cases on GPT-2 124M in the guest: skipped (--quick)
=== 15/18 M5 exit test, part A, real proofs with SP1's CPU prover: skipped (--quick)
=== 16/18 M7 exit test, GPT-2 124M in the guest with the program of M7: skipped (--quick)
=== 17/18 M10 exit test, part A, the integer Gemma 3 270M: skipped (--quick)
=== 18/18 M12 exit test, part A, the new pass and several requests in one proof: skipped (--quick)
wall time of this script: 309 s
ALL TESTS PASSED
EXIT 0
```

**The two guest programs and their tests; the release's two proofs** (the whole output is
`out/m13/baseline-programs-release.txt`). The two `PROGRAM` lines and the two `program.txt` files are those of the
record of M12 (`M12-exit-test.md`, "The two guest programs of M12"); `crates/sp1/tests/program.rs` and
`crates/sp1/tests/gemma3.rs` hold the builds to them. The release's two files are in the ignored
`out/release-v0.1.0/`, and `scripts/verify-release.sh` verifies them with the verifiers of this commit:

```
$ crates/sp1/target/release/intgpt2-sp1 program
PROGRAM bytes=206464 sha256=7a0edb4884947c4f130abf306d0d6824838587b7113274ca730d7afe5b2b08ae
$ crates/sp1/target/release/intgpt2-sp1 program --arch gemma3
PROGRAM bytes=223344 sha256=452ebb60747c0d6c26af8822b7df122c86e9073560834ae8d6f6898621e420db
$ grep -E '^(elf_sha256|vkey_bytes32)' crates/verifier/program.txt crates/verifier-gemma3/program.txt
crates/verifier/program.txt:elf_sha256 7a0edb4884947c4f130abf306d0d6824838587b7113274ca730d7afe5b2b08ae
crates/verifier/program.txt:vkey_bytes32 0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82
crates/verifier-gemma3/program.txt:elf_sha256 452ebb60747c0d6c26af8822b7df122c86e9073560834ae8d6f6898621e420db
crates/verifier-gemma3/program.txt:vkey_bytes32 0x006ff692da2f58b3aa0599fff3a8b2e7a315734b055e694649bb6ab498cf61e3
$ (cd crates/sp1 && cargo test --release --test program)
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.83s
$ (cd crates/sp1 && cargo test --release --test gemma3)
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.83s
$ scripts/verify-release.sh
...
M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED
...
M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED
BOTH PROOFS VERIFIED, 10 CHANGED CASES REFUSED FOR EACH
EXIT 0
```

### 2. Section H17: SP1's source read, with the files and their SHA-256

What was read is written up in `research/evidence/sp1-findings.md`, section H17, each fact with its file and
lines. Nothing of SP1 was built or run for it. The files read, by the first 16 hexadecimal digits of their SHA-256
(the whole list is `out/m13/h17-sha256.txt`); `R/` is cargo's registry folder of the crates of 6.10.0, `clone:` the
copy of tag `v6.10.0` under the ignored `attachments/raw/sp1-src/`, which was read and not built:

```
43e531b6cf057185  sp1-zkvm-6.10.0/src/syscalls/uint256_ops.rs
4a771988b6f28c18  sp1-core-executor-6.10.0/src/vm/syscall/uint256_ops.rs
2adfb2e35f3737ba  sp1-core-executor-6.10.0/src/vm/gas.rs
87020eee5296b9a4  sp1-core-executor-6.10.0/src/estimating.rs
2a43d83326742f7c  sp1-core-executor-6.10.0/src/splicing.rs
4cce629864a588f8  sp1-core-executor-6.10.0/src/vm/shapes.rs
2dd94ae5d24f17bf  sp1-core-executor-6.10.0/src/syscall_code.rs
863e58daac35efeb  sp1-core-executor-6.10.0/src/opts.rs
04e97b5e65fbd2ed  sp1-core-executor-6.10.0/src/air.rs
c936ecba7b31aa05  sp1-core-machine-6.10.0/src/syscall/precompiles/uint256_ops/air.rs
b6b3cc360bd3817f  sp1-core-machine-6.10.0/src/riscv/mod.rs
6f3337f9ed95238d  sp1-core-machine-6.10.0/src/syscall/precompiles/README.md
ebdf368f975ce3d5  sp1-prover-6.10.0/src/shapes.rs
eb6c5c833f95a94f  sp1-prover-6.10.0/src/recursion.rs
24cd296179e34905  sp1-prover-6.10.0/src/vk_map.bin
e6a0ac1e5a757d3c  sp1-verifier-6.10.0/src/lib.rs
6cde858fd4678b4f  sp1-verifier-6.10.0/src/recursion_vks.rs
fd37c2c263319f80  sp1-verifier-6.10.0/src/compressed/internal.rs
5842a30c4ac86a63  sp1-verifier-6.10.0/vk-artifacts/verifier_vks.bin
83c0bea67b6028e4  clone: sp1-gpu/crates/tracegen/src/lib.rs
e5dc6c9deebb28ac  clone: sp1-gpu/crates/tracegen/src/riscv/mod.rs
b790db8b02755186  clone: sp1-gpu/crates/zerocheck/src/prover.rs
72906d9bb1ee6b4b  clone: sp1-gpu/crates/perf/src/bin/vk_gen.rs
2b4f3a758a545faa  clone: crates/prover/scripts/build_recursion_vks.rs
```

The copy and the registry hold the same files (compared byte for byte with `cmp`; `out/m13/h17-clone-vs-registry.txt`):

```
same: clone crates/core/executor/src/vm/gas.rs = registry sp1-core-executor-6.10.0/src/vm/gas.rs
same: clone crates/core/executor/src/estimating.rs = registry sp1-core-executor-6.10.0/src/estimating.rs
same: clone crates/core/executor/src/vm/syscall/uint256_ops.rs = registry sp1-core-executor-6.10.0/src/vm/syscall/uint256_ops.rs
same: clone crates/core/machine/src/riscv/mod.rs = registry sp1-core-machine-6.10.0/src/riscv/mod.rs
same: clone crates/core/machine/src/syscall/precompiles/uint256_ops/air.rs = registry sp1-core-machine-6.10.0/src/syscall/precompiles/uint256_ops/air.rs
same: clone crates/prover/src/shapes.rs = registry sp1-prover-6.10.0/src/shapes.rs
same: clone crates/prover/src/vk_map.bin = registry sp1-prover-6.10.0/src/vk_map.bin
same: clone crates/verifier/src/compressed/internal.rs = registry sp1-verifier-6.10.0/src/compressed/internal.rs
same: clone crates/verifier/vk-artifacts/verifier_vks.bin = registry sp1-verifier-6.10.0/vk-artifacts/verifier_vks.bin
same: clone crates/zkvm/entrypoint/src/syscalls/uint256_ops.rs = registry sp1-zkvm-6.10.0/src/syscalls/uint256_ops.rs
```

SP1's guide to adding a precompile against the code of 6.10.0 (`out/m13/h17-guide-names.txt`): the names the guide
uses, counted in the `.rs` files of `sp1-core-executor`, `sp1-core-machine`, `sp1-zkvm` and `sp1-prover` 6.10.0 (the
one file for `num_extra_cycles` holds it in code that is commented out, `src/syscall/instructions/mod.rs`, 131 and 143):

```
default_syscall_map: in the guide 3 times; in a .rs file of sp1-core-executor, sp1-core-machine, sp1-zkvm, sp1-prover 6.10.0: 0 files
num_extra_cycles: in the guide 1 times; in a .rs file of sp1-core-executor, sp1-core-machine, sp1-zkvm, sp1-prover 6.10.0: 1 files
estimate_area: in the guide 3 times; in a .rs file of sp1-core-executor, sp1-core-machine, sp1-zkvm, sp1-prover 6.10.0: 0 files
impl Syscall for: in the guide 1 times; in a .rs file of sp1-core-executor, sp1-core-machine, sp1-zkvm, sp1-prover 6.10.0: 0 files
```

The figures that follow from the reading, by `model/m13_precompile.py` (`R` stands for cargo's registry folder):

```
$ python3 -I model/m13_precompile.py --sp1 R
== SP1 6.10.0, as read in its source (research/evidence/sp1-findings.md, section H17); derived
   one call of the 256-bit multiply-add: a row of Uint256Ops (477 columns, 297 constraints) and the ecall's row of SyscallInstrs (65, 93): 10.555 PGU, before the instructions that write its operands
   a word of memory a shard meets for the first time: one row of MemoryLocal and two of Global, 502 elements, 10.168 PGU
   recursion shapes: 5,808 combinations of the normalize parameters (33 preprocessed multiples) for each of 32 clusters of tables, and 6 more: 185,862
   with one table more, retained in its shard and a precompile cluster of its own as the 256-bit one is: 34 clusters, 197,478 shapes, 11,616 more
   counted: sp1-prover-6.10.0/src/vk_map.bin, 7,434,488 bytes, 185,862 keys, their indices 0 to 185,861, each once
   counted: sp1-prover-6.10.0/src/vk_map_dummy.bin, 400,008 bytes, 10,000 keys, their indices 0 to 9,999, each once
   counted: sp1-verifier-6.10.0/vk-artifacts/verifier_vks.bin, the root 17c28774 6625d35b 1801ca19 50814b09 4602dfd6 7919b4a1 2e6481a0 57f25352, key checks 1, 185,862 keys
   the release's map, the verifier's count and the shapes of the clusters agree: 185,862
```

The count of tables with and without a user twin (22 of the 72 of `RiscvAir` have none) was made by reading the
variants of the enum (`sp1-core-machine-6.10.0/src/riscv/mod.rs`, 97 to 342) with a one-off command,
not a script of the repository: 122 variants, 72 without the suffix `User`, and these 22 with no twin: `Program`,
`InstructionDecode`, `InstructionFetch`, `TrapExec`, `TrapMem`, `ByteLookup`, `RangeLookup`, `MemoryGlobalInit`,
`MemoryGlobalFinal`, `PageProtGlobalInit`, `PageProtGlobalFinal`, `MemoryLocal`, `MemoryBump`, `PageProt`,
`PageProtLocal`, `StateBump`, `Global`, `Sha256Extend`, `Sha256Compress`, `KeccakP`, `Mprotect`, `SigReturn`.

### 3. The variant in SP1's executor: `scripts/m13-runs.sh`

The whole output of `scripts/m13-runs.sh`, run once for both models and both requests on the development machine,
in 3,007 s; it ended with exit code 0. The tree it ran in was commit `52e30ef` with the change of commit `0b2fc05`
not yet committed (its `git status` below): the variant passes the high 256 bits of each call to a place that the
caller keeps for the whole sum. Rebuilt from commit `0b2fc05` alone, the three builds give the same programs, byte
for byte (after the transcript).

**A first try was stopped.** The run before this one, from commit `52e30ef` as committed, built a variant whose
loop cleared a buffer of 256 bits before every call of the operation: 15 instructions a term, four of them stores
that a call does not need. That measured the code of this repository and not SP1's operation, so the run
was stopped after the first request of the recorded program and the variant changed (commit `0b2fc05`, 11
instructions a term). The first try's output is kept outside git (`out/m13/m13-runs-first-try.txt`); none of its
figures is used.

```
    Finished `release` profile [optimized] target(s) in 0.02s

## 1. The recorded programs of this tree, before
$ (cd crates/sp1 && INTGPT2_GUEST_FEATURES= INTGEMMA3_GUEST_FEATURES= cargo build --release 2>&1 | grep -E '^(error|    Finished)')
    Finished `release` profile [optimized] target(s) in 40.09s
$ crates/sp1/target/release/intgpt2-sp1 program | tee out/m13/variant/recorded-gpt2-before.txt
PROGRAM bytes=206464 sha256=7a0edb4884947c4f130abf306d0d6824838587b7113274ca730d7afe5b2b08ae
$ crates/sp1/target/release/intgpt2-sp1 program --arch gemma3 | tee out/m13/variant/recorded-gemma3-before.txt
PROGRAM bytes=223344 sha256=452ebb60747c0d6c26af8822b7df122c86e9073560834ae8d6f6898621e420db
$ git rev-parse HEAD
52e30efcb4d0ba1518bb743e158e7d6a8d425c61
$ git status --short | head -20
 M crates/check/src/wide.rs
 M crates/guest-gemma3/src/main.rs
 M crates/guest/src/main.rs
 M model/m13_precompile.py

## 2. The self-test: both guests with the feature sums-uint256-selftest, every sum by SP1's 256-bit multiply-add and by the loop, required equal
$ (cd crates/sp1 && INTGPT2_GUEST_FEATURES=sums-uint256-selftest INTGEMMA3_GUEST_FEATURES=sums-uint256-selftest cargo build --release 2>&1 | grep -E '^(error|    Finished)')
    Finished `release` profile [optimized] target(s) in 41.84s
$ cp crates/sp1/target/release/intgpt2-sp1 out/m13/variant/intgpt2-sp1-selftest
$ out/m13/variant/intgpt2-sp1-selftest program
PROGRAM bytes=217392 sha256=fb9e8d3ad1dfa255c385eccc88cf9f6ec3be1cad8517933b008063e99a4d063b
$ out/m13/variant/intgpt2-sp1-selftest program --arch gemma3
PROGRAM bytes=232288 sha256=69b5834dcb1ae995985421abdfcd9683ea801ad206b1f970b73f84707923f9f6

## 2. The self-test on the synthetic models: the tests of the guests, in SP1's executor
$ (cd crates/sp1 && INTGPT2_GUEST_FEATURES=sums-uint256-selftest INTGEMMA3_GUEST_FEATURES=sums-uint256-selftest cargo test --release --no-fail-fast --test guest --test tamper --test batch 2>&1 | grep -E '^test result|^test .*FAILED|panicked')
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.28s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.90s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.09s
$ (cd crates/sp1 && INTGPT2_GUEST_FEATURES=sums-uint256-selftest INTGEMMA3_GUEST_FEATURES=sums-uint256-selftest cargo test --release --no-fail-fast --test gemma3 -- both_modes each_guest every_tamper a_seeded the_inputs 2>&1 | grep -E '^test result|^test .*FAILED|panicked')
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out; finished in 7.31s

## 3. The variant: both guests with the feature sums-uint256, every sum by SP1's 256-bit multiply-add
$ (cd crates/sp1 && INTGPT2_GUEST_FEATURES=sums-uint256 INTGEMMA3_GUEST_FEATURES=sums-uint256 cargo build --release 2>&1 | grep -E '^(error|    Finished)')
    Finished `release` profile [optimized] target(s) in 36.67s
$ cp crates/sp1/target/release/intgpt2-sp1 out/m13/variant/intgpt2-sp1-sums-uint256
$ cp crates/guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/intgpt2-guest out/m13/variant/intgpt2-guest-sums-uint256
$ cp crates/guest-gemma3/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/intgemma3-guest out/m13/variant/intgemma3-guest-sums-uint256
$ shasum -a 256 out/m13/variant/intgpt2-guest-sums-uint256 out/m13/variant/intgemma3-guest-sums-uint256
7315f36536606f7d71c9e21835dc163b81390119f0c8db65716cbdd4be2591f5  out/m13/variant/intgpt2-guest-sums-uint256
754cbc436403c46aedccb39cc948028e36d69570853e36823e16d2da43aea520  out/m13/variant/intgemma3-guest-sums-uint256
$ out/m13/variant/intgpt2-sp1-sums-uint256 program
PROGRAM bytes=211880 sha256=7315f36536606f7d71c9e21835dc163b81390119f0c8db65716cbdd4be2591f5
$ out/m13/variant/intgpt2-sp1-sums-uint256 program --arch gemma3
PROGRAM bytes=226504 sha256=754cbc436403c46aedccb39cc948028e36d69570853e36823e16d2da43aea520

## 3. The variant on the synthetic models: the tests of the guests, in SP1's executor
$ (cd crates/sp1 && INTGPT2_GUEST_FEATURES=sums-uint256 INTGEMMA3_GUEST_FEATURES=sums-uint256 cargo test --release --no-fail-fast --test guest --test tamper --test batch 2>&1 | grep -E '^test result|^test .*FAILED|panicked')
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.94s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.76s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.52s
$ (cd crates/sp1 && INTGPT2_GUEST_FEATURES=sums-uint256 INTGEMMA3_GUEST_FEATURES=sums-uint256 cargo test --release --no-fail-fast --test gemma3 -- both_modes each_guest every_tamper a_seeded the_inputs 2>&1 | grep -E '^test result|^test .*FAILED|panicked')
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out; finished in 6.51s

## 4. The recorded programs built again: their PROGRAM lines must be those of step 1 and of the program.txt files
$ (cd crates/sp1 && INTGPT2_GUEST_FEATURES= INTGEMMA3_GUEST_FEATURES= cargo build --release 2>&1 | grep -E '^(error|    Finished)')
    Finished `release` profile [optimized] target(s) in 37.36s
$ crates/sp1/target/release/intgpt2-sp1 program | tee out/m13/variant/recorded-gpt2-after.txt
PROGRAM bytes=206464 sha256=7a0edb4884947c4f130abf306d0d6824838587b7113274ca730d7afe5b2b08ae
$ crates/sp1/target/release/intgpt2-sp1 program --arch gemma3 | tee out/m13/variant/recorded-gemma3-after.txt
PROGRAM bytes=223344 sha256=452ebb60747c0d6c26af8822b7df122c86e9073560834ae8d6f6898621e420db
IDENTICAL: both recorded programs are built again, and they are the programs of the program.txt files
$ (cd crates/sp1 && cargo test --release --test program --test gemma3 2>&1 | grep -E '^test result|^test .*FAILED|panicked')
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.06s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.03s

## 5. The hints of gpt2, 16x16: tests/requests/gpt2-16x16.txt
$ target/release/intgpt2 witness --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --out out/m13/hints-gpt2-16x16.bin
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 16 reply 16 logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb values 804112
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
reply is the greedy reply: yes
intgpt2 witness: 32 positions, 14 threads, 0.54 s (weights file read before the clock started; writing out/m13/hints-gpt2-16x16.bin included)

## Mode checked, gpt2-recorded-16x16: tests/requests/gpt2-16x16.txt
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --mode checked --hints out/m13/hints-gpt2-16x16.bin
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
native check of the hints, as the guest makes it:
hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
CHECKED hints=3829264 challenges=147025 weight_pass=123532032 linear_rows=5534992 attention=1331712
guest: exit code 0, 226 bytes of public values
guest standard error: hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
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
RESULT execute mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=3008618984 gas=4223989121 wall_s=30.229 checks_passed=5 requests=1
       32.04 real        58.45 user         4.83 sys
          5336137728  maximum resident set size
          7477909600  peak memory footprint

## Mode checked, gpt2-selftest-16x16: tests/requests/gpt2-16x16.txt
$ out/m13/variant/intgpt2-sp1-selftest execute --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --mode checked --hints out/m13/hints-gpt2-16x16.bin
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
native check of the hints, as the guest makes it:
hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
CHECKED hints=3829264 challenges=147025 weight_pass=123532032 linear_rows=5534992 attention=1331712
guest: exit code 0, 226 bytes of public values
guest standard error: hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
check: public values are the claim as given: 194 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 16 tokens
check: digest of the logits equals native: 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466; the native logits have the sha256 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
check: the logits of the native run with hinted products are those of the native run: sha256 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
REGION argmax cycles=9649377 calls=1
REGION challenges-1-attn cycles=10758982 calls=12
REGION challenges-2-scores cycles=1842049 calls=144
REGION challenges-3-mix cycles=3634847 calls=144
REGION challenges-4-proj cycles=3589224 calls=12
REGION challenges-5-fc cycles=14344296 calls=12
REGION challenges-6-mlp-proj cycles=3589060 calls=12
REGION challenges-7-head cycles=19551488 calls=1
REGION commit cycles=1153 calls=1
REGION derive-seed cycles=6608 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=4014550301 calls=1
REGION hash-hints cycles=25528651 calls=1
REGION hash-weights cycles=436195623 calls=1
REGION load-weights cycles=16349361 calls=1
REGION logits-digest cycles=5360974 calls=1
REGION other-after-1-attn cycles=23401003 calls=36
REGION other-after-2-scores cycles=2576582 calls=432
REGION other-after-3-mix cycles=10259248 calls=432
REGION other-after-4-proj cycles=21161063 calls=36
REGION other-after-5-fc cycles=60413533 calls=36
REGION other-after-6-mlp-proj cycles=21202301 calls=36
REGION other-after-7-head cycles=10454165 calls=1
REGION other-embedding cycles=1859543 calls=3
REGION product-1-attn cycles=657309702 calls=36
REGION product-2-scores cycles=59925360 calls=432
REGION product-3-mix cycles=31583817 calls=432
REGION product-4-proj cycles=226793124 calls=36
REGION product-5-fc cycles=872161972 calls=36
REGION product-6-mlp-proj cycles=866843976 calls=36
REGION product-7-head cycles=1148590507 calls=1
REGION take-1-attn cycles=1328760 calls=36
REGION take-2-scores cycles=133056 calls=432
REGION take-3-mix cycles=460512 calls=432
REGION take-4-proj cycles=444024 calls=36
REGION take-5-fc cycles=1771128 calls=36
REGION take-6-mlp-proj cycles=444024 calls=36
REGION take-7-head cycles=1206214 calls=1
REGION weight-pass-1-attn cycles=609569228 calls=12
REGION weight-pass-4-proj cycles=204801828 calls=12
REGION weight-pass-5-fc cycles=811546420 calls=12
REGION weight-pass-6-mlp-proj cycles=818310764 calls=12
REGION weight-pass-7-head cycles=1103329880 calls=1
SYSCALL POSEIDON2 772232
SYSCALL SHA_COMPRESS 2074415
SYSCALL SHA_EXTEND 2074415
SYSCALL UINT256_MUL_CARRY 130398736
RESULT execute mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=4508030113 gas=6669761718 wall_s=77.772 checks_passed=5 requests=1
       79.07 real       156.48 user         9.56 sys
          5820694528  maximum resident set size
          6503159160  peak memory footprint

## Mode checked, gpt2-uint256-16x16: tests/requests/gpt2-16x16.txt
$ out/m13/variant/intgpt2-sp1-sums-uint256 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --mode checked --hints out/m13/hints-gpt2-16x16.bin
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
native check of the hints, as the guest makes it:
hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
CHECKED hints=3829264 challenges=147025 weight_pass=123532032 linear_rows=5534992 attention=1331712
guest: exit code 0, 226 bytes of public values
guest standard error: hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
check: public values are the claim as given: 194 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 16 tokens
check: digest of the logits equals native: 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466; the native logits have the sha256 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
check: the logits of the native run with hinted products are those of the native run: sha256 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
REGION argmax cycles=9649377 calls=1
REGION challenges-1-attn cycles=10758994 calls=12
REGION challenges-2-scores cycles=1842173 calls=144
REGION challenges-3-mix cycles=3635077 calls=144
REGION challenges-4-proj cycles=3589236 calls=12
REGION challenges-5-fc cycles=14344308 calls=12
REGION challenges-6-mlp-proj cycles=3589072 calls=12
REGION challenges-7-head cycles=19551490 calls=1
REGION commit cycles=1153 calls=1
REGION derive-seed cycles=6608 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=1681692560 calls=1
REGION hash-hints cycles=25528651 calls=1
REGION hash-weights cycles=436195648 calls=1
REGION load-weights cycles=16348285 calls=1
REGION logits-digest cycles=5360991 calls=1
REGION other-after-1-attn cycles=21322734 calls=36
REGION other-after-2-scores cycles=2585798 calls=432
REGION other-after-3-mix cycles=10258468 calls=432
REGION other-after-4-proj cycles=21161497 calls=36
REGION other-after-5-fc cycles=58055526 calls=36
REGION other-after-6-mlp-proj cycles=21202490 calls=36
REGION other-after-7-head cycles=10454157 calls=1
REGION other-embedding cycles=1859362 calls=3
REGION product-1-attn cycles=260452606 calls=36
REGION product-2-scores cycles=30573467 calls=432
REGION product-3-mix cycles=16612071 calls=432
REGION product-4-proj cycles=89643564 calls=36
REGION product-5-fc cycles=345773964 calls=36
REGION product-6-mlp-proj cycles=335931768 calls=36
REGION product-7-head cycles=455791542 calls=1
REGION take-1-attn cycles=1328868 calls=36
REGION take-2-scores cycles=134352 calls=432
REGION take-3-mix cycles=460512 calls=432
REGION take-4-proj cycles=444132 calls=36
REGION take-5-fc cycles=1771236 calls=36
REGION take-6-mlp-proj cycles=444132 calls=36
REGION take-7-head cycles=1206217 calls=1
REGION weight-pass-1-attn cycles=235334508 calls=12
REGION weight-pass-4-proj cycles=79067988 calls=12
REGION weight-pass-5-fc cycles=313384116 calls=12
REGION weight-pass-6-mlp-proj cycles=315624260 calls=12
REGION weight-pass-7-head cycles=426051224 calls=1
SYSCALL POSEIDON2 772232
SYSCALL SHA_COMPRESS 2074415
SYSCALL SHA_EXTEND 2074415
SYSCALL UINT256_MUL_CARRY 130398736
RESULT execute mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=2175143776 gas=4471917109 wall_s=57.086 checks_passed=5 requests=1
       58.36 real       113.76 user         6.87 sys
          5932941312  maximum resident set size
          5650813776  peak memory footprint

## 5. The hints of gpt2, 512x512: tests/requests/gpt2-512x512.txt
$ target/release/intgpt2 witness --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt --out out/m13/hints-gpt2-512x512.bin
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 512 reply 512 logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43 values 25731584
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
reply is the greedy reply: yes
intgpt2 witness: 1024 positions, 14 threads, 3.64 s (weights file read before the clock started; writing out/m13/hints-gpt2-512x512.bin included)

## Mode checked, gpt2-recorded-512x512: tests/requests/gpt2-512x512.txt
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt --mode checked --hints out/m13/hints-gpt2-512x512.bin
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
native check of the hints, as the guest makes it:
hints digest 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
CHECKED hints=195674624 challenges=289873 weight_pass=123532032 linear_rows=177119744 attention=188891136
guest: exit code 0, 4194 bytes of public values
guest standard error: hints digest 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 512 tokens reply 512 tokens
committed: digest of the logits 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f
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
RESULT execute mode=checked prompt=512 reply=512 weights_bytes=128057104 hints_bytes=782698496 cycles=18647821305 gas=21435735219 wall_s=149.215 checks_passed=5 requests=1
      179.40 real       376.46 user        20.84 sys
          7141113856  maximum resident set size
         15341006416  peak memory footprint

## Mode checked, gpt2-selftest-512x512: tests/requests/gpt2-512x512.txt
$ out/m13/variant/intgpt2-sp1-selftest execute --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt --mode checked --hints out/m13/hints-gpt2-512x512.bin
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
native check of the hints, as the guest makes it:
hints digest 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
CHECKED hints=195674624 challenges=289873 weight_pass=123532032 linear_rows=177119744 attention=188891136
guest: exit code 0, 4194 bytes of public values
guest standard error: hints digest 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 512 tokens reply 512 tokens
committed: digest of the logits 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f
check: public values are the claim as given: 4162 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 512 tokens
check: digest of the logits equals native: 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f; the native logits have the sha256 fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
check: the logits of the native run with hinted products are those of the native run: sha256 fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
REGION argmax cycles=308778839 calls=1
REGION challenges-1-attn cycles=10759252 calls=12
REGION challenges-2-scores cycles=57409881 calls=144
REGION challenges-3-mix cycles=3634493 calls=144
REGION challenges-4-proj cycles=3588963 calls=12
REGION challenges-5-fc cycles=14344277 calls=12
REGION challenges-6-mlp-proj cycles=3589219 calls=12
REGION challenges-7-head cycles=19551460 calls=1
REGION commit cycles=14669 calls=1
REGION derive-seed cycles=49165 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=23341633071 calls=1
REGION hash-hints cycles=1304497717 calls=1
REGION hash-weights cycles=436195623 calls=1
REGION load-weights cycles=16349361 calls=1
REGION logits-digest cycles=171544120 calls=1
REGION other-after-1-attn cycles=741360261 calls=36
REGION other-after-2-scores cycles=2302562686 calls=432
REGION other-after-3-mix cycles=327482975 calls=432
REGION other-after-4-proj cycles=671462036 calls=36
REGION other-after-5-fc cycles=1921917966 calls=36
REGION other-after-6-mlp-proj cycles=673440615 calls=36
REGION other-after-7-head cycles=334520308 calls=1
REGION other-embedding cycles=59111017 calls=3
REGION product-1-attn cycles=1803534842 calls=36
REGION product-2-scores cycles=4207478991 calls=432
REGION product-3-mix cycles=2989846693 calls=432
REGION product-4-proj cycles=797053889 calls=36
REGION product-5-fc cycles=2306369357 calls=36
REGION product-6-mlp-proj cycles=2259909592 calls=36
REGION product-7-head cycles=1945567438 calls=1
REGION take-1-attn cycles=42468984 calls=36
REGION take-2-scores cycles=113375808 calls=432
REGION take-3-mix cycles=14173920 calls=432
REGION take-4-proj cycles=14157432 calls=36
REGION take-5-fc cycles=56624760 calls=36
REGION take-6-mlp-proj cycles=14157432 calls=36
REGION take-7-head cycles=38597422 calls=1
REGION weight-pass-1-attn cycles=609569842 calls=12
REGION weight-pass-4-proj cycles=204801734 calls=12
REGION weight-pass-5-fc cycles=811548000 calls=12
REGION weight-pass-6-mlp-proj cycles=818310621 calls=12
REGION weight-pass-7-head cycles=1103329823 calls=1
SYSCALL POSEIDON2 36901038
SYSCALL SHA_COMPRESS 2145963
SYSCALL SHA_EXTEND 2145963
SYSCALL UINT256_MUL_CARRY 489542912
RESULT execute mode=checked prompt=512 reply=512 weights_bytes=128057104 hints_bytes=782698496 cycles=25579468528 gas=32568415197 wall_s=328.334 checks_passed=5 requests=1
      358.13 real       762.02 user        30.70 sys
         10035609600  maximum resident set size
         13206022248  peak memory footprint

## Mode checked, gpt2-uint256-512x512: tests/requests/gpt2-512x512.txt
$ out/m13/variant/intgpt2-sp1-sums-uint256 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-512x512.txt --mode checked --hints out/m13/hints-gpt2-512x512.bin
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
native check of the hints, as the guest makes it:
hints digest 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
CHECKED hints=195674624 challenges=289873 weight_pass=123532032 linear_rows=177119744 attention=188891136
guest: exit code 0, 4194 bytes of public values
guest standard error: hints digest 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 512 tokens reply 512 tokens
committed: digest of the logits 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f
check: public values are the claim as given: 4162 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 512 tokens
check: digest of the logits equals native: 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f; the native logits have the sha256 fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
check: the logits of the native run with hinted products are those of the native run: sha256 fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
REGION argmax cycles=308778839 calls=1
REGION challenges-1-attn cycles=10759259 calls=12
REGION challenges-2-scores cycles=57410409 calls=144
REGION challenges-3-mix cycles=3633153 calls=144
REGION challenges-4-proj cycles=3589106 calls=12
REGION challenges-5-fc cycles=14344308 calls=12
REGION challenges-6-mlp-proj cycles=3589236 calls=12
REGION challenges-7-head cycles=19551490 calls=1
REGION commit cycles=14669 calls=1
REGION derive-seed cycles=49165 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=13727215048 calls=1
REGION hash-hints cycles=1304497717 calls=1
REGION hash-weights cycles=436195648 calls=1
REGION load-weights cycles=16348285 calls=1
REGION logits-digest cycles=171544137 calls=1
REGION other-after-1-attn cycles=674844771 calls=36
REGION other-after-2-scores cycles=2302857598 calls=432
REGION other-after-3-mix cycles=327469787 calls=432
REGION other-after-4-proj cycles=671463692 calls=36
REGION other-after-5-fc cycles=1846461909 calls=36
REGION other-after-6-mlp-proj cycles=673441977 calls=36
REGION other-after-7-head cycles=334520220 calls=1
REGION other-embedding cycles=59110848 calls=3
REGION product-1-attn cycles=705388888 calls=36
REGION product-2-scores cycles=2027623575 calls=432
REGION product-3-mix cycles=1267361663 calls=432
REGION product-4-proj cycles=306022367 calls=36
REGION product-5-fc cycles=904989297 calls=36
REGION product-6-mlp-proj cycles=854005793 calls=36
REGION product-7-head cycles=771639117 calls=1
REGION take-1-attn cycles=42469092 calls=36
REGION take-2-scores cycles=113377104 calls=432
REGION take-3-mix cycles=14173920 calls=432
REGION take-4-proj cycles=14157540 calls=36
REGION take-5-fc cycles=56624868 calls=36
REGION take-6-mlp-proj cycles=14157540 calls=36
REGION take-7-head cycles=38597425 calls=1
REGION weight-pass-1-attn cycles=235334717 calls=12
REGION weight-pass-4-proj cycles=79067913 calls=12
REGION weight-pass-5-fc cycles=313385241 calls=12
REGION weight-pass-6-mlp-proj cycles=315624137 calls=12
REGION weight-pass-7-head cycles=426051207 calls=1
SYSCALL POSEIDON2 36901038
SYSCALL SHA_COMPRESS 2145963
SYSCALL SHA_EXTEND 2145963
SYSCALL UINT256_MUL_CARRY 489542912
RESULT execute mode=checked prompt=512 reply=512 weights_bytes=128057104 hints_bytes=782698496 cycles=15965024688 gas=23801167813 wall_s=274.781 checks_passed=5 requests=1
      304.68 real       596.99 user        36.05 sys
          9576890368  maximum resident set size
         10582614200  peak memory footprint

## 5. The hints of gemma3, 16x16: tests/requests/gemma3-16x16.txt
$ target/release/intgpt2 witness --weights out/gemma3-int.bin --request tests/requests/gemma3-16x16.txt --out out/m13/hints-gemma3-16x16.bin
commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df
semantics intgemma3-v1
config n_layer=18 n_head=4 n_kv_head=1 d_head=256 n_embd=640 n_ctx=1024 vocab=262144 d_mlp=2048 window=512
request prompt 16 reply 16 logits 0594e7b11437f1c6e00567c3a978a4105d22a29ba07044b415d42a598c516225 values 4194304
hints values 8803456 bytes 35213824 sha256 20618a4d5f8ce6aacdebe4d52f8b5d2fe2072e4ff8b145ff1cee3d68fe16e93a
reply is the greedy reply: yes
intgpt2 witness: 32 positions, 14 threads, 1.13 s (weights file read before the clock started; writing out/m13/hints-gemma3-16x16.bin included)

## Mode checked, gemma3-recorded-16x16: tests/requests/gemma3-16x16.txt
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gemma3-int.bin --request tests/requests/gemma3-16x16.txt --mode checked --hints out/m13/hints-gemma3-16x16.bin
hints values 8803456 bytes 35213824 sha256 20618a4d5f8ce6aacdebe4d52f8b5d2fe2072e4ff8b145ff1cee3d68fe16e93a
native check of the hints, as the guest makes it:
hints digest 5947ed1f8cfb6014e8869f7459bc6d3820ab1a1b2709f57b5fb77b5b2070596d
CHECKED hints=8803456 challenges=407296 weight_pass=268042240 linear_rows=10692608 attention=2435328
guest: exit code 0, 228 bytes of public values
guest standard error: hints digest 5947ed1f8cfb6014e8869f7459bc6d3820ab1a1b2709f57b5fb77b5b2070596d
committed: mode 1 commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 16 tokens reply 16 tokens
committed: digest of the logits e6257d1cb4949b422521616a653315468c33da5a66796e129cf3bc641ed00d1c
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
RESULT execute mode=checked prompt=16 reply=16 weights_bytes=273120524 hints_bytes=35213824 cycles=6493188096 gas=9133693194 wall_s=57.194 checks_passed=5 requests=1
       60.32 real       134.24 user         6.85 sys
          7463501824  maximum resident set size
          9561890232  peak memory footprint

## Mode checked, gemma3-selftest-16x16: tests/requests/gemma3-16x16.txt
$ out/m13/variant/intgpt2-sp1-selftest execute --weights out/gemma3-int.bin --request tests/requests/gemma3-16x16.txt --mode checked --hints out/m13/hints-gemma3-16x16.bin
hints values 8803456 bytes 35213824 sha256 20618a4d5f8ce6aacdebe4d52f8b5d2fe2072e4ff8b145ff1cee3d68fe16e93a
native check of the hints, as the guest makes it:
hints digest 5947ed1f8cfb6014e8869f7459bc6d3820ab1a1b2709f57b5fb77b5b2070596d
CHECKED hints=8803456 challenges=407296 weight_pass=268042240 linear_rows=10692608 attention=2435328
guest: exit code 0, 228 bytes of public values
guest standard error: hints digest 5947ed1f8cfb6014e8869f7459bc6d3820ab1a1b2709f57b5fb77b5b2070596d
committed: mode 1 commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 16 tokens reply 16 tokens
committed: digest of the logits e6257d1cb4949b422521616a653315468c33da5a66796e129cf3bc641ed00d1c
check: public values are the claim as given: 196 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 16 tokens
check: digest of the logits equals native: e6257d1cb4949b422521616a653315468c33da5a66796e129cf3bc641ed00d1c; the native logits have the sha256 0594e7b11437f1c6e00567c3a978a4105d22a29ba07044b415d42a598c516225
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 5947ed1f8cfb6014e8869f7459bc6d3820ab1a1b2709f57b5fb77b5b2070596d
check: the logits of the native run with hinted products are those of the native run: sha256 0594e7b11437f1c6e00567c3a978a4105d22a29ba07044b415d42a598c516225
REGION argmax cycles=50331553 calls=1
REGION challenges-1-attn cycles=10760980 calls=18
REGION challenges-2-scores cycles=920348 calls=72
REGION challenges-3-mix cycles=7194531 calls=72
REGION challenges-4-proj cycles=4487580 calls=18
REGION challenges-5-fc cycles=28685943 calls=18
REGION challenges-6-mlp-proj cycles=4487348 calls=18
REGION challenges-7-head cycles=101974364 calls=1
REGION commit cycles=1150 calls=1
REGION derive-seed cycles=6352 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=8586691268 calls=1
REGION hash-hints cycles=58689942 calls=1
REGION hash-weights cycles=930317918 calls=1
REGION load-weights cycles=22824337 calls=1
REGION logits-digest cycles=27962255 calls=1
REGION other-after-1-attn cycles=49415245 calls=54
REGION other-after-2-scores cycles=1345145 calls=216
REGION other-after-3-mix cycles=16875610 calls=216
REGION other-after-4-proj cycles=37529475 calls=54
REGION other-after-5-fc cycles=68791375 calls=54
REGION other-after-6-mlp-proj cycles=41080182 calls=54
REGION other-after-7-head cycles=54526773 calls=1
REGION other-embedding cycles=1227323 calls=3
REGION product-1-attn cycles=559205937 calls=54
REGION product-2-scores cycles=100669466 calls=216
REGION product-3-mix cycles=46831263 calls=216
REGION product-4-proj cycles=376341786 calls=54
REGION product-5-fc cycles=1466385263 calls=54
REGION product-6-mlp-proj cycles=735800158 calls=54
REGION product-7-head cycles=5030656181 calls=1
REGION take-1-attn cycles=1329588 calls=54
REGION take-2-scores cycles=66960 calls=216
REGION take-3-mix cycles=894456 calls=216
REGION take-4-proj cycles=555444 calls=54
REGION take-5-fc cycles=3541428 calls=54
REGION take-6-mlp-proj cycles=555444 calls=54
REGION take-7-head cycles=6291502 calls=1
REGION weight-pass-1-attn cycles=509119151 calls=18
REGION weight-pass-4-proj cycles=342149850 calls=18
REGION weight-pass-5-fc cycles=1351924820 calls=18
REGION weight-pass-6-mlp-proj cycles=683913734 calls=18
REGION weight-pass-7-head cycles=4796243070 calls=1
SYSCALL POSEIDON2 2166296
SYSCALL SHA_COMPRESS 4471165
SYSCALL SHA_EXTEND 4471165
SYSCALL UINT256_MUL_CARRY 281170176
RESULT execute mode=checked prompt=16 reply=16 weights_bytes=273120524 hints_bytes=35213824 cycles=9677073376 gas=14469092111 wall_s=151.325 checks_passed=5 requests=1
      154.45 real       318.49 user        16.02 sys
          7163281408  maximum resident set size
         10060750672  peak memory footprint

## Mode checked, gemma3-uint256-16x16: tests/requests/gemma3-16x16.txt
$ out/m13/variant/intgpt2-sp1-sums-uint256 execute --weights out/gemma3-int.bin --request tests/requests/gemma3-16x16.txt --mode checked --hints out/m13/hints-gemma3-16x16.bin
hints values 8803456 bytes 35213824 sha256 20618a4d5f8ce6aacdebe4d52f8b5d2fe2072e4ff8b145ff1cee3d68fe16e93a
native check of the hints, as the guest makes it:
hints digest 5947ed1f8cfb6014e8869f7459bc6d3820ab1a1b2709f57b5fb77b5b2070596d
CHECKED hints=8803456 challenges=407296 weight_pass=268042240 linear_rows=10692608 attention=2435328
guest: exit code 0, 228 bytes of public values
guest standard error: hints digest 5947ed1f8cfb6014e8869f7459bc6d3820ab1a1b2709f57b5fb77b5b2070596d
committed: mode 1 commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 16 tokens reply 16 tokens
committed: digest of the logits e6257d1cb4949b422521616a653315468c33da5a66796e129cf3bc641ed00d1c
check: public values are the claim as given: 196 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 16 tokens
check: digest of the logits equals native: e6257d1cb4949b422521616a653315468c33da5a66796e129cf3bc641ed00d1c; the native logits have the sha256 0594e7b11437f1c6e00567c3a978a4105d22a29ba07044b415d42a598c516225
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 5947ed1f8cfb6014e8869f7459bc6d3820ab1a1b2709f57b5fb77b5b2070596d
check: the logits of the native run with hinted products are those of the native run: sha256 0594e7b11437f1c6e00567c3a978a4105d22a29ba07044b415d42a598c516225
REGION argmax cycles=50331553 calls=1
REGION challenges-1-attn cycles=10761070 calls=18
REGION challenges-2-scores cycles=920570 calls=72
REGION challenges-3-mix cycles=7193474 calls=72
REGION challenges-4-proj cycles=4487598 calls=18
REGION challenges-5-fc cycles=28685961 calls=18
REGION challenges-6-mlp-proj cycles=4487253 calls=18
REGION challenges-7-head cycles=101974366 calls=1
REGION commit cycles=1150 calls=1
REGION derive-seed cycles=6350 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=3591141680 calls=1
REGION hash-hints cycles=58689942 calls=1
REGION hash-weights cycles=930317918 calls=1
REGION load-weights cycles=22824337 calls=1
REGION logits-digest cycles=27962254 calls=1
REGION other-after-1-attn cycles=49416506 calls=54
REGION other-after-2-scores cycles=1345145 calls=216
REGION other-after-3-mix cycles=16875448 calls=216
REGION other-after-4-proj cycles=37531502 calls=54
REGION other-after-5-fc cycles=68791142 calls=54
REGION other-after-6-mlp-proj cycles=41082368 calls=54
REGION other-after-7-head cycles=54526707 calls=1
REGION other-embedding cycles=1227347 calls=3
REGION product-1-attn cycles=222561713 calls=54
REGION product-2-scores cycles=49548491 calls=216
REGION product-3-mix cycles=23037020 calls=216
REGION product-4-proj cycles=147694950 calls=54
REGION product-5-fc cycles=584497659 calls=54
REGION product-6-mlp-proj cycles=285932869 calls=54
REGION product-7-head cycles=2007062936 calls=1
REGION take-1-attn cycles=1329750 calls=54
REGION take-2-scores cycles=66744 calls=216
REGION take-3-mix cycles=894456 calls=216
REGION take-4-proj cycles=555606 calls=54
REGION take-5-fc cycles=3541590 calls=54
REGION take-6-mlp-proj cycles=555606 calls=54
REGION take-7-head cycles=6291505 calls=1
REGION weight-pass-1-attn cycles=196602595 calls=18
REGION weight-pass-4-proj cycles=132027426 calls=18
REGION weight-pass-5-fc cycles=522181596 calls=18
REGION weight-pass-6-mlp-proj cycles=263777626 calls=18
REGION weight-pass-7-head cycles=1852544870 calls=1
SYSCALL POSEIDON2 2166296
SYSCALL SHA_COMPRESS 4471165
SYSCALL SHA_EXTEND 4471165
SYSCALL UINT256_MUL_CARRY 281170176
RESULT execute mode=checked prompt=16 reply=16 weights_bytes=273120524 hints_bytes=35213824 cycles=4681510764 gas=9670087275 wall_s=118.229 checks_passed=5 requests=1
      121.29 real       238.30 user        13.10 sys
          7413841920  maximum resident set size
          7328667576  peak memory footprint

## 5. The hints of gemma3, 512x512: tests/requests/gemma3-512x512.txt
$ target/release/intgpt2 witness --weights out/gemma3-int.bin --request tests/requests/gemma3-512x512.txt --out out/m13/hints-gemma3-512x512.bin
commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df
semantics intgemma3-v1
config n_layer=18 n_head=4 n_kv_head=1 d_head=256 n_embd=640 n_ctx=1024 vocab=262144 d_mlp=2048 window=512
request prompt 512 reply 512 logits 775a6e1af9455a2e25c99ca6812ce77ed86c805431071a9353ebb55b541f3e97 values 134217728
hints values 318279680 bytes 1273118720 sha256 649d654a580510c8c03424f96a8d5e82cbc0372c49e6c70eaf4b3dd80039697b
reply is the greedy reply: yes
intgpt2 witness: 1024 positions, 14 threads, 6.67 s (weights file read before the clock started; writing out/m13/hints-gemma3-512x512.bin included)

## Mode checked, gemma3-recorded-512x512: tests/requests/gemma3-512x512.txt
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gemma3-int.bin --request tests/requests/gemma3-512x512.txt --mode checked --hints out/m13/hints-gemma3-512x512.bin
hints values 318279680 bytes 1273118720 sha256 649d654a580510c8c03424f96a8d5e82cbc0372c49e6c70eaf4b3dd80039697b
native check of the hints, as the guest makes it:
hints digest 02c6d6610bfa6c6a3a70917d92010c0140c21831ccac0b486f2d0570ad351628
CHECKED hints=318279680 challenges=478720 weight_pass=268042240 linear_rows=342163456 attention=151068672
guest: exit code 0, 4196 bytes of public values
guest standard error: hints digest 02c6d6610bfa6c6a3a70917d92010c0140c21831ccac0b486f2d0570ad351628
committed: mode 1 commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 512 tokens reply 512 tokens
committed: digest of the logits 3f0fde64b808ca4f77b41a73ed10786e9799db620eecab5652feb64f3cc97d1a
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
RESULT execute mode=checked prompt=512 reply=512 weights_bytes=273120524 hints_bytes=1273118720 cycles=29966891601 gas=38160813209 wall_s=238.221 checks_passed=5 requests=1
      308.25 real       624.58 user        34.76 sys
          8284766208  maximum resident set size
         19695614616  peak memory footprint

## Mode checked, gemma3-selftest-512x512: tests/requests/gemma3-512x512.txt
$ out/m13/variant/intgpt2-sp1-selftest execute --weights out/gemma3-int.bin --request tests/requests/gemma3-512x512.txt --mode checked --hints out/m13/hints-gemma3-512x512.bin
hints values 318279680 bytes 1273118720 sha256 649d654a580510c8c03424f96a8d5e82cbc0372c49e6c70eaf4b3dd80039697b
native check of the hints, as the guest makes it:
hints digest 02c6d6610bfa6c6a3a70917d92010c0140c21831ccac0b486f2d0570ad351628
CHECKED hints=318279680 challenges=478720 weight_pass=268042240 linear_rows=342163456 attention=151068672
guest: exit code 0, 4196 bytes of public values
guest standard error: hints digest 02c6d6610bfa6c6a3a70917d92010c0140c21831ccac0b486f2d0570ad351628
committed: mode 1 commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 512 tokens reply 512 tokens
committed: digest of the logits 3f0fde64b808ca4f77b41a73ed10786e9799db620eecab5652feb64f3cc97d1a
check: public values are the claim as given: 4164 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 512 tokens
check: digest of the logits equals native: 3f0fde64b808ca4f77b41a73ed10786e9799db620eecab5652feb64f3cc97d1a; the native logits have the sha256 775a6e1af9455a2e25c99ca6812ce77ed86c805431071a9353ebb55b541f3e97
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 02c6d6610bfa6c6a3a70917d92010c0140c21831ccac0b486f2d0570ad351628
check: the logits of the native run with hinted products are those of the native run: sha256 775a6e1af9455a2e25c99ca6812ce77ed86c805431071a9353ebb55b541f3e97
REGION argmax cycles=1610613375 calls=1
REGION challenges-1-attn cycles=10761301 calls=18
REGION challenges-2-scores cycles=28704982 calls=72
REGION challenges-3-mix cycles=7194849 calls=72
REGION challenges-4-proj cycles=4487228 calls=18
REGION challenges-5-fc cycles=28686416 calls=18
REGION challenges-6-mlp-proj cycles=4487547 calls=18
REGION challenges-7-head cycles=101974364 calls=1
REGION commit cycles=14666 calls=1
REGION derive-seed cycles=45713 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=34755010146 calls=1
REGION hash-hints cycles=2121864768 calls=1
REGION hash-weights cycles=930317918 calls=1
REGION load-weights cycles=22824337 calls=1
REGION logits-digest cycles=894785081 calls=1
REGION other-after-1-attn cycles=1599862125 calls=54
REGION other-after-2-scores cycles=943148618 calls=216
REGION other-after-3-mix cycles=538690568 calls=216
REGION other-after-4-proj cycles=1185680660 calls=54
REGION other-after-5-fc cycles=2190065626 calls=54
REGION other-after-6-mlp-proj cycles=1301235314 calls=54
REGION other-after-7-head cycles=1744839165 calls=1
REGION other-embedding cycles=38911488 calls=3
REGION product-1-attn cycles=1778005875 calls=54
REGION product-2-scores cycles=4358665493 calls=216
REGION product-3-mix cycles=2312810939 calls=216
REGION product-4-proj cycles=1296871319 calls=54
REGION product-5-fc cycles=4125093055 calls=54
REGION product-6-mlp-proj cycles=2204868865 calls=54
REGION product-7-head cycles=9136250950 calls=1
REGION take-1-attn cycles=42469812 calls=54
REGION take-2-scores cycles=56688336 calls=216
REGION take-3-mix cycles=28321272 calls=216
REGION take-4-proj cycles=17697204 calls=54
REGION take-5-fc cycles=113248692 calls=54
REGION take-6-mlp-proj cycles=17697204 calls=54
REGION take-7-head cycles=201326638 calls=1
REGION weight-pass-1-attn cycles=509121776 calls=18
REGION weight-pass-4-proj cycles=342149367 calls=18
REGION weight-pass-5-fc cycles=1351927307 calls=18
REGION weight-pass-6-mlp-proj cycles=683915554 calls=18
REGION weight-pass-7-head cycles=4796242975 calls=1
SYSCALL POSEIDON2 75416238
SYSCALL SHA_COMPRESS 4507001
SYSCALL SHA_EXTEND 4507001
SYSCALL UINT256_MUL_CARRY 761274368
RESULT execute mode=checked prompt=512 reply=512 weights_bytes=273120524 hints_bytes=1273118720 cycles=40335749938 gas=55355953055 wall_s=493.110 checks_passed=5 requests=1
      561.96 real      1163.66 user        48.87 sys
         11120852992  maximum resident set size
         19812088448  peak memory footprint

## Mode checked, gemma3-uint256-512x512: tests/requests/gemma3-512x512.txt
$ out/m13/variant/intgpt2-sp1-sums-uint256 execute --weights out/gemma3-int.bin --request tests/requests/gemma3-512x512.txt --mode checked --hints out/m13/hints-gemma3-512x512.bin
hints values 318279680 bytes 1273118720 sha256 649d654a580510c8c03424f96a8d5e82cbc0372c49e6c70eaf4b3dd80039697b
native check of the hints, as the guest makes it:
hints digest 02c6d6610bfa6c6a3a70917d92010c0140c21831ccac0b486f2d0570ad351628
CHECKED hints=318279680 challenges=478720 weight_pass=268042240 linear_rows=342163456 attention=151068672
guest: exit code 0, 4196 bytes of public values
guest standard error: hints digest 02c6d6610bfa6c6a3a70917d92010c0140c21831ccac0b486f2d0570ad351628
committed: mode 1 commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 512 tokens reply 512 tokens
committed: digest of the logits 3f0fde64b808ca4f77b41a73ed10786e9799db620eecab5652feb64f3cc97d1a
check: public values are the claim as given: 4164 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 512 tokens
check: digest of the logits equals native: 3f0fde64b808ca4f77b41a73ed10786e9799db620eecab5652feb64f3cc97d1a; the native logits have the sha256 775a6e1af9455a2e25c99ca6812ce77ed86c805431071a9353ebb55b541f3e97
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 02c6d6610bfa6c6a3a70917d92010c0140c21831ccac0b486f2d0570ad351628
check: the logits of the native run with hinted products are those of the native run: sha256 775a6e1af9455a2e25c99ca6812ce77ed86c805431071a9353ebb55b541f3e97
REGION argmax cycles=1610613375 calls=1
REGION challenges-1-attn cycles=10761259 calls=18
REGION challenges-2-scores cycles=28704657 calls=72
REGION challenges-3-mix cycles=7193429 calls=72
REGION challenges-4-proj cycles=4487496 calls=18
REGION challenges-5-fc cycles=28686462 calls=18
REGION challenges-6-mlp-proj cycles=4487523 calls=18
REGION challenges-7-head cycles=101974366 calls=1
REGION commit cycles=14666 calls=1
REGION derive-seed cycles=45711 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=19786834739 calls=1
REGION hash-hints cycles=2121864768 calls=1
REGION hash-weights cycles=930317918 calls=1
REGION load-weights cycles=22824337 calls=1
REGION logits-digest cycles=894785080 calls=1
REGION other-after-1-attn cycles=1599730940 calls=54
REGION other-after-2-scores cycles=943148618 calls=216
REGION other-after-3-mix cycles=538690586 calls=216
REGION other-after-4-proj cycles=1185671852 calls=54
REGION other-after-5-fc cycles=2190065940 calls=54
REGION other-after-6-mlp-proj cycles=1301232831 calls=54
REGION other-after-7-head cycles=1744839233 calls=1
REGION other-embedding cycles=38911430 calls=3
REGION product-1-attn cycles=693408247 calls=54
REGION product-2-scores cycles=2068617013 calls=216
REGION product-3-mix cycles=892538357 calls=216
REGION product-4-proj cycles=493975871 calls=54
REGION product-5-fc cycles=1626736363 calls=54
REGION product-6-mlp-proj cycles=833346053 calls=54
REGION product-7-head cycles=3635911528 calls=1
REGION take-1-attn cycles=42469974 calls=54
REGION take-2-scores cycles=56688120 calls=216
REGION take-3-mix cycles=28321272 calls=216
REGION take-4-proj cycles=17697366 calls=54
REGION take-5-fc cycles=113248854 calls=54
REGION take-6-mlp-proj cycles=17697366 calls=54
REGION take-7-head cycles=201326641 calls=1
REGION weight-pass-1-attn cycles=196604076 calls=18
REGION weight-pass-4-proj cycles=132027041 calls=18
REGION weight-pass-5-fc cycles=522182935 calls=18
REGION weight-pass-6-mlp-proj cycles=263779148 calls=18
REGION weight-pass-7-head cycles=1852544838 calls=1
SYSCALL POSEIDON2 75416238
SYSCALL SHA_COMPRESS 4507001
SYSCALL SHA_EXTEND 4507001
SYSCALL UINT256_MUL_CARRY 761274368
RESULT execute mode=checked prompt=512 reply=512 weights_bytes=273120524 hints_bytes=1273118720 cycles=25367561087 gas=41485868718 wall_s=426.184 checks_passed=5 requests=1
      494.90 real       948.50 user        53.42 sys
         11401035776  maximum resident set size
         16233689256  peak memory footprint

wall time of this script: 3007 s
```

The same three builds from commit `0b2fc05`, in a tree whose only other changes were documents and scripts under
`model/` (`out/m13/clean-rebuild.txt`): the same `PROGRAM` lines as above, and the tests that hold the recorded
programs to their files.

```
$ (cd crates/sp1 && INTGPT2_GUEST_FEATURES=F INTGEMMA3_GUEST_FEATURES=F cargo build --release && target/release/intgpt2-sp1 program && target/release/intgpt2-sp1 program --arch gemma3), for F = sums-uint256-selftest, sums-uint256 and nothing
    Finished `release` profile [optimized] target(s) in 37.24s
features [sums-uint256-selftest]
PROGRAM bytes=217392 sha256=fb9e8d3ad1dfa255c385eccc88cf9f6ec3be1cad8517933b008063e99a4d063b
PROGRAM bytes=232288 sha256=69b5834dcb1ae995985421abdfcd9683ea801ad206b1f970b73f84707923f9f6
    Finished `release` profile [optimized] target(s) in 34.43s
features [sums-uint256]
PROGRAM bytes=211880 sha256=7315f36536606f7d71c9e21835dc163b81390119f0c8db65716cbdd4be2591f5
PROGRAM bytes=226504 sha256=754cbc436403c46aedccb39cc948028e36d69570853e36823e16d2da43aea520
    Finished `release` profile [optimized] target(s) in 34.64s
features []
PROGRAM bytes=206464 sha256=7a0edb4884947c4f130abf306d0d6824838587b7113274ca730d7afe5b2b08ae
PROGRAM bytes=223344 sha256=452ebb60747c0d6c26af8822b7df122c86e9073560834ae8d6f6898621e420db
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.96s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.88s
```

### 4. The inner loops of the four programs

From the disassembly of each program by `model/guest_loops.py`: the recorded programs of M12 as `scripts/m13-runs.sh`
built them again in its step 4, and the variant of each model as that script copied it in its step 3 (the files
whose SHA-256 the `PROGRAM` lines of step 3 give). The counts are static counts read from compiler output.

```
$ python3 -I model/guest_loops.py
== innermost loops that multiply, in the guest program (static counts read from its disassembly)
   mode plain: products 1, 4, 5, 6, 7 (intgpt2_model::Direct::linear): 1 such loop
       7 instructions at 78011f5c to 78011f74: lb, lw, mul, add, addi, addi, bne
   mode plain: product 2 (intgpt2_model::Direct::scores): 1 such loop
       7 instructions at 7801a6e0 to 7801a6f8: lw, lw, mul, add, addi, addi, bne
   mode plain: product 3 (intgpt2_model::Direct::mix): 1 such loop
       8 instructions at 7801a5bc to 7801a5d8: lw, lw, mul, add, sw, addi, addi, bne
   mode checked: the check of products 1, 4, 5, 6, 7 (intgpt2_check::Checked::linear): 5 such loops
      73 instructions at 780114b4 to 780115d4: ld, addi, ld, ld, add, sd, lui, add, ld, add, ld, addi, ld, ld, ld, beq, li, mv, sd, bgeu, mul, sub, mv, bgeu, slli, ld, sub, bgeu, divu, srli, bltu, mv, sd, slli, ld, add, andi, addi, slli, add, sd, beqz, li, ld, add, sd, mul, sd, mv, ld, ld, j, ld, ld, ld, ld, add, sltu, add, add, add, sltu, add, add, sd, sd, sd, sd, addi, addi, mv, mv, beq
      35 instructions at 7801160c to 78011694: lb, lb, ld, ld, ld, ld, mulhsu, mul, add, mulhsu, mul, add, mulhsu, add, addi, add, sltu, add, sltu, mul, add, sltu, add, add, mulhsu, mul, add, sltu, add, add, add, add, addi, add, bltu
      29 instructions at 78011740 to 780117b0: bgeu, ld, add, lb, ld, ld, mul, mulhsu, mul, mulhsu, ld, ld, ld, ld, add, add, sltu, add, add, add, sltu, add, sd, sd, sd, sd, addi, addi, bne
      18 instructions at 78011ab4 to 78011af8: lw, ld, ld, mulhsu, add, mul, add, sltu, add, mulhsu, mul, add, sltu, add, add, addi, addi, bne
      18 instructions at 78011b14 to 78011b58: lw, ld, ld, mulhsu, add, mul, add, sltu, add, mulhsu, mul, add, sltu, add, add, addi, addi, bne
   mode checked: the scores check (intgpt2_check::checks::Scores::row): 3 such loops
      50 instructions at 78017988 to 78017a4c: lw, ld, mulhsu, mul, ld, add, sltu, add, slli, srli, or, and, and, srai, add, add, add, and, srli, add, sltu, neg, and, add, mulhsu, mul, add, sltu, add, and, slli, srli, or, and, srai, add, add, add, and, srli, add, sltu, neg, and, add, sd, sd, addi, addi, bne
      18 instructions at 78017a80 to 78017ac4: lw, ld, ld, mulhsu, add, mul, add, sltu, add, mulhsu, mul, add, sltu, add, add, addi, addi, bne
      18 instructions at 78017af0 to 78017b34: lw, ld, ld, mulhsu, add, mul, add, sltu, add, mulhsu, mul, add, sltu, add, add, addi, addi, bne
   mode checked: the mix check, per value (intgpt2_check::checks::Mix::value): 1 such loop
      18 instructions at 78017640 to 78017684: lw, ld, ld, mulhsu, add, mul, add, sltu, add, mulhsu, mul, add, sltu, add, add, addi, addi, bne
   mode checked: the mix check, per position (intgpt2_check::checks::Mix::row): 2 such loops
      18 instructions at 78017420 to 78017464: lw, ld, ld, mulhsu, add, mul, add, sltu, add, mulhsu, mul, add, sltu, add, add, addi, addi, bne
      18 instructions at 78017494 to 780174d8: lw, ld, ld, mulhsu, add, mul, add, sltu, add, mulhsu, mul, add, sltu, add, add, addi, addi, bne
$ python3 -I model/guest_loops.py crates/guest-gemma3/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/intgemma3-guest
== innermost loops that multiply, in the guest program (static counts read from its disassembly)
   mode plain: products 1, 4, 5, 6, 7 (intgpt2_model::Direct::linear): 1 such loop
       7 instructions at 78014bc4 to 78014bdc: lb, lw, mul, add, addi, addi, bne
   mode plain: product 2 (intgpt2_model::Direct::scores): 1 such loop
       7 instructions at 7801db04 to 7801db1c: lw, lw, mul, add, addi, addi, bne
   mode plain: product 3 (intgpt2_model::Direct::mix): 1 such loop
       8 instructions at 7801d9e0 to 7801d9fc: lw, lw, mul, add, sw, addi, addi, bne
   mode checked: the check of products 1, 4, 5, 6, 7 (intgpt2_check::Checked::linear): 5 such loops
      73 instructions at 7801412c to 7801424c: ld, addi, ld, ld, add, sd, lui, add, ld, add, ld, addi, ld, ld, ld, beq, li, mv, sd, bgeu, mul, sub, mv, bgeu, slli, ld, sub, bgeu, divu, srli, bltu, mv, sd, slli, ld, add, andi, addi, slli, add, sd, beqz, li, ld, add, sd, mul, sd, mv, ld, ld, j, ld, ld, ld, ld, add, sltu, add, add, add, sltu, add, add, sd, sd, sd, sd, addi, addi, mv, mv, beq
      35 instructions at 78014284 to 7801430c: lb, lb, ld, ld, ld, ld, mulhsu, mul, add, mulhsu, mul, add, mulhsu, add, addi, add, sltu, add, sltu, mul, add, sltu, add, add, mulhsu, mul, add, sltu, add, add, add, add, addi, add, bltu
      29 instructions at 780143b8 to 78014428: bgeu, ld, add, lb, ld, ld, mul, mulhsu, mul, mulhsu, ld, ld, ld, ld, add, add, sltu, add, add, add, sltu, add, sd, sd, sd, sd, addi, addi, bne
      18 instructions at 7801472c to 78014770: lw, ld, ld, mulhsu, add, mul, add, sltu, add, mulhsu, mul, add, sltu, add, add, addi, addi, bne
      18 instructions at 7801478c to 780147d0: lw, ld, ld, mulhsu, add, mul, add, sltu, add, mulhsu, mul, add, sltu, add, add, addi, addi, bne
   mode checked: the scores check (intgpt2_check::checks::Scores::row): 3 such loops
      50 instructions at 7801c598 to 7801c65c: lw, ld, mulhsu, mul, ld, add, sltu, add, slli, srli, or, and, and, srai, add, add, add, and, srli, add, sltu, neg, and, add, mulhsu, mul, add, sltu, add, and, slli, srli, or, and, srai, add, add, add, and, srli, add, sltu, neg, and, add, sd, sd, addi, addi, bne
      18 instructions at 7801c690 to 7801c6d4: lw, ld, ld, mulhsu, add, mul, add, sltu, add, mulhsu, mul, add, sltu, add, add, addi, addi, bne
      18 instructions at 7801c700 to 7801c744: lw, ld, ld, mulhsu, add, mul, add, sltu, add, mulhsu, mul, add, sltu, add, add, addi, addi, bne
   mode checked: the mix check, per value (intgpt2_check::checks::Mix::value): 1 such loop
      18 instructions at 7801c250 to 7801c294: lw, ld, ld, mulhsu, add, mul, add, sltu, add, mulhsu, mul, add, sltu, add, add, addi, addi, bne
   mode checked: the mix check, per position (intgpt2_check::checks::Mix::row): 2 such loops
      18 instructions at 7801c030 to 7801c074: lw, ld, ld, mulhsu, add, mul, add, sltu, add, mulhsu, mul, add, sltu, add, add, addi, addi, bne
      18 instructions at 7801c0a4 to 7801c0e8: lw, ld, ld, mulhsu, add, mul, add, sltu, add, mulhsu, mul, add, sltu, add, add, addi, addi, bne
$ python3 -I model/guest_loops.py --m13 out/m13/variant/intgpt2-guest-sums-uint256
== innermost loops that call SP1's 256-bit multiply-add, in the variant of M13 (static counts read from its disassembly)
   the variant of M13: the check of products 1, 4, 5, 6, 7 (intgpt2_check::wide::Checked::linear): 3 such loops
      11 instructions at 78012b28 to 78012b50: lwu, xor, sd, addi, addi, addi, addi, ecall, addi, addi, bne
      11 instructions at 78012bd8 to 78012c00: lwu, xor, sd, addi, addi, addi, addi, ecall, addi, addi, bne
      11 instructions at 78012f10 to 78012f38: lbu, xori, sd, addi, addi, mv, ecall, addi, add, addi, bltu
   the variant of M13: the pass over a weight matrix (intgpt2_check::wide::pass): no function of that name in this program (inlined elsewhere, or not built)
   the variant of M13: the two attention checks, where the compiler put them for GPT-2 (the guest's main): 6 such loops
      72 instructions at 7800eb64 to 7800ec80: slli, ld, add, lwu, mv, mv, addi, xor, sd, addi, addi, addi, mv, mv, ecall, ld, ld, ld, ld, sltu, sub, sub, sub, sltu, sub, sub, sub, and, slli, srli, or, and, srai, add, add, add, and, srli, add, sltu, neg, and, add, and, slli, srli, or, and, srai, add, add, add, and, srli, add, sltu, neg, and, add, sd, sd, sd, sd, add, sltu, add, add, sltu, add, addi, addi, bnez
      13 instructions at 7800ed58 to 7800ed88: lwu, xor, sd, addi, addi, addi, addi, addi, mv, ecall, addi, addi, bne
      16 instructions at 7800ee34 to 7800ee70: slli, add, lwu, xor, sd, addi, addi, addi, addi, addi, mv, ecall, addi, addi, addi, bnez
      15 instructions at 7800f0f0 to 7800f128: slli, add, lwu, xor, sd, addi, addi, addi, addi, addi, ecall, addi, addi, addi, bnez
      15 instructions at 7800f478 to 7800f4b0: slli, add, lwu, xor, sd, addi, addi, addi, addi, addi, ecall, addi, addi, addi, bnez
      12 instructions at 7800f5f8 to 7800f624: lwu, xor, sd, addi, addi, addi, addi, addi, ecall, addi, addi, bne
   the variant of M13: the two attention checks, where the compiler put them for Gemma 3 (the model's Model::extend): no function of that name in this program (inlined elsewhere, or not built)
   the variant of M13: the scores check (intgpt2_check::wide::Scores::row): no function of that name in this program (inlined elsewhere, or not built)
   the variant of M13: the mix check, per value (intgpt2_check::wide::Mix::value): no function of that name in this program (inlined elsewhere, or not built)
   the variant of M13: the mix check, per position (intgpt2_check::wide::Mix::row): no function of that name in this program (inlined elsewhere, or not built)
$ python3 -I model/guest_loops.py --m13 out/m13/variant/intgemma3-guest-sums-uint256
== innermost loops that call SP1's 256-bit multiply-add, in the variant of M13 (static counts read from its disassembly)
   the variant of M13: the check of products 1, 4, 5, 6, 7 (intgpt2_check::wide::Checked::linear): 3 such loops
      11 instructions at 78014e1c to 78014e44: lwu, xor, sd, addi, addi, addi, addi, ecall, addi, addi, bne
      11 instructions at 78014ecc to 78014ef4: lwu, xor, sd, addi, addi, addi, addi, ecall, addi, addi, bne
      11 instructions at 78015204 to 7801522c: lbu, xori, sd, addi, addi, mv, ecall, addi, add, addi, bltu
   the variant of M13: the pass over a weight matrix (intgpt2_check::wide::pass): no function of that name in this program (inlined elsewhere, or not built)
   the variant of M13: the two attention checks, where the compiler put them for GPT-2 (the guest's main): 0 such loops
   the variant of M13: the two attention checks, where the compiler put them for Gemma 3 (the model's Model::extend): 6 such loops
      68 instructions at 78008a50 to 78008b5c: lwu, mv, mv, xor, sd, addi, addi, addi, mv, mv, ecall, ld, ld, ld, ld, sltu, sub, sub, sub, sltu, sub, sub, sub, and, slli, srli, or, and, srai, add, add, add, and, srli, add, sltu, neg, and, add, and, slli, srli, or, and, srai, add, add, add, and, srli, add, sltu, neg, and, add, sd, sd, sd, sd, add, sltu, add, add, sltu, add, addi, addi, bne
      12 instructions at 78008c08 to 78008c34: lwu, xor, sd, addi, addi, addi, addi, mv, ecall, addi, addi, bne
      12 instructions at 78008cac to 78008cd8: lwu, xor, sd, addi, addi, addi, addi, mv, ecall, addi, addi, bne
      11 instructions at 78008fcc to 78008ff4: lwu, xor, sd, addi, addi, addi, addi, ecall, addi, addi, bne
      11 instructions at 78009328 to 78009350: lwu, xor, sd, addi, addi, addi, addi, ecall, addi, addi, bne
      11 instructions at 78009438 to 78009460: lwu, xor, sd, addi, addi, addi, addi, ecall, addi, addi, bne
   the variant of M13: the scores check (intgpt2_check::wide::Scores::row): no function of that name in this program (inlined elsewhere, or not built)
   the variant of M13: the mix check, per value (intgpt2_check::wide::Mix::value): no function of that name in this program (inlined elsewhere, or not built)
   the variant of M13: the mix check, per position (intgpt2_check::wide::Mix::row): no function of that name in this program (inlined elsewhere, or not built)
```

### 5. The figures derived

From sections 2 to 4 of this record, the record of part A of M12 (`M12-exit-test.md`, the runs of the recorded
programs, which the runs of section 3 repeat to the digit) and the record of M12's later machines
(`M12-full-requests.md`, the seconds per unit of gas and the serving runs of its third machine). `R` stands for
cargo's registry folder; without `--sp1 R` the script prints the same but the three lines it counts from SP1's files.

```
$ python3 -I model/m13_precompile.py --sp1 R
== SP1 6.10.0, as read in its source (research/evidence/sp1-findings.md, section H17); derived
   one call of the 256-bit multiply-add: a row of Uint256Ops (477 columns, 297 constraints) and the ecall's row of SyscallInstrs (65, 93): 10.555 PGU, before the instructions that write its operands
   a word of memory a shard meets for the first time: one row of MemoryLocal and two of Global, 502 elements, 10.168 PGU
   recursion shapes: 5,808 combinations of the normalize parameters (33 preprocessed multiples) for each of 32 clusters of tables, and 6 more: 185,862
   with one table more, retained in its shard and a precompile cluster of its own as the 256-bit one is: 34 clusters, 197,478 shapes, 11,616 more
   counted: sp1-prover-6.10.0/src/vk_map.bin, 7,434,488 bytes, 185,862 keys, their indices 0 to 185,861, each once
   counted: sp1-prover-6.10.0/src/vk_map_dummy.bin, 400,008 bytes, 10,000 keys, their indices 0 to 9,999, each once
   counted: sp1-verifier-6.10.0/vk-artifacts/verifier_vks.bin, the root 17c28774 6625d35b 1801ca19 50814b09 4602dfd6 7919b4a1 2e6481a0 57f25352, key checks 1, 185,862 keys
   the release's map, the verifier's count and the shapes of the clusters agree: 185,862
== the variant of M13 in SP1's executor beside the recorded programs of M12 (cycles and prover gas measured, one run each; ratios derived)
   model         request  program                              cycles       prover gas  cycles x   gas x
   GPT-2 124M    16x16    recorded (M12)                3,008,618,984    4,223,989,121     1.000   1.000
   GPT-2 124M    16x16    256-bit multiply-add          2,175,143,776    4,471,917,109     0.723   1.059
   GPT-2 124M    16x16    self-test (both)              4,508,030,113    6,669,761,718     1.498   1.579
   GPT-2 124M    512x512  recorded (M12)               18,647,821,305   21,435,735,219     1.000   1.000
   GPT-2 124M    512x512  256-bit multiply-add         15,965,024,688   23,801,167,813     0.856   1.110
   GPT-2 124M    512x512  self-test (both)             25,579,468,528   32,568,415,197     1.372   1.519
   Gemma 3 270M  16x16    recorded (M12)                6,493,188,096    9,133,693,194     1.000   1.000
   Gemma 3 270M  16x16    256-bit multiply-add          4,681,510,764    9,670,087,275     0.721   1.059
   Gemma 3 270M  16x16    self-test (both)              9,677,073,376   14,469,092,111     1.490   1.584
   Gemma 3 270M  512x512  recorded (M12)               29,966,891,601   38,160,813,209     1.000   1.000
   Gemma 3 270M  512x512  256-bit multiply-add         25,367,561,087   41,485,868,718     0.847   1.087
   Gemma 3 270M  512x512  self-test (both)             40,335,749,938   55,355,953,055     1.346   1.451
   the recorded program's runs give the cycles and the prover gas of the record of M12, run for run
== where the cycles of the variant go, beside the recorded program (regions measured, grouped as model/m10_gemma3.py groups them; differences derived)
-- GPT-2 124M, 16x16: 130,398,736 multiply-accumulates of the check (its line CHECKED), 130,398,736 calls of the 256-bit operation
   hashing the weights file (SHA-256)              436,195,642      436,195,648   1.000
   loading the weights file                         16,349,390       16,348,285   1.000
   the digest of the hints (Poseidon2)              25,528,651       25,528,651   1.000
   the one pass over every weight matrix         2,170,211,045    1,369,462,096   0.631
   deriving the challenges                          57,308,835       57,310,350   1.000
   taking the hinted values                          5,790,026        5,789,449   1.000
   the sums of the checks                          135,095,853      102,217,087   0.757
   everything between the products                 146,892,247      146,900,032   1.000
   arg-max at the reply positions                    9,649,379        9,649,377   1.000
   the digest of the logits (a test aid)             5,360,974        5,360,991   1.000
   the pass and the sums: 17.679 cycles a multiply-accumulate in the recorded program, 11.286 in the variant
   prover gas: +247,927,988 PGU, +1.901 a multiply-accumulate, against the run's 1.404 PGU a cycle on average
-- GPT-2 124M, 512x512: 489,542,912 multiply-accumulates of the check (its line CHECKED), 489,542,912 calls of the 256-bit operation
   hashing the weights file (SHA-256)              436,195,642      436,195,648   1.000
   loading the weights file                         16,349,390       16,348,285   1.000
   the digest of the hints (Poseidon2)           1,304,497,717    1,304,497,717   1.000
   the one pass over every weight matrix         2,170,211,998    1,369,463,215   0.631
   deriving the challenges                         112,877,012      112,876,961   1.000
   taking the hinted values                        293,558,066      293,557,489   1.000
   the sums of the checks                        6,943,730,041    5,061,133,035   0.729
   everything between the products               6,889,763,813    6,890,170,802   1.000
   arg-max at the reply positions                  308,778,841      308,778,839   1.000
   the digest of the logits (a test aid)           171,544,120      171,544,137   1.000
   the pass and the sums: 18.617 cycles a multiply-accumulate in the recorded program, 13.136 in the variant
   prover gas: +2,365,432,594 PGU, +4.832 a multiply-accumulate, against the run's 1.150 PGU a cycle on average
-- Gemma 3 270M, 16x16: 281,170,176 multiply-accumulates of the check (its line CHECKED), 281,170,176 calls of the 256-bit operation
   hashing the weights file (SHA-256)              930,317,918      930,317,918   1.000
   loading the weights file                         22,823,726       22,824,337   1.000
   the digest of the hints (Poseidon2)              58,689,943       58,689,942   1.000
   the one pass over every weight matrix         4,705,091,805    2,967,134,113   0.631
   deriving the challenges                         158,511,347      158,510,292   1.000
   taking the hinted values                         13,240,442       13,235,257   1.000
   the sums of the checks                          256,412,700      181,455,976   0.708
   everything between the products                 269,642,722      270,796,165   1.004
   arg-max at the reply positions                   50,331,555       50,331,553   1.000
   the digest of the logits (a test aid)            27,962,255       27,962,254   1.000
   the pass and the sums: 17.646 cycles a multiply-accumulate in the recorded program, 11.198 in the variant
   prover gas: +536,394,081 PGU, +1.908 a multiply-accumulate, against the run's 1.407 PGU a cycle on average
-- Gemma 3 270M, 512x512: 761,274,368 multiply-accumulates of the check (its line CHECKED), 761,274,368 calls of the 256-bit operation
   hashing the weights file (SHA-256)              930,317,918      930,317,918   1.000
   loading the weights file                         22,823,726       22,824,337   1.000
   the digest of the hints (Poseidon2)           2,121,864,769    2,121,864,768   1.000
   the one pass over every weight matrix         4,705,091,208    2,967,138,038   0.631
   deriving the challenges                         186,297,176      186,295,192   1.000
   taking the hinted values                        477,454,778      477,449,593   1.000
   the sums of the checks                        9,512,116,484    6,613,650,609   0.695
   everything between the products               9,505,289,532    9,542,291,430   1.004
   arg-max at the reply positions                1,610,613,377    1,610,613,375   1.000
   the digest of the logits (a test aid)           894,785,081      894,785,080   1.000
   the pass and the sums: 18.676 cycles a multiply-accumulate in the recorded program, 12.585 in the variant
   prover gas: +3,325,055,509 PGU, +4.368 a multiply-accumulate, against the run's 1.273 PGU a cycle on average
== what the loops of the check cost a multiply-accumulate (derived)
   Gemma 3 270M, the recorded program: from the instructions of one iteration and their tables, PGU (instructions) a multiply-accumulate: the pass 15.880 (17.5), a sum of a product with a weight matrix 16.267 (18), of an attention check 16.267 (18), a step of the running sum 46.351 (50)
   Gemma 3 270M, the variant: from the instructions of one iteration and their tables, PGU (instructions) a multiply-accumulate: the pass 17.414 (11), a sum of a product with a weight matrix 17.319 (11), of an attention check 17.539 (11.4), a step of the running sum 64.340 (68); of a sum of a product with a weight matrix, the call's two rows 10.555 and the other instructions 6.764
   GPT-2 124M, the recorded program: from the instructions of one iteration and their tables, PGU (instructions) a multiply-accumulate: the pass 15.880 (17.5), a sum of a product with a weight matrix 16.267 (18), of an attention check 16.267 (18), a step of the running sum 46.351 (50)
   GPT-2 124M, the variant: from the instructions of one iteration and their tables, PGU (instructions) a multiply-accumulate: the pass 17.414 (11), a sum of a product with a weight matrix 17.319 (11), of an attention check 19.609 (14.2), a step of the running sum 67.613 (72); of a sum of a product with a weight matrix, the call's two rows 10.555 and the other instructions 6.764
   GPT-2 124M, 16x16: the self-test's gas less the variant's, the loop's sums once more with the memory they read first and the comparisons: 16.855 PGU a multiply-accumulate; cycles 17.890
   GPT-2 124M, 512x512: the self-test's gas less the variant's, the loop's sums once more with the memory they read first and the comparisons: 17.909 PGU a multiply-accumulate; cycles 19.640
   Gemma 3 270M, 16x16: the self-test's gas less the variant's, the loop's sums once more with the memory they read first and the comparisons: 17.068 PGU a multiply-accumulate; cycles 17.767
   Gemma 3 270M, 512x512: the self-test's gas less the variant's, the loop's sums once more with the memory they read first and the comparisons: 18.220 PGU a multiply-accumulate; cycles 19.662
== the projection for a dedicated inner-product table (derived from the measured runs; projected)
   a row a term, lower bound: the arithmetic of one term with both challenges in limbs of 8 bits (66 columns, 66 constraints) and three reads of a word with its bytes (17 columns, 6 constraints each, an estimate): 2.277 PGU
   a row a term, upper bound: a row of SP1's 256-bit table, 477 columns and 297 constraints: 9.047 PGU
   a call: the ecall's row and 7 instructions at the cost of an addi (an estimate): 5.356 PGU; SP1 counts a fixed number of rows a call, so a call takes a fixed number K of terms: 0.670 PGU a term for K = 8, 0.335 PGU a term for K = 16, 0.084 PGU a term for K = 64
   8 dots against one vector read once: the vector's limbs and accesses shared, lower bound 1.755 PGU a term
   64 dots against one vector read once: the vector's limbs and accesses shared, lower bound 1.690 PGU a term
   the range below: from the lower bound with K = 64 to the upper bound with K = 8
   assumptions: every row of memory of the recorded run stays (a table reads the same operands); a term is the only work of the table; the shapes of the shards do not change the gas per row
-- GPT-2 124M, 16x16
   the recorded run: 4,223,989,121 PGU; the instructions of the pass and the sums 2,082,209,773 PGU, 49.3 %; of them a table would take 2,073,337,709
   the same method for the measured variant: 4,429,051,684 PGU predicted, 4,471,917,109 measured, 1.010 times the prediction; of the change against the recorded run it explains +205,062,563 of +247,927,988 PGU, 83 %
   the dedicated table: 3,417,686,774 PGU at the upper bound, 2,458,545,614 at the lower: 1.24 to 1.72 times less prover gas than the recorded run; with 64 dots against one vector read once, 2,381,932,089, 1.77 times; if a table paid as much gas as the method leaves unexplained in the variant, the lower bound would be 1.69 times; the ceiling, sums that cost nothing and every row of memory kept: 2,141,779,348 PGU, 1.97 times
   in cycles, the ceiling: the pass and the sums are 76.62 % of the run, 4.28 times fewer cycles without them; their instructions cost 0.903 PGU a cycle, the run 1.404
-- GPT-2 124M, 512x512
   the recorded run: 21,435,735,219 PGU; the instructions of the pass and the sums 8,199,447,730 PGU, 38.3 %; of them a table would take 7,915,541,661
   the same method for the measured variant: 22,612,089,989 PGU predicted, 23,801,167,813 measured, 1.053 times the prediction; of the change against the recorded run it explains +1,176,354,770 of +2,365,432,594 PGU, 50 %
   the dedicated table: 18,276,897,494 PGU at the upper bound, 14,676,089,915 at the lower: 1.17 to 1.46 times less prover gas than the recorded run; with 64 dots against one vector read once, 14,388,467,435, 1.49 times; if a table paid as much gas as the method leaves unexplained in the variant, the lower bound would be 1.35 times; the ceiling, sums that cost nothing and every row of memory kept: 13,236,287,489 PGU, 1.62 times
   in cycles, the ceiling: the pass and the sums are 48.87 % of the run, 1.96 times fewer cycles without them; their instructions cost 0.900 PGU a cycle, the run 1.150
   proving time at the third machine of M12's 115.058 s per 10^9 PGU (its full request 2,466.357 s, measured): 1,689 to 2,103 s, the ceiling 1,523 s; multiples of serving cost with that machine's serving run, 6.38 x 10^4 to 7.95 x 10^4, the ceiling 5.76 x 10^4, against 9.32 x 10^4 measured (projected; prover gas did not predict time across programs at M10, H16)
-- Gemma 3 270M, 16x16
   the recorded run: 9,133,693,194 PGU; the instructions of the pass and the sums 4,487,694,973 PGU, 49.1 %; of them a table would take 4,469,950,843
   the same method for the measured variant: 9,569,089,441 PGU predicted, 9,670,087,275 measured, 1.011 times the prediction; of the change against the recorded run it explains +435,396,247 of +536,394,081 PGU, 81 %
   the dedicated table: 7,395,766,960 PGU at the upper bound, 5,327,634,267 at the lower: 1.23 to 1.71 times less prover gas than the recorded run; with 64 dots against one vector read once, 5,162,437,588, 1.77 times; if a table paid as much gas as the method leaves unexplained in the variant, the lower bound would be 1.68 times; the ceiling, sums that cost nothing and every row of memory kept: 4,645,998,221 PGU, 1.97 times
   in cycles, the ceiling: the pass and the sums are 76.41 % of the run, 4.24 times fewer cycles without them; their instructions cost 0.905 PGU a cycle, the run 1.407
-- Gemma 3 270M, 512x512
   the recorded run: 38,160,813,209 PGU; the instructions of the pass and the sums 12,847,625,414 PGU, 33.7 %; of them a table would take 12,279,813,275
   the same method for the measured variant: 39,439,801,561 PGU predicted, 41,485,868,718 measured, 1.052 times the prediction; of the change against the recorded run it explains +1,278,988,352 of +3,325,055,509 PGU, 38 %
   the dedicated table: 33,278,015,995 PGU at the upper bound, 27,678,501,740 at the lower: 1.15 to 1.38 times less prover gas than the recorded run; with 64 dots against one vector read once, 27,231,228,138, 1.40 times; if a table paid as much gas as the method leaves unexplained in the variant, the lower bound would be 1.28 times; the ceiling, sums that cost nothing and every row of memory kept: 25,313,187,795 PGU, 1.51 times
   in cycles, the ceiling: the pass and the sums are 47.44 % of the run, 1.90 times fewer cycles without them; their instructions cost 0.904 PGU a cycle, the run 1.273
   proving time at the third machine of M12's 113.732 s per 10^9 PGU (its full request 4,340.115 s, measured): 3,148 to 3,785 s, the ceiling 2,879 s; multiples of serving cost with that machine's serving run, 8.05 x 10^4 to 9.68 x 10^4, the ceiling 7.37 x 10^4, against 1.11 x 10^5 measured (projected; prover gas did not predict time across programs at M10, H16)
```

### 6. At the end: both programs and their keys, and the release's proofs

After the documents of step 6 were committed (commit `5bda93a`): the two `PROGRAM` lines are those of section 1 and
of the two `program.txt` files, which M13 did not change, nor any file of `crates/verifier`, `crates/verifier-gemma3`,
`crates/model`, `crates/gemma3` or `crates/claim`; and `scripts/verify-release.sh` verifies the release's two files
with the verifiers of this branch, which are `main`'s (the lines the script prints for each proof, without its
transcript of versions; the whole of it is `out/m13/end-checks.txt`).

```
$ git rev-parse HEAD
5bda93ac27c6ffcc67d95ae31cc4bb82f0251e8f
$ crates/sp1/target/release/intgpt2-sp1 program
PROGRAM bytes=206464 sha256=7a0edb4884947c4f130abf306d0d6824838587b7113274ca730d7afe5b2b08ae
$ crates/sp1/target/release/intgpt2-sp1 program --arch gemma3
PROGRAM bytes=223344 sha256=452ebb60747c0d6c26af8822b7df122c86e9073560834ae8d6f6898621e420db
$ (cd crates/sp1 && cargo test --release --test program --test gemma3)
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.78s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.83s
$ git diff --stat 042ad5b -- crates/verifier crates/verifier-gemma3 crates/model crates/claim crates/gemma3 | tail -1
(no line: none of these changed)
$ scripts/verify-release.sh
## The two proof files, in out/release-v0.1.0, against release/v0.1.0/SHA256SUMS
9b636aebcd9208aa7aec76850eccae609689b89a5ed6b8aad7bf29b92b2e7e85  gpt2-124m-512x512.proof  (1276763 bytes) OK
e4ef2bc879fbcaf3aca70e2c137fe5aa87ae9e0d83d37d842488f2160ee3c1c5  gemma3-270m-512x512.proof  (1276765 bytes) OK
# GPT-2 124M, the full request of 512 + 512 tokens
## Machine and tool versions
## Build of the verifier, which needs neither the SP1 SDK nor protoc nor the Succinct toolchain
## The proof made on the GPU machine, verified here against the recorded model commitment
VERIFIED
## The changed copies, each with one thing changed
## The verifier on the proof, on changed claims, changed public values, a changed and two truncated proofs, and a caller who contradicts the request
VERIFIED
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
REFUSED claim-commitment: the proof is about another claim: another model commitment
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 464, expected 465
REFUSED claim-reply: the proof is about another claim: reply token 511 is 373, expected 374
REFUSED public-values: the public values in the file are not those the proof commits to
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
REFUSED file: not a proof file: io error: unexpected end of file
REFUSED file: not a proof file: io error: unexpected end of file
REFUSED request: the request file names another model commitment than --commitment
M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED
# Gemma 3 270M, the full request of 512 + 512 tokens
## Machine and tool versions
## Build of the verifier, which needs neither the SP1 SDK nor protoc nor the Succinct toolchain
## The proof made on the GPU machine, verified here against the recorded model commitment
VERIFIED
## The changed copies, each with one thing changed
## The verifier on the proof, on changed claims, changed public values, a changed and two truncated proofs, and a caller who contradicts the request
VERIFIED
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
REFUSED claim-commitment: the proof is about another claim: another model commitment
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 2, expected 3
REFUSED claim-reply: the proof is about another claim: reply token 511 is 1699, expected 1700
REFUSED public-values: the public values in the file are not those the proof commits to
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
REFUSED file: not a proof file: io error: unexpected end of file
REFUSED file: not a proof file: io error: unexpected end of file
REFUSED request: the request file names another model commitment than --commitment
M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED
BOTH PROOFS VERIFIED, 10 CHANGED CASES REFUSED FOR EACH
```

### 7. `scripts/test-all.sh --quick` in a fresh clone

A clone outside the working copy, at commit `75d6602`, the last that changed a script, a test or code; the commits
after it changed documents only, and `model/public.py --check` and `model/figures.py --check` passed on each of them
in the working copy. The commands, the steps and the end of the output (the whole of it is
`out/m13/fresh-clone-quick.txt`):

```
$ git clone -q <the working copy of this repository> m13-clone && cd m13-clone && git checkout -q 75d6602
$ git rev-parse HEAD
75d6602bbaf36785d30eef63563bdb7a85bf455b
$ git status --short | wc -l
       0
$ scripts/install-protoc.sh
$ scripts/m1-setup.sh --env-only
$ scripts/test-all.sh --quick
=== 1/18 cost model scripts run (model/model.py, designs.py, m0_sp1.py, m1_products.py, m1_runs.py, m2_guest.py, m3_bounds.py, m3_checked.py, m4_tamper.py, m5_proof.py, serving.py, m7_guest.py, m10_gemma3.py, m10_touched.py, m12_stage2.py, m13_precompile.py); the figures of README.md and INTEGRATION.md are those of the records (model/public.py --check), and the four figures of README.md are what model/figures.py draws from them
=== 2/18 packed kernel equals the plain loop (model/kernels)
=== 3/18 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
=== 4/18 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
=== 5/18 integer GPT-2 and integer Gemma 3, Python: primitives against the test vectors, synthetic models against plain integers; the check of the matrix products a second time in Python, on the synthetic models (convert/tests)
=== 6/18 integer GPT-2 and integer Gemma 3, Rust: the same vectors and synthetic models, the claim encoding, the native reference of a request, the check of the matrix products and the witness, and the native side of the tamper cases with a sweep over every hint of a request (crates/model, gemma3, claim, check, host), first with overflow checks, then optimised; the check again with its sums through a 256-bit multiply-add, the variant of milestone M13
=== 7/18 crates/model, crates/gemma3 and crates/check have no floating point and compile for SP1's guest target
=== 8/18 the guest in SP1's executor, in mode plain and in mode checked, equals the native forward pass on the synthetic models; claims and hints it must refuse; the tamper cases, each refused for its reason; the guest program holds no path of this machine and is the one the verifier accepts proofs of; its inner loops can be read; the command prove with SP1's mock prover (crates/sp1, crates/guest)
=== 9/18 the verifier on files that are no proofs and on forged ones, and its comparison of claims; the scripts of milestone M5 on made-up input; model/m5_proof.py on made-up lines; model/m12_proofs.py on a made-up record; model/m13_precompile.py on a made-up record and on its record; model/serving.py on made-up lines and the serving scripts (crates/verifier, tests/m5, tests/m13, tests/serving)
=== 10/18 full-size M0 exit test: skipped (--quick)
=== 11/18 M1 exit test on GPT-2 124M: skipped (--quick)
=== 12/18 M2 exit test, GPT-2 124M in the guest, mode plain: skipped (--quick)
=== 13/18 M3 exit test, GPT-2 124M in the guest, mode checked: skipped (--quick)
=== 14/18 M4 exit test, the tamper cases on GPT-2 124M in the guest: skipped (--quick)
=== 15/18 M5 exit test, part A, real proofs with SP1's CPU prover: skipped (--quick)
=== 16/18 M7 exit test, GPT-2 124M in the guest with the program of M7: skipped (--quick)
=== 17/18 M10 exit test, part A, the integer Gemma 3 270M: skipped (--quick)
=== 18/18 M12 exit test, part A, the new pass and several requests in one proof: skipped (--quick)
wall time of this script: 480 s
ALL TESTS PASSED
EXIT 0
```
