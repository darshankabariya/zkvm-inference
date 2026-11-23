# Architecture of the first prover (design 2, GPT-2 124M)

Written 21 Nov 2026, updated the same day after milestone M0, on 22 Nov 2026 after milestones M1, M2,
M3 and M4 and part A of M5, and on 23 Nov 2026 after part B of M5 and after milestone M6. This is a plan. Of the prover, the integer model exists since milestone M1: the converter, the
forward pass in NumPy and in Rust, and a native command. Since milestone M2 there is a guest program in
its plain mode: it computes the whole forward pass itself (design 1) and gives the native integers in
SP1's executor. Since milestone M3 the guest has its checked mode, which makes it design 2: it takes
every matrix product as a hint and checks it, and gives the same integers. Since milestone M4 there are
tamper tests: in the executor, on GPT-2 124M, the checked guest was given a changed weight, prompt
token, reply token or hint in 27 cases, and in each of them it stopped for the reason the change
implies (measured, `research/runs/M4-exit-test.md`). That shows nothing about changes that were not
tried. Since part A of milestone M5 there is a command that proves the checked guest and a verifier
without weights; part A proved the checked guest on a small synthetic model with random weights, with SP1's
CPU prover on a laptop, which says nothing about GPT-2 and predicts no GPU. Since part B there is a proof of
GPT-2 124M: the request of 16 + 16 tokens, proved with SP1's CUDA prover on one rented NVIDIA L40S on
22 Nov 2026 and accepted by the verifier on the laptop, and after it one of the request of 64 + 64 tokens
(measured, `research/runs/M5-exit-test.md`, part B). Since milestone M6 there is a proof of the full request
of 512 + 512 tokens, made once in the same way on 23 Nov 2026 and accepted by the verifier on the laptop
(measured, `research/runs/M6-exit-test.md`); M6 changed no part of the prover. No security claim is made for
the check or for anything else. Milestone M0 installed SP1 and measured a toolchain spike in its executor.
Where a sentence below rests on one of the milestones, it says so.
Figures marked "estimate" come from `model/designs.py` and rest on the assumptions listed in
`docs/02-designs.md`.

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
| Field for the check | 2^61 - 1, two independent challenge vectors, every entry drawn independently | fits 64-bit registers. The working assumption of the Draft `specs/SPEC-0002`: if the challenges were uniform and independent of a false result, that result would pass one check with probability about 2^-122. Nothing is claimed about the build from it | the security review asks for something else |
| Integer scheme | the one of `specs/SPEC-0003-integer-gpt2.md`, defined in milestone M1 (`DECISIONS.md`, D-008) | no published scheme that was read could be taken whole; two implementations agree bit for bit, and top-token agreement with the float model is 98.13 % on the prompt set (derived from measured counts) | the guest cannot run it at an acceptable cost, or its fidelity is not accepted (`docs/05-open-questions.md`, Q22) |

One of these is not settled. The field parameters are a working assumption: the 2^-122 is what uniform
and independent challenges would give for one fixed false result, and what security level the build has
against a prover who can retry, across all checks and together with SP1's own level, has not been worked
out (`specs/SPEC-0002`, section 9). Challenge entries
must be independent; powers of one random number would be far weaker here, because the output head is
50,257 wide. Milestone M3 built the check with these parameters, every entry drawn on its own from a
hash; that settles what it costs, not whether the parameters are enough.

The zkVM was confirmed at milestone M0 on 21 Nov 2026. The licence of SP1 and of its GPU prover was read
("MIT OR Apache-2.0"; research use and publishing measurements are allowed). SP1 6.10.0 was installed on
the development machine, an arm64 Mac, and its executor ran a trivial guest, a guest that reads, sums and
hashes 100 MB, a hint example and a field-arithmetic spike, each checked against native values
(`research/runs/M0-exit-test.md`). SP1's CPU prover was run at part A of milestone M5, on a synthetic
model. SP1's GPU prover, which needs an NVIDIA GPU on x86-64 Linux, was run at part B, on one rented
L40S: it proved GPT-2 124M on the requests of 16 + 16 and 64 + 64 tokens. NVIDIA's driver licence has a limit on
GeForce cards; the check of the card of part B against it is recorded (risk 5 below).

## Components

