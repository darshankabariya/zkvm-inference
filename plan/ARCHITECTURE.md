# Architecture of the first prover (design 2, GPT-2 124M)

Written 21 Nov 2026, updated the same day after milestone M0 and on 22 Nov 2026 after milestone M1. This
is a plan. Of the prover, the integer model exists since milestone M1: the converter, the forward pass in
NumPy and in Rust, and a native command. There is no guest program, no check of a product and no proof
yet. Milestone M0 installed SP1 and measured a toolchain spike in its executor. Where a sentence below
rests on one of the two milestones, it says so. Figures marked "estimate" come from `model/designs.py` and
rest on the assumptions listed in `docs/02-designs.md`.

## Goal

A verifier with no weights and no GPU accepts a proof that a given reply is the greedy output of a committed
integer GPT-2 124M for a given prompt, and rejects the proof when one weight, one prompt token or one reply
token is changed. The prover is an unmodified zkVM. The statement is `specs/SPEC-0001-claim.md`.

## Choices

| Choice | Decision | Why | Reopen if |
|---|---|---|---|
| Design | 2: the guest checks each matmul by random projection | no prover change; matches the thesis | never for this build |
| Model | GPT-2 124M | small; released under OpenAI's Modified MIT License; no system on the benchmark's GPT-2 rung | the integer version cannot reach usable fidelity |
| zkVM | SP1, release 6.10.0 (`DECISIONS.md`, D-007; reasons in `docs/04-zkvm-choice.md`) | 64-bit (cheap 61-bit field arithmetic), address space holds the model, published cost model, cycle counts without a GPU; licence read and executor run at milestone M0 | proving at M5 fails for a reason specific to SP1 |
| Field for the check | 2^61 - 1, two independent challenge vectors, every entry drawn independently | fits 64-bit registers; a false claim passes one check with probability about 2^-122 | the security review asks for something else |
| Integer scheme | the one of `specs/SPEC-0003-integer-gpt2.md`, defined in milestone M1 (`DECISIONS.md`, D-008) | no published scheme that was read could be taken whole; two implementations agree bit for bit, and top-token agreement with the float model is 98.13 % on the prompt set (derived from measured counts) | the guest cannot run it at an acceptable cost, or its fidelity is not accepted (`docs/05-open-questions.md`, Q22) |

One of these is not settled. The field parameters are a working assumption: the 2^-122 is the chance for
one fixed false claim, and what security level that gives against a prover who can retry, across all checks
and together with SP1's own level, has not been worked out (`specs/SPEC-0002`, section 6). Challenge entries
must be independent; powers of one random number would be far weaker here, because the output head is
50,257 wide.

The zkVM was confirmed at milestone M0 on 21 Nov 2026. The licence of SP1 and of its GPU prover was read
("MIT OR Apache-2.0"; research use and publishing measurements are allowed). SP1 6.10.0 was installed on
the development machine, an arm64 Mac, and its executor ran a trivial guest, a guest that reads, sums and
hashes 100 MB, a hint example and a field-arithmetic spike, each checked against native values
(`research/runs/M0-exit-test.md`). SP1's prover has not been run: it needs an NVIDIA GPU on x86-64 Linux,
and that is milestone M5. Which GPU may be rented for it is open: NVIDIA's driver licence has a limit on
GeForce cards (risk 5 below).

## Components

```
convert/        Python. Published GPT-2 weights -> integer weights file + commitment + fidelity report.
crates/model/   Rust, no_std. The integer forward pass. Shared by host and guest.
crates/check/   Rust, no_std. Field arithmetic, challenge derivation, the matmul and attention checks.
crates/guest/   The SP1 program. Two modes behind one flag: "plain" (design 1) and "checked" (design 2).
crates/host/    CLI: witness (native run that produces the hints), execute (cycle counts), prove, verify.
crates/verifier/ Verifies a proof against public inputs only. No weights.
tests/          Bit-exact tests (Python vs Rust vs guest), and the three tamper tests.
```

What exists after milestone M1: `convert/`; `crates/model`; of `crates/host` the commands that print
digests of logits, greedy replies and the model commitment; of `tests/` the test vectors, the synthetic
models and the comparison of Python with Rust. Not yet: `crates/check`, `crates/guest`,
`crates/verifier`, the other host commands, anything in a guest, the tamper tests. The tables are data in
the weights file, not code in `crates/model`.

`crates/model` is compiled twice: natively in the host to produce the hints, and for RISC-V in the guest.
One source, so the two cannot drift. At M1 it was compiled for SP1's guest target but not run there. Every
matrix product in it goes through one interface (the trait `Products`), which is where the checked mode
will take a hinted result and check it instead of computing it.

