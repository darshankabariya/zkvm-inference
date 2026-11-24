# M8 exit test: transcript

Date: the proofs were made on 24 Nov 2026 (UTC) on a rented GPU machine and recorded here on 24 Nov 2026.
**Result: the exit test of M8 in `plan/BUILD-PLAN.md` is met.** Both proofs were made, because the plan's rule on
funds allowed both, and each was verified on the laptop against the key of the program of milestone M7, with the
changed cases refused. The proving times, the memory, the new multiples of serving cost, the share of samples with
the GPU idle and the CPU use at those times, and SP1's own lines with their times are below, with what the proving
waited for stated as far as they show it (section 9).

**What was proved is the checked guest of milestone M7 on GPT-2 124M**, the program that
`crates/verifier/program.txt` names (202,456 bytes, SHA-256 `c6460347...4a5c`; verifying-key hash
`0x007b46b3...73b5`), on the requests of 16 + 16 tokens (`tests/requests/gpt2-16x16.txt`) and of 512 + 512 tokens,
the full request (`tests/requests/gpt2-512x512.txt`), with SP1 6.10.0's CUDA prover, one compressed proof each,
each made once, after the smallest synthetic proof that every run of `scripts/m5-gpu-run.sh` makes first. These are
measurements of this project's programs, not a benchmark of SP1 or of the card.

| Request | Proving, program of M3 (M5, M6) | Proving, program of M7 (M8) | M7 over M3: proving | cycles | PGU | Multiple of serving cost, M3 and M7 |
|---|---|---|---|---|---|---|
| 16 + 16 tokens | 1048.124 s | 893.255 s | 0.852 | 0.978 | 0.954 | 2.51 x 10^6 and 2.14 x 10^6 |
| 512 + 512 tokens, the full request | 6358.076 s | 4673.533 s | 0.735 | 0.852 | 0.690 | 2.05 x 10^5 and **1.51 x 10^5** |

Proving times are measured, one proof each (M3's in `research/runs/M5-exit-test.md`, part B, and
`research/runs/M6-exit-test.md`); cycles and PGU are those of the records of M3 and M7, from SP1's executor; the
ratios are derived by `python3 -I model/m5_proof.py --m8` and the multiples by `python3 -I model/serving.py --proofs
research/runs/M8-exit-test.md`, from the serving times of `research/runs/serving-time.md` (section 8). Each pair of
proofs was made on a machine with the same hardware, printed by the logs; that it was the same machine the logs
cannot show. The multiples are of one L40S over one L40S, as in `research/runs/serving-time.md`, and not the
benchmark's figure.

**No security claim is made.** `VERIFIED` means that SP1's verifier accepts the proof for the recorded guest
program and that the public values are the claim. A refusal shows that this change was refused, and nothing about
changes that were not tried. `specs/SPEC-0002-checked-matmul.md` is a draft that nobody has reviewed, and the guest
program is unaudited.

**Who ran what.** One session did all of it: it rented the machine on the owner's go-ahead, given in advance for
this milestone (`plan/BUILD-PLAN.md`, M8), ran the commands on it, copied the files off and checked them, gave the
machine back, verified the proofs on the laptop and wrote this record. The rule on funds of the plan allowed both
proofs; the estimate and the funds are not recorded here. **What sections 2 to 5 show cannot be run again without
such a machine**: it is what the files copied off it say. The machine is described by its hardware only. Nothing of
the rental is recorded: no provider, no host, no address, no price.

What the exit test asks for, and where it is shown:

| Asked for | Evidence |
|---|---|
| (1) Each proof made: both, since the rule on funds allowed both | section 3: the `RESULT prove` lines of the proofs of 16 + 16 tokens (893.255 s of proving) and of 512 + 512 tokens (4673.533 s), each verified on the machine (`VERIFIED`) and each made at the first try |
| (2) Verified on the laptop with `scripts/m5-gpu-verify.sh` against the key of M7, and the changed cases refused | section 6: for each proof `VERIFIED`, exit code 0, against `crates/verifier/program.txt`, and `M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED` |
| (3) Proving times, memory and the new multiples recorded | section 3 (the `RESULT prove` lines, with the peak memory of the GPU server), section 4 (GPU memory in the samples), section 8 (rates, ratios and multiples, derived) |
| (4) The share of samples with the GPU at 0 % and the CPU use at those times | section 4 (the samples, each with the CPU columns of M8), section 8 (the shares and averages, derived) |
| (5) SP1's stage times | section 3 (SP1's own lines, with `--log`) and section 8 (the seconds between them, derived) |
| (6) What the proving waited for, as far as these show it, and what is not established | section 9 |
| Beside: the stop rule, a proof of 16 + 16 tokens over 1.2 times the 1048.124 s of M5 | did not fire: 893.255 s is 0.852 times 1048.124 s (section 8) |
| Beside: the readings of the container's CPU quota and throttling | section 5 |
| Beside: the bundle made again at the commit it was made from | section 7: the same 931,624,960 bytes and SHA-256 `904ff62e...b687` |
| Beside: the tests | section 10 |
| Beside: two verifiers, and the round of fixes their reports asked for | section 11 |

| | |
|---|---|
| GPU machine | one NVIDIA L40S, 46,068 MiB, driver 570.211.01, CUDA 12.8; Ubuntu 24.04.5 LTS container, kernel Linux 5.15.0-186, x86-64; two Intel Xeon Platinum 8558, of which 192 logical CPUs are visible; 99G of disk free; 131,072,000 KiB of `/dev/shm`. All printed by the set-up script (section 2): the same as the machines of part B of M5 and of M6 |
| Limits of that container | read from its cgroup files (section 5): `cpu.max` `2304000 100000`, that is at most 2,304,000 microseconds of CPU time in every period of 100,000 microseconds; `cpu.weight` 20; `memory.max` 734,532,730,880 bytes |
| SP1 | release `v6.10.0`, commit `d83ed91`; SP1's GPU server of that release (`sp1-gpu-server --version` in section 2) |
| Guest program | 202,456 bytes, SHA-256 `c6460347...4a5c`; verifying-key hash `0x007b46b3...73b5`; printed on the GPU machine and here, and the same as in `crates/verifier/program.txt` (sections 2, 3 and 6) |
| This Mac | Apple M4 Pro, macOS 15.6.1 (Darwin 24.6.0, arm64), rustc 1.99.0, Python 3.14.7 (section 6) |

How to read it:

- **Recorded at commit `912bd59` (`912bd5984495e6db3a4a800675dc96c609333033`) of branch `m8-gpu-2026-11-24`, in one
  fresh clone.** That commit holds every program, script and test that this record runs; after it, documents were
  changed, the comments at the top of three scripts were made to name the runs of M8, and this file was written;
  no command, program or test changed, but for the first line that `model/m5_proof.py` prints for proofs of the
  program of M7, which the first round of fixes after the verifiers corrected and gave a test (section 11):
  section 8 was run with it. The clone had no downloaded files, no
  Python environment and no build output; what a command needed, the commands above it made. From outside the
  clone came the tools of `README.md`, "Set up", with `protoc` 29.4 from the working copy's `.tools` (the variable
  `PROTOC`), the packages in the caches of cargo and uv, GPT-2's downloaded files (section 7) and the 21 files
  copied off the GPU machine, which section 1 names and which are not tracked.
- **Order.** The commands of sections 1 to 6 ran first, then those of section 7, then the tests of section 10.
  The commands of sections 2 to 5 only read the files of the GPU machine. Section 8 was run on this file once it
  was written, in the working copy, with the programs and scripts of the recorded commit.
- **The files of the GPU machine**: `m5-gpu-setup.txt` (the output of `scripts/m5-gpu-setup.sh`), the logs of the
  two runs of `scripts/m5-gpu-run.sh` (`gpu-run-16x16-20261124T014702Z.log` and
  `gpu-run-512x512-20261124T020332Z.log`, each stamped with the time its run started), for each of the four proofs
  (`smallest` twice, `16x16`, `512x512`) the proof file, the table of samples, and the text output of the proving
  command and of the verifying command; and two files of readings of the container, `cgroup-cpu-stat.txt` and
  `cgroup-limits.txt`, which commands of the session made and no script of the repository (section 5). The set-up
  log is quoted in part (section 2 has the command that cuts it); the logs of the runs, the tables of samples and
  the readings are quoted whole and hold nothing that had to be taken out. The text files of each proof are not
  quoted: every one of their lines is a line of the log of its run (section 1, the last two commands).
- **Terminal codes.** With `--log`, SP1's logger writes colour codes into its lines. Section 3 shows the logs with
  them taken out, by the command it shows; the SHA-256 of section 1 are of the files as they were copied.
- Commands are shown as run from the repository root. `<repo>` stands for the repository root and `<the working copy
  of this repository>` for the checkout that the files were copied from.
