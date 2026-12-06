# Record of milestone M14: the prover gas of verifying a tensor-style proof in SP1's guest

**State, 7 Dec 2026: done, on the development machine.** Milestone M14 is item 11 of `plan/ROADMAP.md`, set by
decision D-024. It asks what SP1's guest spends, in prover gas, to verify a proof of the tensor work of a request made
beside the zkVM (build B of D-024). The pieces of such a verifier were measured one at a time in SP1's executor, and a
script adds them up for a full request of each model. Nothing was rented and nothing was proved: 0 GPU-hours. SP1 is
still the pinned crates `=6.10.0`. No existing crate changed, nor either guest program or its key: the code is in
`spike/m14/`, a workspace of its own.

No security claim is made for anything in this record. The parameters of the two openings below are SP1's, copied from
its source to count what a verifier hashes; no level of security is claimed for them or for anything here. No tensor
prover exists in this repository: the counts of a request are of a proof this project has not built, under the
assumptions written beside them. Gemma 3 270M is Google's model, released under the Gemma Terms of Use
(https://ai.google.dev/gemma/terms); `scripts/m10-setup.sh` downloads it, and whoever runs that script is bound by them.
This milestone used no weights of it, only its shapes.

Every number below is graded:
- **measured**, with its command in the transcript;
- **derived** by `model/m14_verifier.py`;
- **asserted**: the parameters of the two openings, from SP1's source;
- **projected**: the seconds.

## What was found

**The verifier in the guest is cheap, if its openings are batched.** The table gives the full request of 512 + 512
tokens. The main assumptions:
- every evaluation claim on a commitment is reduced to one opening;
- the field is KoalaBear's extension of degree 4;
- the Merkle trees and the transcript use Poseidon2.

| Full request, 512 + 512 tokens | GPT-2 124M, few queries | GPT-2 124M, many queries | Gemma 3 270M, few queries | Gemma 3 270M, many queries | Grade |
|---|---|---|---|---|---|
| Prover gas of verifying it in the guest | 8.70 x 10^6 PGU | 1.83 x 10^7 PGU | 1.46 x 10^7 PGU | 2.28 x 10^7 PGU | derived |
| The proof the guest reads | 0.69 MB | 2.76 MB | 1.19 MB | 3.12 MB | derived |
| Against the full request of M12: 21,435,735,219 and 38,160,813,209 PGU (measured) | 0.041 % | 0.085 % | 0.038 % | 0.060 % | derived |
| Seconds at the rate of that request on M12's third machine | 1.00 s | 2.10 s | 1.66 s | 2.59 s | projected, if proving time follows prover gas |
| Band of D-024 | under 3 x 10^8 | under 3 x 10^8 | under 3 x 10^8 | under 3 x 10^8 | derived |

**What D-024's rule gives.** For GPT-2 124M the figure is under 3 x 10^8 PGU with both opening costs, which by
D-024's rule points to build B. Item 11's stop rule, over 10^9 PGU with both, was not met. The seconds are of the
verifier's gas alone, at the rate of a proof 1,172 to 2,615 times larger in gas (derived). On that same machine
SP1's compressed proof of the smallest program of this repository took 1.606 s (`docs/05-open-questions.md`, Q28,
measured). At this size, the time of a proof is not the time of its gas.

**Two things decide the band.**
- **Batched openings.** With one opening per evaluation claim (1,109 for GPT-2 124M), the same verifier costs
  4.92 x 10^9 and 9.80 x 10^9 PGU, over 10^9 (derived). With one claim per head and one lookup argument per table and
  layer, but the openings still two, it costs 2.47 x 10^7 and 3.43 x 10^7. The number of openings decides the band;
  how the claims are grouped does not.
