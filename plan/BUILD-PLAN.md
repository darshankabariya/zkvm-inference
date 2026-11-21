# Build plan: a first prover for GPT-2 124M (design 2)

Written 21 Nov 2026. Architecture: `plan/ARCHITECTURE.md`. Time and cost figures are estimates.

## Milestones

Each milestone ends with a short report in `research/log.md` and a pull request. Do not start the next one
until its exit test passes. If a stop rule fires, stop and report.

| # | Milestone | Exit test | Time (guess) | Money |
|---|---|---|---|---|
| M0 | Toolchain spike | A trivial SP1 guest executes locally with a cycle count; SP1's GPU prover licence is read and summarised; hint passing and reading 100 MB of input are shown to work | half a day | $0 |
| M1 | Integer GPT-2 | `SPEC-0003` written; NumPy and native Rust forward passes agree bit for bit on 20 prompts; fidelity report produced | 2 to 4 days | $0 |
| M2 | Plain guest (design 1) | Guest output equals native output bit for bit on a 16 + 16 request; cycle count recorded; instructions per multiply-add compared with the 4.9 to 7 in `docs/01` | 1 to 2 days | $0 |
| M3 | Checked guest (design 2) | Same request passes in checked mode; cycle count recorded; measured instructions per field multiply and per other value replace the guesses in `model/designs.py` | 2 to 3 days | $0 |
| M4 | Tamper tests | In the executor, a changed weight, prompt token, reply token and hint each make the guest fail | 1 day | $0 |
| M5 | First real proof | One proof of a short request generated and verified by `crates/verifier`; time and peak memory recorded | 1 to 2 days | up to $10, after a go-ahead |
| M6 | Full request and write-up | 512 + 512 proved and verified; `docs/01` and `docs/02` updated with measured figures; README states what was measured | 1 to 2 days | up to $20, after a go-ahead |

Total: about 9 to 15 working days and at most US$30 of GPU rental. M0 to M4 need no GPU and no money.

## Stop rules

- M1: top-token agreement with the float model below 80 % on the prompt set after two attempts. Report; do
  not start M2.
- M3: checked mode measured at more than 10 times the estimate (above 2.6 x 10^11 cycles for the full
  request). Report before going on.
- Any step that would spend money, or run longer than two hours locally, needs a stated cost and a go-ahead.
- M0: the GPU prover's licence does not allow this use. Report with the OpenVM and ZisK alternatives.

## Working rules for the build session

- Follow `CLAUDE.md`. Branch and pull request per milestone; never commit to `main`; never push unless told.
- Every figure written into `docs/` is measured, with the command that produced it, or stays labelled an
  estimate.
- Tests first for anything bit-exact. The guest, the native Rust and the NumPy reference must agree.
- No security claim. `SPEC-0002` stays "Draft" until a person has reviewed it.
- Small agents, at most two at a time.
- Questions of direction go back to the planning session, not decided in the build.

## What is deliberately out of scope

Zero knowledge, sampling, models larger than GPT-2, a precompile (design 3), a second zkVM, the benchmark
adapter, and any public post. Each can follow once M6 is done.