- The `RESULT prove` and `SAMPLES` lines are read as in part B of M5 (`research/runs/M5-exit-test.md`, part B, "How
  to read it"). Since M8 each sample has three more columns, the CPU use since the sample before: of the whole
  machine in percent of all its CPUs, from `/proc/stat`, and of SP1's GPU server and of the proving command in
  percent of one CPU, from `/proc/PID/stat` (the header of `scripts/m5-gpu-run.sh`). Inside a container
  `/proc/stat` counts every CPU of the machine, so the machine's column includes the work of other containers on it;
  the two process columns are this run's processes alone. **A sample's CPU columns are the use over the interval
  since the sample before, about 5 s, and its GPU columns what `nvidia-smi` gave at the moment of the sample**: "the
  samples with the GPU at 0 %" below are samples whose GPU reading was 0 %, with the CPU use of the seconds before
  them. The machine's column sums every field of the line `cpu`, `guest` and `guest_nice` among them, which may
  also be counted inside `user` and `nice`, and counts `steal` as busy; the raw counters were not kept, so whether
  those fields were zero is not known. The line `CPU` of each proof in the logs averages an empty cell of
  the server or of the command as 0; the figures of section 8 leave empty cells out.
- **GPU memory and utilisation are samples**, one about every 5 s, as `nvidia-smi` gave them at that moment. A peak
  between two samples is not seen, and utilisation is what `nvidia-smi` reports, not a measurement of how much of
  the card's work was useful.
- **Grades** (defined in `README.md`). *Measured*: a figure that a command in the logs or in this record printed
  about its own run. *Derived*: arithmetic on measured figures, done by `model/m5_proof.py` and `model/serving.py`.
  *Projected*: the rate of a proof applied to a request that was not proved by it.
- The counts of cycles and of gas of the requests are those of the records of M3 and M7 (step 3e), from SP1's
  executor. SP1's provers report neither, and the proofs were made without `--count`.

**What the files do not show, as the session that made the run reports it.** These are not in any file that was
read here, except where a section is named:

- The bundle was made with `scripts/m5-bundle.sh 16x16 512x512` at commit `da059e4`, then the head of this branch,
  and was 931,624,960 bytes with the SHA-256 `904ff62e...b687`; on the machine its SHA-256 was printed again, the
  same, `sha256sum -c SHA256SUMS` passed for every file in it, and its `commit.txt` named `da059e4`. Section 7 makes
  it again from that commit and gets that size and that SHA-256. The plan asks for the bundle of the head commit of
  M7's pull request, `bf2d846`; it was made at `da059e4` instead because the bundle carries the scripts that run on
  the machine, and the CPU columns of the samples, which this exit test asks for, came with `da059e4`. The program is
  the same: `da059e4` changed nothing under `crates/` (`git diff bf2d846 da059e4 -- crates` is empty), the set-up on
  the machine required the guest file of the bundle to be the one of `crates/verifier/program.txt` (section 2), and
  every proof's key is that program's (sections 3 and 6).
- On the machine the runs were started as `scripts/m5-gpu-run.sh 16x16 --log --cap-hours 1` and, after it ended,
  `scripts/m5-gpu-run.sh 512x512 --log --cap-hours 2`. The first line of each log names the request and the cap; it
  does not print the command.
- The machine was rented at 01:16:28Z and given back at 03:25:38Z on 24 Nov 2026. Copying the bundle to it went
  from 01:17:59Z to 01:42:17Z; the set-up then started at 01:42:34Z, the time that `nvidia-smi` printed at its
  start (a line of the set-up log that section 2 leaves out), and had ended with `SET UP` when the session's
  watcher looked at 01:46:41Z. No GitHub token and no history of the repository were on the machine: the bundle
  holds the output of `git archive`, and it was copied over SSH with a key made for this rental and deleted
  afterwards. The machine's own stop
  timer was set to three hours after its container started, and a second timer on the laptop a few minutes after
  that; neither fired. The session's watchers looked every 30 seconds and ended on the last line each script
  prints, `SET UP` and `GPU RUN DONE`; the last of them saw `GPU RUN DONE` at 03:23:23Z, after the line `end` of the
  proof at 03:22:49Z (section 3). The machine was given back at 03:25:38Z, once the files were copied off and their
  SHA-256 compared on both sides; the provider then listed no instance.
- The readings of section 5 were made by commands of the session on the machine: from 02:06:53Z, during the proof of
  512 + 512 tokens, which had started at 02:03:53Z, a loop wrote the time and the counters of
  `/sys/fs/cgroup/cpu.stat` to `cgroup-cpu-stat.txt` once a minute; `cgroup-limits.txt` was read once, after the
  run. The proof of 16 + 16 tokens has no such readings. A first command meant to end the loop with `pkill -f`
  matched its own command line and ended before it did anything; it was run again without it, and the loop ended
  with the machine.

### 1. The clone, and the files of the GPU machine

A fresh clone at the recorded commit, with nothing uncommitted, and the 21 files that were copied off the GPU
machine copied into `out/m8/gpu`, which git ignores. Their SHA-256 below are, file by file, those that the machine
printed for them before they were copied; the session compared the two on each file. The last two commands print
how many lines of the text files of each run's proofs are not lines of the log of that run: none, so the logs hold
them whole.

```
$ git clone -q <the working copy of this repository> clean
$ cd clean
$ git checkout -q m8-gpu-2026-11-24
$ git rev-parse HEAD
912bd5984495e6db3a4a800675dc96c609333033
$ git status --short | wc -l
       0
$ mkdir -p out/m8/gpu && cp <the working copy of this repository>/out/m8/gpu/* out/m8/gpu/ && ls out/m8/gpu
cgroup-cpu-stat.txt
cgroup-limits.txt
gpu-16x16-20261124T014702Z.proof
gpu-16x16-20261124T014702Z.prove.txt
gpu-16x16-20261124T014702Z.samples.csv
gpu-16x16-20261124T014702Z.verify.txt
gpu-512x512-20261124T020332Z.proof
gpu-512x512-20261124T020332Z.prove.txt
gpu-512x512-20261124T020332Z.samples.csv
gpu-512x512-20261124T020332Z.verify.txt
gpu-run-16x16-20261124T014702Z.log
gpu-run-512x512-20261124T020332Z.log
gpu-smallest-20261124T014702Z.proof
gpu-smallest-20261124T014702Z.prove.txt
gpu-smallest-20261124T014702Z.samples.csv
gpu-smallest-20261124T014702Z.verify.txt
gpu-smallest-20261124T020332Z.proof
gpu-smallest-20261124T020332Z.prove.txt
gpu-smallest-20261124T020332Z.samples.csv
gpu-smallest-20261124T020332Z.verify.txt
m5-gpu-setup.txt
$ shasum -a 256 out/m8/gpu/*
51ee602157b4682d68465d885efda0e8483cc42fe11015d9ce25c459db10dff6  out/m8/gpu/cgroup-cpu-stat.txt
e26ffebc541596a2b6b91dc59db04c9e763c4632e6ef65f1c2301fd6677dffc2  out/m8/gpu/cgroup-limits.txt
6027f73f09a8606426a713c3f27a79415ab82e1927c69e34d1f8e73f91292896  out/m8/gpu/gpu-16x16-20261124T014702Z.proof
855d9fbabc300ad00665abf08ac2a4e74a6fa7be3a94c28686bf44b0c621575a  out/m8/gpu/gpu-16x16-20261124T014702Z.prove.txt
f22aadb5a395891889e04bfb3ec43124e666ff825968ba93e3dd33399a2775b3  out/m8/gpu/gpu-16x16-20261124T014702Z.samples.csv
43672ec25b872f0e87c67e17c2e9470fbd356eaa195df38a56d706d3c0703aed  out/m8/gpu/gpu-16x16-20261124T014702Z.verify.txt
f8b575fbf26ae587da9a21cfb81fe8a46a24b09ab592e25d51e64016093a6207  out/m8/gpu/gpu-512x512-20261124T020332Z.proof
002713723652adf001a6028e91d2a5a22d60ca13f73b5c614228db539c28cd69  out/m8/gpu/gpu-512x512-20261124T020332Z.prove.txt
0ca1f9a2de57208af94f43b754da68bd4135bf21bef479b622741079569dcd57  out/m8/gpu/gpu-512x512-20261124T020332Z.samples.csv
e5dff7ecc03714820c63f0362abcf20bfa1971a75b9585be6811011cc768bd72  out/m8/gpu/gpu-512x512-20261124T020332Z.verify.txt
4abc410eef7f3b24daa48116f6cd0b1b78b8fca3e6c7f404e2aaeea16b6f5cc9  out/m8/gpu/gpu-run-16x16-20261124T014702Z.log
aae92b970320dc620db79211dd0237c4ad2f6590b2ab9195118537836cc395a7  out/m8/gpu/gpu-run-512x512-20261124T020332Z.log
a11296558f943d7afe90a131a5d6c9bc1a3595f317be29ce1ccf1d89829d120c  out/m8/gpu/gpu-smallest-20261124T014702Z.proof
525d4d47fd656f69b74cd702867426eef72a9ce1fabc4e97429c9c7d1ef8ff5a  out/m8/gpu/gpu-smallest-20261124T014702Z.prove.txt
87b163219a431b6332a7a92db3eb29344cded1a68bdc7c70ca933d543561fb1d  out/m8/gpu/gpu-smallest-20261124T014702Z.samples.csv
2ee9213c31770ae82ddccf406c244ba7adaaddf6abffefc46ce4614eed07a99b  out/m8/gpu/gpu-smallest-20261124T014702Z.verify.txt
4bc1002a01fc9d19a2fc997243d2d5c6e2b13f3573201c0a96f7b340b61ac445  out/m8/gpu/gpu-smallest-20261124T020332Z.proof
7cfdcd167780222b01f416986575a31720594cdfa38cb0eeeddbb5c675ba227f  out/m8/gpu/gpu-smallest-20261124T020332Z.prove.txt
8194e01e58fefd6e40df5a2dae74efda4985d19c8f17fcad827ae6030f196fa1  out/m8/gpu/gpu-smallest-20261124T020332Z.samples.csv
73588280719f4e10096f9809304d37f8ee504d7f68d37ff953661478c2ce53cf  out/m8/gpu/gpu-smallest-20261124T020332Z.verify.txt
361b0ee8ed6e118e8a1233abd3c2b78a243539b07a61a1c030d1933fb1bbfc70  out/m8/gpu/m5-gpu-setup.txt
$ git status --short | wc -l
       0
$ awk 'NR == FNR { seen[$0]; next } !($0 in seen)' out/m8/gpu/gpu-run-*-20261124T014702Z.log out/m8/gpu/gpu-*-20261124T014702Z.prove.txt out/m8/gpu/gpu-*-20261124T014702Z.verify.txt | wc -l
       0
$ awk 'NR == FNR { seen[$0]; next } !($0 in seen)' out/m8/gpu/gpu-run-*-20261124T020332Z.log out/m8/gpu/gpu-*-20261124T020332Z.prove.txt out/m8/gpu/gpu-*-20261124T020332Z.verify.txt | wc -l
       0
```

### 2. The GPU machine and its set-up

The output of `scripts/m5-gpu-setup.sh`, cut to the lines that describe the machine and to the decisions and
results of its seven steps. The last line, `SETUP EXIT 0`, was written by the command of the session that started
the script in the background (`scripts/m5-gpu-setup.sh .. > ../m5-gpu-setup.txt 2>&1; echo SETUP EXIT $? >>
../m5-gpu-setup.txt`); the rest is the script's.

```
$ grep -E '^(20|===|\| NVIDIA-SMI|Linux|Architecture|CPU\(s\):|Model name|Thread|Core|Socket|disk|system|card|CUDA|ACCEPTED|rustc|installed|libcudart|sp1-gpu-server|warning|    Finished|PROGRAM|IDENTICAL|SET UP|SETUP EXIT)' out/m8/gpu/m5-gpu-setup.txt
=== 1/7 the machine
| NVIDIA-SMI 570.211.01             Driver Version: 570.211.01     CUDA Version: 12.8     |
Linux 5.15.0-186-generic x86_64
Architecture:                            x86_64
CPU(s):                                  192
Model name:                              INTEL(R) XEON(R) PLATINUM 8558
Thread(s) per core:                      2
Core(s) per socket:                      48
Socket(s):                               2
disk free in this folder: 99G
system: Ubuntu 24.04.5 LTS
=== 2/7 may this card be used?
card: NVIDIA L40S, 46068 MiB, driver 570.211.01
CUDA version of the driver: 12.8
ACCEPTED: 1 card(s), none GeForce or Titan, CUDA 12.8
ACCEPTED: /dev/shm has 131072000 KiB
=== 3/7 apt packages: build-essential ca-certificates curl git procps python3 time tmux unzip
=== 4/7 Rust 1.99.0 and protoc
rustc 1.99.0 (b940084d7 2026-09-28)
installed: .tools/protoc-29.4 (libprotoc 29.4)
=== 5/7 SP1's GPU server and the CUDA runtime
libcudart.so.12: NVIDIA's package 12.8.90, in .tools/cuda-runtime-12.8.90, with its licence
sp1-gpu-server --version: 6.10.0
=== 6/7 the guest program file of the bundle, and the build
warning: intgpt2-sp1@0.1.0: Build skipped for intgpt2-guest at 2026-11-24 01:43:55 due to SP1_SKIP_PROGRAM_BUILD flag
    Finished `release` profile [optimized] target(s) in 2m 46s
    Finished `release` profile [optimized] target(s) in 24.48s
=== 7/7 the program of this build, and its verifying key as computed here
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
IDENTICAL: the program and its verifying key, computed on this machine, are the recorded ones
SET UP. Next: scripts/m5-gpu-run.sh
SETUP EXIT 0
```

### 3. The runs

The two logs of `scripts/m5-gpu-run.sh`, whole, with the terminal codes taken out. Each names its request, its cap
and the card, then for each proof its lines `start` and `end`, the output of the proving command, with SP1's own
lines (time in UTC, level, text) that `--log` adds, and the verification on the machine; at the end the lines
`SAMPLES` and `CPU` of each proof and its `RESULT prove` line again.

```
$ perl -pe 's/\e\[[0-9;]*m//g' out/m8/gpu/gpu-run-16x16-20261124T014702Z.log
request 16x16, prover cuda, time cap 1 hours, a sample every 5 s
NVIDIA L40S, 46068 MiB, 570.211.01
Linux 5.15.0-186-generic x86_64
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
start 2026-11-24T01:47:02Z: proof smallest, prover cuda, compressed
end   2026-11-24T01:47:28Z: proof smallest, exit code 0, 26 s by the clock of this script
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
the guest program is the recorded one (crates/verifier/program.txt)
hints values 2036 bytes 8144 sha256 218e0b28d20edb0dc917772e30256b0aa57ee435fd83e296257bbf2366b2e84a
native check of the hints, as the guest makes it:
hints digest 123b6710949faf5e63bff9557a21415585582b744e734032b6807422757afa50
seed d9e514582fc49b47adcd96c4d629bc3c5d46219e383c16ace76b8bf4f72db686
checked logits 5e88f50a40f32321b431f9b2acadda60003e32570aa6518580fa83505b149895
CHECKED hints=2036 challenges=260 weight_pass=2592 linear_rows=2708 attention=1224
proving: prover cuda, kind compressed, prompt 4 reply 5
2026-11-24T01:47:03.654214Z  INFO initializing cuda prover
Running sp1-gpu-server 6.10.0 with device 0
2026-11-24T01:47:04.095943Z  WARN sp1_gpu_server::server: Failed to remove orphaned socket: No such file or directory (os error 2)
2026-11-24T01:47:04.096037Z  INFO sp1_gpu_server::server: Server listening @ /tmp/sp1-cuda-0.sock
2026-11-24T01:47:04.136792Z  INFO sp1_gpu_server::server: Connection accepted
2026-11-24T01:47:21.167912Z  INFO sp1_gpu_server::server: Running setup
2026-11-24T01:47:21.235665Z  INFO starting proof generation mode=Compressed
2026-11-24T01:47:21.236096Z  INFO sp1_gpu_server::server: Proving with mode: Compressed
2026-11-24T01:47:24.237200Z  INFO sp1_gpu_server::server: Destroying key
proof file: 1272695 bytes, sha256 a11296558f943d7afe90a131a5d6c9bc1a3595f317be29ce1ccf1d89829d120c, a compressed proof for SP1 circuit version v6.1.0
check: the public values are the claim and the digest of the native logits
SP1's client: the proof verifies, with exit code 0
public values: 126 bytes: 01000000d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d40a000000696e74677074322d7631040000000d000000230000000d0000000d000000050000001d0000001d0000001d0000001d0000001d000000bc3385612cee950d06b707667671472e73ddbf13d70ca732446b044f71370519
committed: mode 1 commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 semantics intgpt2-v1 prompt 4 tokens reply 5 tokens
committed: digest of the logits bc3385612cee950d06b707667671472e73ddbf13d70ca732446b044f71370519
memory: peak resident memory of this process 40804352 bytes; no other process is in this figure
memory: child process sp1-gpu-server: peak resident memory 12425760768 bytes, not included above
RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=1.168 setup_s=17.099 prove_s=2.875 sp1_verify_s=0.126 peak_rss_bytes=40804352 gpu_server_peak_rss_bytes=12425760768 proof_bytes=1272695 public_values_bytes=126 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
verifying the proof smallest
expected program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5, guest file of 202456 bytes with sha256 c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c, SP1 6.10.0
expected claim: mode checked commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 semantics intgpt2-v1 prompt 4 tokens reply 5 tokens
proof file: 1272695 bytes, sha256 a11296558f943d7afe90a131a5d6c9bc1a3595f317be29ce1ccf1d89829d120c
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 126 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 94 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values bc3385612cee950d06b707667671472e73ddbf13d70ca732446b044f71370519 (a test aid)
VERIFIED
start 2026-11-24T01:47:28Z: proof 16x16, prover cuda, compressed
end   2026-11-24T02:02:46Z: proof 16x16, exit code 0, 918 s by the clock of this script
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
the guest program is the recorded one (crates/verifier/program.txt)
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
native check of the hints, as the guest makes it:
hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
seed 62b5ce3e4270aa46e3249019e7c2c05eabf9506a15dc4658ae151a5a0ab294d7
checked logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
CHECKED hints=3829264 challenges=147025 weight_pass=123532032 linear_rows=5534992 attention=1331712
proving: prover cuda, kind compressed, prompt 16 reply 16
2026-11-24T01:47:31.794171Z  INFO initializing cuda prover
Running sp1-gpu-server 6.10.0 with device 0
2026-11-24T01:47:32.247665Z  INFO sp1_gpu_server::server: Server listening @ /tmp/sp1-cuda-0.sock
2026-11-24T01:47:32.285633Z  INFO sp1_gpu_server::server: Connection accepted
2026-11-24T01:47:48.396331Z  INFO sp1_gpu_server::server: Running setup
2026-11-24T01:47:48.467648Z  INFO starting proof generation mode=Compressed
2026-11-24T01:47:49.453821Z  INFO sp1_gpu_server::server: Proving with mode: Compressed
2026-11-24T02:02:41.851667Z  INFO sp1_gpu_server::server: Destroying key
proof file: 1272787 bytes, sha256 6027f73f09a8606426a713c3f27a79415ab82e1927c69e34d1f8e73f91292896, a compressed proof for SP1 circuit version v6.1.0
check: the public values are the claim and the digest of the native logits
SP1's client: the proof verifies, with exit code 0
public values: 218 bytes: 010000009143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a0a000000696e74677074322d763110000000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f0100000101000010000000340600000b0000001a090000a81700000d000000c6000000c600000001000000280000004d040000f61e00000b0000003a0100004d040000f61e00002902000015738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
memory: peak resident memory of this process 455012352 bytes; no other process is in this figure
memory: child process sp1-gpu-server: peak resident memory 24851451904 bytes, not included above
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=not-counted gas=not-counted client_s=1.130 setup_s=16.182 prove_s=893.255 sp1_verify_s=0.128 peak_rss_bytes=455012352 gpu_server_peak_rss_bytes=24851451904 proof_bytes=1272787 public_values_bytes=218 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
verifying the proof 16x16
expected program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5, guest file of 202456 bytes with sha256 c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c, SP1 6.10.0
expected claim: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
proof file: 1272787 bytes, sha256 6027f73f09a8606426a713c3f27a79415ab82e1927c69e34d1f8e73f91292896
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 218 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 186 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466 (a test aid)
VERIFIED

SAMPLES proof=smallest prover=cuda samples=5 gpu_mem_mib=11341 gpu_util_percent=69 gpu_server_rss_kib=11989940 prove_rss_kib=38448
CPU proof=smallest samples=4 mean_cpu_busy_percent=3.5 mean_gpu_server_cpu_percent=117.2 mean_prove_cpu_percent=2.9
RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=1.168 setup_s=17.099 prove_s=2.875 sp1_verify_s=0.126 peak_rss_bytes=40804352 gpu_server_peak_rss_bytes=12425760768 proof_bytes=1272695 public_values_bytes=126 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
SAMPLES proof=16x16 prover=cuda samples=178 gpu_mem_mib=27247 gpu_util_percent=100 gpu_server_rss_kib=23498724 prove_rss_kib=303692
CPU proof=16x16 samples=177 mean_cpu_busy_percent=7.9 mean_gpu_server_cpu_percent=1157.7 mean_prove_cpu_percent=0.4
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=not-counted gas=not-counted client_s=1.130 setup_s=16.182 prove_s=893.255 sp1_verify_s=0.128 peak_rss_bytes=455012352 gpu_server_peak_rss_bytes=24851451904 proof_bytes=1272787 public_values_bytes=218 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
GPU RUN DONE: 2 proof(s) made and verified, 944 s
$ perl -pe 's/\e\[[0-9;]*m//g' out/m8/gpu/gpu-run-512x512-20261124T020332Z.log
request 512x512, prover cuda, time cap 2 hours, a sample every 5 s
NVIDIA L40S, 46068 MiB, 570.211.01
Linux 5.15.0-186-generic x86_64
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
start 2026-11-24T02:03:32Z: proof smallest, prover cuda, compressed
end   2026-11-24T02:03:53Z: proof smallest, exit code 0, 21 s by the clock of this script
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
the guest program is the recorded one (crates/verifier/program.txt)
hints values 2036 bytes 8144 sha256 218e0b28d20edb0dc917772e30256b0aa57ee435fd83e296257bbf2366b2e84a
native check of the hints, as the guest makes it:
hints digest 123b6710949faf5e63bff9557a21415585582b744e734032b6807422757afa50
seed d9e514582fc49b47adcd96c4d629bc3c5d46219e383c16ace76b8bf4f72db686
checked logits 5e88f50a40f32321b431f9b2acadda60003e32570aa6518580fa83505b149895
CHECKED hints=2036 challenges=260 weight_pass=2592 linear_rows=2708 attention=1224
proving: prover cuda, kind compressed, prompt 4 reply 5
2026-11-24T02:03:33.718993Z  INFO initializing cuda prover
Running sp1-gpu-server 6.10.0 with device 0
2026-11-24T02:03:34.175047Z  INFO sp1_gpu_server::server: Server listening @ /tmp/sp1-cuda-0.sock
2026-11-24T02:03:34.222630Z  INFO sp1_gpu_server::server: Connection accepted
2026-11-24T02:03:50.015969Z  INFO sp1_gpu_server::server: Running setup
2026-11-24T02:03:50.085932Z  INFO starting proof generation mode=Compressed
2026-11-24T02:03:50.086343Z  INFO sp1_gpu_server::server: Proving with mode: Compressed
2026-11-24T02:03:53.117613Z  INFO sp1_gpu_server::server: Destroying key
proof file: 1272695 bytes, sha256 4bc1002a01fc9d19a2fc997243d2d5c6e2b13f3573201c0a96f7b340b61ac445, a compressed proof for SP1 circuit version v6.1.0
check: the public values are the claim and the digest of the native logits
SP1's client: the proof verifies, with exit code 0
public values: 126 bytes: 01000000d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d40a000000696e74677074322d7631040000000d000000230000000d0000000d000000050000001d0000001d0000001d0000001d0000001d000000bc3385612cee950d06b707667671472e73ddbf13d70ca732446b044f71370519
committed: mode 1 commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 semantics intgpt2-v1 prompt 4 tokens reply 5 tokens
committed: digest of the logits bc3385612cee950d06b707667671472e73ddbf13d70ca732446b044f71370519
memory: peak resident memory of this process 40476672 bytes; no other process is in this figure
memory: child process sp1-gpu-server: peak resident memory 12475576320 bytes, not included above
RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=1.238 setup_s=15.863 prove_s=2.902 sp1_verify_s=0.128 peak_rss_bytes=40476672 gpu_server_peak_rss_bytes=12475576320 proof_bytes=1272695 public_values_bytes=126 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
verifying the proof smallest
expected program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5, guest file of 202456 bytes with sha256 c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c, SP1 6.10.0
expected claim: mode checked commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 semantics intgpt2-v1 prompt 4 tokens reply 5 tokens
proof file: 1272695 bytes, sha256 4bc1002a01fc9d19a2fc997243d2d5c6e2b13f3573201c0a96f7b340b61ac445
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 126 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 94 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values bc3385612cee950d06b707667671472e73ddbf13d70ca732446b044f71370519 (a test aid)
VERIFIED
start 2026-11-24T02:03:53Z: proof 512x512, prover cuda, compressed
end   2026-11-24T03:22:49Z: proof 512x512, exit code 0, 4736 s by the clock of this script
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
the guest program is the recorded one (crates/verifier/program.txt)
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
native check of the hints, as the guest makes it:
hints digest 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
seed 7b2cf30868490e086e4a8cc8f60db58b29ca1a1a0f47eaa52c505b4f930f417a
checked logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
CHECKED hints=195674624 challenges=289873 weight_pass=123532032 linear_rows=177119744 attention=188891136
proving: prover cuda, kind compressed, prompt 512 reply 512
2026-11-24T02:04:29.827091Z  INFO initializing cuda prover
Running sp1-gpu-server 6.10.0 with device 0
2026-11-24T02:04:30.289837Z  INFO sp1_gpu_server::server: Server listening @ /tmp/sp1-cuda-0.sock
2026-11-24T02:04:30.319367Z  INFO sp1_gpu_server::server: Connection accepted
2026-11-24T02:04:49.256031Z  INFO sp1_gpu_server::server: Running setup
2026-11-24T02:04:49.324465Z  INFO starting proof generation mode=Compressed
2026-11-24T02:04:54.084473Z  INFO sp1_gpu_server::server: Proving with mode: Compressed
2026-11-24T03:22:42.983868Z  INFO sp1_gpu_server::server: Destroying key
proof file: 1276755 bytes, sha256 f8b575fbf26ae587da9a21cfb81fe8a46a24b09ab592e25d51e64016093a6207, a compressed proof for SP1 circuit version v6.1.0
check: the public values are the claim and the digest of the native logits
SP1's client: the proof verifies, with exit code 0
public values: 4186 bytes: 010000009143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a0a000000696e74677074322d763100020000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f01000001010000140d00006c1900001e010000b7220000f8030000541200001f0100005f020000fd0300000d0000005f05000026020000881f000067140000a1020000310200009701000024030000e00200007b01000006010000289b00000b000000db0100006a02000006010000622e00005d0d0000ff010000890d0000a1020000540b000040040000251b000022010000d20900001303000006010000f54200000b0000002a770000de02000069600000220100005b0400005d860000900200007a050000571400000d0000001430000001010000ec5f0000910300001e010000f00b00001f0100000101000034060000fb0600000b000000ef02000006010000853500000b000000220100009f1000005e0200003d3b000049010000960d00007f0900000d000000ac0c0000fd3100001f01000001010000b2190000040100001e0100007c0600000b000000ef02000001010000326300001e0100004c2000000b00000022010000d0010000a80c0000591a00008c1b00003f010000670d0000241800001c010000b107000006010000bc050000101e00001c0100008e1300004901000006010000360500001e01000006010000660200000d000000226a0000fc010000f78500000601000025120000aa030000cb0400001302000046010000de0200001e010000970200003b1b000026020000785300000d000000a27300003f01000006010000cb1d0000c70600001e01000006010000aa1e0000e10100000f030000a70100001c01000020000000824200009a090000351e0000a00100001b0f000097020000bd180000a60100001202000057020000df7600001c010000aa0400000d0000007106000006010000bd180000de2900003f010000010100007a05000057020000df7600007b01000006010000e0020000911e00000b00000063040000ba0400001e0100000601000043a600002e07000006010000911e0000d3010000130b0000050200007d0600000b0000000b020000060100008242000075450000cc080000db01000006010000d4450000fc040000de11000001000000712d000059010000b10d00001c010000a116000006010000134f0000a5060000ad07000084a700000d0000006e010000280000007c0300000b0200002902000013020000d1010000dd1900000b000000000e0000a1020000ee0200009701000050080000760600000d0000006e0100002800000026020000060100003b2000001f01000068020000fd0300006a02000006010000000c0000ad6d00000b00000022010000c2020000460100003a010000cc010000b3020000b10d000001000000cb100000fb0a000007000000186a0000270a0000c6000000dc000000dc000000dc0000006b9100002f350000060100004c0600001e01000001010000470500001e0100004a0c00000b00000089010000e81900006302000006010000470500003e010000a51900000e0200003b3e0000c6000000dc000000dc000000dc0000006302000097010000e70e000019000000c6000000dc000000dc000000dc000000dc000000dc000000dc000000dc000000a105000091020000c6000000dc000000dc000000dc000000a80900001c03000091020000c6000000dc000000dc000000dc00000049010000c40700001f010000e70e000019000000c6000000dc000000dc000000dc000000dc000000dc000000dc000000dc000000a8090000ed3d0000c4070000c6000000dc000000dc000000dc000000a1050000e85600001c010000310900004901000006010000e2570000b01400001900000001010000612b00000b000000a0050000152b0000942d00000b000000010100007a050000270e0000f36b00000b000000de020000718d00000b0000002a1d00001f0100000101000006170000474d00000b00000001010000826d00005f01000080360000173500000b00000001010000cd020000f51700004c1800000b000000b6160000275f00000b00000092180000398900000b00000001010000870f00001e01000006010000484b00000b000000220100002a4f0000c11c00008901000013120000410100000b0000003a010000cc0200000d0e00001c010000f1040000eb0600000601000000170000ca0200009d2300009702000094120000ca0800003f010000e7a200000d0000002a120000950200001f010000a2020000431200009e020000750400000601000005050000220100000a090000730c00006e030000900700001f01000006010000241800000d000000ea03000006010000e30d000047080000ba250000000500001e0600003e0e0000a304000013030000ff01000082030000090800001f0100000101000095050000a4050000551400007bad00000d0000007f01000023160000f30300001f010000bc19000094440000a60100000601000061060000220100007c060000a6010000060100002c2400000d0000006a21000006010000080a00001e010000964c00000b000000e4010000ba04000009030000de0200000d0b0000af24000090020000771d00000b000000220100006301000001010000a00100000c0000009f2b0000e40100005a0a0000620700005b0400008e0d00002c03000006010000289b0000a80c0000ef150000a60100004c2000000d000000cf4100003a520000894b0000718d000092360000060100002915000063040000bc1700002201000076010000ef100000fe010000060100001a090000504e000046010000000200009913000006010000289b00000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000b00000022010000060100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c200000750100006af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 512 tokens reply 512 tokens
committed: digest of the logits 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f
memory: peak resident memory of this process 2023641088 bytes; no other process is in this figure
memory: child process sp1-gpu-server: peak resident memory 32620949504 bytes, not included above
RESULT prove prover=cuda kind=compressed mode=checked prompt=512 reply=512 weights_bytes=128057104 hints_bytes=782698496 cycles=not-counted gas=not-counted client_s=0.840 setup_s=19.005 prove_s=4673.533 sp1_verify_s=0.125 peak_rss_bytes=2023641088 gpu_server_peak_rss_bytes=32620949504 proof_bytes=1276755 public_values_bytes=4186 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
verifying the proof 512x512
expected program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5, guest file of 202456 bytes with sha256 c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c, SP1 6.10.0
expected claim: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 512 tokens reply 512 tokens
proof file: 1276755 bytes, sha256 f8b575fbf26ae587da9a21cfb81fe8a46a24b09ab592e25d51e64016093a6207
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 4186 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 4154 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f (a test aid)
VERIFIED

SAMPLES proof=smallest prover=cuda samples=4 gpu_mem_mib=4915 gpu_util_percent=1 gpu_server_rss_kib=11610744 prove_rss_kib=38128
CPU proof=smallest samples=3 mean_cpu_busy_percent=2.1 mean_gpu_server_cpu_percent=79.2 mean_prove_cpu_percent=4.4
RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=1.238 setup_s=15.863 prove_s=2.902 sp1_verify_s=0.128 peak_rss_bytes=40476672 gpu_server_peak_rss_bytes=12475576320 proof_bytes=1272695 public_values_bytes=126 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
SAMPLES proof=512x512 prover=cuda samples=915 gpu_mem_mib=27313 gpu_util_percent=100 gpu_server_rss_kib=30946304 prove_rss_kib=1711240
CPU proof=512x512 samples=914 mean_cpu_busy_percent=8.3 mean_gpu_server_cpu_percent=1213.3 mean_prove_cpu_percent=0.8
RESULT prove prover=cuda kind=compressed mode=checked prompt=512 reply=512 weights_bytes=128057104 hints_bytes=782698496 cycles=not-counted gas=not-counted client_s=0.840 setup_s=19.005 prove_s=4673.533 sp1_verify_s=0.125 peak_rss_bytes=2023641088 gpu_server_peak_rss_bytes=32620949504 proof_bytes=1276755 public_values_bytes=4186 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
GPU RUN DONE: 2 proof(s) made and verified, 4757 s
```

### 4. The samples of the GPU machine

The four tables, whole. The columns: seconds since the start of the proof; GPU memory in use, MiB; GPU utilisation,
%; resident memory of SP1's GPU server and of the proving command, KiB; and, since M8, the CPU use since the sample
before: of the machine, in % of all its CPUs, and of the GPU server and of the proving command, in % of one CPU. The
first sample of a proof has no CPU columns.

```
$ cat out/m8/gpu/gpu-smallest-20261124T014702Z.samples.csv
seconds,gpu_mem_mib,gpu_util_percent,gpu_server_rss_kib,prove_rss_kib,cpu_busy_percent,gpu_server_cpu_percent,prove_cpu_percent
0,0,0,0,16016,,,
6,487,0,6491964,37780,3.0,,11.5
11,493,0,9911352,37780,3.9,100.2,0.0
16,4915,1,11277324,38448,3.8,138.9,0.2
21,11341,69,11989940,38448,3.4,229.5,0.0
$ cat out/m8/gpu/gpu-16x16-20261124T014702Z.samples.csv
seconds,gpu_mem_mib,gpu_util_percent,gpu_server_rss_kib,prove_rss_kib,cpu_busy_percent,gpu_server_cpu_percent,prove_cpu_percent
0,0,0,0,77104,,,
5,481,0,3606752,303024,2.4,,56.4
11,487,0,6504984,303024,2.8,100.0,0.0
16,3603,1,11031056,303692,2.6,131.1,0.0
21,10613,0,11853368,164316,2.6,125.2,8.2
26,10613,0,17898620,164316,4.3,371.4,0.0
31,25583,33,16434452,164316,8.1,1189.5,0.0
36,25583,70,16260796,164316,8.2,1097.7,0.0
41,25583,53,16026904,164316,7.9,1139.1,0.0
46,25583,68,16194692,164316,8.2,1213.0,0.0
52,25583,38,16173616,164316,7.8,1120.2,0.0
57,25583,3,15704372,164316,7.8,1081.2,0.0
62,25583,35,15861684,164316,7.9,1119.9,0.0
67,25583,85,15861072,164316,7.9,1149.5,0.0
72,25583,80,16712112,164316,7.9,1137.3,0.0
77,25583,99,16468468,164316,8.3,1125.5,0.0
82,25583,99,17571444,164316,8.2,1197.3,0.0
88,25583,70,18306988,164316,9.3,1123.6,0.0
93,25583,8,18499988,164316,7.0,1023.3,0.0
98,25583,0,18961636,164316,7.0,1055.0,0.0
103,25583,0,19510576,164316,7.4,1102.3,0.0
108,25583,0,19106472,164316,7.4,1129.0,0.0
113,25583,0,19164264,164316,6.7,1006.6,0.0
118,25583,0,18947164,164316,7.6,1203.3,0.0
124,25583,0,18072292,164316,6.7,979.9,0.0
129,25583,0,16882004,164316,6.9,1072.1,0.0
134,25583,67,16392336,164316,7.3,1107.8,0.0
139,25583,34,16015512,164316,7.0,1072.2,0.0
144,25583,36,16017988,164316,7.2,1116.8,0.0
149,25583,27,15895992,164316,7.1,1114.0,0.0
154,25583,20,15836548,164316,7.4,1115.1,0.0
159,25583,99,16221624,164316,7.6,1160.7,0.0
165,25583,88,16148796,164316,7.1,1115.1,0.0
170,25583,87,16757084,164316,7.4,1130.7,0.0
175,25583,85,16650332,164316,7.4,1162.8,0.0
180,25583,86,17481164,164316,7.4,1150.5,0.0
185,25583,53,17312464,164316,7.5,1133.7,0.0
190,25583,97,17758264,164316,7.9,1220.3,0.0
195,25583,65,17410524,164316,7.0,1041.0,0.0
201,25583,81,18286200,164316,7.3,1080.5,0.0
206,25583,6,18153848,164316,6.7,991.9,0.0
211,25583,0,19330528,164316,7.3,1092.0,0.0
216,25583,0,18938816,164316,7.1,1035.0,0.0
222,25583,0,19299416,164316,7.0,1081.8,0.0
227,25583,0,19106072,164316,7.2,1111.7,0.0
232,25583,0,19294268,164316,7.2,1110.9,0.0
237,25583,0,18831200,164316,7.5,1163.9,0.0
242,25583,0,18591280,164316,7.0,1056.6,0.0
247,25583,54,17685068,164316,7.3,1116.4,0.0
252,25583,0,16889936,164316,7.1,1094.3,0.0
258,25583,41,15910568,164316,7.0,1071.9,0.0
263,25583,5,16172584,164316,7.0,1062.3,0.0
268,25583,72,16005280,164316,7.3,1144.7,0.0
273,25583,32,16004916,164316,6.9,1046.6,0.0
278,25583,6,15941056,164316,8.0,1207.8,0.0
283,25583,91,15900716,164316,7.6,1176.0,0.2
288,25583,99,15858844,164316,7.4,1112.1,0.0
293,25583,99,15874792,164316,7.2,1096.7,0.0
299,25583,77,17035592,164316,7.5,1155.1,0.0
304,25583,72,16909100,164316,8.5,1141.9,0.0
309,25583,17,17016272,164316,8.6,1183.1,0.0
314,27247,0,19850312,164316,10.2,1407.1,0.0
319,27247,96,21754368,164316,8.4,1115.7,0.0
325,27247,3,20684280,164316,9.7,1361.2,0.0
330,27247,3,17502008,164316,9.8,1484.1,0.0
335,27247,70,17470400,164316,10.0,1481.2,0.0
340,27247,99,19795992,164316,9.7,1304.5,0.0
345,27247,97,20763144,164316,9.7,1326.9,0.0
350,27247,0,23319652,164316,8.2,1040.0,0.0
355,27247,44,18713672,164316,9.5,1277.3,0.0
361,27247,94,17311376,164316,9.4,1391.5,0.0
366,27247,4,22770756,164316,9.2,1368.7,0.0
371,27247,0,22020708,164316,8.5,1266.0,0.0
376,27247,0,18965868,164316,7.6,1071.8,0.0
381,27247,68,14989556,164316,8.9,1299.0,0.0
386,27247,0,20527232,164316,9.0,1355.1,0.0
391,27247,12,20479972,164316,9.6,1448.0,0.0
396,27247,42,20303344,164316,9.6,1441.2,0.0
402,27247,0,21847300,164316,8.0,1169.7,0.0
407,27247,21,16918124,164316,10.6,1395.1,0.0
412,27247,97,16370772,164316,10.6,1446.0,0.0
417,27247,62,21984732,164316,9.7,1368.1,0.0
422,27247,0,23038500,164316,7.4,1062.9,0.0
427,27247,55,17740712,164316,8.9,1325.2,0.0
433,27247,64,17327364,164316,10.3,1454.7,0.0
438,27247,90,21683752,164316,9.6,1265.3,0.0
443,27247,0,23150332,164316,7.5,1022.4,0.0
448,27247,0,18525712,164316,9.3,1406.8,0.0
453,27247,97,15848612,164316,9.4,1396.3,0.0
458,27247,1,23341168,164316,8.8,1114.6,0.0
463,27247,49,21493996,164316,7.3,1009.5,0.0
469,27247,95,18200692,164316,9.3,1433.2,0.0
474,27247,80,15375732,164316,9.7,1458.8,0.0
479,27247,95,17187216,164316,9.4,1428.5,0.0
484,27247,0,21926500,164316,8.2,1193.2,0.0
489,27247,0,23498724,164316,7.4,1037.5,0.0
494,27247,0,18226444,164316,8.9,1306.3,0.0
499,27247,67,15365088,164316,9.3,1370.3,0.0
504,27247,0,19418024,164316,9.5,1467.8,0.0
510,27247,0,21715192,164316,9.6,1200.2,0.0
515,27247,75,21052728,164316,9.3,1262.6,0.0
520,27247,0,17974764,164316,9.9,1424.2,0.0
525,27247,94,15202628,164316,9.3,1408.6,0.0
530,27247,82,19488752,164316,9.7,1501.6,0.0
535,27247,56,21588688,164316,7.4,1025.5,0.0
540,27247,0,20563664,164316,8.5,1248.3,0.0
546,27247,47,15789296,164316,9.6,1473.2,0.0
551,27247,5,19260788,164316,10.2,1587.2,0.0
556,27247,0,21876032,164316,8.0,1133.7,0.0
561,27247,54,18341204,164316,9.1,1283.5,0.0
566,27247,99,15054088,164316,9.4,1449.5,0.0
571,27247,100,17374908,164316,8.7,1311.7,0.0
577,27247,71,19355052,164316,9.6,1401.8,0.0
582,27247,0,21705268,164316,8.5,1270.8,0.0
587,27247,67,19474904,164316,8.6,1249.6,0.0
592,27247,5,15666892,164316,9.0,1358.1,0.0
597,27247,91,19799092,164316,9.2,1384.3,0.0
602,27247,0,21964768,164316,7.9,1123.3,0.0
607,27247,25,18514788,164316,8.9,1310.0,0.0
612,27247,69,17693704,164316,11.0,1528.4,0.0
618,27247,93,19227476,164316,8.6,1380.5,0.0
623,27247,87,19603636,164316,8.3,1276.4,0.0
628,27247,94,21172028,164316,7.3,1129.0,0.0
633,27247,90,17209064,164316,9.0,1456.9,0.0
638,27247,90,15483808,164316,8.9,1428.2,0.0
643,27247,4,21679200,164316,8.1,1278.7,0.0
649,27247,0,22756568,164316,7.0,1058.6,0.0
654,27247,0,22735240,164316,6.3,921.8,0.0
659,27247,47,15268852,164316,8.0,1266.7,0.0
664,27247,65,18045284,164316,9.3,1487.8,0.0
669,27247,74,21445832,164316,8.1,1261.6,0.0
674,27247,62,20415332,164316,8.1,1274.4,0.0
681,27247,58,20792340,164316,8.1,1230.3,0.0
686,27247,0,22694288,164316,6.7,988.5,0.0
691,27247,0,18560432,164316,7.5,1161.0,0.0
696,27247,65,15785608,164316,7.9,1255.4,0.0
701,27247,96,16284684,164316,8.7,1320.8,0.0
706,27247,72,19313796,164316,8.2,1308.2,0.0
711,27247,0,21216516,164316,7.6,1187.1,0.0
717,27247,0,20812268,164316,8.8,1422.8,0.0
722,27247,0,20516144,164316,7.9,1247.4,0.0
727,27247,0,18726368,164316,8.3,1334.7,0.0
732,27247,23,15067676,164316,8.0,1288.5,0.0
737,27247,97,18586060,164316,8.2,1298.4,0.0
742,27247,0,22380036,164316,6.4,966.4,0.0
747,27247,0,22423656,164316,5.7,817.9,0.0
753,27247,42,17019684,164316,7.7,1197.9,0.0
758,27247,96,15113452,164316,8.4,1271.2,0.0
763,27247,100,19050544,164316,7.9,1233.2,0.0
768,27247,0,22530336,164316,6.4,963.1,0.0
773,27247,0,22481656,164316,6.1,911.5,0.0
778,27247,3,16113956,164316,7.8,1208.2,0.0
783,27247,84,16977684,164316,7.9,1236.4,0.0
789,27247,39,20420912,164316,6.9,1047.8,0.0
794,27247,0,22377920,164316,6.5,925.7,0.0
799,27247,0,20723088,164316,7.4,1096.3,0.0
804,27247,33,17312340,164316,7.3,1121.2,0.0
810,27247,77,17497536,164316,8.0,1247.8,0.0
815,27247,0,20841772,164316,8.0,1257.1,0.0
820,27247,41,20674668,164316,6.8,991.2,0.0
825,27247,97,20359912,164316,7.9,1235.1,0.0
830,27247,86,16169268,164316,7.5,1165.6,0.0
835,27247,99,15232144,164316,7.8,1232.6,0.0
840,27247,90,17554872,164316,7.8,1209.2,0.0
846,27247,43,20692116,164316,6.4,925.6,0.2
851,27247,0,23174852,164316,6.0,875.0,0.0
856,27247,0,18795004,164316,6.5,973.6,0.0
861,27247,97,15217512,164316,8.3,1101.2,0.0
866,27247,68,17209128,164316,8.5,1241.7,0.0
871,27247,97,19349040,164316,6.9,1064.5,0.0
876,27247,69,20957424,164316,6.6,990.1,0.0
882,27247,0,21227864,164316,7.8,1239.0,0.0
887,27247,0,17599532,164316,7.8,1223.3,0.0
892,27247,83,14669024,164316,6.3,790.1,0.0
897,27247,82,14248344,164316,5.2,556.5,0.0
902,27247,100,14109380,164316,4.7,630.1,0.0
907,27247,59,14038108,164316,5.0,654.0,0.0
912,27247,4,13170028,164316,4.4,567.9,0.0
$ cat out/m8/gpu/gpu-smallest-20261124T020332Z.samples.csv
seconds,gpu_mem_mib,gpu_util_percent,gpu_server_rss_kib,prove_rss_kib,cpu_busy_percent,gpu_server_cpu_percent,prove_cpu_percent
0,0,0,0,16008,,,
6,487,0,6490756,37464,2.1,,13.1
11,493,1,10468284,37464,2.0,100.2,0.0
16,4915,0,11610744,38128,2.1,137.4,0.0
$ cat out/m8/gpu/gpu-512x512-20261124T020332Z.samples.csv
seconds,gpu_mem_mib,gpu_util_percent,gpu_server_rss_kib,prove_rss_kib,cpu_busy_percent,gpu_server_cpu_percent,prove_cpu_percent
0,11318,0,0,89800,,,
5,0,0,0,1665116,2.1,,98.8
10,0,0,0,1665116,2.0,,100.2
16,0,0,0,1665116,2.0,,100.2
21,0,0,0,1665116,1.9,,100.0
26,0,0,0,1665116,1.9,,100.0
31,0,0,0,1711240,2.0,,100.0
36,0,0,0,1077440,2.0,,100.4
41,487,0,6490832,1085732,2.0,,6.1
46,493,1,10474228,1085732,1.9,100.0,0.0
51,2291,0,10973348,1086340,2.3,87.5,0.0
56,10613,0,11610280,1663636,2.1,125.0,13.1
62,10613,0,14065684,197440,1.9,81.2,19.6
67,10613,0,15128408,197440,2.2,114.1,0.0
72,10613,0,16084756,197440,2.3,98.8,0.0
77,10613,5,22253384,197440,7.0,943.6,0.0
82,25455,0,22840680,197440,7.0,1044.0,0.0
87,25455,0,23213436,197440,7.3,1122.7,0.0
92,25455,0,22740596,197440,7.1,1099.0,0.0
97,25455,0,22958976,197440,7.4,1113.6,0.0
103,25455,0,21988508,197440,7.1,1079.7,0.0
108,25455,0,22297492,197440,7.0,1079.5,0.0
113,25455,0,21407680,197440,7.3,1118.3,0.0
118,25455,72,20099504,197440,7.2,1117.0,0.0
123,25455,64,19868968,197440,7.4,1130.3,0.0
128,25455,44,19852408,197440,7.2,1079.6,0.0
133,25455,76,19649108,197440,7.6,1188.5,0.0
138,25455,92,19806364,197440,7.2,1105.6,0.0
144,25455,99,20620352,197440,7.5,1158.9,0.0
149,25455,67,21071388,197440,7.2,1106.2,0.0
154,25455,92,21979648,197440,7.3,1125.0,0.0
159,25455,89,21968704,197440,7.5,1108.0,0.0
164,25455,43,22172240,197440,7.2,1130.5,0.0
169,25455,87,20047840,197440,7.1,1027.9,0.0
176,25455,83,20525844,197440,8.1,1257.1,0.0
181,25455,75,20580872,197440,7.5,1078.4,0.0
186,25455,97,21198984,197440,7.9,1148.5,0.0
191,25455,69,21989316,197440,6.7,1019.8,0.0
197,25455,21,22280904,197440,7.1,1038.4,0.0
202,25455,0,23009676,197440,7.1,1115.7,0.0
207,25455,0,23065332,197440,7.0,1056.6,0.0
212,25455,0,22718672,197440,7.3,1134.9,0.0
217,25455,0,22985256,197440,6.9,1042.9,0.0
222,25455,0,21617240,197440,6.4,926.5,0.0
227,25455,0,21351836,197440,7.1,1067.3,0.0
233,25455,1,19918904,197440,7.4,1138.3,0.0
238,25455,2,20140940,197440,7.4,1168.2,0.0
243,25455,67,19982164,197440,7.3,1123.9,0.0
248,25455,10,19583692,197440,7.2,1123.3,0.0
253,25455,99,19473136,197440,7.9,1221.0,0.0
258,25455,84,19614844,197440,6.8,1043.7,0.0
263,25455,81,20550604,197440,7.8,1229.1,0.0
269,25455,98,20439100,197440,7.2,1103.3,0.0
274,25455,93,20445008,197440,7.7,1217.6,0.0
279,25455,97,20312992,197440,7.4,1134.4,0.0
284,25455,82,21176568,197440,7.5,1182.8,0.0
289,25455,78,19846616,197440,6.6,938.6,0.0
296,25455,12,19774036,197440,7.7,1180.3,0.0
301,25455,67,19733180,197440,7.1,1096.9,0.0
306,25455,90,19483608,197440,7.5,1155.1,0.0
312,25455,89,20224848,197440,7.4,1142.7,0.0
317,25455,87,20476436,197440,7.7,1109.5,0.0
322,25455,82,20473864,197440,7.3,1107.4,0.0
327,25455,99,21344252,197440,7.6,1136.1,0.0
332,25455,6,21131892,197440,7.5,1068.9,0.0
337,25455,61,21903160,197440,7.2,1074.6,0.0
343,25455,5,21866368,197440,6.8,1002.5,0.0
348,25455,76,22552564,197440,6.8,1038.3,0.0
353,25455,99,23300852,197440,8.0,1215.1,0.0
358,25455,67,21955252,197440,7.7,1191.8,0.0
363,25455,100,22233360,197440,8.5,1325.4,0.0
368,25455,94,21427980,197440,8.0,1265.6,0.0
373,25455,86,22920960,197440,8.7,1332.2,0.0
379,25455,85,22159016,197440,7.9,1232.6,0.0
384,25455,0,24716960,197440,6.7,989.7,0.0
389,25455,0,24323036,197440,7.1,1038.2,0.0
394,25455,67,20253408,197440,7.4,1021.7,0.0
399,25455,40,21726512,197440,9.4,1342.5,0.0
404,25455,27,21279376,197440,8.3,1285.2,0.0
409,25455,10,19633004,197440,7.6,1111.4,0.0
416,25455,76,20890448,197440,7.6,1172.4,0.0
421,25455,67,23422644,197440,7.3,1071.5,0.0
426,25455,15,24721208,197440,7.6,1188.1,0.0
432,25455,68,22287684,197440,6.8,1022.7,0.0
437,25455,0,22400308,197440,8.1,1196.9,0.0
442,25455,60,20023096,197440,8.2,1312.6,0.0
447,25455,99,20303952,197440,9.4,1352.1,0.0
452,25455,79,20110848,197440,8.9,1245.2,0.0
457,25455,66,22351476,197440,8.0,1229.6,0.0
462,25455,35,23366388,197440,7.7,1195.9,0.0
468,25455,0,23922312,197440,7.1,1025.8,0.0
473,25455,0,24336928,197440,7.9,1242.5,0.0
478,25455,9,21112196,197440,8.0,1123.9,0.0
483,25455,57,21287984,197440,9.1,1245.2,0.0
488,25455,76,19830712,197440,8.6,1351.5,0.0
493,25455,93,20245364,197440,8.7,1282.8,0.0
498,25455,74,21010668,197440,7.8,1245.2,0.0
504,25455,96,23598944,197440,7.2,1084.0,0.0
509,25455,91,23616168,197440,7.6,1169.1,0.0
514,25455,43,22607096,197440,6.8,978.8,0.0
519,25455,0,22682876,197440,8.2,1299.2,0.0
524,25455,1,20194228,197440,7.7,1212.5,0.0
529,25455,0,22816024,197440,7.9,1177.7,0.0
536,25455,54,19974488,197440,7.9,1232.8,0.0
541,25455,99,20172892,197440,8.2,1271.7,0.0
546,25455,84,20037540,197440,8.1,1253.4,0.0
551,25455,100,22262836,197440,8.4,1305.8,0.0
556,25455,36,22161436,197440,7.3,1131.1,0.0
561,25455,0,24296684,197440,7.5,1057.1,0.0
567,25455,0,24471564,197440,7.1,1049.7,0.0
572,25455,75,20339056,197440,9.3,1207.8,0.0
577,25455,11,21065500,197440,8.7,1229.6,0.0
582,25455,81,19835916,197440,9.1,1371.1,0.0
587,25455,99,20902540,197440,8.6,1239.0,0.0
592,25455,95,22301428,197440,8.3,1154.9,0.0
597,25455,26,24683476,197440,7.3,949.9,0.0
603,25455,75,23418496,197440,8.1,1161.9,0.0
608,25455,11,21159844,197440,8.1,1129.6,0.0
613,25455,73,21428388,197440,8.3,1175.2,0.0
618,25455,67,19814604,197440,8.2,1180.3,0.0
623,25455,40,20414152,197440,8.7,1264.5,0.0
628,25455,88,20893428,197440,8.3,1204.3,0.0
633,25455,34,22830696,197440,7.6,1074.3,0.0
639,25455,0,23348064,197440,8.3,1194.6,0.2
644,25455,0,22653408,197440,8.9,1133.3,0.0
649,25455,74,23495088,197440,8.7,1135.7,0.0
656,25455,58,21176260,197440,8.0,1067.6,0.0
661,25455,39,20056616,197440,8.0,1120.8,0.0
666,25455,100,19729664,197440,7.9,1138.7,0.0
671,25455,40,22477188,197440,9.0,1291.8,0.0
676,25455,48,22648088,197440,8.8,1324.5,0.0
682,25455,0,24676816,197440,7.8,973.8,0.0
687,25455,67,22008380,197440,7.6,1079.7,0.0
692,25455,67,19988384,197440,8.5,1216.3,0.0
697,25455,100,19983152,197440,9.8,1396.5,0.0
702,25455,91,20146200,197440,8.7,1293.4,0.0
707,25455,76,22289332,197440,8.3,1186.0,0.0
712,25455,94,22273736,197440,8.1,1183.6,0.0
718,25455,0,23424100,197440,7.6,1077.7,0.0
723,25455,98,21975804,197440,9.1,1345.1,0.0
728,25455,0,21523136,197440,7.7,1094.2,0.0
733,25455,16,20750212,197440,8.0,1134.4,0.0
738,25455,48,20048628,197440,8.0,1171.7,0.0
743,25455,66,20990180,197440,9.0,1281.4,0.0
749,25455,93,20970628,197440,10.2,1259.8,0.0
754,25455,2,24033892,197440,9.0,1124.0,0.0
759,25455,17,24511648,197440,8.8,1205.3,0.0
764,25455,29,22321828,197440,7.7,1099.4,0.0
769,25455,0,22220396,197440,8.3,1169.8,0.0
774,25455,24,20142052,197440,7.4,1028.0,0.0
780,25455,71,20954864,197440,9.7,1461.7,0.0
785,25455,97,20958916,197440,8.3,1222.1,0.0
790,25455,62,22499596,197440,7.6,1070.0,0.0
795,25455,36,22644316,197440,8.7,1316.4,0.0
800,27183,70,22520296,197440,11.0,1581.6,0.0
805,27311,26,23492812,197440,9.2,1399.6,0.0
811,27311,100,22226720,197440,9.2,1378.0,0.0
816,27311,22,25451852,197440,9.0,1341.6,0.0
821,27311,32,23711524,197440,7.2,1003.5,0.0
826,27311,98,23782476,197440,8.7,1302.1,0.0
831,27311,94,23590144,197440,8.7,1285.1,0.0
836,27311,12,21737396,197440,9.7,1479.0,0.0
841,27311,66,22183228,197440,9.9,1499.8,0.0
847,27311,0,22170328,197440,9.1,1370.1,0.0
852,27311,24,21507128,197440,11.2,1477.2,0.0
857,27311,89,18876500,197440,9.2,1497.5,0.0
862,27311,81,21669060,197440,8.2,1302.1,0.0
867,27311,59,21165936,197440,8.7,1341.0,0.0
872,27311,65,20451256,197440,7.4,1163.3,0.0
877,27311,80,20989700,197440,9.1,1473.8,0.0
883,27311,0,24430388,197440,8.0,1234.6,0.0
888,27311,79,23731020,197440,7.7,1201.6,0.0
893,27311,45,24054612,197440,8.6,1332.6,0.0
898,27311,96,22106928,197440,7.5,1161.3,0.0
903,27311,86,18846252,197440,8.9,1429.7,0.0
908,27311,76,22895048,197440,8.3,1328.7,0.0
913,27311,5,25947708,197440,7.9,1108.2,0.0
918,27311,0,26973380,197440,8.1,1116.0,0.0
924,27311,89,20934808,197440,8.4,1286.2,0.0
929,27311,43,22130280,197440,8.5,1329.5,0.0
934,27311,97,20180544,197440,8.9,1415.1,0.0
939,27311,69,22523504,197440,7.9,1230.5,0.0
944,27311,0,23146980,197440,8.8,1414.7,0.0
949,27311,0,24391344,197440,8.6,1369.4,0.0
954,27311,5,24250248,197440,8.1,1275.3,0.0
960,27311,0,21838884,197440,8.5,1357.3,0.0
965,27311,65,19749744,197440,8.5,1370.7,0.0
970,27311,26,18920052,197440,8.0,1214.6,0.0
975,27311,3,20795496,197440,8.2,1316.6,0.0
980,27311,79,20697916,197440,8.1,1281.9,0.0
985,27311,10,22622840,197440,7.6,1189.7,0.0
991,27311,14,21281300,197440,8.8,1167.6,0.0
996,27311,55,21374612,197440,9.1,1210.4,0.0
1001,27311,92,20654048,197440,9.4,1494.2,0.0
1006,27311,59,24641088,197440,8.9,1420.8,0.0
1011,27311,30,23067564,197440,7.2,1066.4,0.0
1016,27311,0,23119900,197440,9.4,1486.0,0.0
1021,27311,10,24253024,197440,9.1,1485.9,0.0
1027,27311,67,21482248,197440,9.5,1522.7,0.0
1032,27311,73,18904032,197440,8.8,1412.0,0.0
1037,27311,78,20718812,197440,8.0,1280.8,0.0
1042,27311,30,20668692,197440,7.1,1038.3,0.0
1047,27311,0,21064676,197440,8.7,1410.1,0.0
1052,27311,76,24095656,197440,8.0,1275.2,0.0
1057,27311,0,25509300,197440,6.7,1000.0,0.0
1063,27311,0,25476408,197440,6.1,875.6,0.0
1068,27311,87,22341552,197440,7.8,1226.2,0.0
1073,27311,64,20428316,197440,8.2,1298.6,0.0
1078,27311,97,19186816,197440,8.2,1285.8,0.0
1083,27311,98,19604748,197440,8.3,1320.7,0.0
1088,27311,97,21490448,197440,8.4,1344.1,0.0
1093,27311,80,20572884,197440,9.4,1531.4,0.0
1098,27311,41,20562536,197440,9.3,1522.9,0.0
1104,27311,0,21852840,197440,8.1,1277.2,0.0
1109,27311,63,21247720,197440,8.9,1435.0,0.0
1114,27311,67,23314548,197440,7.0,1087.5,0.0
1119,27311,54,22631284,197440,8.9,1438.9,0.0
1124,27311,21,21520056,197440,7.8,1238.1,0.0
1129,27311,68,22389048,197440,8.9,1434.3,0.0
1136,27311,7,19804752,197440,11.9,1526.0,0.0
1141,27311,66,20783776,197440,8.8,1266.5,0.0
1146,27311,43,24129708,197440,8.5,1258.1,0.0
1151,27311,0,24971204,197440,9.2,1377.5,0.0
1156,27311,43,21580480,197440,8.9,1342.7,0.0
1161,27311,91,19356832,197440,9.1,1363.7,0.0
1166,27311,99,21123584,197440,9.2,1323.5,0.0
1172,27311,0,26424300,197440,7.7,1097.3,0.0
1177,27311,94,23315228,197440,7.8,1125.0,0.0
1182,27311,98,22951984,197440,9.2,1361.8,0.0
1187,27311,1,23474548,197440,9.0,1296.9,0.0
1192,27311,0,25006424,197440,8.8,1318.5,0.0
1197,27311,0,24355548,197440,7.7,1093.8,0.0
1203,27311,0,24951676,197440,8.8,1314.8,0.0
1208,27311,0,24750408,197440,8.0,1177.0,0.0
1213,27311,66,23294840,197440,9.1,1370.0,0.0
1218,27311,0,23375164,197440,9.8,1413.2,0.2
1223,27311,24,24633536,197440,10.0,1440.7,0.0
1228,27311,93,23460768,197440,9.4,1294.4,0.0
1233,27311,19,20046424,197440,11.4,1254.8,0.0
1239,27311,74,21067872,197440,11.1,1393.6,0.0
1244,27311,4,24246272,197440,7.9,1061.6,0.0
1249,27311,0,26505100,197440,8.2,1187.9,0.0
1254,27311,0,24246100,197440,8.6,1219.1,0.0
1259,27311,100,23074856,197440,8.1,1176.3,0.0
1265,27311,64,21663712,197440,9.1,1380.2,0.0
1270,27311,52,20047596,197440,8.6,1265.6,0.0
1275,27311,3,23922708,197440,9.0,1349.5,0.0
1280,27311,41,22019116,197440,9.3,1396.9,0.0
1285,27311,44,20278932,197440,8.8,1247.2,0.0
1290,27311,74,19603680,197440,8.8,1304.7,0.0
1296,27311,55,18770960,197440,7.2,982.3,0.0
1301,27311,70,23009832,197440,9.4,1379.8,0.0
1306,27311,6,24541928,197440,8.0,1167.1,0.0
1311,27311,89,22138136,197440,8.5,1263.5,0.0
1316,27311,43,22971104,197440,9.0,1332.8,0.0
1321,27311,69,23677088,197440,9.1,1370.9,0.0
1326,27311,11,22665052,197440,9.9,1510.7,0.0
1332,27311,70,24189656,197440,9.4,1438.9,0.0
1337,27311,0,24089420,197440,9.7,1481.6,0.0
1342,27311,0,23904268,197440,9.5,1409.2,0.0
1347,27311,0,24700908,197440,9.9,1333.6,0.0
1352,27311,0,22283352,197440,8.7,1177.6,0.0
1357,27311,0,21609352,197440,10.0,1128.0,0.0
1362,27311,0,26073508,197440,7.9,1024.8,0.0
1368,27311,31,22794480,197440,9.1,1360.9,0.0
1373,27311,55,23233648,197440,9.6,1395.7,0.0
1378,27311,79,20858804,197440,10.4,1622.9,0.0
1383,27311,59,22520392,197440,9.0,1341.9,0.0
1388,27311,77,23584548,197440,9.0,1350.6,0.0
1393,27311,0,26394812,197440,9.3,1405.7,0.0
1399,27311,0,25421040,197440,8.7,1265.4,0.0
1404,27311,0,21869232,197440,9.5,1382.9,0.0
1409,27311,20,21074472,197440,10.3,1499.2,0.0
1414,27311,96,20593332,197440,7.8,1101.0,0.0
1419,27311,76,21179996,197440,8.2,1205.7,0.0
1424,27311,77,23489904,197440,8.4,1243.0,0.0
1429,27311,39,23754324,197440,8.0,1157.1,0.0
1434,27311,0,23573940,197440,9.8,1367.5,0.0
1440,27311,14,21845788,197440,9.6,1293.8,0.0
1445,27311,65,22028612,197440,9.5,1448.9,0.0
1450,27311,58,21344892,197440,9.1,1352.3,0.0
1455,27311,57,20518224,197440,10.3,1476.4,0.0
1460,27311,67,22280812,197440,10.6,1528.2,0.0
1465,27311,99,20030504,197440,8.0,1279.3,0.0
1470,27311,73,22972896,197440,8.1,1282.1,0.0
1476,27311,0,24177920,197440,8.4,1307.4,0.0
1481,27311,0,24582644,197440,7.8,1221.4,0.0
1486,27311,0,23134112,197440,8.5,1356.1,0.0
1491,27311,1,23285536,197440,7.5,1100.6,0.0
1496,27311,0,23801032,197440,9.5,1545.9,0.0
1501,27311,0,23381144,197440,9.5,1553.5,0.0
1507,27311,85,21048208,197440,9.0,1416.1,0.0
1512,27311,79,20045140,197440,10.5,1521.8,0.0
1517,27311,0,25375352,197440,8.0,1269.1,0.0
1522,27311,0,26299688,197440,8.5,1346.4,0.0
1527,27311,0,23434836,197440,8.8,1316.0,0.0
1532,27311,0,23425552,197440,10.9,1542.2,0.0
1537,27311,97,20074064,197440,9.5,1515.2,0.0
1542,27311,83,21537964,197440,8.4,1304.9,0.0
1548,27311,63,19927340,197440,7.4,1107.0,0.0
1553,27311,65,21077044,197440,6.8,1048.2,0.0
1558,27311,0,21878060,197440,9.1,1460.0,0.0
1563,27311,55,23077432,197440,8.8,1404.5,0.0
1568,27311,59,24399488,197440,8.5,1371.7,0.0
1573,27311,5,24158176,197440,8.9,1366.6,0.0
1579,27311,66,23929692,197440,8.7,1405.3,0.0
1584,27311,66,20997680,197440,8.0,1264.8,0.0
1589,27311,25,20371052,197440,8.0,1274.4,0.0
1594,27311,68,19904572,197440,8.6,1375.0,0.0
1599,27311,64,22528528,197440,9.2,1500.6,0.0
1604,27311,96,21390928,197440,8.6,1358.9,0.0
1609,27311,42,20977480,197440,8.8,1387.5,0.0
1615,27311,0,21208004,197440,8.1,1256.5,0.0
1620,27311,42,24933024,197440,7.5,1150.9,0.0
1625,27311,0,23516344,197440,8.4,1299.8,0.0
1630,27311,10,22422036,197440,8.9,1437.1,0.0
1635,27311,0,23934636,197440,9.5,1543.8,0.0
1640,27311,0,24158644,197440,8.4,1333.7,0.0
1646,27311,22,21835880,197440,10.2,1389.3,0.0
1651,27311,72,22310724,197440,9.6,1275.7,0.0
1656,27311,64,21312296,197440,8.8,1278.8,0.0
1661,27311,81,20691572,197440,10.0,1543.9,0.0
1666,27311,0,24932084,197440,9.2,1397.5,0.0
1671,27311,3,24096900,197440,7.3,1028.1,0.0
1676,27311,0,24266660,197440,8.6,1252.9,0.0
1682,27311,44,21671464,197440,9.1,1356.3,0.0
1687,27311,79,23553976,197440,9.3,1411.3,0.0
1692,27311,85,23845280,197440,9.2,1392.2,0.0
1697,27311,91,23803728,197440,9.3,1349.1,0.0
1702,27311,14,21139304,197440,9.3,1336.3,0.0
1707,27311,77,20829412,197440,9.7,1506.8,0.0
1713,27311,29,20918808,197440,10.1,1554.4,0.0
1718,27311,97,19335076,197440,8.3,1195.3,0.0
1723,27311,26,22893428,197440,8.5,1230.1,0.0
1728,27311,64,23126900,197440,9.4,1396.3,0.0
1735,27311,0,26782812,197440,8.6,1244.4,0.0
1740,27311,0,26002076,197440,7.9,1081.1,0.0
1745,27311,66,22283516,197440,8.6,1281.6,0.0
1750,27311,51,18912720,197440,10.9,1224.4,0.0
1755,27311,96,22597112,197440,8.0,1264.1,0.0
1760,27311,28,22488912,197440,7.6,1172.1,0.0
1766,27311,66,24657420,197440,8.6,1365.4,0.0
1771,27311,95,24693464,197440,8.2,1241.1,0.0
1776,27311,0,26886364,197440,8.8,1416.2,0.0
1781,27311,75,22800424,197440,9.1,1446.4,0.0
1786,27311,35,24893768,197440,8.4,1349.9,0.0
1791,27311,0,24160452,197440,7.8,1212.3,0.0
1796,27311,74,22944508,197440,8.2,1296.1,0.0
1801,27311,4,22585040,197440,9.4,1526.3,0.0
1807,27311,0,23025492,197440,8.3,1334.7,0.0
1812,27311,18,22496896,197440,8.8,1415.5,0.0
1817,27311,0,22861304,197440,8.6,1366.3,0.0
1822,27311,14,23121668,197440,9.6,1579.3,0.0
1827,27311,78,22091944,197440,9.2,1460.3,0.0
1832,27311,1,24079508,197440,8.8,1416.3,0.0
1838,27311,0,23060032,197440,8.8,1419.3,0.0
1843,27311,0,22581772,197440,11.6,1377.1,0.0
1848,27311,2,22314672,197440,10.0,1460.8,0.0
1853,27311,0,23545852,197440,6.5,883.1,0.0
1858,27311,67,22817244,197440,8.8,1267.8,0.0
1863,27311,88,19581844,197440,9.2,1391.6,0.0
1868,27311,98,19882100,197440,8.9,1342.3,0.0
1874,27311,80,19781808,197440,8.4,1208.2,0.0
1879,27311,84,21008904,197440,9.1,1357.7,0.0
1884,27311,15,23568452,197440,9.1,1357.2,0.0
1889,27311,0,23928456,197440,9.4,1379.3,0.0
1894,27311,0,22231732,197440,10.4,1584.6,0.0
1899,27311,36,22015072,197440,9.4,1396.5,0.0
1904,27311,93,22484848,197440,9.3,1340.9,0.0
1909,27311,0,21918172,197440,7.2,991.3,0.0
1915,27311,99,21608620,197440,10.1,1561.0,0.0
1920,27311,90,23834184,197440,9.2,1397.7,0.2
1925,27311,0,24994244,197440,7.6,1104.3,0.0
1930,27311,64,24293872,197440,7.8,1101.4,0.0
1935,27311,0,23625864,197440,8.6,1218.8,0.0
1940,27311,68,21764868,197440,8.6,1279.8,0.0
1945,27311,38,22053532,197440,9.8,1467.0,0.0
1951,27311,0,22982456,197440,10.7,1438.1,0.0
1956,27311,67,21444380,197440,12.3,1396.7,0.0
1961,27311,70,20562640,197440,12.2,1396.3,0.0
1966,27311,0,22327504,197440,8.9,1195.9,0.0
1971,27311,60,22380184,197440,9.5,1346.0,0.0
1976,27311,1,20687260,197440,8.7,1257.3,0.0
1982,27311,0,25074700,197440,8.0,1041.2,0.0
1987,27311,68,20880036,197440,10.5,1425.4,0.0
1992,27311,36,20933948,197440,8.9,1288.3,0.0
1997,27311,78,22555408,197440,10.0,1359.2,0.0
2002,27311,26,26300612,197440,8.6,1052.4,0.0
2007,27311,2,25691268,197440,8.8,912.3,0.0
2012,27311,0,25486696,197440,9.4,1448.1,0.0
2017,27311,40,24209900,197440,8.7,1410.4,0.0
2023,27311,97,19442088,197440,11.2,1431.4,0.0
2028,27311,81,21220972,197440,11.6,1310.1,0.0
2033,27311,96,23383232,197440,8.7,1200.6,0.0
2038,27311,81,22978668,197440,8.4,1241.8,0.0
2043,27311,66,22775288,197440,9.2,1393.0,0.0
2048,27311,68,20889800,197440,8.1,1169.3,0.0
2053,27311,63,19213384,197440,8.3,1170.8,0.0
2059,27311,18,19501588,197440,8.0,1173.4,0.0
2064,27311,97,21028444,197440,10.2,1576.4,0.0
2069,27311,77,21072472,197440,10.1,1437.4,0.0
2074,27311,48,22174980,197440,10.5,1426.0,0.0
2079,27311,49,24147880,197440,9.0,1267.0,0.0
2084,27311,0,22850416,197440,8.7,1268.2,0.0
2089,27311,37,24031564,197440,8.8,1297.3,0.0
2096,27311,0,25726164,197440,7.5,1051.9,0.0
2101,27311,0,25074220,197440,7.7,1078.4,0.0
2106,27311,43,19223540,197440,8.6,1252.4,0.0
2111,27311,35,21037780,197440,8.8,1309.7,0.0
2116,27311,0,23170100,197440,8.4,1230.1,0.0
2122,27311,73,21637880,197440,9.5,1416.7,0.0
2127,27311,0,22942132,197440,10.3,1380.0,0.0
2132,27311,0,23573988,197440,10.9,1390.6,0.0
2137,27311,0,24426120,197440,8.4,1335.3,0.0
2142,27311,19,21176680,197440,9.1,1480.2,0.0
2147,27311,100,20481972,197440,9.1,1465.0,0.0
2152,27311,0,24791400,197440,7.4,1166.4,0.0
2158,27311,2,20229840,197440,8.1,1295.1,0.0
2163,27311,15,22154568,197440,8.5,1355.1,0.0
2168,27311,50,21791820,197440,9.2,1485.8,0.0
2173,27311,68,18905964,197440,7.8,1179.8,0.0
2178,27311,85,18903056,197440,7.5,1152.7,0.0
2183,27311,94,19148880,197440,7.6,1167.8,0.0
2189,27311,0,22506168,197440,8.0,1265.5,0.0
2194,27311,59,22348248,197440,6.8,1015.8,0.0
2199,27311,68,23131324,197440,8.8,1392.0,0.0
2204,27311,19,24174876,197440,8.7,1381.0,0.0
2209,27311,54,20686788,197440,8.7,1366.2,0.0
2216,27311,94,21074636,197440,7.7,1195.3,0.0
2221,27311,94,22142780,197440,8.0,1262.3,0.0
2226,27311,82,18786408,197440,6.3,908.3,0.0
2231,27311,0,21032124,197440,8.2,1282.0,0.0
2236,27311,99,22893424,197440,8.4,1340.5,0.0
2241,27311,0,27138976,197440,6.3,905.7,0.0
2247,27311,66,22116044,197440,7.0,1049.3,0.0
2252,27311,70,19481236,197440,8.5,1278.6,0.0
2257,27311,93,22094700,197440,8.7,1393.9,0.0
2262,27311,6,26871632,197440,8.4,1313.8,0.0
2267,27311,0,25502744,197440,6.2,901.4,0.0
2272,27311,68,19121248,197440,7.5,1173.0,0.0
2277,27311,96,20760980,197440,8.5,1355.1,0.0
2283,27311,99,20251984,197440,8.9,1427.2,0.0
2288,27311,57,20866152,197440,7.5,1161.8,0.0
2293,27311,5,19125988,197440,6.6,992.0,0.0
2298,27311,69,20525252,197440,8.1,1298.4,0.0
2303,27311,98,20017280,197440,11.1,1395.9,0.0
2308,27311,50,23288040,197440,10.2,1194.4,0.0
2313,27311,89,22825096,197440,8.6,1159.2,0.0
2319,27311,35,22109996,197440,9.6,1413.8,0.0
2324,27311,0,22799124,197440,10.3,1495.7,0.0
2329,27311,95,22849432,197440,10.1,1486.6,0.0
2335,27311,24,23350256,197440,9.3,1373.8,0.0
2340,27311,0,24548852,197440,9.9,1341.9,0.0
2345,27311,66,23648504,197440,11.0,1406.0,0.0
2350,27311,85,22647136,197440,10.9,1239.4,0.0
2355,27311,99,20424908,197440,9.8,1421.9,0.0
2360,27311,97,22189008,197440,8.7,1394.7,0.0
2366,27311,15,24112080,197440,8.3,1327.0,0.0
2371,27311,0,24382820,197440,7.3,1134.8,0.0
2376,27311,0,23735212,197440,8.4,1274.4,0.0
2381,27311,96,22657176,197440,8.0,1255.3,0.0
2386,27311,2,21467748,197440,8.8,1414.8,0.0
2391,27311,0,21830504,197440,8.8,1412.9,0.0
2396,27311,0,23602196,197440,6.9,1051.9,0.0
2402,27311,0,23614592,197440,8.6,1344.8,0.0
2407,27311,70,24595116,197440,7.8,1218.1,0.0
2412,27311,64,20218952,197440,8.5,1312.6,0.0
2417,27311,88,19642912,197440,8.9,1419.9,0.0
2422,27311,81,19143676,197440,8.1,1244.9,0.0
2427,27311,81,22120472,197440,8.2,1295.7,0.0
2432,27311,66,19370620,197440,7.6,1123.9,0.0
2438,27311,86,19481640,197440,7.8,1197.3,0.0
2443,27311,92,22848936,197440,9.0,1438.7,0.0
2448,27311,35,20496220,197440,8.0,1242.1,0.0
2454,27311,41,20318888,197440,8.3,1290.7,0.0
2460,27311,43,19644016,197440,7.4,1141.7,0.0
2465,27311,73,20525536,197440,8.4,1315.6,0.0
2470,27311,30,19881968,197440,8.1,1262.5,0.0
2475,27311,78,19764080,197440,9.1,1311.3,0.0
2480,27311,97,20514868,197440,9.9,1426.0,0.0
2485,27311,4,22505820,197440,8.7,1383.6,0.0
2490,27311,0,24433540,197440,7.5,1152.8,0.0
2496,27311,95,23188820,197440,8.4,1304.7,0.0
2501,27311,0,22429680,197440,9.2,1451.4,0.0
2506,27311,74,19366956,197440,9.2,1505.4,0.0
2511,27311,92,20771452,197440,10.3,1222.4,0.0
2516,27311,85,22253756,197440,7.9,1040.6,0.0
2521,27311,0,24263276,197440,7.8,1108.3,0.0
2526,27311,12,24890148,197440,8.4,1191.8,0.0
2532,27311,66,22676480,197440,9.2,1274.6,0.0
2537,27311,69,19752264,197440,9.3,1314.2,0.0
2542,27311,0,21773668,197440,10.5,1319.6,0.0
2547,27311,99,19315500,197440,11.0,1454.9,0.0
2552,27311,0,23178008,197440,10.1,1337.0,0.0
2557,27311,0,23411140,197440,10.9,1447.9,0.0
2562,27311,0,23828764,197440,8.9,1421.3,0.0
2568,27311,89,21881972,197440,9.3,1468.9,0.0
2573,27311,100,21848592,197440,7.4,1113.0,0.0
2578,27311,10,24829212,197440,8.2,1298.4,0.2
2583,27311,0,24625148,197440,7.3,1130.0,0.0
2588,27311,0,20916464,197440,8.0,1232.0,0.0
2593,27311,30,23948244,197440,8.2,1306.0,0.0
2598,27311,0,23924532,197440,8.8,1432.6,0.0
2604,27311,20,22559660,197440,8.6,1371.0,0.0
2609,27311,57,22250864,197440,12.4,1373.0,0.2
2614,27311,38,22112604,197440,10.6,1324.0,0.0
2619,27311,7,23818764,197440,9.5,1334.1,0.0
2624,27311,93,23182452,197440,9.1,1371.7,0.0
2629,27311,96,23281936,197440,8.9,1315.8,0.0
2634,27311,78,24381600,197440,8.5,1245.9,0.0
2640,27311,91,23800548,197440,8.1,1176.4,0.0
2645,27311,0,23544744,197440,8.3,1198.4,0.0
2650,27311,0,23535880,197440,8.4,1237.5,0.0
2655,27311,91,20195108,197440,8.8,1311.1,0.0
2660,27311,6,19717676,197440,8.7,1235.9,0.0
2665,27311,71,21225876,197440,9.4,1391.6,0.0
2670,27311,44,20957432,197440,9.5,1451.5,0.0
2676,27311,4,20501560,197440,7.7,1096.9,0.0
2681,27311,79,20668404,197440,9.6,1464.3,0.0
2686,27311,70,22507256,197440,8.6,1284.3,0.0
2691,27311,0,23686216,197440,9.2,1369.4,0.0
2696,27311,11,23674940,197440,9.3,1399.8,0.0
2701,27311,64,21025768,197440,9.7,1493.0,0.0
2706,27311,54,19481336,197440,8.8,1270.8,0.0
2712,27311,84,20029700,197440,9.0,1326.4,0.0
2717,27311,64,21555968,197440,11.8,1403.5,0.0
2722,27311,74,21619012,197440,10.8,1273.9,0.0
2727,27311,79,23659768,197440,9.0,1274.1,0.0
2732,27311,99,21557948,197440,9.2,1321.7,0.0
2737,27311,0,25296704,197440,8.2,1143.5,0.0
2742,27311,0,23230928,197440,6.5,844.9,0.0
2748,27311,1,22130340,197440,9.5,1430.9,0.0
2753,27311,68,20506608,197440,8.7,1265.8,0.0
2758,27311,93,19444692,197440,8.1,1196.9,0.0
2763,27311,81,18902344,197440,8.7,1259.8,0.0
2768,27311,98,20594848,197440,8.0,1145.0,0.0
2773,27311,73,24324628,197440,8.3,1184.0,0.0
2778,27311,96,24197572,197440,7.3,972.1,0.0
2784,27311,16,22221336,197440,9.4,1384.4,0.0
2789,27311,4,21490144,197440,9.2,1357.5,0.0
2794,27311,20,20587792,197440,9.4,1422.1,0.0
2799,27311,83,22010140,197440,8.3,1223.2,0.0
2804,27311,10,25370368,197440,7.9,1138.8,0.0
2809,27311,0,25684880,197440,7.2,960.3,0.0
2815,27311,0,25079628,197440,7.7,1085.2,0.0
2820,27311,60,23156008,197440,7.9,1119.8,0.0
2825,27311,68,19936708,197440,8.9,1288.7,0.0
2830,27311,86,19549964,197440,9.8,1364.3,0.0
2835,27311,45,23856116,197440,8.6,1115.7,0.0
2840,27311,0,22715872,197440,8.9,1458.1,0.0
2845,27311,82,22348692,197440,9.2,1490.8,0.0
2851,27311,67,21496288,197440,8.9,1417.7,0.0
2856,27311,0,21969572,197440,8.7,1320.2,0.0
2861,27311,57,20809912,197440,8.6,1384.7,0.0
2866,27311,0,23220312,197440,7.4,1122.4,0.0
2871,27311,50,21888580,197440,8.4,1336.7,0.0
2876,27311,86,21045796,197440,8.0,1265.0,0.0
2881,27311,70,23965192,197440,8.9,1427.3,0.0
2887,27311,97,22634860,197440,8.7,1408.7,0.0
2892,27311,28,22765044,197440,9.1,1448.6,0.0
2897,27311,77,23641660,197440,8.1,1284.8,0.0
2902,27311,0,25012452,197440,6.7,1014.6,0.0
2907,27311,0,24105040,197440,6.4,948.5,0.0
2912,27311,10,21877528,197440,8.9,1434.5,0.0
2917,27311,67,19572252,197440,7.5,1171.3,0.0
2923,27311,67,20777956,197440,7.8,1228.7,0.0
2928,27311,75,21243256,197440,8.4,1323.4,0.0
2933,27311,25,21829884,197440,10.6,1396.3,0.0
2938,27311,12,21723244,197440,12.2,1538.3,0.0
2943,27311,95,19702128,197440,9.5,1353.2,0.0
2948,27311,67,19475992,197440,9.1,1280.8,0.0
2954,27311,89,18898264,197440,9.4,1383.3,0.0
2959,27311,83,20739320,197440,9.2,1334.0,0.0
2964,27311,95,18850716,197440,6.5,799.4,0.0
2969,27311,76,20308600,197440,8.4,1156.2,0.0
2974,27311,1,21715056,197440,10.6,1456.1,0.0
2979,27311,55,23740316,197440,11.4,1251.1,0.0
2984,27311,0,23226132,197440,11.0,1271.7,0.0
2990,27311,39,21761940,197440,9.1,1473.8,0.0
2995,27311,14,23341712,197440,9.3,1410.4,0.0
3000,27311,32,21384336,197440,8.5,1205.8,0.0
3005,27311,48,21732600,197440,9.1,1469.9,0.0
3010,27311,96,21209408,197440,9.0,1449.1,0.0
3015,27311,99,21277904,197440,8.7,1402.9,0.0
3020,27311,24,21503216,197440,9.0,1459.8,0.0
3026,27311,98,20451808,197440,8.4,1319.6,0.0
3031,27311,91,21969160,197440,8.0,1246.0,0.0
3036,27311,9,21571836,197440,7.8,1219.4,0.0
3041,27311,95,20674556,197440,9.0,1453.1,0.0
3046,27311,70,20605520,197440,8.0,1257.7,0.0
3051,27311,97,19252876,197440,8.9,1338.4,0.0
3057,27311,41,20549924,197440,9.3,1213.6,0.0
3062,27311,97,19369408,197440,7.9,1175.4,0.0
3067,27311,24,22633444,197440,8.4,1354.0,0.0
3072,27311,90,20250504,197440,7.9,1208.0,0.0
3077,27311,4,22463780,197440,8.9,1392.8,0.0
3082,27311,12,22298772,197440,8.1,1274.6,0.0
3087,27311,91,22537356,197440,7.3,1127.6,0.0
3093,27311,3,23712236,197440,8.2,1286.2,0.0
3098,27311,3,24203400,197440,8.9,1113.0,0.0
3103,27311,0,23978792,197440,11.6,1334.7,0.0
3108,27311,0,22907252,197440,9.2,1271.8,0.0
3113,27311,0,21639408,197440,9.7,1472.4,0.0
3118,27311,73,21370848,197440,7.6,1076.9,0.0
3124,27311,2,22548132,197440,9.1,1344.4,0.0
3129,27311,0,24367468,197440,8.6,1272.0,0.0
3134,27311,31,22600268,197440,9.6,1467.6,0.0
3139,27311,41,22035432,197440,9.9,1524.0,0.0
3144,27311,94,19690800,197440,9.0,1341.4,0.0
3149,27311,89,19305524,197440,8.5,1257.1,0.0
3154,27311,72,20464624,197440,10.0,1269.8,0.0
3160,27311,86,21456908,197440,9.2,1258.4,0.0
3165,27311,95,19403972,197440,9.1,1329.8,0.0
3170,27311,38,19491692,197440,7.0,985.3,0.0
3176,27311,69,19506728,197440,8.8,1272.2,0.0
3181,27311,98,19801428,197440,8.9,1324.4,0.0
3186,27311,70,22332972,197440,8.8,1308.0,0.2
3192,27311,99,21034012,197440,9.1,1372.7,0.0
3197,27311,25,20570492,197440,8.6,1275.9,0.0
3202,27311,78,20897936,197440,8.4,1213.7,0.0
3207,27311,94,23687432,197440,8.4,1243.9,0.0
3212,27311,39,22273388,197440,10.1,1252.6,0.0
3217,27311,96,21616224,197440,9.5,1535.3,0.0
3222,27311,96,19908004,197440,8.1,1218.6,0.0
3227,27311,19,22482868,197440,7.8,1217.5,0.0
3233,27311,19,23919700,197440,8.0,1256.0,0.0
3238,27311,32,21744500,197440,7.3,1119.4,0.0
3243,27311,76,21913940,197440,8.5,1364.9,0.0
3248,27311,38,22058916,197440,8.3,1341.9,0.0
3253,27311,60,21255512,197440,7.0,1028.3,0.0
3258,27311,4,21939968,197440,8.1,1288.5,0.0
3263,27311,17,20022892,197440,8.7,1404.5,0.0
3269,27311,72,21035376,197440,8.4,1328.1,0.0
3274,27311,94,21476220,197440,8.3,1312.3,0.0
3279,27311,95,20818172,197440,8.0,1231.7,0.0
3284,27311,0,22614000,197440,8.0,1226.6,0.0
3289,27311,30,21037304,197440,7.7,1198.3,0.0
3295,27311,4,20733556,197440,7.6,1173.2,0.0
3300,27311,81,22383916,197440,8.6,1320.1,0.0
3305,27311,98,22278032,197440,7.3,1133.9,0.0
3310,27311,14,22326296,197440,7.8,1200.4,0.0
3315,27311,64,22840624,197440,9.3,1483.8,0.0
3321,27311,63,21613072,197440,7.6,1156.0,0.0
3326,27311,5,24271028,197440,7.5,1173.8,0.0
3331,27311,0,25844484,197440,7.0,1036.4,0.0
3336,27311,0,24805448,197440,6.5,984.6,0.0
3341,27311,0,24958836,197440,7.9,1179.8,0.0
3346,27311,0,22383108,197440,7.2,1107.2,0.0
3351,27311,44,20610168,197440,8.0,1277.3,0.0
3357,27311,0,22030504,197440,8.5,1360.7,0.0
3362,27311,99,19595692,197440,8.9,1403.5,0.0
3367,27311,0,22021924,197440,9.0,1428.0,0.0
3372,27311,68,22774480,197440,9.2,1422.5,0.0
3377,27311,49,23581208,197440,8.2,1300.8,0.0
3382,27311,68,20927248,197440,7.7,1153.2,0.0
3387,27311,68,20662432,197440,7.5,1199.4,0.0
3393,27311,64,18831108,197440,7.9,1227.7,0.0
3398,27311,96,19028836,197440,7.9,1259.7,0.0
3403,27311,19,19089292,197440,7.0,1057.9,0.0
3408,27311,93,22483388,197440,8.7,1376.0,0.0
3416,27311,95,22899952,197440,7.4,1130.5,0.0
3421,27311,45,22684824,197440,8.4,1361.7,0.0
3426,27311,0,22664904,197440,8.9,1412.0,0.0
3431,27311,18,21307368,197440,9.8,1519.1,0.0
3436,27311,45,20268340,197440,14.5,1352.1,0.0
3441,27311,18,22513660,197440,14.3,1292.0,0.0
3447,27311,99,21964548,197440,8.2,1274.7,0.0
3452,27311,89,21456776,197440,8.7,1403.5,0.0
3457,27311,12,20880728,197440,8.6,1353.2,0.0
3462,27311,14,22498544,197440,9.5,1471.5,0.0
3467,27311,10,23294156,197440,11.8,1411.0,0.0
3472,27311,0,22065304,197440,10.3,1340.8,0.0
3478,27311,41,22401020,197440,9.8,1371.7,0.0
3483,27311,2,23467960,197440,8.9,1283.8,0.0
3488,27311,0,21138744,197440,8.4,1190.9,0.0
3493,27311,64,20606076,197440,9.5,1337.7,0.0
3498,27311,65,20473296,197440,9.7,1456.6,0.0
3503,27311,73,19513100,197440,10.0,1270.5,0.0
3508,27311,76,20254084,197440,11.3,1411.3,0.0
3514,27311,29,23948268,197440,11.6,1427.7,0.0
3519,27311,97,23696768,197440,9.6,1279.2,0.0
3524,27311,97,22235092,197440,8.8,1410.3,0.0
3529,27311,0,22504048,197440,8.5,1328.6,0.0
3534,27311,14,21532272,197440,9.0,1451.2,0.0
3540,27311,16,23132048,197440,7.8,1195.0,0.0
3545,27311,0,25291804,197440,7.4,1140.9,0.0
3550,27311,0,24137320,197440,7.7,1208.4,0.0
3555,27311,2,21189972,197440,8.7,1378.4,0.0
3560,27311,86,21440472,197440,9.0,1441.2,0.0
3565,27311,80,22767404,197440,8.8,1403.9,0.0
3571,27311,100,20351024,197440,9.4,1303.9,0.0
3576,27311,61,21754168,197440,9.2,1347.0,0.0
3581,27311,7,23862608,197440,9.3,1505.5,0.0
3586,27311,38,21016888,197440,8.4,1268.9,0.0
3591,27311,93,19615632,197440,8.5,1357.9,0.0
3596,27311,88,20688748,197440,9.0,1461.9,0.0
3601,27311,87,20535388,197440,7.9,1240.3,0.0
3607,27311,93,24692004,197440,8.2,1285.0,0.0
3612,27311,3,25351316,197440,7.9,1242.3,0.0
3617,27311,95,23384580,197440,8.1,1283.5,0.0
3622,27311,0,23812348,197440,7.9,1243.2,0.0
3627,27311,36,21935092,197440,8.2,1269.1,0.0
3632,27311,36,21012548,197440,8.8,1425.4,0.0
3637,27311,7,22370868,197440,9.1,1454.6,0.0
3643,27311,62,21097868,197440,10.1,1424.8,0.0
3648,27311,68,21461512,197440,10.3,1366.1,0.0
3653,27311,60,20702724,197440,9.4,1369.8,0.0
3658,27311,80,19767072,197440,8.8,1275.6,0.0
3663,27311,98,20405788,197440,8.7,1287.7,0.0
3668,27311,31,21706544,197440,10.1,1528.2,0.0
3673,27311,82,20717280,197440,8.0,1143.3,0.0
3679,27311,0,25282588,197440,7.3,1035.9,0.0
3684,27311,5,25061080,197440,9.2,1363.5,0.0
3689,27311,0,22717688,197440,8.5,1251.1,0.0
3694,27311,0,21787820,197440,9.5,1273.7,0.0
3699,27311,0,21985304,197440,10.2,1363.7,0.0
3704,27311,91,19251932,197440,9.1,1280.8,0.0
3709,27311,81,18994040,197440,8.5,1223.3,0.0
3715,27311,66,22932400,197440,8.5,1245.1,0.0
3720,27311,99,21756804,197440,9.6,1456.8,0.0
3725,27311,31,22607776,197440,7.9,1151.3,0.0
3730,27311,98,20741044,197440,8.8,1287.5,0.0
3735,27311,94,21521504,197440,8.6,1286.2,0.0
3740,27311,87,22316176,197440,9.2,1388.5,0.0
3746,27311,10,24284816,197440,9.6,1407.6,0.0
3751,27311,100,22367608,197440,10.6,1450.3,0.0
3756,27311,49,23865756,197440,9.3,1395.9,0.0
3761,27311,0,23702520,197440,9.0,1458.3,0.0
3766,27311,1,23895132,197440,7.8,1212.1,0.0
3771,27311,0,25521324,197440,7.2,1050.7,0.0
3776,27311,32,21325208,197440,7.3,1112.9,0.0
3781,27311,57,19831212,197440,8.0,1195.9,0.0
3787,27311,35,21266664,197440,9.0,1402.7,0.0
3792,27311,52,20559072,197440,8.2,1332.8,0.0
3797,27311,81,19745060,197440,7.9,1229.2,0.0
3802,27311,90,20485280,197440,9.1,1411.2,0.0
3807,27311,99,20797716,197440,8.5,1358.1,0.0
3812,27311,99,21319240,197440,9.4,1497.1,0.0
3818,27311,0,22803460,197440,8.8,1425.7,0.0
3823,27311,29,24112196,197440,8.1,1215.9,0.0
3828,27311,26,20707124,197440,8.8,1413.6,0.0
3833,27311,94,22471012,197440,7.6,1187.4,0.0
3838,27311,76,23613924,197440,8.4,1341.9,0.0
3843,27311,80,22050132,197440,8.7,1380.3,0.0
3848,27311,28,22884264,197440,9.1,1470.9,0.0
3854,27311,0,25277412,197440,7.7,1219.2,0.0
3859,27311,0,24994380,197440,6.5,956.2,0.0
3864,27311,0,24079236,197440,6.7,985.4,0.0
3869,27311,77,20222116,197440,8.4,1263.1,0.0
3874,27311,0,24371212,197440,8.6,1266.3,0.0
3879,27311,41,22579716,197440,10.1,1550.7,0.0
3884,27311,25,22353092,197440,8.6,1326.4,0.0
3890,27311,0,22842864,197440,7.9,1201.2,0.0
3896,27311,67,23886752,197440,8.6,1352.4,0.0
3901,27311,71,21676576,197440,8.9,1420.0,0.0
3906,27311,0,22719260,197440,9.4,1521.8,0.0
3911,27311,97,21531560,197440,9.4,1490.3,0.0
3916,27311,66,22445476,197440,9.0,1459.0,0.0
3921,27311,66,24150248,197440,8.6,1397.7,0.0
3927,27311,0,23114000,197440,8.1,1243.7,0.0
3932,27311,0,25506264,197440,6.8,1023.8,0.0
3937,27311,0,22572804,197440,7.7,1217.9,0.0
3942,27311,23,19701416,197440,7.6,1167.6,0.0
3947,27311,73,19231480,197440,7.6,1111.6,0.0
3952,27311,96,18871980,197440,7.9,1228.2,0.0
3957,27311,45,21261672,197440,8.2,1274.6,0.0
3963,27311,97,20781396,197440,6.7,1009.9,0.0
3968,27311,46,22827356,197440,7.6,1174.4,0.0
3973,27311,17,21360332,197440,7.5,1048.7,0.0
3978,27311,62,20712400,197440,8.6,1384.7,0.0
3983,27311,93,20773440,197440,8.4,1321.6,0.0
3988,27311,95,20501752,197440,8.5,1348.3,0.0
3993,27311,26,21600984,197440,8.4,1356.3,0.0
3999,27311,10,23380700,197440,8.9,1408.3,0.0
4004,27311,81,21043564,197440,9.0,1458.4,0.0
4009,27311,57,20308044,197440,10.0,1031.2,0.0
4016,27311,98,19337496,197440,7.3,933.9,0.0
4021,27311,69,19392276,197440,6.3,779.7,0.0
4026,27311,80,19816644,197440,7.9,1056.1,0.0
4031,27311,65,18810888,197440,6.0,771.8,0.0
4036,27311,37,20501880,197440,8.0,950.1,0.0
4041,27311,87,18897068,197440,6.9,777.5,0.0
4046,27311,67,19752280,197440,6.3,836.3,0.0
4052,27311,88,19309828,197440,6.7,891.0,0.0
4057,27311,99,19250552,197440,7.4,1071.6,0.0
4062,27311,85,20937656,197440,7.7,1093.4,0.0
4067,27311,10,21718512,197440,9.1,1227.4,0.0
4072,27311,65,20874816,197440,9.0,1353.8,0.0
4077,27311,89,19853032,197440,8.7,1295.5,0.0
4082,27311,99,19819764,197440,9.7,1383.5,0.0
4088,27311,99,23791588,197440,10.5,1433.8,0.0
4093,27311,0,26211308,197440,7.8,1125.2,0.0
4098,27311,0,26009924,197440,7.6,1079.3,0.0
4103,27311,0,22410388,197440,8.5,1229.7,0.0
4108,27311,66,18922300,197440,8.3,1204.3,0.0
4113,27311,84,20755952,197440,8.8,1262.0,0.0
4118,27311,0,26431268,197440,9.7,987.8,0.0
4124,27311,0,26085916,197440,6.9,896.7,0.0
4129,27311,0,24611968,197440,7.6,1153.9,0.0
4135,27311,51,18995420,197440,7.8,1212.6,0.0
4140,27311,99,22753732,197440,8.0,1290.4,0.0
4145,27311,0,26493076,197440,6.6,1010.2,0.0
4150,27311,0,26227180,197440,8.3,947.6,0.0
4155,27311,0,21429276,197440,8.4,1169.4,0.0
4160,27311,95,18981784,197440,8.4,1191.8,0.0
4165,27311,49,24661804,197440,8.8,1291.8,0.0
4171,27311,0,26295340,197440,6.0,752.8,0.0
4176,27311,0,23962644,197440,7.3,1035.1,0.0
4181,27311,43,18936868,197440,8.2,1193.0,0.0
4186,27311,86,23401208,197440,9.1,1332.4,0.0
4191,27311,0,26580136,197440,6.4,853.0,0.0
4196,27311,0,25752536,197440,6.9,917.7,0.0
4201,27311,49,20094452,197440,8.9,1286.2,0.0
4207,27311,97,19639924,197440,8.2,1166.1,0.0
4212,27311,99,22711132,197440,8.3,1101.5,0.0
4218,27311,0,26342680,197440,18.7,869.1,0.0
4223,27311,0,23521140,197440,7.3,970.1,0.0
4228,27311,39,19242932,197440,8.5,1266.4,0.0
4233,27311,54,20950224,197440,9.0,1301.0,0.0
4238,27311,89,26519672,197440,9.6,1147.7,0.0
4243,27311,0,25580152,197440,7.1,977.7,0.0
4249,27311,86,22116176,197440,8.8,1233.6,0.0
4256,27311,98,22833952,197440,9.5,1150.8,0.0
4261,27311,78,23721760,197440,7.5,1121.2,0.0
4266,27311,0,25259884,197440,7.1,1098.2,0.2
4271,27311,0,25271480,197440,6.9,990.4,0.0
4276,27311,52,23252876,197440,7.3,1124.5,0.0
4282,27311,0,21885668,197440,7.7,1196.3,0.0
4287,27311,65,23321396,197440,7.7,1213.5,0.0
4292,27311,59,20469852,197440,7.5,1135.1,0.0
4297,27311,9,18902784,197440,7.4,1132.4,0.0
4302,27311,95,18861868,197440,7.2,1114.0,0.0
4307,27311,97,20491388,197440,9.5,1207.6,0.0
4312,27311,81,23735104,197440,10.9,1138.6,0.0
4317,27311,92,23650532,197440,8.0,1026.7,0.0
4323,27311,0,25423524,197440,8.4,1111.7,0.0
4328,27311,8,23568076,197440,7.8,1031.5,0.0
4333,27311,78,22959524,197440,9.6,1339.6,0.0
4338,27311,0,23796312,197440,9.3,1267.8,0.0
4343,27311,0,23805040,197440,9.8,1463.5,0.0
4348,27311,0,24017288,197440,9.7,1285.6,0.0
4354,27311,0,23320168,197440,9.1,1147.1,0.0
4359,27311,55,20970000,197440,10.2,1251.7,0.0
4364,27311,88,20575312,197440,8.7,1350.3,0.0
4369,27311,46,22305700,197440,8.4,1306.7,0.0
4374,27311,30,22554184,197440,7.5,1094.6,0.0
4380,27311,93,22090120,197440,8.9,1452.9,0.0
4385,27311,14,22864364,197440,9.3,1481.5,0.0
4390,27311,75,23221440,197440,8.4,1289.9,0.0
4395,27311,87,23324044,197440,9.1,1405.6,0.0
4400,27311,99,23529864,197440,8.4,1327.5,0.0
4405,27311,0,23509320,197440,9.4,1353.6,0.0
4411,27311,0,24268912,197440,10.7,1369.9,0.0
4416,27311,0,24504164,197440,8.5,1155.1,0.0
4421,27311,0,22691072,197440,8.3,1092.2,0.0
4426,27311,70,20525816,197440,7.9,1159.1,0.0
4431,27311,21,19292684,197440,8.0,1100.2,0.0
4436,27311,12,19083480,197440,7.4,1050.3,0.0
4441,27311,97,19743148,197440,7.2,996.9,0.0
4447,27311,99,20440920,197440,7.3,1031.6,0.0
4452,27311,85,21392792,197440,7.3,1009.9,0.0
4457,27311,93,22473548,197440,7.3,1025.4,0.0
4462,27311,76,23783888,197440,7.3,992.8,0.0
4467,27311,36,25042628,197440,7.2,973.8,0.0
4472,27311,0,25565908,197440,6.8,922.0,0.0
4477,27311,0,25326548,197440,6.4,854.2,0.0
4483,27311,67,22728552,197440,5.9,761.1,0.0
4488,27311,0,22883912,197440,7.4,1046.9,0.0
4493,27311,0,22770660,197440,7.7,982.3,0.0
4498,27311,0,24220376,197440,8.0,1079.1,0.0
4503,27311,0,22950248,197440,8.2,1125.8,0.0
4508,27311,0,22942432,197440,8.8,1318.1,0.0
4513,27311,50,22886404,197440,8.5,1209.7,0.0
4519,27313,11,23476296,197440,11.4,1255.6,0.0
4524,27313,42,21576464,197440,9.3,1247.1,0.0
4529,27313,93,24401788,197440,11.4,1383.8,0.0
4534,27313,76,23456208,197440,8.3,1160.2,0.0
4539,27313,0,25732856,197440,7.4,1022.1,0.0
4544,27313,38,30417872,197440,9.7,1474.7,0.0
4549,27313,69,23282740,197440,8.2,1125.4,0.0
4555,27313,0,25958404,197440,7.6,993.2,0.0
4560,27313,97,28334640,197440,6.9,787.6,0.0
4565,27313,31,30946304,197440,5.5,677.5,0.0
4570,27313,0,22712656,197440,5.7,671.0,0.0
4575,27313,90,22334504,197440,4.6,511.3,0.0
4580,27313,39,22211356,197440,4.6,489.9,0.0
4586,27313,0,22185244,197440,5.7,620.9,0.0
4591,27313,96,21790528,197440,4.8,544.5,0.0
4596,27313,69,21596336,197440,4.6,494.2,0.0
4601,27313,90,21377304,197440,6.1,627.2,0.0
4606,27313,71,21069716,197440,5.1,485.4,0.0
4611,27313,65,21285696,197440,5.4,592.4,0.0
4616,27313,99,20798924,197440,4.8,548.5,0.0
4621,27313,28,20742080,197440,4.7,511.7,0.0
4627,27313,80,20607740,197440,5.3,597.3,0.0
4632,27313,81,20285300,197440,4.4,455.4,0.0
4637,27313,3,20353024,197440,6.7,597.1,0.0
4642,27313,82,19862640,197440,6.6,492.2,0.0
4647,27313,35,19679540,197440,6.8,504.7,0.0
4652,27313,81,19723896,197440,5.9,658.8,0.0
4657,27313,99,19421488,197440,5.3,558.3,0.0
4663,27313,67,19136592,197440,5.3,609.6,0.0
4668,27313,94,18771852,197440,5.5,616.8,0.0
4673,27313,68,18659680,197440,5.3,545.6,0.0
4678,27313,100,18524196,197440,5.2,553.9,0.0
4683,27313,97,18177504,197440,4.5,465.9,0.0
4688,27313,50,18323416,197440,7.2,593.4,0.0
4693,27313,72,17808412,197440,7.3,615.4,0.0
4699,27313,68,17698784,197440,6.5,570.5,0.0
4704,27313,97,17611376,197440,4.4,564.7,0.0
4709,27313,97,17206200,197440,4.2,532.0,0.0
4714,27313,55,17194684,197440,4.1,510.3,0.0
4719,27313,94,16930920,197440,4.1,515.4,0.0
4724,27313,82,15860316,197440,4.7,582.3,0.0
4729,27313,0,0,,3.6,374.2,
```

### 5. The container's CPU quota and its throttling

`cgroup-limits.txt` was read once, after the second run; `cgroup-cpu-stat.txt` holds one reading a minute of
`/sys/fs/cgroup/cpu.stat`, each line the time in seconds since 1970 (UTC) and the file's counters, from 02:06:53Z to
the end of the second run. The counters count from the start of the container, so the first reading includes the
set-up and the run of 16 + 16 tokens. As the kernel's documentation of cgroup v2 names them (not read again for this
record): `cpu.max` is the quota of CPU time and the period it is counted over, in microseconds; in `cpu.stat`,
`usage_usec` is the CPU time that the container's processes used, `nr_periods` the periods counted, `nr_throttled`
those in which the container used up its quota and its processes waited for the next period, and `throttled_usec`
the time they were held back, as the kernel adds it up. The second command takes out the space that ends each line
of the file.

