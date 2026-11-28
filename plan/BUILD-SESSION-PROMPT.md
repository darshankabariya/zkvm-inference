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
milestone of the first build plan; what follows is a decision of phase 4 of `plan/ROADMAP.md`, and anything
that rents a GPU needs the owner's go-ahead with a stated cost. M7 passed on 24 Nov 2026:
`research/runs/M7-exit-test.md` (a cheaper guest, measured in the executor; a new program and key). M8 to M10
passed on 24, 25 and 26 Nov 2026 (`research/runs/M8-exit-test.md`, `M9-exit-test.md`, `M10-exit-test.md`), and M11,
going public, was done on 27 Nov 2026 up to what only the owner can do (`research/runs/M11-exit-test.md`).
M12, Stage 2 complete, was done on 28 Nov 2026 (`research/runs/M12-exit-test.md`, `M12-full-requests.md`).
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

## Prompts for milestones M7 and M8 (written 24 Nov 2026)

For one unattended session that does M7 and then M8, paste the third block instead (written 24 Nov 2026,
on the owner's go-ahead for M8 in advance). Paste the first block as the first message of a new session for M7. Paste the second only after M7 is
merged. The plan of M7 and M8 is pull request #10 (branch `plan-m7-m8-2026-11-24`); the M7 session starts
from `main` once that is merged, and from the branch if it is not.

```
Build task: milestone M7 of plan/BUILD-PLAN.md, "a cheaper guest, measured in the executor". Laptop only:
no GPU, no money.

Start: the plan is pull request #10 (branch plan-m7-m8-2026-11-24). Run `git status` (it must be clean) and
`gh pr view 10 --repo darshankabariya/zkvm-inference --json state`. If it is MERGED: `git checkout main`,
`git pull https://github.com/darshankabariya/zkvm-inference.git main`, then check that
plan/BUILD-PLAN.md has the section "Milestones M7 and M8". If it is not merged: `git checkout
plan-m7-m8-2026-11-24`, and say in your pull request that it carries the plan's commits. Either way, then
`git checkout -b m7-cheaper-guest-<today's date>`; all work goes on that branch.

Read first, in this order, and do not start before you have: CLAUDE.md; plan/BUILD-PLAN.md, all of it, then
its section "Milestones M7 and M8" a second time; plan/DECISIONS.md, D-009, D-010, D-011 and the P-8 table;
specs/SPEC-0002-checked-matmul.md (sections 6, 8, 9, 13 and 14); specs/SPEC-0001-claim.md;
specs/SPEC-0003-integer-gpt2.md (section 6); crates/README.md; research/runs/M3-exit-test.md (how the
runs were made and the table of regions); the last three entries of research/log.md. Then run
scripts/m1-setup.sh and scripts/test-all.sh --quick before changing anything, and keep their output.

Do M7 as the plan writes it, in its order: (1) the digest of the hints by Poseidon2 (D-011), (2) the logits
digest made cheap, (3) the code outside the products tuned, time-boxed. Each change in its own commit, with
cycles, gas and the PROGRAM line measured in SP1's executor on 16 + 16 and 512 + 512 tokens. Then the exit
test, then two verifier agents that did not build it, on a clean clone, then fixes (at most three rounds),
then the record (research/runs/M7-exit-test.md, research/log.md, the documents a result contradicts), then a
pull request from that branch to main. Stop at the pull request and report to me in at most
twenty lines: the cycles and gas of both requests before and after each change, whether Poseidon2 met
D-011's condition, and what was left undone.

Rules against wrong knowledge:
- Every fact about SP1 comes from its source under ~/.cargo/registry/src/index.crates.io-*/ (the sp1-*
  crates at 6.10.0) or from a run on this machine, cited with file and line or command. The plan's cost
  figures for the hashes are estimates; only your measurements count.
- The top-level workspace (crates/check, crates/host) must keep needing nothing of SP1. The plan proposes
  how (a trait for the digest of the hints, the native Poseidon2 in crates/sp1 through
  sp1_primitives::poseidon2_init()); if that does not work without changing a rule of CLAUDE.md, ask me.
- Nothing about SP1's API, Poseidon2's parameters or its constants from memory. The native Poseidon2
  digest is tested against vectors that the precompile produces in the executor; the Python oracle reads
  the digest from such a file instead of computing Poseidon2.
- Every number is measured with its command, derived by a script in model/, or labelled an estimate.
- If the plan and the code disagree, or a fact you need is in neither the repository nor SP1's source, stop
  and ask me instead of guessing.
- The integer model must not change: replies and logits stay bit for bit those of the records.

Other rules: follow CLAUDE.md and the working rules of plan/BUILD-PLAN.md. Never commit to main and never
merge: I merge. Commit with `git -c commit.gpgsign=false commit`, push with
`git push https://github.com/darshankabariya/zkvm-inference.git <branch>`. No rental, no spending, no
contact with anyone, no post anywhere but this repository's pull requests. No security claim; SPEC-0002
stays Draft. At most two agents at once, each with one narrow job and the files to read named.
```

```
Build task: milestone M8 of plan/BUILD-PLAN.md, "the M7 program on a GPU, and why the GPU waits".

Read first: CLAUDE.md; plan/BUILD-PLAN.md, section "Milestones M7 and M8"; research/runs/M7-exit-test.md;
research/runs/M6-exit-test.md (how the GPU run was made, and its section 9); research/runs/serving-time.md
(header and section 7); README.md, "Set up, M5"; the entries of research/log.md on M5 part B, M6 and the
serving run (what went wrong on rented machines).

First, on the laptop and at no cost: the changes to scripts/m5-gpu-run.sh and model/serving.py the plan
lists, with their tests; the bundle of the merged M7 commit (scripts/m5-bundle.sh). Then stop and give me a
cost statement: the offer (one NVIDIA L40S), its hourly price, the hours you expect for 16 + 16 and then
512 + 512 (no 64 + 64), and the total, against the credit left in my rental account, which you may read but
must not print anywhere tracked. That credit is all M8 may spend: I will not add more, and later GPU work
moves to another provider. Rent nothing before I say yes to that statement. If both proofs with a 30 %
margin do not fit the credit, propose 512 + 512 alone; if that does not fit either, rent nothing and say so.
Set the machine's own stop timer so that the rental ends before the credit runs out.

On the machine: follow the plan's "Rental safety" whole, follow its stop rules, copy the files off and check
their SHA-256 before giving the machine back. Then verify on the laptop, record (research/runs/M8-exit-test.md),
two verifier agents, fixes, and a pull request from branch m8-gpu-<date>. Report in at most twenty lines,
with the new proving times, the new multiples and what the GPU waited for.

Rules: the same as for M7, and nothing of the rental (provider, host, address, price, account, credit) in any
tracked file.
```

```
One unattended session: milestone M7 of plan/BUILD-PLAN.md, then, only if M7 passes, milestone M8. I am
asleep; nobody will answer questions until morning.

Part 1, M7: read plan/BUILD-SESSION-PROMPT.md, the section "Prompts for milestones M7 and M8", and follow
its first block (the M7 prompt) word for word, with one change: after its pull request is open, do not stop
and report; go on to part 2 if M7 passed.

M7 passed means: its exit test passed, both verifiers passed within three rounds of fixes, and its pull
request is open. If any of that is not so, or a stop rule of M7 fired, stop there, rent nothing, and write
the report for me.

Part 2, M8: follow the second block of that section, with these changes. My go-ahead for the rental is
given now, in advance: do not wait for a yes to the cost statement; write it into your report instead, and
rent only if it fits the credit left in my rental account, which is all you may spend (both proofs with a
30 % margin, else 512 + 512 alone, else nothing). Branch m8-gpu-<date> from M7's branch, and make the bundle
from the head commit of M7's pull request. Follow "Rental safety" in plan/BUILD-PLAN.md whole; the rental
commands that worked before are in your memory notes on the rental account. Give the machine back as soon
as the files are copied off and checked, and confirm that no instance is left running. Open M8's pull
request (based on M7's branch) when its exit test and verifiers pass.

Throughout: never merge; never touch main; work in this session yourself, with at most two agents at once
(the verifiers), and no multi-agent workflow. If something needs my decision, do not guess: stop that part,
leave the work committed on its branch, give back any rented machine, and write down the question. End
with one report of at most thirty lines covering M7 and M8: what passed, the cycles, gas, proving times and
multiples, what the GPU waited for, what was spent against the credit (in this report only, not in any
tracked file), and the links to the pull requests.
```

## Prompt for milestone M9 (written 25 Nov 2026)

For one unattended session, overnight. The plan of M9 is pull request #16 (branch `plan-m9-2026-11-25`).

```
One unattended session, overnight: milestone M9 of plan/BUILD-PLAN.md, "feed the GPU". I am asleep; nobody
will answer questions until morning.

Start: `git status` must be clean. The plan is pull request #16 (branch plan-m9-2026-11-25). Run
`gh pr view 16 --repo darshankabariya/zkvm-inference --json state`. If it is MERGED: `git checkout main`,
`git pull https://github.com/darshankabariya/zkvm-inference.git main`, and check that plan/BUILD-PLAN.md has
the section "Milestone M9". If it is not merged: `git checkout plan-m9-2026-11-25`, and say in your pull
request that it carries the plan's commits. Then `git checkout -b m9-feed-gpu-<today's date>`; all work goes
on that branch.

Read first, in this order, and do not start before you have: CLAUDE.md; plan/BUILD-PLAN.md, the section
"Milestones M7 and M8" (above all M8 and its "Rental safety"), then the section "Milestone M9" twice;
research/runs/M8-exit-test.md (how the runs were made, the samples, sections 5 and 9) and
research/runs/M8-64x64.md; research/evidence/sp1-findings.md, sections H12 to H14; crates/README.md,
"Proving and verifying"; the last four entries of research/log.md. Then run scripts/test-all.sh --quick
before changing anything, and keep its output.

Do M9 as the plan writes it: part A on the laptop (SP1's GPU server read in its source, with file and line;
the correction of CLAUDE.md in its own commit; the scripts with their tests; the bundles; the cost
statement), then part B. My go-ahead for the rentals is given now, in advance: at most US$10 for all of M9,
every machine together, and at most three rentals. You may register the laptop's existing SSH public key
(~/.ssh/id_ed25519.pub) with the rental account. Do not wait for a yes to the cost statement: write it into
your report, and rent only if the estimate with a 30 % margin fits what is left of the cap. Use the rental
CLI that is installed (its path and version stood here until 27 Nov 2026; D-014): do not upgrade it, never print its key, and
record nothing of the rental (provider, account, host, address, price, credit) in a tracked file. Give each
machine back as soon as its files are copied off and checked, and confirm at the end that no instance is
left running.

Then verify every proof on the laptop, record (research/runs/M9-exit-test.md, research/log.md, the
documents a result contradicts), have two verifier agents that did not build it check it, each in a fresh
clone, make the fixes they ask for (at most three rounds), and open a pull request from that branch to main.

Rules against wrong knowledge:
- Every fact about SP1's GPU server comes from its source at commit d83ed91, cited with file and line, or
  from a run you made, with its command. The plan's reading of the server is a starting point to check, not
  a fact.
- Every number is measured with its command, derived by a script in model/, or labelled an estimate. There
  is one proof per configuration: say so wherever a ratio between two of them is quoted.
- Machines differ in more than their CPUs. Compare runs on the same machine first, and say what differs
  between machines.
- No change to SP1, to the guest program or to crates/verifier/program.txt, and no build of SP1 from source.
  A patch that the reading suggests is written down for a later milestone.
- If the plan and what you find disagree, or something needs my decision, do not guess: stop that part,
  leave the work committed on its branch, give back any rented machine, and write the question down.

Other rules: follow CLAUDE.md. Never commit to main and never merge: I merge. Commit with
`git -c commit.gpgsign=false commit`, push with
`git push https://github.com/darshankabariya/zkvm-inference.git <branch>`. No contact with anyone and no post
anywhere but this repository's pull requests. No security claim. Work in this session yourself, with at most
two agents at once (the verifiers), and no multi-agent workflow.

End with one report of at most thirty lines: the table of configurations (proving time, average GPU
utilisation, share of samples at 0 %, CPU use), the full request's proving time and multiple against M8's,
what the GPU waited for, what each of the three things I asked for gave (a better machine, less fully idle
time, a higher average utilisation), what was spent against the US$10 cap (in this report only), that no
instance is left running, and the link to the pull request.
```

## Prompts for milestones M10 and M11 (written 26 Nov 2026)

Two sessions, one after the other. The plan of both is pull request #18 (branch `plan-m10-m11-2026-11-26`), and the
owner's choice of Gemma 3 270M for M10 is pull request #20 (branch `plan-m10-gemma-2026-11-26`). M11 starts only
after M10's pull request is merged, in a new session. Before M10: accept the Gemma terms on Hugging Face for
`google/gemma-3-270m`, and log in on the laptop with a read token (`convert/.venv/bin/hf auth login`).

### M10: a second architecture

```
One session, unattended where it can be: milestone M10 of plan/BUILD-PLAN.md, "a second architecture". I may be
away for hours; do not wait for answers you can do without.

Start: `git status` must be clean. The plan is pull request #18 (merged) and its update for Gemma 3 270M, pull
request #20 (branch plan-m10-gemma-2026-11-26). Run `gh pr view 20 --repo darshankabariya/zkvm-inference
--json state`. If it is MERGED: `git checkout main`, `git pull https://github.com/darshankabariya/zkvm-inference.git
main`, and check that plan/BUILD-PLAN.md, "Milestone M10", names Gemma 3 270M. If it is not merged: `git checkout
plan-m10-gemma-2026-11-26`, and say in your pull request that it carries the plan's commits. Then `git checkout -b
m10-second-architecture-<today's date>`; all work goes on that branch.

Before anything else, while I am still here: check that this laptop can download google/gemma-3-270m from Hugging
Face with the token I logged in with (`convert/.venv/bin/hf`; fetch its config.json only). Never print the token,
never write it into a file of the repository and never copy it to a rented machine. If access is refused, stop and
tell me at once.

Read first, in this order, and do not start before you have: CLAUDE.md; plan/DECISIONS.md, D-012 to D-015;
plan/BUILD-PLAN.md, the section "Milestone M10" twice, then "Milestone M9" and M8's "Rental safety";
specs/SPEC-0003-integer-gpt2.md; crates/README.md; research/runs/M1-exit-test.md, M3-exit-test.md,
M9-exit-test.md and serving-time.md (how each was made); the last three entries of research/log.md. Then run
scripts/test-all.sh --quick before changing anything, and keep its output.

Do M10 as the plan writes it: part A on the laptop (the model's files at a pinned revision and their licence,
SPEC-0004 first, three implementations that agree, fidelity, the guest in mode checked in the executor, tamper
cases, a CPU proof of a synthetic model, the table of what the new architecture touched, the cost statement), then
part B. My go-ahead for the rentals is given now, in advance: at most US$10 for all of M10, at most two rentals.
The model is Gemma 3 270M, my choice for its name: do not switch to another model without me; if it is ruled out,
stop and report.
Do not wait for a yes to the cost statement: write it into your report, and rent only if the estimate with a 30 %
margin fits what is left of the cap and part A's stop rules did not fire. Use the rental CLI that is installed
(its path stood here until 27 Nov 2026; D-014): do not upgrade it, never print its key, and record nothing of the rental (provider,
account, host, address, price, credit) in a tracked file. Give each machine back as soon as its files are copied
off and checked, and confirm at the end that no instance is left running.

Then verify every proof on the laptop, record (research/runs/M10-exit-test.md, research/log.md, the documents a
result contradicts), have two verifier agents that did not build it check it, each in a fresh clone, make the
fixes they ask for (at most three rounds), and open a pull request from that branch to main.

Rules against wrong knowledge:
- Every fact about the model (architecture, sizes, licence, tokenizer) comes from its own files at the pinned
  revision, cited; the plan's figures for it are asserted from memory and are a starting point to check. Its
  details (the sliding window, the norms, the rotary bases, the beginning-of-sequence token) are held to the float
  reference of transformers, bit for bit where integers are compared and by top token where floats are.
- Every number is measured with its command, derived by a script in model/, or labelled an estimate.
- GPT-2's program, its key and its records must not change: crates/sp1/tests/program.rs holds that. Nothing under
  SP1, crates/check or the verifier's code changes; if one must, that is a finding against the claim under test:
  stop that part and write it down.
- If the plan and what you find disagree, or something needs my decision, do not guess: stop that part, leave the
  work committed on its branch, give back any rented machine, and write the question down.

Other rules: follow CLAUDE.md. Never commit to main and never merge: I merge. Commit with
`git -c commit.gpgsign=false commit`, push with
`git push https://github.com/darshankabariya/zkvm-inference.git <branch>`. No contact with anyone and no post
anywhere but this repository's pull requests. No security claim. Work in this session yourself, with at most two
agents at once (the verifiers), and no multi-agent workflow.

End with one report of at most thirty lines: the model and its pinned revision and licence, and what its terms ask
of this repository; fidelity; cycles and
gas of both requests beside GPT-2's; both proving times, the serving time and the multiple beside GPT-2's
8.02 x 10^4; the tamper cases; the table of what the new architecture touched (and whether anything in SP1,
crates/check or the verifier changed); what was spent against the US$10 cap (in this report only); that no
instance is left running; and the link to the pull request.
```

### M11: going public

```
One session: milestone M11 of plan/BUILD-PLAN.md, "going public". You did not build this repository; read it as a
stranger would, and make it ready for strangers. Nothing is rented and nothing is proved.

Start: `git status` must be clean. Check that M10 is merged: `gh pr list --repo darshankabariya/zkvm-inference
--state merged --limit 5` must show M10's pull request (#21) and the update of M11's plan after it (branch
plan-m11-after-m10-2026-11-27). If either is missing, stop and say so. Then `git checkout main`,
`git pull https://github.com/darshankabariya/zkvm-inference.git main`, and `git checkout -b
m11-go-public-<today's date>`; all work goes on that branch.

Read first, in this order: CLAUDE.md; plan/DECISIONS.md, D-012 to D-015; plan/BUILD-PLAN.md, the section
"Milestone M11" twice, with its subsections "What M10 changed for M11", "The README's look and voice" and "The roadmap by
stage, made to be updated";
plan/PUBLIC-RELEASE-CHECKLIST.md; README.md,
RESULTS.md, BUILDING.md; docs/README.md; research/runs/M9-exit-test.md and M10-exit-test.md;
research/evidence/gemma3-findings.md. Then run scripts/test-all.sh --quick before changing anything,
and keep its output.

Do M11 as the plan writes it: the owner's ten requirements and every box of the checklist, each with how it was
checked. The README follows "The README's look and voice": the hero figure "one prover, swappable ends", the
headline table, "Works with", the two real proofs (GPT-2 and Gemma) to verify on a laptop, prepared as assets of
the release v0.1.0 and never tracked (D-016), and "Why you might not want this yet". It
shows the idea and the four stages with their results and the internal milestone numbers nowhere; at most four
animated SVG figures (CSS only, no script, light and dark, still under reduced motion), every
number in them stated in the README with its grade; two architectures and what adding a third takes, never "any
model works today"; a roadmap by stage; INTEGRATION.md, BUILDING.md and ADDING-A-MODEL.md; the licence files;
no rental provider named in any tracked file and no dollar figure computed from a provider's prices. History:
list the commits that name the provider or hold anything ruled out, and rewrite nothing.

Then have two verifier agents that did not write the changes read the repository as strangers would, each in a
fresh clone, make the fixes they ask for (at most three rounds), and open a pull request from that branch to main.
Push the branch first and check on GitHub that each SVG figure is served from the branch (`gh api` on its raw
path); say in the pull request that the rendering in both themes is for me to look at.

Rules against wrong knowledge:
- Every number comes from a script under model/ or a record under research/runs/, and matches its output; a stage
  estimate with no script behind it says "not estimated yet".
- Nothing presents the ideas as new and nothing claims security; SPEC-0002 stays Draft.
- If the plan and what you find disagree, or something needs my decision (anything about history above all), do
  not guess: leave the work committed on its branch and write the question down.

Other rules: follow CLAUDE.md. Never commit to main, never merge and never change the repository's visibility,
description, topics or settings: I do those. Commit with `git -c commit.gpgsign=false commit`, push with
`git push https://github.com/darshankabariya/zkvm-inference.git <branch>`. No contact with anyone and no post
anywhere but this repository's pull requests. Work in this session yourself, with at most two agents at once (the
verifiers), and no multi-agent workflow.

End with one report of at most thirty lines: the checklist, box by box (ticked, or why not); the README's stages
with their results; the figures; the commits in history that name the provider or hold anything ruled out; what
only I can do (merge, create the release v0.1.0 with the two proofs, switch to public, description and topics,
issues, the decision on history); and the link to
the pull request.
```

## Prompt for milestone M12 (written 28 Nov 2026)

One session, after M11's pull request and the pull request of M12's plan (branch `plan-m12-stage2-2026-11-28`) are
both merged. The repository stays private until after M12 (`plan/DECISIONS.md`, D-017).

(On 28 Nov 2026 the build session of M12 took the name of the rental provider's command line out of the prompt
below, where the planning session had written its path: no tracked file names the provider, `plan/DECISIONS.md`,
D-014. Nothing else of the prompt was changed.)

### M12: Stage 2 complete

```
One session, unattended where it can be: milestone M12 of plan/BUILD-PLAN.md, "Stage 2 complete". I may be away
for hours; do not wait for answers you can do without.

Start: `git status` must be clean. `gh pr list --repo darshankabariya/zkvm-inference --state merged --limit 5` must
show M11's pull request and the one of M12's plan (branch plan-m12-stage2-2026-11-28). If either is missing, stop and
say so. Then `git checkout main`, `git pull https://github.com/darshankabariya/zkvm-inference.git main`, note the
commit (it is the baseline whose code verifies the proofs of M9 and M10), and `git checkout -b
m12-stage2-<today's date>`; all work goes on that branch.

Read first, in this order, and do not start before you have: CLAUDE.md; plan/DECISIONS.md, D-009, D-011, D-016 and
D-017; plan/BUILD-PLAN.md, the section "Milestone M12" twice, then "Working rules for the build session", "Milestone
M10" and M8's "Rental safety"; specs/SPEC-0001-claim.md and SPEC-0002-checked-matmul.md; research/evidence/
sp1-findings.md, H15 and H16; crates/README.md; research/runs/M9-exit-test.md and M10-exit-test.md (how each was
made); the last three entries of research/log.md. Then run scripts/test-all.sh --quick before changing anything, and
keep its output.

Do M12 as the plan writes it: part A on the laptop in its order (item 3, the order of the pass over a weight matrix;
item 2, several requests in one proof, after reading the benchmark's adapter documents; Gemma's own code measured; new programs for both models; the GPU server's
patch made ready; the script of figures; the cost statement), each step ending with the quick suite passing and a
commit, then part B.
My go-ahead for the rentals is given now, in advance: at most US$10 for all of M12, at most two rentals. Do not wait
for a yes to the cost statement: write it into your report, and rent only if the estimate with a 30 % margin fits what
is left of the cap and part A's stop rules did not fire. The machine does every step by itself: try the route with a
small file first, run one script there that makes one archive of the results, and give the machine back by a step
that checks it is gone; never leave a machine to stop itself with the only copy of the results. Use the rental CLI
that is installed: do not upgrade it, never print its key, and record nothing of the rental
(provider, account, host, address, price, credit) in a tracked file. Confirm at the end that no instance is left
running.

Then verify every proof on the laptop, record (research/runs/M12-exit-test.md, research/log.md, RESULTS.md, the
README's results and figures, plan/ROADMAP.md's Stage 2 items, and the documents a result contradicts), prepare the
release v0.1.0 with M12's proofs (the files in an ignored folder, their SHA-256, the notes with the Gemma notice, the
commands; do not create it), re-check plan/PUBLIC-RELEASE-CHECKLIST.md on everything M12 added, have two verifier
agents that did not build it check it, each in a fresh clone, make the fixes they ask for (at most three rounds), and
open a pull request from that branch to main.

