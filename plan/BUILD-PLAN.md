# Build plan: a first prover for GPT-2 124M (design 2)

Written 21 Nov 2026; status updated the same day after milestone M0, on 22 Nov 2026 after milestones M1, M2, M3 and M4 and part A of M5, and on 23 Nov 2026 after part B of M5 and after milestone M6. Architecture: `plan/ARCHITECTURE.md`.
Time and cost figures are estimates. The times are guesses for one person working with an AI coding
assistant; M1 is the least predictable.

## Milestones

Each milestone ends with a short report in `research/log.md` and a pull request. Do not start the next one
until its exit test passes. If a stop rule fires, stop and report.

| # | Milestone | Exit test | Time (guess) | Money |
|---|---|---|---|---|
| M0 | Toolchain spike | SP1 is shown to install and run on the development machine; a trivial SP1 guest executes locally with a cycle count; SP1's GPU prover licence is read and summarised; hint passing and reading 100 MB of input are shown to work | half a day | $0 |
| M1 | Integer GPT-2 | `SPEC-0003` written; NumPy and native Rust forward passes agree bit for bit on 20 prompts; fidelity report produced | 2 to 4 days | $0 |
| M2 | Plain guest (design 1) | Guest output equals native output bit for bit on a 16 + 16 request; cycle count recorded; instructions per multiply-add compared with the 4.9 to 7 in `docs/01` | 1 to 2 days | $0 |
| M3 | Checked guest (design 2) | Same request passes in checked mode; cycle count recorded; measured instructions per field multiply and per other value replace the guesses in `model/designs.py` | 2 to 3 days | $0 |
| M4 | Tamper tests | In the executor, a changed weight, prompt token, reply token and hint each make the guest fail | 1 day | $0 |
| M5 | First real proof | One proof of a short request generated and verified by `crates/verifier`; time and peak memory recorded | 1 to 2 days | up to $10, after a go-ahead |
| M6 | Full request and write-up | 512 + 512 proved and verified; `docs/01` and `docs/02` updated with measured figures; README states what was measured | 1 to 2 days | up to $20, after a go-ahead |

Total: about 9 to 15 working days and at most US$30 of GPU rental. M0 to M4 need no GPU and no money.

## Status