- **The model commitment.** The recorded programs check the model commitment of D-009 by hashing the whole weights
  file with SHA-256 in the guest. Kept as it is, that alone adds 1.80 x 10^9 PGU a request for GPT-2 124M and
  3.84 x 10^9 for Gemma 3 270M (projected, at M0's rate), over 10^9 by itself. Build B stays in the lower band only
  if the guest checks a commitment fixed once per model, for example the root of the weights' tensor commitment
  published beside the SHA-256 of D-009. That changes the claim of SPEC-0001 and is not decided here
  (`docs/05-open-questions.md`, Q29).

**Nothing else tried moves the band** (derived; the transcript's last section, "Derived figures", gives each
case):
- trees and transcript of SHA-256: at most 1.84 x 10^8 PGU, Gemma 3 270M with many queries;
- the sumcheck in 2^61 - 1 or in Goldilocks^2;
- a request's tensors 1 or 16 times its hints, instead of 4;
- the tables exp and gelu evaluated in the guest.

**Unit costs.** Each is two runs, with and without the measured thing (measured); a unit is their difference over
the number of units (derived). The cycles of every run are in the transcript's RESULT lines.

| A Merkle path | Depth 20 | Depth 24 | A level |
|---|---|---|---|
| Poseidon2, SP1's precompile (D-011) | 2,244.9 PGU, 1,410.0 cycles | 2,634.8 PGU, 1,638.3 cycles | 97.48 PGU: one call |
| SHA-256, SP1's precompiles (D-009) | 45,485.6 PGU, 27,660.5 cycles | 54,493.3 PGU, 33,112.6 cycles | 2,251.92 PGU: two compressions of 1,125.96 |

| A sumcheck round with its transcript, PGU (cycles) | Degree 2, Poseidon2 | Degree 3, Poseidon2 | Degree 2, SHA-256 | Degree 3, SHA-256 |
|---|---|---|---|---|
| 2^61 - 1, the field of the check | 276.3 (275) | 368.4 (366) | 2,543.4 (1,710) | 2,657.4 (1,821) |
| KoalaBear^4 | 767.6 (730) | 1,160.9 (1,112) | 2,878.1 (2,006) | 3,274.6 (2,395) |
| Goldilocks^2 | 624.1 (625) | 944.0 (972) | 2,727.7 (1,913) | 3,039.5 (2,255) |

| An inner product against challenges, PGU an element, 2^16 and 2^20 elements | The table of the challenges | The table and the product | The multiply-add alone (2^20) |
|---|---|---|---|
| 2^61 - 1 | 36.638 and 36.624 | 58.721 and 58.708 | 22.084 |
| KoalaBear^4 | 164.323 and 164.301 | 194.395 and 194.369 | 30.068 |
| Goldilocks^2 | 124.268 and 124.248 | 158.561 and 158.541 | 34.293 |

| A proof read as input, PGU a byte | 1 MB | 16 MB |
|---|---|---|
| Read | 0.000 | 0.000 |
| Each 8-byte word touched once | 1.628 | 1.628 |
| Hashed with Poseidon2, as words below q, 32 bytes a call | 2.317 | 2.317 |
| Hashed with SP1's `Poseidon2ByteHash`, 24 bytes a call after a block of the length | 4.510 | 4.510 |
| Hashed with SHA-256 | 12.685 | 12.685 |

- **SHA-256** costs 12.685 PGU a byte here, as at milestone M0 on 100 MB (`model/m0_sp1.py`).
- **Reading costs nothing in SP1's report.** The report leaves out the rows that initialise and finalise each word of
  the input (M0): 11.10 PGU a word, 1.387 a byte by SP1's formula (derived, `model/m0_sp1.py`). The script adds them
  for every byte of the proof: 962,880 to 4,334,812 PGU of the four figures above.
- **The read of an inner product's values** costs 0.013 to 0.020 PGU an element at 2^16 and 0.001 at 2^20, for the
  same reason.

## The question

D-024 chooses between two ways to build Stage 4:
- **A:** tensor tables inside SP1's proof, in the fork that Stage 3 starts;
- **B:** a tensor proof made beside the zkVM by a prover of this project, which the guest verifies, with SP1 as
  released.

Build B rests on one number nobody had measured: the prover gas of that verifier in the guest. The rule for GPT-2
124M's full request, with both opening costs:
- over 10^9 PGU: A;
- under 3 x 10^8 PGU: B;
- between the two: item 9's note decides.

This record measures the verifier's pieces and adds them up. It does not build the tensor proof, and it says nothing
about whether one would be sound.

## How the figure is made

**The measurements.** The guest `m14-guest` (`spike/m14/guest`) has four modes: Merkle paths, sumcheck rounds, an
inner product with its table of challenges, and reading a proof. Its code is the library `spike/m14/verify`, which
the host runs too.
- **Two runs a measurement.** Each measurement is two runs of the same program, the measured buffer empty and full;
  the difference over the units is the unit's cost (the method of M0).
- **Checked against the host.** Every run's output is checked against the same computation on the host, with SP1's
  Poseidon2 computed natively by `sp1-primitives`.
- **Tests.** The tests run every mode at small sizes, refuse a changed path or round with exit code 1, and compare
  the fields with 128-bit remainders and the schoolbook product. The script checks that both extensions are fields.
- **Precompile calls.** Every run made the calls of SP1's precompiles its input asks for, and `model/m14_verifier.py`
  checks this.
- **Determinism.** Two runs of all 44 measurements before this one gave the same cycles and gas, wall times aside:
  the executor is deterministic.

**The counts of a request** (derived; the shapes come from `model/m1_products.py`, `model/designs.py` and
`model/m10_gemma3.py`):

| | GPT-2 124M | Gemma 3 270M |
|---|---|---|
| Matrix-product claims: the heads of a layer in one claim, or one claim a head | 73 or 337 | 109 or 217 |
| Their sumcheck rounds of degree 2 | 779 or 3,155 | 1,181 or 2,261 |
| Lookup claims: exp, gelu, range | 75,571,200; 37,748,736; 221,406,208 | 37,785,600; 37,748,736; 452,497,408 |
| Lookup arguments: one a table, or one a table and layer | 3 or 37 | 3 or 55 |
| Their rounds of degree 3 | 1,216 or 11,153 | 1,218 or 16,196 |
| Evaluation claims, batched or not | 227 or 1,109 | 335 or 797 |
| Committed: the weights; the request's tensors | 2^27; 2^30 elements | 2^29; 2^31 elements |
| Openings, batched or not | 2 or 1,109 | 2 or 797 |

The assumptions behind the counts:
- **A matrix-product claim** is checked by a sumcheck over its inner dimension (Thaler, 2013, below): one round of
  degree 2 a bit of the dimension, and one more for the two values it ends with.
- **A lookup claim** is one value looked up:
  - exp: one an attention weight;
  - gelu: one an input of GELU;
  - range: one a result of a product, which is rounded and clamped, and one a logit of a reply position, compared
    with the top one.

  The other roundings of SPEC-0003 and SPEC-0004 are left out: they would change an argument's rounds only through a
  logarithm.
- **An argument** is a GKR-style sumcheck over a binary tree of the claims and the table, depth d: d(d+1)/2 + d rounds
  of degree 3. This is an assumption of this script, not taken from a source.
- **Evaluation claims.** A product leaves three evaluation claims (its result and its two operands). An argument
  leaves three (the values, their multiplicities, the table), except the range table, which the verifier computes.
- **The request's tensors** are taken as four times its hints: the hints, the activations entering the products,
  and the columns of the lookups.
- **Batched** means that every evaluation claim on one commitment is reduced to one point by a sumcheck of one round a
  variable. A request then has two openings, one of the weights and one of its tensors.
- **The public input** is the 1,024 tokens, which the guest evaluates by an inner product.

**One opening.** Its queries and trees follow SP1's two verifiers (next section). The gas of one path is the sum of
these parts:
- the rest of a path: 295.2 PGU, measured as the gas of a path less its levels;
- one level per unit of the tree's height, at 97.48 PGU;
- a leaf of w elements hashed by the sponge, ceil(w/8) calls at 74.1 PGU;
- the leaf's elements folded at 30.068 PGU each. That is the multiply-add in KoalaBear^4, an upper bound: a leaf of
  the base field needs a cheaper product.

Each opening also pays:
- its own sumcheck, one round of degree 2 a variable. For BaseFold this is an upper bound, since its rounds are
  linear.
- for WHIR, its final polynomial and the points of its queries.

Every path is counted alone, with no node shared between paths: an upper bound.

## The two opening costs and their sources (asserted)

| | Few queries | Many queries |
|---|---|---|
| Scheme, as SP1 6.10.0 implements it | WHIR (crate `slop-whir`) | BaseFold (crate `slop-basefold`) with the parameters of SP1's core prover |
| Parameters | `big_beautiful_whir_config` (`src/config.rs`, 78 to 121): folding factor 4, the first tree of height 21 with leaves of 2^(n - 20) elements, then 84, 21, 12 and 9 queries on trees of height 21, 20, 19 and 18 | `core_fri_config` (`sp1-primitives`, `src/fri_params.rs`, 5, 9 to 15 and 44 to 59): rate 1/4, 124 queries, one tree of height 23 with rows of 2^(n - 21) elements, then 21 trees of height 22 down to 2; columns of 2^21 (`sp1-prover`, `src/components.rs`, 16) |
| What SP1 uses it for | a benchmark test of 2^28 elements, ignored by default (`slop-whir`, `src/prover.rs`, 1299 to 1304) | the verifier of SP1's core proofs (`sp1-prover`, `src/components.rs`, 59 to 66) |
| Verifier read | `src/verifier.rs`, 276 to 371 and 470 to 495 | `src/verifier.rs`, 228 to 285 and 321 to 420 |
| Calls of Poseidon2 for one opening of 2^27 elements | 4,254 | 37,696 |
| The same for 2^31 elements | 24,414 | 52,576 |

**Where the trees come from.** Both use the Merkle trees of `slop-merkle-tree` (`src/tcs.rs`, 102 to 175: every path
is checked alone). The hasher and compressor are those of `slop-koala-bear` (`src/koala_bear_poseidon2.rs`, 33 and
34): a leaf is hashed by a sponge of rate 8, two digests are compressed by one permutation.

**The crates read.** They were read in cargo's registry on 7 Dec 2026, as published on crates.io at version 6.10.0;
docs.rs shows their files, for example https://docs.rs/crate/slop-whir/6.10.0/source/src/config.rs. Their
`.cargo_vcs_info.json` names commit `d83ed91` or `3c3aab8` of https://github.com/succinctlabs/sp1. For some of them
it says the tree had changes when the crate was packaged. The lines cited here are the crates' own. Every file, with
its SHA-256, is in `research/evidence/sp1-findings.md`, H20.

**Other sources.**
- **The 124 queries** are SP1's own figure: `unique_decoding_queries(2)` of SP1's formula, which the script
  evaluates.
- **WHIR** is the scheme of Arnon, Chiesa, Fenzi and Yogev (https://eprint.iacr.org/2024/1586). Its abstract page
  was read on 7 Dec 2026; the paper itself was not read, because its server refused the automated fetch. No figure
  of the paper is used.
- **The sumcheck of a matrix product** is Thaler's special-purpose protocol for matrix multiplication: J. Thaler,
  "Time-Optimal Interactive Proofs for Circuit Evaluation", https://arxiv.org/abs/1304.3812 (first version
  13 Apr 2013, fourth 8 Feb 2017); its abstract page was read on 7 Dec 2026.

## What was not measured, and what is left open

- **No tensor proof.** No tensor proof was made or verified: the counts are of a proof this project has not built.
  How fast a tensor prover runs (Q26) and which commitment suits both sides (Q27) are open. Item 9's note compares
  the builds.
- **The openings are counted, not run.** They are asserted: counted from SP1's parameters by this script's reading of
  two verifiers, not by running those verifiers in the guest.
- **The binding of the model commitment** (above; Q29) is the open decision that matters most for build B.
- **Each opening as its own proof.** WHIR in SP1 can open several commitments with the same queries (its verifier
  loops over them), which the script does not use: it counts each opening as its own.
- **No security level** for any parameter set, and nothing about soundness.
- **The stretch** of item 11, a toy that proves C = A x B for a small matrix and verifies it in the guest against
  Merkle roots, was not made.
- **Machines differ.** The seconds are of M12's third machine, at the rate of its full request. Prover gas did not
  predict proving time across programs at M10 (`research/evidence/sp1-findings.md`, H16).

## What the exit test asks, and where it is shown

| The exit test of item 11 (`plan/ROADMAP.md`) | Where |
|---|---|
| Each measurement with its command, cycles and prover gas: Merkle paths of depth 20 and 24 with SHA-256 and Poseidon2; sumcheck rounds of degree 2 and 3 with their transcripts in the three fields; inner products of 2^16 and 2^20; a proof of 1 MB and 16 MB read with and without hashing | the transcript: the RESULT lines, each after its command |
| `model/m14_verifier.py`: counts, the gas for two opening costs, against the full request, the seconds, the band | the transcript, "Derived figures"; "What was found" |
| The code in `spike/m14/`, its own workspace; no existing crate changed; both programs and keys unchanged | `spike/m14/`; the pull request touches nothing under `crates/` or `programs/` |
| The figures in `RESULTS.md` and `docs/02-designs.md`, "Design 4", and nowhere else; Q25 in `docs/05-open-questions.md`; item 11 done and M14 in "Done" in `plan/ROADMAP.md`; a line in `research/log.md` | those files |
| `python3 -I model/public.py --check` and `scripts/test-all.sh --quick` pass | the pull request |
| A pull request in the private repository from the dated branch, not merged | `m14-verifier-gas-2026-12-07` |

## How to read it

- **Commands and output.** Lines starting with `$` are commands, typed at the root of the repository, or the
  command `m14` of `spike/m14/target/release`. What follows is their output, scrubbed of the laptop's paths
  (`scrub` in `scripts/env.sh`).
- **RESULT lines.** A RESULT line holds both runs of a measurement:
  - `cycles_0`, `gas_0`: the run without the measured thing;
  - `cycles_n`, `gas_n`: the run with it;
  - the calls of SP1's precompiles in each run;
  - the difference over `units`.

  `model/m14_verifier.py` reads these lines and refuses a line whose figures do not add up.
- **The commit.** The run was made at commit `e5c69c8`, with the files of the spike, the script and the costing as
  committed (the transcript's `git status`).

## Transcript

The whole output of `scripts/m14-exit-test.sh`, run once on the development machine in 19 s; it ended with exit code
0.

```

## Machine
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

## Tool versions
$ rustc --version
rustc 1.100.0 (0ef1bc386 2026-11-09)
$ cargo --version
cargo 1.100.0 (3acc79c0c 2026-11-05)
$ cargo prove --version
cargo-prove sp1 (d83ed91 2026-10-23T15:22:23.918277000Z)
$ rustc +succinct --version
rustc 1.96.0-dev
$ python3 --version
Python 3.14.7
$ git rev-parse --short HEAD
e5c69c8
$ git status --porcelain -- spike/m14 model/m14_verifier.py scripts/m14-exit-test.sh
(no line: spike/m14, model/m14_verifier.py and this script are those of the commit)

## Build spike/m14: the host, and the guest through host/build.rs
$ (cd spike/m14 && cargo build --release --locked)
warning: m14-host@0.1.0: rustc +succinct --version: "rustc 1.96.0-dev\n"
warning: m14-host@0.1.0: m14-guest built at 2026-12-07 02:09:28
    Finished `release` profile [optimized] target(s) in 0.54s
warning: the following packages contain code that will be rejected by a future version of Rust: proc-macro-error2 v2.0.1

## Tests of spike/m14: the fields, the transcripts and the paths natively; every mode of the guest against the native computation; a changed path or round refused
$ (cd spike/m14 && cargo test --release --locked)
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test the_plan_is_what_the_exit_test_records ... ok
test the_program_holds_no_path_of_this_machine ... ok
test a_changed_path_or_round_is_refused ... ok
test every_mode_equals_the_native_computation ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.49s
test transcript::tests::a_round_is_cut_into_blocks_of_eight_limbs ... ok
test transcript::tests::blocks_per_round ... ok
test transcript::tests::the_byte_hash_starts_with_the_length ... ok
test field::tests::bounds_of_the_lazy_sums ... ok
test field::tests::words_limbs_and_bytes_round_trip ... ok
test eq::tests::the_table_is_the_product_formula ... ok
test field::tests::m61_against_remainders ... ok
test field::tests::goldilocks_against_remainders ... ok
test merkle::tests::a_sha_path_is_the_tree_it_comes_from ... ok
test field::tests::koalabear_against_remainders ... ok
test field::tests::a_value_out_of_range_is_refused - should panic ... ok
test field::tests::inner_products_against_one_product_at_a_time ... ok
test sumcheck::tests::interpolation_is_evaluation ... ok
test field::tests::extensions_against_the_schoolbook ... ok
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

## The guest program
$ <repo>/spike/m14/target/release/m14 program
PROGRAM bytes=123488 sha256=71fa3f95c2a22e9a02c4a99b7924f931c201f4168e058d191e80fba7c3928c6e

## The measurements: each a run without the measured thing and one with it, in SP1's executor with gas estimation on
$ m14 all
PROGRAM bytes=123488 sha256=71fa3f95c2a22e9a02c4a99b7924f931c201f4168e058d191e80fba7c3928c6e
$ m14 merkle sha256 20 100
RESULT merkle hash=sha256 depth=20 unit=path units=100 cycles_0=1321 gas_0=3471 cycles_n=2767375 gas_n=4552029 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=4001 sha_compress_n=4001 cycles_per_unit=27660.540 gas_per_unit=45485.580 wall_n_s=0.060
$ m14 merkle sha256 24 100
RESULT merkle hash=sha256 depth=24 unit=path units=100 cycles_0=1321 gas_0=3471 cycles_n=3312585 gas_n=5452798 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=4801 sha_compress_n=4801 cycles_per_unit=33112.640 gas_per_unit=54493.270 wall_n_s=0.070
$ m14 merkle poseidon2 20 100
RESULT merkle hash=poseidon2 depth=20 unit=path units=100 cycles_0=1341 gas_0=3487 cycles_n=142345 gas_n=227976 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=2000 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=1410.040 gas_per_unit=2244.890 wall_n_s=0.008
$ m14 merkle poseidon2 24 100
RESULT merkle hash=poseidon2 depth=24 unit=path units=100 cycles_0=1341 gas_0=3487 cycles_n=165167 gas_n=266969 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=2400 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=1638.260 gas_per_unit=2634.820 wall_n_s=0.009
$ m14 sumcheck m61 2 poseidon2 1000
RESULT sumcheck field=m61 degree=2 transcript=poseidon2 unit=round units=1000 cycles_0=1437 gas_0=3625 cycles_n=276465 gas_n=279925 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=2000 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=275.028 gas_per_unit=276.300 wall_n_s=0.010
$ m14 sumcheck m61 2 sha256 1000
RESULT sumcheck field=m61 degree=2 transcript=sha256 unit=round units=1000 cycles_0=1431 gas_0=3621 cycles_n=1711460 gas_n=2546989 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=2001 sha_compress_n=2001 cycles_per_unit=1710.029 gas_per_unit=2543.368 wall_n_s=0.037
$ m14 sumcheck m61 3 poseidon2 1000
RESULT sumcheck field=m61 degree=3 transcript=poseidon2 unit=round units=1000 cycles_0=1437 gas_0=3625 cycles_n=367465 gas_n=372003 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=2000 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=366.028 gas_per_unit=368.378 wall_n_s=0.011
$ m14 sumcheck m61 3 sha256 1000
RESULT sumcheck field=m61 degree=3 transcript=sha256 unit=round units=1000 cycles_0=1431 gas_0=3621 cycles_n=1822460 gas_n=2661017 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=2001 sha_compress_n=2001 cycles_per_unit=1821.029 gas_per_unit=2657.396 wall_n_s=0.038
$ m14 sumcheck kb4 2 poseidon2 1000
RESULT sumcheck field=kb4 degree=2 transcript=poseidon2 unit=round units=1000 cycles_0=1460 gas_0=3683 cycles_n=731487 gas_n=771296 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=2000 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=730.027 gas_per_unit=767.613 wall_n_s=0.016
$ m14 sumcheck kb4 2 sha256 1000
RESULT sumcheck field=kb4 degree=2 transcript=sha256 unit=round units=1000 cycles_0=1450 gas_0=3676 cycles_n=2007478 gas_n=2881766 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=2001 sha_compress_n=2001 cycles_per_unit=2006.028 gas_per_unit=2878.090 wall_n_s=0.041
$ m14 sumcheck kb4 3 poseidon2 1000
RESULT sumcheck field=kb4 degree=3 transcript=poseidon2 unit=round units=1000 cycles_0=1460 gas_0=3683 cycles_n=1113487 gas_n=1164547 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=2000 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=1112.027 gas_per_unit=1160.864 wall_n_s=0.022
$ m14 sumcheck kb4 3 sha256 1000
RESULT sumcheck field=kb4 degree=3 transcript=sha256 unit=round units=1000 cycles_0=1450 gas_0=3676 cycles_n=2396478 gas_n=3278269 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=2001 sha_compress_n=2001 cycles_per_unit=2395.028 gas_per_unit=3274.593 wall_n_s=0.046
$ m14 sumcheck gl2 2 poseidon2 1000
RESULT sumcheck field=gl2 degree=2 transcript=poseidon2 unit=round units=1000 cycles_0=1449 gas_0=3644 cycles_n=626479 gas_n=627746 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=3000 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=625.030 gas_per_unit=624.102 wall_n_s=0.016
$ m14 sumcheck gl2 2 sha256 1000
RESULT sumcheck field=gl2 degree=2 transcript=sha256 unit=round units=1000 cycles_0=1441 gas_0=3639 cycles_n=1914469 gas_n=2731380 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=2001 sha_compress_n=2001 cycles_per_unit=1913.028 gas_per_unit=2727.741 wall_n_s=0.039
$ m14 sumcheck gl2 3 poseidon2 1000
RESULT sumcheck field=gl2 degree=3 transcript=poseidon2 unit=round units=1000 cycles_0=1449 gas_0=3644 cycles_n=973479 gas_n=947652 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=3000 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=972.030 gas_per_unit=944.008 wall_n_s=0.020
$ m14 sumcheck gl2 3 sha256 1000
RESULT sumcheck field=gl2 degree=3 transcript=sha256 unit=round units=1000 cycles_0=1441 gas_0=3639 cycles_n=2256469 gas_n=3043158 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=2001 sha_compress_n=2001 cycles_per_unit=2255.028 gas_per_unit=3039.519 wall_n_s=0.044
$ m14 inner m61 read 16
RESULT inner field=m61 step=read n=16 unit=value units=65535 cycles_0=1437 gas_0=3596 cycles_n=1991 gas_n=4444 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=0.008 gas_per_unit=0.013 wall_n_s=0.005
$ m14 inner m61 read 20
RESULT inner field=m61 step=read n=20 unit=value units=1048575 cycles_0=1437 gas_0=3596 cycles_n=2019 gas_n=4546 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=0.001 gas_per_unit=0.001 wall_n_s=0.011
$ m14 inner m61 table 16
RESULT inner field=m61 step=table n=16 unit=value units=65535 cycles_0=2033 gas_0=4176 cycles_n=2099891 gas_n=2405235 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=32.011 gas_per_unit=36.638 wall_n_s=0.035
$ m14 inner m61 table 20
RESULT inner field=m61 step=table n=20 unit=value units=1048575 cycles_0=2033 gas_0=4176 cycles_n=33557239 gas_n=38407410 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=32.001 gas_per_unit=36.624 wall_n_s=0.493
$ m14 inner m61 product 16
RESULT inner field=m61 step=product n=16 unit=value units=65535 cycles_0=1976 gas_0=4146 cycles_n=3027528 gas_n=3852446 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=46.167 gas_per_unit=58.721 wall_n_s=0.046
$ m14 inner m61 product 20
RESULT inner field=m61 step=product n=20 unit=value units=1048575 cycles_0=1976 gas_0=4146 cycles_n=48401036 gas_n=61564073 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=46.157 gas_per_unit=58.708 wall_n_s=0.689
$ m14 inner kb4 read 16
RESULT inner field=kb4 step=read n=16 unit=value units=65535 cycles_0=1444 gas_0=3591 cycles_n=2159 gas_n=4907 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=0.011 gas_per_unit=0.020 wall_n_s=0.005
$ m14 inner kb4 read 20
RESULT inner field=kb4 step=read n=20 unit=value units=1048575 cycles_0=1444 gas_0=3591 cycles_n=2227 gas_n=5125 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=0.001 gas_per_unit=0.001 wall_n_s=0.009
$ m14 inner kb4 table 16
RESULT inner field=kb4 step=table n=16 unit=value units=65535 cycles_0=2071 gas_0=4195 cycles_n=9309067 gas_n=10773074 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=142.016 gas_per_unit=164.323 wall_n_s=0.137
$ m14 inner kb4 table 20
RESULT inner field=kb4 step=table n=20 unit=value units=1048575 cycles_0=2071 gas_0=4195 cycles_n=148900887 gas_n=172285873 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=142.001 gas_per_unit=164.301 wall_n_s=2.128
$ m14 inner kb4 product 16
RESULT inner field=kb4 step=product n=16 unit=value units=65535 cycles_0=2459 gas_0=4551 cycles_n=11275717 gas_n=12744228 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=172.019 gas_per_unit=194.395 wall_n_s=0.164
$ m14 inner kb4 product 20
RESULT inner field=kb4 step=product n=20 unit=value units=1048575 cycles_0=2459 gas_0=4551 cycles_n=180358737 gas_n=203815259 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=172.001 gas_per_unit=194.369 wall_n_s=2.570
$ m14 inner gl2 read 16
RESULT inner field=gl2 step=read n=16 unit=value units=65535 cycles_0=1446 gas_0=3593 cycles_n=2065 gas_n=4817 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=0.009 gas_per_unit=0.019 wall_n_s=0.005
$ m14 inner gl2 read 20
RESULT inner field=gl2 step=read n=20 unit=value units=1048575 cycles_0=1446 gas_0=3593 cycles_n=2109 gas_n=5011 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=0.001 gas_per_unit=0.001 wall_n_s=0.011
$ m14 inner gl2 table 16
RESULT inner field=gl2 step=table n=16 unit=value units=65535 cycles_0=2059 gas_0=4183 cycles_n=8063715 gas_n=8148056 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=123.013 gas_per_unit=124.268 wall_n_s=0.118
$ m14 inner gl2 table 20
RESULT inner field=gl2 step=table n=20 unit=value units=1048575 cycles_0=2059 gas_0=4183 cycles_n=128977731 gas_n=130287666 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=123.001 gas_per_unit=124.248 wall_n_s=1.833
$ m14 inner gl2 product 16
RESULT inner field=gl2 step=product n=16 unit=value units=65535 cycles_0=2076 gas_0=4254 cycles_n=9898711 gas_n=10395539 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=151.013 gas_per_unit=158.561 wall_n_s=0.144
$ m14 inner gl2 product 20
RESULT inner field=gl2 step=product n=20 unit=value units=1048575 cycles_0=2076 gas_0=4254 cycles_n=158337847 gas_n=166246846 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=151.001 gas_per_unit=158.541 wall_n_s=2.223
$ m14 proof read 1000000
RESULT proof step=read bytes=1000000 unit=byte units=1000000 cycles_0=1284 gas_0=3431 cycles_n=1284 gas_n=3431 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=0.000 gas_per_unit=0.000 wall_n_s=0.006
$ m14 proof read 16000000
RESULT proof step=read bytes=16000000 unit=byte units=16000000 cycles_0=1284 gas_0=3431 cycles_n=1284 gas_n=3431 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=0.000 gas_per_unit=0.000 wall_n_s=0.016
$ m14 proof touch 1000000
RESULT proof step=touch bytes=1000000 unit=byte units=1000000 cycles_0=1359 gas_0=3487 cycles_n=501362 gas_n=1631108 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=0.500 gas_per_unit=1.628 wall_n_s=0.012
$ m14 proof touch 16000000
RESULT proof step=touch bytes=16000000 unit=byte units=16000000 cycles_0=1359 gas_0=3487 cycles_n=8001362 gas_n=26045401 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=0 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=0.500 gas_per_unit=1.628 wall_n_s=0.124
$ m14 proof poseidon2-words 1000000
RESULT proof step=poseidon2-words bytes=1000000 unit=byte units=1000000 cycles_0=1387 gas_0=3521 cycles_n=907644 gas_n=2320279 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=31250 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=0.906 gas_per_unit=2.317 wall_n_s=0.049
$ m14 proof poseidon2-words 16000000
RESULT proof step=poseidon2-words bytes=16000000 unit=byte units=16000000 cycles_0=1387 gas_0=3521 cycles_n=14501394 gas_n=37071710 poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n=500000 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=0.906 gas_per_unit=2.317 wall_n_s=0.739
$ m14 proof poseidon2-bytes 1000000
RESULT proof step=poseidon2-bytes bytes=1000000 unit=byte units=1000000 cycles_0=1402 gas_0=3533 cycles_n=2918165 gas_n=4513893 poseidon2_0=1 sha_extend_0=1 sha_compress_0=1 poseidon2_n=41668 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=2.917 gas_per_unit=4.510 wall_n_s=0.092
$ m14 proof poseidon2-bytes 16000000
RESULT proof step=poseidon2-bytes bytes=16000000 unit=byte units=16000000 cycles_0=1402 gas_0=3533 cycles_n=46668165 gas_n=72167954 poseidon2_0=1 sha_extend_0=1 sha_compress_0=1 poseidon2_n=666668 sha_extend_n=1 sha_compress_n=1 cycles_per_unit=2.917 gas_per_unit=4.510 wall_n_s=1.407
$ m14 proof sha256 1000000
RESULT proof step=sha256 bytes=1000000 unit=byte units=1000000 cycles_0=2217 gas_0=5168 cycles_n=3408756 gas_n=12690531 poseidon2_0=0 sha_extend_0=2 sha_compress_0=2 poseidon2_n=0 sha_extend_n=15627 sha_compress_n=15627 cycles_per_unit=3.407 gas_per_unit=12.685 wall_n_s=0.106
$ m14 proof sha256 16000000
RESULT proof step=sha256 bytes=16000000 unit=byte units=16000000 cycles_0=2217 gas_0=5168 cycles_n=54502506 gas_n=202967720 poseidon2_0=0 sha_extend_0=2 sha_compress_0=2 poseidon2_n=0 sha_extend_n=250002 sha_compress_n=250002 cycles_per_unit=3.406 gas_per_unit=12.685 wall_n_s=1.691
       16.55 real        16.06 user         0.52 sys
          2374221824  maximum resident set size
          1767557352  peak memory footprint

## Derived figures, from the RESULT lines above
$ python3 -I model/m14_verifier.py <log of this run>
== the measurements (measured: two runs each in SP1 6.10.0's executor with gas estimation on)
   44 pairs of runs of one guest program, 123,488 bytes, SHA-256 71fa3f95c2a22e9a..., each with the calls of SP1's precompiles its input asks for
== unit costs (derived: the difference of the two runs over the units)
   a Merkle path of Poseidon2: depth 20 2,244.9 PGU (1,410.0 cycles), depth 24 2,634.8; a level 97.48 PGU (one call of the precompile), the rest of a path 295.2
   a Merkle path of SHA-256: depth 20 45,485.6 PGU (27,660.5 cycles), depth 24 54,493.3; a level 2,251.92 PGU (two compressions), the rest of a path 447.1
   a hash: Poseidon2 97.48 PGU a call; SHA-256 1,125.96 PGU a compression; a level of SHA-256 costs 23.1 times one of Poseidon2
   a sumcheck round with its transcript, PGU (cycles):
      2^61 - 1      degree 2, Poseidon2 276.3 (275); degree 3, Poseidon2 368.4 (366); degree 2, SHA-256 2,543.4 (1,710); degree 3, SHA-256 2,657.4 (1,821)
      KoalaBear^4   degree 2, Poseidon2 767.6 (730); degree 3, Poseidon2 1,160.9 (1,112); degree 2, SHA-256 2,878.1 (2,006); degree 3, SHA-256 3,274.6 (2,395)
      Goldilocks^2  degree 2, Poseidon2 624.1 (625); degree 3, Poseidon2 944.0 (972); degree 2, SHA-256 2,727.7 (1,913); degree 3, SHA-256 3,039.5 (2,255)
   an inner product with its table of challenges, PGU an element at 2^16 and 2^20 elements:
      2^61 - 1      read 0.013 and 0.001; table 36.638 and 36.624; product 58.721 and 58.708; the multiply-add alone 22.084
      KoalaBear^4   read 0.020 and 0.001; table 164.323 and 164.301; product 194.395 and 194.369; the multiply-add alone 30.068
      Goldilocks^2  read 0.019 and 0.001; table 124.268 and 124.248; product 158.561 and 158.541; the multiply-add alone 34.293
   a proof read as input, PGU a byte at 1 MB and 16 MB: read 0.000 and 0.000; touch 1.628 and 1.628; poseidon2-words 2.317 and 2.317; poseidon2-bytes 4.510 and 4.510; sha256 12.685 and 12.685
      SHA-256 at milestone M0, 100 MB: 12.685 PGU a byte (model/m0_sp1.py); here 12.685
      a call of Poseidon2 on 8 words read: 74.1 PGU
   rows of the input that SP1's report leaves out (model/m0_sp1.py): 11.10 PGU a word of 8 bytes, 1.387 a byte; reading alone costs 1.387 PGU a byte with them, touching each word once 3.015
   the extensions are fields (x^D - w irreducible, by Euler's criterion): KoalaBear^4 yes, Goldilocks^2 yes
== two opening costs (asserted: SP1 6.10.0's parameters, counted by this script's reading of its verifiers; no security level is claimed for either)
   few queries: WHIR, slop-whir 6.10.0, src/config.rs, lines 78 to 121, big_beautiful_whir_config
      2^27 elements: 126 paths (84 x height 21 x leaf 128, 21 x height 20 x leaf 64, 12 x height 19 x leaf 64, 9 x height 18 x leaf 64): 4,254 calls of Poseidon2, 20,532 elements folded, 0.14 MB; 1,050,760 PGU without the input rows (derived)
      2^29 elements: 126 paths (84 x height 21 x leaf 512, 21 x height 20 x leaf 64, 12 x height 19 x leaf 64, 9 x height 18 x leaf 64): 8,286 calls of Poseidon2, 53,292 elements folded, 0.27 MB; 2,336,256 PGU without the input rows (derived)
      2^30 elements: 126 paths (84 x height 21 x leaf 1024, 21 x height 20 x leaf 64, 12 x height 19 x leaf 64, 9 x height 18 x leaf 64): 13,662 calls of Poseidon2, 96,552 elements folded, 0.44 MB; 4,036,342 PGU without the input rows (derived)
      2^31 elements: 126 paths (84 x height 21 x leaf 2048, 21 x height 20 x leaf 64, 12 x height 19 x leaf 64, 9 x height 18 x leaf 64): 24,414 calls of Poseidon2, 182,820 elements folded, 0.78 MB; 7,428,170 PGU without the input rows (derived)
   many queries: BaseFold with SP1's core parameters, sp1-primitives 6.10.0, src/fri_params.rs, core_fri_config
      2^27 elements: 2,728 paths (124 x height 23 x leaf 64, 124 x height 22 x leaf 8, 124 x height 21 x leaf 8, 124 x height 20 x leaf 8, and 18 trees more): 37,696 calls of Poseidon2, 13,144 elements folded, 1.21 MB; 4,812,108 PGU without the input rows (derived)
      2^29 elements: 2,728 paths (124 x height 23 x leaf 256, 124 x height 22 x leaf 8, 124 x height 21 x leaf 8, 124 x height 20 x leaf 8, and 18 trees more): 40,672 calls of Poseidon2, 36,952 elements folded, 1.30 MB; 5,750,143 PGU without the input rows (derived)
      2^30 elements: 2,728 paths (124 x height 23 x leaf 512, 124 x height 22 x leaf 8, 124 x height 21 x leaf 8, 124 x height 20 x leaf 8, and 18 trees more): 44,640 calls of Poseidon2, 68,696 elements folded, 1.43 MB; 6,999,576 PGU without the input rows (derived)
      2^31 elements: 2,728 paths (124 x height 23 x leaf 1024, 124 x height 22 x leaf 8, 124 x height 21 x leaf 8, 124 x height 20 x leaf 8, and 18 trees more): 52,576 calls of Poseidon2, 132,184 elements folded, 1.68 MB; 9,497,676 PGU without the input rows (derived)
   BaseFold's queries: unique_decoding_queries(2) = 124; SP1's Merkle trees: a leaf by a sponge of rate 8, a level by one permutation; each path checked alone (no shared nodes)
== the gas of verifying a full request in the guest (main: batched; KoalaBear^4; trees and transcript of Poseidon2; the request's tensors 4 times its hints)
-- GPT-2 124M, 512 + 512 tokens: counts (derived from the shapes)
   matrix-product claims: 73 with the heads of a layer in one claim, 337 with one per head; sumcheck rounds of degree 2 (one more a claim for its final values): 779 and 3,155
   lookup claims, by table: exp 75,571,200 into 22,528; gelu 37,748,736 into 16,384; range 221,406,208 into 65,536
   lookup arguments: 3 (one a table) or 37 (one a table and layer); rounds of degree 3: 1,216 and 11,153
   evaluation claims: 227 (51 on the weights) batched, 1,109 (73 on the weights) not
   committed: the weights, 124,663,284 elements, 2^27; the request's tensors, taken as 4 times its 195,674,624 hints, 2^30
   openings: 2 batched (one a commitment, after a sumcheck of 27 and 30 rounds); 1,109 not batched
   few queries: 8,702,709 PGU = 8.70 x 10^6 (derived); the proof 0.69 MB
      matrix-product sumchecks 597,971; lookup arguments 1,411,611; batching sumchecks 444,085; openings 5,087,103; public input (the tokens) 199,060; the proof's input rows left out of SP1's report 962,880
      against the full request of M12, 21,435,735,219 PGU (measured): 0.041 %, or 2,463 times less; without the input rows SP1's report leaves out (as M12's figure is reported): 0.036 %
      at the rate of M12's full request on its third machine, 115.058 s per 10^9 PGU: 1.00 s (projected, if proving time follows prover gas)
      D-024: under 3 x 10^8 PGU (B)
   many queries: 18,287,404 PGU = 1.83 x 10^7 (derived); the proof 2.76 MB
      matrix-product sumchecks 597,971; lookup arguments 1,411,611; batching sumchecks 444,085; openings 11,811,684; public input (the tokens) 199,060; the proof's input rows left out of SP1's report 3,822,993
      against the full request of M12, 21,435,735,219 PGU (measured): 0.085 %, or 1,172 times less; without the input rows SP1's report leaves out (as M12's figure is reported): 0.067 %
      at the rate of M12's full request on its third machine, 115.058 s per 10^9 PGU: 2.10 s (projected, if proving time follows prover gas)
      D-024: under 3 x 10^8 PGU (B)
-- GPT-2 124M: what moves it, one change at a time (derived)
   nothing batched: one claim a head, one argument a table and layer, one opening an evaluation claim: few 4.92 x 10^9 (565 x), many 9.80 x 10^9 (536 x); over 10^9 PGU (A) and over 10^9 PGU (A)
   one claim a head and one argument a table and layer, but the openings still batched, two: few 2.47 x 10^7 (2.84 x), many 3.43 x 10^7 (1.87 x); under 3 x 10^8 PGU (B) and under 3 x 10^8 PGU (B)
   trees and transcript of SHA-256 instead of Poseidon2: few 2.85 x 10^7 (3.28 x), many 1.75 x 10^8 (9.58 x); under 3 x 10^8 PGU (B) and under 3 x 10^8 PGU (B)
   sumcheck rounds and folds in 2^61 - 1: few 6.04 x 10^6 (0.694 x), many 1.59 x 10^7 (0.87 x); under 3 x 10^8 PGU (B) and under 3 x 10^8 PGU (B)
   sumcheck rounds and folds in Goldilocks^2: few 8.83 x 10^6 (1.01 x), many 1.83 x 10^7 (0.999 x); under 3 x 10^8 PGU (B) and under 3 x 10^8 PGU (B)
   the request's tensors 1 times the hints instead of 4: few 5.77 x 10^6 (0.663 x), many 1.61 x 10^7 (0.882 x); under 3 x 10^8 PGU (B) and under 3 x 10^8 PGU (B)
   the request's tensors 16 times the hints instead of 4: few 2.03 x 10^7 (2.34 x), many 2.69 x 10^7 (1.47 x); under 3 x 10^8 PGU (B) and under 3 x 10^8 PGU (B)
   the tables exp and gelu evaluated in the guest by the inner product of measurement 3: few 1.85 x 10^7 (2.13 x), many 2.81 x 10^7 (1.54 x); under 3 x 10^8 PGU (B) and under 3 x 10^8 PGU (B)
   the weights file, 128,057,104 bytes, also hashed with SHA-256 in the guest for every request, as the recorded programs check the model commitment of D-009 (M0's rate a byte and the file's input rows): + 1.80 x 10^9 PGU (projected); with it, few 1.81 x 10^9, many 1.82 x 10^9; over 10^9 PGU (A) and over 10^9 PGU (A)
-- Gemma 3 270M, 512 + 512 tokens: counts (derived from the shapes)
   matrix-product claims: 109 with the heads of a layer in one claim, 217 with one per head; sumcheck rounds of degree 2 (one more a claim for its final values): 1,181 and 2,261
   lookup claims, by table: exp 37,785,600 into 22,528; gelu 37,748,736 into 16,384; range 452,497,408 into 65,536
   lookup arguments: 3 (one a table) or 55 (one a table and layer); rounds of degree 3: 1,218 and 16,196
   evaluation claims: 335 (75 on the weights) batched, 797 (109 on the weights) not
   committed: the weights, 269,311,795 elements, 2^29; the request's tensors, taken as 4 times its 318,279,680 hints, 2^31
   openings: 2 batched (one a commitment, after a sumcheck of 29 and 31 rounds); 797 not batched
   few queries: 14,592,135 PGU = 1.46 x 10^7 (derived); the proof 1.19 MB
      matrix-product sumchecks 906,551; lookup arguments 1,413,932; batching sumchecks 661,558; openings 9,764,426; public input (the tokens) 199,060; the proof's input rows left out of SP1's report 1,646,607
      against the full request of M12, 38,160,813,209 PGU (measured): 0.038 %, or 2,615 times less; without the input rows SP1's report leaves out (as M12's figure is reported): 0.034 %
      at the rate of M12's full request on its third machine, 113.732 s per 10^9 PGU: 1.66 s (projected, if proving time follows prover gas)
      D-024: under 3 x 10^8 PGU (B)
   many queries: 22,763,732 PGU = 2.28 x 10^7 (derived); the proof 3.12 MB
      matrix-product sumchecks 906,551; lookup arguments 1,413,932; batching sumchecks 661,558; openings 15,247,819; public input (the tokens) 199,060; the proof's input rows left out of SP1's report 4,334,812
      against the full request of M12, 38,160,813,209 PGU (measured): 0.060 %, or 1,676 times less; without the input rows SP1's report leaves out (as M12's figure is reported): 0.048 %
      at the rate of M12's full request on its third machine, 113.732 s per 10^9 PGU: 2.59 s (projected, if proving time follows prover gas)
      D-024: under 3 x 10^8 PGU (B)
-- Gemma 3 270M: what moves it, one change at a time (derived)
   nothing batched: one claim a head, one argument a table and layer, one opening an evaluation claim: few 6.18 x 10^9 (423 x), many 8.99 x 10^9 (395 x); over 10^9 PGU (A) and over 10^9 PGU (A)
   one claim a head and one argument a table and layer, but the openings still batched, two: few 3.51 x 10^7 (2.4 x), many 4.32 x 10^7 (1.9 x); under 3 x 10^8 PGU (B) and under 3 x 10^8 PGU (B)
   trees and transcript of SHA-256 instead of Poseidon2: few 4.02 x 10^7 (2.75 x), many 1.84 x 10^8 (8.09 x); under 3 x 10^8 PGU (B) and under 3 x 10^8 PGU (B)
   sumcheck rounds and folds in 2^61 - 1: few 1.07 x 10^7 (0.733 x), many 1.94 x 10^7 (0.853 x); under 3 x 10^8 PGU (B) and under 3 x 10^8 PGU (B)
   sumcheck rounds and folds in Goldilocks^2: few 1.52 x 10^7 (1.04 x), many 2.31 x 10^7 (1.01 x); under 3 x 10^8 PGU (B) and under 3 x 10^8 PGU (B)
   the request's tensors 1 times the hints instead of 4: few 8.75 x 10^6 (0.6 x), many 1.85 x 10^7 (0.811 x); under 3 x 10^8 PGU (B) and under 3 x 10^8 PGU (B)
   the request's tensors 16 times the hints instead of 4: few 3.78 x 10^7 (2.59 x), many 3.99 x 10^7 (1.75 x); under 3 x 10^8 PGU (B) and under 3 x 10^8 PGU (B)
   the tables exp and gelu evaluated in the guest by the inner product of measurement 3: few 2.44 x 10^7 (1.67 x), many 3.26 x 10^7 (1.43 x); under 3 x 10^8 PGU (B) and under 3 x 10^8 PGU (B)
   the weights file, 273,120,524 bytes, also hashed with SHA-256 in the guest for every request, as the recorded programs check the model commitment of D-009 (M0's rate a byte and the file's input rows): + 3.84 x 10^9 PGU (projected); with it, few 3.86 x 10^9, many 3.87 x 10^9; over 10^9 PGU (A) and over 10^9 PGU (A)
== D-024 for GPT-2 124M's full request, both opening costs, batched: under 3 x 10^8 PGU (B); item 11's stop rule (over 10^9 PGU with both): not met

wall time of this script: 19 s

M14 EXIT TEST PASSED
```
