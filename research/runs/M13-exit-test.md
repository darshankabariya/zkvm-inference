# Record of milestone M13: the cost of an inner-product precompile in SP1

**State, 29 Nov 2026: in progress.** Milestone M13 of `plan/BUILD-PLAN.md` costs one inner-product operation for
SP1 without building it: SP1's precompile path read in its source (section H17 of
`research/evidence/sp1-findings.md`), the sums of the check run through SP1's existing 256-bit multiply-add in SP1's
executor, as a variant that is never the recorded program, and a projection by a script. Nothing is rented, nothing
is proved, SP1 stays the pinned crates `=6.10.0`, and neither guest program of milestone M12 changes.

No security claim is made for anything in this record. `specs/SPEC-0002-checked-matmul.md` is a draft that nobody
has reviewed. Gemma 3 270M is Google's model, released under the Gemma Terms of Use
(https://ai.google.dev/gemma/terms) with the Gemma Prohibited Use Policy; `scripts/m10-setup.sh` downloads it, and
whoever runs that script is bound by both.

Every number below is measured, with its command in the transcript, or derived by a script under `model/`, or
called an estimate or a projection.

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
$ grep -E 'elf_sha256|vkey_bytes32' crates/verifier/program.txt crates/verifier-gemma3/program.txt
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
