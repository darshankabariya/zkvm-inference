# Record of milestone M12: Stage 2 complete

**State, 28 Nov 2026: parts A and B are done, and every proof of a real model of part B is verified on the
laptop.** Milestone
M12 of `plan/BUILD-PLAN.md` has four items on both architectures. Part A, on the development machine and at no
cost, built and measured two of them in SP1's executor and made a third ready. Part B, on one rented machine
with one NVIDIA L40S, proved the programs before M12 again (item 4, the control), the programs of M12 with
SP1's released GPU server and with a patched build of it (item 1), a batch of eight requests of each model
(item 2), and the full request of 512 + 512 tokens of each model, and served both models on the same machine.
The table "What the exit test asks" below says where each requirement is shown.

**After this record was closed, on the same day, both full requests were proved again** with SP1's released GPU
server on a faster machine: `M12-full-requests.md`. Those two proofs are the release's files since then, and
points 1 and 2 of "Open, for the owner" below are settled there and in `plan/DECISIONS.md`, D-018. This
record's projection for the full request of GPT-2 124M, 0.965 times the time of M9's proof at the control's
ratio, was not borne out there: 1.000 times on that machine; Gemma 3 270M's 0.899 times was, at 0.896 times.
Nothing below was changed for it but the sentences that say so.