| # | State | Record |
|---|---|---|
| M0 | passed, 21 Nov 2026; the stop rule did not fire | `research/runs/M0-exit-test.md`; `research/log.md`, entry of 21 Nov 2026; decision D-007 |
| M1 | passed, 22 Nov 2026; the stop rule did not fire: the first attempt measured 79.91 %, the second 98.13 % | `research/runs/M1-exit-test.md`; `research/log.md`, entry of 22 Nov 2026; decision D-008; `specs/SPEC-0003-integer-gpt2.md` |
| M2 | passed, 22 Nov 2026; no stop rule applies to it. The guest's logits on the request of 16 + 16 tokens have the SHA-256 of the native ones; 24,147,804,228 cycles; 7.010 cycles per multiply-add in the products with an int8 matrix, against the 4.875 to 7.000 of `docs/01-baseline.md` | `research/runs/M2-exit-test.md`; `research/log.md`, entry of 22 Nov 2026 on milestone M2; `docs/01-baseline.md`, section 5 |
| M3 | passed, 22 Nov 2026; the stop rule did not fire. The request of 16 + 16 tokens passes in mode checked with the logits of mode plain and of the native code: 3,260,186,740 cycles against 24,147,804,228 for the plain guest of M2, and 24,116,716,849 for the guest of M3 in mode plain: 7.40 times fewer, like with like (derived). The request of 512 + 512 tokens was also run: 22,108,731,834 cycles, against a stop rule of 2.6 x 10^11. `model/designs.py` reads the cycles per multiply-accumulate of the check (18.02 to 19.86, with both challenges), per hinted value (15.13) and per other value (19.08), each derived from the measured cycles of the run, in place of its guesses. No security claim is made for the check. The record was made again: a check of the first one found that the reported prover gas depended, in its last digit, on the folder of the checkout, and the build of the guest was corrected so that the program is the same file in every folder | `research/runs/M3-exit-test.md`; `research/log.md`, entries of 22 Nov 2026 on milestone M3 and on its correction; `specs/SPEC-0002-checked-matmul.md` (Draft); `plan/DECISIONS.md`, the figures beside P-8 |
| M4 | passed, 22 Nov 2026; no stop rule applies to it. In SP1's executor, on GPT-2 124M with the request of 16 + 16 tokens, the guest in mode checked stops for the expected reason in each of 27 cases: a changed weight (3 cases; the commitment), a changed prompt token (3), a changed reply token (6) and a changed hint (15), each with exit code 1, no public values and a panic that names the requirement, with product, block, head and position for a failed check. Two cases must be accepted and are: the control, which executes the 3,260,186,740 cycles of the record of M3, and a claim about another model with its own commitment, which the guest cannot refuse and the verifier of M5 and M6 must. The guest program did not change. No security claim: a case that passes shows that this change was refused, nothing about changes that were not tried | `research/runs/M4-exit-test.md`; `research/log.md`, entry of 22 Nov 2026 on milestone M4; `crates/README.md`, "Tamper tests"; `research/evidence/sp1-findings.md`, section H11; `plan/DECISIONS.md`, P-9, settled since by D-010 |
| M5 | passed, 23 Nov 2026; the stop rule did not fire. **Part B**, recorded on 23 Nov 2026: on a rented GPU machine with one NVIDIA L40S, on 22 Nov 2026, SP1's CUDA prover made a compressed proof of the checked guest on GPT-2 124M for the request of 16 + 16 tokens, in 1048.124 s of proving (19.284 s to set up the key), with at most 27,535 MiB of GPU memory in use over 205 samples and a peak resident memory of 24,663,805,952 bytes for SP1's GPU server and 453,980,160 for the proving process; the proof has 1,272,787 bytes (measured). `crates/verifier` accepts it on the laptop against the recorded commitment, in 0.03 s, and refuses each of 10 changed cases for the expected reason (measured). That is 3,110,497 cycles per second (derived); 512 + 512 tokens project to 7,108 s at that rate, 7,206 s by prover gas. Beside what the exit test asks for, a second run the same day made a proof of the request of 64 + 64 tokens, in 1441.584 s of proving, 1,273,171 bytes, accepted and tried in the same 10 changed cases here (measured; section B9): 0.988 times what the first projects (derived). It is one proof of each of two requests, and no security claim is made. No cost and no price is recorded here. **Part A**, 22 Nov 2026, at no cost and without a GPU: the commands that make a proof and verify it exist; a compressed proof of the checked guest on the synthetic model `synth-c` (597,503 cycles), made with SP1's CPU prover in 37.281 s with a peak memory footprint of 13.70 GB, 1,272,695 bytes, is accepted by `crates/verifier` (measured; the GB derived); at the command line the verifier refuses each of 14 changed cases for the expected reason, among them changed claims, public values and proofs, a proof of another program and a proof of a run that stopped, and the changes of the wider sweeps were refused too (measured); the scripts for the GPU machine exist and were tried here as far as possible. Part A says nothing about GPT-2 and predicts no GPU. The stop rule: the check of the card and the reading of the provider's terms were recorded before a machine was rented, and it did not fire; that was not an approval to rent | `research/runs/M5-exit-test.md`, Parts A and B; `research/log.md`, entry of 22 Nov 2026 on part A and of 23 Nov 2026 on part B of milestone M5; `crates/README.md`, "Proving and verifying"; `research/evidence/sp1-findings.md`, sections H12 and H13 |
| M6 | passed, 23 Nov 2026; no stop rule fired. The machine was rented by the session that directs the build, on the owner's go-ahead ("go M6") in that session. On a rented GPU machine with one NVIDIA L40S, on 23 Nov 2026, SP1's CUDA prover made a compressed proof of the checked guest of M3, unchanged, on GPT-2 124M for the full request of 512 + 512 tokens (`tests/requests/gpt2-512x512.txt`), in 6358.076 s of proving (17.022 s to set up the key), with at most 27,249 MiB of GPU memory in use over 1241 samples and a peak resident memory of 32,282,886,144 bytes for SP1's GPU server and 2,487,296,000 for the proving process; the proof has 1,276,755 bytes (measured). `crates/verifier` accepts it on the laptop against the recorded commitment and the tracked request, and refuses each of the same 10 changed cases for the expected reason (measured). That is 3,477,268 cycles per second, and 0.882 to 0.905 times what the proofs of 16 + 16 and 64 + 64 tokens projected (derived). `docs/01-baseline.md` (section 6) and `docs/02-designs.md` ("Design 2, proved on a GPU") have the measured figures and say what was not measured, among them the time to serve GPT-2 124M, so no cost-versus-serving multiple of it is stated; the README says what was measured: one compressed proof of one request, made once on one machine. No security claim is made. No cost and no price is recorded here | `research/runs/M6-exit-test.md`; `research/log.md`, entry of 23 Nov 2026 on milestone M6; `plan/DECISIONS.md`, D-009 and D-010 |