```
$ cat out/m8/gpu/cgroup-limits.txt
2026-11-24T03:24:02Z
== /sys/fs/cgroup/cpu.max
2304000 100000
== /sys/fs/cgroup/cpu.weight
20
== /sys/fs/cgroup/memory.max
734532730880
== /sys/fs/cgroup/memory.peak
cat: /sys/fs/cgroup/memory.peak: No such file or directory
== /sys/fs/cgroup/cpu.stat
usage_usec 70559719766
user_usec 61545775807
system_usec 9013943959
nr_periods 66688
nr_throttled 6825
throttled_usec 921135010
== nproc
192
$ sed 's/ *$//' out/m8/gpu/cgroup-cpu-stat.txt
1795486013 usage_usec 14244928698 user_usec 12439458119 system_usec 1805470578 nr_periods 21095 nr_throttled 1805 throttled_usec 193772919
1795486073 usage_usec 14906626778 user_usec 13009311414 system_usec 1897315364 nr_periods 21695 nr_throttled 1874 throttled_usec 200482429
1795486133 usage_usec 15585116771 user_usec 13599751756 system_usec 1985365015 nr_periods 22295 nr_throttled 1956 throttled_usec 208319064
1795486193 usage_usec 16252330678 user_usec 14176020113 system_usec 2076310564 nr_periods 22896 nr_throttled 2017 throttled_usec 216071934
1795486253 usage_usec 16967440359 user_usec 14776489085 system_usec 2190951274 nr_periods 23496 nr_throttled 2063 throttled_usec 224892344
1795486313 usage_usec 17704155154 user_usec 15397136739 system_usec 2307018415 nr_periods 24096 nr_throttled 2109 throttled_usec 231058009
1795486373 usage_usec 18442184611 user_usec 16023292906 system_usec 2418891705 nr_periods 24696 nr_throttled 2156 throttled_usec 237130112
1795486433 usage_usec 19156667347 user_usec 16625133352 system_usec 2531533995 nr_periods 25296 nr_throttled 2205 throttled_usec 243517259
1795486493 usage_usec 19859909060 user_usec 17219021777 system_usec 2640887282 nr_periods 25896 nr_throttled 2246 throttled_usec 249015264
1795486553 usage_usec 20590220615 user_usec 17833504770 system_usec 2756715845 nr_periods 26496 nr_throttled 2300 throttled_usec 259574218
1795486613 usage_usec 21303819176 user_usec 18438984095 system_usec 2864835080 nr_periods 27096 nr_throttled 2348 throttled_usec 265294416
1795486673 usage_usec 22104125961 user_usec 19139273047 system_usec 2964852913 nr_periods 27696 nr_throttled 2417 throttled_usec 275950371
1795486733 usage_usec 22896217417 user_usec 19835387257 system_usec 3060830160 nr_periods 28296 nr_throttled 2497 throttled_usec 288392673
1795486793 usage_usec 23678819943 user_usec 20523426837 system_usec 3155393105 nr_periods 28896 nr_throttled 2581 throttled_usec 302823942
1795486853 usage_usec 24464485251 user_usec 21217324617 system_usec 3247160634 nr_periods 29497 nr_throttled 2667 throttled_usec 317480529
1795486913 usage_usec 25212458159 user_usec 21873517474 system_usec 3338940684 nr_periods 30097 nr_throttled 2735 throttled_usec 326060650
1795486973 usage_usec 26040650243 user_usec 22605439517 system_usec 3435210726 nr_periods 30697 nr_throttled 2811 throttled_usec 341592289
1795487033 usage_usec 26807527540 user_usec 23276348905 system_usec 3531178635 nr_periods 31297 nr_throttled 2888 throttled_usec 351167850
1795487093 usage_usec 27569236642 user_usec 23945515454 system_usec 3623721187 nr_periods 31897 nr_throttled 2954 throttled_usec 360621785
1795487153 usage_usec 28336889890 user_usec 24620009178 system_usec 3716880712 nr_periods 32497 nr_throttled 3032 throttled_usec 370815638
1795487213 usage_usec 29143283958 user_usec 25329714576 system_usec 3813569381 nr_periods 33097 nr_throttled 3115 throttled_usec 384094053
1795487273 usage_usec 29936854404 user_usec 26024755264 system_usec 3912099139 nr_periods 33697 nr_throttled 3202 throttled_usec 395413368
1795487333 usage_usec 30756832030 user_usec 26749040849 system_usec 4007791181 nr_periods 34297 nr_throttled 3279 throttled_usec 408122074
1795487393 usage_usec 31568006042 user_usec 27459139183 system_usec 4108866859 nr_periods 34897 nr_throttled 3357 throttled_usec 422217499
1795487453 usage_usec 32375548353 user_usec 28167539214 system_usec 4208009138 nr_periods 35497 nr_throttled 3429 throttled_usec 435246860
1795487513 usage_usec 33182729610 user_usec 28872466422 system_usec 4310263188 nr_periods 36097 nr_throttled 3518 throttled_usec 447959406
1795487573 usage_usec 33989148335 user_usec 29577439153 system_usec 4411709182 nr_periods 36698 nr_throttled 3586 throttled_usec 459284884
1795487633 usage_usec 34773319649 user_usec 30263927572 system_usec 4509392076 nr_periods 37298 nr_throttled 3669 throttled_usec 470186922
1795487693 usage_usec 35599682243 user_usec 30988266337 system_usec 4611415906 nr_periods 37898 nr_throttled 3747 throttled_usec 482092377
1795487753 usage_usec 36412170144 user_usec 31699301224 system_usec 4712868920 nr_periods 38498 nr_throttled 3824 throttled_usec 492839570
1795487813 usage_usec 37179713396 user_usec 32373599663 system_usec 4806113732 nr_periods 39098 nr_throttled 3891 throttled_usec 503215944
1795487873 usage_usec 37950739645 user_usec 33049854585 system_usec 4900885060 nr_periods 39698 nr_throttled 3975 throttled_usec 512930135
1795487933 usage_usec 38714097197 user_usec 33725096990 system_usec 4989000206 nr_periods 40298 nr_throttled 4038 throttled_usec 520749728
1795487993 usage_usec 39507323403 user_usec 34417291502 system_usec 5090031900 nr_periods 40898 nr_throttled 4123 throttled_usec 534959090
1795488053 usage_usec 40271994905 user_usec 35094968359 system_usec 5177026546 nr_periods 41498 nr_throttled 4186 throttled_usec 542909469
1795488113 usage_usec 40984483735 user_usec 35718681962 system_usec 5265801773 nr_periods 42098 nr_throttled 4258 throttled_usec 550678508
1795488173 usage_usec 41775720815 user_usec 36416530242 system_usec 5359190573 nr_periods 42698 nr_throttled 4325 throttled_usec 564676709
1795488233 usage_usec 42559501406 user_usec 37106334018 system_usec 5453167388 nr_periods 43299 nr_throttled 4388 throttled_usec 576880951
1795488293 usage_usec 43314430187 user_usec 37766584337 system_usec 5547845850 nr_periods 43899 nr_throttled 4457 throttled_usec 585671030
1795488353 usage_usec 44087421028 user_usec 38440493615 system_usec 5646927412 nr_periods 44499 nr_throttled 4525 throttled_usec 596296704
1795488413 usage_usec 44898228222 user_usec 39154029917 system_usec 5744198305 nr_periods 45099 nr_throttled 4602 throttled_usec 608524903
1795488473 usage_usec 45676336932 user_usec 39836912280 system_usec 5839424652 nr_periods 45699 nr_throttled 4674 throttled_usec 618678384
1795488534 usage_usec 46472141766 user_usec 40537494776 system_usec 5934646989 nr_periods 46299 nr_throttled 4744 throttled_usec 628772480
1795488594 usage_usec 47221023657 user_usec 41185636846 system_usec 6035386810 nr_periods 46899 nr_throttled 4802 throttled_usec 637564918
1795488654 usage_usec 47937931372 user_usec 41813994376 system_usec 6123936996 nr_periods 47499 nr_throttled 4869 throttled_usec 645246850
1795488714 usage_usec 48733755382 user_usec 42512856484 system_usec 6220898898 nr_periods 48099 nr_throttled 4944 throttled_usec 658781954
1795488774 usage_usec 49515081708 user_usec 43200503224 system_usec 6314578483 nr_periods 48699 nr_throttled 5023 throttled_usec 669804885
1795488834 usage_usec 50284488948 user_usec 43873763615 system_usec 6410725332 nr_periods 49299 nr_throttled 5091 throttled_usec 678783278
1795488894 usage_usec 51087865964 user_usec 44582472214 system_usec 6505393749 nr_periods 49899 nr_throttled 5165 throttled_usec 690684780
1795488954 usage_usec 51845590842 user_usec 45248951299 system_usec 6596639542 nr_periods 50500 nr_throttled 5232 throttled_usec 698623360
1795489014 usage_usec 52628127426 user_usec 45937338581 system_usec 6690788845 nr_periods 51100 nr_throttled 5309 throttled_usec 710158317
1795489074 usage_usec 53386356478 user_usec 46604279933 system_usec 6782076544 nr_periods 51700 nr_throttled 5375 throttled_usec 717338432
1795489134 usage_usec 54152348653 user_usec 47276690932 system_usec 6875657720 nr_periods 52300 nr_throttled 5437 throttled_usec 724146784
1795489194 usage_usec 54876760597 user_usec 47915679252 system_usec 6961081344 nr_periods 52900 nr_throttled 5502 throttled_usec 733468262
1795489254 usage_usec 55639111137 user_usec 48583826174 system_usec 7055284962 nr_periods 53500 nr_throttled 5572 throttled_usec 742842412
1795489314 usage_usec 56469826333 user_usec 49315328951 system_usec 7154497381 nr_periods 54100 nr_throttled 5652 throttled_usec 757986548
1795489374 usage_usec 57273028858 user_usec 50019604157 system_usec 7253424700 nr_periods 54700 nr_throttled 5719 throttled_usec 768621479
1795489434 usage_usec 58074986842 user_usec 50722699266 system_usec 7352287575 nr_periods 55300 nr_throttled 5789 throttled_usec 779527397
1795489494 usage_usec 58868741884 user_usec 51422798438 system_usec 7445943445 nr_periods 55900 nr_throttled 5860 throttled_usec 791548634
1795489554 usage_usec 59643176675 user_usec 52099261386 system_usec 7543915288 nr_periods 56500 nr_throttled 5927 throttled_usec 802298781
1795489614 usage_usec 60419685550 user_usec 52786182624 system_usec 7633502926 nr_periods 57101 nr_throttled 5985 throttled_usec 810971888
1795489674 usage_usec 61219736936 user_usec 53487858227 system_usec 7731878708 nr_periods 57701 nr_throttled 6043 throttled_usec 819381841
1795489734 usage_usec 61991860472 user_usec 54163736817 system_usec 7828123655 nr_periods 58301 nr_throttled 6107 throttled_usec 829268132
1795489794 usage_usec 62746836912 user_usec 54831322669 system_usec 7915514242 nr_periods 58901 nr_throttled 6165 throttled_usec 836748318
1795489854 usage_usec 63473477821 user_usec 55468534474 system_usec 8004943347 nr_periods 59501 nr_throttled 6225 throttled_usec 845275176
1795489914 usage_usec 64104729822 user_usec 56008141751 system_usec 8096588070 nr_periods 60101 nr_throttled 6261 throttled_usec 849970500
1795489974 usage_usec 64805858248 user_usec 56618592936 system_usec 8187265311 nr_periods 60701 nr_throttled 6355 throttled_usec 861037892
1795490034 usage_usec 65463370502 user_usec 57188703661 system_usec 8274666841 nr_periods 61301 nr_throttled 6443 throttled_usec 871241535
1795490094 usage_usec 66133377617 user_usec 57773657427 system_usec 8359720190 nr_periods 61901 nr_throttled 6520 throttled_usec 879761236
1795490154 usage_usec 66801426834 user_usec 58365753779 system_usec 8435673054 nr_periods 62501 nr_throttled 6598 throttled_usec 887710486
1795490214 usage_usec 67577215292 user_usec 59036939594 system_usec 8540275697 nr_periods 63101 nr_throttled 6674 throttled_usec 897899633
1795490274 usage_usec 68320797128 user_usec 59687497112 system_usec 8633300016 nr_periods 63702 nr_throttled 6728 throttled_usec 904388670
1795490334 usage_usec 68913820874 user_usec 60187747826 system_usec 8726073048 nr_periods 64302 nr_throttled 6769 throttled_usec 908188963
1795490394 usage_usec 69613994600 user_usec 60757648255 system_usec 8856346344 nr_periods 64902 nr_throttled 6825 throttled_usec 921135010
1795490454 usage_usec 69953681095 user_usec 61037805442 system_usec 8915875652 nr_periods 65502 nr_throttled 6825 throttled_usec 921135010
1795490514 usage_usec 70290621500 user_usec 61321894985 system_usec 8968726514 nr_periods 66102 nr_throttled 6825 throttled_usec 921135010
1795490574 usage_usec 70559381707 user_usec 61545631115 system_usec 9013750592 nr_periods 66632 nr_throttled 6825 throttled_usec 921135010
1795490634 usage_usec 70559631543 user_usec 61545743609 system_usec 9013887934 nr_periods 66676 nr_throttled 6825 throttled_usec 921135010
```