No security claim is made for anything in this record. `specs/SPEC-0002-checked-matmul.md` is a draft that
nobody has reviewed; a tamper case or a refused proof shows that one change was refused, and nothing about
changes that were not tried. Gemma 3 270M is Google's model, released under the Gemma Terms of Use
(https://ai.google.dev/gemma/terms) with the Gemma Prohibited Use Policy; `scripts/m10-setup.sh` downloads it,
and whoever runs that script is bound by both.

Every number below is measured, with its command in the transcript, or derived by `model/m12_stage2.py` from
the transcript (section 18), or called an estimate or a projection. One proof was made of each run: a ratio
between two runs is of two proofs. **The batches and the full requests of part B were proved with a patched
build of SP1's GPU server** (item 1); that build is not SP1's code and Succinct Labs has not reviewed it. The
zkVM, its proof system and its verifier are SP1's own, and every proof here was accepted by SP1's verifier
crate as published.

## The four items

| Item | What | State | Where |
|---|---|---|---|
| 1 | SP1's GPU server takes the card's permit only when a shard's traces are ready | **done and measured: no difference that one run of each can show.** The patched server built on the machine in 354 s; on 16 + 16 tokens its two proofs took 0.996 times the time of the released server's two (1,698.868 s against 1,705.780 s), with the permit held 98 % to 99 % of the time by either | sections 4, 8, 9, 12 |
| 2 | Several requests in one proof | **done and measured:** eight requests of 16 + 16 tokens in one proof cost 109.928 s (GPT-2 124M) and 246.809 s (Gemma 3 270M) per request, 4.883 and 4.708 times less than one such request proved alone on the same machine | sections 2, 9, 13 |
| 3 | The check's pass over a weight matrix in an order that reuses memory | **done and measured, together with item 2:** every value the same as in the old order; on 16 + 16 tokens the proof of GPT-2 124M by the program of M12, which holds items 2 and 3, was cut into 559 shards where the program before had 594 and took 0.953 times the time, and that of Gemma 3 270M into 1,230 where it had 1,873 and took 0.705 times the time. No program with item 3 alone was proved | sections 2, 9, 11 |
| 4 | A control on the machine of the proofs | **done:** the programs of M9 and M10, built again on the machine byte for byte, proved 16 + 16 tokens in 567.112 s and 1,652.159 s, 1.328 and 1.191 times the times of M9 and M10 on their machines | sections 3, 9 |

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
| Two requests of 512 + 512 tokens: cycles; prover gas | 34,558,620,423; 38,746,818,382 PGU | 54,087,233,910; 68,027,953,745 PGU (on the rented machine, section 10: the laptop has not the memory) |
| Per request, against one alone | 1.079 times fewer cycles, 1.106 times less gas | 1.108 times fewer cycles, 1.122 times less gas |
| The part of a run that does not grow with its requests, 16 + 16 tokens | 2,680,580,121 cycles, 89.1 % of one request alone | 5,817,016,278 cycles, 89.6 % |
| The same, 512 + 512 tokens | 2,737,022,187 cycles, 14.7 % | 5,846,549,292 cycles, 19.5 % |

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

## Part B, on a rented machine: done

**How it was run.** The session's first command to rent a machine was refused by the permission layer of the
tool it runs in; the owner then gave the go-ahead in the session, and one machine was rented, once. The laptop
started one script there, `scripts/m12-gpu-all.sh`, from the bundle of `scripts/m12-bundle.sh` at commit
`6a1b4f78b3f93c9b0844609a345172750e001175`, copied the machine's archive after every step and held each copy
to the SHA-256 the machine wrote beside it. The script ended with `M12 ALL DONE: 13 runs ended with a verified
proof` after 24,438 s, 6.79 hours, against the 6.34 machine-hours of the cost statement (8.24 with its margin
of 30 %). The machine was given back once the last archive was on the laptop, and the rental tool's own
listing then showed no instance. Nothing of the rental is in this file.

**The machine** (section 8): one NVIDIA L40S (46,068 MiB, driver 615.71.09), Intel Xeon Gold 6430, 128 CPUs
visible with a quota of 30.72 for the container, Linux 5.15.0-176. **The plan asked for at least 32 effective
CPU cores counted by the container's quota; the machine's quota, read by the script once it ran, was 30.72.**
The session saw this in the first lines of the machine's log and went on with it: M10's machine had 30.60. SP1 6.10.0, M9's configuration R5 for every
proof (`SP1_WORKER_NUM_CORE_WORKERS=8`, `SP1_WORKER_USE_FIXED_PK=true`,
`SP1_WORKER_VERIFY_INTERMEDIATES=false`). Both checkouts' guest programs were built again there and are the
recorded files; the hints made there are those of the laptop. In every proof of a real model the container's
quota held the processes back in some periods (the lines `CONTAINER`, `throttled_periods`), with 15.63 to
17.97 CPUs in use on average over a proof.

**Every proof of the machine** (times and sizes measured; shards counted from SP1's lines; one proof each):

| Run | Program | Request | GPU server | GPT-2 124M | Gemma 3 270M |
|---|---|---|---|---|---|
| Control (item 4) | before M12 (M7, M10) | 16 + 16 | released | 567.112 s, 594 shards | 1,652.159 s, 1,873 shards |
| Items 2 and 3 | M12 | 16 + 16 | released | 540.375 s, 559 shards | 1,165.405 s, 1,230 shards |
| Item 1 | M12 | 16 + 16 | patched | 536.780 s, 559 shards | 1,162.088 s, 1,230 shards |
| Item 1, the patch's change switched off | M12 | 16 + 16 | patched, `SP1_GPU_PERMIT_AFTER_HOST_TRACES=0` | 537.863 s | not run |
| Item 1, eight pinned buffers | M12 | 16 + 16 | patched, `SP1_GPU_CORE_PINNED_BUFFERS=8` | 552.497 s | not run |
| Item 2 | M12 | eight of 16 + 16 in one proof | patched | 879.427 s, 939 shards | 1,974.469 s, 2,143 shards |
| The full request | M12 | 512 + 512 | patched | **3,185.269 s**, 3,507 shards, 1,276,763 bytes | **5,627.036 s**, 6,205 shards, 1,276,765 bytes |

**Item 4, the control** (derived, each ratio of one proof on each machine). The programs of M9 and M10 on the
request of 16 + 16 tokens, with the same settings and the released server, took 1.328 times (GPT-2 124M:
567.112 s against 426.886 s at M9) and 1.191 times (Gemma 3 270M: 1,652.159 s against 1,387.265 s at M10) as
long on this machine as on the machines of those milestones. They were cut into the same numbers of shards as
there, 594 and 1,873. So a time of M12 beside a time of M9 or M10 is of another program **and** a slower
machine. **Why this machine is slower is not established.** Its container has a quota of 30.72 CPUs; M9's
machine had 40.96 and M10's 30.60, less than this one, and M10's was the faster by 1.191 times: the quota alone
does not explain it. What the samples show is that the quota held the processes back more often here: in 708
of 5,813 periods of the control of GPT-2 124M, against 31 of 4,367 of the same proof at M9; in 1,029 of 16,703
of the control of Gemma 3 270M, against 234 of 14,086 at M10 (measured, the lines `CONTAINER` of the three
records), with more CPUs in use on average here (17.80 and 15.63 against 15.14 and 12.46). The machines also
differ in their CPU model, kernel and driver.

**Items 2 and 3, the programs of M12 against the programs before, one machine, the released server**
(derived, each of two proofs):

| 16 + 16 tokens | GPT-2 124M | Gemma 3 270M |
|---|---|---|
| Proving time | 0.953 times (-4.71 %) | 0.705 times (-29.46 %) |
| Shards | 559 against 594: 0.941 times | 1,230 against 1,873: 0.657 times |
| Prover gas, from part A | 0.972 times | 0.969 times |
| Seconds per 10^9 PGU, before and with M12 | 130.460 and 127.930 | 175.217 and 127.594 |

The programs of M12 hold items 2 and 3 together, and no program with one of them alone was proved, so these
ratios are of both. The pass over a weight matrix block after block (item 3) is the change that was made to
cut the shards: Gemma 3 270M's head matrix has 262,144 rows, and the pass column after column met new words of
memory at every step (`research/evidence/sp1-findings.md`, section H16); item 2 changes the claim and, for one
request, not the order in which memory is read. With the programs of M12 the two models take nearly the same
seconds per unit of prover gas on this machine, 127.930 and 127.594 for 10^9 PGU, where the programs before
took 130.460 and 175.217. That fits M10's finding, that prover gas did not predict the proving time across the
two programs, having been that pass; one pair of proofs of each model suggests it and does not establish it.

**Item 1, the patched GPU server** (derived, of four proofs, one of each). Over both models the patched
server's proofs of 16 + 16 tokens took 0.996 times the time of the released server's (GPT-2 124M 0.993 times,
Gemma 3 270M 0.997 times). The permit was held 98.2 % to 99.0 % of the proving time with either server
(section 12), so under configuration R5 there was little idle time for the patch to remove; the estimate of
the plan, "at most about a quarter and may be much less", is replaced by this. The patched build told to take
the permit first, as the release does, took 537.863 s, and with eight pinned buffers 552.497 s, 1.029 times
the patched build's own time: more pinned buffers did not help. A difference of 0.4 % between one run of each
shows nothing either way. **The machine's script went on with the
patched server**, by its rule "the patched server if its sum is smaller", so the batches and the full requests
are proofs made with the patched build. Their proofs verify like every other proof.

**Item 2, a batch of eight requests of 16 + 16 tokens in one proof** (derived, each ratio of two proofs, both
with the patched server):

| | GPT-2 124M | Gemma 3 270M |
|---|---|---|
| The batch | 879.427 s | 1,974.469 s |
| Per request of the batch | 109.928 s | 246.809 s |
| One such request proved alone | 536.780 s | 1,162.088 s |
| Per request of the batch against one alone | 4.883 times cheaper | 4.708 times cheaper |
| The same by the prover gas of part A | 5.125 times | 5.107 times |

The verifier of each model accepted its batch with the eight requests named in order and refused the six
changed cases that `scripts/m12-verify.sh` tries (section 13). On the full request a batch gains little: two
requests of 512 + 512 tokens in one run take 1.106 (GPT-2 124M) and 1.122 (Gemma 3 270M) times less prover
gas per request in the executor; no such proof was made.

**The full request of 512 + 512 tokens, one request proved alone, both models on one machine** (times
measured; the rest derived):

| | GPT-2 124M | Gemma 3 270M |
|---|---|---|
| Proving, the program of M12, this machine, the patched server | 3,185.269 s | 5,627.036 s |
| The proof | 1,276,763 bytes, SHA-256 `3744e4d86eafa7e5bfe9325c4b2c4260ba943afb60352838819c1f4b9db3bac2` | 1,276,765 bytes, SHA-256 `fae2bb09796ea87873b5720d1ca2867dcaa7e3db2405891d114d73a6264c5d50` |
| Shards; at M9 and M10 | 3,507; 3,548 | 6,205; 6,858 |
| Seconds per 10^9 PGU | 148.596 | 147.456 |
| Proving at M9 and M10, the programs before, other machines | 2,484.701 s | 5,254.337 s |
| This proof over that one | 1.282 times | 1.071 times |
| That proof at the control's machine ratio (projected, from one pair of runs) | 3,301 s | 6,258 s |
| This proof over that projection | 0.965 times | 0.899 times |
| Served on this machine with vLLM 0.11.0, GPU-seconds per reply at full load | 3.2064 x 10^-2 | 4.4360 x 10^-2 |
| **Multiple of serving cost, one request proved alone** | **9.93 x 10^4** | **1.27 x 10^5** |
| The multiple at M9 and M10, with the serving runs of their records | 8.02 x 10^4 | 1.20 x 10^5 |

- **The multiples of M12 are higher than those of M9 and M10**, 1.238 and 1.060 times, although the programs
  are cheaper. By the control this machine proved 1.328 and 1.191 times as slowly as the machines of the
  earlier proofs, and it served only 1.036 and 1.010 times as slowly as the machines of the earlier serving
  runs (for GPT-2 124M that was a third machine, the one of `research/runs/serving-time.md`, not M9's). A
  likely reason, not a measurement: serving is mostly the card's work, and the card is the same model, while
  proving also needs the machine's CPUs. Against the earlier proofs at the control's ratio the programs of
  M12 took 0.965 and 0.899 times the time (a projection, from one pair of runs on the short request).
- **The two models on one machine**: Gemma 3 270M's full request took 1.767 times GPT-2 124M's time for 1.780
  times the prover gas and 1.769 times the shards. At M9 and M10 it was 2.115 times the time for 1.784 times
  the gas and 1.933 times the shards, on two machines; that comparison mixed the model, the machine and the
  pass that item 3 changed. Two models and two programs: still not a comparison of one thing changed.
- The plan expected, as estimates, "about 1.1 to 1.5 times faster for GPT-2 and 1.2 to 1.8 times for Gemma"
  on the full request with all four items. The full request was not proved on this machine with the programs
  before, so the nearest figures are the projection above, 0.965 and 0.899 times the time, and the measured
  short request, 0.953 and 0.705 times: less than the plan expected on the full request. The plan's "per
  request on short requests in batches of eight, about 3 to 5 times cheaper" is replaced by 4.883 and 4.708
  times. As the plan said, Stage 2 does not change the order of magnitude.

**Verified on the laptop** (section 13): `scripts/m12-verify.sh` on the machine's last archive ended with
`M12 PROOFS VERIFIED: 12 proofs of the machine, 114 changed cases refused; 1 smallest proofs of a synthetic
model not verified here`. Each proof of one request of a program of M12: `VERIFIED` against the commitment
that the repository records, and ten changed copies refused, each for its reason. One of the ten is the proof
file with one bit of its middle byte changed, which SP1's verifier must reject; for one proof (the run
`patched-8-gpt2`) that copy no longer decoded and was refused as no proof file, so the script made a further
copy with a bit of the next byte changed, which decoded and which SP1's verifier rejected. So for each of
these proofs a changed proof reached SP1's verifier. Each batch: `VERIFIED` with
its eight requests in order, and six changed cases refused. Each proof of the control: the same ten cases with
the code of the baseline commit, and refused for its program by the verifier of this checkout. No GPU, no
weights, no hints, no prover.

**The release `v0.1.0`, prepared and not created** (section 16): the two proofs of the full request are in the
ignored folder `out/release-v0.1.0/` under their release names, their SHA-256 in `release/v0.1.0/SHA256SUMS`,
and the notes in `release/v0.1.0/NOTES.md` with the Gemma notice and with what the patched server is. In a
fresh clone `scripts/verify-release.sh` took 39.69 s, of which 20.34 s and 16.78 s built the two verifiers and
0.34 s and 0.43 s verified the two proofs (measured, one run, the Rust crates already downloaded). The owner
creates the release. Since the proofs of `M12-full-requests.md` these two are no longer the release's
files: the folder, `SHA256SUMS` and the notes name those, made with SP1's released server.

**What part B did not do.** The full request was not proved with the released server or with the programs
before M12 on this machine; no batch of full requests was proved; each proof was made once. The smallest proof,
of a synthetic model, was verified on the machine and not on the laptop. The whole suite, `scripts/test-all.sh`
without `--quick`, was not run with the programs of M12: the quick suite and the exit test of part A were.
`scripts/m12-verify.sh` has no test of its own under `tests/m5`. What the card did
inside the time the permit was held is not established, as at M9.

## What the exit test asks, and where it is shown

| The exit test of `plan/BUILD-PLAN.md`, "Milestone M12" | State | Where |
|---|---|---|
| Each of the four items done and measured, or stopped by a stop rule with its reason | done; no stop rule was applied. The rule for item 2 names "a benchmark rule read two ways" as a case to stop and write the question: one sentence of the benchmark's documents can be read two ways, the question is written (below, 6), and the session did not stop item 2 for it, because the plan also says to build so that both readings work, one request being a batch of one, which was done. Whether that was the right reading of the rule is the owner's to say | the table of the four items; "Open, for the owner", 6 |
| Both models on new programs: the full request proved and verified with the new keys | done: 3,185.269 s and 5,627.036 s, each verified on the laptop with ten changed cases refused | sections 9 and 13 |
| The proving times and multiples beside M9's and M10's | done | "Part B" above; section 18 |
| The cost per request of a batch of 8 short requests | done: 109.928 s and 246.809 s, 4.883 and 4.708 times cheaper than one alone | sections 9 and 18 |
| The A/B of the GPU server | done: 0.996 times, no difference one run of each can show | sections 9, 12 and 18 |
| The control on the same machine | done: 1.328 and 1.191 times the times of M9 and M10 | sections 9 and 18 |
| The README says which figures were made with the patched server, what the patch changes, and that the zkVM, its proof system and its verifier are SP1's own | done | `README.md`, under its first table and in "Related work" |
| The test that the new order of item 3 computes every value the old one did; the tamper cases of both models, batches included | done | section 2 |
| The proofs of M9 and M10 still verify with the code of the baseline commit, in a fresh clone | done | section 3 |
| A table of what M12 touched, by area | done | section 18 |
| The new results in `RESULTS.md`, the README's results, stages and figures, `plan/ROADMAP.md` | done | those files |
| The release `v0.1.0` prepared with M12's proofs | done; not created | section 16; `release/v0.1.0/`; since then with the two proofs of `M12-full-requests.md`, its section 15 |
| `PUBLIC-RELEASE-CHECKLIST.md` re-checked on everything M12 added | done | the checklist, "Re-checked at milestone M12" |
| `scripts/test-all.sh --quick` passes in a fresh clone | done, after part A and again after part B | sections 5 and 17 |
| Two verifier agents, each in a fresh clone | see "The verifiers" below | |

## The verifiers

Two verifier agents that did not build M12 read it at commit `6d4eb08`, each in a fresh clone of its own. One
recomputed the figures from the raw lines of the transcript and read the documents against the record; the
other ran `scripts/m12-verify.sh` on the machine's archive with a baseline clone of its own,
`scripts/verify-release.sh` with the two proofs, and `scripts/test-all.sh --quick`, and read the scripts and
the rules. **Neither found a wrong number or a proof that does not verify**: the recomputed ratios, multiples
and projections are the record's, the 12 proofs verified again with 114 changed cases refused, the release
check and the quick suite passed there. What they found, and what was changed for it (the first round):

| Found | Changed |
|---|---|
| "A machine with more CPUs is what the control points at" was not supported: M10's machine had a smaller quota than this one and was faster | reworded everywhere: the cause is not established; the quotas of the three machines and the counts of throttled periods stand beside it |
| The machine's quota of 30.72 CPUs was under the 32 that the plan asks for, and nothing said so | said under "The machine" and in "Open, for the owner", 9 |
| The seed's tag and message changed for every request, although the plan lists the derivation of the challenges under what must not change; the record did not say so | "Open, for the owner", 3 |
| "No stop rule fired", although the rule for item 2 names "a benchmark rule read two ways" | the table of the exit test says what the session did and why, and leaves the reading to the owner |
| For one proof the changed-bit copy did not decode, so no changed proof reached SP1's verifier for it | `scripts/m5-gpu-verify.sh` makes a further copy until one reaches SP1's verifier and requires it to be rejected; a copy that is accepted fails the script; section 13 is the run with that script |
| `scripts/m12-verify.sh` matched the refusal of two exchanged requests loosely, did not hold the batch to one accepted line per request, and could have lost a line of the list unnoticed | tightened: `claim-prompt`, the count of accepted requests, every line of the list gone through, no command reads the list |
| The gains on the short request were given to item 3 alone; the programs of M12 hold items 2 and 3 | reworded in the record and in seven documents: both changes, no program with one alone was proved |
| Figures made with the patched GPU server without the note beside them, in eleven places | the note added at each; the figure of the stages says it in the picture |
| The release's notes set the times of M12 beside those of M9 and M10 without the control's ratio, and their "What a proof file holds" was that of M11 | both corrected |
| A verifier of one request of a batch needs every request of it, which no document said | `INTEGRATION.md`; "Open, for the owner", 7 |
| Seven commits hold the rental tool's name in the prompt of M12 | "Open, for the owner", 8; the pull request names them |
| The test of the parser's gate did not test it: without the gate it still passed | the made-up record has a run with a proof and no line `DONE`, and a serving run of each model; without the gate three tests fail |
| Grades: shards and the permit's share called measured; arithmetic left in prose in three places; the README's CPU proofs were of the programs before M12; "every proof verified on the laptop" counted the smallest proof; two sentences on batches still said "in the executor" only | corrected; the CPU proofs are those of this record |

A second round, by the same two verifiers at commit `1b80b6c`: every finding of the first round fixed, or
stated as left; again no wrong number, and the proofs verified and the quick suite passed in both clones.
Changed after it: a detail of the rental's offer taken out of this record and of the log; the README's row of a
batch placed under the row it is compared with; the further copy of a changed proof goes on to the next byte
after any refusal that is not SP1's verifier's, and an accepted copy fails the script, with a test; section 13
taken from a run at a commit that holds its scripts; the sentence on SP1's own zkVM added to the roadmap;
four wordings.

Not changed: `scripts/m12-gpu-all.sh` does not hold the quota to the plan's 32 (the script is left as the
machine ran it; "Open", 9); `scripts/m12-verify.sh` has no test under `tests/m5`; a step name of
`scripts/test-all.sh` still says "with the program of M7" of the exit test of M7.

Seen while the fixes were tested, in the session, with its output not kept in this record, and not changed:
two of about ten runs of these tests on the development machine, while other work ran on it, failed in a test of milestone M8 that samples made-up CPU counters while another process writes them
(`tests/m5/test_scripts.py`, `test_the_samples_of_the_cpus`: a share of 55.6 where 50.0 is expected). It reads
two files that are not written in one step, so it depends on timing; it passed in the other runs, and in
both verifiers' clones. A suite that can fail this way is worth a fix before the repository is public.

## Open, for the owner

Points 1 and 2 were settled on 28 Nov 2026, after this record: the README leads with the lowest multiple of
each model (D-018), and the release's two files are proofs made with SP1's released GPU server
(`M12-full-requests.md`). They stand here as they were written.

1. **Which proofs the README leads with.** Its first table now shows M12's two proofs, the ones of the release,
   both made on one machine: 9.93 x 10^4 and 1.27 x 10^5 times serving. The fastest proof of GPT-2 124M
   remains M9's, 2,484.701 s on another machine, 8.02 x 10^4 times; the README says so beside the table. If
   the owner wants the best figure in the first table and the release's proofs below it, that is a change of
   `headline` in `model/public.py` and of the table.
2. **The release's proofs were made with the patched GPU server**, because the machine's rule chose it on a
   difference of 0.4 %, which shows nothing. The notes and the README say so. Proofs of the full request made
   with SP1's released server would need both proved again, 0.88 and 1.56 GPU-hours at this machine's times
   and its set-up beside them: a stated cost and the owner's go-ahead first. Item 1 itself could be dropped from the roadmap as measured without gain under
   configuration R5.
3. **The seed of the check changed for every request, a single one too.** "What must not change" in the plan
   names the derivation of the challenges. Item 2 changed the message that is hashed into the seed: its tag is
   `intgpt2-check-v3` where it was `v2`, and it holds the number of requests, a new field, before the prompt and
   the reply of each, which it held before for the one request (`crates/check/src/challenge.rs`; SPEC-0002,
   section 6). So the challenge vectors of one request alone are
   other numbers than with the programs of M9 and M10; how they are derived from the seed, the field and the
   three checks are as they were. The session took this as part of "the claim's new encoding" of item 2 and
   did not stop for it; `research/log.md` and SPEC-0002 say it, and it is listed here for the owner.
4. **Item 3 is more than a reordering.** The plan says that item 3 only reorders memory reads. With the loop as
   it was, the new order adds a few instructions for each block and column and would have cost slightly more
   cycles than the old one, which the plan's stop rule forbids. The pass was therefore also written two rows a
   step: 35 instructions for two steps where there were 19 for one. Every value is the same integer, and the
   test compares them; the mathematics of the check did not change. If the owner wants the pure reordering, it
   is one function (`block_column` in `crates/check/src/field.rs`), and both programs change again.
5. **The attention checks of a batch share their challenge vectors.** The plan says that the attention checks
   stay per request. They do, in their sums; the challenge vector of a check is, as before, a function of the
   seed and the label alone, so the requests of a batch use the same vector, as the positions of one request
   always did. Giving each request its own vectors would change the derivation of SPEC-0002, section 6. No
   security claim is made either way; the sketch of section 9 does not cover batches.
6. **Whether the benchmark counts a proof of several requests** is not settled by its documents
   (`research/evidence/benchmark-batching.md`). It matters to an adapter, which this repository does not have.
7. **Whoever verifies one request of a batch needs every request of the batch.** The public values of a proof
   hold all prompts and replies, and the verifier is given one request file for each. So one user cannot check
   a reply out of a batch without the other requests of it, and a batch across users would show each user's
   prompt and reply to the others. That is a property of the claim as built (SPEC-0001, section 9), stated now
   in `INTEGRATION.md`; a claim that commits to each request by a hash would change what a verifier checks,
   which the plan makes the owner's decision.
8. **Git history holds the rental tool's name.** The prompt of M12 in `plan/BUILD-SESSION-PROMPT.md` named it by
   the path of its command; the tree no longer does, but seven commits do: `0fbeea5`, `c313d83`, `d6db6e1` and
   `69d6616`, which are on `main` since the plan's pull request, and `bd2bc58`, `7f58990` and `ef7ba9b` of this
   branch. Whether history is rewritten is the owner's decision, as at M11 (D-014).
9. **Why the machine of part B proved more slowly is not established**, and its quota of 30.72 CPUs was under
   the 32 that the plan asked for. It proved the same programs 1.328 and 1.191 times as slowly as the machines
   of M9 and M10; M10's machine had a smaller quota still, so the quota alone is not the reason; the container
   was held back by its quota in far more periods here (the section on the control). Finding out which
   property of a machine matters, before the next rental, is on the roadmap as "later". The machine's script
   printed the quota and did not hold it to the plan's 32: a later run should stop there.

## How to read it

- Lines starting with `$` are commands, typed at the root of the repository; what follows is their output,
  with this machine's paths replaced (`scrub` in `scripts/env.sh`).
- `RESULT execute` lines give the cycles and the prover gas of one run of a guest in SP1's executor;
  `requests=N` at their end is the number of requests of the run, and `prompt=` and `reply=` the tokens of all
  of them. `REGION` lines are the totals of SP1's cycle tracker (`crates/README.md`, "Cycle tracking").
  `PASS-ORDERS` lines compare the two orders of the pass over every weight matrix. `CASE` lines are tamper
  cases, and `TAMPER` their count.
- The sections `## Mode checked, MODEL-WHAT-SIZE` inside section 2, and the one of section 10, are what
  `model/m12_stage2.py` reads; with `--proofs` it reads sections 9 and 11 to 15.
- Sections 1 to 5 are part A as it was recorded, before anything was rented. Step 6 of the exit test in
  section 2 read the proofs of M9 and M10 from `out/release-v0.1.0`; since part B that folder holds the proofs
  of M12, and the script reads the earlier ones from `out/m12/earlier-proofs`.
- In section 11 a batch of eight requests of 16 + 16 tokens is shown as "128 + 128 tokens": the tokens of all
  its prompts and of all its replies.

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

### 6. The figures derived: moved to section 18

When part A was recorded, this section held the figures derived from it. They are derived again from the whole
record, part B included, in section 18.


### 7. Part B: the files of the rented machine

The machine ran one script, `scripts/m12-gpu-all.sh`, from the bundle that `scripts/m12-bundle.sh` made at
commit `6a1b4f78b3f93c9b0844609a345172750e001175`, and packed its results into one archive after every step,
which the laptop copied each time and held to the SHA-256 that the machine wrote beside it. The commits after
that one changed no guest program, no crate and no script that the machine ran: they are scripts of the laptop,
`model/` and documents. The sections below are from the last archive. What is not tracked, with its SHA-256:
the proof files (the list of section 9) and the output of each proving command, compressed with `xz`, which
holds SP1's lines at level debug that sections 11 and 12 are derived from.

```
16559fbe55a18e1cf00055efeff158e0e3aef2c7146142ea68d5341845be0503      413860  work/baseline/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T044910Z.prove.txt.xz
d3d71930f9c159557aff5f12007796b4a46d4f6ef82ac0417defb8472d4aeb4c     1195168  work/baseline/zkvm-inference/out/m12/gemma3/gpu-16x16-20261128T045900Z.prove.txt.xz
18f6b612a26437b81c8cc2480155e58a3a6263a36fc8ae758ceff2a1585baed0      395580  work/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T052658Z.prove.txt.xz
131fff69052e82ab74ff1042cd78a1382071fdfbaf471b417be43b1f67241ff3      831680  work/zkvm-inference/out/m12/gemma3/gpu-16x16-20261128T053621Z.prove.txt.xz
f41658aa993a05addf1bc6a9ea353ef6d0be7ff611bce1d80de578ba57fac0a3      397016  work/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T055611Z.prove.txt.xz
8d5c9864711bdcb416cb805a75b0092696c40ee950c607cf275ecd51028125cf      834080  work/zkvm-inference/out/m12/gemma3/gpu-16x16-20261128T060530Z.prove.txt.xz
c9b37866912c166bc10858bd1a8cdda9e7f513ca776461cc071f0108729e625a      395320  work/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T062520Z.prove.txt.xz
23a22fa6eff39742d82e5c4842ce90ea9a1756ee7d1436c9230a4dc208bcd9d3      398032  work/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T063442Z.prove.txt.xz
681470a839aea4f29b88cb74890e73dfe0e1573a95f0d11f0c4018d273df5c92      705760  work/zkvm-inference/out/m12/gpt2/gpu-8x16x16-20261128T064424Z.prove.txt.xz
29f0439b2c6175edda95309b01b5325d338081de04b3ee7080a8f89324498a85     1502868  work/zkvm-inference/out/m12/gemma3/gpu-8x16x16-20261128T065936Z.prove.txt.xz
21a58e97333a51c9b2196afa2fd5ba39d3c212600b0aa19b108310a509ffa327     2638396  work/zkvm-inference/out/m12/gpt2/gpu-512x512-20261128T075644Z.prove.txt.xz
4dea874203adb972320af7244315d1ca9fac2b5d5edc009f46895d40dadd1f13     4343604  work/zkvm-inference/out/m12/gemma3/gpu-512x512-20261128T085054Z.prove.txt.xz
```

The bundle's files, held on the machine to the SHA-256 they left the laptop with (`results/bundle-sums.txt`):

```
baseline-commit.txt: OK
baseline-guests/intgemma3-guest: OK
baseline-guests/intgpt2-guest: OK
baseline.tar: OK
commit.txt: OK
gas.lines: OK
gemma3-int.bin: OK
gpt2-int.bin: OK
hints.lines: OK
intgemma3-guest: OK
intgpt2-guest: OK
m12-gpu-all.sh: OK
repo.tar: OK
requests/smallest.hints.bin: OK
requests/smallest.txt: OK
```


### 8. The machine and its set-up

The first lines of the machine's log, `results/m12-all.log`: the card, the CPUs and the container's quota (its
two numbers are microseconds of CPU time per period and the period: 30.72 CPUs), the two checkouts with their
programs built again and held to the recorded files, the hints, and the build of the patched GPU server (item 1)
from SP1's source at tag `v6.10.0` with `patches/sp1-gpu-server-v6.10.0-permit.patch`.

```
M12 part B, 2026-11-28T04:38:39Z; the cap: 28800 s
NVIDIA L40S, 46068 MiB, 615.71.09
machine: 128 CPUs online; the quota of the container: 3071999 100000
CPU(s):                                  128
Model name:                              Intel(R) Xeon(R) Gold 6430
Thread(s) per core:                      2
Core(s) per socket:                      32
Socket(s):                               2
CPU(s) scaling MHz:                      43%
NUMA node(s):                            2
MemTotal:       528028708 kB
MemAvailable:   489205924 kB
memory.max of the container: 259536191488
/dev/shm: 65011712 KiB
Linux 5.15.0-176-generic x86_64
== 2026-11-28T04:38:42Z set-up: the checkout of milestone M12
the bundle's files have their SHA-256 (15 files)
commit of M12: 6a1b4f78b3f93c9b0844609a345172750e001175; baseline commit: 69d6616ee1dc97ba6e3f56a92dd45eb7362d6438
rustc 1.99.0 (b940084d7 2026-09-28)
sp1-gpu-server --version: 6.10.0
PROGRAM bytes=206464 sha256=7a0edb4884947c4f130abf306d0d6824838587b7113274ca730d7afe5b2b08ae
IDENTICAL: the program and its verifying key, computed on this machine, are the recorded ones
PROGRAM bytes=223344 sha256=452ebb60747c0d6c26af8822b7df122c86e9073560834ae8d6f6898621e420db
IDENTICAL: the second program and its verifying key, computed on this machine, are the recorded ones
SET UP. Next: scripts/m5-gpu-run.sh
the released GPU server: 263979648 bytes, sha256 4043fe250c471515e144f4ae722b7ea3afd9bdc257609d3bcd9fea6247f74537
DONE setup-new
== 2026-11-28T04:42:20Z set-up: the baseline checkout and the patched GPU server, side by side
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
IDENTICAL: the program and its verifying key, computed on this machine, are the recorded ones
PROGRAM bytes=218040 sha256=186a2761088478185817a846cc39c687b6b23c17bfcc4ddb66506af92a96ff63
IDENTICAL: the second program and its verifying key, computed on this machine, are the recorded ones
SET UP. Next: scripts/m5-gpu-run.sh
DONE setup-old
    Finished `release` profile [optimized] target(s) in 9.20s
    Finished `release` profile [optimized] target(s) in 8.30s
intgpt2 witness: 9 positions, 30 threads, 0.00 s (weights file read before the clock started; writing BASELINE/out/m12/gpt2/requests/smallest.hints.bin included)
intgpt2 witness: 9 positions, 30 threads, 0.00 s (weights file read before the clock started; writing out/m12/gpt2/requests/smallest.hints.bin included)
intgpt2 witness: 9 positions, 30 threads, 0.00 s (weights file read before the clock started; writing BASELINE/out/m12/gemma3/requests/smallest.hints.bin included)
intgpt2 witness: 9 positions, 30 threads, 0.00 s (weights file read before the clock started; writing out/m12/gemma3/requests/smallest.hints.bin included)
IDENTICAL: the hints made here are those of the laptop's lines, for every run
DONE hints
nvcc: Build cuda_12.8.r12.8/compiler.35583870_0
cmake: cmake version 3.28.3
go: go version go1.22.2 linux/amd64
rustc before SP1's toolchain file is read: rustc 1.99.0 (b940084d7 2026-09-28)
SP1 at v6.10.0, commit d83ed91f96701209613720708f36ffce0e98ed33
patch applied:  2 files changed, 55 insertions(+), 1 deletion(-)
sp1 v6.10.0 d83ed91f96701209613720708f36ffce0e98ed33
patch sha256 6d03359efa4e95ac6ca6b9780f1863d5b7be48b2da5900f91bbac2c25bd145d4
rustc rustc 1.100.1 (20ddd0171 2026-11-25)
nvcc Build cuda_12.8.r12.8/compiler.35583870_0
cmake cmake version 3.28.3
server bytes 262997088 sha256 e553bfd52d7c7896becc2e17e2b8a773c8f9f080d8dfdb522d3b9c380b366b3a
server --version: 6.10.0
seconds 354
SERVER BUILT: BUNDLE/server/sp1-gpu-server.patched (354 s)
DONE server-built
```


### 9. The runs

The rest of the machine's log. Each run starts with a line `== TIME run LABEL: MODEL REQUEST, the SERVER GPU
server (sha256 ...)` and ends with `DONE run LABEL` once its proof was made and verified on the machine;
`RESULT prove` has the proving time (`prove_s`). `CONTAINER` and `CPU` are the samples of
`scripts/m5-gpu-run.sh` (the CPUs in use, and the periods in which the container's quota held the processes
back); `RUN` has the settings. `model/m12_proofs.py` reads this section.

```
== 2026-11-28T04:48:46Z the smallest proof
== 2026-11-28T04:48:46Z run m12-smallest: gpt2 smallest, the released GPU server (sha256 4043fe250c471515e144f4ae722b7ea3afd9bdc257609d3bcd9fea6247f74537)
AFFINITY proof=smallest prove=0-127 gpu_server=0-127
CONTAINER proof=smallest samples=3 mean_cpus=1.15 periods=154 throttled_periods=0 throttled_s=0.000
CPU proof=smallest samples=3 mean_cpu_busy_percent=1.3 mean_gpu_server_cpu_percent=80.1 mean_prove_cpu_percent=4.4
GPU RUN DONE: 1 proof(s) made and verified, 21 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=1.216 setup_s=14.973 prove_s=2.784 sp1_verify_s=0.131 peak_rss_bytes=41418752 gpu_server_peak_rss_bytes=12567068672 proof_bytes=1272703 public_values_bytes=134 vkey=0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82 requests=1
RUN proof=smallest label=m12-smallest cpus=all cpu_list=all cpus_allowed=128 cpu_quota=30.72 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
SAMPLES proof=smallest prover=cuda samples=4 gpu_mem_mib=6265 gpu_util_percent=2 gpu_server_rss_kib=11685916 prove_rss_kib=38808
SERVER-ENV proof=smallest RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
VERIFIED
DONE run m12-smallest
== 2026-11-28T04:49:07Z the control (item 4): the programs of M9 and M10, the released server
== 2026-11-28T04:49:09Z run control-gpt2: gpt2 16x16, the released GPU server (sha256 4043fe250c471515e144f4ae722b7ea3afd9bdc257609d3bcd9fea6247f74537) --skip-smallest
AFFINITY proof=16x16 gpu_server_children: sp1-native-runn=0-127
AFFINITY proof=16x16 prove=0-127 gpu_server=0-127
CONTAINER proof=16x16 samples=113 mean_cpus=17.80 periods=5813 throttled_periods=708 throttled_s=161.547
CPU proof=16x16 samples=113 mean_cpu_busy_percent=14.5 mean_gpu_server_cpu_percent=1775.6 mean_prove_cpu_percent=0.6
GPU RUN DONE: 1 proof(s) made and verified, 587 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=not-counted gas=not-counted client_s=0.901 setup_s=14.823 prove_s=567.112 sp1_verify_s=0.127 peak_rss_bytes=455290880 gpu_server_peak_rss_bytes=30237507584 proof_bytes=1272787 public_values_bytes=218 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
RUN proof=16x16 label=control-gpt2 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=30.72 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
SAMPLES proof=16x16 prover=cuda samples=114 gpu_mem_mib=27351 gpu_util_percent=100 gpu_server_rss_kib=28406892 prove_rss_kib=304080
SERVER-ENV proof=16x16 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
VERIFIED
DONE run control-gpt2
== 2026-11-28T04:58:59Z run control-gemma3: gemma3 16x16, the released GPU server (sha256 4043fe250c471515e144f4ae722b7ea3afd9bdc257609d3bcd9fea6247f74537) --skip-smallest
AFFINITY proof=16x16 gpu_server_children: sp1-native-runn=0-127
AFFINITY proof=16x16 prove=0-127 gpu_server=0-127
CONTAINER proof=16x16 samples=325 mean_cpus=15.63 periods=16703 throttled_periods=1029 throttled_s=198.981
CPU proof=16x16 samples=325 mean_cpu_busy_percent=12.8 mean_gpu_server_cpu_percent=1558.6 mean_prove_cpu_percent=0.4
GPU RUN DONE: 1 proof(s) made and verified, 1676 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=273120524 hints_bytes=35213824 cycles=not-counted gas=not-counted client_s=1.161 setup_s=14.577 prove_s=1652.159 sp1_verify_s=0.132 peak_rss_bytes=930193408 gpu_server_peak_rss_bytes=30613258240 proof_bytes=1272789 public_values_bytes=220 vkey=0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181
RUN proof=16x16 label=control-gemma3 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=30.72 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
SAMPLES proof=16x16 prover=cuda samples=326 gpu_mem_mib=27351 gpu_util_percent=100 gpu_server_rss_kib=28571396 prove_rss_kib=606816
SERVER-ENV proof=16x16 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
VERIFIED
DONE run control-gemma3
CONTROL prove_s gpt2=567.112 gemma3=1652.159
== 2026-11-28T05:26:57Z the programs of M12 on 16 + 16 tokens, the released server
== 2026-11-28T05:26:57Z run new-gpt2: gpt2 16x16, the released GPU server (sha256 4043fe250c471515e144f4ae722b7ea3afd9bdc257609d3bcd9fea6247f74537) --skip-smallest
AFFINITY proof=16x16 gpu_server_children: sp1-native-runn=0-127
AFFINITY proof=16x16 prove=0-127 gpu_server=0-127
CONTAINER proof=16x16 samples=108 mean_cpus=17.87 periods=5550 throttled_periods=734 throttled_s=161.601
CPU proof=16x16 samples=108 mean_cpu_busy_percent=14.6 mean_gpu_server_cpu_percent=1783.7 mean_prove_cpu_percent=0.6
GPU RUN DONE: 1 proof(s) made and verified, 560 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=not-counted gas=not-counted client_s=1.361 setup_s=15.086 prove_s=540.375 sp1_verify_s=0.125 peak_rss_bytes=456171520 gpu_server_peak_rss_bytes=29424721920 proof_bytes=1272795 public_values_bytes=226 vkey=0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82 requests=1
RUN proof=16x16 label=new-gpt2 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=30.72 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
SAMPLES proof=16x16 prover=cuda samples=109 gpu_mem_mib=27351 gpu_util_percent=100 gpu_server_rss_kib=27481828 prove_rss_kib=304824
SERVER-ENV proof=16x16 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
VERIFIED
DONE run new-gpt2
== 2026-11-28T05:36:21Z run new-gemma3: gemma3 16x16, the released GPU server (sha256 4043fe250c471515e144f4ae722b7ea3afd9bdc257609d3bcd9fea6247f74537) --skip-smallest
AFFINITY proof=16x16 gpu_server_children: sp1-native-runn=0-127
AFFINITY proof=16x16 prove=0-127 gpu_server=0-127
CONTAINER proof=16x16 samples=230 mean_cpus=17.97 periods=11827 throttled_periods=1547 throttled_s=356.494
CPU proof=16x16 samples=230 mean_cpu_busy_percent=14.6 mean_gpu_server_cpu_percent=1793.5 mean_prove_cpu_percent=0.5
GPU RUN DONE: 1 proof(s) made and verified, 1189 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=273120524 hints_bytes=35213824 cycles=not-counted gas=not-counted client_s=0.912 setup_s=14.789 prove_s=1165.405 sp1_verify_s=0.129 peak_rss_bytes=931037184 gpu_server_peak_rss_bytes=31288492032 proof_bytes=1272797 public_values_bytes=228 vkey=0x006ff692da2f58b3aa0599fff3a8b2e7a315734b055e694649bb6ab498cf61e3 requests=1
RUN proof=16x16 label=new-gemma3 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=30.72 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
SAMPLES proof=16x16 prover=cuda samples=231 gpu_mem_mib=27383 gpu_util_percent=100 gpu_server_rss_kib=28276744 prove_rss_kib=909216
SERVER-ENV proof=16x16 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
VERIFIED
DONE run new-gemma3
NEW prove_s gpt2=540.375 gemma3=1165.405
== 2026-11-28T05:56:11Z the patched server (item 1): the same two proofs
== 2026-11-28T05:56:11Z run patched-gpt2: gpt2 16x16, the patched GPU server (sha256 e553bfd52d7c7896becc2e17e2b8a773c8f9f080d8dfdb522d3b9c380b366b3a) --skip-smallest
AFFINITY proof=16x16 gpu_server_children: sp1-native-runn=0-127
AFFINITY proof=16x16 prove=0-127 gpu_server=0-127
CONTAINER proof=16x16 samples=107 mean_cpus=17.84 periods=5501 throttled_periods=761 throttled_s=159.264
CPU proof=16x16 samples=107 mean_cpu_busy_percent=14.6 mean_gpu_server_cpu_percent=1780.0 mean_prove_cpu_percent=0.6
GPU RUN DONE: 1 proof(s) made and verified, 556 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=not-counted gas=not-counted client_s=1.249 setup_s=14.754 prove_s=536.780 sp1_verify_s=0.127 peak_rss_bytes=455700480 gpu_server_peak_rss_bytes=28725383168 proof_bytes=1272795 public_values_bytes=226 vkey=0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82 requests=1
RUN proof=16x16 label=patched-gpt2 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=30.72 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
SAMPLES proof=16x16 prover=cuda samples=108 gpu_mem_mib=27351 gpu_util_percent=100 gpu_server_rss_kib=27261464 prove_rss_kib=304236
SERVER-ENV proof=16x16 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
VERIFIED
DONE run patched-gpt2
== 2026-11-28T06:05:29Z run patched-gemma3: gemma3 16x16, the patched GPU server (sha256 e553bfd52d7c7896becc2e17e2b8a773c8f9f080d8dfdb522d3b9c380b366b3a) --skip-smallest
AFFINITY proof=16x16 gpu_server_children: sp1-native-runn=0-127
AFFINITY proof=16x16 prove=0-127 gpu_server=0-127
CONTAINER proof=16x16 samples=230 mean_cpus=17.90 periods=11829 throttled_periods=1502 throttled_s=333.123
CPU proof=16x16 samples=230 mean_cpu_busy_percent=14.6 mean_gpu_server_cpu_percent=1786.5 mean_prove_cpu_percent=0.4
GPU RUN DONE: 1 proof(s) made and verified, 1188 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=273120524 hints_bytes=35213824 cycles=not-counted gas=not-counted client_s=1.016 setup_s=15.959 prove_s=1162.088 sp1_verify_s=0.130 peak_rss_bytes=930766848 gpu_server_peak_rss_bytes=30516047872 proof_bytes=1272797 public_values_bytes=228 vkey=0x006ff692da2f58b3aa0599fff3a8b2e7a315734b055e694649bb6ab498cf61e3 requests=1
RUN proof=16x16 label=patched-gemma3 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=30.72 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
SAMPLES proof=16x16 prover=cuda samples=231 gpu_mem_mib=27319 gpu_util_percent=100 gpu_server_rss_kib=28185156 prove_rss_kib=607140
SERVER-ENV proof=16x16 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
VERIFIED
DONE run patched-gemma3
PATCHED prove_s gpt2=536.780 gemma3=1162.088
== 2026-11-28T06:25:19Z run patched-off-gpt2: gpt2 16x16, the patched GPU server (sha256 e553bfd52d7c7896becc2e17e2b8a773c8f9f080d8dfdb522d3b9c380b366b3a) --skip-smallest --env SP1_GPU_PERMIT_AFTER_HOST_TRACES=0
AFFINITY proof=16x16 gpu_server_children: sp1-native-runn=0-127
AFFINITY proof=16x16 prove=0-127 gpu_server=0-127
CONTAINER proof=16x16 samples=108 mean_cpus=17.47 periods=5552 throttled_periods=735 throttled_s=158.169
CPU proof=16x16 samples=108 mean_cpu_busy_percent=14.3 mean_gpu_server_cpu_percent=1742.9 mean_prove_cpu_percent=0.6
GPU RUN DONE: 1 proof(s) made and verified, 560 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=not-counted gas=not-counted client_s=1.355 setup_s=14.790 prove_s=537.863 sp1_verify_s=0.127 peak_rss_bytes=455446528 gpu_server_peak_rss_bytes=30913867776 proof_bytes=1272795 public_values_bytes=226 vkey=0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82 requests=1
RUN proof=16x16 label=patched-off-gpt2 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=30.72 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8 env=SP1_GPU_PERMIT_AFTER_HOST_TRACES=0
SAMPLES proof=16x16 prover=cuda samples=109 gpu_mem_mib=27383 gpu_util_percent=100 gpu_server_rss_kib=27215312 prove_rss_kib=303988
SERVER-ENV proof=16x16 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_GPU_PERMIT_AFTER_HOST_TRACES=0 SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
VERIFIED
DONE run patched-off-gpt2
== 2026-11-28T06:34:41Z run patched-8-gpt2: gpt2 16x16, the patched GPU server (sha256 e553bfd52d7c7896becc2e17e2b8a773c8f9f080d8dfdb522d3b9c380b366b3a) --skip-smallest --env SP1_GPU_CORE_PINNED_BUFFERS=8
AFFINITY proof=16x16 gpu_server_children: sp1-native-runn=0-127
AFFINITY proof=16x16 prove=0-127 gpu_server=0-127
CONTAINER proof=16x16 samples=112 mean_cpus=17.67 periods=5757 throttled_periods=818 throttled_s=204.693
CPU proof=16x16 samples=112 mean_cpu_busy_percent=14.6 mean_gpu_server_cpu_percent=1762.8 mean_prove_cpu_percent=0.6
GPU RUN DONE: 1 proof(s) made and verified, 581 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=not-counted gas=not-counted client_s=1.361 setup_s=19.684 prove_s=552.497 sp1_verify_s=0.096 peak_rss_bytes=455397376 gpu_server_peak_rss_bytes=35645128704 proof_bytes=1272795 public_values_bytes=226 vkey=0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82 requests=1
RUN proof=16x16 label=patched-8-gpt2 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=30.72 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8 env=SP1_GPU_CORE_PINNED_BUFFERS=8
SAMPLES proof=16x16 prover=cuda samples=113 gpu_mem_mib=27363 gpu_util_percent=100 gpu_server_rss_kib=33923224 prove_rss_kib=304196
SERVER-ENV proof=16x16 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_GPU_CORE_PINNED_BUFFERS=8 SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
VERIFIED
DONE run patched-8-gpt2
BETTER server: patched (16 + 16 tokens, both models: released 540.375 + 1165.405 s, patched 536.780 + 1162.088 s)
DONE better patched
== 2026-11-28T06:44:24Z a batch of eight requests of 16 + 16 tokens in one proof (item 2), the patched server
batch of 8, gpt2: 843 s estimated, 1396 s needed, 21255 s left
== 2026-11-28T06:44:24Z run batch8-gpt2: gpt2 8x16x16, the patched GPU server (sha256 e553bfd52d7c7896becc2e17e2b8a773c8f9f080d8dfdb522d3b9c380b366b3a) --skip-smallest
AFFINITY proof=8x16x16 gpu_server_children: sp1-native-runn=0-127
AFFINITY proof=8x16x16 prove=0-127 gpu_server=0-127
CONTAINER proof=8x16x16 samples=176 mean_cpus=17.64 periods=9046 throttled_periods=1065 throttled_s=236.366
CPU proof=8x16x16 samples=176 mean_cpu_busy_percent=14.4 mean_gpu_server_cpu_percent=1758.6 mean_prove_cpu_percent=1.1
GPU RUN DONE: 1 proof(s) made and verified, 910 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=128 reply=128 weights_bytes=128057104 hints_bytes=122536448 cycles=not-counted gas=not-counted client_s=0.912 setup_s=15.945 prove_s=879.427 sp1_verify_s=0.128 peak_rss_bytes=670363648 gpu_server_peak_rss_bytes=30506696704 proof_bytes=1273971 public_values_bytes=1402 vkey=0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82 requests=8
RUN proof=8x16x16 label=batch8-gpt2 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=30.72 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
SAMPLES proof=8x16x16 prover=cuda samples=177 gpu_mem_mib=27383 gpu_util_percent=100 gpu_server_rss_kib=27550984 prove_rss_kib=577300
SERVER-ENV proof=8x16x16 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
VERIFIED
DONE run batch8-gpt2
batch of 8, gemma3: 1826 s estimated, 2674 s needed, 20344 s left
== 2026-11-28T06:59:35Z run batch8-gemma3: gemma3 8x16x16, the patched GPU server (sha256 e553bfd52d7c7896becc2e17e2b8a773c8f9f080d8dfdb522d3b9c380b366b3a) --skip-smallest
AFFINITY proof=8x16x16 gpu_server_children: sp1-native-runn=0-127
AFFINITY proof=8x16x16 prove=0-127 gpu_server=0-127
CONTAINER proof=8x16x16 samples=391 mean_cpus=17.38 periods=20100 throttled_periods=2131 throttled_s=449.567
CPU proof=8x16x16 samples=391 mean_cpu_busy_percent=14.2 mean_gpu_server_cpu_percent=1732.6 mean_prove_cpu_percent=1.1
GPU RUN DONE: 1 proof(s) made and verified, 2016 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=128 reply=128 weights_bytes=273120524 hints_bytes=281710592 cycles=not-counted gas=not-counted client_s=1.006 setup_s=14.095 prove_s=1974.469 sp1_verify_s=0.130 peak_rss_bytes=1423720448 gpu_server_peak_rss_bytes=32387727360 proof_bytes=1273973 public_values_bytes=1404 vkey=0x006ff692da2f58b3aa0599fff3a8b2e7a315734b055e694649bb6ab498cf61e3 requests=8
RUN proof=8x16x16 label=batch8-gemma3 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=30.72 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
SAMPLES proof=8x16x16 prover=cuda samples=392 gpu_mem_mib=27319 gpu_util_percent=100 gpu_server_rss_kib=31431236 prove_rss_kib=961436
SERVER-ENV proof=8x16x16 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
VERIFIED
DONE run batch8-gemma3
== 2026-11-28T07:33:13Z the executor: two requests of 512 + 512 tokens of the second model
DONE executor-gemma3-2x512x512
hints values 636559360 bytes 2546237440 sha256 08fc66bd84f8af2a3190ba6a8cd4f7fdc7d14f0d3d68b6ba7726624a9729dbc1
hints values 636559360 bytes 2546237440 sha256 08fc66bd84f8af2a3190ba6a8cd4f7fdc7d14f0d3d68b6ba7726624a9729dbc1
hints digest c07d1f09af166537a671aa69874fa048192f291aec6f355003ca9772eb30fa1a
CHECKED hints=636559360 challenges=478720 weight_pass=268042240 linear_rows=684326912 attention=302137344
RESULT execute mode=checked prompt=1024 reply=1024 weights_bytes=273120524 hints_bytes=2546237440 cycles=54087233910 gas=68027953745 wall_s=1142.052 checks_passed=8 requests=2
	Elapsed (wall clock) time (h:mm:ss or m:ss): 22:59.55
	Maximum resident set size (kbytes): 21227064
== 2026-11-28T07:56:43Z the full request of 512 + 512 tokens, the patched server
full request, gpt2: 2742 s estimated, 3865 s needed, 16916 s left
== 2026-11-28T07:56:44Z run full-gpt2: gpt2 512x512, the patched GPU server (sha256 e553bfd52d7c7896becc2e17e2b8a773c8f9f080d8dfdb522d3b9c380b366b3a) --skip-smallest
AFFINITY proof=512x512 gpu_server_children: sp1-native-runn=0-127
AFFINITY proof=512x512 prove=0-127 gpu_server=0-127
CONTAINER proof=512x512 samples=631 mean_cpus=16.70 periods=32424 throttled_periods=2734 throttled_s=525.668
CPU proof=512x512 samples=631 mean_cpu_busy_percent=13.7 mean_gpu_server_cpu_percent=1664.2 mean_prove_cpu_percent=1.4
GPU RUN DONE: 1 proof(s) made and verified, 3249 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=512 reply=512 weights_bytes=128057104 hints_bytes=782698496 cycles=not-counted gas=not-counted client_s=0.927 setup_s=16.036 prove_s=3185.269 sp1_verify_s=0.126 peak_rss_bytes=2027495424 gpu_server_peak_rss_bytes=34987450368 proof_bytes=1276763 public_values_bytes=4194 vkey=0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82 requests=1
RUN proof=512x512 label=full-gpt2 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=30.72 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
SAMPLES proof=512x512 prover=cuda samples=632 gpu_mem_mib=27415 gpu_util_percent=100 gpu_server_rss_kib=32420172 prove_rss_kib=1917936
SERVER-ENV proof=512x512 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
VERIFIED
DONE run full-gpt2
full request, gemma3: 4869 s estimated, 6630 s needed, 13665 s left
== 2026-11-28T08:50:54Z run full-gemma3: gemma3 512x512, the patched GPU server (sha256 e553bfd52d7c7896becc2e17e2b8a773c8f9f080d8dfdb522d3b9c380b366b3a) --skip-smallest
AFFINITY proof=512x512 gpu_server_children: sp1-native-runn=0-127
AFFINITY proof=512x512 prove=0-127 gpu_server=0-127
CONTAINER proof=512x512 samples=1114 mean_cpus=16.03 periods=57250 throttled_periods=4405 throttled_s=867.186
CPU proof=512x512 samples=1114 mean_cpu_busy_percent=13.1 mean_gpu_server_cpu_percent=1596.4 mean_prove_cpu_percent=1.6
GPU RUN DONE: 1 proof(s) made and verified, 5733 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=512 reply=512 weights_bytes=273120524 hints_bytes=1273118720 cycles=not-counted gas=not-counted client_s=0.907 setup_s=15.969 prove_s=5627.036 sp1_verify_s=0.126 peak_rss_bytes=3437301760 gpu_server_peak_rss_bytes=46979203072 proof_bytes=1276765 public_values_bytes=4196 vkey=0x006ff692da2f58b3aa0599fff3a8b2e7a315734b055e694649bb6ab498cf61e3 requests=1
RUN proof=512x512 label=full-gemma3 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=30.72 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
SAMPLES proof=512x512 prover=cuda samples=1115 gpu_mem_mib=27383 gpu_util_percent=100 gpu_server_rss_kib=45348544 prove_rss_kib=3354692
SERVER-ENV proof=512x512 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
VERIFIED
DONE run full-gemma3
== 2026-11-28T10:26:28Z serving both models with vLLM
SUMMARY single n=16 runs=5 mean_wall_s=0.0200 min_wall_s=0.0191 max_wall_s=0.0229
RESULT full-load n=64 max_num_seqs=1024 run=1 requests=16384 reply_tokens=1048576 wall_s=28.305 reply_tokens_per_s=37046.1 gpu_s_per_reply=1.7276e-03
RESULT full-load n=64 max_num_seqs=1024 run=2 requests=16384 reply_tokens=1048576 wall_s=28.359 reply_tokens_per_s=36975.0 gpu_s_per_reply=1.7309e-03
RESULT full-load n=64 max_num_seqs=1024 run=3 requests=16384 reply_tokens=1048576 wall_s=27.824 reply_tokens_per_s=37686.1 gpu_s_per_reply=1.6982e-03
SUMMARY full-load n=64 max_num_seqs=1024 runs=3 requests=16384 mean_wall_s=28.163 min_wall_s=27.824 max_wall_s=28.359 mean_gpu_s_per_reply=1.7189e-03
SUMMARY single n=64 runs=5 mean_wall_s=0.0730 min_wall_s=0.0721 max_wall_s=0.0753
RESULT full-load n=512 max_num_seqs=1024 run=1 requests=8192 reply_tokens=4194304 wall_s=261.587 reply_tokens_per_s=16034.1 gpu_s_per_reply=3.1932e-02
RESULT full-load n=512 max_num_seqs=1024 run=2 requests=8192 reply_tokens=4194304 wall_s=263.156 reply_tokens_per_s=15938.5 gpu_s_per_reply=3.2123e-02
RESULT full-load n=512 max_num_seqs=1024 run=3 requests=8192 reply_tokens=4194304 wall_s=263.267 reply_tokens_per_s=15931.7 gpu_s_per_reply=3.2137e-02
SUMMARY full-load n=512 max_num_seqs=1024 runs=3 requests=8192 mean_wall_s=262.670 min_wall_s=261.587 max_wall_s=263.267 mean_gpu_s_per_reply=3.2064e-02
SUMMARY single n=512 runs=5 mean_wall_s=0.6056 min_wall_s=0.6040 max_wall_s=0.6080
ALL DONE 2026-11-28T10:54:07Z
DONE serve-gpt2
SUMMARY single n=512 runs=5 mean_wall_s=1.1277 min_wall_s=1.1263 max_wall_s=1.1291
RESULT full-load n=16 max_num_seqs=1024 run=1 requests=65536 reply_tokens=1048576 wall_s=49.197 reply_tokens_per_s=21313.6 gpu_s_per_reply=7.5069e-04
RESULT full-load n=16 max_num_seqs=1024 run=2 requests=65536 reply_tokens=1048576 wall_s=50.887 reply_tokens_per_s=20606.2 gpu_s_per_reply=7.7647e-04
RESULT full-load n=16 max_num_seqs=1024 run=3 requests=65536 reply_tokens=1048576 wall_s=50.405 reply_tokens_per_s=20803.0 gpu_s_per_reply=7.6912e-04
SUMMARY full-load n=16 max_num_seqs=1024 runs=3 requests=65536 mean_wall_s=50.163 min_wall_s=49.197 max_wall_s=50.887 mean_gpu_s_per_reply=7.6543e-04
SUMMARY single n=16 runs=5 mean_wall_s=0.0328 min_wall_s=0.0316 max_wall_s=0.0362
RESULT full-load n=512 max_num_seqs=1024 run=1 requests=8192 reply_tokens=4194304 wall_s=385.680 reply_tokens_per_s=10875.1 gpu_s_per_reply=4.7080e-02
RESULT full-load n=512 max_num_seqs=1024 run=2 requests=8192 reply_tokens=4194304 wall_s=388.328 reply_tokens_per_s=10800.9 gpu_s_per_reply=4.7403e-02
RESULT full-load n=512 max_num_seqs=1024 run=3 requests=8192 reply_tokens=4194304 wall_s=387.528 reply_tokens_per_s=10823.2 gpu_s_per_reply=4.7306e-02
SUMMARY full-load n=512 max_num_seqs=1024 runs=3 requests=8192 mean_wall_s=387.179 min_wall_s=385.680 max_wall_s=388.328 mean_gpu_s_per_reply=4.7263e-02
SUMMARY single n=512 runs=5 mean_wall_s=1.1363 min_wall_s=1.1326 max_wall_s=1.1470
ALL DONE 2026-11-28T11:25:56Z
DONE serve-gemma3
== 2026-11-28T11:25:57Z what was done
2026-11-28T04:42:20Z 221 setup-new
2026-11-28T04:46:29Z 470 setup-old
2026-11-28T04:47:27Z 528 hints
2026-11-28T04:48:46Z 607 server-built
2026-11-28T04:49:07Z 628 run m12-smallest
2026-11-28T04:58:57Z 1218 run control-gpt2
2026-11-28T05:26:56Z 2897 run control-gemma3
2026-11-28T05:36:18Z 3459 run new-gpt2
2026-11-28T05:56:10Z 4651 run new-gemma3
2026-11-28T06:05:27Z 5208 run patched-gpt2
2026-11-28T06:25:19Z 6400 run patched-gemma3
2026-11-28T06:34:40Z 6961 run patched-off-gpt2
2026-11-28T06:44:23Z 7544 run patched-8-gpt2
2026-11-28T06:44:23Z 7544 better patched
2026-11-28T06:59:35Z 8456 run batch8-gpt2
2026-11-28T07:33:12Z 10473 run batch8-gemma3
2026-11-28T07:56:43Z 11884 executor-gemma3-2x512x512
2026-11-28T08:50:53Z 15134 run full-gpt2
2026-11-28T10:26:27Z 20868 run full-gemma3
2026-11-28T10:54:08Z 22529 serve-gpt2
2026-11-28T11:25:57Z 24438 serve-gemma3
```


The machine's list of the proofs, `results/proofs.txt`: the label of the run, the model, the request, the GPU server, the proof file, its size and SHA-256.

```
m12-smallest gpt2 smallest released work/zkvm-inference/out/m12/gpt2/gpu-smallest-20261128T044846Z.proof 1272703 d5725c72fb373f91098e5ff0b4ce6b5c5147ef1e2a6018ac45bf2cc06404f927
control-gpt2 gpt2 16x16 released work/baseline/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T044910Z.proof 1272787 015f0ad56d73fa948f9791cf8396879beed7716803ab20b971380c36b470849b
control-gemma3 gemma3 16x16 released work/baseline/zkvm-inference/out/m12/gemma3/gpu-16x16-20261128T045900Z.proof 1272789 ad6a3346b2138286a3d304760501d8204d8de8c44de5291abd1578601654b47b
new-gpt2 gpt2 16x16 released work/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T052658Z.proof 1272795 f34f54ddad24ac25e5092bf2a2adba2d70caf02e8eefd694c2370916b188b5fc
new-gemma3 gemma3 16x16 released work/zkvm-inference/out/m12/gemma3/gpu-16x16-20261128T053621Z.proof 1272797 831424ae88cf77bf9ca8651c57b308648de0df61ffb9c44a1a6556d47c0721cc
patched-gpt2 gpt2 16x16 patched work/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T055611Z.proof 1272795 84408df2e8c66c46c384e14e308370db4dca83473167bfd789586e6e2b50f0fe
patched-gemma3 gemma3 16x16 patched work/zkvm-inference/out/m12/gemma3/gpu-16x16-20261128T060530Z.proof 1272797 c69044c8dde3664b8006ce52bc6c48540c3d67c709458a74e9f015aae97fd761
patched-off-gpt2 gpt2 16x16 patched work/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T062520Z.proof 1272795 bfb3e20c1811035917a9a863ce07a2a78fc8d8e89fba4529b914e6b9e251d91c
patched-8-gpt2 gpt2 16x16 patched work/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T063442Z.proof 1272795 e4002618903e67ce728d78597d9e12fc24a4fbe712c718d473e45791bd9e5e0c
batch8-gpt2 gpt2 8x16x16 patched work/zkvm-inference/out/m12/gpt2/gpu-8x16x16-20261128T064424Z.proof 1273971 de94a6dd6cdbae6ab8804ef92131b096784462ca109bf37099b28381e1e730c9
batch8-gemma3 gemma3 8x16x16 patched work/zkvm-inference/out/m12/gemma3/gpu-8x16x16-20261128T065936Z.proof 1273973 1cf79dc36c6dba153092b1502b4d11e136cfcb1b3ccc41215cef7e86b26eea12
full-gpt2 gpt2 512x512 patched work/zkvm-inference/out/m12/gpt2/gpu-512x512-20261128T075644Z.proof 1276763 3744e4d86eafa7e5bfe9325c4b2c4260ba943afb60352838819c1f4b9db3bac2
full-gemma3 gemma3 512x512 patched work/zkvm-inference/out/m12/gemma3/gpu-512x512-20261128T085054Z.proof 1276765 fae2bb09796ea87873b5720d1ca2867dcaa7e3db2405891d114d73a6264c5d50
```


What ended, in order, with the seconds since the script started (`results/DONE.txt`):

```
2026-11-28T04:42:20Z 221 setup-new
2026-11-28T04:46:29Z 470 setup-old
2026-11-28T04:47:27Z 528 hints
2026-11-28T04:48:46Z 607 server-built
2026-11-28T04:49:07Z 628 run m12-smallest
2026-11-28T04:58:57Z 1218 run control-gpt2
2026-11-28T05:26:56Z 2897 run control-gemma3
2026-11-28T05:36:18Z 3459 run new-gpt2
2026-11-28T05:56:10Z 4651 run new-gemma3
2026-11-28T06:05:27Z 5208 run patched-gpt2
2026-11-28T06:25:19Z 6400 run patched-gemma3
2026-11-28T06:34:40Z 6961 run patched-off-gpt2
2026-11-28T06:44:23Z 7544 run patched-8-gpt2
2026-11-28T06:44:23Z 7544 better patched
2026-11-28T06:59:35Z 8456 run batch8-gpt2
2026-11-28T07:33:12Z 10473 run batch8-gemma3
2026-11-28T07:56:43Z 11884 executor-gemma3-2x512x512
2026-11-28T08:50:53Z 15134 run full-gpt2
2026-11-28T10:26:27Z 20868 run full-gemma3
2026-11-28T10:54:08Z 22529 serve-gpt2
2026-11-28T11:25:57Z 24438 serve-gemma3
```


The script's last line, which it printed after it had packed the last archive, so that it is in the copy of the log that the laptop took afterwards and not in the archive:

```
M12 ALL DONE: 13 runs ended with a verified proof (2026-11-28T11:25:57Z, 24438 s)
```


### 10. Two requests of 512 + 512 tokens of the second model in SP1's executor, on the rented machine

The run that the laptop has not the memory for (part A, section 2, "NOT RUN HERE"). The same command as
`scripts/m12-runs.sh` makes, on the machine, with the program of M12 that the machine held to the recorded
file. The heading below is in the form of part A's, so that `model/m12_stage2.py` reads the run.

## Mode checked, gemma3-batch2-512x512: tests/requests/gemma3-512x512.txt tests/requests/gemma3-512x512-b.txt

```
commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df
semantics intgemma3-v1
config n_layer=18 n_head=4 n_kv_head=1 d_head=256 n_embd=640 n_ctx=1024 vocab=262144 d_mlp=2048 window=512
request prompt 512 reply 512 logits 775a6e1af9455a2e25c99ca6812ce77ed86c805431071a9353ebb55b541f3e97 values 134217728
request prompt 512 reply 512 logits 88b9823eb7c9ed98582fd4d270e995b55f203384e8d7ad01c33ad13692d980a8 values 134217728
hints values 636559360 bytes 2546237440 sha256 08fc66bd84f8af2a3190ba6a8cd4f7fdc7d14f0d3d68b6ba7726624a9729dbc1
every reply of the 2 requests is the greedy reply: yes
intgpt2 witness: 2048 positions, 30 threads, 30.21 s (weights file read before the clock started; writing out/m12/gemma3/requests/2x512x512.hints.bin included)
hints values 636559360 bytes 2546237440 sha256 08fc66bd84f8af2a3190ba6a8cd4f7fdc7d14f0d3d68b6ba7726624a9729dbc1
native check of the hints, as the guest makes it:
hints digest c07d1f09af166537a671aa69874fa048192f291aec6f355003ca9772eb30fa1a
seed 736adfcf6bc984ea7b2ce67806ff04bb14a3e508f1cbd2a1dad3564153159ec8
checked logits 775a6e1af9455a2e25c99ca6812ce77ed86c805431071a9353ebb55b541f3e97
checked logits 88b9823eb7c9ed98582fd4d270e995b55f203384e8d7ad01c33ad13692d980a8
CHECKED hints=636559360 challenges=478720 weight_pass=268042240 linear_rows=684326912 attention=302137344
guest: exit code 0, 8332 bytes of public values
guest standard error: hints digest c07d1f09af166537a671aa69874fa048192f291aec6f355003ca9772eb30fa1a
committed: request 0 of 2: mode 1 commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 512 tokens reply 512 tokens
committed: request 0 of 2: digest of the logits 3f0fde64b808ca4f77b41a73ed10786e9799db620eecab5652feb64f3cc97d1a
committed: request 1 of 2: mode 1 commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 512 tokens reply 512 tokens
committed: request 1 of 2: digest of the logits 6e835a01a0bc6749de891c07671d8c51f38ce9027a6bf51faf6096505e0ad96d
native: request 0 of 2: digest of the logits 3f0fde64b808ca4f77b41a73ed10786e9799db620eecab5652feb64f3cc97d1a
native: request 0 of 2: sha256 of the logits 775a6e1af9455a2e25c99ca6812ce77ed86c805431071a9353ebb55b541f3e97
native: request 0 of 2: attention weights 37785600 zero 17593766
native: request 1 of 2: digest of the logits 6e835a01a0bc6749de891c07671d8c51f38ce9027a6bf51faf6096505e0ad96d
native: request 1 of 2: sha256 of the logits 88b9823eb7c9ed98582fd4d270e995b55f203384e8d7ad01c33ad13692d980a8
native: request 1 of 2: attention weights 37785600 zero 17310212
check: public values are the claim as given: 8268 bytes, then 2 digests of 32 bytes, one for each request
check: request 0 of 2: reply accepted by the guest is the native greedy reply: 512 tokens
check: request 0 of 2: digest of the logits equals native: 3f0fde64b808ca4f77b41a73ed10786e9799db620eecab5652feb64f3cc97d1a; the native logits have the sha256 775a6e1af9455a2e25c99ca6812ce77ed86c805431071a9353ebb55b541f3e97
check: request 1 of 2: reply accepted by the guest is the native greedy reply: 512 tokens
check: request 1 of 2: digest of the logits equals native: 6e835a01a0bc6749de891c07671d8c51f38ce9027a6bf51faf6096505e0ad96d; the native logits have the sha256 88b9823eb7c9ed98582fd4d270e995b55f203384e8d7ad01c33ad13692d980a8
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: c07d1f09af166537a671aa69874fa048192f291aec6f355003ca9772eb30fa1a
check: request 0 of 2: the logits of the native run with hinted products are those of the native run: sha256 775a6e1af9455a2e25c99ca6812ce77ed86c805431071a9353ebb55b541f3e97
check: request 1 of 2: the logits of the native run with hinted products are those of the native run: sha256 88b9823eb7c9ed98582fd4d270e995b55f203384e8d7ad01c33ad13692d980a8
REGION argmax cycles=3221225929 calls=2
REGION challenges-1-attn cycles=10761324 calls=18
REGION challenges-2-scores cycles=28705072 calls=72
REGION challenges-3-mix cycles=7194949 calls=72
REGION challenges-4-proj cycles=4487546 calls=18
REGION challenges-5-fc cycles=28686355 calls=18
REGION challenges-6-mlp-proj cycles=4487565 calls=18
REGION challenges-7-head cycles=101974364 calls=1
REGION commit cycles=29331 calls=1
REGION derive-seed cycles=82859 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=43879143767 calls=2
REGION hash-hints cycles=4243729303 calls=1
REGION hash-weights cycles=930317918 calls=1
REGION load-weights cycles=22823726 calls=1
REGION logits-digest cycles=1789570162 calls=2
REGION other-after-1-attn cycles=3200428597 calls=108
REGION other-after-2-scores cycles=1885477595 calls=432
REGION other-after-3-mix cycles=1077533697 calls=432
REGION other-after-4-proj cycles=2371357503 calls=108
REGION other-after-5-fc cycles=4304714214 calls=108
REGION other-after-6-mlp-proj cycles=2602474382 calls=108
REGION other-after-7-head cycles=3489678459 calls=2
REGION other-embedding cycles=77820805 calls=6
REGION product-1-attn cycles=1853197864 calls=108
REGION product-2-scores cycles=4090548988 calls=432
REGION product-3-mix cycles=2810700007 calls=432
REGION product-4-proj cycles=1354624650 calls=108
REGION product-5-fc cycles=4228277400 calls=108
REGION product-6-mlp-proj cycles=2242162416 calls=108
REGION product-7-head cycles=8290127900 calls=2
REGION take-1-attn cycles=84940056 calls=108
REGION take-2-scores cycles=113381424 calls=432
REGION take-3-mix cycles=56647296 calls=432
REGION take-4-proj cycles=35394840 calls=108
REGION take-5-fc cycles=226497816 calls=108
REGION take-6-mlp-proj cycles=35394840 calls=108
REGION take-7-head cycles=402653284 calls=2
REGION weight-pass-1-attn cycles=311090716 calls=18
REGION weight-pass-4-proj cycles=208075012 calls=18
REGION weight-pass-5-fc cycles=827994233 calls=18
REGION weight-pass-6-mlp-proj cycles=416135511 calls=18
REGION weight-pass-7-head cycles=2941795736 calls=1
OPCODE ADD 9926651759
OPCODE ADDI 9896434963
OPCODE LW 4022854387
OPCODE MUL 3752637508
OPCODE LD 3332210643
OPCODE SLTU 2599481159
OPCODE MULHSU 2509012992
OPCODE SW 1993017010
OPCODE SRA 1591765248
OPCODE BNE 1403033579
OPCODE BLT 1363245294
OPCODE SD 1293963630
OPCODE BEQ 1254976691
OPCODE AND 1125224378
OPCODE BLTU 1060068653
OPCODE SLL 944221416
OPCODE SRLW 943300064
OPCODE OR 911633404
OPCODE JAL 681116560
OPCODE BGE 676198651
OPCODE SRL 664169425
OPCODE ADDW 537658206
OPCODE SUB 432202353
OPCODE LUI 423107686
OPCODE LB 269352960
OPCODE XOR 256052890
OPCODE ECALL 159855165
OPCODE LWU 39891016
OPCODE SB 5283965
OPCODE BGEU 5174027
OPCODE LBU 5099739
OPCODE JALR 4687039
OPCODE AUIPC 2378438
OPCODE DIV 480256
OPCODE DIVU 336425
OPCODE MULHU 304909
OPCODE SUBW 148480
OPCODE SLLW 1101
OPCODE REMU 973
OPCODE SH 868
SYSCALL POSEIDON2 150832474
SYSCALL SHA_COMPRESS 4507130
SYSCALL SHA_EXTEND 4507130
RESULT execute mode=checked prompt=1024 reply=1024 weights_bytes=273120524 hints_bytes=2546237440 cycles=54087233910 gas=68027953745 wall_s=1142.052 checks_passed=8 requests=2
	Command being timed: "crates/sp1/target/release/intgpt2-sp1 execute --weights out/gemma3-int.bin --request out/m12/gemma3/requests/2x512x512.1.txt --request out/m12/gemma3/requests/2x512x512.2.txt --mode checked --hints out/m12/gemma3/requests/2x512x512.hints.bin"
	User time (seconds): 2498.93
	System time (seconds): 119.43
	Percent of CPU this job got: 189%
	Elapsed (wall clock) time (h:mm:ss or m:ss): 22:59.55
	Average shared text size (kbytes): 0
	Average unshared data size (kbytes): 0
	Average stack size (kbytes): 0
	Average total size (kbytes): 0
	Maximum resident set size (kbytes): 21227064
	Average resident set size (kbytes): 0
	Major (requiring I/O) page faults: 0
	Minor (reclaiming a frame) page faults: 95391205
	Voluntary context switches: 38099
	Involuntary context switches: 4099
	Swaps: 0
	File system inputs: 0
	File system outputs: 48
	Socket messages sent: 0
	Socket messages received: 0
	Signals delivered: 0
	Page size (bytes): 4096
	Exit status: 0
```


### 11. The shards of each proof

`model/m5_proof.py --chunks` on the output of each proving command of the machine (SP1's lines at level
debug): how many shards the proof was cut into.

```
== the shards of each proof's execution, from the lines `tracing chunk at clk range` of its output (ranges measured; counts, means and shares derived). A band is 2 million units of SP1's clock wide; bands with fewer than 1 % of the shards are left out
  gpu-16x16-20261128T045900Z: Gemma 3 270M, 16 + 16 tokens: 1,873 shards over 57,940,666,160 units of the clock, one after the other without a gap; the shortest 738,304, the longest 64,518,720
    6,886,962,470 cycles (the record of milestone M10): 8.413 units of the clock per cycle
      6 to 8   million:    30 shards,   0.4 % of the clock, mean length 7,713,033; 916,789 cycles a shard,  439.2 elements of trace per cycle if cut for its area
     18 to 20  million:   112 shards,   3.6 % of the clock, mean length 18,769,801; 2,231,022 cycles a shard,  180.5 elements of trace per cycle if cut for its area
     22 to 24  million:   325 shards,  13.2 % of the clock, mean length 23,498,395; 2,793,074 cycles a shard,  144.2 elements of trace per cycle if cut for its area
     24 to 26  million:   990 shards,  43.6 % of the clock, mean length 25,522,795; 3,033,699 cycles a shard,  132.7 elements of trace per cycle if cut for its area
     26 to 28  million:    22 shards,   1.0 % of the clock, mean length 27,450,639; 3,262,847 cycles a shard,  123.4 elements of trace per cycle if cut for its area
     44 to 46  million:    19 shards,   1.5 % of the clock, mean length 44,949,266; 5,342,774 cycles a shard,   75.4 elements of trace per cycle if cut for its area
     56 to 58  million:    24 shards,   2.4 % of the clock, mean length 57,116,641; 6,789,017 cycles a shard,   59.3 elements of trace per cycle if cut for its area
     58 to 60  million:    77 shards,   7.9 % of the clock, mean length 59,108,789; 7,025,808 cycles a shard,   57.3 elements of trace per cycle if cut for its area
     60 to 62  million:    22 shards,   2.3 % of the clock, mean length 60,755,210; 7,221,506 cycles a shard,   55.8 elements of trace per cycle if cut for its area
     62 to 64  million:   116 shards,  12.7 % of the clock, mean length 63,593,321; 7,558,850 cycles a shard,   53.3 elements of trace per cycle if cut for its area
     64 to 66  million:    69 shards,   7.7 % of the clock, mean length 64,438,056; 7,659,257 cycles a shard,   52.6 elements of trace per cycle if cut for its area
  gpu-16x16-20261128T053621Z: Gemma 3 270M, 16 + 16 tokens: 1,230 shards over 54,790,471,168 units of the clock, one after the other without a gap; the shortest 1,179,160, the longest 62,849,952
     18 to 20  million:   110 shards,   3.8 % of the clock, mean length 18,772,708
     22 to 24  million:   325 shards,  13.9 % of the clock, mean length 23,499,467
     26 to 28  million:    24 shards,   1.2 % of the clock, mean length 27,457,381
     30 to 32  million:    33 shards,   1.8 % of the clock, mean length 30,577,534
     40 to 42  million:    15 shards,   1.1 % of the clock, mean length 41,803,016
     44 to 46  million:    19 shards,   1.6 % of the clock, mean length 44,995,799
     52 to 54  million:    14 shards,   1.3 % of the clock, mean length 52,622,098
     56 to 58  million:    45 shards,   4.7 % of the clock, mean length 57,337,553
     58 to 60  million:    69 shards,   7.4 % of the clock, mean length 58,811,191
     60 to 62  million:    21 shards,   2.3 % of the clock, mean length 61,122,289
     62 to 64  million:   515 shards,  58.9 % of the clock, mean length 62,658,718
  gpu-16x16-20261128T060530Z: Gemma 3 270M, 16 + 16 tokens: 1,230 shards over 54,790,471,168 units of the clock, one after the other without a gap; the shortest 1,179,160, the longest 62,849,952
     18 to 20  million:   110 shards,   3.8 % of the clock, mean length 18,772,708
     22 to 24  million:   325 shards,  13.9 % of the clock, mean length 23,499,467
     26 to 28  million:    24 shards,   1.2 % of the clock, mean length 27,457,381
     30 to 32  million:    33 shards,   1.8 % of the clock, mean length 30,577,534
     40 to 42  million:    15 shards,   1.1 % of the clock, mean length 41,803,016
     44 to 46  million:    19 shards,   1.6 % of the clock, mean length 44,995,799
     52 to 54  million:    14 shards,   1.3 % of the clock, mean length 52,622,098
     56 to 58  million:    45 shards,   4.7 % of the clock, mean length 57,337,553
     58 to 60  million:    69 shards,   7.4 % of the clock, mean length 58,811,191
     60 to 62  million:    21 shards,   2.3 % of the clock, mean length 61,122,289
     62 to 64  million:   515 shards,  58.9 % of the clock, mean length 62,658,718
  gpu-512x512-20261128T085054Z: Gemma 3 270M, 512 + 512 tokens: 6,205 shards over 261,350,432,392 units of the clock, one after the other without a gap; the shortest 283,352, the longest 62,849,952
      8 to 10  million:   297 shards,   1.0 % of the clock, mean length 8,593,138
     14 to 16  million:   161 shards,   1.0 % of the clock, mean length 15,479,084
     18 to 20  million:   302 shards,   2.2 % of the clock, mean length 18,959,334
     22 to 24  million:   356 shards,   3.2 % of the clock, mean length 23,456,174
     26 to 28  million:   731 shards,   7.7 % of the clock, mean length 27,475,626
     30 to 32  million:    65 shards,   0.8 % of the clock, mean length 30,723,294
     34 to 36  million:    85 shards,   1.1 % of the clock, mean length 35,071,109
     36 to 38  million:    79 shards,   1.1 % of the clock, mean length 36,778,403
     40 to 42  million:   375 shards,   6.0 % of the clock, mean length 41,777,559
     42 to 44  million:   108 shards,   1.8 % of the clock, mean length 42,607,343
     44 to 46  million:   118 shards,   2.0 % of the clock, mean length 45,080,887
     46 to 48  million:    85 shards,   1.5 % of the clock, mean length 46,815,453
     48 to 50  million:   103 shards,   1.9 % of the clock, mean length 49,036,314
     50 to 52  million:   115 shards,   2.2 % of the clock, mean length 50,845,352
     52 to 54  million:   596 shards,  12.0 % of the clock, mean length 52,523,098
     54 to 56  million:   515 shards,  10.9 % of the clock, mean length 55,485,718
     56 to 58  million:   360 shards,   7.9 % of the clock, mean length 57,250,832
     58 to 60  million:   826 shards,  18.6 % of the clock, mean length 58,752,194
     60 to 62  million:   100 shards,   2.3 % of the clock, mean length 60,226,149
     62 to 64  million:   517 shards,  12.4 % of the clock, mean length 62,658,790
  gpu-8x16x16-20261128T065936Z: Gemma 3 270M, 128 + 128 tokens: 2,143 shards over 96,545,111,880 units of the clock, one after the other without a gap; the shortest 526,888, the longest 62,849,952
      8 to 10  million:    44 shards,   0.4 % of the clock, mean length 8,711,609
     18 to 20  million:   143 shards,   2.8 % of the clock, mean length 18,848,341
     22 to 24  million:   328 shards,   8.0 % of the clock, mean length 23,496,190
     26 to 28  million:   168 shards,   4.8 % of the clock, mean length 27,491,173
     30 to 32  million:    35 shards,   1.1 % of the clock, mean length 30,551,289
     40 to 42  million:    88 shards,   3.8 % of the clock, mean length 41,797,586
     44 to 46  million:    36 shards,   1.7 % of the clock, mean length 45,012,878
     56 to 58  million:   178 shards,  10.6 % of the clock, mean length 57,397,654
     58 to 60  million:   402 shards,  24.5 % of the clock, mean length 58,757,558
     60 to 62  million:    71 shards,   4.4 % of the clock, mean length 60,483,063
     62 to 64  million:   517 shards,  33.6 % of the clock, mean length 62,659,360
  gpu-16x16-20261128T044910Z: GPT-2 124M, 16 + 16 tokens: 594 shards over 26,772,578,024 units of the clock, one after the other without a gap; the shortest 2,526,024, the longest 64,533,160
    3,188,878,237 cycles (the record of milestone M7, step 3e): 8.396 units of the clock per cycle
     18 to 20  million:    52 shards,   3.6 % of the clock, mean length 18,771,813; 2,235,908 cycles a shard,  180.1 elements of trace per cycle if cut for its area
     22 to 24  million:   154 shards,  13.5 % of the clock, mean length 23,506,677; 2,799,877 cycles a shard,  143.8 elements of trace per cycle if cut for its area
     44 to 46  million:     6 shards,   1.0 % of the clock, mean length 45,081,084; 5,369,602 cycles a shard,   75.0 elements of trace per cycle if cut for its area
     50 to 52  million:    58 shards,  11.2 % of the clock, mean length 51,777,287; 6,167,186 cycles a shard,   65.3 elements of trace per cycle if cut for its area
     52 to 54  million:    22 shards,   4.4 % of the clock, mean length 53,203,837; 6,337,102 cycles a shard,   63.5 elements of trace per cycle if cut for its area
     54 to 56  million:    27 shards,   5.6 % of the clock, mean length 55,475,112; 6,607,633 cycles a shard,   60.9 elements of trace per cycle if cut for its area
     56 to 58  million:    33 shards,   7.0 % of the clock, mean length 56,624,305; 6,744,513 cycles a shard,   59.7 elements of trace per cycle if cut for its area
     58 to 60  million:    24 shards,   5.3 % of the clock, mean length 58,784,576; 7,001,823 cycles a shard,   57.5 elements of trace per cycle if cut for its area
     60 to 62  million:    24 shards,   5.5 % of the clock, mean length 60,951,505; 7,259,926 cycles a shard,   55.5 elements of trace per cycle if cut for its area
     62 to 64  million:    59 shards,  14.1 % of the clock, mean length 63,835,010; 7,603,380 cycles a shard,   53.0 elements of trace per cycle if cut for its area
     64 to 66  million:   106 shards,  25.5 % of the clock, mean length 64,343,102; 7,663,898 cycles a shard,   52.5 elements of trace per cycle if cut for its area
  gpu-16x16-20261128T052658Z: GPT-2 124M, 16 + 16 tokens: 559 shards over 25,330,504,000 units of the clock, one after the other without a gap; the shortest 658,528, the longest 62,885,264
     18 to 20  million:    52 shards,   3.9 % of the clock, mean length 18,783,203
     22 to 24  million:   152 shards,  14.1 % of the clock, mean length 23,504,688
     28 to 30  million:     7 shards,   0.8 % of the clock, mean length 29,538,566
     54 to 56  million:    17 shards,   3.7 % of the clock, mean length 54,745,290
     56 to 58  million:    21 shards,   4.7 % of the clock, mean length 57,080,430
     58 to 60  million:    34 shards,   7.9 % of the clock, mean length 59,019,821
     60 to 62  million:    19 shards,   4.6 % of the clock, mean length 60,873,971
     62 to 64  million:   223 shards,  55.2 % of the clock, mean length 62,747,575
  gpu-16x16-20261128T055611Z: GPT-2 124M, 16 + 16 tokens: 559 shards over 25,330,504,000 units of the clock, one after the other without a gap; the shortest 658,528, the longest 62,885,264
     18 to 20  million:    52 shards,   3.9 % of the clock, mean length 18,783,203
     22 to 24  million:   152 shards,  14.1 % of the clock, mean length 23,504,688
     28 to 30  million:     7 shards,   0.8 % of the clock, mean length 29,538,566
     54 to 56  million:    17 shards,   3.7 % of the clock, mean length 54,745,290
     56 to 58  million:    21 shards,   4.7 % of the clock, mean length 57,080,430
     58 to 60  million:    34 shards,   7.9 % of the clock, mean length 59,019,821
     60 to 62  million:    19 shards,   4.6 % of the clock, mean length 60,873,971
     62 to 64  million:   223 shards,  55.2 % of the clock, mean length 62,747,575
  gpu-16x16-20261128T062520Z: GPT-2 124M, 16 + 16 tokens: 559 shards over 25,330,504,000 units of the clock, one after the other without a gap; the shortest 658,528, the longest 62,885,264
     18 to 20  million:    52 shards,   3.9 % of the clock, mean length 18,783,203
     22 to 24  million:   152 shards,  14.1 % of the clock, mean length 23,504,688
     28 to 30  million:     7 shards,   0.8 % of the clock, mean length 29,538,566
     54 to 56  million:    17 shards,   3.7 % of the clock, mean length 54,745,290
     56 to 58  million:    21 shards,   4.7 % of the clock, mean length 57,080,430
     58 to 60  million:    34 shards,   7.9 % of the clock, mean length 59,019,821
     60 to 62  million:    19 shards,   4.6 % of the clock, mean length 60,873,971
     62 to 64  million:   223 shards,  55.2 % of the clock, mean length 62,747,575
  gpu-16x16-20261128T063442Z: GPT-2 124M, 16 + 16 tokens: 559 shards over 25,330,504,000 units of the clock, one after the other without a gap; the shortest 658,528, the longest 62,885,264
     18 to 20  million:    52 shards,   3.9 % of the clock, mean length 18,783,203
     22 to 24  million:   152 shards,  14.1 % of the clock, mean length 23,504,688
     28 to 30  million:     7 shards,   0.8 % of the clock, mean length 29,538,566
     54 to 56  million:    17 shards,   3.7 % of the clock, mean length 54,745,290
     56 to 58  million:    21 shards,   4.7 % of the clock, mean length 57,080,430
     58 to 60  million:    34 shards,   7.9 % of the clock, mean length 59,019,821
     60 to 62  million:    19 shards,   4.6 % of the clock, mean length 60,873,971
     62 to 64  million:   223 shards,  55.2 % of the clock, mean length 62,747,575
  gpu-512x512-20261128T075644Z: GPT-2 124M, 512 + 512 tokens: 3,507 shards over 159,729,729,480 units of the clock, one after the other without a gap; the shortest 491,296, the longest 62,885,256
      8 to 10  million:   101 shards,   0.6 % of the clock, mean length 8,719,715
     14 to 16  million:    55 shards,   0.5 % of the clock, mean length 15,461,722
     18 to 20  million:   156 shards,   1.9 % of the clock, mean length 18,972,513
     22 to 24  million:   177 shards,   2.6 % of the clock, mean length 23,415,336
     26 to 28  million:    52 shards,   0.9 % of the clock, mean length 27,063,232
     28 to 30  million:    39 shards,   0.7 % of the clock, mean length 29,005,058
     30 to 32  million:    50 shards,   1.0 % of the clock, mean length 30,984,852
     32 to 34  million:    49 shards,   1.0 % of the clock, mean length 32,887,841
     34 to 36  million:    39 shards,   0.9 % of the clock, mean length 35,111,134
     36 to 38  million:    49 shards,   1.1 % of the clock, mean length 36,909,254
     38 to 40  million:    48 shards,   1.2 % of the clock, mean length 39,023,281
     40 to 42  million:    68 shards,   1.8 % of the clock, mean length 41,150,339
     42 to 44  million:    90 shards,   2.4 % of the clock, mean length 42,906,314
     44 to 46  million:   112 shards,   3.1 % of the clock, mean length 44,814,254
     46 to 48  million:   199 shards,   5.8 % of the clock, mean length 46,785,259
     48 to 50  million:   132 shards,   4.0 % of the clock, mean length 48,866,233
     50 to 52  million:   219 shards,   7.0 % of the clock, mean length 51,180,621
     52 to 54  million:   679 shards,  22.5 % of the clock, mean length 52,877,800
     54 to 56  million:    98 shards,   3.4 % of the clock, mean length 54,644,549
     56 to 58  million:   114 shards,   4.1 % of the clock, mean length 57,307,059
     58 to 60  million:   355 shards,  13.1 % of the clock, mean length 58,824,339
     60 to 62  million:   279 shards,  10.7 % of the clock, mean length 60,986,004
     62 to 64  million:   226 shards,   8.9 % of the clock, mean length 62,753,803
  gpu-8x16x16-20261128T064424Z: GPT-2 124M, 128 + 128 tokens: 939 shards over 45,095,407,240 units of the clock, one after the other without a gap; the shortest 778,488, the longest 62,885,256
     18 to 20  million:    61 shards,   2.5 % of the clock, mean length 18,815,469
     22 to 24  million:   154 shards,   8.0 % of the clock, mean length 23,504,955
     42 to 44  million:    12 shards,   1.1 % of the clock, mean length 42,899,311
     44 to 46  million:    13 shards,   1.3 % of the clock, mean length 45,244,860
     46 to 48  million:    14 shards,   1.4 % of the clock, mean length 46,370,855
     48 to 50  million:    14 shards,   1.5 % of the clock, mean length 48,655,491
     54 to 56  million:    60 shards,   7.3 % of the clock, mean length 55,159,056
     56 to 58  million:    79 shards,  10.0 % of the clock, mean length 57,057,665
     58 to 60  million:   220 shards,  28.8 % of the clock, mean length 58,950,624
     60 to 62  million:    16 shards,   2.2 % of the clock, mean length 60,818,012
     62 to 64  million:   225 shards,  31.3 % of the clock, mean length 62,747,761
  gpu-16x16-20261128T045900Z against gpu-16x16-20261128T044910Z: 1,873 shards against 594, 3.153 times, for 2.160 times the cycles and 2.169 times the PGU
  gpu-16x16-20261128T045900Z: the commonest band, 24 to 26 million, holds 132.7 elements per cycle, the band of its longest shards 52.6: 80.2 more per cycle
    one step of the pass over a weight matrix is 19.01 cycles (5,096,535,862 cycles of the regions `weight-pass-*` over 268,042,240 weights, the record of milestone M10): 1,524 more elements a step
    SP1 charges 502 elements for a word of memory first touched in a shard (one row of MemoryLocal at 20, two of Global at 241; asserted from its source, sp1-findings.md, H16): that is 3.04 such words a step
```


### 12. The permit of the GPU server while each proof was made

`model/m5_proof.py --permits` on the same files: the time between SP1's lines `Proving with mode` and
`Destroying key`, and how much of it a shard held the server's one GPU permit.

```
== the GPU permit of SP1's server while each proof was made, from its lines at level debug (research/evidence/sp1-findings.md, section H15; times measured, sums and shares derived)
  The server has one permit; a proof holds it from before its shard's traces are on the card until the shard is proved. `Proving shard` is printed once the traces are on the card.
  gpu-16x16-20261128T045900Z: 1,649.736 s from `Proving with mode` to `Destroying key`; 4,508 permits released in it, held 1,636.3 s in all (99.2 %), free 13.4 s
    no two permits overlapped; the shortest time from a release to the next taking 0.042 ms
    a core shard, with the fixed key: 1,931 permits, held 944.7 s; before its `Proving shard` 45.8 s of it (4.9 %, over the 1,931 with such a line)
    a normalize proof: 1,931 permits, held 579.2 s; before its `Proving shard` 254.7 s of it (44.0 %, over the 1,931 with such a line)
    a compress proof: 644 permits, held 112.4 s; before its `Proving shard` 13.4 s of it (12.0 %, over the 644 with such a line)
    the set-up of a key: 2 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 313.9 s in all, median 0.033 s, largest 0.422 s
    the permit free: 0.9 s before the first permit; 0.7 s of the 2.8 s after the last core shard's permit, when only recursion proofs were left; 11.8 s between
    the 1,873 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 6,823.5 s in all, median 3.541 s; core permit held 918.2 s in all, median 0.486 s; between the two permits 3,945.6 s in all, median 2.118 s; normalize permit held 562.9 s in all, median 0.287 s; 7.43 tasks in flight on average
    samples inside that time: 321, with the GPU at 0 % in 5; at those moments the permit was held, before its `Proving shard` in 0; held, after its `Proving shard` in 3; free in 2
  gpu-16x16-20261128T053621Z: 1,162.962 s from `Proving with mode` to `Destroying key`; 3,007 permits released in it, held 1,151.7 s in all (99.0 %), free 11.2 s
    no two permits overlapped; the shortest time from a release to the next taking 0.046 ms
    a core shard, with the fixed key: 1,288 permits, held 657.6 s; before its `Proving shard` 16.1 s of it (2.4 %, over the 1,288 with such a line)
    a normalize proof: 1,288 permits, held 412.2 s; before its `Proving shard` 176.7 s of it (42.9 %, over the 1,288 with such a line)
    a compress proof: 429 permits, held 81.8 s; before its `Proving shard` 9.8 s of it (11.9 %, over the 429 with such a line)
    the set-up of a key: 2 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 202.5 s in all, median 0.026 s, largest 0.809 s
    the permit free: 1.0 s before the first permit; 0.5 s of the 2.6 s after the last core shard's permit, when only recursion proofs were left; 9.8 s between
    the 1,230 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 4,959.1 s in all, median 4.100 s; core permit held 630.9 s in all, median 0.502 s; between the two permits 2,365.2 s in all, median 1.939 s; normalize permit held 395.7 s in all, median 0.311 s; 7.18 tasks in flight on average
    samples inside that time: 226, with the GPU at 0 % in 4; at those moments the permit was held, before its `Proving shard` in 0; held, after its `Proving shard` in 2; free in 2
  gpu-16x16-20261128T060530Z: 1,160.109 s from `Proving with mode` to `Destroying key`; 3,007 permits released in it, held 1,147.5 s in all (98.9 %), free 12.6 s
    no two permits overlapped; the shortest time from a release to the next taking 0.049 ms
    a core shard, with the fixed key: 1,288 permits, held 658.7 s; before its `Proving shard` 14.5 s of it (2.2 %, over the 1,288 with such a line)
    a normalize proof: 1,288 permits, held 408.8 s; before its `Proving shard` 174.7 s of it (42.8 %, over the 1,288 with such a line)
    a compress proof: 429 permits, held 80.0 s; before its `Proving shard` 10.0 s of it (12.4 %, over the 429 with such a line)
    the set-up of a key: 2 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 199.2 s in all, median 0.026 s, largest 0.283 s
    the permit free: 1.0 s before the first permit; 0.4 s of the 2.0 s after the last core shard's permit, when only recursion proofs were left; 11.2 s between
    the 1,230 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 5,053.9 s in all, median 4.200 s; core permit held 632.2 s in all, median 0.503 s; between the two permits 2,296.8 s in all, median 1.887 s; normalize permit held 392.8 s in all, median 0.309 s; 7.22 tasks in flight on average
    samples inside that time: 226, with the GPU at 0 % in 6; at those moments the permit was held, before its `Proving shard` in 0; held, after its `Proving shard` in 4; free in 2
  gpu-512x512-20261128T085054Z: no line `Destroying key` in this output; the end is taken as the release of the last permit
  gpu-512x512-20261128T085054Z: 5,614.510 s from `Proving with mode` to `Destroying key`; 15,337 permits released in it, held 5,571.1 s in all (99.2 %), free 43.4 s
    no two permits overlapped; the shortest time from a release to the next taking 0.039 ms
    a core shard, with the fixed key: 6,572 permits, held 3,225.5 s; before its `Proving shard` 146.3 s of it (4.5 %, over the 6,572 with such a line)
    a normalize proof: 6,572 permits, held 1,957.1 s; before its `Proving shard` 851.4 s of it (43.5 %, over the 6,572 with such a line)
    a compress proof: 2,191 permits, held 388.5 s; before its `Proving shard` 45.8 s of it (11.8 %, over the 2,191 with such a line)
    the set-up of a key: 2 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 1,043.5 s in all, median 0.036 s, largest 0.240 s
    the permit free: 4.0 s before the first permit; 0.5 s of the 1.8 s after the last core shard's permit, when only recursion proofs were left; 39.0 s between
    the 6,205 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 23,884.5 s in all, median 3.818 s; core permit held 3,056.4 s in all, median 0.489 s; between the two permits 11,965.5 s in all, median 1.934 s; normalize permit held 1,854.4 s in all, median 0.284 s; 7.26 tasks in flight on average
    samples inside that time: 1092, with the GPU at 0 % in 11; at those moments the permit was held, before its `Proving shard` in 1; held, after its `Proving shard` in 4; free in 6
  gpu-8x16x16-20261128T065936Z: 1,971.060 s from `Proving with mode` to `Destroying key`; 5,243 permits released in it, held 1,955.3 s in all (99.2 %), free 15.8 s
    no two permits overlapped; the shortest time from a release to the next taking 0.041 ms
    a core shard, with the fixed key: 2,246 permits, held 1,128.2 s; before its `Proving shard` 34.9 s of it (3.1 %, over the 2,246 with such a line)
    a normalize proof: 2,246 permits, held 690.2 s; before its `Proving shard` 299.8 s of it (43.4 %, over the 2,246 with such a line)
    a compress proof: 749 permits, held 136.9 s; before its `Proving shard` 16.0 s of it (11.7 %, over the 749 with such a line)
    the set-up of a key: 2 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 350.7 s in all, median 0.030 s, largest 0.239 s
    the permit free: 1.3 s before the first permit; 0.7 s of the 1.6 s after the last core shard's permit, when only recursion proofs were left; 13.8 s between
    the 2,143 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 8,610.7 s in all, median 4.030 s; core permit held 1,081.0 s in all, median 0.497 s; between the two permits 3,986.0 s in all, median 1.871 s; normalize permit held 661.1 s in all, median 0.293 s; 7.27 tasks in flight on average
    samples inside that time: 384, with the GPU at 0 % in 7; at those moments the permit was held, before its `Proving shard` in 0; held, after its `Proving shard` in 4; free in 3
  gpu-16x16-20261128T044910Z: 566.315 s from `Proving with mode` to `Destroying key`; 1,451 permits released in it, held 556.4 s in all (98.2 %), free 9.9 s
    no two permits overlapped; the shortest time from a release to the next taking 0.051 ms
    a core shard, with the fixed key: 621 permits, held 319.8 s; before its `Proving shard` 9.5 s of it (3.0 %, over the 621 with such a line)
    a normalize proof: 621 permits, held 198.5 s; before its `Proving shard` 85.2 s of it (42.9 %, over the 621 with such a line)
    a compress proof: 207 permits, held 38.0 s; before its `Proving shard` 4.7 s of it (12.4 %, over the 207 with such a line)
    the set-up of a key: 2 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 99.5 s in all, median 0.024 s, largest 0.367 s
    the permit free: 0.5 s before the first permit; 0.5 s of the 5.3 s after the last core shard's permit, when only recursion proofs were left; 8.9 s between
    the 594 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 2,458.7 s in all, median 4.257 s; core permit held 307.1 s in all, median 0.503 s; between the two permits 1,085.4 s in all, median 1.883 s; normalize permit held 190.8 s in all, median 0.311 s; 7.14 tasks in flight on average
    samples inside that time: 110, with the GPU at 0 % in 2; at those moments the permit was held, before its `Proving shard` in 0; held, after its `Proving shard` in 0; free in 2
  gpu-16x16-20261128T052658Z: 539.682 s from `Proving with mode` to `Destroying key`; 1,369 permits released in it, held 532.0 s in all (98.6 %), free 7.7 s
    no two permits overlapped; the shortest time from a release to the next taking 0.067 ms
    a core shard, with the fixed key: 586 permits, held 306.0 s; before its `Proving shard` 8.5 s of it (2.8 %, over the 586 with such a line)
    a normalize proof: 586 permits, held 188.9 s; before its `Proving shard` 82.4 s of it (43.6 %, over the 586 with such a line)
    a compress proof: 195 permits, held 37.1 s; before its `Proving shard` 4.8 s of it (13.0 %, over the 195 with such a line)
    the set-up of a key: 2 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 95.7 s in all, median 0.027 s, largest 0.640 s
    the permit free: 0.5 s before the first permit; 0.4 s of the 4.5 s after the last core shard's permit, when only recursion proofs were left; 6.8 s between
    the 559 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 2,323.8 s in all, median 4.226 s; core permit held 293.3 s in all, median 0.509 s; between the two permits 1,038.3 s in all, median 1.891 s; normalize permit held 181.5 s in all, median 0.314 s; 7.11 tasks in flight on average
    samples inside that time: 105, with the GPU at 0 % in 3; at those moments the permit was held, before its `Proving shard` in 0; held, after its `Proving shard` in 1; free in 2
  gpu-16x16-20261128T055611Z: 535.960 s from `Proving with mode` to `Destroying key`; 1,369 permits released in it, held 526.2 s in all (98.2 %), free 9.7 s
    no two permits overlapped; the shortest time from a release to the next taking 0.036 ms
    a core shard, with the fixed key: 586 permits, held 300.1 s; before its `Proving shard` 6.3 s of it (2.1 %, over the 586 with such a line)
    a normalize proof: 586 permits, held 189.1 s; before its `Proving shard` 80.8 s of it (42.7 %, over the 586 with such a line)
    a compress proof: 195 permits, held 37.0 s; before its `Proving shard` 4.6 s of it (12.5 %, over the 195 with such a line)
    the set-up of a key: 2 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 91.7 s in all, median 0.023 s, largest 0.268 s
    the permit free: 0.5 s before the first permit; 0.6 s of the 2.6 s after the last core shard's permit, when only recursion proofs were left; 8.7 s between
    the 559 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 2,359.2 s in all, median 4.285 s; core permit held 287.9 s in all, median 0.505 s; between the two permits 1,019.0 s in all, median 1.860 s; normalize permit held 181.8 s in all, median 0.311 s; 7.18 tasks in flight on average
    samples inside that time: 104, with the GPU at 0 % in 6; at those moments the permit was held, before its `Proving shard` in 0; held, after its `Proving shard` in 4; free in 2
  gpu-16x16-20261128T062520Z: 537.009 s from `Proving with mode` to `Destroying key`; 1,369 permits released in it, held 529.7 s in all (98.6 %), free 7.3 s
    no two permits overlapped; the shortest time from a release to the next taking 0.061 ms
    a core shard, with the fixed key: 586 permits, held 304.3 s; before its `Proving shard` 9.6 s of it (3.1 %, over the 586 with such a line)
    a normalize proof: 586 permits, held 187.9 s; before its `Proving shard` 79.9 s of it (42.5 %, over the 586 with such a line)
    a compress proof: 195 permits, held 37.5 s; before its `Proving shard` 4.5 s of it (12.0 %, over the 195 with such a line)
    the set-up of a key: 2 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 94.0 s in all, median 0.027 s, largest 0.686 s
    the permit free: 0.4 s before the first permit; 0.5 s of the 3.0 s after the last core shard's permit, when only recursion proofs were left; 6.4 s between
    the 559 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 2,315.0 s in all, median 4.143 s; core permit held 291.5 s in all, median 0.504 s; between the two permits 1,054.4 s in all, median 1.907 s; normalize permit held 180.1 s in all, median 0.310 s; 7.15 tasks in flight on average
    samples inside that time: 105, with the GPU at 0 % in 3; at those moments the permit was held, before its `Proving shard` in 0; held, after its `Proving shard` in 2; free in 1
  gpu-16x16-20261128T063442Z: 551.207 s from `Proving with mode` to `Destroying key`; 1,369 permits released in it, held 538.1 s in all (97.6 %), free 13.1 s
    no two permits overlapped; the shortest time from a release to the next taking 0.049 ms
    a core shard, with the fixed key: 586 permits, held 303.7 s; before its `Proving shard` 6.5 s of it (2.1 %, over the 586 with such a line)
    a normalize proof: 586 permits, held 195.6 s; before its `Proving shard` 85.3 s of it (43.6 %, over the 586 with such a line)
    a compress proof: 195 permits, held 38.8 s; before its `Proving shard` 4.9 s of it (12.5 %, over the 195 with such a line)
    the set-up of a key: 2 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 96.6 s in all, median 0.027 s, largest 0.257 s
    the permit free: 0.6 s before the first permit; 0.4 s of the 2.2 s after the last core shard's permit, when only recursion proofs were left; 12.0 s between
    the 559 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 2,420.0 s in all, median 4.363 s; core permit held 291.2 s in all, median 0.509 s; between the two permits 1,036.3 s in all, median 1.833 s; normalize permit held 187.9 s in all, median 0.329 s; 7.14 tasks in flight on average
    samples inside that time: 108, with the GPU at 0 % in 3; at those moments the permit was held, before its `Proving shard` in 0; held, after its `Proving shard` in 0; free in 3
  gpu-512x512-20261128T075644Z: 3,179.367 s from `Proving with mode` to `Destroying key`; 8,628 permits released in it, held 3,158.2 s in all (99.3 %), free 21.2 s
    no two permits overlapped; the shortest time from a release to the next taking 0.038 ms
    a core shard, with the fixed key: 3,697 permits, held 1,824.9 s; before its `Proving shard` 74.3 s of it (4.1 %, over the 3,697 with such a line)
    a normalize proof: 3,697 permits, held 1,114.3 s; before its `Proving shard` 486.9 s of it (43.7 %, over the 3,697 with such a line)
    a compress proof: 1,232 permits, held 219.1 s; before its `Proving shard` 25.4 s of it (11.6 %, over the 1,232 with such a line)
    the set-up of a key: 2 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 586.6 s in all, median 0.031 s, largest 0.248 s
    the permit free: 2.7 s before the first permit; 0.7 s of the 2.5 s after the last core shard's permit, when only recursion proofs were left; 17.8 s between
    the 3,507 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 13,839.5 s in all, median 3.989 s; core permit held 1,737.5 s in all, median 0.491 s; between the two permits 6,583.0 s in all, median 1.869 s; normalize permit held 1,061.0 s in all, median 0.287 s; 7.30 tasks in flight on average
    samples inside that time: 619, with the GPU at 0 % in 9; at those moments the permit was held, before its `Proving shard` in 1; held, after its `Proving shard` in 4; free in 4
  gpu-8x16x16-20261128T064424Z: 877.733 s from `Proving with mode` to `Destroying key`; 2,300 permits released in it, held 866.5 s in all (98.7 %), free 11.2 s
    no two permits overlapped; the shortest time from a release to the next taking 0.043 ms
    a core shard, with the fixed key: 985 permits, held 495.7 s; before its `Proving shard` 13.7 s of it (2.8 %, over the 985 with such a line)
    a normalize proof: 985 permits, held 310.4 s; before its `Proving shard` 134.5 s of it (43.3 %, over the 985 with such a line)
    a compress proof: 328 permits, held 60.4 s; before its `Proving shard` 7.4 s of it (12.2 %, over the 328 with such a line)
    the set-up of a key: 2 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 155.5 s in all, median 0.027 s, largest 0.255 s
    the permit free: 0.8 s before the first permit; 0.7 s of the 3.4 s after the last core shard's permit, when only recursion proofs were left; 9.7 s between
    the 939 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 3,871.3 s in all, median 4.169 s; core permit held 474.8 s in all, median 0.499 s; between the two permits 1,687.7 s in all, median 1.823 s; normalize permit held 297.7 s in all, median 0.304 s; 7.21 tasks in flight on average
    samples inside that time: 171, with the GPU at 0 % in 3; at those moments the permit was held, before its `Proving shard` in 0; held, after its `Proving shard` in 1; free in 2
```


### 13. Every proof of the machine verified on the laptop, and what the verifiers refuse

`scripts/m12-verify.sh` on the unpacked archive (`RESULTS`), with a clone at the baseline commit (`BASELINE`)
for the proofs of the control. No GPU, no weights, no hints, no prover.

```

## Machine, tools, commit; the builds of the two verifiers of this checkout
$ sysctl -n machdep.cpu.brand_string
Apple M4 Pro
$ uname -srm
Darwin 24.6.0 arm64
$ rustc --version
rustc 1.100.0 (0ef1bc386 2026-11-09)
$ git rev-parse HEAD
51c0f74cc641c7266e751d3ad2277380ec5b5752
$ git -C <repo>/out/m12/baseline-clone rev-parse HEAD
69d6616ee1dc97ba6e3f56a92dd45eb7362d6438
$ env -u PROTOC cargo build --release --locked --manifest-path crates/verifier/Cargo.toml 2>&1 | grep -E '^(warning|error|    Finished)'
    Finished `release` profile [optimized] target(s) in 0.12s
$ env -u PROTOC cargo build --release --locked --manifest-path crates/verifier-gemma3/Cargo.toml 2>&1 | grep -E '^(warning|error|    Finished)'
    Finished `release` profile [optimized] target(s) in 0.11s
$ grep -v '^#' crates/verifier/program.txt crates/verifier-gemma3/program.txt
crates/verifier/program.txt:sp1 6.10.0
crates/verifier/program.txt:circuit v6.1.0
crates/verifier/program.txt:elf_bytes 206464
crates/verifier/program.txt:elf_sha256 7a0edb4884947c4f130abf306d0d6824838587b7113274ca730d7afe5b2b08ae
crates/verifier/program.txt:vkey_hash 1b3de433 0c4a8974 1a2714ae 76958151 184407a5 6a046c0f 638255cf 36dada82
crates/verifier/program.txt:vkey_bytes32 0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82
crates/verifier-gemma3/program.txt:sp1 6.10.0
crates/verifier-gemma3/program.txt:circuit v6.1.0
crates/verifier-gemma3/program.txt:elf_bytes 223344
crates/verifier-gemma3/program.txt:elf_sha256 452ebb60747c0d6c26af8822b7df122c86e9073560834ae8d6f6898621e420db
crates/verifier-gemma3/program.txt:vkey_hash 37fb496d 0bd62cea 40b33ffe 3a8b2e7a 18ab9a58 1579a519 1376d569 18cf61e3
crates/verifier-gemma3/program.txt:vkey_bytes32 0x006ff692da2f58b3aa0599fff3a8b2e7a315734b055e694649bb6ab498cf61e3

## The proofs of the machine's list
m12-smallest gpt2 smallest released work/zkvm-inference/out/m12/gpt2/gpu-smallest-20261128T044846Z.proof 1272703 d5725c72fb373f91098e5ff0b4ce6b5c5147ef1e2a6018ac45bf2cc06404f927
control-gpt2 gpt2 16x16 released work/baseline/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T044910Z.proof 1272787 015f0ad56d73fa948f9791cf8396879beed7716803ab20b971380c36b470849b
control-gemma3 gemma3 16x16 released work/baseline/zkvm-inference/out/m12/gemma3/gpu-16x16-20261128T045900Z.proof 1272789 ad6a3346b2138286a3d304760501d8204d8de8c44de5291abd1578601654b47b
new-gpt2 gpt2 16x16 released work/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T052658Z.proof 1272795 f34f54ddad24ac25e5092bf2a2adba2d70caf02e8eefd694c2370916b188b5fc
new-gemma3 gemma3 16x16 released work/zkvm-inference/out/m12/gemma3/gpu-16x16-20261128T053621Z.proof 1272797 831424ae88cf77bf9ca8651c57b308648de0df61ffb9c44a1a6556d47c0721cc
patched-gpt2 gpt2 16x16 patched work/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T055611Z.proof 1272795 84408df2e8c66c46c384e14e308370db4dca83473167bfd789586e6e2b50f0fe
patched-gemma3 gemma3 16x16 patched work/zkvm-inference/out/m12/gemma3/gpu-16x16-20261128T060530Z.proof 1272797 c69044c8dde3664b8006ce52bc6c48540c3d67c709458a74e9f015aae97fd761
patched-off-gpt2 gpt2 16x16 patched work/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T062520Z.proof 1272795 bfb3e20c1811035917a9a863ce07a2a78fc8d8e89fba4529b914e6b9e251d91c
patched-8-gpt2 gpt2 16x16 patched work/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T063442Z.proof 1272795 e4002618903e67ce728d78597d9e12fc24a4fbe712c718d473e45791bd9e5e0c
batch8-gpt2 gpt2 8x16x16 patched work/zkvm-inference/out/m12/gpt2/gpu-8x16x16-20261128T064424Z.proof 1273971 de94a6dd6cdbae6ab8804ef92131b096784462ca109bf37099b28381e1e730c9
batch8-gemma3 gemma3 8x16x16 patched work/zkvm-inference/out/m12/gemma3/gpu-8x16x16-20261128T065936Z.proof 1273973 1cf79dc36c6dba153092b1502b4d11e136cfcb1b3ccc41215cef7e86b26eea12
full-gpt2 gpt2 512x512 patched work/zkvm-inference/out/m12/gpt2/gpu-512x512-20261128T075644Z.proof 1276763 3744e4d86eafa7e5bfe9325c4b2c4260ba943afb60352838819c1f4b9db3bac2
full-gemma3 gemma3 512x512 patched work/zkvm-inference/out/m12/gemma3/gpu-512x512-20261128T085054Z.proof 1276765 fae2bb09796ea87873b5720d1ca2867dcaa7e3db2405891d114d73a6264c5d50

## m12-smallest: gpt2, smallest, the released GPU server
the proof file has the size and the SHA-256 of its line: 1272703 bytes, d5725c72fb373f91098e5ff0b4ce6b5c5147ef1e2a6018ac45bf2cc06404f927
the smallest proof, of a synthetic model: verified on the machine, not here

## control-gpt2: gpt2, 16x16, the released GPU server
the proof file has the size and the SHA-256 of its line: 1272787 bytes, 015f0ad56d73fa948f9791cf8396879beed7716803ab20b971380c36b470849b
$ (cd BASELINE && scripts/m5-gpu-verify.sh RESULTS/work/baseline/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T044910Z.proof)
VERIFIED
VERIFIED
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
REFUSED claim-commitment: the proof is about another claim: another model commitment
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 464, expected 465
REFUSED claim-reply: the proof is about another claim: reply token 15 is 553, expected 554
REFUSED public-values: the public values in the file are not those the proof commits to
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
REFUSED file: not a proof file: io error: unexpected end of file
REFUSED file: not a proof file: io error: unexpected end of file
REFUSED request: the request file names another model commitment than --commitment
VERIFIER cases=11 faults=0
M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED
$ crates/verifier/target/release/intgpt2-verify --proof RESULTS/work/baseline/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T044910Z.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v1
REFUSED program: the proof is about another program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5

## control-gemma3: gemma3, 16x16, the released GPU server
the proof file has the size and the SHA-256 of its line: 1272789 bytes, ad6a3346b2138286a3d304760501d8204d8de8c44de5291abd1578601654b47b
$ (cd BASELINE && scripts/m5-gpu-verify.sh --model gemma3 RESULTS/work/baseline/zkvm-inference/out/m12/gemma3/gpu-16x16-20261128T045900Z.proof)
VERIFIED
VERIFIED
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
REFUSED claim-commitment: the proof is about another claim: another model commitment
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 2, expected 3
REFUSED claim-reply: the proof is about another claim: reply token 15 is 2130, expected 2131
REFUSED public-values: the public values in the file are not those the proof commits to
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
REFUSED file: not a proof file: io error: unexpected end of file
REFUSED file: not a proof file: io error: unexpected end of file
REFUSED request: the request file names another model commitment than --commitment
VERIFIER cases=11 faults=0
M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof RESULTS/work/baseline/zkvm-inference/out/m12/gemma3/gpu-16x16-20261128T045900Z.proof --request tests/requests/gemma3-16x16.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED program: the proof is about another program: verifying key hash 0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181

## new-gpt2: gpt2, 16x16, the released GPU server
the proof file has the size and the SHA-256 of its line: 1272795 bytes, f34f54ddad24ac25e5092bf2a2adba2d70caf02e8eefd694c2370916b188b5fc
$ scripts/m5-gpu-verify.sh RESULTS/work/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T052658Z.proof tests/requests/gpt2-16x16.txt
accepted: request 0 of 1: prompt 16 tokens, reply 16 tokens; reported, not required: the digest of its logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466 (a test aid)
VERIFIED
VERIFIED
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
REFUSED claim-commitment: the proof is about another claim: another model commitment
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 464, expected 465
REFUSED claim-reply: the proof is about another claim: reply token 15 is 553, expected 554
REFUSED public-values: the public values in the file are not those the proof commits to
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
REFUSED file: not a proof file: io error: unexpected end of file
REFUSED file: not a proof file: io error: unexpected end of file
REFUSED request: the request file names another model commitment than --commitment
VERIFIER cases=11 faults=0
M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED

## new-gemma3: gemma3, 16x16, the released GPU server
the proof file has the size and the SHA-256 of its line: 1272797 bytes, 831424ae88cf77bf9ca8651c57b308648de0df61ffb9c44a1a6556d47c0721cc
$ scripts/m5-gpu-verify.sh --model gemma3 RESULTS/work/zkvm-inference/out/m12/gemma3/gpu-16x16-20261128T053621Z.proof tests/requests/gemma3-16x16.txt
accepted: request 0 of 1: prompt 16 tokens, reply 16 tokens; reported, not required: the digest of its logits e6257d1cb4949b422521616a653315468c33da5a66796e129cf3bc641ed00d1c (a test aid)
VERIFIED
VERIFIED
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
REFUSED claim-commitment: the proof is about another claim: another model commitment
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 2, expected 3
REFUSED claim-reply: the proof is about another claim: reply token 15 is 2130, expected 2131
REFUSED public-values: the public values in the file are not those the proof commits to
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
REFUSED file: not a proof file: io error: unexpected end of file
REFUSED file: not a proof file: io error: unexpected end of file
REFUSED request: the request file names another model commitment than --commitment
VERIFIER cases=11 faults=0
M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED

## patched-gpt2: gpt2, 16x16, the patched GPU server
the proof file has the size and the SHA-256 of its line: 1272795 bytes, 84408df2e8c66c46c384e14e308370db4dca83473167bfd789586e6e2b50f0fe
$ scripts/m5-gpu-verify.sh RESULTS/work/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T055611Z.proof tests/requests/gpt2-16x16.txt
accepted: request 0 of 1: prompt 16 tokens, reply 16 tokens; reported, not required: the digest of its logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466 (a test aid)
VERIFIED
VERIFIED
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
REFUSED claim-commitment: the proof is about another claim: another model commitment
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 464, expected 465
REFUSED claim-reply: the proof is about another claim: reply token 15 is 553, expected 554
REFUSED public-values: the public values in the file are not those the proof commits to
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
REFUSED file: not a proof file: io error: unexpected end of file
REFUSED file: not a proof file: io error: unexpected end of file
REFUSED request: the request file names another model commitment than --commitment
VERIFIER cases=11 faults=0
M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED

## patched-gemma3: gemma3, 16x16, the patched GPU server
the proof file has the size and the SHA-256 of its line: 1272797 bytes, c69044c8dde3664b8006ce52bc6c48540c3d67c709458a74e9f015aae97fd761
$ scripts/m5-gpu-verify.sh --model gemma3 RESULTS/work/zkvm-inference/out/m12/gemma3/gpu-16x16-20261128T060530Z.proof tests/requests/gemma3-16x16.txt
accepted: request 0 of 1: prompt 16 tokens, reply 16 tokens; reported, not required: the digest of its logits e6257d1cb4949b422521616a653315468c33da5a66796e129cf3bc641ed00d1c (a test aid)
VERIFIED
VERIFIED
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
REFUSED claim-commitment: the proof is about another claim: another model commitment
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 2, expected 3
REFUSED claim-reply: the proof is about another claim: reply token 15 is 2130, expected 2131
REFUSED public-values: the public values in the file are not those the proof commits to
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
REFUSED file: not a proof file: io error: unexpected end of file
REFUSED file: not a proof file: io error: unexpected end of file
REFUSED request: the request file names another model commitment than --commitment
VERIFIER cases=11 faults=0
M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED

## patched-off-gpt2: gpt2, 16x16, the patched GPU server
the proof file has the size and the SHA-256 of its line: 1272795 bytes, bfb3e20c1811035917a9a863ce07a2a78fc8d8e89fba4529b914e6b9e251d91c
$ scripts/m5-gpu-verify.sh RESULTS/work/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T062520Z.proof tests/requests/gpt2-16x16.txt
accepted: request 0 of 1: prompt 16 tokens, reply 16 tokens; reported, not required: the digest of its logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466 (a test aid)
VERIFIED
VERIFIED
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
REFUSED claim-commitment: the proof is about another claim: another model commitment
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 464, expected 465
REFUSED claim-reply: the proof is about another claim: reply token 15 is 553, expected 554
REFUSED public-values: the public values in the file are not those the proof commits to
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
REFUSED file: not a proof file: io error: unexpected end of file
REFUSED file: not a proof file: io error: unexpected end of file
REFUSED request: the request file names another model commitment than --commitment
VERIFIER cases=11 faults=0
M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED

## patched-8-gpt2: gpt2, 16x16, the patched GPU server
the proof file has the size and the SHA-256 of its line: 1272795 bytes, e4002618903e67ce728d78597d9e12fc24a4fbe712c718d473e45791bd9e5e0c
$ scripts/m5-gpu-verify.sh RESULTS/work/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T063442Z.proof tests/requests/gpt2-16x16.txt
accepted: request 0 of 1: prompt 16 tokens, reply 16 tokens; reported, not required: the digest of its logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466 (a test aid)
VERIFIED
VERIFIED
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
REFUSED claim-commitment: the proof is about another claim: another model commitment
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 464, expected 465
REFUSED claim-reply: the proof is about another claim: reply token 15 is 553, expected 554
REFUSED public-values: the public values in the file are not those the proof commits to
REFUSED file: not a proof file: the bytes are not the encoding of what they say
a further copy, with one bit of the byte 1 after the middle changed, decodes, and SP1's verifier rejects it:
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
REFUSED file: not a proof file: io error: unexpected end of file
REFUSED file: not a proof file: io error: unexpected end of file
REFUSED request: the request file names another model commitment than --commitment
VERIFIER cases=11 faults=0
M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED

## batch8-gpt2: gpt2, 8x16x16, the patched GPU server
the proof file has the size and the SHA-256 of its line: 1273971 bytes, de94a6dd6cdbae6ab8804ef92131b096784462ca109bf37099b28381e1e730c9
$ crates/verifier/target/release/intgpt2-verify --proof RESULTS/work/zkvm-inference/out/m12/gpt2/gpu-8x16x16-20261128T064424Z.proof --request tests/requests/gpt2-16x16.txt --request tests/requests/gpt2-16x16-p02.txt --request tests/requests/gpt2-16x16-p03.txt --request tests/requests/gpt2-16x16-p04.txt --request tests/requests/gpt2-16x16-p05.txt --request tests/requests/gpt2-16x16-p06.txt --request tests/requests/gpt2-16x16-p07.txt --request tests/requests/gpt2-16x16-p08.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v1
expected program: verifying key hash 0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82, guest file of 206464 bytes with sha256 7a0edb4884947c4f130abf306d0d6824838587b7113274ca730d7afe5b2b08ae, SP1 6.10.0
expected claim: request 0 of 8: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
expected claim: request 1 of 8: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
expected claim: request 2 of 8: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
expected claim: request 3 of 8: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
expected claim: request 4 of 8: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
expected claim: request 5 of 8: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
expected claim: request 6 of 8: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
expected claim: request 7 of 8: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
proof file: 1273971 bytes, sha256 de94a6dd6cdbae6ab8804ef92131b096784462ca109bf37099b28381e1e730c9
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 1402 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, a batch of 8 requests in this order, 1146 bytes, followed by 8 digests of 32 bytes each
accepted: request 0 of 8: prompt 16 tokens, reply 16 tokens; reported, not required: the digest of its logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466 (a test aid)
accepted: request 1 of 8: prompt 16 tokens, reply 16 tokens; reported, not required: the digest of its logits 35154f54b4eb9b4327f94f0b04764d5b6f4bbe552ef8b33172b3007438406c23 (a test aid)
accepted: request 2 of 8: prompt 16 tokens, reply 16 tokens; reported, not required: the digest of its logits 132b2a725f773729fa6cd629c821c22e9be25226a670d8199e6cb020091f3a1a (a test aid)
accepted: request 3 of 8: prompt 16 tokens, reply 16 tokens; reported, not required: the digest of its logits 07834a53a8bea4698719bb49cb0fb30e2d7dc75d9c40656643c5686dbfdce943 (a test aid)
accepted: request 4 of 8: prompt 16 tokens, reply 16 tokens; reported, not required: the digest of its logits 5b40b017df07077ebeca132017eee140e9d07736db106e68f564fb3295e76737 (a test aid)
accepted: request 5 of 8: prompt 16 tokens, reply 16 tokens; reported, not required: the digest of its logits 122dca0e0858f32254ce7f169d4668597001b101a45498287dc40d1bae363e4b (a test aid)
accepted: request 6 of 8: prompt 16 tokens, reply 16 tokens; reported, not required: the digest of its logits e4c4e515846eb40ec98f5d25512d04517588562d452a1460ea98d7367e5f5447 (a test aid)
accepted: request 7 of 8: prompt 16 tokens, reply 16 tokens; reported, not required: the digest of its logits 1d77ca14d5061017dbc3ab36e54dd542ef3a914e0d679d57c579105484075164 (a test aid)
VERIFIED
$ crates/verifier/target/release/intgpt2-verify --proof RESULTS/work/zkvm-inference/out/m12/gpt2/gpu-8x16x16-20261128T064424Z.proof --request tests/requests/gpt2-16x16-p02.txt --request tests/requests/gpt2-16x16.txt --request tests/requests/gpt2-16x16-p03.txt --request tests/requests/gpt2-16x16-p04.txt --request tests/requests/gpt2-16x16-p05.txt --request tests/requests/gpt2-16x16-p06.txt --request tests/requests/gpt2-16x16-p07.txt --request tests/requests/gpt2-16x16-p08.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v1
REFUSED claim-prompt: the proof is about another claim: in request 0, prompt token 0 is 464, expected 2514
$ crates/verifier/target/release/intgpt2-verify --proof RESULTS/work/zkvm-inference/out/m12/gpt2/gpu-8x16x16-20261128T064424Z.proof --request tests/requests/gpt2-16x16.txt --request tests/requests/gpt2-16x16-p02.txt --request tests/requests/gpt2-16x16-p03.txt --request tests/requests/gpt2-16x16-p04.txt --request tests/requests/gpt2-16x16-p05.txt --request tests/requests/gpt2-16x16-p06.txt --request tests/requests/gpt2-16x16-p07.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v1
REFUSED claim-requests: the proof is about another claim: a batch of 8 requests, expected 7
$ crates/verifier/target/release/intgpt2-verify --proof RESULTS/work/zkvm-inference/out/m12/gpt2/gpu-8x16x16-20261128T064424Z.proof --request tests/requests/gpt2-16x16.txt --request tests/requests/gpt2-16x16-p02.txt --request tests/requests/gpt2-16x16-p03.txt --request tests/requests/gpt2-16x16-p04.txt --request tests/requests/gpt2-16x16-p05.txt --request tests/requests/gpt2-16x16-p06.txt --request tests/requests/gpt2-16x16-p07.txt --request tests/requests/gpt2-16x16-p08.txt --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v1
REFUSED claim-requests: the proof is about another claim: a batch of 8 requests, expected 9
$ crates/verifier/target/release/intgpt2-verify --proof RESULTS/work/zkvm-inference/out/m12/gpt2/gpu-8x16x16-20261128T064424Z.proof --request tests/requests/gpt2-16x16.txt --request tests/requests/gpt2-16x16-p02.txt --request tests/requests/gpt2-16x16-p03.txt --request tests/requests/gpt2-16x16-p04.txt --request tests/requests/gpt2-16x16-p05.txt --request tests/requests/gpt2-16x16-p06.txt --request tests/requests/gpt2-16x16-p07.txt --request out/m12/verify/batch8-gpt2-last-changed.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v1
REFUSED claim-reply: the proof is about another claim: in request 7, reply token 15 is 407, expected 408
$ crates/verifier/target/release/intgpt2-verify --proof out/m12/verify/batch8-gpt2-flipped.proof --request tests/requests/gpt2-16x16.txt --request tests/requests/gpt2-16x16-p02.txt --request tests/requests/gpt2-16x16-p03.txt --request tests/requests/gpt2-16x16-p04.txt --request tests/requests/gpt2-16x16-p05.txt --request tests/requests/gpt2-16x16-p06.txt --request tests/requests/gpt2-16x16-p07.txt --request tests/requests/gpt2-16x16-p08.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v1
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof RESULTS/work/zkvm-inference/out/m12/gpt2/gpu-8x16x16-20261128T064424Z.proof --request tests/requests/gpt2-16x16.txt --request tests/requests/gpt2-16x16-p02.txt --request tests/requests/gpt2-16x16-p03.txt --request tests/requests/gpt2-16x16-p04.txt --request tests/requests/gpt2-16x16-p05.txt --request tests/requests/gpt2-16x16-p06.txt --request tests/requests/gpt2-16x16-p07.txt --request tests/requests/gpt2-16x16-p08.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v1
REFUSED program: the proof is about another program: verifying key hash 0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82

## batch8-gemma3: gemma3, 8x16x16, the patched GPU server
the proof file has the size and the SHA-256 of its line: 1273973 bytes, 1cf79dc36c6dba153092b1502b4d11e136cfcb1b3ccc41215cef7e86b26eea12
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof RESULTS/work/zkvm-inference/out/m12/gemma3/gpu-8x16x16-20261128T065936Z.proof --request tests/requests/gemma3-16x16.txt --request tests/requests/gemma3-16x16-p02.txt --request tests/requests/gemma3-16x16-p03.txt --request tests/requests/gemma3-16x16-p04.txt --request tests/requests/gemma3-16x16-p05.txt --request tests/requests/gemma3-16x16-p06.txt --request tests/requests/gemma3-16x16-p07.txt --request tests/requests/gemma3-16x16-p08.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
expected program: verifying key hash 0x006ff692da2f58b3aa0599fff3a8b2e7a315734b055e694649bb6ab498cf61e3, guest file of 223344 bytes with sha256 452ebb60747c0d6c26af8822b7df122c86e9073560834ae8d6f6898621e420db, SP1 6.10.0
expected claim: request 0 of 8: mode checked commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 16 tokens reply 16 tokens
expected claim: request 1 of 8: mode checked commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 16 tokens reply 16 tokens
expected claim: request 2 of 8: mode checked commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 16 tokens reply 16 tokens
expected claim: request 3 of 8: mode checked commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 16 tokens reply 16 tokens
expected claim: request 4 of 8: mode checked commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 16 tokens reply 16 tokens
expected claim: request 5 of 8: mode checked commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 16 tokens reply 16 tokens
expected claim: request 6 of 8: mode checked commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 16 tokens reply 16 tokens
expected claim: request 7 of 8: mode checked commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 16 tokens reply 16 tokens
proof file: 1273973 bytes, sha256 1cf79dc36c6dba153092b1502b4d11e136cfcb1b3ccc41215cef7e86b26eea12
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 1404 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, a batch of 8 requests in this order, 1148 bytes, followed by 8 digests of 32 bytes each
accepted: request 0 of 8: prompt 16 tokens, reply 16 tokens; reported, not required: the digest of its logits e6257d1cb4949b422521616a653315468c33da5a66796e129cf3bc641ed00d1c (a test aid)
accepted: request 1 of 8: prompt 16 tokens, reply 16 tokens; reported, not required: the digest of its logits b4bf4c466578cf3f521eea5f2fcf7d3dbabe724daa92ce225057a263bca41f41 (a test aid)
accepted: request 2 of 8: prompt 16 tokens, reply 16 tokens; reported, not required: the digest of its logits 70d02272c33bf50e436b164503ddd0152ddc2b026a388a15eb34a11806cb1353 (a test aid)
accepted: request 3 of 8: prompt 16 tokens, reply 16 tokens; reported, not required: the digest of its logits adb3d81d17064370d718126cf33a7a639168aa5d41bdc37c433a267ba3794944 (a test aid)
accepted: request 4 of 8: prompt 16 tokens, reply 16 tokens; reported, not required: the digest of its logits 7adc143df3d24c48dabc2733a167590ba3892d2e23f3562fd970883d5a53fb50 (a test aid)
accepted: request 5 of 8: prompt 16 tokens, reply 16 tokens; reported, not required: the digest of its logits 29ed4921144daf30d98f65123937e310cd18db331a9ff85835f773103fadfd6f (a test aid)
accepted: request 6 of 8: prompt 16 tokens, reply 16 tokens; reported, not required: the digest of its logits dbd1065dfe74d55b7b1b3d5264f484422db2d5797646c2449eed851517d88c0f (a test aid)
accepted: request 7 of 8: prompt 16 tokens, reply 16 tokens; reported, not required: the digest of its logits 0e6d462f93102e70fd99507e4bad475c39e7c1097ea7621bb60be859a9d2f114 (a test aid)
VERIFIED
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof RESULTS/work/zkvm-inference/out/m12/gemma3/gpu-8x16x16-20261128T065936Z.proof --request tests/requests/gemma3-16x16-p02.txt --request tests/requests/gemma3-16x16.txt --request tests/requests/gemma3-16x16-p03.txt --request tests/requests/gemma3-16x16-p04.txt --request tests/requests/gemma3-16x16-p05.txt --request tests/requests/gemma3-16x16-p06.txt --request tests/requests/gemma3-16x16-p07.txt --request tests/requests/gemma3-16x16-p08.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED claim-prompt: the proof is about another claim: in request 0, prompt token 1 is 818, expected 2021
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof RESULTS/work/zkvm-inference/out/m12/gemma3/gpu-8x16x16-20261128T065936Z.proof --request tests/requests/gemma3-16x16.txt --request tests/requests/gemma3-16x16-p02.txt --request tests/requests/gemma3-16x16-p03.txt --request tests/requests/gemma3-16x16-p04.txt --request tests/requests/gemma3-16x16-p05.txt --request tests/requests/gemma3-16x16-p06.txt --request tests/requests/gemma3-16x16-p07.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED claim-requests: the proof is about another claim: a batch of 8 requests, expected 7
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof RESULTS/work/zkvm-inference/out/m12/gemma3/gpu-8x16x16-20261128T065936Z.proof --request tests/requests/gemma3-16x16.txt --request tests/requests/gemma3-16x16-p02.txt --request tests/requests/gemma3-16x16-p03.txt --request tests/requests/gemma3-16x16-p04.txt --request tests/requests/gemma3-16x16-p05.txt --request tests/requests/gemma3-16x16-p06.txt --request tests/requests/gemma3-16x16-p07.txt --request tests/requests/gemma3-16x16-p08.txt --request tests/requests/gemma3-16x16.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED claim-requests: the proof is about another claim: a batch of 8 requests, expected 9
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof RESULTS/work/zkvm-inference/out/m12/gemma3/gpu-8x16x16-20261128T065936Z.proof --request tests/requests/gemma3-16x16.txt --request tests/requests/gemma3-16x16-p02.txt --request tests/requests/gemma3-16x16-p03.txt --request tests/requests/gemma3-16x16-p04.txt --request tests/requests/gemma3-16x16-p05.txt --request tests/requests/gemma3-16x16-p06.txt --request tests/requests/gemma3-16x16-p07.txt --request out/m12/verify/batch8-gemma3-last-changed.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED claim-reply: the proof is about another claim: in request 7, reply token 15 is 531, expected 532
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m12/verify/batch8-gemma3-flipped.proof --request tests/requests/gemma3-16x16.txt --request tests/requests/gemma3-16x16-p02.txt --request tests/requests/gemma3-16x16-p03.txt --request tests/requests/gemma3-16x16-p04.txt --request tests/requests/gemma3-16x16-p05.txt --request tests/requests/gemma3-16x16-p06.txt --request tests/requests/gemma3-16x16-p07.txt --request tests/requests/gemma3-16x16-p08.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
$ crates/verifier/target/release/intgpt2-verify --proof RESULTS/work/zkvm-inference/out/m12/gemma3/gpu-8x16x16-20261128T065936Z.proof --request tests/requests/gemma3-16x16.txt --request tests/requests/gemma3-16x16-p02.txt --request tests/requests/gemma3-16x16-p03.txt --request tests/requests/gemma3-16x16-p04.txt --request tests/requests/gemma3-16x16-p05.txt --request tests/requests/gemma3-16x16-p06.txt --request tests/requests/gemma3-16x16-p07.txt --request tests/requests/gemma3-16x16-p08.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED program: the proof is about another program: verifying key hash 0x006ff692da2f58b3aa0599fff3a8b2e7a315734b055e694649bb6ab498cf61e3

## full-gpt2: gpt2, 512x512, the patched GPU server
the proof file has the size and the SHA-256 of its line: 1276763 bytes, 3744e4d86eafa7e5bfe9325c4b2c4260ba943afb60352838819c1f4b9db3bac2
$ scripts/m5-gpu-verify.sh RESULTS/work/zkvm-inference/out/m12/gpt2/gpu-512x512-20261128T075644Z.proof tests/requests/gpt2-512x512.txt
accepted: request 0 of 1: prompt 512 tokens, reply 512 tokens; reported, not required: the digest of its logits 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f (a test aid)
VERIFIED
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
VERIFIER cases=11 faults=0
M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED

## full-gemma3: gemma3, 512x512, the patched GPU server
the proof file has the size and the SHA-256 of its line: 1276765 bytes, fae2bb09796ea87873b5720d1ca2867dcaa7e3db2405891d114d73a6264c5d50
$ scripts/m5-gpu-verify.sh --model gemma3 RESULTS/work/zkvm-inference/out/m12/gemma3/gpu-512x512-20261128T085054Z.proof tests/requests/gemma3-512x512.txt
accepted: request 0 of 1: prompt 512 tokens, reply 512 tokens; reported, not required: the digest of its logits 3f0fde64b808ca4f77b41a73ed10786e9799db620eecab5652feb64f3cc97d1a (a test aid)
VERIFIED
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
VERIFIER cases=11 faults=0
M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED

M12 PROOFS VERIFIED: 12 proofs of the machine, 114 changed cases refused; 1 smallest proofs of a synthetic model not verified here
```


### 14. The serving run of GPT-2 124M on the same machine

vLLM 0.11.0, the method of `research/runs/serving-time.md`, by `scripts/serve-gpt2-gpu.sh`, after the proofs, with SP1's GPU server stopped. `model/serving.py` reads the lines `RESULT`.

```
start 2026-11-28T10:26:28Z
NVIDIA L40S, 46068 MiB, 615.71.09
128
MemTotal:       528028708 kB
huggingface_hub                          0.36.2
tokenizers                               0.22.2
torch                                    2.8.0
transformers                             4.57.6
triton                                   3.4.0
vllm                                     0.11.0
248dfc3911869ec493c76e65bf2fcf7f615828b0254c12b473182f0f81d3a707  /root/.cache/huggingface/hub/models--openai-community--gpt2/snapshots/607a30d783dfa663caf39e06633721c8d4cfcd7e/model.safetensors
setup done 2026-11-28T10:29:35Z
start 2026-11-28T10:29:35Z
248dfc3911869ec493c76e65bf2fcf7f615828b0254c12b473182f0f81d3a707  /root/.cache/huggingface/hub/models--openai-community--gpt2/snapshots/607a30d783dfa663caf39e06633721c8d4cfcd7e/model.safetensors
=== max_num_seqs 256, 10:29:36Z
VERSIONS python=3.12.3 vllm=0.11.0 torch=2.8.0+cu128 cuda=12.8
RESULT full-load n=16 max_num_seqs=256 run=1 requests=65536 reply_tokens=1048576 wall_s=37.296 reply_tokens_per_s=28115.1 gpu_s_per_reply=5.6909e-04
RESULT full-load n=16 max_num_seqs=256 run=2 requests=65536 reply_tokens=1048576 wall_s=39.573 reply_tokens_per_s=26497.5 gpu_s_per_reply=6.0383e-04
RESULT full-load n=16 max_num_seqs=256 run=3 requests=65536 reply_tokens=1048576 wall_s=35.774 reply_tokens_per_s=29310.8 gpu_s_per_reply=5.4587e-04
SUMMARY full-load n=16 max_num_seqs=256 runs=3 requests=65536 mean_wall_s=37.548 min_wall_s=35.774 max_wall_s=39.573 mean_gpu_s_per_reply=5.7293e-04
SUMMARY single n=16 runs=5 mean_wall_s=0.0203 min_wall_s=0.0191 max_wall_s=0.0229
RESULT full-load n=64 max_num_seqs=256 run=1 requests=16384 reply_tokens=1048576 wall_s=30.410 reply_tokens_per_s=34480.7 gpu_s_per_reply=1.8561e-03
RESULT full-load n=64 max_num_seqs=256 run=2 requests=16384 reply_tokens=1048576 wall_s=27.406 reply_tokens_per_s=38260.6 gpu_s_per_reply=1.6727e-03
RESULT full-load n=64 max_num_seqs=256 run=3 requests=16384 reply_tokens=1048576 wall_s=27.363 reply_tokens_per_s=38321.0 gpu_s_per_reply=1.6701e-03
SUMMARY full-load n=64 max_num_seqs=256 runs=3 requests=16384 mean_wall_s=28.393 min_wall_s=27.363 max_wall_s=30.410 mean_gpu_s_per_reply=1.7330e-03
SUMMARY single n=64 runs=5 mean_wall_s=0.0709 min_wall_s=0.0702 max_wall_s=0.0731
RESULT full-load n=512 max_num_seqs=256 run=1 requests=2048 reply_tokens=1048576 wall_s=66.583 reply_tokens_per_s=15748.5 gpu_s_per_reply=3.2511e-02
RESULT full-load n=512 max_num_seqs=256 run=2 requests=2048 reply_tokens=1048576 wall_s=66.942 reply_tokens_per_s=15664.0 gpu_s_per_reply=3.2686e-02
RESULT full-load n=512 max_num_seqs=256 run=3 requests=2048 reply_tokens=1048576 wall_s=68.124 reply_tokens_per_s=15392.2 gpu_s_per_reply=3.3264e-02
SUMMARY full-load n=512 max_num_seqs=256 runs=3 requests=2048 mean_wall_s=67.216 min_wall_s=66.583 max_wall_s=68.124 mean_gpu_s_per_reply=3.2820e-02
SUMMARY single n=512 runs=5 mean_wall_s=0.5990 min_wall_s=0.5980 max_wall_s=0.6011
SERVE DONE
=== max_num_seqs 1024, 10:36:59Z
VERSIONS python=3.12.3 vllm=0.11.0 torch=2.8.0+cu128 cuda=12.8
RESULT full-load n=16 max_num_seqs=1024 run=1 requests=65536 reply_tokens=1048576 wall_s=32.071 reply_tokens_per_s=32695.8 gpu_s_per_reply=4.8936e-04
RESULT full-load n=16 max_num_seqs=1024 run=2 requests=65536 reply_tokens=1048576 wall_s=32.163 reply_tokens_per_s=32601.5 gpu_s_per_reply=4.9077e-04
RESULT full-load n=16 max_num_seqs=1024 run=3 requests=65536 reply_tokens=1048576 wall_s=32.403 reply_tokens_per_s=32360.3 gpu_s_per_reply=4.9443e-04
SUMMARY full-load n=16 max_num_seqs=1024 runs=3 requests=65536 mean_wall_s=32.212 min_wall_s=32.071 max_wall_s=32.403 mean_gpu_s_per_reply=4.9152e-04
SUMMARY single n=16 runs=5 mean_wall_s=0.0200 min_wall_s=0.0191 max_wall_s=0.0229
RESULT full-load n=64 max_num_seqs=1024 run=1 requests=16384 reply_tokens=1048576 wall_s=28.305 reply_tokens_per_s=37046.1 gpu_s_per_reply=1.7276e-03
RESULT full-load n=64 max_num_seqs=1024 run=2 requests=16384 reply_tokens=1048576 wall_s=28.359 reply_tokens_per_s=36975.0 gpu_s_per_reply=1.7309e-03
RESULT full-load n=64 max_num_seqs=1024 run=3 requests=16384 reply_tokens=1048576 wall_s=27.824 reply_tokens_per_s=37686.1 gpu_s_per_reply=1.6982e-03
SUMMARY full-load n=64 max_num_seqs=1024 runs=3 requests=16384 mean_wall_s=28.163 min_wall_s=27.824 max_wall_s=28.359 mean_gpu_s_per_reply=1.7189e-03
SUMMARY single n=64 runs=5 mean_wall_s=0.0730 min_wall_s=0.0721 max_wall_s=0.0753
RESULT full-load n=512 max_num_seqs=1024 run=1 requests=8192 reply_tokens=4194304 wall_s=261.587 reply_tokens_per_s=16034.1 gpu_s_per_reply=3.1932e-02
RESULT full-load n=512 max_num_seqs=1024 run=2 requests=8192 reply_tokens=4194304 wall_s=263.156 reply_tokens_per_s=15938.5 gpu_s_per_reply=3.2123e-02
RESULT full-load n=512 max_num_seqs=1024 run=3 requests=8192 reply_tokens=4194304 wall_s=263.267 reply_tokens_per_s=15931.7 gpu_s_per_reply=3.2137e-02
SUMMARY full-load n=512 max_num_seqs=1024 runs=3 requests=8192 mean_wall_s=262.670 min_wall_s=261.587 max_wall_s=263.267 mean_gpu_s_per_reply=3.2064e-02
SUMMARY single n=512 runs=5 mean_wall_s=0.6056 min_wall_s=0.6040 max_wall_s=0.6080
SERVE DONE
ALL DONE 2026-11-28T10:54:07Z
```


### 15. The serving run of Gemma 3 270M on the same machine

vLLM 0.11.0, the method of `research/runs/serving-time.md`, by `scripts/serve-gemma3-gpu.sh`, with the model's files copied from the laptop, after the proofs, with SP1's GPU server stopped. `model/serving.py` reads the lines `RESULT`.

```
start 2026-11-28T10:54:08Z
NVIDIA L40S, 46068 MiB, 615.71.09
128
MemTotal:       528028708 kB
config.json: OK
model.safetensors: OK
tokenizer.model: OK
tokenizer.json: OK
tokenizer_config.json: OK
special_tokens_map.json: OK
added_tokens.json: OK
huggingface_hub                          0.36.2
tokenizers                               0.22.2
torch                                    2.8.0
transformers                             4.57.6
triton                                   3.4.0
vllm                                     0.11.0
setup done 2026-11-28T10:54:19Z
start 2026-11-28T10:54:19Z
abb58eb73aece5163624090d5383c59cbcdb9e9539ec84cb864f74386c4b21d5  BUNDLE/serve-gemma3/gemma3/model.safetensors
=== max_num_seqs 256, 10:54:20Z
VERSIONS python=3.12.3 vllm=0.11.0 torch=2.8.0+cu128 cuda=12.8
CONFIG vocab_size=262144 bos_token_id=2 model_type=gemma3_text
RESULT full-load n=16 max_num_seqs=256 run=1 requests=65536 reply_tokens=1048576 wall_s=57.316 reply_tokens_per_s=18294.6 gpu_s_per_reply=8.7458e-04
RESULT full-load n=16 max_num_seqs=256 run=2 requests=65536 reply_tokens=1048576 wall_s=55.577 reply_tokens_per_s=18867.0 gpu_s_per_reply=8.4804e-04
RESULT full-load n=16 max_num_seqs=256 run=3 requests=65536 reply_tokens=1048576 wall_s=52.771 reply_tokens_per_s=19870.5 gpu_s_per_reply=8.0522e-04
SUMMARY full-load n=16 max_num_seqs=256 runs=3 requests=65536 mean_wall_s=55.221 min_wall_s=52.771 max_wall_s=57.316 mean_gpu_s_per_reply=8.4261e-04
SUMMARY single n=16 runs=5 mean_wall_s=0.0332 min_wall_s=0.0320 max_wall_s=0.0354
RESULT full-load n=512 max_num_seqs=256 run=1 requests=2048 reply_tokens=1048576 wall_s=91.674 reply_tokens_per_s=11438.0 gpu_s_per_reply=4.4763e-02
RESULT full-load n=512 max_num_seqs=256 run=2 requests=2048 reply_tokens=1048576 wall_s=91.268 reply_tokens_per_s=11489.0 gpu_s_per_reply=4.4564e-02
RESULT full-load n=512 max_num_seqs=256 run=3 requests=2048 reply_tokens=1048576 wall_s=89.604 reply_tokens_per_s=11702.4 gpu_s_per_reply=4.3752e-02
SUMMARY full-load n=512 max_num_seqs=256 runs=3 requests=2048 mean_wall_s=90.849 min_wall_s=89.604 max_wall_s=91.674 mean_gpu_s_per_reply=4.4360e-02
SUMMARY single n=512 runs=5 mean_wall_s=1.1277 min_wall_s=1.1263 max_wall_s=1.1291
SERVE DONE
=== max_num_seqs 1024, 11:02:47Z
VERSIONS python=3.12.3 vllm=0.11.0 torch=2.8.0+cu128 cuda=12.8
CONFIG vocab_size=262144 bos_token_id=2 model_type=gemma3_text
RESULT full-load n=16 max_num_seqs=1024 run=1 requests=65536 reply_tokens=1048576 wall_s=49.197 reply_tokens_per_s=21313.6 gpu_s_per_reply=7.5069e-04
RESULT full-load n=16 max_num_seqs=1024 run=2 requests=65536 reply_tokens=1048576 wall_s=50.887 reply_tokens_per_s=20606.2 gpu_s_per_reply=7.7647e-04
RESULT full-load n=16 max_num_seqs=1024 run=3 requests=65536 reply_tokens=1048576 wall_s=50.405 reply_tokens_per_s=20803.0 gpu_s_per_reply=7.6912e-04
SUMMARY full-load n=16 max_num_seqs=1024 runs=3 requests=65536 mean_wall_s=50.163 min_wall_s=49.197 max_wall_s=50.887 mean_gpu_s_per_reply=7.6543e-04
SUMMARY single n=16 runs=5 mean_wall_s=0.0328 min_wall_s=0.0316 max_wall_s=0.0362
RESULT full-load n=512 max_num_seqs=1024 run=1 requests=8192 reply_tokens=4194304 wall_s=385.680 reply_tokens_per_s=10875.1 gpu_s_per_reply=4.7080e-02
RESULT full-load n=512 max_num_seqs=1024 run=2 requests=8192 reply_tokens=4194304 wall_s=388.328 reply_tokens_per_s=10800.9 gpu_s_per_reply=4.7403e-02
RESULT full-load n=512 max_num_seqs=1024 run=3 requests=8192 reply_tokens=4194304 wall_s=387.528 reply_tokens_per_s=10823.2 gpu_s_per_reply=4.7306e-02
SUMMARY full-load n=512 max_num_seqs=1024 runs=3 requests=8192 mean_wall_s=387.179 min_wall_s=385.680 max_wall_s=388.328 mean_gpu_s_per_reply=4.7263e-02
SUMMARY single n=512 runs=5 mean_wall_s=1.1363 min_wall_s=1.1326 max_wall_s=1.1470
SERVE DONE
ALL DONE 2026-11-28T11:25:56Z
```

### 16. The release's two files, the proofs of M12 of the full request, in a fresh clone

`scripts/verify-release.sh` in a fresh clone of commit `dfe787113b4aca434f68747650073fcd34a56138`, the commit
that put the SHA-256 of M12's two proofs of the full request into `release/v0.1.0/SHA256SUMS`, with the two
files in place under their release names, so that it downloads nothing: the release does not exist. The files
are the proofs of the runs `full-gpt2` and `full-gemma3` of section 9. Rust's crates were already downloaded.
`model/public.py` read the times of this section until the release's files were replaced by the proofs of
`M12-full-requests.md`, whose section 15 it reads since.

`scripts/m5-gpu-verify.sh`, which this script calls, was hardened after this run (the verifiers' rounds). With
the scripts of commit `51c0f74`, in the working copy, `scripts/verify-release.sh` ended with the same last line;
that run's times are not quoted.

```
$ /usr/bin/time -l scripts/verify-release.sh

## The two proof files, in out/release-v0.1.0, against release/v0.1.0/SHA256SUMS
3744e4d86eafa7e5bfe9325c4b2c4260ba943afb60352838819c1f4b9db3bac2  gpt2-124m-512x512.proof  (1276763 bytes) OK
fae2bb09796ea87873b5720d1ca2867dcaa7e3db2405891d114d73a6264c5d50  gemma3-270m-512x512.proof  (1276765 bytes) OK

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
    Finished `release` profile [optimized] target(s) in 20.31s
       20.34 real        88.17 user         9.03 sys
           715423744  maximum resident set size

## The proof made on the GPU machine, verified here against the recorded model commitment
$ /usr/bin/time -l crates/verifier/target/release/intgpt2-verify --proof out/release-v0.1.0/gpt2-124m-512x512.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a 2>&1 && echo 'exit code 0'
expected program: verifying key hash 0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82, guest file of 206464 bytes with sha256 7a0edb4884947c4f130abf306d0d6824838587b7113274ca730d7afe5b2b08ae, SP1 6.10.0
expected claim: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 512 tokens reply 512 tokens
proof file: 1276763 bytes, sha256 3744e4d86eafa7e5bfe9325c4b2c4260ba943afb60352838819c1f4b9db3bac2
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 4194 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 4162 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f (a test aid)
accepted: request 0 of 1: prompt 512 tokens, reply 512 tokens; reported, not required: the digest of its logits 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f (a test aid)
VERIFIED
        0.34 real         0.06 user         0.01 sys
             8192000  maximum resident set size
             6930792  peak memory footprint
exit code 0

## The changed copies, each with one thing changed
$ python3 -I tests/m5/change.py out/release-v0.1.0/gpt2-124m-512x512.proof tests/requests/gpt2-512x512.txt out/release-v0.1.0/changed-gpt2
in out/release-v0.1.0/changed-gpt2:
  commitment.txt: the request with the first digit of the commitment changed
  semantics.txt: the request with another semantics identifier
  prompt.txt: the request with prompt token 0 changed from 464 to 465
  reply.txt: the request with reply token 511 changed from 373 to 374
  public-values.proof: the proof file with the last reply token changed in its public values, as in reply.txt
  flipped.proof: the proof file with one bit of byte 638381 of 1276763 changed
  half.proof: the first 638381 bytes of the proof file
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
       16.78 real        92.92 user         8.42 sys
           708640768  maximum resident set size

## The proof made on the GPU machine, verified here against the recorded model commitment
$ /usr/bin/time -l crates/verifier-gemma3/target/release/intgpt2-verify --proof out/release-v0.1.0/gemma3-270m-512x512.proof --request tests/requests/gemma3-512x512.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1 2>&1 && echo 'exit code 0'
expected program: verifying key hash 0x006ff692da2f58b3aa0599fff3a8b2e7a315734b055e694649bb6ab498cf61e3, guest file of 223344 bytes with sha256 452ebb60747c0d6c26af8822b7df122c86e9073560834ae8d6f6898621e420db, SP1 6.10.0
expected claim: mode checked commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 512 tokens reply 512 tokens
proof file: 1276765 bytes, sha256 fae2bb09796ea87873b5720d1ca2867dcaa7e3db2405891d114d73a6264c5d50
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 4196 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 4164 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 3f0fde64b808ca4f77b41a73ed10786e9799db620eecab5652feb64f3cc97d1a (a test aid)
accepted: request 0 of 1: prompt 512 tokens, reply 512 tokens; reported, not required: the digest of its logits 3f0fde64b808ca4f77b41a73ed10786e9799db620eecab5652feb64f3cc97d1a (a test aid)
VERIFIED
        0.43 real         0.06 user         0.00 sys
             8142848  maximum resident set size
             6881688  peak memory footprint
exit code 0

## The changed copies, each with one thing changed
$ python3 -I tests/m5/change.py out/release-v0.1.0/gemma3-270m-512x512.proof tests/requests/gemma3-512x512.txt out/release-v0.1.0/changed-gemma3
in out/release-v0.1.0/changed-gemma3:
  commitment.txt: the request with the first digit of the commitment changed
  semantics.txt: the request with another semantics identifier
  prompt.txt: the request with prompt token 0 changed from 2 to 3
  reply.txt: the request with reply token 511 changed from 1699 to 1700
  public-values.proof: the proof file with the last reply token changed in its public values, as in reply.txt
  flipped.proof: the proof file with one bit of byte 638382 of 1276765 changed
  half.proof: the first 638382 bytes of the proof file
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
       39.69 real       181.86 user        17.95 sys
           715423744  maximum resident set size
                   0  average shared memory size
                   0  average unshared data size
                   0  average unshared stack size
             5900470  page reclaims
               24669  page faults
                   0  swaps
                   0  block input operations
                   0  block output operations
                   0  messages sent
                   0  messages received
                 780  signals received
               10223  voluntary context switches
              246080  involuntary context switches
            66152999  instructions retired
            88387364  cycles elapsed
             3457432  peak memory footprint
```

### 17. `scripts/test-all.sh --quick` after part B and the verifiers' rounds, in a fresh clone

A clone outside the working copy, at the last commit that changed a script or a test. The steps and the end of
the output (the whole output is kept outside git). Step 1 holds the figures of `README.md` and `INTEGRATION.md`
to the records, this one among them, and step 9 requires every line of `model/m12_stage2.py --proofs` to stand
in this record. The same suite had passed in fresh clones at the commits `0388496` and `1b80b6c`.

```
$ git clone -q <the working copy of this repository> clone && cd clone && git checkout -q 51c0f74 && git rev-parse HEAD
51c0f74cc641c7266e751d3ad2277380ec5b5752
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
wall time of this script: 533 s
ALL TESTS PASSED
EXIT 0
```

### 18. The figures derived

The first block is derived from sections 2 and 10 of this record (the executor runs); the second from part B
(sections 9 to 15) with the records of M7, M9 and M10. The third counts what M12 touched up to the commit named
in its command, the last one before this record's final edit; the record itself is in it as it stood then.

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
   Gemma 3 270M  batch2 512x512            2   54,087,233,910   27,043,616,955   68,027,953,745   34,013,976,872
-- one request of a batch against one request alone (derived): how many times cheaper
   GPT-2 124M    8 requests of 16x16: 4.537 times fewer cycles, 5.125 times less prover gas, per request
   GPT-2 124M    2 requests of 512x512: 1.079 times fewer cycles, 1.106 times less prover gas, per request
   Gemma 3 270M  8 requests of 16x16: 4.627 times fewer cycles, 5.107 times less prover gas, per request
   Gemma 3 270M  2 requests of 512x512: 1.108 times fewer cycles, 1.122 times less prover gas, per request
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
   Gemma 3 270M  512x512: F = 5,846,549,292 cycles, 19.5 % of one request alone; m = 24,120,342,309 cycles
                          F = 8,293,672,673 PGU, 21.7 % of one request alone; m = 29,867,140,536 PGU
                          the regions a run enters once (hash and load of the weights, weight passes, challenges): 5,844,530,028 cycles, 19.5 %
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
   Gemma 3 270M  batch2 512x512       68,027,953,745         136.278       9,271        4,635     5,254.337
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
$ python3 -I model/m12_stage2.py --proofs
measured inputs: research/runs/M12-exit-test.md (part B: the machine's log, proofs.txt, the shards and the permits of each proof, the serving runs; part A: the executor runs), and the records of M7, M9 and M10
== every run of the machine that ended with a proof verified there (times measured; shards counted and the permit's share derived from SP1's lines; per request and per PGU derived). One proof each.
   run                      model         request   server       prove s  per request  shards  permit held       gas (PGU)  s per 10^9 PGU
   control-gpt2             GPT-2 124M    16x16     released     567.112      567.112     594       98.2 %   4,347,023,801         130.460
   control-gemma3           Gemma 3 270M  16x16     released   1,652.159    1,652.159   1,873       99.2 %   9,429,216,220         175.217
   new-gpt2                 GPT-2 124M    16x16     released     540.375      540.375     559       98.6 %   4,223,989,121         127.930
   new-gemma3               Gemma 3 270M  16x16     released   1,165.405    1,165.405   1,230       99.0 %   9,133,693,194         127.594
   patched-gpt2             GPT-2 124M    16x16     patched      536.780      536.780     559       98.2 %   4,223,989,121         127.079
   patched-gemma3           Gemma 3 270M  16x16     patched    1,162.088    1,162.088   1,230       98.9 %   9,133,693,194         127.231
   patched-off-gpt2         GPT-2 124M    16x16     patched      537.863      537.863     559       98.6 %   4,223,989,121         127.335
                            with --env SP1_GPU_PERMIT_AFTER_HOST_TRACES=0
   patched-8-gpt2           GPT-2 124M    16x16     patched      552.497      552.497     559       97.6 %   4,223,989,121         130.800
                            with --env SP1_GPU_CORE_PINNED_BUFFERS=8
   batch8-gpt2              GPT-2 124M    8x16x16   patched      879.427      109.928     939       98.7 %   6,593,252,486         133.383
   batch8-gemma3            Gemma 3 270M  8x16x16   patched    1,974.469      246.809   2,143       99.2 %  14,308,624,935         137.992
   full-gpt2                GPT-2 124M    512x512   patched    3,185.269    3,185.269   3,507       99.3 %  21,435,735,219         148.596
   full-gemma3              Gemma 3 270M  512x512   patched    5,627.036    5,627.036   6,205       99.2 %  38,160,813,209         147.456
   the machine's container: 128 CPUs allowed, a quota of 30.72
   the machine's script, from its start to its last line: 24,438 s, 6.79 hours, 13 runs with a verified proof, the smallest proof among them (measured; hours derived)
== item 4, the control, and items 2 and 3: the program before M12 and the program of M12 on the request of 16 + 16 tokens, the same machine, the released GPU server (times measured, shards counted from SP1's lines; ratios derived, each of two runs)
   GPT-2 124M: before M12 567.112 s, M12 540.375 s: 0.953 times the time (-4.71 %)
      prover gas 4,347,023,801 and 4,223,989,121 PGU: 0.972 times (-2.83 %); cycles 3,188,878,237 and 3,008,618,984: 0.943 times
      shards 594 and 559: 0.941 times (-5.89 %)
      seconds per 10^9 PGU: 130.460 before, 127.930 with M12
      this machine beside that of M9, by the control: 567.112 s here, 426.886 s there, 1.328 times: the same program, request and settings, another machine
   Gemma 3 270M: before M12 1,652.159 s, M12 1,165.405 s: 0.705 times the time (-29.46 %)
      prover gas 9,429,216,220 and 9,133,693,194 PGU: 0.969 times (-3.13 %); cycles 6,886,962,470 and 6,493,188,096: 0.943 times
      shards 1,873 and 1,230: 0.657 times (-34.33 %)
      seconds per 10^9 PGU: 175.217 before, 127.594 with M12
      this machine beside that of M10, by the control: 1,652.159 s here, 1,387.265 s there, 1.191 times: the same program, request and settings, another machine
== item 1: the released GPU server and the patched one, the programs of M12 on 16 + 16 tokens, the same machine (times measured, the permit's share derived from SP1's lines; ratios derived, each of two runs). The patched server is not SP1's code and Succinct Labs has not reviewed it; the zkVM, its proof system and its verifier are SP1's own.
   GPT-2 124M: released 540.375 s, patched 536.780 s: 0.993 times (-0.67 %); the permit held 98.6 % and 98.2 % of the time, free 7.7 s and 9.7 s
   Gemma 3 270M: released 1,165.405 s, patched 1,162.088 s: 0.997 times (-0.28 %); the permit held 99.0 % and 98.9 % of the time, free 11.2 s and 12.6 s
   both models: released 1,705.780 s, patched 1,698.868 s: 0.996 times (-0.41 %). The rule of the machine's script for going on: the patched server if its sum is smaller, so the patched one
   GPT-2 124M, the patched build told to take the permit first, as the release does (SP1_GPU_PERMIT_AFTER_HOST_TRACES=0): 537.863 s, 0.995 times the released server's, 1.002 times the patched one's
   GPT-2 124M, the patched build with 8 pinned buffers for the core prover (SP1_GPU_CORE_PINNED_BUFFERS=8; the release has 4): 552.497 s, 1.022 times the released server's, 1.029 times the patched one's
== item 2: eight requests of 16 + 16 tokens in one proof, per request, beside one request proved alone on the same machine (times measured; the rest derived, each ratio of two runs)
   GPT-2 124M: 8 requests in 879.427 s, 109.928 s per request; one alone 536.780 s (patched-gpt2, the patched server; the batch with the patched one): 4.883 times cheaper per request
      by the prover gas of part A: 5.125 times; the batch took 133.383 s per 10^9 PGU, the one request 127.079
      shards: 939 for the batch, 559 for the one request
   Gemma 3 270M: 8 requests in 1,974.469 s, 246.809 s per request; one alone 1,162.088 s (patched-gemma3, the patched server; the batch with the patched one): 4.708 times cheaper per request
      by the prover gas of part A: 5.107 times; the batch took 137.992 s per 10^9 PGU, the one request 127.231
      shards: 2,143 for the batch, 1,230 for the one request
== the full request of 512 + 512 tokens, one request proved alone (times measured; ratios and multiples derived). Beside it the proof of M9 (GPT-2 124M) or M10 (Gemma 3 270M): another program, on another machine
   GPT-2 124M: 3,185.269 s with the patched server, 3,507 shards, 148.596 s per 10^9 PGU; 2,484.701 s at M9: 1.282 times
      this machine took 1.328 times as long as that one on the control of 16 + 16 tokens; the earlier proof at that ratio would be 3,301 s here (projected, from one pair of runs), and this proof took 0.965 times that
      shards: 3,548 for the earlier proof, 3,507 for this one: 0.988 times, for 0.992 times the prover gas; the earlier proof took 114.936 s per 10^9 PGU on its machine
      served on the same machine: b = 3.2064e-02 GPU-seconds per reply at max_num_seqs 1024, the faster of 256, 1024; multiple of serving cost 9.93 x 10^4
      the earlier proof: b = 3.0962e-02 in its record, multiple 8.02 x 10^4; this machine served 1.036 times as slowly as that serving run's, and the multiple is 1.238 times the earlier one
      two such requests in one run, in the executor: 38,746,818,382 PGU, 19,373,409,191 per request, 1.106 times cheaper; at this proof's seconds per PGU 2,879 s per request (projected: no such proof was made)
   Gemma 3 270M: 5,627.036 s with the patched server, 6,205 shards, 147.456 s per 10^9 PGU; 5,254.337 s at M10: 1.071 times
      this machine took 1.191 times as long as that one on the control of 16 + 16 tokens; the earlier proof at that ratio would be 6,258 s here (projected, from one pair of runs), and this proof took 0.899 times that
      shards: 6,858 for the earlier proof, 6,205 for this one: 0.905 times, for 0.990 times the prover gas; the earlier proof took 136.278 s per 10^9 PGU on its machine
      served on the same machine: b = 4.4360e-02 GPU-seconds per reply at max_num_seqs 256, the faster of 256, 1024; multiple of serving cost 1.27 x 10^5
      the earlier proof: b = 4.3907e-02 in its record, multiple 1.20 x 10^5; this machine served 1.010 times as slowly as that serving run's, and the multiple is 1.060 times the earlier one
      two such requests in one run, in the executor: 68,027,953,745 PGU, 34,013,976,872 per request, 1.122 times cheaper; at this proof's seconds per PGU 5,016 s per request (projected: no such proof was made)
   the two models on this machine, Gemma 3 270M over GPT-2 124M: 1.767 times the time for 1.780 times the prover gas and 1.769 times the shards (two models, two programs, one machine)
      at M9 and M10: 2.115 times the time for 1.784 times the prover gas and 1.933 times the shards (two machines)
```

```
$ python3 -I model/m12_stage2.py --touched 51c0f74cc641c7266e751d3ad2277380ec5b5752
== what milestone M12 touched, by area: git diff --numstat 69d6616..51c0f74cc641c7266e751d3ad2277380ec5b5752 (derived)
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
   scripts                                                  14        1,491        48
   the cost model                                            6        1,048        40
   tracked test data                                        30        1,009       555
   records, evidence and the log                             4        4,131         0
   planning                                                  4          173        21
   the release's files                                       3           39        16
   documents at the top and under docs/                     12          579       119
   in all                                                  109       11,576     1,328
   nothing under SP1: its crates are pinned at =6.10.0 as before; the patch to its GPU server is a file of this repository, applied on the rented machine only
```