## Data flow

```
published weights --convert--> weights.bin + commitment C + fidelity report
prompt, reply ---------------+
                             v
host: native integer forward pass  ->  hints: every matmul output and attention product
                             v
guest (inside the zkVM):
  1. read public inputs: C, prompt, reply, semantics id
  2. read weights; hash them; require the hash to equal C
  3. read all hints; hash them into one digest
  4. derive every challenge from (C, prompt, reply, digest, label)
  5. per layer: check each hinted product; compute everything else as ordinary integer code
  6. at each reply position: arg-max of the logits must equal the reply token
  7. commit the public inputs as the proof's public values
                             v
proof  -->  verifier: checks the zkVM proof, the program identity and the public values
```

Step 3 before step 4 is necessary for the check to be sound: no challenge exists until every claim is
fixed. It is not the whole argument, which is still a draft (`specs/SPEC-0002`).

The proof handed to the verifier is SP1's compressed proof, one constant-size proof for the whole run. The
program identity it is checked against must be reproducible, so the guest build has to be pinned.

## Integer scheme (built in milestone M1)

Defined in `specs/SPEC-0003-integer-gpt2.md` (Draft), semantics identifier `intgpt2-v1`. No published
scheme that was read could be taken whole (`DECISIONS.md`, D-008), so it follows the sketch this section
held before M1, with three differences that the measurements asked for.

- Weights: int8, one scale per output row. The weights file also holds, as int32, a multiplier and a bias
  per row, the LayerNorm parameters, the position table and the two tables.
- Activations entering a matmul: one power-of-two scale per token, set at run time, as sketched; but up to
  14 bits wide instead of 8 (12 bits where the product has 3,072 inputs), the widest for which every
  product still fits int32 whatever the weights are. First difference.
- Accumulators: exact int32. Residual stream: int32 fixed point, in units of 2^-10, clamped.
- GELU and exp: lookup tables over a clamped integer input, stored in the weights file.
- LayerNorm: integer mean and variance, integer square root, one reciprocal per token; no division per
  entry.
- Softmax: exp table, integer sum, one integer division per row of attention and head.
- Queries, keys and values: fixed formats chosen by the converter on a short calibration text, not one
  scale per token, because attention adds the values of different tokens. Second difference.
- The embedding matrix, which is also the output head: stored with its mean row removed and its columns
  equalised; the last LayerNorm and two small multiplier arrays undo that. Without this step the first
  attempt of M1 fell below the stop rule's 80 %. Third difference.
- Every operation is defined once in the specification. Two implementations exist, NumPy and native Rust,
  and agree bit for bit on the 20 prompts and on a sequence of 1,024 tokens (measured at M1). The guest
  will be the third.

Fidelity is reported, not gated. Measured at M1: top-token agreement with the float model at 1,050 of
1,070 positions of the 20 prompts, 98.13 % (counts measured, percentage derived;
`research/runs/M1-exit-test.md`). What level is acceptable, and on which measure, is open (Q22).

## What the proof does and does not claim

As `SPEC-0001`: the committed integer model's greedy reply. Not claimed: closeness to the float model, hiding
of weights or prompt, any security level beyond what SP1 states plus the unreviewed check of `SPEC-0002`.
The first release is a research prototype and says so.

## Size and cost (estimates)

| Quantity | Design 1, plain | Design 2, checked |
|---|---|---|
| Cycles, full request (512 + 512) | 5.7 x 10^11 | 1.3 x 10^10 to 2.6 x 10^10 |
| GPU time on SP1's published rate | 20 hours | 27 to 55 minutes |
| Rental cost per reply at $0.60 per RTX 5090-hour | $12 | $0.27 to $0.56 |

The last two rows assume RTX 5090 cards, rented: the rate was reported on that card and the price is a
rental index for it. Whether such a card may be used as rented is open, because NVIDIA's driver licence
limits GeForce drivers to hardware the user owns and excludes data-centre deployment (risk 5 below). On
another card both rows change. No rental price was collected for one, and the measured SP1 rates on one
are for the previous generation of SP1 (`docs/01-baseline.md`, section 3.4).

Consequences for the build:

- Cycle counts come from SP1's executor on a laptop and cost nothing. Design 1 is only ever run on a short
  request (16 + 16 tokens) to measure the ratio.
- The executor ran 6.1 x 10^7 to 1.0 x 10^8 cycles per second with gas estimation on, the mode that reports
  cycle counts (measured at M0 on an Apple M4 Pro). At the slowest of those rates the design 2 estimate for
  a full request is 3 to 7 minutes of executor time, and the design 1 estimate is 155 minutes, over the
  two-hour limit of `BUILD-PLAN.md` (projected, `model/m0_sp1.py`).