### 6. The proofs verified here, and what the verifier refuses

On this Mac, `scripts/m5-gpu-verify.sh` builds `crates/verifier`, verifies the proof against the tracked request and
the model commitment that the repository records, for the program of `crates/verifier/program.txt`, the program of
milestone M7, and then makes ten changed copies of the proof and the request and verifies each: it must be refused
for its expected reason. The second command gives the request of 512 + 512 tokens and another folder for the
changed copies.

```
$ uname -mrs; sw_vers -productVersion; rustc --version; python3 --version
Darwin 24.6.0 arm64
15.6.1
rustc 1.99.0 (b940084d7 2026-09-28)
Python 3.14.7
$ scripts/m5-gpu-verify.sh out/m8/gpu/gpu-16x16-20261124T014702Z.proof

## Machine and tool versions
$ sysctl -n machdep.cpu.brand_string
Apple M4 Pro
$ uname -srm
Darwin 24.6.0 arm64
$ rustc --version
rustc 1.99.0 (b940084d7 2026-09-28)
$ python3 --version
Python 3.14.7

## Build of the verifier, which needs neither the SP1 SDK nor protoc nor the Succinct toolchain
$ /usr/bin/time -l env -u PROTOC cargo build --release --locked --manifest-path crates/verifier/Cargo.toml 2>&1 | grep -E '^(warning|error|    Finished)| real |maximum resident'
    Finished `release` profile [optimized] target(s) in 20.05s
       20.06 real        86.75 user         6.26 sys
           702103552  maximum resident set size

## The proof made on the GPU machine, verified here against the recorded model commitment
$ /usr/bin/time -l crates/verifier/target/release/intgpt2-verify --proof out/m8/gpu/gpu-16x16-20261124T014702Z.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a 2>&1 && echo 'exit code 0'
expected program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5, guest file of 202456 bytes with sha256 c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c, SP1 6.10.0
expected claim: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
proof file: 1272787 bytes, sha256 6027f73f09a8606426a713c3f27a79415ab82e1927c69e34d1f8e73f91292896
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 218 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 186 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466 (a test aid)
VERIFIED
        0.39 real         0.03 user         0.01 sys
             8323072  maximum resident set size
             7160264  peak memory footprint
exit code 0

## The changed copies, each with one thing changed
$ python3 -I tests/m5/change.py out/m8/gpu/gpu-16x16-20261124T014702Z.proof tests/requests/gpt2-16x16.txt out/m5/gpu-changed
in out/m5/gpu-changed:
  commitment.txt: the request with the first digit of the commitment changed
  semantics.txt: the request with another semantics identifier
  prompt.txt: the request with prompt token 0 changed from 464 to 465
  reply.txt: the request with reply token 15 changed from 553 to 554
  public-values.proof: the proof file with the last reply token changed in its public values, as in reply.txt
  flipped.proof: the proof file with one bit of byte 636393 of 1272787 changed
  half.proof: the first 636393 bytes of the proof file
  short.proof: the proof file without its last byte

## The verifier on the proof, on changed claims, changed public values, a changed and two truncated proofs, and a caller who contradicts the request
$ crates/verifier/target/release/intgpt2-verify --proof out/m8/gpu/gpu-16x16-20261124T014702Z.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v1 --mode checked
VERIFIED
CASE 1 pass: accepted, exit code 0
$ crates/verifier/target/release/intgpt2-verify --proof out/m8/gpu/gpu-16x16-20261124T014702Z.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --mode plain
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
CASE 2 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m8/gpu/gpu-16x16-20261124T014702Z.proof --request out/m5/gpu-changed/commitment.txt --commitment 0143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-commitment: the proof is about another claim: another model commitment
CASE 3 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m8/gpu/gpu-16x16-20261124T014702Z.proof --request out/m5/gpu-changed/semantics.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v2
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
CASE 4 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m8/gpu/gpu-16x16-20261124T014702Z.proof --request out/m5/gpu-changed/prompt.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 464, expected 465
CASE 5 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m8/gpu/gpu-16x16-20261124T014702Z.proof --request out/m5/gpu-changed/reply.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-reply: the proof is about another claim: reply token 15 is 553, expected 554
CASE 6 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m5/gpu-changed/public-values.proof --request out/m5/gpu-changed/reply.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED public-values: the public values in the file are not those the proof commits to
CASE 7 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m5/gpu-changed/flipped.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
CASE 8 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m5/gpu-changed/half.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED file: not a proof file: io error: unexpected end of file
CASE 9 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m5/gpu-changed/short.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED file: not a proof file: io error: unexpected end of file
CASE 10 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m8/gpu/gpu-16x16-20261124T014702Z.proof --request tests/requests/gpt2-16x16.txt --commitment 0143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED request: the request file names another model commitment than --commitment
CASE 11 pass: refused for the expected reason, exit code 1
VERIFIER cases=11 faults=0

M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED
$ M5_CHANGED=out/m5/gpu-changed-512x512 scripts/m5-gpu-verify.sh out/m8/gpu/gpu-512x512-20261124T020332Z.proof tests/requests/gpt2-512x512.txt

## Machine and tool versions
$ sysctl -n machdep.cpu.brand_string
Apple M4 Pro
$ uname -srm
Darwin 24.6.0 arm64
$ rustc --version
rustc 1.99.0 (b940084d7 2026-09-28)
$ python3 --version
Python 3.14.7

## Build of the verifier, which needs neither the SP1 SDK nor protoc nor the Succinct toolchain
$ /usr/bin/time -l env -u PROTOC cargo build --release --locked --manifest-path crates/verifier/Cargo.toml 2>&1 | grep -E '^(warning|error|    Finished)| real |maximum resident'
    Finished `release` profile [optimized] target(s) in 0.05s
        0.07 real         0.03 user         0.03 sys
            55394304  maximum resident set size

## The proof made on the GPU machine, verified here against the recorded model commitment
$ /usr/bin/time -l crates/verifier/target/release/intgpt2-verify --proof out/m8/gpu/gpu-512x512-20261124T020332Z.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a 2>&1 && echo 'exit code 0'
expected program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5, guest file of 202456 bytes with sha256 c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c, SP1 6.10.0
expected claim: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 512 tokens reply 512 tokens
proof file: 1276755 bytes, sha256 f8b575fbf26ae587da9a21cfb81fe8a46a24b09ab592e25d51e64016093a6207
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 4186 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 4154 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f (a test aid)
VERIFIED
        0.16 real         0.04 user         0.01 sys
             8306688  maximum resident set size
             7045480  peak memory footprint
exit code 0

## The changed copies, each with one thing changed
$ python3 -I tests/m5/change.py out/m8/gpu/gpu-512x512-20261124T020332Z.proof tests/requests/gpt2-512x512.txt out/m5/gpu-changed-512x512
in out/m5/gpu-changed-512x512:
  commitment.txt: the request with the first digit of the commitment changed
  semantics.txt: the request with another semantics identifier
  prompt.txt: the request with prompt token 0 changed from 464 to 465
  reply.txt: the request with reply token 511 changed from 373 to 374
  public-values.proof: the proof file with the last reply token changed in its public values, as in reply.txt
  flipped.proof: the proof file with one bit of byte 638377 of 1276755 changed
  half.proof: the first 638377 bytes of the proof file
  short.proof: the proof file without its last byte

## The verifier on the proof, on changed claims, changed public values, a changed and two truncated proofs, and a caller who contradicts the request
$ crates/verifier/target/release/intgpt2-verify --proof out/m8/gpu/gpu-512x512-20261124T020332Z.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v1 --mode checked
VERIFIED
CASE 1 pass: accepted, exit code 0
$ crates/verifier/target/release/intgpt2-verify --proof out/m8/gpu/gpu-512x512-20261124T020332Z.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --mode plain
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
CASE 2 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m8/gpu/gpu-512x512-20261124T020332Z.proof --request out/m5/gpu-changed-512x512/commitment.txt --commitment 0143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-commitment: the proof is about another claim: another model commitment
CASE 3 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m8/gpu/gpu-512x512-20261124T020332Z.proof --request out/m5/gpu-changed-512x512/semantics.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v2
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
CASE 4 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m8/gpu/gpu-512x512-20261124T020332Z.proof --request out/m5/gpu-changed-512x512/prompt.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 464, expected 465
CASE 5 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m8/gpu/gpu-512x512-20261124T020332Z.proof --request out/m5/gpu-changed-512x512/reply.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-reply: the proof is about another claim: reply token 511 is 373, expected 374
CASE 6 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m5/gpu-changed-512x512/public-values.proof --request out/m5/gpu-changed-512x512/reply.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED public-values: the public values in the file are not those the proof commits to
CASE 7 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m5/gpu-changed-512x512/flipped.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
CASE 8 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m5/gpu-changed-512x512/half.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED file: not a proof file: io error: unexpected end of file
CASE 9 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m5/gpu-changed-512x512/short.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED file: not a proof file: io error: unexpected end of file
CASE 10 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m8/gpu/gpu-512x512-20261124T020332Z.proof --request tests/requests/gpt2-512x512.txt --commitment 0143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED request: the request file names another model commitment than --commitment
CASE 11 pass: refused for the expected reason, exit code 1
VERIFIER cases=11 faults=0

M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED
```