```
convert/        Python. Published GPT-2 weights -> integer weights file + commitment + fidelity report.
crates/model/   Rust, no_std. The integer forward pass. Shared by host and guest.
crates/claim/   Rust, no_std. What a run is about, as bytes: mode, commitment, semantics id, prompt, reply.
crates/check/   Rust, no_std. Field arithmetic, challenge derivation, the matmul and attention checks.
crates/guest/   The SP1 program. Two modes behind one flag: "plain" (design 1) and "checked" (design 2).
crates/host/    CLI without SP1: digests, greedy replies, request files, the native reference of a
                request, witness (the native run that produces the hints). Until milestone M7 also check,
                tamper and sweep, which need the digest of the hints and moved to crates/sp1.
crates/sp1/     CLI with SP1: execute (cycle counts), in either mode; tamper (the tamper cases in the
                guest, or with --native natively); check and sweep (natively, with the guest's digest of
                the hints); prove (a proof of mode checked, with SP1's CPU or CUDA prover); vkey; digests.
crates/verifier/ Verifies a compressed proof against public inputs only. No weights, no SP1 SDK.
tests/          Data for the bit-exact tests (Python vs Rust vs guest) and for the tamper tests; the
                tests themselves lie with the code they test.
```

What exists after milestone M4: `convert/`, with a Python oracle of the check; `crates/model`;
`crates/claim`; `crates/check`; of `crates/host` the commands that print digests of logits, greedy
replies and the model commitment, make a request file, print the native reference for one, write the
hints for one (`witness`), run the check natively (`check`), and run the tamper cases and a sweep over
changed hints natively (`tamper`, `sweep`); `crates/guest` in both modes; of `crates/sp1` the commands
`execute` and `tamper`; of `tests/` the test vectors, the synthetic models, the comparison of Python
with Rust and of the guest with native Rust, and two requests for GPT-2. The tamper tests exist as
runs in the executor: on the synthetic models in the test suite, and on GPT-2 124M as the exit test of
M4 (`research/runs/M4-exit-test.md`). They are tests of the guest, not of a verifier. The tables are data
in the weights file, not code in `crates/model`.

What part A of milestone M5 added: the commands `prove`, `prove-elf` and `vkey` of `crates/sp1`;
`crates/verifier` with its command `intgpt2-verify` and the tracked identity of the guest program; and
the scripts for the rented GPU machine. With them the second half of the goal above was tried, on a real
proof of a synthetic model: the verifier accepted it for its claim, and refused it for a changed mode,
model commitment, semantics identifier, prompt token and reply token; and it refused changed public
values, a changed proof and two truncated ones, a proof of another program and a proof of a run that ended
with exit code 1, each for the reason expected (measured, the cases of section 2 of
`research/runs/M5-exit-test.md`). That is a statement about the cases that were tried.

What part B of milestone M5 added: the proof of GPT-2 124M on the request of 16 + 16 tokens, made on the
rented GPU machine with those scripts, a second one on the request of 64 + 64, and
`scripts/m5-gpu-verify.sh`, which verifies a proof that was copied off such a machine. With it the goal
above was tried on that proof: accepted against the recorded model commitment, and refused for a changed
mode, model commitment, semantics identifier, prompt token and reply token, for changed public values,
for a changed and two truncated proofs and for a caller who contradicts the request, each for the reason
expected (measured, section B4 of `research/runs/M5-exit-test.md`). The same was done with a second
proof, of the request of 64 + 64 tokens, with the same result (measured, section B9 there). A changed
weight is the other half of that goal: the guest's part of it was tried at milestone M4, in the executor
and without proving. What milestone M6 added: the same, for the full request of 512 + 512 tokens: accepted,
and refused for the same ten changes (measured, `research/runs/M6-exit-test.md`, section 5).

Two things differ from the list as first planned. The encoding of the public inputs got a crate of its
own, `crates/claim`, because the guest, the host and later the verifier must agree on it. And the commands
that need SP1 are in a crate of their own, `crates/sp1`, because the SP1 SDK is a large build that needs
`protoc` and the Succinct toolchain, and the tests of everything else should not wait for it.