- The weights file is 128,057,104 bytes (measured at M1), 3.0 % more than the 124.3 MB assumed before the
  scheme existed. Hashing it with SHA-256 in the guest projects to 4.36 x 10^8 cycles from the rate derived
  from the M0 run (3.41 cycles per byte); for the assumed size it was 4.23 x 10^8, and the guess before M0
  was 10^9 (projected, `model/m1_products.py`).
- The native forward pass is fast enough not to matter: the Rust command took 1.65 s for a sequence of
  1,024 tokens with the output head at every position, on 14 threads (measured at M1, one run).
- The hints for a full request are 1.96 x 10^8 values, 0.78 GB as 32-bit integers (derived). The list of
  matrix products in SPEC-0003, section 7, gives the same count, 195,674,624 (derived,
  `model/m1_products.py`). The estimates above price reading and hashing them at 10^9 cycles. The rate derived from the M0 run projects to
  2.7 x 10^9 cycles, which would add 6 to 13 % to the design 2 figures (projected, `model/m0_sp1.py`). M3
  measures it.
- Cycles understate hashing. In SP1 one SHA-256 block is 218 cycles but 812 units of prover gas, so the
  0.78 GB of hints projects to 9.9 x 10^9 PGU, of the same order as everything else in design 2 together
  (derived and projected from the M0 runs; `docs/05-open-questions.md`, Q3). How the hints are bound is
  therefore an open design point (`DECISIONS.md`, P-8).
- SP1's reported prover gas leaves out the initialise and finalise rows of memory: 542 trace cells for each
  8-byte word of input, weights and hints included (derived; `model/m0_sp1.py`). Costs taken from SP1's gas
  must add them.
- With gas estimation on, the executor's peak memory footprint reached 9.24 GB in the recorded M0 runs,
  on a 24 GB machine (measured: one 100 MB hash-and-sum run inside the test suite, directly after a
  build; five repeats of that case on its own had 8.10 to 8.21 GB, and a sum over 400 MB had 8.45 GB).
  It appears to level off on longer runs; that has not been measured.
- Proving needs an NVIDIA GPU with at least 24 GB on x86-64 Linux with the CUDA 12 runtime (SP1's
  documentation). The whole build is planned inside a rental budget of US$30 (`BUILD-PLAN.md`), which
  assumes rented RTX 5090 cards; which card may be rented is open (risk 5).

## Risks, in order

1. **The integer model.** It is the largest piece of work and decides fidelity. Milestone M1 built it and
   measured 98.13 % top-token agreement on 20 short prompts (derived from measured counts), after a first
   attempt at 79.91 %. What remains of this risk: the figure is from 1,070 positions of text written for
   this repository, the acceptable level is not decided (Q22), the formats of queries, keys and values
   rest on 761 tokens of calibration text, and the cost of the scheme in guest cycles is unmeasured until
   M2.
2. **Cycles above the estimate.** The 15 instructions per field multiply and 5 to 40 per other value are
   guesses. A first spike at M0 measured 11 cycles for one int8 x field product and 19 for the two products
   that a two-challenge check needs (`docs/05-open-questions.md`, Q2). Mitigation: M2 and M3 measure the
   real loops before any GPU is rented.
3. **Soundness of the check.** Mitigation: `SPEC-0002` is completed and read by a second person before any
   public claim; until then the word "sound" is not used.
4. **Toolchain friction** (memory limits, hint size, proving memory). M0 executed a trivial guest and the
   spike guests but proved nothing, so proving memory is still unknown. What M0 found: the build needs
   `protoc`; on an arm64 Mac SP1 uses its portable executor; an 800 MB input buffer is read without
   trouble; the executor's memory with gas estimation on is the figure to watch.
5. **Licences around the GPU prover.** SP1's own licence is settled at M0 (`DECISIONS.md`, D-007). Two
   things are not. First, NVIDIA's driver licence, which the proving host needs, says in its section 2.8:
   "You agree that GeForce or Titan SOFTWARE: (i) is licensed for use only on GeForce or Titan hardware
   products you own, and (ii) is not licensed for datacenter deployment." The cost table above assumes
   rented RTX 5090 cards, which are GeForce products. Whether section 2.8 reaches the driver on a rented
   Linux host was not established (`research/evidence/sp1-findings.md`, section H1;
   `docs/05-open-questions.md`, Q18). Second, the terms of the GPU rental provider are still unread.
   Mitigation: before anything is rented at M5, the choice of GPU is checked against section 2.8 and the
   provider's terms are read. If the card has to be one outside the GeForce line, the rate and the rental
   price in the cost table are replaced and the budget is stated again before a go-ahead.