### 7. The bundle, made again at the commit it was made from

In the same clone: GPT-2's downloaded files copied in and converted by `scripts/m1-setup.sh`, then commit
`da059e4`, the build of the guest program and the bundle. It is the file that was copied to the machine, byte for
byte.

```
$ mkdir -p attachments/raw && cp -R <the working copy of this repository>/attachments/raw/gpt2 attachments/raw/gpt2
$ scripts/m1-setup.sh 2>&1 | tail -3
uv keeps the packages it downloaded in its own cache, outside this checkout (uv cache dir).

M1 SET-UP DONE (wall time of this script: 11 s)
$ git checkout -q da059e4 && git status --short | wc -l
       0
$ (cd crates/sp1 && cargo build --release 2>&1 | grep -E '^(error|    Finished)')
    Finished `release` profile [optimized] target(s) in 1m 27s
$ scripts/m5-bundle.sh 16x16 512x512 2>&1 | tail -4
           849  m5-bundle/SHA256SUMS
wrote out/m5/m5-bundle.tar: 931624960 bytes, sha256 904ff62eee3edb29dff96aa26e412c72e64a8e6cd328ab2657f18bcebedbb687
On the rented GPU machine: tar xf m5-bundle.tar && cd m5-bundle && sha256sum -c SHA256SUMS &&
tar xf repo.tar && cd zkvm-inference && scripts/m5-gpu-setup.sh ..    (README.md, "Set up", M5)
$ shasum -a 256 out/m5/m5-bundle.tar <the working copy of this repository>/out/m8/m5-bundle.tar
904ff62eee3edb29dff96aa26e412c72e64a8e6cd328ab2657f18bcebedbb687  out/m5/m5-bundle.tar
904ff62eee3edb29dff96aa26e412c72e64a8e6cd328ab2657f18bcebedbb687  <the working copy of this repository>/out/m8/m5-bundle.tar
$ git checkout -q m8-gpu-2026-11-24
```