`scripts/test-all.sh` runs every test in the repository; each milestone adds its tests to it.

## Stop rules

- M1: top-token agreement with the float model below 80 % on the prompt set after two attempts. Report; do
  not start M2. The 80 % is a working threshold chosen here. For reference, the benchmark reports 86 % and
  92 % for the two systems it lists, and 96 % to 98 % for plain 8-bit copies of their models (measured by the
  benchmark, on other models).
- M3: checked mode measured at more than 10 times the estimate (above 2.6 x 10^11 cycles for the full
  request). Report before going on. Did not fire: 22,108,731,834 cycles (measured, 22 Nov 2026).
- Any step that would spend money, or run longer than two hours locally, needs a stated cost and a go-ahead.
- M0: the GPU prover's licence does not allow this use. Report with the OpenVM and ZisK alternatives.
- M5: no GPU is rented before the choice of card has been checked against section 2.8 of NVIDIA's driver
  licence and the rental provider's terms have been read (`ARCHITECTURE.md`, risk 5). The money figures
  above assume rented RTX 5090 cards. If the check rules that card out, report with the price of the
  alternative before going on. Added on 21 Nov 2026, when an audit of the licence reading of M0 found
  that section (`docs/05-open-questions.md`, Q18).
  **The check was made on 22 Nov 2026** (`research/evidence/sp1-findings.md`, section H13): for an NVIDIA
  L40S, a data-centre card and not a GeForce or Titan one, section 2.8 is read as not reaching it, with
  what was not established beside it; and the terms of the rental provider were read in full, from a
  copy made outside the build session. They restrict automated access to the provider's data and the
  publication of its prices, and one clause on benchmarks is ambiguous for publishing a proving time
  measured on a rented machine. The check is a reading of texts and not legal advice, and it is not an
  approval: whether to rent, what card and at what cost is the owner's decision. The money figures above
  still assume RTX 5090 cards; no rental price of another card is recorded in this repository, because the
  provider's terms restrict what may be published of its prices. The rental index of the RTX 5090 that the
  estimates use is itself made from that provider's offers, by ethproofs; whether the terms reach it is for
  the owner to decide (section H13).

## Working rules for the build session

- Follow `CLAUDE.md`. One dated branch and one pull request per milestone, opened when the exit test passes;
  never commit or push to `main`; never merge.
- Every figure written into `docs/` is measured, with the command that produced it, or stays labelled an
  estimate.
- Tests first for anything bit-exact. The guest, the native Rust and the NumPy reference must agree.
- No security claim. `SPEC-0002` stays "Draft" until a person has reviewed it.
- Small agents, at most two at a time.
- Questions of direction go back to the research session; they are not decided in the build.

## What is deliberately out of scope

Zero knowledge, sampling, models larger than GPT-2, a precompile (design 3), a second zkVM, the benchmark
adapter, and any public post. Each can follow now that M6 is done; which comes next is phase 4 of
`ROADMAP.md`, a decision for the owner and the research session.
