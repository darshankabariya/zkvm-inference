# Prompt for the build session

Paste the block below as the first message of a new session opened in this repository.

```
Build task: a first working prover for GPT-2 124M inside an unmodified zkVM, using design 2 (the guest
checks each matmul by random projection instead of computing it).

Read first, in this order: CLAUDE.md, README.md, plan/ARCHITECTURE.md, plan/BUILD-PLAN.md,
specs/SPEC-0001-claim.md, specs/SPEC-0002-checked-matmul.md, docs/02-designs.md (the assumptions table).

Today: milestone M0 only (toolchain spike), then stop and report:
1. Read the licence files of SP1 and of its GPU prover; say in two lines whether research use and
   publishing benchmarks are allowed. Quote the clauses.
2. Install the SP1 toolchain locally. State what it installs and how large it is before installing, and
   confirm it runs on this machine's operating system and processor.
3. A trivial guest that reads a 100 MB input, hashes it and sums it: execute it locally and report the
   cycle count and wall time.
4. Show how hints are passed to a guest, with a ten-line example.
5. Write the result into research/log.md and open a pull request from a dated branch. Do not merge.

Rules: follow CLAUDE.md and the working rules in plan/BUILD-PLAN.md. No GPU rental and no spending without
my go-ahead with a stated cost. No security claims. Every number is measured, with its command, or labelled
an estimate. If a stop rule in plan/BUILD-PLAN.md fires, stop and report. Keep agents few and small.

After M0 I will decide whether to continue to M1 (the integer model).
```

For later milestones, replace the "Today" paragraph with the milestone's row from `plan/BUILD-PLAN.md`.

M0 was run on 21 Nov 2026 and passed: `research/runs/M0-exit-test.md`. M1 passed on 22 Nov 2026:
`research/runs/M1-exit-test.md`. M2 passed on 22 Nov 2026: `research/runs/M2-exit-test.md`. M3 passed on
22 Nov 2026: `research/runs/M3-exit-test.md`. M4 passed on 22 Nov 2026: `research/runs/M4-exit-test.md`.
M5 passed on 23 Nov 2026: `research/runs/M5-exit-test.md`, part A (22 Nov 2026, one laptop) and part B (the
proof of GPT-2 124M on 16 + 16 tokens, and a second one on 64 + 64, made on a rented GPU machine on
22 Nov 2026 and recorded on 23 Nov 2026). M6 passed on 23 Nov 2026: `research/runs/M6-exit-test.md` (the
full request of 512 + 512 tokens, proved once on a rented GPU machine of the same kind). It was the last
milestone of `plan/BUILD-PLAN.md`; what follows is a decision of phase 4 of `plan/ROADMAP.md`, and anything
that rents a GPU needs the owner's go-ahead with a stated cost.
A session for a milestone after M6 should also read
`specs/SPEC-0003-integer-gpt2.md`, `specs/SPEC-0002-checked-matmul.md` (the check as built, the order and
encoding of the hints, and in section 14 the reading on exit codes), `crates/README.md` (what the
guest does in its two modes, why it stops and how the host reads the reason, the four Cargo
workspaces, what keeps the guest program the same file in every folder, the cycle tracker, the tamper
tests, proving and verifying), `research/evidence/sp1-findings.md`, section H11 (what a verifier must require of the exit code;
SP1's executor reports no exit code without gas estimation), `plan/DECISIONS.md`, D-009 and D-010,
which settled P-8 and P-9 on 23 Nov 2026 and keep the guest program as it is, the README's
"Set up" section, and run `scripts/m1-setup.sh` and `scripts/test-all.sh --quick` before changing
anything. A prover gas is a figure of one program at its addresses: a record that quotes one also shows
the `PROGRAM` line of the guest that gave it, and a change to the guest's build is checked by building
in two folders and comparing that line (`research/log.md`, the entry on the correction of M3).