### 8. The figures derived

Run on this file once it was written, in the working copy, with the programs and scripts of the recorded commit and
`model/m5_proof.py` as the round of fixes left it (section 11). The first command reads this file and, against it,
the records of M5 and M6, whose proofs are of the program of M3; the second reads the serving times of
`research/runs/serving-time.md` and the proofs of this file.

Added on 24 Nov 2026, after this record: the proof of 64 + 64 tokens made after M8 (`research/runs/M8-64x64.md`)
recorded the cycles and the gas of the program of M7 on that request, in SP1's executor. Since then (from commit
`d237e5d` of branch `m8-gpu-64x64-2026-11-24`, which added that record; `model/m5_proof.py` reads it since
`d6fdcdb`) the first command prints one more line, the projection of 64 + 64 tokens from the proof of 16 + 16 tokens (`64 + 64 tokens,
4,240,827,121 cycles ...`), and the block below has it; nothing else of its output changed.

```
$ python3 -I model/m5_proof.py --m8
measured inputs: research/runs/M8-exit-test.md; cycles and PGU of GPT-2 124M: research/runs/M3-exit-test.md and research/runs/M7-exit-test.md, as the line of each proof says
== every proof of the file (times, bytes and memory measured; GB = 10^9 bytes, derived)
  1. a synthetic model (5,944 bytes of weights), 4 + 5 tokens, mode checked, prover cuda, compressed
     proving 2.875 s; setting up the key 17.099 s; building SP1's client 1.168 s; one verification by SP1's client 0.126 s
     proof 1,272,695 bytes; public values 126 bytes; peak resident memory of the proving process 40,804,352 bytes = 0.04 GB
     peak resident memory of the GPU server, another process: 12,425,760,768 bytes = 12.43 GB
     cycles not counted
  2. GPT-2 124M, 16 + 16 tokens, mode checked, prover cuda, compressed
     proving 893.255 s; setting up the key 16.182 s; building SP1's client 1.130 s; one verification by SP1's client 0.128 s
     proof 1,272,787 bytes; public values 218 bytes; peak resident memory of the proving process 455,012,352 bytes = 0.46 GB
     peak resident memory of the GPU server, another process: 24,851,451,904 bytes = 24.85 GB
     3,188,878,237 cycles and 4,347,023,801 PGU (measured, the record of milestone M7, step 3e): 3,569,953 cycles and 4,866,498 PGU per second of proving (derived)
  3. a synthetic model (5,944 bytes of weights), 4 + 5 tokens, mode checked, prover cuda, compressed
     proving 2.902 s; setting up the key 15.863 s; building SP1's client 1.238 s; one verification by SP1's client 0.128 s
     proof 1,272,695 bytes; public values 126 bytes; peak resident memory of the proving process 40,476,672 bytes = 0.04 GB
     peak resident memory of the GPU server, another process: 12,475,576,320 bytes = 12.48 GB
     cycles not counted
  4. GPT-2 124M, 512 + 512 tokens, mode checked, prover cuda, compressed
     proving 4673.533 s; setting up the key 19.005 s; building SP1's client 0.840 s; one verification by SP1's client 0.125 s
     proof 1,276,755 bytes; public values 4,186 bytes; peak resident memory of the proving process 2,023,641,088 bytes = 2.02 GB
     peak resident memory of the GPU server, another process: 32,620,949,504 bytes = 32.62 GB
     18,836,985,890 cycles and 21,618,071,690 PGU (measured, the record of milestone M7, step 3e): 4,030,567 cycles and 4,625,638 PGU per second of proving (derived)
== projections from the proof of 16 + 16 tokens: 893.255 s of proving (measured), 3,188,878,237 cycles and 4,347,023,801 PGU (measured, the record of milestone M7, step 3e)
  3,569,953 cycles per second and 4,866,498 PGU per second (derived)
  The rate of one proof, applied to the recorded cycles and PGU of another request. The fixed part of a proof is inside the rate, and proving need not grow in proportion to either.
  64 + 64 tokens, 4,240,827,121 cycles and 5,478,469,436 PGU (measured in research/runs/M8-64x64.md, step 64x64): 1,188 s by cycles, 1,126 s by PGU, that is 19.8 and 18.8 minutes (projected)
  512 + 512 tokens, 18,836,985,890 cycles and 21,618,071,690 PGU (measured in the record of milestone M7, step 3e): 5,277 s by cycles, 4,442 s by PGU, that is 87.9 and 74.0 minutes (projected)
    proved in 4,673.533 s (measured): 0.886 times the projection by cycles, 1.052 times the one by PGU (derived)
== the proof of 512 + 512 tokens, the full request, beside what the proofs of smaller requests project for it
  proved in 4,673.533 s of proving (measured), that is 77.9 minutes (derived)
  from the proof of 16 + 16 tokens, 893.255 s: 5,277 s by cycles and 4,442 s by PGU, as projected above; the proof took 0.886 and 1.052 times these (derived)
== the largest samples while a proof was made (measured every few seconds; a peak between two samples is not seen; GB derived)
  smallest: GPU memory in use 11,341 MiB; GPU server 11,989,940 KiB = 12.28 GB of resident memory; 5 samples
  16x16: GPU memory in use 27,247 MiB; GPU server 23,498,724 KiB = 24.06 GB of resident memory; 178 samples
  smallest: GPU memory in use 4,915 MiB; GPU server 11,610,744 KiB = 11.89 GB of resident memory; 4 samples
  512x512: GPU memory in use 27,313 MiB; GPU server 30,946,304 KiB = 31.69 GB of resident memory; 915 samples
== tables of samples: how busy the GPU was, as nvidia-smi gave it at each sample, over the whole command, the set-up of the key included
  gpu-smallest-20261124T014702Z: 5 samples over 21 s; GPU utilisation 0 % in 3 of them and 90 % or more in 0 (measured), 14.0 % on average over the samples (derived); largest GPU memory in use 11,341 MiB (measured)
    CPU, samples with the GPU at 0 %: 2 of the 4 that have CPU columns; the machine 3.5 % busy on average, of all its CPUs; SP1's GPU server 100.2 % and the proving command 5.8 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 1 to 89 %: 2 of the 4 that have CPU columns; the machine 3.6 % busy on average, of all its CPUs; SP1's GPU server 184.2 % and the proving command 0.1 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 90 % or more: none
  gpu-16x16-20261124T014702Z: 178 samples over 912 s; GPU utilisation 0 % in 58 of them and 90 % or more in 34 (measured), 42.1 % on average over the samples (derived); largest GPU memory in use 27,247 MiB (measured)
    CPU, samples with the GPU at 0 %: 57 of the 177 that have CPU columns; the machine 7.3 % busy on average, of all its CPUs; SP1's GPU server 1083.4 % and the proving command 1.1 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 1 to 89 %: 86 of the 177 that have CPU columns; the machine 8.0 % busy on average, of all its CPUs; SP1's GPU server 1180.2 % and the proving command 0.0 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 90 % or more: 34 of the 177 that have CPU columns; the machine 8.4 % busy on average, of all its CPUs; SP1's GPU server 1257.1 % and the proving command 0.0 % of one CPU on average (samples measured, averages derived)
  gpu-smallest-20261124T020332Z: 4 samples over 16 s; GPU utilisation 0 % in 3 of them and 90 % or more in 0 (measured), 0.2 % on average over the samples (derived); largest GPU memory in use 4,915 MiB (measured)
    CPU, samples with the GPU at 0 %: 2 of the 3 that have CPU columns; the machine 2.1 % busy on average, of all its CPUs; SP1's GPU server 137.4 % and the proving command 6.5 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 1 to 89 %: 1 of the 3 that have CPU columns; the machine 2.0 % busy on average, of all its CPUs; SP1's GPU server 100.2 % and the proving command 0.0 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 90 % or more: none
  gpu-512x512-20261124T020332Z: 915 samples over 4,729 s; GPU utilisation 0 % in 222 of them and 90 % or more in 163 (measured), 46.4 % on average over the samples (derived); largest GPU memory in use 27,313 MiB (measured)
    CPU, samples with the GPU at 0 %: 221 of the 914 that have CPU columns; the machine 7.9 % busy on average, of all its CPUs; SP1's GPU server 1168.6 % and the proving command 3.4 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 1 to 89 %: 530 of the 914 that have CPU columns; the machine 8.5 % busy on average, of all its CPUs; SP1's GPU server 1245.7 % and the proving command 0.0 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 90 % or more: 163 of the 914 that have CPU columns; the machine 8.3 % busy on average, of all its CPUs; SP1's GPU server 1226.0 % and the proving command 0.0 % of one CPU on average (samples measured, averages derived)
== each proof beside the proof of the same request by another program, on the same model of card (proving times and samples measured, ratios derived)
  16 + 16 tokens: 893.255 s of proving with the program of key 0x007b46b32d, 1,048.124 s with that of key 0x0071c455e1: 0.852 times; its cycles are 0.978 times and its PGU 0.954 times those of the other (the record of milestone M7, step 3e; the record of milestone M3)
    samples: GPU at 0 % in 58 of 178 samples (32.6 %) for the first, GPU at 0 % in 75 of 205 samples (36.6 %) for the second
  512 + 512 tokens: 4,673.533 s of proving with the program of key 0x007b46b32d, 6,358.076 s with that of key 0x0071c455e1: 0.735 times; its cycles are 0.852 times and its PGU 0.690 times those of the other (the record of milestone M7, step 3e; the record of milestone M3)
    samples: GPU at 0 % in 222 of 915 samples (24.3 %) for the first, GPU at 0 % in 317 of 1241 samples (25.5 %) for the second
== SP1's own lines while each proof was made (the option --log; level info), with the seconds since the line before (times measured, differences derived)
  Between two of these lines SP1 prints nothing at this level.
  smallest: 8 lines over 20.583 s
         0.000  initializing cuda prover
         0.442  Failed to remove orphaned socket: No such file or directory (os error 2)
         0.000  Server listening @ /tmp/sp1-cuda-0.sock
         0.041  Connection accepted
        17.031  Running setup
         0.068  starting proof generation mode=Compressed
         0.000  Proving with mode: Compressed
         3.001  Destroying key
  16x16: 7 lines over 910.057 s
         0.000  initializing cuda prover
         0.453  Server listening @ /tmp/sp1-cuda-0.sock
         0.038  Connection accepted
        16.111  Running setup
         0.071  starting proof generation mode=Compressed
         0.986  Proving with mode: Compressed
       892.398  Destroying key
  smallest: 7 lines over 19.399 s
         0.000  initializing cuda prover
         0.456  Server listening @ /tmp/sp1-cuda-0.sock
         0.048  Connection accepted
        15.793  Running setup
         0.070  starting proof generation mode=Compressed
         0.000  Proving with mode: Compressed
         3.031  Destroying key
  512x512: 7 lines over 4,693.157 s
         0.000  initializing cuda prover
         0.463  Server listening @ /tmp/sp1-cuda-0.sock
         0.030  Connection accepted
        18.937  Running setup
         0.068  starting proof generation mode=Compressed
         4.760  Proving with mode: Compressed
      4668.899  Destroying key
== the container's CPU time and throttling while each proof was made: readings of /sys/fs/cgroup/cpu.stat about once a minute (counters measured; CPUs, shares and seconds derived)
  A period is the 0.1 s over which the container's quota of CPU time is counted (cpu.max, quoted in the record); a throttled period is one in which it used up its quota and its processes waited.
  the quota: 2,304,000 microseconds of CPU time in every period of 100,000 (measured), that is 23.04 CPUs (derived)
  smallest: fewer than two readings while it was made
  16x16: fewer than two readings while it was made
  smallest: fewer than two readings while it was made
  512x512: 76 readings from 180 s to 4,681 s after its start: 56,046 s of CPU time in 4,501 s, 12.45 CPUs on average; throttled in 5,020 of 45,007 periods (11.2 %), 727.4 s of throttling
    the 1 intervals with more than half of the samples with the GPU at 0 %: 658 s of CPU time in 60 s, 10.96 CPUs on average; throttled in 88 of 600 periods (14.7 %), 10.2 s of throttling
    the 74 intervals with half of the samples or fewer with the GPU at 0 %: 55,388 s of CPU time in 4,441 s, 12.47 CPUs on average; throttled in 4,932 of 44,407 periods (11.1 %), 717.2 s of throttling
== wall time, largest resident set and, where shown, peak memory footprint of every command shown with /usr/bin/time -l (measured; GB = 10^9 bytes, derived)
     20.06 s     702,103,552 bytes =  0.70 GB  /usr/bin/time -l env -u PROTOC cargo build --release --locke ... '^(warning|error|    Finished)| real |maximum resident'
      0.39 s       8,323,072 bytes =  0.01 GB; footprint 0.01 GB  /usr/bin/time -l crates/verifier/target/release/intgpt2-veri ... 9d6e7ee972e6bbb3901a8d93500a 2>&1 && echo 'exit code 0'
      0.07 s      55,394,304 bytes =  0.06 GB  /usr/bin/time -l env -u PROTOC cargo build --release --locke ... '^(warning|error|    Finished)| real |maximum resident'
      0.16 s       8,306,688 bytes =  0.01 GB; footprint 0.01 GB  /usr/bin/time -l crates/verifier/target/release/intgpt2-veri ... 9d6e7ee972e6bbb3901a8d93500a 2>&1 && echo 'exit code 0'
$ python3 -I model/serving.py --proofs research/runs/M8-exit-test.md
measured inputs: serving research/runs/serving-time.md; proving research/runs/M8-exit-test.md
== serving GPT-2 124M at full load on one GPU (wall times, requests and tokens measured; the rest derived)
  16 + 16 tokens, max_num_seqs 256: 3 timed runs of 65,536 requests, 1,048,576 reply tokens each; wall time 27.045 to 28.277 s, mean 27.471 s
      4.1918e-04 GPU-seconds per reply (runs 4.1267e-04 to 4.3147e-04); 38,170 reply tokens and 2,385.6 replies per second
  16 + 16 tokens, max_num_seqs 1024: 3 timed runs of 65,536 requests, 1,048,576 reply tokens each; wall time 25.478 to 28.272 s, mean 27.318 s
      4.1684e-04 GPU-seconds per reply (runs 3.8876e-04 to 4.3140e-04); 38,384 reply tokens and 2,399.0 replies per second
  64 + 64 tokens, max_num_seqs 256: 3 timed runs of 16,384 requests, 1,048,576 reply tokens each; wall time 25.179 to 26.329 s, mean 25.650 s
      1.5656e-03 GPU-seconds per reply (runs 1.5368e-03 to 1.6070e-03); 40,880 reply tokens and 638.7 replies per second
  64 + 64 tokens, max_num_seqs 1024: 3 timed runs of 16,384 requests, 1,048,576 reply tokens each; wall time 23.070 to 23.183 s, mean 23.112 s
      1.4106e-03 GPU-seconds per reply (runs 1.4081e-03 to 1.4150e-03); 45,369 reply tokens and 708.9 replies per second
  512 + 512 tokens, max_num_seqs 256: 3 timed runs of 2,048 requests, 1,048,576 reply tokens each; wall time 64.002 to 65.265 s, mean 64.460 s
      3.1475e-02 GPU-seconds per reply (runs 3.1251e-02 to 3.1868e-02); 16,267 reply tokens and 31.8 replies per second
  512 + 512 tokens, max_num_seqs 1024: 3 timed runs of 8,192 requests, 4,194,304 reply tokens each; wall time 252.536 to 254.555 s, mean 253.643 s
      3.0962e-02 GPU-seconds per reply (runs 3.0827e-02 to 3.1074e-02); 16,536 reply tokens and 32.3 replies per second
== b, the GPU-seconds per served reply, and the multiple of serving cost: seconds of proving over b (derived)
  16 + 16 tokens: b = 4.1684e-04 s at max_num_seqs 1024, the faster of 256, 1024; 4.1801e-04 s over all 6 timed runs
      proved in 893.255 s of proving (measured, research/runs/M8-exit-test.md): multiple 2.14 x 10^6 at the faster level, 2.14 x 10^6 over all runs
  64 + 64 tokens: b = 1.4106e-03 s at max_num_seqs 1024, the faster of 256, 1024; 1.4881e-03 s over all 6 timed runs
      no proof of 64 + 64 tokens in M8-exit-test.md
  512 + 512 tokens: b = 3.0962e-02 s at max_num_seqs 1024, the faster of 256, 1024; 3.1219e-02 s over all 6 timed runs
      proved in 4673.533 s of proving (measured, research/runs/M8-exit-test.md): multiple 1.51 x 10^5 at the faster level, 1.50 x 10^5 over all runs
== one request served alone, a batch of one: not the yardstick, which serves at full load (mean of the runs measured; the rest derived)
  16 + 16 tokens: 0.0209 s at max_num_seqs 256 (5 runs); 0.0216 s at max_num_seqs 1024 (5 runs); mean 0.0212 s; proving over it 4.20 x 10^4
  64 + 64 tokens: 0.0700 s at max_num_seqs 256 (5 runs); 0.0710 s at max_num_seqs 1024 (5 runs); mean 0.0705 s
  512 + 512 tokens: 0.6650 s at max_num_seqs 256 (5 runs); 0.5895 s at max_num_seqs 1024 (5 runs); mean 0.6273 s; proving over it 7.45 x 10^3
== ratios (derived)
  16 + 16 tokens: slowest over fastest timed run at max_num_seqs 1024: 1.110; b at 1024 over b at 256: 0.994; one request alone over b: 51.0
  64 + 64 tokens: slowest over fastest timed run at max_num_seqs 1024: 1.005; b at 1024 over b at 256: 0.901; one request alone over b: 50.0
  512 + 512 tokens: slowest over fastest timed run at max_num_seqs 1024: 1.008; b at 1024 over b at 256: 0.984; one request alone over b: 20.3
  512 + 512 tokens over 16 + 16: serving (b) 74.3 times, proving 5.23 times
== the GPU in the samples of nvidia-smi, one about every second (measured; counts and averages derived)
  1358 samples from 2026/11/23 18:03:30.612 to 2026/11/23 18:26:10.858; 1335 of them with GPU memory in use, in 2 stretches
  stretch 1, 2026/11/23 18:03:39.617 to 2026/11/23 18:09:56.822: 378 samples, utilisation 58.8 % on average, 90 % or more in 1, 70 % or more in 193, 0 % in 10; at most 41,679 MiB
  stretch 2, 2026/11/23 18:10:09.826 to 2026/11/23 18:26:08.786: 957 samples, utilisation 71.1 % on average, 90 % or more in 3, 70 % or more in 739, 0 % in 9; at most 41,723 MiB
  all stretches: utilisation 67.7 % on average, 90 % or more in 4 of 1335 samples. The stretches include loading the model, warming up and the requests served alone, not only the timed runs
```