`crates/model` is compiled twice: natively in the host, where it produces the hints, and for RISC-V in
the guest. One source, so the two cannot drift. Since M2 it runs in the guest: on a request of 16 + 16
tokens the guest's logits have the SHA-256 of the native ones (measured, `research/runs/M2-exit-test.md`).
Every matrix product in it goes through one interface (the trait `Products`), which is where the checked
mode takes a hinted result and checks it instead of computing it (since M3: `Checked` in `crates/check`;
the same digest, measured, `research/runs/M3-exit-test.md`). The guest's mode chooses the implementation
of that trait, and with it what the guest reads, and nothing else. `crates/check` is compiled twice in
the same way.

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

Step 3 comes before step 4 on purpose: no challenge exists until every hinted value is fixed. That
order is a working assumption of the Draft `specs/SPEC-0002`, whose section 9 is a sketch. The argument
that would rest on it has not been written, and no claim about the build is made from it.

Built at milestone M2, in mode plain: steps 1, 2, 6 and 7, and step 5 with every product computed instead
of checked. Built at milestone M3, in mode checked: steps 3 and 4, and step 5 with every product taken
from the hints and checked. The guest requires the hints to have exactly the number of values the request
implies, and every one of them to be used. The seed of the challenges is derived in step 4; each
challenge vector is expanded from the seed and the label of its check when that check first needs it,
which is after step 3 in every case. Hash and encodings are in `specs/SPEC-0002`, sections 6 and 8.
SHA-256 for the digest of the hints was a working choice and was decided on 23 Nov 2026 (`DECISIONS.md`,
D-009, which settled P-8); since milestone M7 the digest of the hints is SP1's Poseidon2 sponge (D-011,
measured at M7: 23.54 % less gas on the full request), and the seed, the challenges and the commitment of
step 2 stay SHA-256. Details of what was built:

- The public values are the claim as the guest read it (mode, commitment, semantics identifier, prompt,
  reply; `crates/claim/src/lib.rs` has the layout), followed by a digest of the logits the guest
  computed, a SHA-256 until milestone M7 and the Poseidon2 sponge of the hints since. That digest is a test
  aid for comparing the guest with the native code bit for bit. It is not part of the claim of
  `SPEC-0001`, and a prover would drop it.
- The forward pass runs over all positions of the prompt and the reply; the output head is evaluated at
  the positions that predict a reply token. The pass over the last reply token is not needed by the
  statement of `SPEC-0001`; the guest makes it, so that a request has the positions the estimates count.
- The forward pass is made in three calls, and the order of the hints follows from them. The pass over a
  weight matrix is made once, at the first product with that matrix, and the running sums of the
  attention checks carry over from call to call.
- The host's witness is the same forward pass, in the same calls, with every product computed and
  written down (`intgpt2 witness`); the native reference of M2, which makes one call, is not the witness.

Run at milestone M4, in SP1's executor, on GPT-2 124M with the request of 16 + 16 tokens: 27 cases, in
each of which one input was changed against a requirement of the guest. In each case the guest stopped,
and its panic named the requirement the case expects (measured, `research/runs/M4-exit-test.md`; the
cases are listed in `crates/README.md`, "Tamper tests"). That is a statement about these cases, not
about every changed input.

Of the requirements listed in `crates/README.md`, "What the guest does", these were run on GPT-2 124M:
the SHA-256 of the weights file is the commitment; the hints are a whole number of 32-bit values; the
hints have the number of values the request implies; every hinted product passes its check; every
reply token is the top token of the logits before it. The check was tried at the places the cases
name, not at every hinted value. The other requirements of that list were not run on GPT-2 124M: the
first input is a claim; the claim names the semantics `intgpt2-v1`; the file is a valid weights file;
token ids and the number of positions are ones the model accepts. Those are tested on a synthetic
model, each with its message (`crates/sp1/tests/tamper.rs`). The cases on GPT-2 124M, by step:

- Step 2: one changed byte of the weights file, the claim as it was. The guest stopped when the hash
  was not `C`, after 436,201,320 cycles, before it loaded the file, read a hint or made a check
  (measured).
- Step 3 and the count of the hints: one byte or one value short, one value long. The guest stopped
  before any check.
- Step 5: one changed hinted value, in each of the seven kinds of product, the first and the last
  value, two exchanged, and one whose change every later computation rounds away. The check that
  failed was the one of that value's product, block, head and position, for an exchange of the first
  of the two, and the guest named it. A changed prompt or reply token with the hints as they were
  failed the first check that reads the token's position.