Rules against wrong knowledge:
- Every number is measured with its command, derived by a script in model/, or labelled an estimate. The planning
  session's expectations in the plan are estimates to be replaced, not results.
- The check's mathematics must not change: item 3 only reorders memory reads, and a test shows that every value the
  check computes is the same. If it is not, stop that item.
- SP1 changes only in its GPU server, built from tag v6.10.0 with the tracked patch, on the rented machine. Every
  proof verifies with the verifier code built from the same pinned SP1 crates.
- The proofs of M9 and M10 keep verifying with the code of the baseline commit; check it in a fresh clone.
- If the plan and what you find disagree, or something needs my decision, do not guess: stop that part, leave the
  work committed on its branch, give back any rented machine, and write the question down.

Other rules: follow CLAUDE.md. Never commit to main and never merge: I merge. Never create the release or change the
repository's visibility, description, topics or settings: I do those. Commit with `git -c commit.gpgsign=false
commit`, push with `git push https://github.com/darshankabariya/zkvm-inference.git <branch>`. No contact with anyone
and no post anywhere but this repository's pull requests. No security claim. Work in this session yourself, with at
most two agents at once (the verifiers), and no multi-agent workflow.

End with one report of at most thirty lines:
- each of the four items: done and measured, or stopped and why;
- for both models: cycles, prover gas, proving times and multiples beside M9's and M10's;
- the cost per request of a batch of 8;
- the GPU server's A/B and the control on the same machine;
- the test that item 3 computes the same values, and the tamper cases;
- that the old proofs still verify at the baseline commit;
- the table of what M12 touched;
- what the benchmark's documents say about proving a session's requests together;
- the release prepared (files, SHA-256);
- what was spent against the US$10 cap (in this report only), and that no instance is left running;
- the link to the pull request.
```

## Prompt for milestone M13 (written 29 Nov 2026)

One session, after the pull request of M13's plan (branch `plan-m13-stage3-costing-2026-11-29`) is merged. M13 needs no
GPU and no money, and changes neither guest program (`plan/DECISIONS.md`, D-019).

### M13: cost the inner-product precompile

```
One session, unattended where it can be: milestone M13 of plan/BUILD-PLAN.md, "cost the inner-product precompile". I
may be away for hours; do not wait for answers you can do without.