### 9. What the GPU waited for

**What the samples and readings show** (sections 4 and 5, measured; the shares, averages and seconds are those of
section 8, derived):

- **The GPU was idle in about the same share of the samples as with the program of M3.** It was at 0 % in 222 of
  the 915 samples of the proof of 512 + 512 tokens (24.3 %) and in 58 of the 178 of 16 + 16 (32.6 %); with the
  program of M3 in 317 of 1,241 (25.5 %) and 75 of 205 (36.6 %). It was at 90 % or more in 163 and 34 of them.
- **In the samples with the GPU at 0 %, SP1's GPU server had still been working on the CPUs.** Over the seconds
  before the samples with the GPU at 0 %, the server used 1,168.6 % of one CPU
  on average during the proof of 512 + 512 tokens and 1,083.4 % during 16 + 16; before those with the GPU at 90 % or
  more, 1,226.0 % and 1,257.1 %. The proving command, SP1's client, was at 3.4 % and 1.1 % of one CPU before the
  samples with the GPU at 0 %, and the machine as a whole, all its 192 CPUs and other containers' work with them, at
  7.9 % and 7.3 %.
- **The container reached its quota of CPU time in 11.2 % of its periods.** Its quota is 23.04 CPUs; over the 76
  readings during the proof of 512 + 512 tokens it used 12.45 CPUs on average and was throttled in 5,020 of 45,007
  periods, in which its processes waited for the next period; which of its processes waited, `cpu.stat` does not
  say.