- Step 6: a changed prompt or reply token with hints made again honestly for the changed claim. Every
  check passed and the top-token rule stopped the guest.
- Step 7 was reached by none of the runs that stopped: each committed no public values (measured in
  every case).

Two things these runs do not show, by construction. First, the guest cannot refuse a claim about
another model: with one weight changed and the commitment of the claim changed with it, every
requirement is met and the guest accepts, with the other commitment in its public values (run as a
case, and accepted). Refusing it is the verifier's part: it compares the commitment with the published
one (M5, M6). The same holds for a changed prompt whose greedy reply is the same reply: that claim is
true, and the public values name the prompt it is about. Second, a tamper test that passes shows that
one change was refused. It says nothing about changes that were not tried, and nothing about a prover
who chooses a wrong value with care (risk 3).

The proof handed to the verifier is SP1's compressed proof, one constant-size proof for the whole run. The
program identity it is checked against must be reproducible, so the guest build has to be pinned. Until it
is, the rented GPU machine proves the guest file built on the development machine, whose SHA-256 is checked
there and whose verifying key is computed there again (`scripts/m5-gpu-setup.sh`). At part B of M5 the key
computed there, on x86-64 Linux, was the recorded one (measured). The guest file itself was not built there.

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
  and agree bit for bit on the 20 prompts and on a sequence of 1,024 tokens (measured at M1). The guest is
  not a third implementation: it is the Rust one compiled for RISC-V, and M2 measured that it gives the
  same integers there.

Fidelity is reported, not gated. Measured at M1: top-token agreement with the float model at 1,050 of
1,070 positions of the 20 prompts, 98.13 % (counts measured, percentage derived;
`research/runs/M1-exit-test.md`). What level is acceptable, and on which measure, is open (Q22).

## What the proof does and does not claim

As `SPEC-0001`: the committed integer model's greedy reply. Not claimed: closeness to the float model, hiding
of weights or prompt, any security level beyond what SP1 states plus the unreviewed check of `SPEC-0002`.
The first release is a research prototype and says so.

What a verifier has to do for the statement to mean anything, as far as milestone M4 could say
(`research/evidence/sp1-findings.md`, section H11). `crates/verifier`, built at part A of M5, does these
three things:

- compare the public values with what it expects: the commitment with the published one, the prompt
  and the reply with the request, the semantics identifier and the mode. The guest commits whatever
  claim it was given, if the claim holds; it does not know which model was meant;
- check the proof against the identity of the guest program: the hash of its verifying key, tracked in
  `crates/verifier/program.txt`. The build that gives this program is not reproducible on every machine
  yet (risk 4);
- accept exit code 0 and no other. SP1 can prove a run that ended with a non-zero exit code, and its
  verifier refuses such a proof unless asked otherwise. A run of this guest that stopped has committed
  nothing, so it says nothing about any claim.

## Size and cost

For the request of 512 + 512 tokens on GPT-2 124M. Cycles of design 2 are measured in SP1's executor
(milestone M3); the GPU time and the money of the two last rows are projections from a published prover
rate. That request was proved once at milestone M6, on another card than the rate's; the requests of 16 + 16
and 64 + 64 tokens were at part B of M5. The rates derived from those proofs, the projections made from the
short ones and the measured time of the full one are below the table.

| Quantity | Design 1, plain | Design 2, checked |
|---|---|---|
| Cycles, estimate before the builds | 5.7 x 10^11 | 1.3 x 10^10 to 2.6 x 10^10 |
| Cycles, from the builds | 8.60 x 10^11, projected from the run of 16 + 16 tokens at M2 | 22,108,731,834, measured at M3 |
| GPU time on SP1's published rate | 20.1 hours for the estimate, 30.5 hours from the build | 47 minutes from the build |
| Rental cost per reply at $0.602074 per RTX 5090-hour | $12.12 for the estimate, $18.37 from the build | $0.47 from the build |

The estimate for design 1 takes the hand-unrolled int8 kernel of `docs/01-baseline.md`, 4.875 instructions
per multiply-add. The guest of M2 runs the loop as the compiler left it, 7 instructions, on activations of
up to 14 bits, and its run of 16 + 16 tokens projects to 1.52 times the estimate (projected,
`model/m2_guest.py`). That row measures another kernel on other operands, so the estimate stays beside it.