Start: `git status` must be clean. `gh pr list --repo darshankabariya/zkvm-inference --state merged --limit 5` must
show M12's pull request (#25) and the one of M13's plan (branch plan-m13-stage3-costing-2026-11-29). If either is
missing, stop and say so. Then `git checkout main`, `git pull https://github.com/darshankabariya/zkvm-inference.git
main`, note the commit, and `git checkout -b m13-stage3-costing-<today's date>`; all work goes on that branch.

Read first, in this order, and do not start before you have: CLAUDE.md; plan/DECISIONS.md, D-017, D-018 and D-019,
and P-10; plan/BUILD-PLAN.md, the section "Milestone M13" twice, then "Working rules for the build session" and
"Milestone M12"; specs/SPEC-0002-checked-matmul.md; research/evidence/sp1-findings.md, C, D, G, H14 and H16;
docs/02-designs.md, "Design 3" and "From design 2 to design 3"; docs/05-open-questions.md, Q2; crates/README.md;
research/runs/M12-exit-test.md and M12-full-requests.md (where M12's figures come from); the last three entries of
research/log.md. Then run scripts/test-all.sh --quick before changing anything, and keep its output.

Do M13 as the plan writes it, in its order: the baseline; section H17 read and recorded; the variant whose sums go
through SP1's 256-bit multiply-add, measured in SP1's executor on both models and both requests; model/
m13_precompile.py; what a fork takes, in docs/02-designs.md; the results written into the README's Stage 3, plan/
ROADMAP.md and RESULTS.md; the question for me. Each step ends with the quick suite passing and a commit. Then have
two verifier agents that did not build it check it, each in a fresh clone, make the fixes they ask for (at most three
rounds), and open a pull request from that branch to main.

Rules against wrong knowledge:
- Every number is measured with its command, derived by a script in model/, or labelled an estimate. The planning
  session's expectations and its reading of SP1's source in the plan are to be checked, not copied: cite file and
  line as you read them, and say where you found otherwise.
- The guest programs of M12 and their keys must not change: any variant is behind a feature and is never the
  recorded program. Check the programs' tests and, if the release's files are on the machine,
  scripts/verify-release.sh, at the start and at the end.
- SP1 stays the pinned crates =6.10.0. Build no fork of SP1, and build or run nothing from attachments/raw/; read its
  clone only.
- A variant must give every sum of the check bit for bit; if it does not, stop that step.
- If the plan and what you find disagree, or something needs my decision (whether to build the precompile, when to
  release), do not guess: stop that part, leave the work committed on its branch, and write the question down.

Other rules: follow CLAUDE.md. Never commit to main and never merge: I merge. Never create the release or change the
repository's visibility, description, topics or settings. Commit with `git -c commit.gpgsign=false commit`, push with
`git push https://github.com/darshankabariya/zkvm-inference.git <branch>`. Nothing is rented in M13. No contact with
anyone and no post anywhere but this repository's pull requests. No security claim. Work in this session yourself,
with at most two agents at once (the verifiers), and no multi-agent workflow.

End with one report of at most twenty-five lines:
- what H17 found, in five lines at most, and where it disagrees with the plan's reading;
- the 256-bit variant: cycles and prover gas of both models and both requests beside M12's, or why it stopped;
- the projection for a dedicated table: prover gas and proving time of both full requests, the range and its main
  assumption;
- what a fork takes, and the estimate in days for building it;
- the README's Stage 3 line as it now stands;
- that both programs and their keys are unchanged and the release's proofs still verify;
- the question for me, with the figures I need to answer it;
- the link to the pull request.
```