- **SP1's own lines divide a proof into the start of its GPU server, the setting up of the key, and the proof.**
  Before the proof of 512 + 512 tokens the server listened 0.463 s after the client's first line and accepted its
  connection 0.030 s later; `Running setup` came 18.937 s after that (16.111 s before 16 + 16), close to the
  `setup_s` of their `RESULT` lines; then `Proving with mode: Compressed`, and 4,668.899 s and 892.398 s later
  `Destroying key`. Between these two lines, the whole of the proving, SP1 prints nothing at the level info.

**What they do not show (not established):**

- **What the GPU server does while the GPU is idle.** At the level info it prints nothing during the proof itself, and
  its source is not among SP1's crates in cargo's registry: `sp1-cuda` 6.10.0 is its client, which sends it three
  requests, `Setup`, `ProveWithMode` and `Destroy` (`src/client.rs`, lines 45, 62 and 72). Whether the idle GPU waits
  for the server's CPU work, for copies between the machine's memory and the card's, or for something else, the
  samples cannot tell: they show that the server had been busy on the CPUs in the seconds before those samples, not
  with what.
- **Whether more CPUs would make the GPU wait less.** The quota held the container's processes back in 11.2 % of its
  periods, but the readings are a minute apart and the samples five seconds, and only one of the 75 intervals between
  readings had the GPU idle in more than half of its samples (section 8). The throttling cannot be set against the
  idle samples from these files.
- **Why the proof of 16 + 16 tokens fell by more than its counts.** It took 0.852 times the proving time of the
  program of M3, with 0.978 times the cycles and 0.954 times the PGU. For 512 + 512 tokens the fall, 0.735 times,
  lies between that of the PGU, 0.690, and that of the cycles, 0.852. One proof of each program and request: how much
  of a ratio is the program and how much the run is not established. The container of part B of M5 had the same
  `cpu.max` and `memory.max` as this one, as the session that made that run reported them
  (`research/runs/M5-exit-test.md`, part B, the table of the machine); those of M6 were not recorded.
- Fixing what makes the GPU wait is not part of M8 (`plan/BUILD-PLAN.md`).

### 10. Tests

In the clone, at the recorded commit: the quick suite, which runs the tests of everything M8 changed (steps 1 and 9:
`model/m5_proof.py`, `model/serving.py`, `tests/m5`, `tests/serving`), and the exit test of part A of M5, which runs
`scripts/m5-gpu-run.sh` with SP1's CPU prover on this Mac (no `/proc` here, so no CPU columns). The whole suite was
not run for this record: M8 changed no program, and the exit tests of M0 to M4 and of M7 run nothing that it
changed.

```
$ scripts/test-all.sh --quick 2>&1 | grep -E '^(===|ALL TESTS PASSED|wall time)'
=== 1/16 cost model scripts run (model/model.py, designs.py, m0_sp1.py, m1_products.py, m1_runs.py, m2_guest.py, m3_bounds.py, m3_checked.py, m4_tamper.py, m5_proof.py, serving.py, m7_guest.py)
=== 2/16 packed kernel equals the plain loop (model/kernels)
=== 3/16 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
=== 4/16 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
=== 5/16 integer GPT-2, Python: primitives against the test vectors, synthetic models against plain integers; the check of the matrix products a second time in Python, on the synthetic models (convert/tests)
=== 6/16 integer GPT-2, Rust: the same vectors and synthetic models, the claim encoding, the native reference of a request, the check of the matrix products and the witness, and the native side of the tamper cases with a sweep over every hint of a request (crates/model, claim, check, host), first with overflow checks, then optimised
=== 7/16 crates/model and crates/check have no floating point and compile for SP1's guest target
=== 8/16 the guest in SP1's executor, in mode plain and in mode checked, equals the native forward pass on the synthetic models; claims and hints it must refuse; the tamper cases, each refused for its reason; the guest program holds no path of this machine and is the one the verifier accepts proofs of; its inner loops can be read; the command prove with SP1's mock prover (crates/sp1, crates/guest)
=== 9/16 the verifier on files that are no proofs and on forged ones, and its comparison of claims; the scripts of milestone M5 on made-up input; model/m5_proof.py on made-up lines; model/serving.py on made-up lines and the serving scripts (crates/verifier, tests/m5, tests/serving)
=== 10/16 full-size M0 exit test: skipped (--quick)
=== 11/16 M1 exit test on GPT-2 124M: skipped (--quick)
=== 12/16 M2 exit test, GPT-2 124M in the guest, mode plain: skipped (--quick)
=== 13/16 M3 exit test, GPT-2 124M in the guest, mode checked: skipped (--quick)
=== 14/16 M4 exit test, the tamper cases on GPT-2 124M in the guest: skipped (--quick)
=== 15/16 M5 exit test, part A, real proofs with SP1's CPU prover: skipped (--quick)
=== 16/16 M7 exit test, GPT-2 124M in the guest with the program of M7: skipped (--quick)
wall time of this script: 97 s
ALL TESTS PASSED
$ scripts/m5-exit-test.sh 2>&1 | grep -E '^(IDENTICAL|M5 EXIT|wall time)'
IDENTICAL: the guest program is the recorded one (crates/verifier/program.txt), and its runs are in research/runs/M7-exit-test.md
IDENTICAL: the verifying key of this guest is the one the verifier has
IDENTICAL: the program of the build from the bundle is the recorded one
wall time of this script: 369 s
M5 EXIT TEST, PART A, PASSED
```

### 11. The verifiers, and the round of fixes

Two verifier agents that had not made M8 were started at commit `1db2c96`, each in a fresh clone of its own, with
no network downloads and nothing to change outside their clone. Their reports are summarised here; they are not
tracked otherwise.

**Verifier A**, the files and the derived figures: tasks 1 to 3 passed, task 4 failed on one point.

| Task | Result |
|---|---|
| The SHA-256 of the 21 files against section 1 | PASS, file by file |
| The quoted logs, tables of samples and readings against the output of their commands | PASS, byte for byte, with no terminal codes left after the command of section 3 |
| `scripts/m5-gpu-verify.sh` on both proofs | PASS: `M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED` for each, against the program of `crates/verifier/program.txt`; every `VERIFIED`, refusal and `CASE` line as in section 6, only times and memory different |
| Section 8, and every figure of M8 in the documents | the two outputs equal section 8; every figure traces to them or to a measured line; **failed** on one sentence: `research/log.md` gave the machine back "2 minutes 15 seconds after the last line of the run", a time measured from when the session's watcher saw that line, while the files put the line at or before 03:22:49Z. Noted besides: two wordings, of the status row of M8 in `plan/BUILD-PLAN.md` and of the share of throttled periods in `README.md` |

**Verifier B**, the review and the light tests: checks 1, 2, 3 and 5 passed, check 4 failed.

| Check | Result |
|---|---|
| The CPU columns of `scripts/m5-gpu-run.sh` against proc(5) | PASS: the three columns are what the header says; no counter can wrap in practice, and a decrease gives an empty cell; `tests/m5/test_scripts.py` passed |
| `model/m5_proof.py` and `model/serving.py`, and their tests | PASS: the outputs quoted by the records of M5, M6 and M8 and by `research/runs/serving-time.md` are what the scripts print; the tests passed. Wrong, small: the first line of `--m8` named only the record of M3 as the source of the counts |
| The program on the machine | PASS: `git diff bf2d846 da059e4 -- crates` is empty, and the record says why the bundle was made at `da059e4` |
| What the GPU waited for | **failed**: section 9 holds, but five sentences elsewhere claimed more than it shows: `CLAUDE.md` and `plan/ROADMAP.md` said what the GPU waits for was "narrowed" to the GPU server's CPU work, and `docs/05-open-questions.md` "narrowed, not answered", where section 9 says the samples cannot tell; `README.md` and `plan/BUILD-PLAN.md` put the share of throttled periods, a figure of the whole proof, inside "while the GPU was idle". The SP1 citations hold |
| The rules | PASS: nothing of the rental in a tracked file, no claim of soundness or security, dates as the rules ask, the stop rule checked. Worth a word: durations worked out by hand from clock times, and no sentence saying that no GitHub token was on the machine |

**The first round of fixes**, in the commit after `1db2c96`, `2f8dd83`:

- The time between the run's last line and the return of the machine is now given as clock times, in the record
  and in the log, and so are the other durations that were worked out by hand.
- `CLAUDE.md`, `plan/ROADMAP.md`, `docs/05-open-questions.md`, `README.md`, `plan/BUILD-PLAN.md`, `docs/02-designs.md`
  and the log say that what the GPU waited for is not established, and keep the share of throttled periods apart
  from the samples with the GPU idle.
- The CPU columns of a sample are its use over the seconds before it and its GPU columns a reading at its moment:
  said in "How to read it" and in section 9, which now speak of the seconds before the samples with the GPU at 0 %.
  Section 9 no longer says that the GPU server was among the processes that waited, which `cpu.stat` does not show,
  and says that the container of M5 had the same quota and that the limits of M6 were not recorded.
- "How to read it" also says that the machine's column counts `guest`, `guest_nice` and `steal` as busy, which the
  raw counters, not kept, cannot show to be zero, and that the line `CPU` averages empty cells as 0. The script is
  left as it was: it made these samples.
- "What the files do not show" says that no GitHub token and no history of the repository were on the machine.
- `model/m5_proof.py` names the record of M7 in its first line when the counts of a proof come from it, with a test;
  the outputs that the records of M5 and M6 quote do not change.
- Left as they were, as the verifier wrote them, worth a word only: after a second try of a proof, the samples could
  follow the wrong GPU server and `window_of` would take the first try's window; a test of the CPU columns could
  read a made-up file between two of its writes. No proof of M8 was tried twice.

**Round 1**, at `2f8dd83`: verifier B passed every check, with notes worth a word only. Verifier A passed points 1,
2 and 4 (the quoted blocks unchanged, section 8 equal to the scripts' output, every figure traced) and failed point 3
on one wording: "over the whole proof", in `plan/BUILD-PLAN.md` and `docs/05-open-questions.md`, and "over the whole
of the full request", in `README.md`, claimed more than the readings of the container, which cover 180 s to 4,681 s after the start of the proof of 512 + 512
tokens, whose line `end` came at 4,736 s. It found the clock times of the session consistent with the files.

**The second round of fixes**, in the commit after `2f8dd83`, wording only:

- The share of throttled periods is that of the readings during the proof, in the three places.
- The quota of the container of M5 is quoted as the session that made that run reported it.
- How the machine's column counts `guest` and `guest_nice` is said without a citation that was not read again here.
- Section 9's heading and `README.md` say that the GPU server had still been working on the CPUs in the samples with
  the GPU at 0 %, with the figures, instead of "about as much", which fits the full request better than 16 + 16
  tokens.
- "How to read it" says that the first round also added a test.
- Left as they were, worth a word only: `print_against` matches a table of samples to a proof by the size of its
  request only, and for a file with proofs of the program of M7 the first line of `model/m5_proof.py` names the
  record of M3 even when no count from it is used. The pull request of M8 says where the bundle was made and why.

**Round 2**, at `d36d742`: both verifiers passed. Verifier A found the three places within the readings, every new
figure in section 8 or a measured line, and the quoted blocks and section 8 unchanged; it noted that the account of
round 1 above had quoted the words of `README.md` wrongly, which is corrected here. Verifier B found no sentence of
the round that claims more than the record shows.