The run of design 2 is inside its estimate, 22,108,731,834 cycles as run and 21,236,730,778 without the
digest of the logits that only the tests need (measured and derived, `model/m3_checked.py`), but not
because the guesses were right one by one: the multiply-accumulate of the check costs 18 to 20 cycles
where 15 was assumed, the hints 2.96 x 10^9 cycles where 10^9 was assumed, the guest also hashes its
weights and derives its challenges, which the estimate had no term for, and the other values cost 19.08
cycles each, inside the assumed 5 to 40 (derived). Design 1 projected over design 2 measured is 38.9
times the cycles (derived from a projection and a measurement).

The two rows on GPU time and cost assume RTX 5090 cards, rented: the rate was reported on that card and
the price is a rental index for it. Whether such a card may be used as rented is open, because NVIDIA's
driver licence limits GeForce drivers to hardware the user owns and excludes data-centre deployment (risk 5
below). On another card these rows change. No rental price of one is recorded in this repository; on an L40S
a third party measured SP1 5.2.3, the previous generation (`docs/01-baseline.md`, section 3.4), part B of
M5 two proofs of this project's guest, and M6 a third (the paragraphs below).
SP1's published rate is for Ethereum blocks; a cycle of design 2 costs 1.417 units of SP1's prover gas
against 0.955 for design 1 (derived), so cycles may understate design 2 against design 1 on a prover.

**Measured at part B of M5**, on one NVIDIA L40S with SP1 6.10.0: the proof of 16 + 16 tokens took 1048.124 s
of proving (measured), 3,110,497 cycles and 4,347,790 PGU per second (derived from that time and the cycles
and gas recorded at M3). At that rate the request of 512 + 512 tokens is 7,108 s by cycles and 7,206 s by gas,
and that of 64 + 64 is 1,459 s by both (projected, `model/m5_proof.py`). The proof of 64 + 64 tokens, made
after it, took 1441.584 s (measured), 0.988 times that projection: 3,147,125 cycles and 4,401,521 PGU per
second (derived), from which 512 + 512 tokens are 7,025 s by cycles and 7,118 s by gas (projected). The
published rate in the table is 7.83 M cycles per second per RTX 5090, for Ethereum blocks and SP1 6.3.1,
self-reported to ethproofs (asserted). Card, workload and release differ, so the two rates do not say by how
much each of them matters. The GPU was not busy all the time: in 75 of 205 samples of the first proof and 99
of 281 of the second `nvidia-smi` gave 0 % (measured), so the rates are of that machine as a whole, and what
limited them was not measured. No price of that machine is recorded here (risk 5), so the row on rental cost
has no counterpart.

**Measured at M6**, on a machine of the same kind: the full request of 512 + 512 tokens took 6358.076 s of
proving (measured), 3,477,268 cycles and 4,927,720 PGU per second (derived), which is 0.895 and 0.882 times
the projections from the proof of 16 + 16 tokens and 0.905 and 0.893 times those from the proof of 64 + 64
(derived; `python3 -I model/m5_proof.py --m6`). The GPU was at 0 % in 317 of 1241 samples (measured). The row
on GPU time in the table stays a projection for another card; this measurement does not replace it. The time to
serve the same request was not measured at M6.

**Measured after M6**, on another machine with the same model of card: the float GPT-2 124M served with vLLM at
0.0310 GPU-seconds per reply of 512 + 512 tokens at full load (derived from measured runs), so the multiple of
the yardstick for GPT-2 124M is 2.05 x 10^5, one L40S over one L40S, with serving untuned and the proving time
of SP1's prover alone (derived; `research/runs/serving-time.md`, `python3 -I model/serving.py`).

Consequences for the build:

- Cycle counts come from SP1's executor on a laptop and cost nothing. Design 1 is only ever run on a short
  request (16 + 16 tokens) to measure the ratio. That run was made at M2: 24,147,804,228 cycles and
  23,056,097,599 PGU (measured), 97.26 % of the cycles inside the matrix products (derived), 7.021 cycles
  per multiply-add there and 7.219 over the whole run (derived; `research/runs/M2-exit-test.md`). Design 2
  on the same request, at M3: 3,260,186,740 cycles and 4,557,022,592 PGU (measured), 7.41 times fewer
  cycles and 5.06 times less gas (derived; `research/runs/M3-exit-test.md`). With the guest of M3 in both
  modes the plain run is 24,116,716,849 cycles (measured).
