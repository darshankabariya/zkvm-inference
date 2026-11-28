# The full requests of milestone M12 proved again: SP1's released GPU server, a faster machine

**State, 28 Nov 2026: done. Both proofs are verified on the laptop and are the two files prepared for the
release `v0.1.0`.** The exit test of milestone M12 (`M12-exit-test.md`) proved the full request of 512 + 512
tokens of both models on a machine that was slower than those of milestones M9 and M10, with a patched build of
SP1's GPU server. After it, on the owner's go-ahead in the session, both full requests were proved once more:
with the programs of M12 unchanged, with SP1's released GPU server, on a faster rented machine with one NVIDIA
L40S, and both models were served on that machine. This record holds those runs. The plan of M12 had allowed
two rentals; these were the second and the third.

No security claim is made for anything in this record. `specs/SPEC-0002-checked-matmul.md` is a draft that
nobody has reviewed; a refused proof shows that one change was refused, and nothing about changes that were not
tried. Gemma 3 270M is Google's model, released under the Gemma Terms of Use
(https://ai.google.dev/gemma/terms) with the Gemma Prohibited Use Policy; `scripts/m10-setup.sh` downloads it,
and whoever runs that script is bound by both.

Every number below is measured, with its output in the transcript, or derived by `model/m12_stage2.py --proofs`
from the transcript (section 17), or called a projection. One proof was made of each run: a ratio between two
runs is of two proofs. Every proof of this record was made with SP1's released GPU server; the zkVM, its proof
system and its verifier are SP1's own.

## What was done

`scripts/m12-gpu-all.sh`, the one script that a rented machine runs, got options for a shorter list
(`--released-only`, `--skip-batch`, `--skip-executor`, `--skip-new-short`), for the container's quota
(`--min-cpus`, which the exit test's record had asked for) and for a gate (`--gate-control S`): the script
proves the control of GPT-2 124M first, the program before M12 on 16 + 16 tokens, and stops if that took more
than S seconds, so that a slow machine costs minutes. The control took 426.886 s on the machine of M9 and
567.112 s on the machine of the exit test.

| | Machine 2 | Machine 3 |
|---|---|---|
| CPUs online; the container's quota | 112; 53.76 CPUs | 128; 40.96 CPUs |
| The gate | 440 s | 470 s |
| The control of GPT-2 124M, 16 + 16 tokens (measured) | 448.967 s | 423.634 s |
| That time over the machine of M9's (derived) | 1.052 times | 0.992 times |
| What followed | the script stopped, as the gate says; nothing else was made | the control of Gemma 3 270M, both full requests, both serving runs |

Machine 1 is the machine of the exit test: the numbers count the machines rented for M12, and are not the
"machine 1" and "machine 2" of milestone M9's record. The gate of machine 2 was set by the session at 440 s,
and its control took 448.967 s. How long the full requests would have taken on it was not measured. After it
the session set the gate at 470 s, so that a machine as fast as machine 2 would be kept; machine 3 would have
passed either. Machine 2's one proof of a real model is verified on the laptop (section 6).

## What machine 3 measured

| The full request, 512 + 512 tokens, one request proved alone | GPT-2 124M | Gemma 3 270M | Grade |
|---|---|---|---|
| Proving, the program of M12, SP1's released GPU server | **2,466.357 s** | **4,340.115 s** | measured, one proof each |
| Shards | 3,507 | 6,205 | counted from SP1's lines |
| Seconds per 10^9 PGU | 115.058 | 113.732 | derived |
| The proof file | 1,276,763 bytes | 1,276,765 bytes | measured |
| The earlier proof (M9, M10: the program before, another machine) | 2,484.701 s | 5,254.337 s | measured |
| This proof over the earlier one | 0.993 times | 0.826 times | derived, two machines |
| This machine over the earlier one, by the control of 16 + 16 tokens | 0.992 times (423.634 s over 426.886 s) | 0.921 times (1,278.247 s over 1,387.265 s) | derived, one proof on each |
| This proof over the earlier one at the control's ratio | 1.000 times | 0.896 times | projected, from one pair of runs |
| Served on this machine: GPU-seconds per reply at full load | 2.6460 x 10^-2 | 3.9085 x 10^-2 | derived from the serving runs |
| **Multiple of serving cost, proving over serving on this machine** | **9.32 x 10^4** | **1.11 x 10^5** | derived |
| The earlier multiple | 8.02 x 10^4 | 1.20 x 10^5 | derived |
| The same on the machine of the exit test, the patched GPU server | 3,185.269 s; 9.93 x 10^4 | 5,627.036 s; 1.27 x 10^5 | measured; derived |

What this shows, and what it does not:

- **Gemma 3 270M's full request is proved faster than at M10 by more than the machine explains.** 0.826 times
  the time on a machine that took 0.921 times as long on the control: 0.896 times at that ratio (projected, one
  pair of runs). The proof was cut into 6,205 shards where M10's had 6,858, for 0.990 times the prover gas.
  Its multiple of serving cost is 1.11 x 10^5 where M10's was 1.20 x 10^5: two machines, each multiple with
  the serving run of its own machine.
- **GPT-2 124M's full request shows no gain from the program of M12.** 0.993 times M9's time on a machine that
  took 0.992 times as long on the control: 1.000 times at that ratio. On 16 + 16 tokens the program of M12 took
  0.953 times the control's time on the machine of the exit test; the full request does not show that, here.
  One pair of runs on each machine cannot say whether the difference is the request or the machines.
- **GPT-2 124M's multiple is higher than M9's, 9.32 x 10^4 against 8.02 x 10^4, because this machine serves
  faster.** It served a reply in 0.855 times the GPU-seconds of the serving run that M9's multiple was derived
  with (`serving-time.md`, made on another machine than M9's proof), and proved in 0.993 times M9's time. A
  multiple is proving over serving on one machine: a faster machine moves both.
- **The two models now prove at nearly one rate per unit of prover gas on one machine**: Gemma 3 270M took
  1.760 times GPT-2 124M's time for 1.780 times the prover gas and 1.769 times the shards. At M9 and M10 it
  was 2.115 times the time for 1.784 times the gas (two machines). On this machine the control of Gemma 3
  270M, the program before M12 on 16 + 16 tokens, took 135.562 s per 10^9 PGU and that of GPT-2 124M 97.454 s.
- **Nothing here compares the patched GPU server with the released one.** These proofs took 0.774 and 0.771
  times the time of the exit test's full requests, which were made with the patched server, and this machine's
  controls took 0.747 and 0.774 times the time of that machine's: the machines differ by as much as the proofs.
  Item 1 of M12, the patched GPU server against the released one, was measured on one machine in the exit
  test: 0.996 times, no gain.
- **Not made on machine 3**: the programs of M12 on 16 + 16 tokens, the batches, anything with the patched
  server. Those comparisons are the exit test's, on its one machine.
- The container of machine 3 was held back by its quota in 24 of 4,318 periods during the control of GPT-2
  124M and in 96 of 44,212 during the full request of Gemma 3 270M (section 9, the lines `CONTAINER`); the
  machine of the exit test in 708 of 5,813 and 1,029 of 16,703 during its two controls. Why one machine proves
  faster than another is still not established.

Verified on the laptop (`scripts/m12-verify.sh`): machine 2's one proof with 11 changed cases refused (section
6), machine 3's four proofs with 42 changed cases refused (section 12). `scripts/verify-release.sh` with the
two new files in a fresh clone: section 15.

## Decided by the owner, and open

1. **Decided, 28 Nov 2026: the README leads with the lowest multiple of each model** (`plan/DECISIONS.md`,
   D-018): GPT-2 124M's of M9, 8.02 x 10^4, and Gemma 3 270M's of this record, 1.11 x 10^5. GPT-2 124M's row is
   of the program before M12, and its serving run was made on another machine than its proof. By the owner's
   instruction the README's first table carries no note on that; its table of every proof has this record's
   9.32 x 10^4 as a row, with the notes, and `RESULTS.md` has the full account.
2. **The release's two files are now these proofs**, the newest of each model, made with SP1's released GPU
   server (`release/v0.1.0/SHA256SUMS`). The two of the exit test, made with the patched server, are kept
   outside git and named in that record. This settles point 2 of "Open, for the owner" in the exit test's
   record.
3. **Three machines were rented for M12, where the plan allowed two**: the second and the third on the owner's
   go-ahead in the session. Nothing of any rental is in a tracked file.
4. **Open: the programs of M12 on GPT-2 124M's full request.** The gain on the short request (0.953 times, the
   exit test) is not seen on the full request (1.000 times at the control's ratio, here). No document may
   claim a gain in proving time on GPT-2 124M's full request from M12.
5. **Open: what makes one rented machine prove faster than another** is still not established
   (`plan/ROADMAP.md`, Stage 2, "later").

## The verifiers

Two verifier agents that did not build this read it at commit `04038e7`, each in a fresh clone: the third round
of M12's verifiers, the two before it being on the exit test's record. One checked the numbers; the other the
claims and the rules of `CLAUDE.md`. Neither changed a file.

- **Numbers.** No wrong digit in this record's summary or in the documents that carry its figures; every
  derived figure recomputed; `model/m12_stage2.py --proofs` on this record gave section 17 line for line;
  `model/public.py --check`, `model/figures.py --check` and the tests passed; `scripts/verify-release.sh` with
  the two files ended with `BOTH PROOFS VERIFIED, 10 CHANGED CASES REFUSED FOR EACH`.
- **Rules.** Nothing of a rental, no personal data and no security claim in what was added.

| Found | What was done |
|---|---|
| `model/m12_proofs.py` kept the runs apart by machine and not the serving runs: a serving run of another machine in this record would have been read for machine 3's proofs. No figure was wrong, since only machine 3 served | serving runs are kept by machine (`parse_machines`); the made-up record has a serving run on each machine and proof files that differ, and two tests fail without the change |
| A checklist box still said that the release's proofs were made with the patched server | closed, with the date |
| GPT-2 124M's row of the README's first table is a proof that is not published and that the release's verifier refuses, and the page did not say so; the release's notes did not say which proof of GPT-2 124M the release holds | both say so now, with commit `69d6616` for the earlier proof |
| "A multiple is proving over serving on one machine" stood beside a leading multiple that is not | the README says that the row has the lower multiple because its serving run was slower, not because its proof was faster |
| 8.02 x 10^4 stood in six places without one of: the program before, the serving run on another machine, the newest multiple | added in each |
| `BUILDING.md` had lost the sentence that the zkVM, its proof system and its verifier are SP1's own, beside the patched proofs | restored |
| The exit test's projection of 0.965 times for GPT-2 124M's full request stood uncorrected in `RESULTS.md` and in that record | both point here: 1.000 times |
| A rule of `CLAUDE.md` forbade calling any multiple of M12 an improvement, which Gemma 3 270M's here is | the rule names the machine of the exit test |
| Counts and names: "two further machines" proved the full requests (one did); "a third time"; "a second machine"; two times set side by side without the control's ratio; sums of proofs and cases in prose | corrected |
| This record: no section 16, a reference to this section before it existed, the gate cited in the wrong section, "item 1" not explained, the two gates not explained, the script's line `BETTER server` | corrected, or explained under "How to read it" |
| The README showed a script's name with a milestone number | replaced by a link to `RESULTS.md` |
| The stages figure called the exit test's machine slower "than the others"; the control compares it with four machines, not with those of the first two proofs | the figure says "than its neighbours'" |

After the round, on the owner's instruction, the notes on GPT-2 124M's row were taken from under the README's
first table: they stand under its table of every proof ("Four stages"), in `RESULTS.md` and in `INTEGRATION.md`.
The rows above that say what "the README says" are of the state before that.

Not done by them: the machines' archives and the `.prove.txt` files, which are not tracked, were taken as
given; `scripts/test-all.sh` was run by the session, not by them (section 16).

## How to read it

- A heading `## Machine N: ` starts what one machine made; `model/m12_proofs.py` reads the runs of each machine
  under its heading, so the two machines' runs with the same label stay apart.
- Each machine's sections have the form of sections 7 to 15 of `M12-exit-test.md`: the files, the set-up, the
  runs (the machine's log), the shards and the permit of each proof, the verification on the laptop, and for
  machine 3 the two serving runs.
- Lines starting with `$` are commands, typed at the root of the repository; what follows is their output, with
  the laptop's paths replaced (`scrub` in `scripts/env.sh`). In a machine's log, `BUNDLE` and `BASELINE` stand
  for the bundle's folder and the checkout of the baseline commit on the machine.
- The script's line `BETTER server: released` in a machine's log is its rule of part B for choosing between the
  two GPU servers. With `--released-only` there was nothing to choose: no patched server was built or run on
  these machines.

## Machine 2: stopped after the control

The second machine of M12: one NVIDIA L40S (46,068 MiB), an Intel Xeon w9-3495X with 112 CPUs online, a
container with a quota of 53.76 CPUs, Linux 6.8.0-151, NVIDIA driver 595.91.07. The script ran with a cap of six
hours, `--released-only`, `--min-cpus 32` and `--gate-control 440` (its log, sections 2 and 3, shows each). It made
the smallest proof and the control of GPT-2 124M, and stopped at the gate.

### 1. The files of the machine

The machine ran `scripts/m12-gpu-all.sh` from the bundle that `scripts/m12-bundle.sh` made at commit
`4e6c6ce45d18fd680903d975ce75c4e9e7000109`, and packed its results into one archive after every step, which the laptop copied each time and
held to the SHA-256 that the machine wrote beside it. Not tracked, with its SHA-256: the proof files (the list
below, in the runs) and the output of each proving command, compressed with `xz`, which holds SP1's lines at
level debug that the shards and the permits are derived from.

```
4279949db3127bcde6c70801bfc91d90370f3c4041669aa9e0ad926b41ab2845      399420  work/baseline/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T140130Z.prove.txt.xz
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


### 2. The machine and its set-up

The first lines of the machine's log, `results/m12-all.log`: the card, the CPUs and the container's quota (its
two numbers are microseconds of CPU time per period and the period), the two checkouts with their programs built
again and held to the recorded files, and the hints. The patched GPU server was not built: the script ran with
`--released-only`.

```
M12 part B, 2026-11-28T13:56:20Z; the cap: 21600 s
NVIDIA L40S, 46068 MiB, 595.91.07
machine: 112 CPUs online; the quota of the container: 5375999 100000
CPU(s):                                  112
Model name:                              Intel(R) Xeon(R) w9-3495X
Thread(s) per core:                      2
Core(s) per socket:                      56
Socket(s):                               1
CPU(s) scaling MHz:                      19%
NUMA node(s):                            1
MemTotal:       527620336 kB
MemAvailable:   517789948 kB
memory.max of the container: 366756233216
/dev/shm: 131072000 KiB
Linux 6.8.0-151-generic x86_64
the container may use 53.76 CPUs; asked for: at least 32
== 2026-11-28T13:56:20Z set-up: the checkout of milestone M12
the bundle's files have their SHA-256 (15 files)
commit of M12: 4e6c6ce45d18fd680903d975ce75c4e9e7000109; baseline commit: 69d6616ee1dc97ba6e3f56a92dd45eb7362d6438
rustc 1.99.0 (b940084d7 2026-09-28)
sp1-gpu-server --version: 6.10.0
PROGRAM bytes=206464 sha256=7a0edb4884947c4f130abf306d0d6824838587b7113274ca730d7afe5b2b08ae
IDENTICAL: the program and its verifying key, computed on this machine, are the recorded ones
PROGRAM bytes=223344 sha256=452ebb60747c0d6c26af8822b7df122c86e9073560834ae8d6f6898621e420db
IDENTICAL: the second program and its verifying key, computed on this machine, are the recorded ones
SET UP. Next: scripts/m5-gpu-run.sh
the released GPU server: 263979648 bytes, sha256 4043fe250c471515e144f4ae722b7ea3afd9bdc257609d3bcd9fea6247f74537
DONE setup-new
== 2026-11-28T13:59:03Z set-up: the baseline checkout and the patched GPU server, side by side
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
IDENTICAL: the program and its verifying key, computed on this machine, are the recorded ones
PROGRAM bytes=218040 sha256=186a2761088478185817a846cc39c687b6b23c17bfcc4ddb66506af92a96ff63
IDENTICAL: the second program and its verifying key, computed on this machine, are the recorded ones
SET UP. Next: scripts/m5-gpu-run.sh
DONE setup-old
    Finished `release` profile [optimized] target(s) in 4.60s
    Finished `release` profile [optimized] target(s) in 4.38s
intgpt2 witness: 9 positions, 53 threads, 0.00 s (weights file read before the clock started; writing BASELINE/out/m12/gpt2/requests/smallest.hints.bin included)
intgpt2 witness: 9 positions, 53 threads, 0.00 s (weights file read before the clock started; writing out/m12/gpt2/requests/smallest.hints.bin included)
intgpt2 witness: 9 positions, 53 threads, 0.00 s (weights file read before the clock started; writing BASELINE/out/m12/gemma3/requests/smallest.hints.bin included)
intgpt2 witness: 9 positions, 53 threads, 0.00 s (weights file read before the clock started; writing out/m12/gemma3/requests/smallest.hints.bin included)
IDENTICAL: the hints made here are those of the laptop's lines, for every run
DONE hints
the patched GPU server was not built: item 1's runs are left out
DONE server-not-built
```


### 3. The runs

The rest of the machine's log, in the form of the record of the exit test, section 9: each run starts with a
line `== TIME run LABEL: MODEL REQUEST, the SERVER GPU server (sha256 ...)` and ends with `DONE run LABEL` once
its proof was made and verified on the machine; `RESULT prove` has the proving time (`prove_s`).
`model/m12_proofs.py` reads this section.

```
== 2026-11-28T14:01:14Z the smallest proof
== 2026-11-28T14:01:14Z run m12-smallest: gpt2 smallest, the released GPU server (sha256 4043fe250c471515e144f4ae722b7ea3afd9bdc257609d3bcd9fea6247f74537)
AFFINITY proof=smallest prove=0-111 gpu_server=0-111
CONTAINER proof=smallest samples=2 mean_cpus=1.61 periods=101 throttled_periods=0 throttled_s=0.000
CPU proof=smallest samples=2 mean_cpu_busy_percent=1.5 mean_gpu_server_cpu_percent=111.0 mean_prove_cpu_percent=3.1
GPU RUN DONE: 1 proof(s) made and verified, 15 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=0.641 setup_s=8.408 prove_s=1.275 sp1_verify_s=0.045 peak_rss_bytes=39538688 gpu_server_peak_rss_bytes=12555722752 proof_bytes=1272703 public_values_bytes=134 vkey=0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82 requests=1
RUN proof=smallest label=m12-smallest cpus=all cpu_list=all cpus_allowed=112 cpu_quota=53.76 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
SAMPLES proof=smallest prover=cuda samples=3 gpu_mem_mib=13167 gpu_util_percent=1 gpu_server_rss_kib=12232208 prove_rss_kib=39780
SERVER-ENV proof=smallest RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
VERIFIED
DONE run m12-smallest
== 2026-11-28T14:01:29Z the control (item 4): the programs of M9 and M10, the released server
== 2026-11-28T14:01:29Z run control-gpt2: gpt2 16x16, the released GPU server (sha256 4043fe250c471515e144f4ae722b7ea3afd9bdc257609d3bcd9fea6247f74537) --skip-smallest
AFFINITY proof=16x16 gpu_server_children: sp1-native-runn=0-111
AFFINITY proof=16x16 prove=0-111 gpu_server=0-111
CONTAINER proof=16x16 samples=90 mean_cpus=15.17 periods=4563 throttled_periods=5 throttled_s=1.297
CPU proof=16x16 samples=90 mean_cpu_busy_percent=13.7 mean_gpu_server_cpu_percent=1514.1 mean_prove_cpu_percent=0.4
GPU RUN DONE: 1 proof(s) made and verified, 461 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=not-counted gas=not-counted client_s=0.626 setup_s=8.564 prove_s=448.967 sp1_verify_s=0.047 peak_rss_bytes=452206592 gpu_server_peak_rss_bytes=27944124416 proof_bytes=1272787 public_values_bytes=218 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
RUN proof=16x16 label=control-gpt2 cpus=all cpu_list=all cpus_allowed=112 cpu_quota=53.76 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
SAMPLES proof=16x16 prover=cuda samples=91 gpu_mem_mib=27315 gpu_util_percent=100 gpu_server_rss_kib=26436396 prove_rss_kib=304580
SERVER-ENV proof=16x16 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
VERIFIED
DONE run control-gpt2
GATE: the control of GPT-2 124M took 448.967 s; the gate is 440 s
```


The machine's list of the proofs, `results/proofs.txt`: the label of the run, the model, the request, the GPU server, the proof file, its size and SHA-256.

```
m12-smallest gpt2 smallest released work/zkvm-inference/out/m12/gpt2/gpu-smallest-20261128T140114Z.proof 1272703 661be7a74057043f160d0af1232defc2c4311d82bd6cb2fe4470910a08183f40
control-gpt2 gpt2 16x16 released work/baseline/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T140130Z.proof 1272787 85a2abdc8e543431502eae1c08330cc07e9708e3343e298080f3427435ed2aab
```


What ended, in order, with the seconds since the script started (`results/DONE.txt`):

```
2026-11-28T13:59:03Z 163 setup-new
2026-11-28T14:00:44Z 264 setup-old
2026-11-28T14:01:14Z 294 hints
2026-11-28T14:01:14Z 294 server-not-built
2026-11-28T14:01:29Z 309 run m12-smallest
2026-11-28T14:09:11Z 771 run control-gpt2
```


The script's last line, from the copy of the log that the laptop took afterwards:

```
M12 ALL STOPPED: the control of GPT-2 124M took 448.967 s, more than the 440 s of the gate: nothing more is made on this machine (2026-11-28T14:09:11Z, 771 s)
```


### 4. The shards of each proof

`model/m5_proof.py --chunks` on the output of each proving command of the machine.

```
== the shards of each proof's execution, from the lines `tracing chunk at clk range` of its output (ranges measured; counts, means and shares derived). A band is 2 million units of SP1's clock wide; bands with fewer than 1 % of the shards are left out
  gpu-16x16-20261128T140130Z: GPT-2 124M, 16 + 16 tokens: 594 shards over 26,772,578,024 units of the clock, one after the other without a gap; the shortest 2,526,024, the longest 64,533,160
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
```


### 5. The permit of the GPU server while each proof was made

`model/m5_proof.py --permits` on the same files.

```
== the GPU permit of SP1's server while each proof was made, from its lines at level debug (research/evidence/sp1-findings.md, section H15; times measured, sums and shares derived)
  The server has one permit; a proof holds it from before its shard's traces are on the card until the shard is proved. `Proving shard` is printed once the traces are on the card.
  gpu-16x16-20261128T140130Z: 448.702 s from `Proving with mode` to `Destroying key`; 1,451 permits released in it, held 445.0 s in all (99.2 %), free 3.7 s
    no two permits overlapped; the shortest time from a release to the next taking 0.026 ms
    a core shard, with the fixed key: 621 permits, held 295.8 s; before its `Proving shard` 9.3 s of it (3.1 %, over the 621 with such a line)
    a normalize proof: 621 permits, held 122.7 s; before its `Proving shard` 44.0 s of it (35.9 %, over the 621 with such a line)
    a compress proof: 207 permits, held 26.5 s; before its `Proving shard` 2.8 s of it (10.6 %, over the 207 with such a line)
    the set-up of a key: 2 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 56.1 s in all, median 0.020 s, largest 0.131 s
    the permit free: 0.2 s before the first permit; 0.3 s of the 1.7 s after the last core shard's permit, when only recursion proofs were left; 3.3 s between
    the 594 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 1,732.9 s in all, median 2.952 s; core permit held 283.3 s in all, median 0.486 s; between the two permits 1,174.2 s in all, median 1.984 s; normalize permit held 118.1 s in all, median 0.192 s; 7.37 tasks in flight on average
    samples inside that time: 88, with the GPU at 0 % in 0; at those moments the permit was held, before its `Proving shard` in 0; held, after its `Proving shard` in 0; free in 0
```


### 6. Every proof of the machine verified on the laptop, and what the verifiers refuse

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
2c431db0acbec7ca330c8bd1400ecdc08fd21ed9
$ git -C <repo>/out/m12/baseline-clone rev-parse HEAD
69d6616ee1dc97ba6e3f56a92dd45eb7362d6438
$ env -u PROTOC cargo build --release --locked --manifest-path crates/verifier/Cargo.toml 2>&1 | grep -E '^(warning|error|    Finished)'
    Finished `release` profile [optimized] target(s) in 0.28s
$ env -u PROTOC cargo build --release --locked --manifest-path crates/verifier-gemma3/Cargo.toml 2>&1 | grep -E '^(warning|error|    Finished)'
    Finished `release` profile [optimized] target(s) in 0.13s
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
m12-smallest gpt2 smallest released work/zkvm-inference/out/m12/gpt2/gpu-smallest-20261128T140114Z.proof 1272703 661be7a74057043f160d0af1232defc2c4311d82bd6cb2fe4470910a08183f40
control-gpt2 gpt2 16x16 released work/baseline/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T140130Z.proof 1272787 85a2abdc8e543431502eae1c08330cc07e9708e3343e298080f3427435ed2aab

## m12-smallest: gpt2, smallest, the released GPU server
the proof file has the size and the SHA-256 of its line: 1272703 bytes, 661be7a74057043f160d0af1232defc2c4311d82bd6cb2fe4470910a08183f40
the smallest proof, of a synthetic model: verified on the machine, not here

## control-gpt2: gpt2, 16x16, the released GPU server
the proof file has the size and the SHA-256 of its line: 1272787 bytes, 85a2abdc8e543431502eae1c08330cc07e9708e3343e298080f3427435ed2aab
$ (cd BASELINE && scripts/m5-gpu-verify.sh RESULTS/work/baseline/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T140130Z.proof)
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
$ crates/verifier/target/release/intgpt2-verify --proof RESULTS/work/baseline/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T140130Z.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v1
REFUSED program: the proof is about another program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5

M12 PROOFS VERIFIED: 1 proofs of the machine, 11 changed cases refused; 1 smallest proofs of a synthetic model not verified here
```


## Machine 3: the control and both full requests, SP1's released GPU server

The third machine of M12: one NVIDIA L40S (49,140 MiB), two Intel Xeon Gold 6438M with 128 CPUs online, a
container with a quota of 40.96 CPUs, Linux 6.8.0-142, NVIDIA driver 595.91.07. Started with
`bash m12-gpu-all.sh --cap-hours 6 --released-only --skip-batch --skip-executor --skip-new-short --min-cpus 32 --gate-control 470`.
It made the smallest proof, the two controls, the two full requests with SP1's released GPU server, and the
two serving runs.

### 7. The files of the machine

The machine ran `scripts/m12-gpu-all.sh` from the bundle that `scripts/m12-bundle.sh` made at commit
`2c431db0acbec7ca330c8bd1400ecdc08fd21ed9`, and packed its results into one archive after every step, which the laptop copied each time and
held to the SHA-256 that the machine wrote beside it. Not tracked, with its SHA-256: the proof files (the list
below, in the runs) and the output of each proving command, compressed with `xz`, which holds SP1's lines at
level debug that the shards and the permits are derived from.

```
7ed306fe541f31e7234532e1c80385042af4cec3a0d8bd08adcd18fd721f560b      399724  work/baseline/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T143832Z.prove.txt.xz
83049d0e0482d929cb449f2f07a894ae716ff99f00138705193d40555746b394     1166804  work/baseline/zkvm-inference/out/m12/gemma3/gpu-16x16-20261128T144552Z.prove.txt.xz
6783afcb4b31ca3c8c0f1a38c05f6f227ac3ed77557aae9c62731bb23c0a9371     2576548  work/zkvm-inference/out/m12/gpt2/gpu-512x512-20261128T150730Z.prove.txt.xz
64160010886a6ff2b150f9b0cd92deb23ca8cb91b135c1f793c8c13ef67fb856     4232168  work/zkvm-inference/out/m12/gemma3/gpu-512x512-20261128T154927Z.prove.txt.xz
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
two numbers are microseconds of CPU time per period and the period), the two checkouts with their programs built
again and held to the recorded files, and the hints. The patched GPU server was not built: the script ran with
`--released-only`.

```
M12 part B, 2026-11-28T14:33:05Z; the cap: 21600 s
NVIDIA L40S, 49140 MiB, 595.91.07
machine: 128 CPUs online; the quota of the container: 4095999 100000
CPU(s):                                  128
Model name:                              Intel(R) Xeon(R) Gold 6438M
Thread(s) per core:                      2
Core(s) per socket:                      32
Socket(s):                               2
CPU(s) scaling MHz:                      24%
NUMA node(s):                            2
MemTotal:       1056449472 kB
MemAvailable:   798028112 kB
memory.max of the container: 599595679744
/dev/shm: 175112192 KiB
Linux 6.8.0-142-generic x86_64
the container may use 40.96 CPUs; asked for: at least 32
== 2026-11-28T14:33:05Z set-up: the checkout of milestone M12
the bundle's files have their SHA-256 (15 files)
commit of M12: 2c431db0acbec7ca330c8bd1400ecdc08fd21ed9; baseline commit: 69d6616ee1dc97ba6e3f56a92dd45eb7362d6438
rustc 1.99.0 (b940084d7 2026-09-28)
sp1-gpu-server --version: 6.10.0
PROGRAM bytes=206464 sha256=7a0edb4884947c4f130abf306d0d6824838587b7113274ca730d7afe5b2b08ae
IDENTICAL: the program and its verifying key, computed on this machine, are the recorded ones
PROGRAM bytes=223344 sha256=452ebb60747c0d6c26af8822b7df122c86e9073560834ae8d6f6898621e420db
IDENTICAL: the second program and its verifying key, computed on this machine, are the recorded ones
SET UP. Next: scripts/m5-gpu-run.sh
the released GPU server: 263979648 bytes, sha256 4043fe250c471515e144f4ae722b7ea3afd9bdc257609d3bcd9fea6247f74537
DONE setup-new
== 2026-11-28T14:35:41Z set-up: the baseline checkout and the patched GPU server, side by side
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
IDENTICAL: the program and its verifying key, computed on this machine, are the recorded ones
PROGRAM bytes=218040 sha256=186a2761088478185817a846cc39c687b6b23c17bfcc4ddb66506af92a96ff63
IDENTICAL: the second program and its verifying key, computed on this machine, are the recorded ones
SET UP. Next: scripts/m5-gpu-run.sh
DONE setup-old
    Finished `release` profile [optimized] target(s) in 6.04s
    Finished `release` profile [optimized] target(s) in 5.63s
intgpt2 witness: 9 positions, 40 threads, 0.00 s (weights file read before the clock started; writing BASELINE/out/m12/gpt2/requests/smallest.hints.bin included)
intgpt2 witness: 9 positions, 40 threads, 0.00 s (weights file read before the clock started; writing out/m12/gpt2/requests/smallest.hints.bin included)
intgpt2 witness: 9 positions, 40 threads, 0.00 s (weights file read before the clock started; writing BASELINE/out/m12/gemma3/requests/smallest.hints.bin included)
intgpt2 witness: 9 positions, 40 threads, 0.00 s (weights file read before the clock started; writing out/m12/gemma3/requests/smallest.hints.bin included)
IDENTICAL: the hints made here are those of the laptop's lines, for every run
DONE hints
the patched GPU server was not built: item 1's runs are left out
DONE server-not-built
```


### 9. The runs

The rest of the machine's log, in the form of the record of the exit test, section 9: each run starts with a
line `== TIME run LABEL: MODEL REQUEST, the SERVER GPU server (sha256 ...)` and ends with `DONE run LABEL` once
its proof was made and verified on the machine; `RESULT prove` has the proving time (`prove_s`).
`model/m12_proofs.py` reads this section.

```
== 2026-11-28T14:38:16Z the smallest proof
== 2026-11-28T14:38:16Z run m12-smallest: gpt2 smallest, the released GPU server (sha256 4043fe250c471515e144f4ae722b7ea3afd9bdc257609d3bcd9fea6247f74537)
AFFINITY proof=smallest prove=0-127 gpu_server=0-127
CONTAINER proof=smallest samples=2 mean_cpus=1.11 periods=102 throttled_periods=0 throttled_s=0.000
CPU proof=smallest samples=2 mean_cpu_busy_percent=1.2 mean_gpu_server_cpu_percent=60.8 mean_prove_cpu_percent=6.2
GPU RUN DONE: 1 proof(s) made and verified, 16 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=1.095 setup_s=10.996 prove_s=1.606 sp1_verify_s=0.074 peak_rss_bytes=39915520 gpu_server_peak_rss_bytes=12555542528 proof_bytes=1272703 public_values_bytes=134 vkey=0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82 requests=1
RUN proof=smallest label=m12-smallest cpus=all cpu_list=all cpus_allowed=128 cpu_quota=40.96 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
SAMPLES proof=smallest prover=cuda samples=3 gpu_mem_mib=3541 gpu_util_percent=0 gpu_server_rss_kib=11202204 prove_rss_kib=39208
SERVER-ENV proof=smallest RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
VERIFIED
DONE run m12-smallest
== 2026-11-28T14:38:32Z the control (item 4): the programs of M9 and M10, the released server
== 2026-11-28T14:38:32Z run control-gpt2: gpt2 16x16, the released GPU server (sha256 4043fe250c471515e144f4ae722b7ea3afd9bdc257609d3bcd9fea6247f74537) --skip-smallest
AFFINITY proof=16x16 gpu_server_children: sp1-native-runn=0-127
AFFINITY proof=16x16 prove=0-127 gpu_server=0-127
CONTAINER proof=16x16 samples=85 mean_cpus=14.85 periods=4318 throttled_periods=24 throttled_s=3.825
CPU proof=16x16 samples=85 mean_cpu_busy_percent=13.7 mean_gpu_server_cpu_percent=1480.5 mean_prove_cpu_percent=0.4
GPU RUN DONE: 1 proof(s) made and verified, 437 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=not-counted gas=not-counted client_s=0.661 setup_s=10.782 prove_s=423.634 sp1_verify_s=0.076 peak_rss_bytes=453160960 gpu_server_peak_rss_bytes=28667633664 proof_bytes=1272787 public_values_bytes=218 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
RUN proof=16x16 label=control-gpt2 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=40.96 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
SAMPLES proof=16x16 prover=cuda samples=86 gpu_mem_mib=27315 gpu_util_percent=100 gpu_server_rss_kib=25805504 prove_rss_kib=304668
SERVER-ENV proof=16x16 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
VERIFIED
DONE run control-gpt2
GATE: the control of GPT-2 124M took 423.634 s; the gate is 470 s
== 2026-11-28T14:45:52Z run control-gemma3: gemma3 16x16, the released GPU server (sha256 4043fe250c471515e144f4ae722b7ea3afd9bdc257609d3bcd9fea6247f74537) --skip-smallest
AFFINITY proof=16x16 gpu_server_children: sp1-native-runn=0-127
AFFINITY proof=16x16 prove=0-127 gpu_server=0-127
CONTAINER proof=16x16 samples=254 mean_cpus=12.56 periods=12909 throttled_periods=25 throttled_s=5.502
CPU proof=16x16 samples=254 mean_cpu_busy_percent=11.2 mean_gpu_server_cpu_percent=1253.3 mean_prove_cpu_percent=0.4
GPU RUN DONE: 1 proof(s) made and verified, 1297 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=273120524 hints_bytes=35213824 cycles=not-counted gas=not-counted client_s=0.667 setup_s=10.759 prove_s=1278.247 sp1_verify_s=0.074 peak_rss_bytes=927186944 gpu_server_peak_rss_bytes=29596368896 proof_bytes=1272789 public_values_bytes=220 vkey=0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181
RUN proof=16x16 label=control-gemma3 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=40.96 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
SAMPLES proof=16x16 prover=cuda samples=255 gpu_mem_mib=27283 gpu_util_percent=100 gpu_server_rss_kib=26754232 prove_rss_kib=735624
SERVER-ENV proof=16x16 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
VERIFIED
DONE run control-gemma3
CONTROL prove_s gpt2=423.634 gemma3=1278.247
== 2026-11-28T15:07:29Z the programs of M12 on 16 + 16 tokens, the released server
left out (--skip-new-short); for the estimates: the control's times, gpt2=423.634 gemma3=1278.247
DONE skipped new-gpt2 new-gemma3
BETTER server: released (16 + 16 tokens, both models: released 423.634 + 1278.247 s, patched none + none s)
DONE better released
== 2026-11-28T15:07:29Z a batch of eight requests of 16 + 16 tokens in one proof (item 2), the released server
batch of 8, gpt2: left out (--skip-batch)
DONE skipped batch8-gpt2
batch of 8, gemma3: left out (--skip-batch)
DONE skipped batch8-gemma3
== 2026-11-28T15:07:29Z the executor: two requests of 512 + 512 tokens of the second model
left out (--skip-executor)
DONE skipped executor-gemma3-2x512x512
== 2026-11-28T15:07:29Z the full request of 512 + 512 tokens, the released server
full request, gpt2: 2150 s estimated, 3095 s needed, 19536 s left
== 2026-11-28T15:07:29Z run full-gpt2: gpt2 512x512, the released GPU server (sha256 4043fe250c471515e144f4ae722b7ea3afd9bdc257609d3bcd9fea6247f74537) --skip-smallest
AFFINITY proof=512x512 gpu_server_children: sp1-native-runn=0-127
AFFINITY proof=512x512 prove=0-127 gpu_server=0-127
CONTAINER proof=512x512 samples=494 mean_cpus=13.61 periods=25103 throttled_periods=85 throttled_s=11.722
CPU proof=512x512 samples=494 mean_cpu_busy_percent=12.1 mean_gpu_server_cpu_percent=1355.8 mean_prove_cpu_percent=1.5
GPU RUN DONE: 1 proof(s) made and verified, 2516 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=512 reply=512 weights_bytes=128057104 hints_bytes=782698496 cycles=not-counted gas=not-counted client_s=0.683 setup_s=10.652 prove_s=2466.357 sp1_verify_s=0.057 peak_rss_bytes=2025115648 gpu_server_peak_rss_bytes=32781357056 proof_bytes=1276763 public_values_bytes=4194 vkey=0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82 requests=1
RUN proof=512x512 label=full-gpt2 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=40.96 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
SAMPLES proof=512x512 prover=cuda samples=495 gpu_mem_mib=27347 gpu_util_percent=100 gpu_server_rss_kib=31230852 prove_rss_kib=1818048
SERVER-ENV proof=512x512 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
VERIFIED
DONE run full-gpt2
full request, gemma3: 5341 s estimated, 7243 s needed, 17019 s left
== 2026-11-28T15:49:26Z run full-gemma3: gemma3 512x512, the released GPU server (sha256 4043fe250c471515e144f4ae722b7ea3afd9bdc257609d3bcd9fea6247f74537) --skip-smallest
AFFINITY proof=512x512 gpu_server_children: sp1-native-runn=0-127
AFFINITY proof=512x512 prove=0-127 gpu_server=0-127
CONTAINER proof=512x512 samples=870 mean_cpus=12.86 periods=44212 throttled_periods=96 throttled_s=15.338
CPU proof=512x512 samples=870 mean_cpu_busy_percent=11.8 mean_gpu_server_cpu_percent=1280.7 mean_prove_cpu_percent=1.7
GPU RUN DONE: 1 proof(s) made and verified, 4427 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=512 reply=512 weights_bytes=273120524 hints_bytes=1273118720 cycles=not-counted gas=not-counted client_s=0.788 setup_s=10.564 prove_s=4340.115 sp1_verify_s=0.064 peak_rss_bytes=3436519424 gpu_server_peak_rss_bytes=47461855232 proof_bytes=1276765 public_values_bytes=4196 vkey=0x006ff692da2f58b3aa0599fff3a8b2e7a315734b055e694649bb6ab498cf61e3 requests=1
RUN proof=512x512 label=full-gemma3 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=40.96 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
SAMPLES proof=512x512 prover=cuda samples=871 gpu_mem_mib=27347 gpu_util_percent=100 gpu_server_rss_kib=43964344 prove_rss_kib=3337412
SERVER-ENV proof=512x512 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
VERIFIED
DONE run full-gemma3
== 2026-11-28T17:03:15Z serving both models with vLLM
SUMMARY single n=16 runs=5 mean_wall_s=0.0189 min_wall_s=0.0173 max_wall_s=0.0249
RESULT full-load n=64 max_num_seqs=1024 run=1 requests=16384 reply_tokens=1048576 wall_s=22.378 reply_tokens_per_s=46857.3 gpu_s_per_reply=1.3659e-03
RESULT full-load n=64 max_num_seqs=1024 run=2 requests=16384 reply_tokens=1048576 wall_s=22.314 reply_tokens_per_s=46992.5 gpu_s_per_reply=1.3619e-03
RESULT full-load n=64 max_num_seqs=1024 run=3 requests=16384 reply_tokens=1048576 wall_s=22.300 reply_tokens_per_s=47020.8 gpu_s_per_reply=1.3611e-03
SUMMARY full-load n=64 max_num_seqs=1024 runs=3 requests=16384 mean_wall_s=22.331 min_wall_s=22.300 max_wall_s=22.378 mean_gpu_s_per_reply=1.3630e-03
SUMMARY single n=64 runs=5 mean_wall_s=0.0655 min_wall_s=0.0644 max_wall_s=0.0690
RESULT full-load n=512 max_num_seqs=1024 run=1 requests=8192 reply_tokens=4194304 wall_s=216.591 reply_tokens_per_s=19365.1 gpu_s_per_reply=2.6439e-02
RESULT full-load n=512 max_num_seqs=1024 run=2 requests=8192 reply_tokens=4194304 wall_s=216.611 reply_tokens_per_s=19363.3 gpu_s_per_reply=2.6442e-02
RESULT full-load n=512 max_num_seqs=1024 run=3 requests=8192 reply_tokens=4194304 wall_s=217.068 reply_tokens_per_s=19322.5 gpu_s_per_reply=2.6498e-02
SUMMARY full-load n=512 max_num_seqs=1024 runs=3 requests=8192 mean_wall_s=216.757 min_wall_s=216.591 max_wall_s=217.068 mean_gpu_s_per_reply=2.6460e-02
SUMMARY single n=512 runs=5 mean_wall_s=0.5461 min_wall_s=0.5434 max_wall_s=0.5496
ALL DONE 2026-11-28T17:25:53Z
DONE serve-gpt2
SUMMARY single n=512 runs=5 mean_wall_s=1.0392 min_wall_s=1.0177 max_wall_s=1.1087
RESULT full-load n=16 max_num_seqs=1024 run=1 requests=65536 reply_tokens=1048576 wall_s=38.614 reply_tokens_per_s=27155.3 gpu_s_per_reply=5.8920e-04
RESULT full-load n=16 max_num_seqs=1024 run=2 requests=65536 reply_tokens=1048576 wall_s=39.215 reply_tokens_per_s=26739.4 gpu_s_per_reply=5.9837e-04
RESULT full-load n=16 max_num_seqs=1024 run=3 requests=65536 reply_tokens=1048576 wall_s=39.911 reply_tokens_per_s=26273.0 gpu_s_per_reply=6.0899e-04
SUMMARY full-load n=16 max_num_seqs=1024 runs=3 requests=65536 mean_wall_s=39.247 min_wall_s=38.614 max_wall_s=39.911 mean_gpu_s_per_reply=5.9885e-04
SUMMARY single n=16 runs=5 mean_wall_s=0.0302 min_wall_s=0.0295 max_wall_s=0.0330
RESULT full-load n=512 max_num_seqs=1024 run=1 requests=8192 reply_tokens=4194304 wall_s=344.101 reply_tokens_per_s=12189.2 gpu_s_per_reply=4.2004e-02
RESULT full-load n=512 max_num_seqs=1024 run=2 requests=8192 reply_tokens=4194304 wall_s=345.303 reply_tokens_per_s=12146.7 gpu_s_per_reply=4.2151e-02
RESULT full-load n=512 max_num_seqs=1024 run=3 requests=8192 reply_tokens=4194304 wall_s=344.542 reply_tokens_per_s=12173.6 gpu_s_per_reply=4.2058e-02
SUMMARY full-load n=512 max_num_seqs=1024 runs=3 requests=8192 mean_wall_s=344.649 min_wall_s=344.101 max_wall_s=345.303 mean_gpu_s_per_reply=4.2071e-02
SUMMARY single n=512 runs=5 mean_wall_s=1.0342 min_wall_s=1.0307 max_wall_s=1.0442
ALL DONE 2026-11-28T17:53:26Z
DONE serve-gemma3
== 2026-11-28T17:53:27Z what was done
2026-11-28T14:35:41Z 156 setup-new
2026-11-28T14:37:32Z 267 setup-old
2026-11-28T14:38:16Z 311 hints
2026-11-28T14:38:16Z 311 server-not-built
2026-11-28T14:38:32Z 327 run m12-smallest
2026-11-28T14:45:49Z 764 run control-gpt2
2026-11-28T15:07:29Z 2064 run control-gemma3
2026-11-28T15:07:29Z 2064 skipped new-gpt2 new-gemma3
2026-11-28T15:07:29Z 2064 better released
2026-11-28T15:07:29Z 2064 skipped batch8-gpt2
2026-11-28T15:07:29Z 2064 skipped batch8-gemma3
2026-11-28T15:07:29Z 2064 skipped executor-gemma3-2x512x512
2026-11-28T15:49:26Z 4581 run full-gpt2
2026-11-28T17:03:14Z 9009 run full-gemma3
2026-11-28T17:25:53Z 10368 serve-gpt2
2026-11-28T17:53:27Z 12022 serve-gemma3
```


The machine's list of the proofs, `results/proofs.txt`: the label of the run, the model, the request, the GPU server, the proof file, its size and SHA-256.

```
m12-smallest gpt2 smallest released work/zkvm-inference/out/m12/gpt2/gpu-smallest-20261128T143816Z.proof 1272703 c58c23ddc466fcb71c1a93b00b5fa809ef6322e00d9d8d4f07aaa9cc893af682
control-gpt2 gpt2 16x16 released work/baseline/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T143832Z.proof 1272787 4b1f5ca91680f512a537c01e7523a412f6ed6e64ea8c04674f4faa1e3758e7ab
control-gemma3 gemma3 16x16 released work/baseline/zkvm-inference/out/m12/gemma3/gpu-16x16-20261128T144552Z.proof 1272789 d2e2d13e671f23a82e8b60ca930e085ade307d64744379d5d26c69377e4cefb2
full-gpt2 gpt2 512x512 released work/zkvm-inference/out/m12/gpt2/gpu-512x512-20261128T150730Z.proof 1276763 9b636aebcd9208aa7aec76850eccae609689b89a5ed6b8aad7bf29b92b2e7e85
full-gemma3 gemma3 512x512 released work/zkvm-inference/out/m12/gemma3/gpu-512x512-20261128T154927Z.proof 1276765 e4ef2bc879fbcaf3aca70e2c137fe5aa87ae9e0d83d37d842488f2160ee3c1c5
```


What ended, in order, with the seconds since the script started (`results/DONE.txt`):

```
2026-11-28T14:35:41Z 156 setup-new
2026-11-28T14:37:32Z 267 setup-old
2026-11-28T14:38:16Z 311 hints
2026-11-28T14:38:16Z 311 server-not-built
2026-11-28T14:38:32Z 327 run m12-smallest
2026-11-28T14:45:49Z 764 run control-gpt2
2026-11-28T15:07:29Z 2064 run control-gemma3
2026-11-28T15:07:29Z 2064 skipped new-gpt2 new-gemma3
2026-11-28T15:07:29Z 2064 better released
2026-11-28T15:07:29Z 2064 skipped batch8-gpt2
2026-11-28T15:07:29Z 2064 skipped batch8-gemma3
2026-11-28T15:07:29Z 2064 skipped executor-gemma3-2x512x512
2026-11-28T15:49:26Z 4581 run full-gpt2
2026-11-28T17:03:14Z 9009 run full-gemma3
2026-11-28T17:25:53Z 10368 serve-gpt2
2026-11-28T17:53:27Z 12022 serve-gemma3
```


The script's last line, from the copy of the log that the laptop took afterwards:

```
M12 ALL DONE: 5 runs ended with a verified proof (2026-11-28T17:53:27Z, 12022 s)
```


### 10. The shards of each proof

`model/m5_proof.py --chunks` on the output of each proving command of the machine.

```
== the shards of each proof's execution, from the lines `tracing chunk at clk range` of its output (ranges measured; counts, means and shares derived). A band is 2 million units of SP1's clock wide; bands with fewer than 1 % of the shards are left out
  gpu-16x16-20261128T144552Z: Gemma 3 270M, 16 + 16 tokens: 1,873 shards over 57,940,666,160 units of the clock, one after the other without a gap; the shortest 738,304, the longest 64,518,720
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
  gpu-512x512-20261128T154927Z: Gemma 3 270M, 512 + 512 tokens: 6,205 shards over 261,350,432,392 units of the clock, one after the other without a gap; the shortest 283,352, the longest 62,849,952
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
  gpu-16x16-20261128T143832Z: GPT-2 124M, 16 + 16 tokens: 594 shards over 26,772,578,024 units of the clock, one after the other without a gap; the shortest 2,526,024, the longest 64,533,160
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
  gpu-512x512-20261128T150730Z: GPT-2 124M, 512 + 512 tokens: 3,507 shards over 159,729,729,480 units of the clock, one after the other without a gap; the shortest 491,296, the longest 62,885,256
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
  gpu-16x16-20261128T144552Z against gpu-16x16-20261128T143832Z: 1,873 shards against 594, 3.153 times, for 2.160 times the cycles and 2.169 times the PGU
  gpu-16x16-20261128T144552Z: the commonest band, 24 to 26 million, holds 132.7 elements per cycle, the band of its longest shards 52.6: 80.2 more per cycle
    one step of the pass over a weight matrix is 19.01 cycles (5,096,535,862 cycles of the regions `weight-pass-*` over 268,042,240 weights, the record of milestone M10): 1,524 more elements a step
    SP1 charges 502 elements for a word of memory first touched in a shard (one row of MemoryLocal at 20, two of Global at 241; asserted from its source, sp1-findings.md, H16): that is 3.04 such words a step
```


### 11. The permit of the GPU server while each proof was made

`model/m5_proof.py --permits` on the same files.

```
== the GPU permit of SP1's server while each proof was made, from its lines at level debug (research/evidence/sp1-findings.md, section H15; times measured, sums and shares derived)
  The server has one permit; a proof holds it from before its shard's traces are on the card until the shard is proved. `Proving shard` is printed once the traces are on the card.
  gpu-16x16-20261128T144552Z: 1,276.894 s from `Proving with mode` to `Destroying key`; 4,508 permits released in it, held 1,269.6 s in all (99.4 %), free 7.3 s
    no two permits overlapped; the shortest time from a release to the next taking 0.032 ms
    a core shard, with the fixed key: 1,931 permits, held 814.8 s; before its `Proving shard` 38.8 s of it (4.8 %, over the 1,931 with such a line)
    a normalize proof: 1,931 permits, held 375.4 s; before its `Proving shard` 141.7 s of it (37.7 %, over the 1,931 with such a line)
    a compress proof: 644 permits, held 79.4 s; before its `Proving shard` 7.8 s of it (9.9 %, over the 644 with such a line)
    the set-up of a key: 2 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 188.3 s in all, median 0.029 s, largest 0.169 s
    the permit free: 0.5 s before the first permit; 0.3 s of the 1.8 s after the last core shard's permit, when only recursion proofs were left; 6.5 s between
    the 1,873 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 4,928.8 s in all, median 2.591 s; core permit held 791.3 s in all, median 0.430 s; between the two permits 3,515.5 s in all, median 1.873 s; normalize permit held 364.8 s in all, median 0.193 s; 7.52 tasks in flight on average
    samples inside that time: 251, with the GPU at 0 % in 1; at those moments the permit was held, before its `Proving shard` in 0; held, after its `Proving shard` in 0; free in 1
  gpu-512x512-20261128T154927Z: no line `Destroying key` in this output; the end is taken as the release of the last permit
  gpu-512x512-20261128T154927Z: 4,335.064 s from `Proving with mode` to `Destroying key`; 15,337 permits released in it, held 4,313.8 s in all (99.5 %), free 21.3 s
    no two permits overlapped; the shortest time from a release to the next taking 0.026 ms
    a core shard, with the fixed key: 6,572 permits, held 2,759.7 s; before its `Proving shard` 127.1 s of it (4.6 %, over the 6,572 with such a line)
    a normalize proof: 6,572 permits, held 1,280.1 s; before its `Proving shard` 477.4 s of it (37.3 %, over the 6,572 with such a line)
    a compress proof: 2,191 permits, held 274.0 s; before its `Proving shard` 26.9 s of it (9.8 %, over the 2,191 with such a line)
    the set-up of a key: 2 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 631.4 s in all, median 0.032 s, largest 0.372 s
    the permit free: 2.4 s before the first permit; 0.1 s of the 2.6 s after the last core shard's permit, when only recursion proofs were left; 18.9 s between
    the 6,205 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 17,100.2 s in all, median 2.739 s; core permit held 2,609.9 s in all, median 0.429 s; between the two permits 10,870.7 s in all, median 1.753 s; normalize permit held 1,211.9 s in all, median 0.192 s; 7.33 tasks in flight on average
    samples inside that time: 853, with the GPU at 0 % in 4; at those moments the permit was held, before its `Proving shard` in 0; held, after its `Proving shard` in 0; free in 4
  gpu-16x16-20261128T143832Z: 423.159 s from `Proving with mode` to `Destroying key`; 1,451 permits released in it, held 418.1 s in all (98.8 %), free 5.1 s
    no two permits overlapped; the shortest time from a release to the next taking 0.026 ms
    a core shard, with the fixed key: 621 permits, held 267.3 s; before its `Proving shard` 6.1 s of it (2.3 %, over the 621 with such a line)
    a normalize proof: 621 permits, held 124.7 s; before its `Proving shard` 48.4 s of it (38.8 %, over the 621 with such a line)
    a compress proof: 207 permits, held 26.0 s; before its `Proving shard` 2.6 s of it (10.0 %, over the 207 with such a line)
    the set-up of a key: 2 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 57.1 s in all, median 0.013 s, largest 0.305 s
    the permit free: 0.3 s before the first permit; 0.2 s of the 1.7 s after the last core shard's permit, when only recursion proofs were left; 4.5 s between
    the 594 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 1,727.1 s in all, median 2.945 s; core permit held 256.4 s in all, median 0.436 s; between the two permits 974.5 s in all, median 1.609 s; normalize permit held 119.9 s in all, median 0.198 s; 7.27 tasks in flight on average
    samples inside that time: 83, with the GPU at 0 % in 1; at those moments the permit was held, before its `Proving shard` in 0; held, after its `Proving shard` in 0; free in 1
  gpu-512x512-20261128T150730Z: no line `Destroying key` in this output; the end is taken as the release of the last permit
  gpu-512x512-20261128T150730Z: 2,463.506 s from `Proving with mode` to `Destroying key`; 8,628 permits released in it, held 2,450.8 s in all (99.5 %), free 12.7 s
    no two permits overlapped; the shortest time from a release to the next taking 0.028 ms
    a core shard, with the fixed key: 3,697 permits, held 1,561.8 s; before its `Proving shard` 64.6 s of it (4.1 %, over the 3,697 with such a line)
    a normalize proof: 3,697 permits, held 732.8 s; before its `Proving shard` 276.9 s of it (37.8 %, over the 3,697 with such a line)
    a compress proof: 1,232 permits, held 156.2 s; before its `Proving shard` 16.0 s of it (10.3 %, over the 1,232 with such a line)
    the set-up of a key: 2 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 357.6 s in all, median 0.027 s, largest 0.153 s
    the permit free: 1.7 s before the first permit; 0.2 s of the 2.2 s after the last core shard's permit, when only recursion proofs were left; 10.9 s between
    the 3,507 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 9,865.9 s in all, median 2.814 s; core permit held 1,483.7 s in all, median 0.431 s; between the two permits 6,101.1 s in all, median 1.733 s; normalize permit held 697.8 s in all, median 0.195 s; 7.37 tasks in flight on average
    samples inside that time: 485, with the GPU at 0 % in 3; at those moments the permit was held, before its `Proving shard` in 0; held, after its `Proving shard` in 0; free in 3
```


### 12. Every proof of the machine verified on the laptop, and what the verifiers refuse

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
2c431db0acbec7ca330c8bd1400ecdc08fd21ed9
$ git -C <repo>/out/m12/baseline-clone rev-parse HEAD
69d6616ee1dc97ba6e3f56a92dd45eb7362d6438
$ env -u PROTOC cargo build --release --locked --manifest-path crates/verifier/Cargo.toml 2>&1 | grep -E '^(warning|error|    Finished)'
    Finished `release` profile [optimized] target(s) in 0.59s
$ env -u PROTOC cargo build --release --locked --manifest-path crates/verifier-gemma3/Cargo.toml 2>&1 | grep -E '^(warning|error|    Finished)'
    Finished `release` profile [optimized] target(s) in 0.13s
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
m12-smallest gpt2 smallest released work/zkvm-inference/out/m12/gpt2/gpu-smallest-20261128T143816Z.proof 1272703 c58c23ddc466fcb71c1a93b00b5fa809ef6322e00d9d8d4f07aaa9cc893af682
control-gpt2 gpt2 16x16 released work/baseline/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T143832Z.proof 1272787 4b1f5ca91680f512a537c01e7523a412f6ed6e64ea8c04674f4faa1e3758e7ab
control-gemma3 gemma3 16x16 released work/baseline/zkvm-inference/out/m12/gemma3/gpu-16x16-20261128T144552Z.proof 1272789 d2e2d13e671f23a82e8b60ca930e085ade307d64744379d5d26c69377e4cefb2
full-gpt2 gpt2 512x512 released work/zkvm-inference/out/m12/gpt2/gpu-512x512-20261128T150730Z.proof 1276763 9b636aebcd9208aa7aec76850eccae609689b89a5ed6b8aad7bf29b92b2e7e85
full-gemma3 gemma3 512x512 released work/zkvm-inference/out/m12/gemma3/gpu-512x512-20261128T154927Z.proof 1276765 e4ef2bc879fbcaf3aca70e2c137fe5aa87ae9e0d83d37d842488f2160ee3c1c5

## m12-smallest: gpt2, smallest, the released GPU server
the proof file has the size and the SHA-256 of its line: 1272703 bytes, c58c23ddc466fcb71c1a93b00b5fa809ef6322e00d9d8d4f07aaa9cc893af682
the smallest proof, of a synthetic model: verified on the machine, not here

## control-gpt2: gpt2, 16x16, the released GPU server
the proof file has the size and the SHA-256 of its line: 1272787 bytes, 4b1f5ca91680f512a537c01e7523a412f6ed6e64ea8c04674f4faa1e3758e7ab
$ (cd BASELINE && scripts/m5-gpu-verify.sh RESULTS/work/baseline/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T143832Z.proof)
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
$ crates/verifier/target/release/intgpt2-verify --proof RESULTS/work/baseline/zkvm-inference/out/m12/gpt2/gpu-16x16-20261128T143832Z.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v1
REFUSED program: the proof is about another program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5

## control-gemma3: gemma3, 16x16, the released GPU server
the proof file has the size and the SHA-256 of its line: 1272789 bytes, d2e2d13e671f23a82e8b60ca930e085ade307d64744379d5d26c69377e4cefb2
$ (cd BASELINE && scripts/m5-gpu-verify.sh --model gemma3 RESULTS/work/baseline/zkvm-inference/out/m12/gemma3/gpu-16x16-20261128T144552Z.proof)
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
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof RESULTS/work/baseline/zkvm-inference/out/m12/gemma3/gpu-16x16-20261128T144552Z.proof --request tests/requests/gemma3-16x16.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED program: the proof is about another program: verifying key hash 0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181

## full-gpt2: gpt2, 512x512, the released GPU server
the proof file has the size and the SHA-256 of its line: 1276763 bytes, 9b636aebcd9208aa7aec76850eccae609689b89a5ed6b8aad7bf29b92b2e7e85
$ scripts/m5-gpu-verify.sh RESULTS/work/zkvm-inference/out/m12/gpt2/gpu-512x512-20261128T150730Z.proof tests/requests/gpt2-512x512.txt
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

## full-gemma3: gemma3, 512x512, the released GPU server
the proof file has the size and the SHA-256 of its line: 1276765 bytes, e4ef2bc879fbcaf3aca70e2c137fe5aa87ae9e0d83d37d842488f2160ee3c1c5
$ scripts/m5-gpu-verify.sh --model gemma3 RESULTS/work/zkvm-inference/out/m12/gemma3/gpu-512x512-20261128T154927Z.proof tests/requests/gemma3-512x512.txt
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

M12 PROOFS VERIFIED: 4 proofs of the machine, 42 changed cases refused; 1 smallest proofs of a synthetic model not verified here
```


### 13. The serving run of GPT-2 124M on the same machine

vLLM 0.11.0, the method of `research/runs/serving-time.md`, by `scripts/serve-gpt2-gpu.sh`, after the proofs, with SP1's GPU server stopped. `model/serving.py` reads the lines `RESULT`.

```
start 2026-11-28T17:03:15Z
NVIDIA L40S, 49140 MiB, 595.91.07
128
MemTotal:       1056449472 kB
huggingface_hub                          0.36.2
tokenizers                               0.22.2
torch                                    2.8.0
transformers                             4.57.6
triton                                   3.4.0
vllm                                     0.11.0
248dfc3911869ec493c76e65bf2fcf7f615828b0254c12b473182f0f81d3a707  /root/.cache/huggingface/hub/models--openai-community--gpt2/snapshots/607a30d783dfa663caf39e06633721c8d4cfcd7e/model.safetensors
setup done 2026-11-28T17:06:04Z
start 2026-11-28T17:06:04Z
248dfc3911869ec493c76e65bf2fcf7f615828b0254c12b473182f0f81d3a707  /root/.cache/huggingface/hub/models--openai-community--gpt2/snapshots/607a30d783dfa663caf39e06633721c8d4cfcd7e/model.safetensors
=== max_num_seqs 256, 17:06:04Z
VERSIONS python=3.12.3 vllm=0.11.0 torch=2.8.0+cu128 cuda=12.8
RESULT full-load n=16 max_num_seqs=256 run=1 requests=65536 reply_tokens=1048576 wall_s=24.960 reply_tokens_per_s=42009.9 gpu_s_per_reply=3.8086e-04
RESULT full-load n=16 max_num_seqs=256 run=2 requests=65536 reply_tokens=1048576 wall_s=25.533 reply_tokens_per_s=41066.8 gpu_s_per_reply=3.8961e-04
RESULT full-load n=16 max_num_seqs=256 run=3 requests=65536 reply_tokens=1048576 wall_s=25.523 reply_tokens_per_s=41084.0 gpu_s_per_reply=3.8945e-04
SUMMARY full-load n=16 max_num_seqs=256 runs=3 requests=65536 mean_wall_s=25.339 min_wall_s=24.960 max_wall_s=25.533 mean_gpu_s_per_reply=3.8664e-04
SUMMARY single n=16 runs=5 mean_wall_s=0.0191 min_wall_s=0.0168 max_wall_s=0.0275
RESULT full-load n=64 max_num_seqs=256 run=1 requests=16384 reply_tokens=1048576 wall_s=23.830 reply_tokens_per_s=44003.1 gpu_s_per_reply=1.4544e-03
RESULT full-load n=64 max_num_seqs=256 run=2 requests=16384 reply_tokens=1048576 wall_s=24.187 reply_tokens_per_s=43353.7 gpu_s_per_reply=1.4762e-03
RESULT full-load n=64 max_num_seqs=256 run=3 requests=16384 reply_tokens=1048576 wall_s=23.753 reply_tokens_per_s=44144.9 gpu_s_per_reply=1.4498e-03
SUMMARY full-load n=64 max_num_seqs=256 runs=3 requests=16384 mean_wall_s=23.923 min_wall_s=23.753 max_wall_s=24.187 mean_gpu_s_per_reply=1.4601e-03
SUMMARY single n=64 runs=5 mean_wall_s=0.0644 min_wall_s=0.0631 max_wall_s=0.0694
RESULT full-load n=512 max_num_seqs=256 run=1 requests=2048 reply_tokens=1048576 wall_s=55.539 reply_tokens_per_s=18880.0 gpu_s_per_reply=2.7119e-02
RESULT full-load n=512 max_num_seqs=256 run=2 requests=2048 reply_tokens=1048576 wall_s=55.694 reply_tokens_per_s=18827.5 gpu_s_per_reply=2.7194e-02
RESULT full-load n=512 max_num_seqs=256 run=3 requests=2048 reply_tokens=1048576 wall_s=55.809 reply_tokens_per_s=18788.8 gpu_s_per_reply=2.7250e-02
SUMMARY full-load n=512 max_num_seqs=256 runs=3 requests=2048 mean_wall_s=55.681 min_wall_s=55.539 max_wall_s=55.809 mean_gpu_s_per_reply=2.7188e-02
SUMMARY single n=512 runs=5 mean_wall_s=0.5358 min_wall_s=0.5333 max_wall_s=0.5407
SERVE DONE
=== max_num_seqs 1024, 17:11:55Z
VERSIONS python=3.12.3 vllm=0.11.0 torch=2.8.0+cu128 cuda=12.8
RESULT full-load n=16 max_num_seqs=1024 run=1 requests=65536 reply_tokens=1048576 wall_s=23.813 reply_tokens_per_s=44034.4 gpu_s_per_reply=3.6335e-04
RESULT full-load n=16 max_num_seqs=1024 run=2 requests=65536 reply_tokens=1048576 wall_s=24.615 reply_tokens_per_s=42599.0 gpu_s_per_reply=3.7560e-04
RESULT full-load n=16 max_num_seqs=1024 run=3 requests=65536 reply_tokens=1048576 wall_s=24.208 reply_tokens_per_s=43315.5 gpu_s_per_reply=3.6938e-04
SUMMARY full-load n=16 max_num_seqs=1024 runs=3 requests=65536 mean_wall_s=24.212 min_wall_s=23.813 max_wall_s=24.615 mean_gpu_s_per_reply=3.6944e-04
SUMMARY single n=16 runs=5 mean_wall_s=0.0189 min_wall_s=0.0173 max_wall_s=0.0249
RESULT full-load n=64 max_num_seqs=1024 run=1 requests=16384 reply_tokens=1048576 wall_s=22.378 reply_tokens_per_s=46857.3 gpu_s_per_reply=1.3659e-03
RESULT full-load n=64 max_num_seqs=1024 run=2 requests=16384 reply_tokens=1048576 wall_s=22.314 reply_tokens_per_s=46992.5 gpu_s_per_reply=1.3619e-03
RESULT full-load n=64 max_num_seqs=1024 run=3 requests=16384 reply_tokens=1048576 wall_s=22.300 reply_tokens_per_s=47020.8 gpu_s_per_reply=1.3611e-03
SUMMARY full-load n=64 max_num_seqs=1024 runs=3 requests=16384 mean_wall_s=22.331 min_wall_s=22.300 max_wall_s=22.378 mean_gpu_s_per_reply=1.3630e-03
SUMMARY single n=64 runs=5 mean_wall_s=0.0655 min_wall_s=0.0644 max_wall_s=0.0690
RESULT full-load n=512 max_num_seqs=1024 run=1 requests=8192 reply_tokens=4194304 wall_s=216.591 reply_tokens_per_s=19365.1 gpu_s_per_reply=2.6439e-02
RESULT full-load n=512 max_num_seqs=1024 run=2 requests=8192 reply_tokens=4194304 wall_s=216.611 reply_tokens_per_s=19363.3 gpu_s_per_reply=2.6442e-02
RESULT full-load n=512 max_num_seqs=1024 run=3 requests=8192 reply_tokens=4194304 wall_s=217.068 reply_tokens_per_s=19322.5 gpu_s_per_reply=2.6498e-02
SUMMARY full-load n=512 max_num_seqs=1024 runs=3 requests=8192 mean_wall_s=216.757 min_wall_s=216.591 max_wall_s=217.068 mean_gpu_s_per_reply=2.6460e-02
SUMMARY single n=512 runs=5 mean_wall_s=0.5461 min_wall_s=0.5434 max_wall_s=0.5496
SERVE DONE
ALL DONE 2026-11-28T17:25:53Z
```


### 14. The serving run of Gemma 3 270M on the same machine

vLLM 0.11.0, the method of `research/runs/serving-time.md`, by `scripts/serve-gemma3-gpu.sh`, with the model's files copied from the laptop, after the proofs, with SP1's GPU server stopped. `model/serving.py` reads the lines `RESULT`.

```
start 2026-11-28T17:25:54Z
NVIDIA L40S, 49140 MiB, 595.91.07
128
MemTotal:       1056449472 kB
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
setup done 2026-11-28T17:26:02Z
start 2026-11-28T17:26:02Z
abb58eb73aece5163624090d5383c59cbcdb9e9539ec84cb864f74386c4b21d5  BUNDLE/serve-gemma3/gemma3/model.safetensors
=== max_num_seqs 256, 17:26:02Z
VERSIONS python=3.12.3 vllm=0.11.0 torch=2.8.0+cu128 cuda=12.8
CONFIG vocab_size=262144 bos_token_id=2 model_type=gemma3_text
RESULT full-load n=16 max_num_seqs=256 run=1 requests=65536 reply_tokens=1048576 wall_s=40.926 reply_tokens_per_s=25621.1 gpu_s_per_reply=6.2449e-04
RESULT full-load n=16 max_num_seqs=256 run=2 requests=65536 reply_tokens=1048576 wall_s=42.514 reply_tokens_per_s=24664.3 gpu_s_per_reply=6.4871e-04
RESULT full-load n=16 max_num_seqs=256 run=3 requests=65536 reply_tokens=1048576 wall_s=41.335 reply_tokens_per_s=25368.0 gpu_s_per_reply=6.3072e-04
SUMMARY full-load n=16 max_num_seqs=256 runs=3 requests=65536 mean_wall_s=41.592 min_wall_s=40.926 max_wall_s=42.514 mean_gpu_s_per_reply=6.3464e-04
SUMMARY single n=16 runs=5 mean_wall_s=0.0299 min_wall_s=0.0285 max_wall_s=0.0324
RESULT full-load n=512 max_num_seqs=256 run=1 requests=2048 reply_tokens=1048576 wall_s=80.790 reply_tokens_per_s=12979.0 gpu_s_per_reply=3.9448e-02
RESULT full-load n=512 max_num_seqs=256 run=2 requests=2048 reply_tokens=1048576 wall_s=79.760 reply_tokens_per_s=13146.6 gpu_s_per_reply=3.8945e-02
RESULT full-load n=512 max_num_seqs=256 run=3 requests=2048 reply_tokens=1048576 wall_s=79.587 reply_tokens_per_s=13175.3 gpu_s_per_reply=3.8861e-02
SUMMARY full-load n=512 max_num_seqs=256 runs=3 requests=2048 mean_wall_s=80.046 min_wall_s=79.587 max_wall_s=80.790 mean_gpu_s_per_reply=3.9085e-02
SUMMARY single n=512 runs=5 mean_wall_s=1.0392 min_wall_s=1.0177 max_wall_s=1.1087
SERVE DONE
=== max_num_seqs 1024, 17:33:06Z
VERSIONS python=3.12.3 vllm=0.11.0 torch=2.8.0+cu128 cuda=12.8
CONFIG vocab_size=262144 bos_token_id=2 model_type=gemma3_text
RESULT full-load n=16 max_num_seqs=1024 run=1 requests=65536 reply_tokens=1048576 wall_s=38.614 reply_tokens_per_s=27155.3 gpu_s_per_reply=5.8920e-04
RESULT full-load n=16 max_num_seqs=1024 run=2 requests=65536 reply_tokens=1048576 wall_s=39.215 reply_tokens_per_s=26739.4 gpu_s_per_reply=5.9837e-04
RESULT full-load n=16 max_num_seqs=1024 run=3 requests=65536 reply_tokens=1048576 wall_s=39.911 reply_tokens_per_s=26273.0 gpu_s_per_reply=6.0899e-04
SUMMARY full-load n=16 max_num_seqs=1024 runs=3 requests=65536 mean_wall_s=39.247 min_wall_s=38.614 max_wall_s=39.911 mean_gpu_s_per_reply=5.9885e-04
SUMMARY single n=16 runs=5 mean_wall_s=0.0302 min_wall_s=0.0295 max_wall_s=0.0330
RESULT full-load n=512 max_num_seqs=1024 run=1 requests=8192 reply_tokens=4194304 wall_s=344.101 reply_tokens_per_s=12189.2 gpu_s_per_reply=4.2004e-02
RESULT full-load n=512 max_num_seqs=1024 run=2 requests=8192 reply_tokens=4194304 wall_s=345.303 reply_tokens_per_s=12146.7 gpu_s_per_reply=4.2151e-02
RESULT full-load n=512 max_num_seqs=1024 run=3 requests=8192 reply_tokens=4194304 wall_s=344.542 reply_tokens_per_s=12173.6 gpu_s_per_reply=4.2058e-02
SUMMARY full-load n=512 max_num_seqs=1024 runs=3 requests=8192 mean_wall_s=344.649 min_wall_s=344.101 max_wall_s=345.303 mean_gpu_s_per_reply=4.2071e-02
SUMMARY single n=512 runs=5 mean_wall_s=1.0342 min_wall_s=1.0307 max_wall_s=1.0442
SERVE DONE
ALL DONE 2026-11-28T17:53:26Z
```


### 15. The release's two files, the proofs of machine 3 of the full request, in a fresh clone

`scripts/verify-release.sh` in a fresh clone of commit `f76aeee1ed363e469188a0c5f8869bf8be3be0e8`, the commit
that put the SHA-256 of these two proofs into `release/v0.1.0/SHA256SUMS`, with the two files in place under
their release names, so that it downloads nothing: the release does not exist. The files are the proofs of the
runs `full-gpt2` and `full-gemma3` of section 9. Rust's crates were already downloaded. `model/public.py` reads
the times of this section.

```
$ /usr/bin/time -l scripts/verify-release.sh

## The two proof files, in out/release-v0.1.0, against release/v0.1.0/SHA256SUMS
9b636aebcd9208aa7aec76850eccae609689b89a5ed6b8aad7bf29b92b2e7e85  gpt2-124m-512x512.proof  (1276763 bytes) OK
e4ef2bc879fbcaf3aca70e2c137fe5aa87ae9e0d83d37d842488f2160ee3c1c5  gemma3-270m-512x512.proof  (1276765 bytes) OK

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
    Finished `release` profile [optimized] target(s) in 19.83s
       19.86 real        88.86 user         8.80 sys
           710852608  maximum resident set size

## The proof made on the GPU machine, verified here against the recorded model commitment
$ /usr/bin/time -l crates/verifier/target/release/intgpt2-verify --proof out/release-v0.1.0/gpt2-124m-512x512.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a 2>&1 && echo 'exit code 0'
expected program: verifying key hash 0x00367bc866312a25d0d138a577695815130880f4ba811b03f1c12ae7b6dada82, guest file of 206464 bytes with sha256 7a0edb4884947c4f130abf306d0d6824838587b7113274ca730d7afe5b2b08ae, SP1 6.10.0
expected claim: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 512 tokens reply 512 tokens
proof file: 1276763 bytes, sha256 9b636aebcd9208aa7aec76850eccae609689b89a5ed6b8aad7bf29b92b2e7e85
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 4194 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 4162 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f (a test aid)
accepted: request 0 of 1: prompt 512 tokens, reply 512 tokens; reported, not required: the digest of its logits 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f (a test aid)
VERIFIED
        0.36 real         0.06 user         0.01 sys
             8060928  maximum resident set size
             6799720  peak memory footprint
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
    Finished `release` profile [optimized] target(s) in 17.20s
       17.23 real        93.69 user         8.70 sys
           733560832  maximum resident set size

## The proof made on the GPU machine, verified here against the recorded model commitment
$ /usr/bin/time -l crates/verifier-gemma3/target/release/intgpt2-verify --proof out/release-v0.1.0/gemma3-270m-512x512.proof --request tests/requests/gemma3-512x512.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1 2>&1 && echo 'exit code 0'
expected program: verifying key hash 0x006ff692da2f58b3aa0599fff3a8b2e7a315734b055e694649bb6ab498cf61e3, guest file of 223344 bytes with sha256 452ebb60747c0d6c26af8822b7df122c86e9073560834ae8d6f6898621e420db, SP1 6.10.0
expected claim: mode checked commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 512 tokens reply 512 tokens
proof file: 1276765 bytes, sha256 e4ef2bc879fbcaf3aca70e2c137fe5aa87ae9e0d83d37d842488f2160ee3c1c5
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 4196 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 4164 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 3f0fde64b808ca4f77b41a73ed10786e9799db620eecab5652feb64f3cc97d1a (a test aid)
accepted: request 0 of 1: prompt 512 tokens, reply 512 tokens; reported, not required: the digest of its logits 3f0fde64b808ca4f77b41a73ed10786e9799db620eecab5652feb64f3cc97d1a (a test aid)
VERIFIED
        0.36 real         0.06 user         0.01 sys
             8323072  maximum resident set size
             7094680  peak memory footprint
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
       39.51 real       183.33 user        17.99 sys
           733560832  maximum resident set size
                   0  average shared memory size
                   0  average unshared data size
                   0  average unshared stack size
             5903158  page reclaims
               23204  page faults
                   0  swaps
                   0  block input operations
                   0  block output operations
                   0  messages sent
                   0  messages received
                 779  signals received
                9431  voluntary context switches
              273748  involuntary context switches
            76746498  instructions retired
            68631501  cycles elapsed
             3768704  peak memory footprint
```

### 16. `scripts/test-all.sh --quick` in a fresh clone

A clone outside the working copy, at commit `2cb0aea`, the last that changed a script or a test. The steps and
the end of the output (the whole output is kept outside git). Step 1 holds the figures of `README.md` and
`INTEGRATION.md` to the records, this one among them, and step 9 requires every line of
`model/m12_stage2.py --proofs research/runs/M12-full-requests.md` to stand in this record. The same suite had
passed in a fresh clone at commit `04038e7`, before the verifiers' round. The commit after `2cb0aea` changed
documents only; `model/public.py --check`, `model/figures.py --check` and `tests/m5/test_m12_proofs.py` were
run on it in the working copy and passed.

```
$ git clone -q <the working copy of this repository> clone && cd clone && git checkout -q 2cb0aea && git rev-parse HEAD
2cb0aea9f2276ecb26700609c1302864b8a7f956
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
wall time of this script: 461 s
ALL TESTS PASSED
EXIT 0
```

### 17. The figures derived

From sections 3 to 5 and 9 to 14 of this record, with the record of the exit test of M12 and the records of
M7, M9 and M10. `python3 -I model/public.py` derives from the same sections what `README.md` and
`INTEGRATION.md` state, and with `--check` requires each figure to stand there as printed.

```
$ python3 -I model/m12_stage2.py --proofs research/runs/M12-full-requests.md
measured inputs: research/runs/M12-full-requests.md (each machine's log, proofs.txt, the shards and the permits of each proof, the serving runs), research/runs/M12-exit-test.md (the executor runs of its part A and the proofs of its machine), and the records of M7, M9 and M10
== machine 2 of this record
== every run of the machine that ended with a proof verified there (times measured; shards counted and the permit's share derived from SP1's lines; per request and per PGU derived). One proof each.
   run                      model         request   server       prove s  per request  shards  permit held       gas (PGU)  s per 10^9 PGU
   control-gpt2             GPT-2 124M    16x16     released     448.967      448.967     594       99.2 %   4,347,023,801         103.281
   the machine's container: 112 CPUs allowed, a quota of 53.76
   the control, the program before M12 on the request of 16 + 16 tokens with the released GPU server: the same program, request and settings on each machine (times measured; ratios derived, each of two runs)
   GPT-2 124M: 448.967 s here; 426.886 s on the machine of M9, 1.052 times; 567.112 s on the machine of the exit test of M12, 0.792 times; 594 shards
   Gemma 3 270M: no proof of the control on this machine
== machine 3 of this record
== every run of the machine that ended with a proof verified there (times measured; shards counted and the permit's share derived from SP1's lines; per request and per PGU derived). One proof each.
   run                      model         request   server       prove s  per request  shards  permit held       gas (PGU)  s per 10^9 PGU
   control-gpt2             GPT-2 124M    16x16     released     423.634      423.634     594       98.8 %   4,347,023,801          97.454
   control-gemma3           Gemma 3 270M  16x16     released   1,278.247    1,278.247   1,873       99.4 %   9,429,216,220         135.562
   full-gpt2                GPT-2 124M    512x512   released   2,466.357    2,466.357   3,507       99.5 %  21,435,735,219         115.058
   full-gemma3              Gemma 3 270M  512x512   released   4,340.115    4,340.115   6,205       99.5 %  38,160,813,209         113.732
   the machine's container: 128 CPUs allowed, a quota of 40.96
   the machine's script, from its start to its last line: 12,022 s, 3.34 hours, 5 runs with a verified proof, the smallest proof among them (measured; hours derived)
   the control, the program before M12 on the request of 16 + 16 tokens with the released GPU server: the same program, request and settings on each machine (times measured; ratios derived, each of two runs)
   GPT-2 124M: 423.634 s here; 426.886 s on the machine of M9, 0.992 times; 567.112 s on the machine of the exit test of M12, 0.747 times; 594 shards
   Gemma 3 270M: 1,278.247 s here; 1,387.265 s on the machine of M10, 0.921 times; 1,652.159 s on the machine of the exit test of M12, 0.774 times; 1,873 shards
== the full request of 512 + 512 tokens, one request proved alone (times measured; ratios and multiples derived). Beside it the proof of M9 (GPT-2 124M) or M10 (Gemma 3 270M): another program, on another machine
   GPT-2 124M: 2,466.357 s with the released server, 3,507 shards, 115.058 s per 10^9 PGU; 2,484.701 s at M9: 0.993 times
      this machine took 0.992 times as long as that one on the control of 16 + 16 tokens; the earlier proof at that ratio would be 2,466 s here (projected, from one pair of runs), and this proof took 1.000 times that
      shards: 3,548 for the earlier proof, 3,507 for this one: 0.988 times, for 0.992 times the prover gas; the earlier proof took 114.936 s per 10^9 PGU on its machine
      on the machine of the exit test of M12, with the patched server: 3,185.269 s; this proof took 0.774 times that, and the control 0.747 times its control there (two machines; the full requests with two builds of the GPU server)
      served on the same machine: b = 2.6460e-02 GPU-seconds per reply at max_num_seqs 1024, the faster of 256, 1024; multiple of serving cost 9.32 x 10^4
      the earlier proof: b = 3.0962e-02 in its record, multiple 8.02 x 10^4; this machine served 0.855 times as slowly as that serving run's, and the multiple is 1.162 times the earlier one
      two such requests in one run, in the executor: 38,746,818,382 PGU, 19,373,409,191 per request, 1.106 times cheaper; at this proof's seconds per PGU 2,229 s per request (projected: no such proof was made)
   Gemma 3 270M: 4,340.115 s with the released server, 6,205 shards, 113.732 s per 10^9 PGU; 5,254.337 s at M10: 0.826 times
      this machine took 0.921 times as long as that one on the control of 16 + 16 tokens; the earlier proof at that ratio would be 4,841 s here (projected, from one pair of runs), and this proof took 0.896 times that
      shards: 6,858 for the earlier proof, 6,205 for this one: 0.905 times, for 0.990 times the prover gas; the earlier proof took 136.278 s per 10^9 PGU on its machine
      on the machine of the exit test of M12, with the patched server: 5,627.036 s; this proof took 0.771 times that, and the control 0.774 times its control there (two machines; the full requests with two builds of the GPU server)
      served on the same machine: b = 3.9085e-02 GPU-seconds per reply at max_num_seqs 256, the faster of 256, 1024; multiple of serving cost 1.11 x 10^5
      the earlier proof: b = 4.3907e-02 in its record, multiple 1.20 x 10^5; this machine served 0.890 times as slowly as that serving run's, and the multiple is 0.928 times the earlier one
      two such requests in one run, in the executor: 68,027,953,745 PGU, 34,013,976,872 per request, 1.122 times cheaper; at this proof's seconds per PGU 3,868 s per request (projected: no such proof was made)
   the two models on this machine, Gemma 3 270M over GPT-2 124M: 1.760 times the time for 1.780 times the prover gas and 1.769 times the shards (two models, two programs, one machine)
      at M9 and M10: 2.115 times the time for 1.784 times the prover gas and 1.933 times the shards (two machines)
```