- The executor ran 6.1 x 10^7 to 1.0 x 10^8 cycles per second with gas estimation on, the mode that reports
  cycle counts (measured at M0 on an Apple M4 Pro). At the slowest of those rates the design 2 estimate for
  a full request is 3 to 7 minutes of executor time, and the design 1 estimate is 155 minutes, over the
  two-hour limit of `BUILD-PLAN.md` (projected, `model/m0_sp1.py`). The run of M2 went at 9.85 x 10^7
  cycles per second (derived from its measured cycles and wall time); at that rate the 8.60 x 10^11
  cycles projected for design 1 on a full request are 2.4 hours (projected, `model/m2_guest.py`), so
  that request was not run. Design 2 on the full request was run at M3: 222.6 s in the executor, at
  9.93 x 10^7 cycles per second (measured; the rate derived).
- The weights file is 128,057,104 bytes (measured at M1), 3.0 % more than the 124.3 MB assumed before the
  scheme existed. Hashing it with SHA-256 in the guest took 436,195,624 cycles at M2 (measured), the
  4.36 x 10^8 that the rate derived from the M0 run projected (3.41 cycles per byte; projected,
  `model/m1_products.py`). The guess before M0 was 10^9. Loading the file, which is checking its validity
  rules and decoding its int32 arrays, took 16,346,456 cycles (measured).
- The native forward pass is fast enough not to matter: the Rust command took 1.65 s for a sequence of
  1,024 tokens with the output head at every position, on 14 threads (measured at M1, one run).
- The hints for a full request are 1.96 x 10^8 values, 0.78 GB as 32-bit integers (derived). The list of
  matrix products in SPEC-0003, section 7, gives the same count, 195,674,624 (derived,
  `model/m1_products.py`), and the guest of M3 took exactly that many (measured). The estimate before the
  builds priced reading and hashing them at 10^9 cycles. Measured at M3: hashing them is 2,666,067,920
  cycles, the 3.406 cycles per byte of the M0 run, and copying them 293,558,063; 15.13 cycles per hinted
  value in all (cycles measured, rates derived).
- Cycles understate hashing. In SP1 one SHA-256 block is 218 cycles but 812 units of prover gas (derived
  from the M0 runs). On the full request of M3, hashing the hints and the weights is 14.03 % of the cycles
  and, at that gas rate, 36.87 % of the prover gas the run reported (measured, derived and projected;
  `docs/05-open-questions.md`, Q3). How the hints and the weights are bound was therefore an open design
  point; on 23 Nov 2026 the owner kept SHA-256, first a prover that works and optimisation later
  (`DECISIONS.md`, D-009, which settled P-8; the figures are beside P-8).
- SP1's reported prover gas leaves out the initialise and finalise rows of memory: 542 trace cells for each
  8-byte word of input, weights and hints included (derived; `model/m0_sp1.py`). Costs taken from SP1's gas
  must add them.
- With gas estimation on, the executor's peak memory footprint reached 9.24 GB in the recorded M0 runs,
  on a 24 GB machine (measured: one 100 MB hash-and-sum run inside the test suite, directly after a
  build; five repeats of that case on its own had 8.10 to 8.21 GB, and a sum over 400 MB had 8.45 GB).
  The long run of M2, 24,147,804,228 cycles with the 128 MB weights file as input, peaked at 5.30 GB in
  one recording and 5.12 GB in another, and runs of 1,928,693,396 and 6,358,752,199 cycles at 4.85 and
  4.86 GB (measured, one run each). Single runs of one request differ by several percent, so these
  figures neither show nor exclude a small growth with the length of a run. The M0 case itself reached
  9,854,525,072 bytes when it ran inside the test suite at M2 (measured,
  `research/runs/M2-exit-test.md`, section 5). With the hints of mode checked the footprint grows with the
  request: 5.69 GB at 16 + 16 tokens, 6.10 GB at 64 + 64, 11.21 GB at 256 + 256 and 11.98 GB at 512 + 512,
  whose hints are 0.78 GB (measured at M3, one run each; `research/runs/M3-exit-test.md`, section 4). That
  is the largest so far, on a machine with 24 GB.
- Proving needs an NVIDIA GPU with at least 24 GB on x86-64 Linux with the CUDA 12 runtime (SP1's
  documentation). The proof of 16 + 16 tokens at part B of M5 took at most 27,535 MiB of GPU memory over 205
  samples, on a card with 46,068 MiB, and SP1's GPU server a peak resident memory of 24,663,805,952 bytes;
  that of 64 + 64 tokens 27,407 MiB over 281 samples and 25,245,364,224 bytes, and at M6 that of 512 + 512
  tokens 27,249 MiB over 1241 samples and 32,282,886,144 bytes, with 2,487,296,000 bytes for the proving
  process (measured; a peak of GPU memory between two samples is not seen). The server sizes itself by the card (`research/evidence/sp1-findings.md`,
  section H12), so a card with less memory may take less; that was not tried. The whole build is planned
  inside a rental budget of US$30 (`BUILD-PLAN.md`), which assumes rented RTX 5090 cards; which card may be
  rented is open (risk 5).

## Risks, in order

1. **The integer model.** It is the largest piece of work and decides fidelity. Milestone M1 built it and
   measured 98.13 % top-token agreement on 20 short prompts (derived from measured counts), after a first
   attempt at 79.91 %. What remains of this risk: the figure is from 1,070 positions of text written for
   this repository, the acceptable level is not decided (Q22), and the formats of queries, keys and values
   rest on 761 tokens of calibration text. The cost of the scheme in guest cycles is derived from the
   measured cycles of both guests: everything outside the matrix products, the hashing and the loading is
   19.77 cycles per nonlinear value in the plain guest on a request of 16 + 16 tokens, and 19.52 and 19.08
   in the checked guest on 16 + 16 and on 512 + 512 tokens, inside the 5 to 40 that the estimates
   assumed. In design 2 that is now the largest part, 38.08 % of the cycles of a full request (derived).
2. **Cycles above the estimate.** The 15 instructions per field multiply and 5 to 40 per other value were
   guesses. M2 found design 1 itself 1.52 times above its estimate, because the estimate assumed a
   hand-unrolled loop (projected). M3 measured the real loops of the check before any GPU was rented:
   18.02 to 19.86 cycles per multiply-accumulate with both challenges, and a full request in
   22,108,731,834 cycles, inside the estimate of 1.3 x 10^10 to 2.6 x 10^10 and 0.085 times the stop rule
   (derived from measured cycles; `docs/05-open-questions.md`, "What milestone M3 measured"). What remains
   of this risk is in prover gas, not cycles: the SHA-256 that binds hints and weights is over a third of
   the gas the run reported (projected; kept by D-009), and nothing says yet that gas predicts GPU time here
   (Q4).
3. **Soundness of the check.** The check is built (M3) and specified as built (`SPEC-0002`, Draft); its
   section 9 is a sketch. Mitigation: the argument is written out and read by a second person before any
   public claim; until then the word "sound" is not used, and no security level is stated. The tamper
   tests of M4 do not reduce this risk: they change values by small steps or to values from a seeded
   generator, and every such change was rejected, as it should be if the code does what the
   specification says. They cannot say how the check fares against values chosen to pass it.
4. **Toolchain friction** (memory limits, hint size, proving memory). M0 executed a trivial guest and the
   spike guests but proved nothing, so proving memory is still unknown. What M0 found: the build needs
   `protoc`; on an arm64 Mac SP1 uses its portable executor; an 800 MB input buffer is read without
   trouble; the executor's memory with gas estimation on is the figure to watch. What M2 added: SP1's
   cycle tracker needs the feature `profiling` of `sp1-sdk`; the guest is built with the versions of its
   own lockfile, but its build is not yet pinned to the point of a reproducible program identity. Since
   the correction of M3 the program no longer depends on the folder of its checkout: three folders of
   one machine build the same file (measured, `research/runs/M3-exit-test.md`, sections 2, 5 and 8); a
   build that is the same on every machine, which is what SP1's Docker build is for, is still to come; a
   verification key exists since part A of M5. That correction was needed because SP1's prover gas
   depends on the addresses of the code: the same request reported a gas figure one unit apart in two
   checkouts (section 8 of that file; `research/evidence/sp1-findings.md`, section H10). What M3
   added: 0.78 GB of hints fit the guest's input region and can be used where they lie; the executor's
   peak memory footprint reached 11.98 GB for the full request with gas estimation on (measured, one
   run); and SP1 uses exit code 3 for a prover's bad input, which the guest's panic on a failed check
   does not follow (`specs/SPEC-0002`, section 14). What M4 added: SP1's executor reports the exit
   code of a guest only with gas estimation on, and says 0 without it whatever the guest did (read in
   the source and measured; `research/evidence/sp1-findings.md`, section H11), so whatever runs the
   guest before proving at M5 must not take that zero for success; the message of a panic reaches the
   host on the guest's standard error, of which SP1 keeps the last 2 KiB; and whether a failed check
   should end with exit code 3 became a pending decision with its reading beside it (P-9), which the owner
   settled on 23 Nov 2026 by keeping exit code 1 (`DECISIONS.md`, D-010). What part A of M5 added: SP1's CPU prover proves a small synthetic run on a laptop, with one
   worker of each kind to keep the memory down (measured, `research/runs/M5-exit-test.md`); a run that
   stopped can be proved, and the verifier refuses the proof; on x86-64 Linux SP1's executor keeps the
   guest's memory and its trace ring in `/dev/shm`, so the rented container must be started with a large
   one, and the client downloads the GPU server unchecked and gives it one second to start (read, not
   run; `research/evidence/sp1-findings.md`, section H12). What part B of M5 added: the GPU prover proves
   GPT-2 124M on 16 + 16 and on 64 + 64 tokens on one L40S, at the first attempt, with `/dev/shm` at
   131,072,000 KiB as the set-up found it and the server fetched and checked beforehand; proving memory for
   those requests is measured (above). What M6 added: the request of 512 + 512 tokens on the same kind of
   machine, at the first attempt, with its time and the memory of the GPU server and the proving process
   measured (above); the memory of the processes the server starts, and so of the machine, is still not.
5. **Licences around the GPU prover.** SP1's own licence is settled at M0 (`DECISIONS.md`, D-007). Two
   things were not, and were checked on 22 Nov 2026, before anything was rented, as the stop rule of M5
   asks (`research/evidence/sp1-findings.md`, section H13; a reading of texts, not legal advice, and not an
   approval to rent: only the owner gives that). First, NVIDIA's driver licence, which the proving host
   needs, says in its section 2.8: "You agree that GeForce or Titan SOFTWARE: (i) is licensed for use only
   on GeForce or Titan hardware products you own, and (ii) is not licensed for datacenter deployment." The
   cost table above assumes rented RTX 5090 cards, which are GeForce products. For part B the card is an
   NVIDIA L40S, a data-centre card in NVIDIA's own tables, and the section is read as not reaching it. Not
   established: what "GeForce or Titan SOFTWARE" covers, and which driver package a rented host runs under
   which terms. Second, the terms of the rental provider were read in full: they restrict automated access
   to the provider's data and what may be published of its prices, so part A of M5 adds no price and no
   offer of the provider to this repository. The rental index in the cost table was here before; ethproofs
   makes it from that provider's RTX 5090 offers, and whether the clause on prices reaches it is left to the
   owner. One clause on benchmarks is ambiguous for publishing a proving time measured on a rented machine,
   which is left to the owner too. Consequence for the cost table: its rate and its rental price are for
   another card than part B's, so part B's cost is stated outside this repository before a go-ahead. Part
   B's two rates, derived from its proofs, stand below the table beside the published one and do not replace
   it: they are of another card and of short requests, and the table's money row is for the published rate's
   card. Part B's figures, and since milestone M6 the proving time of the full request, are in this
   repository since 23 Nov 2026, so the question of the clause on benchmarks has to be answered before it
   goes public (`PUBLIC-RELEASE-CHECKLIST.md`). Mitigation in the
   scripts: `scripts/m5-gpu-setup.sh` refuses a card whose name contains GeForce or Titan; on the machine of
   part B it read "NVIDIA L40S" and accepted it (measured).
