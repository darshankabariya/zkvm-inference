# M9 exit test: transcript

Date: the proofs were made on 24 Nov 2026 (UTC) on two rented GPU machines and recorded here the same night.
**Result: the exit test of M9 in `plan/BUILD-PLAN.md` is met.** SP1's GPU server was read in its source
(`research/evidence/sp1-findings.md`, section H15); the request of 16 + 16 tokens was proved with the program of
M7 under each configuration of the plan, five on machine 1 and the first on machine 2, and the full request of
512 + 512 tokens once, on machine 1, with the configuration that the plan's rule picked; every proof was verified on
this Mac against the key of M7, with the ten changed cases refused for each proof of GPT-2 124M (section 6).

**What was proved is the checked guest of milestone M7 on GPT-2 124M**, the program that
`crates/verifier/program.txt` names (202,456 bytes, SHA-256 `c6460347...4a5c`; verifying-key hash
`0x007b46b3...73b5`), unchanged since milestone M8, with SP1 6.10.0's CUDA prover, one compressed proof of each
request under each configuration, each made once. These are measurements of this project's programs, not a
benchmark of SP1, of the card or of a machine.

| Run | Request | Configuration | Proving | Over R1 of its machine | GPU, mean | Samples at 0 % | Permit free | Container CPUs, mean | Periods throttled |
|---|---|---|---|---|---|---|---|---|---|
| m1-R1 | 16 + 16 | SP1's defaults, every CPU (quota 40.96) | 510.109 s | 1.000 | 57.9 % | 19.4 % | 70.1 s | 13.09 | 0.3 % |
| m1-R2 | 16 + 16 | SP1's defaults, 20 CPUs | 544.724 s | 1.068 | 67.0 % | 11.8 % | 103.3 s | 9.18 | 0.0 % |
| m1-R3 | 16 + 16 | SP1's defaults, 10 CPUs | 680.151 s | 1.333 | 42.7 % | 38.7 % | 204.7 s | 6.44 | 0.0 % |
| m1-R4 | 16 + 16 | every CPU, `SP1_WORKER_VERIFY_INTERMEDIATES=false`, `SP1_WORKER_USE_FIXED_PK=true` | 498.207 s | 0.977 | 67.7 % | 9.9 % | 64.1 s | 12.80 | 0.2 % |
| m1-R5 | 16 + 16 | as R4, and `SP1_WORKER_NUM_CORE_WORKERS=8` | **426.886 s** | 0.837 | 74.2 % | 4.6 % | 5.1 s | 15.14 | 0.7 % |
| m1-full | 512 + 512 | as R5, the plan's rule | **2,484.701 s** | | 75.7 % | 2.6 % | 12.3 s | 13.08 | 0.1 % |
| m2-R1 | 16 + 16 | SP1's defaults, every CPU (quota 23.04), the kind of machine of M8 | 960.820 s | 1.000 | 39.3 % | 40.5 % | 368.3 s | 11.28 | 12.5 % |
| M8 | 16 + 16 | SP1's defaults, the machine of M8 (quota 23.04) | 893.255 s | | 42.1 % | 32.6 % | not logged | not read | not read |
| M8 | 512 + 512 | as above | 4,673.533 s | | 46.4 % | 24.3 % | not logged | 12.45 | 11.2 % |

Every run was made with SP1's log raised to level debug for the targets of section H15. The shares of samples are over
each whole command, the set-up of the key included; "Permit free" is the time no proof held the GPU server's permit
between `Proving with mode` and `Destroying key` (section 5). The rows of M8 are those of its record
(`research/runs/M8-exit-test.md`, sections 8 and 9: the CPU use of the container there is from readings a minute apart
during the full request only).

The proving times, samples and counters are measured; the averages, shares and ratios are derived by `python3 -I
model/m5_proof.py --m9` (section 8). **One proof of each configuration**: every ratio between two of them is a
ratio of two runs, and how much of it is the configuration and how much the run is not established. Machine 1 and
machine 2 differ in more than their CPUs (the table of machines below).

**The full request.** With the configuration of R5, which the plan's rule picked (426.886 s is at most 0.95 times R1's
510.109 s), the request of 512 + 512 tokens took **2,484.701 s** of proving on machine 1 (measured), **0.532 times** the
4,673.533 s of M8 (derived), and its multiple of serving cost became **8.02 x 10^4**, from 1.51 x 10^5 (derived by
`python3 -I model/serving.py --proofs research/runs/M9-exit-test.md`; one L40S over one L40S, as in
`research/runs/serving-time.md`, and not the benchmark's figure). The permit of the GPU server was held 99.5 % of its
proving. One proof, on another machine than M8's and with other settings: how much of the ratio each of them gave is not
established.

**No security claim is made.** `VERIFIED` means that SP1's verifier accepts the proof for the recorded guest
program and that the public values are the claim. A refusal shows that this change was refused, and nothing about
changes that were not tried. `specs/SPEC-0002-checked-matmul.md` is a draft that nobody has reviewed, and the guest
program is unaudited. No setting tried here changes the program or its key; `SP1_WORKER_VERIFY_INTERMEDIATES=false`
turns off SP1's own check of each shard proof inside the prover, so a fault in one would show only as a refused
final proof; every final proof here was verified, on the machine and on this Mac.

**Who ran what.** One session did all of it, unattended, on the owner's go-ahead given in advance for this
milestone (at most US$10 for all of M9 and at most three rentals): it read the server's source, wrote the scripts,
rented two machines, ran the set-up and the runs, copied the files off and checked them, gave each machine back,
verified the proofs on this Mac and wrote this record. The estimate, the price and the money spent are in the
session's report to the owner, not here. **What sections 2 to 5 show cannot be run again without such machines**:
it is what the files copied off them say. The machines are described by their hardware only; nothing of the rental
is recorded: no provider, no host, no address, no price.

What the exit test asks for, and where it is shown:

| Asked for | Evidence |
|---|---|
| Every proof made under M9 verified on the laptop with `scripts/m5-gpu-verify.sh` against the key of M7, with the 10 changed cases refused | section 6: for each of the seven proofs of GPT-2 124M `VERIFIED`, exit code 0, and `M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED`; the two proofs of the synthetic model, which every first run makes before the request, `VERIFIED` with `intgpt2-verify` against its commitment |
| For each configuration, the proving time, the average GPU utilisation, the share of samples at 0 %, the CPU use and the throttling, in a table derived by `model/m5_proof.py` | the table above and section 8, from the `RUN` and `RESULT` lines of section 3 and the tables of samples of section 4 |
| The proof of 512 + 512 tokens set beside M8's 4673.533 s with its new multiple of serving cost (`model/serving.py --proofs`) | section 8 |
| What the GPU waited for, as far as part A's reading and the logs show it, marked as not established where they do not | section 9, from section 5 (the permit of the GPU server in the lines at level debug) and section H15 |
| For each of the three things the owner asked for, what M9 found | section 10 |
| Beside: the stop rules | section 10: none fired |
| Beside: the bundle made again at the commit it was made from | section 7 |
| Beside: the tests | section 11 |
| Beside: two verifiers, and the rounds of fixes their reports asked for | section 12 |

| | Machine 1 (m1) | Machine 2 (m2) |
|---|---|---|
| Card | one NVIDIA L40S, 49,140 MiB, **ECC disabled**; driver 595.91.07, CUDA 13.2 | one NVIDIA L40S, 46,068 MiB, **ECC enabled**; driver 570.211.01, CUDA 12.8 |
| Same on both cards | the maximum clocks, 2,520 MHz for the processors and 9,001 MHz for the memory; PCIe generation 4, 16 lanes, at the time of the reading; a power limit of 350 W | |
| CPUs | two Intel Xeon Gold 6438M, 32 cores and 64 logical CPUs each, 128 visible; 2 NUMA nodes | two Intel Xeon Platinum 8558, 48 cores and 96 logical CPUs each, 192 visible; 4 NUMA nodes |
| Container | `cpu.max` `4095999 100000`, at most 40.96 CPUs; `memory.max` 599,595,679,744 bytes; 175,112,192 KiB of `/dev/shm` | `cpu.max` `2304000 100000`, 23.04 CPUs; `memory.max` 734,532,730,880 bytes; 131,072,000 KiB of `/dev/shm` |
| System | Ubuntu 24.04.5 LTS container, kernel Linux 6.8.0-142, x86-64; 60G of disk free | Ubuntu 24.04.5 LTS container, kernel Linux 5.15.0-186, x86-64; 60G of disk free |
| Against M8's machine | another CPU, quota, kernel, driver and card memory | the same CPU, number of CPUs, quota, `memory.max`, kernel, driver, card memory and `/dev/shm` as the machines of M5, M6 and M8, as their records print them (`research/runs/M8-exit-test.md`, sections 2 and 5) |
| Runs | R1 to R5 of 16 + 16 tokens, then the full request | R1 of 16 + 16 tokens |

| | |
|---|---|
| SP1 | release `v6.10.0`, commit `d83ed91`; SP1's GPU server of that release, prebuilt (`sp1-gpu-server --version` in section 2) |
| Guest program | 202,456 bytes, SHA-256 `c6460347...4a5c`; verifying-key hash `0x007b46b3...73b5`; printed on both machines and here, and the same as in `crates/verifier/program.txt` (sections 2, 3 and 6) |
| This Mac | Apple M4 Pro, macOS 15.6.1 (Darwin 24.6.0, arm64), rustc 1.100.0, Python 3.14.7 (section 6) |

All from the set-up logs and `card-and-limits.txt` (section 2), but the ECC, clocks, PCIe link and power limit, which are
from `card-and-limits.txt` alone, one reading per machine during its runs.

How to read it:

- **Recorded at commit `6ef2f47` (`6ef2f47baf5a99ddc96798820088b03122234cd9`) of branch `m9-feed-gpu-2026-11-25`, in one
  fresh clone.** That commit holds every program, script and test that this record runs; after it, documents were
  changed and this file was written, and `model/m5_proof.py` got one more line in its table of configurations (the first
  proofs of a request on two machines side by side), with a test, in commit `7f6de1c`; section 8 was run with it. The
  first round of fixes after the verifiers (section 12) changed the header of `scripts/m9-gpu-runs.sh`, a comment, and
  added a test of it, and changed no other code. The clone had no downloaded files, no Python environment and no build output; what a command needed, the commands
  above it made. From outside the clone came the tools of `BUILDING.md`, "Set up", the packages in the caches of
  cargo and uv, GPT-2's downloaded files (section 7) and the files copied off the two machines, which section 1
  names and which are not tracked.
- **The files of the machines**, in `out/m9/gpu-m1` and `out/m9/gpu-m2`: the output of `scripts/m5-gpu-setup.sh`
  (`m5-gpu-setup.txt`), the log of `scripts/m9-gpu-runs.sh` (`m9-runs-mN.log`), the log of each run of
  `scripts/m5-gpu-run.sh` (`gpu-run-LABEL.log`), and for each proof the proof file, its table of samples, the text
  output of the proving command (`.prove.txt`, with SP1's lines at level debug) and of the verifying command; on
  machine 1 also the output of the witness command that made the hints of 512 + 512 tokens there. Beside them, made
  by commands of the session and by no script of the repository: `sums-mN.txt`, the SHA-256 that the machine
  computed for each file before it was copied; `copy-list-mN.txt`, the list of files to copy; the `.xz` copies of the
  `.prove.txt` files, compressed on the machine for the copy and unpacked here (section 1 shows that each unpacks to
  the file of the machine); and `card-and-limits.txt`, one reading of `nvidia-smi` and of the container's `cpu.max`
  and `memory.max` per machine, taken during the runs. The `.prove.txt` files hold 42,614 to 42,630 lines at level
  debug for a proof of 16 + 16 tokens and 251,020 for the full request, as the log of each run says, and are not
  quoted; section 5 is derived from them, and every other line of each is a line of the log of its run.
- **Terminal codes.** With `--log`, SP1's loggers write colour codes into their lines. Section 3 shows the logs with
  them taken out, by the command it shows; the SHA-256 of section 1 are of the files as they were copied.
- Commands are shown as run from the repository root. `<repo>` stands for the repository root and `<the working copy
  of this repository>` for the checkout that the files were copied from.
- The `RESULT prove`, `SAMPLES` and `CPU` lines and the first eight columns of the samples are read as in the record of
  M8 (`research/runs/M8-exit-test.md`, "How to read it"). Since M9 each run of `scripts/m5-gpu-run.sh` prints a `RUN`
  line before each proof and with its summary, with the configuration: its label, the CPUs it was given (`all`, or a
  number and the list that `taskset` was given), the CPUs the script could run on, the container's quota from
  `cpu.max`, and each variable that it set (`env=NAME=VALUE`); an `AFFINITY` line with the CPUs that the proving
  command, the GPU server and the server's children (the executor of the guest, `sp1-native-runn`) were allowed, read
  from their `/proc/PID/status` while they ran; a `SERVER-ENV` line with the value in the server's environment of
  each variable the run set, read from its `/proc/PID/environ`; and a `CONTAINER` line. The samples have five more
  columns: the time of the sample in seconds since 1970, and over the interval since the sample before, from the
  container's `/sys/fs/cgroup/cpu.stat`, the CPUs its processes used, the periods counted, those in which it was
  throttled, and the seconds of throttling (the header of `scripts/m5-gpu-run.sh`).
- **GPU utilisation is what `nvidia-smi` reports**, once about every 5 s, not a measurement of how much of the card's
  work was useful. A sample at 0 % is one in which no kernel ran over `nvidia-smi`'s last sampling period, whose length
  the driver chooses and this record does not know.
- **The permit**, in section 5: SP1's GPU server has one permit for the card; a proof of a shard takes it before its
  traces are on the card and releases it after the shard is proved (section H15). The server's line `permit acquired
  for` at level debug gives, when the permit is released, how long it was held; `Proving shard` is printed once the
  shard's traces are on the card. "Free" means that no proof held the permit.
- **Grades** (defined in `README.md`). *Measured*: a figure that a command in the logs or in this record printed about
  its own run. *Derived*: arithmetic on measured figures, done by `model/m5_proof.py` and `model/serving.py`.
  *Projected*: the rate of a proof applied to a request that was not proved by it.

**What the files do not show, as the session that made the runs reports it.** These are not in any file that was
read here, except where a section is named:

- **The bundle** was made with `scripts/m5-bundle.sh 16x16` at commit `f227c88`, then the head of this branch, and was
  149,340,160 bytes with the SHA-256 `44732529...1bd3`; on each machine its SHA-256 was printed again, the same,
  `sha256sum -c SHA256SUMS` passed for every file in it, and its `commit.txt` named `f227c88`. Section 7 makes it again
  from that commit. After it, up to the recorded commit, nothing under `scripts/` changed and, under `crates/`, only
  `crates/README.md` (section 7, the last command); the rounds of fixes after the verifiers then changed the header
  of `scripts/m9-gpu-runs.sh`, a comment (section 12). The hints of 512 + 512 tokens were not in it: machine 1 made them with the witness command and held
  them to the record of M7 before any proof (section 3, its log).
- **The machines.** Machine 1 was rented at 20:55:27Z and given back at 22:33:07Z on 24 Nov 2026; copying the bundle to
  it went from 20:57:08Z to 20:59:53Z, and its set-up started at 21:00:22Z, the time that `nvidia-smi` printed at its
  start. Machine 2 was rented at 21:21:39Z and given back at 21:48:47Z; copying the bundle to it went from 21:23:40Z to
  21:24:19Z, and its set-up started at 21:24:24Z. On each, the session started the set-up and, if it ended with exit code
  0, `scripts/m9-gpu-runs.sh --machine N --cap-hours H --foreground` (`--cap-hours 4` on machine 1, `--only R1
  --cap-hours 1` on machine 2), in one command in the background; the first line of each driver's log has its start.
  The plan's "Machine 2, only if the cap and the night allow" was run while machine 1 was still working, since it did
  not depend on machine 1's results.
- **No GitHub token and no history of the repository were on the machines**: the bundle holds the output of `git
  archive`, and it was copied over SSH with a key made for each rental and deleted afterwards. The laptop's own public
  key was registered with the rental account before the first rental, as the plan asks; it was not used for the
  copies, because it needs a passphrase.
- **Timers and watchers.** Each machine's own stop timer was set when its container started: 4 h 45 min on machine 1,
  1 h 30 min on machine 2; a second timer on the laptop a few minutes after each; none fired. The session's watchers
  read the last line of a log every 30 seconds and ended on the last line each script prints, `SETUP EXIT` and `M9
  RUNS DONE`: on machine 2 the driver printed it at 21:47:26Z and the watcher saw it at 21:47:45Z; on machine 1 the
  driver printed it at 22:31:07Z and the watcher saw it at 22:31:26Z. Each machine was given back once its files were
  copied off and their SHA-256 compared with those the machine had computed (`sums-mN.txt`); after machine 1 was given
  back the provider listed no instance.
- **What ran on the machines beside the runs.** The files of R1 to R5 of machine 1 were copied off while the next run was
  being made: each `.prove.txt` was compressed with `xz` on one CPU at the lowest priority (`nice -n 19`; those of R2, R3
  and R4 on CPU 127, which was outside the CPUs of R3, the run going on when R2's was compressed), then copied with
  `scp`; the rest after its last run.
  During R1 a first copy of R1's output was taken while it was still being written (it came complete; its SHA-256 is
  that of the machine). Several times during the runs a command of the session read the samples or counted lines of an
  output with `grep`, to follow the progress; once, during R1 of machine 2, it ran a copy of `model/m5_proof.py
  --permits` there at the lowest priority on the partial output of its proof, and once read the core permits' times on
  both machines with `grep`. `card-and-limits.txt` was read on each machine once, at 21:37:36Z and 21:37:46Z, during R4
  of machine 1 and R1 of machine 2. None of this was measured; each used a few seconds of one CPU at most, beside runs
  that used 6 to 15 of them.
- **Copying from machine 1 ran at about 20 to 35 kB/s for one stream**, about 95 kB/s with four; the outputs of the
  proofs compress about 43 times with `xz`, so the copies took seconds.
- **The laptop's Rust toolchain.** Its stable toolchain became 1.100.0 during the session, from 1.99.0 at M8: a command
  ran `rustc --version` inside the clone of SP1, whose `rust-toolchain.toml` names the channel `stable`, and rustup
  updated that channel. Nothing in the clone of SP1 was built or run. The builds of this record ran with 1.100.0; the
  machines installed 1.99.0 (`scripts/m5-gpu-setup.sh`).

### 1. The clone, and the files of the two machines

A fresh clone at the recorded commit, with nothing uncommitted, and the files copied off the two machines copied
into `out/m9/gpu-m1` and `out/m9/gpu-m2`, which git ignores. The SHA-256 of each file that the machine listed in
`sums-mN.txt`, computed there before the file was copied, is checked against that list (`OK` for each), and each `.xz`
copy unpacks to its `.prove.txt`. Three files of each folder are not in that list: `sums-mN.txt` itself and
`copy-list-mN.txt`, which the command that made the list wrote beside it, and `card-and-limits.txt`, which a command
of the session wrote on this Mac from a reading on the machine; only the SHA-256 printed here, on this Mac, covers
them.

```
$ git clone -q <the working copy of this repository> clean
$ cd clean
$ git checkout -q m9-feed-gpu-2026-11-25
$ git rev-parse HEAD
6ef2f47baf5a99ddc96798820088b03122234cd9
$ git status --short | wc -l
       0
$ mkdir -p out/m9 && cp -R <the working copy of this repository>/out/m9/gpu-m1 <the working copy of this repository>/out/m9/gpu-m2 out/m9/ && ls out/m9/gpu-m1 out/m9/gpu-m2
out/m9/gpu-m1:
card-and-limits.txt
copy-list-m1.txt
gpu-16x16-20261124T210255Z.proof
gpu-16x16-20261124T210255Z.prove.txt
gpu-16x16-20261124T210255Z.prove.txt.xz
gpu-16x16-20261124T210255Z.samples.csv
gpu-16x16-20261124T210255Z.verify.txt
gpu-16x16-20261124T211154Z.proof
gpu-16x16-20261124T211154Z.prove.txt
gpu-16x16-20261124T211154Z.prove.txt.xz
gpu-16x16-20261124T211154Z.samples.csv
gpu-16x16-20261124T211154Z.verify.txt
gpu-16x16-20261124T212114Z.proof
gpu-16x16-20261124T212114Z.prove.txt
gpu-16x16-20261124T212114Z.prove.txt.xz
gpu-16x16-20261124T212114Z.samples.csv
gpu-16x16-20261124T212114Z.verify.txt
gpu-16x16-20261124T213251Z.proof
gpu-16x16-20261124T213251Z.prove.txt
gpu-16x16-20261124T213251Z.prove.txt.xz
gpu-16x16-20261124T213251Z.samples.csv
gpu-16x16-20261124T213251Z.verify.txt
gpu-16x16-20261124T214125Z.proof
gpu-16x16-20261124T214125Z.prove.txt
gpu-16x16-20261124T214125Z.prove.txt.xz
gpu-16x16-20261124T214125Z.samples.csv
gpu-16x16-20261124T214125Z.verify.txt
gpu-512x512-20261124T214847Z.proof
gpu-512x512-20261124T214847Z.prove.txt
gpu-512x512-20261124T214847Z.prove.txt.xz
gpu-512x512-20261124T214847Z.samples.csv
gpu-512x512-20261124T214847Z.verify.txt
gpu-run-m1-full.log
gpu-run-m1-R1.log
gpu-run-m1-R2.log
gpu-run-m1-R3.log
gpu-run-m1-R4.log
gpu-run-m1-R5.log
gpu-smallest-20261124T210255Z.proof
gpu-smallest-20261124T210255Z.prove.txt
gpu-smallest-20261124T210255Z.prove.txt.xz
gpu-smallest-20261124T210255Z.samples.csv
gpu-smallest-20261124T210255Z.verify.txt
m5-gpu-setup.txt
m9-runs-m1.log
m9-witness-512x512.txt
sums-m1.txt

out/m9/gpu-m2:
card-and-limits.txt
copy-list-m2.txt
gpu-16x16-20261124T213035Z.proof
gpu-16x16-20261124T213035Z.prove.txt
gpu-16x16-20261124T213035Z.prove.txt.xz
gpu-16x16-20261124T213035Z.samples.csv
gpu-16x16-20261124T213035Z.verify.txt
gpu-run-m2-R1.log
gpu-smallest-20261124T213035Z.proof
gpu-smallest-20261124T213035Z.prove.txt
gpu-smallest-20261124T213035Z.prove.txt.xz
gpu-smallest-20261124T213035Z.samples.csv
gpu-smallest-20261124T213035Z.verify.txt
m5-gpu-setup.txt
m9-runs-m2.log
sums-m2.txt
$ shasum -a 256 out/m9/gpu-m1/* out/m9/gpu-m2/*
cad5250ebc95aa6639be911a0bf963c9deed3b0f5fbd31f93831c2aa4b60da2b  out/m9/gpu-m1/card-and-limits.txt
d9a914dc33dc7ae6d77ed638cb98d60936eaa551b4370db11573f800e618d5ef  out/m9/gpu-m1/copy-list-m1.txt
123fcbf8778b05fbad7a7417667f786b8e9a1f9549f128de65a3e53dff2b8184  out/m9/gpu-m1/gpu-16x16-20261124T210255Z.proof
bf89b1cd43a47eee1bf297aab08b6356081f4be08ec0242f7cf95e0c675f7f25  out/m9/gpu-m1/gpu-16x16-20261124T210255Z.prove.txt
969ffe715ab38e5e4cc6ddc28c08d31bd699ae2c6fb93271dff49910717488cd  out/m9/gpu-m1/gpu-16x16-20261124T210255Z.prove.txt.xz
b2d654b7a27ff8556c384c654311b21acdb3fba763d8846036993a0bbe775e39  out/m9/gpu-m1/gpu-16x16-20261124T210255Z.samples.csv
5a7e58f1ecdf813592cf33f7485b6a268a324d99969c9d6f7b9779f676935031  out/m9/gpu-m1/gpu-16x16-20261124T210255Z.verify.txt
00cb12f83fed3e3e7fd07a3691936ba628f0f58195577d88f09f94896560fa51  out/m9/gpu-m1/gpu-16x16-20261124T211154Z.proof
a1a2d67352b07a36abaefbc3fd2052dc039057edb6e41741bd2146739495e3f9  out/m9/gpu-m1/gpu-16x16-20261124T211154Z.prove.txt
83b29a0da6f4451608a58dee5675804093e4763ac5ed3a011d0498b21f74e9f5  out/m9/gpu-m1/gpu-16x16-20261124T211154Z.prove.txt.xz
966d41b8e74403b255bd0e378e3a8bb8dba305196b8a99d6217fdf8288679947  out/m9/gpu-m1/gpu-16x16-20261124T211154Z.samples.csv
32cffe7cb2c410157c53de41e4487d32b04605bf1974c1ac7a3bc62306ce67ed  out/m9/gpu-m1/gpu-16x16-20261124T211154Z.verify.txt
219622939369f2d7f5e2596e1641917b8f6523ce54d6f33ba3025f81f35d808f  out/m9/gpu-m1/gpu-16x16-20261124T212114Z.proof
7112636b39f92d1fb9dba597ec2b441060639fd767af1d5d3344261c5ddb480c  out/m9/gpu-m1/gpu-16x16-20261124T212114Z.prove.txt
e1ed9fcd6424ad43aa76150372d88350def8d033787fe6ed9234c56e53b9842e  out/m9/gpu-m1/gpu-16x16-20261124T212114Z.prove.txt.xz
b84d4fee68543edfe6a4e24c09656388ed22ab980b42227524e212f8b7c04ed2  out/m9/gpu-m1/gpu-16x16-20261124T212114Z.samples.csv
fc3ab1ebad0ffef70ca8b43df733523fff3cf8458231dd71bfb8d4c4e7bd8e01  out/m9/gpu-m1/gpu-16x16-20261124T212114Z.verify.txt
8e7f92c4abb2b672d1fc31c96dbd74484006a324203991a9431cc18e50cd55f9  out/m9/gpu-m1/gpu-16x16-20261124T213251Z.proof
4d419a9bdc47aa2c3f54ed9bf980503e420d14e9b4738c31c8d3bbbe1c258a43  out/m9/gpu-m1/gpu-16x16-20261124T213251Z.prove.txt
37be2bb857d87b994cae5b46c02276f86ba65c345e10a02eef246f6c04f8c73c  out/m9/gpu-m1/gpu-16x16-20261124T213251Z.prove.txt.xz
2b4530046e7e451d320abeb0658bc13d6d5ab3dddeb4071fc9cdf31535e6aa45  out/m9/gpu-m1/gpu-16x16-20261124T213251Z.samples.csv
72aaf91a0bb56c72c2b0f8f5a39ddc57dd593cb9a3d8bfa0b827bbbf0cc7c490  out/m9/gpu-m1/gpu-16x16-20261124T213251Z.verify.txt
ef04868fc628d398d1d2a60390f4c25210901193009ceb6fadd03098d3b276fc  out/m9/gpu-m1/gpu-16x16-20261124T214125Z.proof
a4f4afbf00db6815b66f8b93a335250755e323526c3e25ae67908cc949327fee  out/m9/gpu-m1/gpu-16x16-20261124T214125Z.prove.txt
907c4fd724167942b556497ccbcd9e80813f1cb34246d9f7c04abf7db618bd13  out/m9/gpu-m1/gpu-16x16-20261124T214125Z.prove.txt.xz
fcea0dfb8ca0f0f52024bfefbb169eb3148c5e2a027a98f5ad62ddf2df435416  out/m9/gpu-m1/gpu-16x16-20261124T214125Z.samples.csv
88225d5891853ec97e3fd3732735b61911e35f3edf0e1f2470f8f1d71e7945c2  out/m9/gpu-m1/gpu-16x16-20261124T214125Z.verify.txt
bbc4fb706bdd59bcca8702a4d243aa4f111bc6786826526e4087581e1fac9b35  out/m9/gpu-m1/gpu-512x512-20261124T214847Z.proof
8691e204acedbb1e7c48ea00740cc81eead3063592122ad516dd1f79cfee457c  out/m9/gpu-m1/gpu-512x512-20261124T214847Z.prove.txt
c330a68b1a7a604ccbad59af4bf22f53bdbd1dd0ea1bdb06d8b676603848b045  out/m9/gpu-m1/gpu-512x512-20261124T214847Z.prove.txt.xz
ee71a186dce6cacbbd2fc19eb249a407b6469139f2040bbf04a495a2cff42ecc  out/m9/gpu-m1/gpu-512x512-20261124T214847Z.samples.csv
ffecd798f8ff66cc8e280a83e49bc87320571f35c31274961a184d1969343749  out/m9/gpu-m1/gpu-512x512-20261124T214847Z.verify.txt
533d8f8c2cec6e98e3463471457bc8884c4c6cbf17785b2d15ee64e2139b126d  out/m9/gpu-m1/gpu-run-m1-full.log
c98e3c19552413daea89b538c76eaeff18cad93b9021a6b0cc06744e4eaeddac  out/m9/gpu-m1/gpu-run-m1-R1.log
2fc933e51b920b9b3f231c83cf7bf614daf5f9369d3a11dd1abd27c653986fc0  out/m9/gpu-m1/gpu-run-m1-R2.log
74e20c6240c96bca3b036560d813ccec779d9b71d7727a2924a53fa448d3bb1f  out/m9/gpu-m1/gpu-run-m1-R3.log
07766be32b773ba20e3c5bd592ec83440900840e1bbfb8a362c552a10ec10977  out/m9/gpu-m1/gpu-run-m1-R4.log
673c4dd3aaafbb4f08415b321300610ce1f9b8489a1abbd9819a245ecbc239a5  out/m9/gpu-m1/gpu-run-m1-R5.log
13af2014c8f305bd2cbb0c48c75122099b2c2361ee73867957683ff95062775d  out/m9/gpu-m1/gpu-smallest-20261124T210255Z.proof
88f83cb71df150c2a7572a8f0c549d6c0b1a3d21ad841db99b78264260037752  out/m9/gpu-m1/gpu-smallest-20261124T210255Z.prove.txt
bfdc3e25ffb264149190d616653783670a8ac85ba96fbca8b429a11037095ef9  out/m9/gpu-m1/gpu-smallest-20261124T210255Z.prove.txt.xz
067d07b39338ac89d7079ec2c185515e2f4ebc77ab916b9063ab4b43aab6f6e9  out/m9/gpu-m1/gpu-smallest-20261124T210255Z.samples.csv
850dc700d0305f6c0bbe62038ebf38a8043e472a6bd37716027aa32cec8caf2b  out/m9/gpu-m1/gpu-smallest-20261124T210255Z.verify.txt
4144882dc38dd181ca0c84a206a54d81b13e61ccfa4b779f01c0e6797d3c4e15  out/m9/gpu-m1/m5-gpu-setup.txt
c176407f439f4750c8ec0bf0bba3a844a3271b44fbf3e34eee2e049b78fdf256  out/m9/gpu-m1/m9-runs-m1.log
79afec8a050fd223086a6c98439615f90d0d172d80d063f7d761fea64a386f77  out/m9/gpu-m1/m9-witness-512x512.txt
9422658a97cb783102f9c6c63e6f8d9e505c2db87449a55627fedea0ef0db121  out/m9/gpu-m1/sums-m1.txt
b5967dc38de4922d262e1c439bdd7752a34871bfbdc1ba9b10a5944f27a3a687  out/m9/gpu-m2/card-and-limits.txt
b82e8c4eaeb4994eff081fad131cd33a9711fe4e4b95462e9aed22097093446e  out/m9/gpu-m2/copy-list-m2.txt
efb47e7555f5f1624b88d271b6248baa6846559a7580b09e97a913308cd22b9a  out/m9/gpu-m2/gpu-16x16-20261124T213035Z.proof
807f302f70676d073fe8acb8c47e6e08aefbf25378dc8381d4cc6dadc8cee997  out/m9/gpu-m2/gpu-16x16-20261124T213035Z.prove.txt
68340e320f7722cca27795d5350361fe9c67ae16dbaa02221a42bc50478c4b2a  out/m9/gpu-m2/gpu-16x16-20261124T213035Z.prove.txt.xz
a4d2748626d08398f2ba989585f70e5e44205ae95ba2b743a0536446fd949b5b  out/m9/gpu-m2/gpu-16x16-20261124T213035Z.samples.csv
02f10eea68ca3acbebe9fd465bea491f579f4d901968ddc8ffa62d95133bbe29  out/m9/gpu-m2/gpu-16x16-20261124T213035Z.verify.txt
e32401748742ce39428b5c092051c653b04176e30ea9dea92aaf3fd684283a6f  out/m9/gpu-m2/gpu-run-m2-R1.log
5393655c3639729115512f5ce3514f5722b552ff4e9585f50898d450172b0569  out/m9/gpu-m2/gpu-smallest-20261124T213035Z.proof
4192ea1498a5c24d258e2efaba39648db626bb301d74c64044479ffdda94f5ce  out/m9/gpu-m2/gpu-smallest-20261124T213035Z.prove.txt
92d6ae780e1a324e15494e3a04e31ce3d42660ddba25d3fa6b3799e4f129cf03  out/m9/gpu-m2/gpu-smallest-20261124T213035Z.prove.txt.xz
a7585c47220dedb309f81059f527d7200092d42f289c3be355d1778241c79e0f  out/m9/gpu-m2/gpu-smallest-20261124T213035Z.samples.csv
95d5db447d57c93b40ba03980a27b4f85bbddab9e1952e230231f902c6aed0a1  out/m9/gpu-m2/gpu-smallest-20261124T213035Z.verify.txt
c5a1c333faef2e361f4fa6e41f710a5a39a98759ac69d73482c9ef6289c03a22  out/m9/gpu-m2/m5-gpu-setup.txt
1f148a54689247852e9deb00c72b803e2689a6738dd2917feb978a869d5c66b9  out/m9/gpu-m2/m9-runs-m2.log
462ee377fd402cd5c8671629b0554800d45df34553c7b18f6288cd6ab6c6c1f2  out/m9/gpu-m2/sums-m2.txt
$ (cd out/m9/gpu-m1 && shasum -a 256 -c sums-m1.txt) | awk '{ print $NF }' | sort | uniq -c
  44 OK
$ (cd out/m9/gpu-m2 && shasum -a 256 -c sums-m2.txt) | awk '{ print $NF }' | sort | uniq -c
  13 OK
$ for f in out/m9/gpu-m*/*.prove.txt.xz; do xz -dc "$f" | cmp - "${f%.xz}" && echo "same: ${f%.xz}"; done
same: out/m9/gpu-m1/gpu-16x16-20261124T210255Z.prove.txt
same: out/m9/gpu-m1/gpu-16x16-20261124T211154Z.prove.txt
same: out/m9/gpu-m1/gpu-16x16-20261124T212114Z.prove.txt
same: out/m9/gpu-m1/gpu-16x16-20261124T213251Z.prove.txt
same: out/m9/gpu-m1/gpu-16x16-20261124T214125Z.prove.txt
same: out/m9/gpu-m1/gpu-512x512-20261124T214847Z.prove.txt
same: out/m9/gpu-m1/gpu-smallest-20261124T210255Z.prove.txt
same: out/m9/gpu-m2/gpu-16x16-20261124T213035Z.prove.txt
same: out/m9/gpu-m2/gpu-smallest-20261124T213035Z.prove.txt
$ git status --short | wc -l
       0
```

### 2. The machines and their set-up

The output of `scripts/m5-gpu-setup.sh` on each machine, cut to the lines that describe the machine and to the
decisions and results of its seven steps by the command of M8 (with two more patterns, `NUMA` and `MemTotal`); the
last line, `SETUP EXIT 0`, was written by the command of the session that started the script (`scripts/m5-gpu-setup.sh
.. > ../m5-gpu-setup.txt 2>&1; echo SETUP EXIT $? >> ../m5-gpu-setup.txt`); and the reading of the card and of the
container's limits that commands of the session made during the runs.

```
$ grep -E '^(20|===|\| NVIDIA-SMI|Linux|Architecture|CPU\(s\):|Model name|Thread|Core|Socket|NUMA|MemTotal|disk|system|card|CUDA|ACCEPTED|rustc|installed|libcudart|sp1-gpu-server|warning|    Finished|PROGRAM|IDENTICAL|SET UP|SETUP EXIT)' out/m9/gpu-m1/m5-gpu-setup.txt
=== 1/7 the machine
| NVIDIA-SMI 595.91.07              Driver Version: 595.91.07      CUDA Version: 13.2     |
Linux 6.8.0-142-generic x86_64
Architecture:                            x86_64
CPU(s):                                  128
Model name:                              Intel(R) Xeon(R) Gold 6438M
Thread(s) per core:                      2
Core(s) per socket:                      32
Socket(s):                               2
MemTotal:       1056449472 kB
disk free in this folder: 60G
system: Ubuntu 24.04.5 LTS
=== 2/7 may this card be used?
card: NVIDIA L40S, 49140 MiB, driver 595.91.07
CUDA version of the driver: 13.2
ACCEPTED: 1 card(s), none GeForce or Titan, CUDA 13.2
ACCEPTED: /dev/shm has 175112192 KiB
=== 3/7 apt packages: build-essential ca-certificates curl git procps python3 time tmux unzip
=== 4/7 Rust 1.99.0 and protoc
rustc 1.99.0 (b940084d7 2026-09-28)
installed: .tools/protoc-29.4 (libprotoc 29.4)
=== 5/7 SP1's GPU server and the CUDA runtime
libcudart.so.12: NVIDIA's package 12.8.90, in .tools/cuda-runtime-12.8.90, with its licence
sp1-gpu-server --version: 6.10.0
=== 6/7 the guest program file of the bundle, and the build
warning: intgpt2-sp1@0.1.0: Build skipped for intgpt2-guest at 2026-11-24 21:01:03 due to SP1_SKIP_PROGRAM_BUILD flag
    Finished `release` profile [optimized] target(s) in 1m 45s
    Finished `release` profile [optimized] target(s) in 14.01s
=== 7/7 the program of this build, and its verifying key as computed here
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
IDENTICAL: the program and its verifying key, computed on this machine, are the recorded ones
SET UP. Next: scripts/m5-gpu-run.sh
SETUP EXIT 0
$ cat out/m9/gpu-m1/card-and-limits.txt
2026-11-24T21:37:36Z
name, memory.total [MiB], ecc.mode.current, clocks.max.sm [MHz], clocks.max.memory [MHz], pcie.link.gen.max, pcie.link.gen.current, pcie.link.width.max, pcie.link.width.current, power.limit [W], power.max_limit [W], driver_version
NVIDIA L40S, 49140 MiB, Disabled, 2520 MHz, 9001 MHz, 4, 4, 16, 16, 350.00 W, 350.00 W, 595.91.07
6.8.0-142-generic
4095999 100000
599595679744
$ grep -E '^(20|===|\| NVIDIA-SMI|Linux|Architecture|CPU\(s\):|Model name|Thread|Core|Socket|NUMA|MemTotal|disk|system|card|CUDA|ACCEPTED|rustc|installed|libcudart|sp1-gpu-server|warning|    Finished|PROGRAM|IDENTICAL|SET UP|SETUP EXIT)' out/m9/gpu-m2/m5-gpu-setup.txt
=== 1/7 the machine
| NVIDIA-SMI 570.211.01             Driver Version: 570.211.01     CUDA Version: 12.8     |
Linux 5.15.0-186-generic x86_64
Architecture:                            x86_64
CPU(s):                                  192
Model name:                              INTEL(R) XEON(R) PLATINUM 8558
Thread(s) per core:                      2
Core(s) per socket:                      48
Socket(s):                               2
MemTotal:       2113417908 kB
disk free in this folder: 60G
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
warning: intgpt2-sp1@0.1.0: Build skipped for intgpt2-guest at 2026-11-24 21:27:36 due to SP1_SKIP_PROGRAM_BUILD flag
    Finished `release` profile [optimized] target(s) in 3m 12s
    Finished `release` profile [optimized] target(s) in 26.77s
=== 7/7 the program of this build, and its verifying key as computed here
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
IDENTICAL: the program and its verifying key, computed on this machine, are the recorded ones
SET UP. Next: scripts/m5-gpu-run.sh
SETUP EXIT 0
$ cat out/m9/gpu-m2/card-and-limits.txt
2026-11-24T21:37:46Z
name, memory.total [MiB], ecc.mode.current, clocks.max.sm [MHz], clocks.max.memory [MHz], pcie.link.gen.max, pcie.link.gen.current, pcie.link.width.max, pcie.link.width.current, power.limit [W], power.max_limit [W], driver_version
NVIDIA L40S, 46068 MiB, Enabled, 2520 MHz, 9001 MHz, 4, 4, 16, 16, 350.00 W, 350.00 W, 570.211.01
5.15.0-186-generic
2304000 100000
734532730880
```

### 3. The runs

The log of `scripts/m9-gpu-runs.sh` on each machine, whole, then the log of each run of `scripts/m5-gpu-run.sh` that
it started, whole, with the terminal codes taken out. Each run's log names the configuration, then for each proof its
`RUN` line, the lines `start` and `end`, the output of the proving command without its lines at level debug (a line
says how many were left out and where they are), and the verification on the machine; at the end the summary lines
of each proof.

```
$ cat out/m9/gpu-m1/m9-runs-m1.log
M9 runs on machine 1, 2026-11-24T21:02:45Z; time left 4 hours
machine: 128 CPUs online; the quota of the container: 4095999 100000
CPU(s):                                  128
Model name:                              Intel(R) Xeon(R) Gold 6438M
Thread(s) per core:                      2
Core(s) per socket:                      32
Socket(s):                               2
CPU(s) scaling MHz:                      22%
NUMA node(s):                            2
MemTotal:       1056449472 kB
MemAvailable:   1025035448 kB
memory.max of the container: 599595679744
/dev/shm: 175112192 KiB
every CPU of the container: 40; half: 20; a quarter, at least 8: 10
SP1's log: RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
== 2026-11-24T21:02:45Z the hints of 512 + 512 tokens
    Finished `release` profile [optimized] target(s) in 4.21s
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 512 reply 512 logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43 values 25731584
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
reply is the greedy reply: yes
intgpt2 witness: 1024 positions, 40 threads, 5.34 s (weights file read before the clock started; writing out/m5/requests/512x512.hints.bin included)
IDENTICAL: the hints of 512 + 512 tokens made here are those of research/runs/M7-exit-test.md
== 2026-11-24T21:02:55Z run m1-R1: 16x16 
AFFINITY proof=16x16 gpu_server_children: sp1-native-runn=0-127
AFFINITY proof=16x16 prove=0-127 gpu_server=0-127
AFFINITY proof=smallest prove=0-127 gpu_server=0-127
CONTAINER proof=16x16 samples=102 mean_cpus=13.09 periods=5181 throttled_periods=14 throttled_s=0.469
CONTAINER proof=smallest samples=2 mean_cpus=1.14 periods=102 throttled_periods=0 throttled_s=0.000
CPU proof=16x16 samples=102 mean_cpu_busy_percent=11.2 mean_gpu_server_cpu_percent=1304.7 mean_prove_cpu_percent=0.4
CPU proof=smallest samples=2 mean_cpu_busy_percent=1.8 mean_gpu_server_cpu_percent=61.3 mean_prove_cpu_percent=5.7
GPU RUN DONE: 2 proof(s) made and verified, 539 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=not-counted gas=not-counted client_s=0.669 setup_s=10.455 prove_s=510.109 sp1_verify_s=0.074 peak_rss_bytes=453144576 gpu_server_peak_rss_bytes=24816803840 proof_bytes=1272787 public_values_bytes=218 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=0.928 setup_s=10.474 prove_s=1.701 sp1_verify_s=0.073 peak_rss_bytes=37773312 gpu_server_peak_rss_bytes=12547014656 proof_bytes=1272695 public_values_bytes=126 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
RUN proof=16x16 label=m1-R1 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=40.96 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
RUN proof=smallest label=m1-R1 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=40.96 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
SAMPLES proof=16x16 prover=cuda samples=103 gpu_mem_mib=27441 gpu_util_percent=100 gpu_server_rss_kib=24172104 prove_rss_kib=304848
SAMPLES proof=smallest prover=cuda samples=3 gpu_mem_mib=4949 gpu_util_percent=0 gpu_server_rss_kib=11701144 prove_rss_kib=39264
SERVER-ENV proof=16x16 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
SERVER-ENV proof=smallest RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
run m1-R1: done (2026-11-24T21:11:54Z)
== 2026-11-24T21:11:54Z run m1-R2: 16x16 --skip-smallest --cpus 20
AFFINITY proof=16x16 gpu_server_children: sp1-native-runn=0-19
AFFINITY proof=16x16 prove=0-19 gpu_server=0-19
CONTAINER proof=16x16 samples=109 mean_cpus=9.18 periods=5537 throttled_periods=0 throttled_s=0.000
CPU proof=16x16 samples=109 mean_cpu_busy_percent=8.3 mean_gpu_server_cpu_percent=914.2 mean_prove_cpu_percent=0.5
GPU RUN DONE: 1 proof(s) made and verified, 560 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=not-counted gas=not-counted client_s=0.677 setup_s=10.785 prove_s=544.724 sp1_verify_s=0.046 peak_rss_bytes=451870720 gpu_server_peak_rss_bytes=24777297920 proof_bytes=1272787 public_values_bytes=218 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
RUN proof=16x16 label=m1-R2 cpus=20 cpu_list=0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19 cpus_allowed=128 cpu_quota=40.96 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
SAMPLES proof=16x16 prover=cuda samples=110 gpu_mem_mib=27441 gpu_util_percent=100 gpu_server_rss_kib=23417676 prove_rss_kib=303940
SERVER-ENV proof=16x16 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
run m1-R2: done (2026-11-24T21:21:14Z)
== 2026-11-24T21:21:14Z run m1-R3: 16x16 --skip-smallest --cpus 10
AFFINITY proof=16x16 gpu_server_children: sp1-native-runn=0-9
AFFINITY proof=16x16 prove=0-9 gpu_server=0-9
CONTAINER proof=16x16 samples=136 mean_cpus=6.44 periods=6908 throttled_periods=0 throttled_s=0.000
CPU proof=16x16 samples=136 mean_cpu_busy_percent=6.3 mean_gpu_server_cpu_percent=640.5 mean_prove_cpu_percent=0.4
GPU RUN DONE: 1 proof(s) made and verified, 697 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=not-counted gas=not-counted client_s=0.688 setup_s=11.122 prove_s=680.151 sp1_verify_s=0.038 peak_rss_bytes=452734976 gpu_server_peak_rss_bytes=24856129536 proof_bytes=1272787 public_values_bytes=218 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
RUN proof=16x16 label=m1-R3 cpus=10 cpu_list=0,1,2,3,4,5,6,7,8,9 cpus_allowed=128 cpu_quota=40.96 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
SAMPLES proof=16x16 prover=cuda samples=137 gpu_mem_mib=27409 gpu_util_percent=100 gpu_server_rss_kib=24196716 prove_rss_kib=303920
SERVER-ENV proof=16x16 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
run m1-R3: done (2026-11-24T21:32:51Z)
== 2026-11-24T21:32:51Z run m1-R4: 16x16 --skip-smallest --env SP1_WORKER_VERIFY_INTERMEDIATES=false --env SP1_WORKER_USE_FIXED_PK=true
AFFINITY proof=16x16 gpu_server_children: sp1-native-runn=0-127
AFFINITY proof=16x16 prove=0-127 gpu_server=0-127
CONTAINER proof=16x16 samples=100 mean_cpus=12.80 periods=5081 throttled_periods=11 throttled_s=0.451
CPU proof=16x16 samples=100 mean_cpu_busy_percent=11.1 mean_gpu_server_cpu_percent=1275.5 mean_prove_cpu_percent=0.4
GPU RUN DONE: 1 proof(s) made and verified, 514 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=not-counted gas=not-counted client_s=0.677 setup_s=11.078 prove_s=498.207 sp1_verify_s=0.074 peak_rss_bytes=452132864 gpu_server_peak_rss_bytes=25440055296 proof_bytes=1272787 public_values_bytes=218 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
RUN proof=16x16 label=m1-R4 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=40.96 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true
SAMPLES proof=16x16 prover=cuda samples=101 gpu_mem_mib=27379 gpu_util_percent=100 gpu_server_rss_kib=23159656 prove_rss_kib=304620
SERVER-ENV proof=16x16 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
run m1-R4: done (2026-11-24T21:41:25Z)
the fastest of R1 to R4: m1-R4, 498.207 s of proving
== 2026-11-24T21:41:25Z run m1-R5: 16x16 --skip-smallest --env SP1_WORKER_VERIFY_INTERMEDIATES=false --env SP1_WORKER_USE_FIXED_PK=true --env SP1_WORKER_NUM_CORE_WORKERS=8
AFFINITY proof=16x16 gpu_server_children: sp1-native-runn=0-127
AFFINITY proof=16x16 prove=0-127 gpu_server=0-127
CONTAINER proof=16x16 samples=86 mean_cpus=15.14 periods=4367 throttled_periods=31 throttled_s=4.133
CPU proof=16x16 samples=86 mean_cpu_busy_percent=14.1 mean_gpu_server_cpu_percent=1509.8 mean_prove_cpu_percent=0.5
GPU RUN DONE: 1 proof(s) made and verified, 442 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=not-counted gas=not-counted client_s=0.676 setup_s=10.580 prove_s=426.886 sp1_verify_s=0.073 peak_rss_bytes=452104192 gpu_server_peak_rss_bytes=28021403648 proof_bytes=1272787 public_values_bytes=218 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
RUN proof=16x16 label=m1-R5 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=40.96 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
SAMPLES proof=16x16 prover=cuda samples=87 gpu_mem_mib=27315 gpu_util_percent=100 gpu_server_rss_kib=26860372 prove_rss_kib=304316
SERVER-ENV proof=16x16 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
run m1-R5: done (2026-11-24T21:48:47Z)
== 2026-11-24T21:48:47Z the runs of 16 + 16 tokens, by proving time (RESULT lines)
  m1-R1: 510.109 s; options: none
  m1-R2: 544.724 s; options: --cpus 20
  m1-R3: 680.151 s; options: --cpus 10
  m1-R4: 498.207 s; options: --env SP1_WORKER_VERIFY_INTERMEDIATES=false --env SP1_WORKER_USE_FIXED_PK=true
  m1-R5: 426.886 s; options: --env SP1_WORKER_VERIFY_INTERMEDIATES=false --env SP1_WORKER_USE_FIXED_PK=true --env SP1_WORKER_NUM_CORE_WORKERS=8
the fastest run: m1-R5, 426.886 s; R1: 510.109 s; the full request is proved with the configuration of m1-R5
the full request is estimated at 5.2320 times that run's proving time; with the margin 3203 s are needed, 11638 s are left
== 2026-11-24T21:48:47Z run m1-full: 512x512 --skip-smallest --env SP1_WORKER_VERIFY_INTERMEDIATES=false --env SP1_WORKER_USE_FIXED_PK=true --env SP1_WORKER_NUM_CORE_WORKERS=8
AFFINITY proof=512x512 gpu_server_children: sp1-native-runn=0-127
AFFINITY proof=512x512 prove=0-127 gpu_server=0-127
CONTAINER proof=512x512 samples=499 mean_cpus=13.08 periods=25336 throttled_periods=38 throttled_s=4.959
CPU proof=512x512 samples=499 mean_cpu_busy_percent=11.8 mean_gpu_server_cpu_percent=1302.7 mean_prove_cpu_percent=1.5
GPU RUN DONE: 1 proof(s) made and verified, 2540 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=512 reply=512 weights_bytes=128057104 hints_bytes=782698496 cycles=not-counted gas=not-counted client_s=0.682 setup_s=11.712 prove_s=2484.701 sp1_verify_s=0.071 peak_rss_bytes=2022309888 gpu_server_peak_rss_bytes=32649236480 proof_bytes=1276755 public_values_bytes=4186 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
RUN proof=512x512 label=m1-full cpus=all cpu_list=all cpus_allowed=128 cpu_quota=40.96 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
SAMPLES proof=512x512 prover=cuda samples=500 gpu_mem_mib=27315 gpu_util_percent=100 gpu_server_rss_kib=31557060 prove_rss_kib=1977100
SERVER-ENV proof=512x512 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
run m1-full: done (2026-11-24T22:31:07Z)
M9 RUNS DONE: 5 run(s) of 16 + 16 tokens and the full request (2026-11-24T22:31:07Z, 5302 s)
$ perl -pe 's/\e\[[0-9;]*m//g' out/m9/gpu-m1/gpu-run-m1-R1.log
request 16x16, prover cuda, time cap 1 hours, a sample every 5 s
configuration m1-R1: CPUs all (all), 128 CPUs this script may run on, the container's quota 40.96 CPUs
NVIDIA L40S, 49140 MiB, 595.91.07
Linux 6.8.0-142-generic x86_64
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
RUN proof=smallest label=m1-R1 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=40.96 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
start 2026-11-24T21:02:55Z: proof smallest, prover cuda, compressed
AFFINITY proof=smallest prove=0-127 gpu_server=0-127
SERVER-ENV proof=smallest RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
end   2026-11-24T21:03:11Z: proof smallest, exit code 0, 16 s by the clock of this script
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
the guest program is the recorded one (crates/verifier/program.txt)
hints values 2036 bytes 8144 sha256 218e0b28d20edb0dc917772e30256b0aa57ee435fd83e296257bbf2366b2e84a
native check of the hints, as the guest makes it:
hints digest 123b6710949faf5e63bff9557a21415585582b744e734032b6807422757afa50
seed d9e514582fc49b47adcd96c4d629bc3c5d46219e383c16ace76b8bf4f72db686
checked logits 5e88f50a40f32321b431f9b2acadda60003e32570aa6518580fa83505b149895
CHECKED hints=2036 challenges=260 weight_pass=2592 linear_rows=2708 attention=1224
proving: prover cuda, kind compressed, prompt 4 reply 5
2026-11-24T21:02:56.556584Z  INFO initializing cuda prover
Running sp1-gpu-server 6.10.0 with device 0
2026-11-24T21:02:56.838882Z  WARN sp1_gpu_server::server: Failed to remove orphaned socket: No such file or directory (os error 2)
2026-11-24T21:02:56.838968Z  INFO sp1_gpu_server::server: Server listening @ /tmp/sp1-cuda-0.sock
2026-11-24T21:02:56.865065Z  INFO sp1_gpu_server::server: Connection accepted
2026-11-24T21:03:07.309603Z  INFO sp1_gpu_server::server: Running setup
2026-11-24T21:03:07.339455Z  INFO starting proof generation mode=Compressed
2026-11-24T21:03:07.339750Z  INFO sp1_gpu_server::server: Proving with mode: Compressed
2026-11-24T21:03:09.113939Z  INFO sp1_gpu_server::server: Destroying key
proof file: 1272695 bytes, sha256 13af2014c8f305bd2cbb0c48c75122099b2c2361ee73867957683ff95062775d, a compressed proof for SP1 circuit version v6.1.0
check: the public values are the claim and the digest of the native logits
SP1's client: the proof verifies, with exit code 0
public values: 126 bytes: 01000000d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d40a000000696e74677074322d7631040000000d000000230000000d0000000d000000050000001d0000001d0000001d0000001d0000001d000000bc3385612cee950d06b707667671472e73ddbf13d70ca732446b044f71370519
committed: mode 1 commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 semantics intgpt2-v1 prompt 4 tokens reply 5 tokens
committed: digest of the logits bc3385612cee950d06b707667671472e73ddbf13d70ca732446b044f71370519
memory: peak resident memory of this process 37773312 bytes; no other process is in this figure
memory: child process sp1-gpu-server: peak resident memory 12547014656 bytes, not included above
RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=0.928 setup_s=10.474 prove_s=1.701 sp1_verify_s=0.073 peak_rss_bytes=37773312 gpu_server_peak_rss_bytes=12547014656 proof_bytes=1272695 public_values_bytes=126 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
(155 lines at level debug left out here; they are in out/m5/gpu-smallest-20261124T210255Z.prove.txt)
verifying the proof smallest
expected program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5, guest file of 202456 bytes with sha256 c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c, SP1 6.10.0
expected claim: mode checked commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 semantics intgpt2-v1 prompt 4 tokens reply 5 tokens
proof file: 1272695 bytes, sha256 13af2014c8f305bd2cbb0c48c75122099b2c2361ee73867957683ff95062775d
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 126 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 94 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values bc3385612cee950d06b707667671472e73ddbf13d70ca732446b044f71370519 (a test aid)
VERIFIED
RUN proof=16x16 label=m1-R1 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=40.96 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
start 2026-11-24T21:03:11Z: proof 16x16, prover cuda, compressed
AFFINITY proof=16x16 prove=0-127 gpu_server=0-127
SERVER-ENV proof=16x16 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
AFFINITY proof=16x16 gpu_server_children: sp1-native-runn=0-127
end   2026-11-24T21:11:54Z: proof 16x16, exit code 0, 523 s by the clock of this script
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
the guest program is the recorded one (crates/verifier/program.txt)
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
native check of the hints, as the guest makes it:
hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
seed 62b5ce3e4270aa46e3249019e7c2c05eabf9506a15dc4658ae151a5a0ab294d7
checked logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
CHECKED hints=3829264 challenges=147025 weight_pass=123532032 linear_rows=5534992 attention=1331712
proving: prover cuda, kind compressed, prompt 16 reply 16
2026-11-24T21:03:13.196954Z  INFO initializing cuda prover
Running sp1-gpu-server 6.10.0 with device 0
2026-11-24T21:03:13.478790Z  INFO sp1_gpu_server::server: Server listening @ /tmp/sp1-cuda-0.sock
2026-11-24T21:03:13.505872Z  INFO sp1_gpu_server::server: Connection accepted
2026-11-24T21:03:23.925219Z  INFO sp1_gpu_server::server: Running setup
2026-11-24T21:03:23.961006Z  INFO starting proof generation mode=Compressed
2026-11-24T21:03:24.409393Z  INFO sp1_gpu_server::server: Proving with mode: Compressed
2026-11-24T21:11:54.144836Z  INFO sp1_gpu_server::server: Destroying key
proof file: 1272787 bytes, sha256 123fcbf8778b05fbad7a7417667f786b8e9a1f9549f128de65a3e53dff2b8184, a compressed proof for SP1 circuit version v6.1.0
check: the public values are the claim and the digest of the native logits
SP1's client: the proof verifies, with exit code 0
public values: 218 bytes: 010000009143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a0a000000696e74677074322d763110000000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f0100000101000010000000340600000b0000001a090000a81700000d000000c6000000c600000001000000280000004d040000f61e00000b0000003a0100004d040000f61e00002902000015738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
memory: peak resident memory of this process 453144576 bytes; no other process is in this figure
memory: child process sp1-gpu-server: peak resident memory 24816803840 bytes, not included above
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=not-counted gas=not-counted client_s=0.669 setup_s=10.455 prove_s=510.109 sp1_verify_s=0.074 peak_rss_bytes=453144576 gpu_server_peak_rss_bytes=24816803840 proof_bytes=1272787 public_values_bytes=218 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
(42616 lines at level debug left out here; they are in out/m5/gpu-16x16-20261124T210255Z.prove.txt)
verifying the proof 16x16
expected program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5, guest file of 202456 bytes with sha256 c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c, SP1 6.10.0
expected claim: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
proof file: 1272787 bytes, sha256 123fcbf8778b05fbad7a7417667f786b8e9a1f9549f128de65a3e53dff2b8184
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 218 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 186 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466 (a test aid)
VERIFIED

RUN proof=smallest label=m1-R1 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=40.96 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
SAMPLES proof=smallest prover=cuda samples=3 gpu_mem_mib=4949 gpu_util_percent=0 gpu_server_rss_kib=11701144 prove_rss_kib=39264
CPU proof=smallest samples=2 mean_cpu_busy_percent=1.8 mean_gpu_server_cpu_percent=61.3 mean_prove_cpu_percent=5.7
CONTAINER proof=smallest samples=2 mean_cpus=1.14 periods=102 throttled_periods=0 throttled_s=0.000
RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=0.928 setup_s=10.474 prove_s=1.701 sp1_verify_s=0.073 peak_rss_bytes=37773312 gpu_server_peak_rss_bytes=12547014656 proof_bytes=1272695 public_values_bytes=126 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
RUN proof=16x16 label=m1-R1 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=40.96 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
SAMPLES proof=16x16 prover=cuda samples=103 gpu_mem_mib=27441 gpu_util_percent=100 gpu_server_rss_kib=24172104 prove_rss_kib=304848
CPU proof=16x16 samples=102 mean_cpu_busy_percent=11.2 mean_gpu_server_cpu_percent=1304.7 mean_prove_cpu_percent=0.4
CONTAINER proof=16x16 samples=102 mean_cpus=13.09 periods=5181 throttled_periods=14 throttled_s=0.469
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=not-counted gas=not-counted client_s=0.669 setup_s=10.455 prove_s=510.109 sp1_verify_s=0.074 peak_rss_bytes=453144576 gpu_server_peak_rss_bytes=24816803840 proof_bytes=1272787 public_values_bytes=218 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
GPU RUN DONE: 2 proof(s) made and verified, 539 s
$ perl -pe 's/\e\[[0-9;]*m//g' out/m9/gpu-m1/gpu-run-m1-R2.log
request 16x16, prover cuda, time cap 1 hours, a sample every 5 s
configuration m1-R2: CPUs 20 (0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19), 128 CPUs this script may run on, the container's quota 40.96 CPUs
NVIDIA L40S, 49140 MiB, 595.91.07
Linux 6.8.0-142-generic x86_64
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
RUN proof=16x16 label=m1-R2 cpus=20 cpu_list=0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19 cpus_allowed=128 cpu_quota=40.96 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
start 2026-11-24T21:11:55Z: proof 16x16, prover cuda, compressed
AFFINITY proof=16x16 prove=0-19 gpu_server=0-19
SERVER-ENV proof=16x16 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
AFFINITY proof=16x16 gpu_server_children: sp1-native-runn=0-19
end   2026-11-24T21:21:14Z: proof 16x16, exit code 0, 559 s by the clock of this script
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
the guest program is the recorded one (crates/verifier/program.txt)
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
native check of the hints, as the guest makes it:
hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
seed 62b5ce3e4270aa46e3249019e7c2c05eabf9506a15dc4658ae151a5a0ab294d7
checked logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
CHECKED hints=3829264 challenges=147025 weight_pass=123532032 linear_rows=5534992 attention=1331712
proving: prover cuda, kind compressed, prompt 16 reply 16
2026-11-24T21:11:58.016692Z  INFO initializing cuda prover
Running sp1-gpu-server 6.10.0 with device 0
2026-11-24T21:11:58.300763Z  INFO sp1_gpu_server::server: Server listening @ /tmp/sp1-cuda-0.sock
2026-11-24T21:11:58.328049Z  INFO sp1_gpu_server::server: Connection accepted
2026-11-24T21:12:09.078472Z  INFO sp1_gpu_server::server: Running setup
2026-11-24T21:12:09.112960Z  INFO starting proof generation mode=Compressed
2026-11-24T21:12:09.605489Z  INFO sp1_gpu_server::server: Proving with mode: Compressed
2026-11-24T21:21:13.883297Z  INFO sp1_gpu_server::server: Destroying key
proof file: 1272787 bytes, sha256 00cb12f83fed3e3e7fd07a3691936ba628f0f58195577d88f09f94896560fa51, a compressed proof for SP1 circuit version v6.1.0
check: the public values are the claim and the digest of the native logits
SP1's client: the proof verifies, with exit code 0
public values: 218 bytes: 010000009143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a0a000000696e74677074322d763110000000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f0100000101000010000000340600000b0000001a090000a81700000d000000c6000000c600000001000000280000004d040000f61e00000b0000003a0100004d040000f61e00002902000015738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
memory: peak resident memory of this process 451870720 bytes; no other process is in this figure
memory: child process sp1-gpu-server: peak resident memory 24777297920 bytes, not included above
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=not-counted gas=not-counted client_s=0.677 setup_s=10.785 prove_s=544.724 sp1_verify_s=0.046 peak_rss_bytes=451870720 gpu_server_peak_rss_bytes=24777297920 proof_bytes=1272787 public_values_bytes=218 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
(42630 lines at level debug left out here; they are in out/m5/gpu-16x16-20261124T211154Z.prove.txt)
verifying the proof 16x16
expected program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5, guest file of 202456 bytes with sha256 c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c, SP1 6.10.0
expected claim: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
proof file: 1272787 bytes, sha256 00cb12f83fed3e3e7fd07a3691936ba628f0f58195577d88f09f94896560fa51
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 218 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 186 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466 (a test aid)
VERIFIED

RUN proof=16x16 label=m1-R2 cpus=20 cpu_list=0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19 cpus_allowed=128 cpu_quota=40.96 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
SAMPLES proof=16x16 prover=cuda samples=110 gpu_mem_mib=27441 gpu_util_percent=100 gpu_server_rss_kib=23417676 prove_rss_kib=303940
CPU proof=16x16 samples=109 mean_cpu_busy_percent=8.3 mean_gpu_server_cpu_percent=914.2 mean_prove_cpu_percent=0.5
CONTAINER proof=16x16 samples=109 mean_cpus=9.18 periods=5537 throttled_periods=0 throttled_s=0.000
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=not-counted gas=not-counted client_s=0.677 setup_s=10.785 prove_s=544.724 sp1_verify_s=0.046 peak_rss_bytes=451870720 gpu_server_peak_rss_bytes=24777297920 proof_bytes=1272787 public_values_bytes=218 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
GPU RUN DONE: 1 proof(s) made and verified, 560 s
$ perl -pe 's/\e\[[0-9;]*m//g' out/m9/gpu-m1/gpu-run-m1-R3.log
request 16x16, prover cuda, time cap 1 hours, a sample every 5 s
configuration m1-R3: CPUs 10 (0,1,2,3,4,5,6,7,8,9), 128 CPUs this script may run on, the container's quota 40.96 CPUs
NVIDIA L40S, 49140 MiB, 595.91.07
Linux 6.8.0-142-generic x86_64
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
RUN proof=16x16 label=m1-R3 cpus=10 cpu_list=0,1,2,3,4,5,6,7,8,9 cpus_allowed=128 cpu_quota=40.96 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
start 2026-11-24T21:21:15Z: proof 16x16, prover cuda, compressed
AFFINITY proof=16x16 prove=0-9 gpu_server=0-9
SERVER-ENV proof=16x16 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
AFFINITY proof=16x16 gpu_server_children: sp1-native-runn=0-9
end   2026-11-24T21:32:51Z: proof 16x16, exit code 0, 696 s by the clock of this script
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
the guest program is the recorded one (crates/verifier/program.txt)
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
native check of the hints, as the guest makes it:
hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
seed 62b5ce3e4270aa46e3249019e7c2c05eabf9506a15dc4658ae151a5a0ab294d7
checked logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
CHECKED hints=3829264 challenges=147025 weight_pass=123532032 linear_rows=5534992 attention=1331712
proving: prover cuda, kind compressed, prompt 16 reply 16
2026-11-24T21:21:17.936655Z  INFO initializing cuda prover
Running sp1-gpu-server 6.10.0 with device 0
2026-11-24T21:21:18.204389Z  INFO sp1_gpu_server::server: Server listening @ /tmp/sp1-cuda-0.sock
2026-11-24T21:21:18.240869Z  INFO sp1_gpu_server::server: Connection accepted
2026-11-24T21:21:29.324296Z  INFO sp1_gpu_server::server: Running setup
2026-11-24T21:21:29.362594Z  INFO starting proof generation mode=Compressed
2026-11-24T21:21:30.119848Z  INFO sp1_gpu_server::server: Proving with mode: Compressed
2026-11-24T21:32:49.552617Z  INFO sp1_gpu_server::server: Destroying key
proof file: 1272787 bytes, sha256 219622939369f2d7f5e2596e1641917b8f6523ce54d6f33ba3025f81f35d808f, a compressed proof for SP1 circuit version v6.1.0
check: the public values are the claim and the digest of the native logits
SP1's client: the proof verifies, with exit code 0
public values: 218 bytes: 010000009143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a0a000000696e74677074322d763110000000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f0100000101000010000000340600000b0000001a090000a81700000d000000c6000000c600000001000000280000004d040000f61e00000b0000003a0100004d040000f61e00002902000015738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
memory: peak resident memory of this process 452734976 bytes; no other process is in this figure
memory: child process sp1-gpu-server: peak resident memory 24856129536 bytes, not included above
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=not-counted gas=not-counted client_s=0.688 setup_s=11.122 prove_s=680.151 sp1_verify_s=0.038 peak_rss_bytes=452734976 gpu_server_peak_rss_bytes=24856129536 proof_bytes=1272787 public_values_bytes=218 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
(42619 lines at level debug left out here; they are in out/m5/gpu-16x16-20261124T212114Z.prove.txt)
verifying the proof 16x16
expected program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5, guest file of 202456 bytes with sha256 c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c, SP1 6.10.0
expected claim: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
proof file: 1272787 bytes, sha256 219622939369f2d7f5e2596e1641917b8f6523ce54d6f33ba3025f81f35d808f
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 218 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 186 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466 (a test aid)
VERIFIED

RUN proof=16x16 label=m1-R3 cpus=10 cpu_list=0,1,2,3,4,5,6,7,8,9 cpus_allowed=128 cpu_quota=40.96 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
SAMPLES proof=16x16 prover=cuda samples=137 gpu_mem_mib=27409 gpu_util_percent=100 gpu_server_rss_kib=24196716 prove_rss_kib=303920
CPU proof=16x16 samples=136 mean_cpu_busy_percent=6.3 mean_gpu_server_cpu_percent=640.5 mean_prove_cpu_percent=0.4
CONTAINER proof=16x16 samples=136 mean_cpus=6.44 periods=6908 throttled_periods=0 throttled_s=0.000
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=not-counted gas=not-counted client_s=0.688 setup_s=11.122 prove_s=680.151 sp1_verify_s=0.038 peak_rss_bytes=452734976 gpu_server_peak_rss_bytes=24856129536 proof_bytes=1272787 public_values_bytes=218 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
GPU RUN DONE: 1 proof(s) made and verified, 697 s
$ perl -pe 's/\e\[[0-9;]*m//g' out/m9/gpu-m1/gpu-run-m1-R4.log
request 16x16, prover cuda, time cap 1 hours, a sample every 5 s
configuration m1-R4: CPUs all (all), 128 CPUs this script may run on, the container's quota 40.96 CPUs
NVIDIA L40S, 49140 MiB, 595.91.07
Linux 6.8.0-142-generic x86_64
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
RUN proof=16x16 label=m1-R4 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=40.96 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true
start 2026-11-24T21:32:51Z: proof 16x16, prover cuda, compressed
AFFINITY proof=16x16 prove=0-127 gpu_server=0-127
SERVER-ENV proof=16x16 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
AFFINITY proof=16x16 gpu_server_children: sp1-native-runn=0-127
end   2026-11-24T21:41:24Z: proof 16x16, exit code 0, 513 s by the clock of this script
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
the guest program is the recorded one (crates/verifier/program.txt)
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
native check of the hints, as the guest makes it:
hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
seed 62b5ce3e4270aa46e3249019e7c2c05eabf9506a15dc4658ae151a5a0ab294d7
checked logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
CHECKED hints=3829264 challenges=147025 weight_pass=123532032 linear_rows=5534992 attention=1331712
proving: prover cuda, kind compressed, prompt 16 reply 16
2026-11-24T21:32:53.374412Z  INFO initializing cuda prover
Running sp1-gpu-server 6.10.0 with device 0
2026-11-24T21:32:53.651565Z  INFO sp1_gpu_server::server: Server listening @ /tmp/sp1-cuda-0.sock
2026-11-24T21:32:53.687477Z  INFO sp1_gpu_server::server: Connection accepted
2026-11-24T21:33:04.731573Z  INFO sp1_gpu_server::server: Running setup
2026-11-24T21:33:04.765591Z  INFO starting proof generation mode=Compressed
2026-11-24T21:33:05.239693Z  INFO sp1_gpu_server::server: Proving with mode: Compressed
2026-11-24T21:33:09.723301Z  INFO ProveShard{proof_id=proof_01m87qm1tqe5hs7ve39b76k7pz task_id=local_worker_01m87qm4k7ff9t89cp1vsjhx70}: sp1_prover::worker::prover::core: Initializing fixed PK cache
2026-11-24T21:41:23.047553Z  INFO sp1_gpu_server::server: Destroying key
proof file: 1272787 bytes, sha256 8e7f92c4abb2b672d1fc31c96dbd74484006a324203991a9431cc18e50cd55f9, a compressed proof for SP1 circuit version v6.1.0
check: the public values are the claim and the digest of the native logits
SP1's client: the proof verifies, with exit code 0
public values: 218 bytes: 010000009143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a0a000000696e74677074322d763110000000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f0100000101000010000000340600000b0000001a090000a81700000d000000c6000000c600000001000000280000004d040000f61e00000b0000003a0100004d040000f61e00002902000015738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
memory: peak resident memory of this process 452132864 bytes; no other process is in this figure
memory: child process sp1-gpu-server: peak resident memory 25440055296 bytes, not included above
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=not-counted gas=not-counted client_s=0.677 setup_s=11.078 prove_s=498.207 sp1_verify_s=0.074 peak_rss_bytes=452132864 gpu_server_peak_rss_bytes=25440055296 proof_bytes=1272787 public_values_bytes=218 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
(42630 lines at level debug left out here; they are in out/m5/gpu-16x16-20261124T213251Z.prove.txt)
verifying the proof 16x16
expected program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5, guest file of 202456 bytes with sha256 c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c, SP1 6.10.0
expected claim: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
proof file: 1272787 bytes, sha256 8e7f92c4abb2b672d1fc31c96dbd74484006a324203991a9431cc18e50cd55f9
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 218 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 186 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466 (a test aid)
VERIFIED

RUN proof=16x16 label=m1-R4 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=40.96 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true
SAMPLES proof=16x16 prover=cuda samples=101 gpu_mem_mib=27379 gpu_util_percent=100 gpu_server_rss_kib=23159656 prove_rss_kib=304620
CPU proof=16x16 samples=100 mean_cpu_busy_percent=11.1 mean_gpu_server_cpu_percent=1275.5 mean_prove_cpu_percent=0.4
CONTAINER proof=16x16 samples=100 mean_cpus=12.80 periods=5081 throttled_periods=11 throttled_s=0.451
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=not-counted gas=not-counted client_s=0.677 setup_s=11.078 prove_s=498.207 sp1_verify_s=0.074 peak_rss_bytes=452132864 gpu_server_peak_rss_bytes=25440055296 proof_bytes=1272787 public_values_bytes=218 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
GPU RUN DONE: 1 proof(s) made and verified, 514 s
$ perl -pe 's/\e\[[0-9;]*m//g' out/m9/gpu-m1/gpu-run-m1-R5.log
request 16x16, prover cuda, time cap 1 hours, a sample every 5 s
configuration m1-R5: CPUs all (all), 128 CPUs this script may run on, the container's quota 40.96 CPUs
NVIDIA L40S, 49140 MiB, 595.91.07
Linux 6.8.0-142-generic x86_64
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
RUN proof=16x16 label=m1-R5 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=40.96 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
start 2026-11-24T21:41:25Z: proof 16x16, prover cuda, compressed
AFFINITY proof=16x16 prove=0-127 gpu_server=0-127
SERVER-ENV proof=16x16 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
AFFINITY proof=16x16 gpu_server_children: sp1-native-runn=0-127
end   2026-11-24T21:48:47Z: proof 16x16, exit code 0, 442 s by the clock of this script
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
the guest program is the recorded one (crates/verifier/program.txt)
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
native check of the hints, as the guest makes it:
hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
seed 62b5ce3e4270aa46e3249019e7c2c05eabf9506a15dc4658ae151a5a0ab294d7
checked logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
CHECKED hints=3829264 challenges=147025 weight_pass=123532032 linear_rows=5534992 attention=1331712
proving: prover cuda, kind compressed, prompt 16 reply 16
2026-11-24T21:41:27.175314Z  INFO initializing cuda prover
Running sp1-gpu-server 6.10.0 with device 0
2026-11-24T21:41:27.457310Z  INFO sp1_gpu_server::server: Server listening @ /tmp/sp1-cuda-0.sock
2026-11-24T21:41:27.490540Z  INFO sp1_gpu_server::server: Connection accepted
2026-11-24T21:41:38.038427Z  INFO sp1_gpu_server::server: Running setup
2026-11-24T21:41:38.070936Z  INFO starting proof generation mode=Compressed
2026-11-24T21:41:38.756945Z  INFO sp1_gpu_server::server: Proving with mode: Compressed
2026-11-24T21:41:43.406257Z  INFO ProveShard{proof_id=proof_01m87r3qa5fx982am17bdzbk5y task_id=local_worker_01m87r3skqe319nkvxnkd01x4a}: sp1_prover::worker::prover::core: Initializing fixed PK cache
2026-11-24T21:48:45.030178Z  INFO sp1_gpu_server::server: Destroying key
proof file: 1272787 bytes, sha256 ef04868fc628d398d1d2a60390f4c25210901193009ceb6fadd03098d3b276fc, a compressed proof for SP1 circuit version v6.1.0
check: the public values are the claim and the digest of the native logits
SP1's client: the proof verifies, with exit code 0
public values: 218 bytes: 010000009143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a0a000000696e74677074322d763110000000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f0100000101000010000000340600000b0000001a090000a81700000d000000c6000000c600000001000000280000004d040000f61e00000b0000003a0100004d040000f61e00002902000015738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
memory: peak resident memory of this process 452104192 bytes; no other process is in this figure
memory: child process sp1-gpu-server: peak resident memory 28021403648 bytes, not included above
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=not-counted gas=not-counted client_s=0.676 setup_s=10.580 prove_s=426.886 sp1_verify_s=0.073 peak_rss_bytes=452104192 gpu_server_peak_rss_bytes=28021403648 proof_bytes=1272787 public_values_bytes=218 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
(42614 lines at level debug left out here; they are in out/m5/gpu-16x16-20261124T214125Z.prove.txt)
verifying the proof 16x16
expected program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5, guest file of 202456 bytes with sha256 c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c, SP1 6.10.0
expected claim: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
proof file: 1272787 bytes, sha256 ef04868fc628d398d1d2a60390f4c25210901193009ceb6fadd03098d3b276fc
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 218 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 186 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466 (a test aid)
VERIFIED

RUN proof=16x16 label=m1-R5 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=40.96 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
SAMPLES proof=16x16 prover=cuda samples=87 gpu_mem_mib=27315 gpu_util_percent=100 gpu_server_rss_kib=26860372 prove_rss_kib=304316
CPU proof=16x16 samples=86 mean_cpu_busy_percent=14.1 mean_gpu_server_cpu_percent=1509.8 mean_prove_cpu_percent=0.5
CONTAINER proof=16x16 samples=86 mean_cpus=15.14 periods=4367 throttled_periods=31 throttled_s=4.133
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=not-counted gas=not-counted client_s=0.676 setup_s=10.580 prove_s=426.886 sp1_verify_s=0.073 peak_rss_bytes=452104192 gpu_server_peak_rss_bytes=28021403648 proof_bytes=1272787 public_values_bytes=218 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
GPU RUN DONE: 1 proof(s) made and verified, 442 s
$ perl -pe 's/\e\[[0-9;]*m//g' out/m9/gpu-m1/gpu-run-m1-full.log
request 512x512, prover cuda, time cap 2 hours, a sample every 5 s
configuration m1-full: CPUs all (all), 128 CPUs this script may run on, the container's quota 40.96 CPUs
NVIDIA L40S, 49140 MiB, 595.91.07
Linux 6.8.0-142-generic x86_64
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
RUN proof=512x512 label=m1-full cpus=all cpu_list=all cpus_allowed=128 cpu_quota=40.96 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
start 2026-11-24T21:48:47Z: proof 512x512, prover cuda, compressed
AFFINITY proof=512x512 prove=0-127 gpu_server=0-127
SERVER-ENV proof=512x512 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
AFFINITY proof=512x512 gpu_server_children: sp1-native-runn=0-127
end   2026-11-24T22:31:06Z: proof 512x512, exit code 0, 2539 s by the clock of this script
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
the guest program is the recorded one (crates/verifier/program.txt)
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
native check of the hints, as the guest makes it:
hints digest 4c75c540c09d646108343f37f847423592c94e5a4087c1598ec5f27136dfa157
seed 7b2cf30868490e086e4a8cc8f60db58b29ca1a1a0f47eaa52c505b4f930f417a
checked logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
CHECKED hints=195674624 challenges=289873 weight_pass=123532032 linear_rows=177119744 attention=188891136
proving: prover cuda, kind compressed, prompt 512 reply 512
2026-11-24T21:49:24.777978Z  INFO initializing cuda prover
Running sp1-gpu-server 6.10.0 with device 0
2026-11-24T21:49:25.083478Z  INFO sp1_gpu_server::server: Server listening @ /tmp/sp1-cuda-0.sock
2026-11-24T21:49:25.102380Z  INFO sp1_gpu_server::server: Connection accepted
2026-11-24T21:49:36.783931Z  INFO sp1_gpu_server::server: Running setup
2026-11-24T21:49:36.814258Z  INFO starting proof generation mode=Compressed
2026-11-24T21:49:39.674796Z  INFO sp1_gpu_server::server: Proving with mode: Compressed
2026-11-24T21:49:50.483439Z  INFO ProveShard{proof_id=proof_01m87rjcytfpsb8dj64s49851f task_id=local_worker_01m87rjntffp8s7e8q0rbc919f}: sp1_prover::worker::prover::core: Initializing fixed PK cache
2026-11-24T22:31:01.587254Z  INFO sp1_gpu_server::server: Destroying key
proof file: 1276755 bytes, sha256 bbc4fb706bdd59bcca8702a4d243aa4f111bc6786826526e4087581e1fac9b35, a compressed proof for SP1 circuit version v6.1.0
check: the public values are the claim and the digest of the native logits
SP1's client: the proof verifies, with exit code 0
public values: 4186 bytes: 010000009143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a0a000000696e74677074322d763100020000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f01000001010000140d00006c1900001e010000b7220000f8030000541200001f0100005f020000fd0300000d0000005f05000026020000881f000067140000a1020000310200009701000024030000e00200007b01000006010000289b00000b000000db0100006a02000006010000622e00005d0d0000ff010000890d0000a1020000540b000040040000251b000022010000d20900001303000006010000f54200000b0000002a770000de02000069600000220100005b0400005d860000900200007a050000571400000d0000001430000001010000ec5f0000910300001e010000f00b00001f0100000101000034060000fb0600000b000000ef02000006010000853500000b000000220100009f1000005e0200003d3b000049010000960d00007f0900000d000000ac0c0000fd3100001f01000001010000b2190000040100001e0100007c0600000b000000ef02000001010000326300001e0100004c2000000b00000022010000d0010000a80c0000591a00008c1b00003f010000670d0000241800001c010000b107000006010000bc050000101e00001c0100008e1300004901000006010000360500001e01000006010000660200000d000000226a0000fc010000f78500000601000025120000aa030000cb0400001302000046010000de0200001e010000970200003b1b000026020000785300000d000000a27300003f01000006010000cb1d0000c70600001e01000006010000aa1e0000e10100000f030000a70100001c01000020000000824200009a090000351e0000a00100001b0f000097020000bd180000a60100001202000057020000df7600001c010000aa0400000d0000007106000006010000bd180000de2900003f010000010100007a05000057020000df7600007b01000006010000e0020000911e00000b00000063040000ba0400001e0100000601000043a600002e07000006010000911e0000d3010000130b0000050200007d0600000b0000000b020000060100008242000075450000cc080000db01000006010000d4450000fc040000de11000001000000712d000059010000b10d00001c010000a116000006010000134f0000a5060000ad07000084a700000d0000006e010000280000007c0300000b0200002902000013020000d1010000dd1900000b000000000e0000a1020000ee0200009701000050080000760600000d0000006e0100002800000026020000060100003b2000001f01000068020000fd0300006a02000006010000000c0000ad6d00000b00000022010000c2020000460100003a010000cc010000b3020000b10d000001000000cb100000fb0a000007000000186a0000270a0000c6000000dc000000dc000000dc0000006b9100002f350000060100004c0600001e01000001010000470500001e0100004a0c00000b00000089010000e81900006302000006010000470500003e010000a51900000e0200003b3e0000c6000000dc000000dc000000dc0000006302000097010000e70e000019000000c6000000dc000000dc000000dc000000dc000000dc000000dc000000dc000000a105000091020000c6000000dc000000dc000000dc000000a80900001c03000091020000c6000000dc000000dc000000dc00000049010000c40700001f010000e70e000019000000c6000000dc000000dc000000dc000000dc000000dc000000dc000000dc000000a8090000ed3d0000c4070000c6000000dc000000dc000000dc000000a1050000e85600001c010000310900004901000006010000e2570000b01400001900000001010000612b00000b000000a0050000152b0000942d00000b000000010100007a050000270e0000f36b00000b000000de020000718d00000b0000002a1d00001f0100000101000006170000474d00000b00000001010000826d00005f01000080360000173500000b00000001010000cd020000f51700004c1800000b000000b6160000275f00000b00000092180000398900000b00000001010000870f00001e01000006010000484b00000b000000220100002a4f0000c11c00008901000013120000410100000b0000003a010000cc0200000d0e00001c010000f1040000eb0600000601000000170000ca0200009d2300009702000094120000ca0800003f010000e7a200000d0000002a120000950200001f010000a2020000431200009e020000750400000601000005050000220100000a090000730c00006e030000900700001f01000006010000241800000d000000ea03000006010000e30d000047080000ba250000000500001e0600003e0e0000a304000013030000ff01000082030000090800001f0100000101000095050000a4050000551400007bad00000d0000007f01000023160000f30300001f010000bc19000094440000a60100000601000061060000220100007c060000a6010000060100002c2400000d0000006a21000006010000080a00001e010000964c00000b000000e4010000ba04000009030000de0200000d0b0000af24000090020000771d00000b000000220100006301000001010000a00100000c0000009f2b0000e40100005a0a0000620700005b0400008e0d00002c03000006010000289b0000a80c0000ef150000a60100004c2000000d000000cf4100003a520000894b0000718d000092360000060100002915000063040000bc1700002201000076010000ef100000fe010000060100001a090000504e000046010000000200009913000006010000289b00000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000b00000022010000060100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c200000750100006af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 512 tokens reply 512 tokens
committed: digest of the logits 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f
memory: peak resident memory of this process 2022309888 bytes; no other process is in this figure
memory: child process sp1-gpu-server: peak resident memory 32649236480 bytes, not included above
RESULT prove prover=cuda kind=compressed mode=checked prompt=512 reply=512 weights_bytes=128057104 hints_bytes=782698496 cycles=not-counted gas=not-counted client_s=0.682 setup_s=11.712 prove_s=2484.701 sp1_verify_s=0.071 peak_rss_bytes=2022309888 gpu_server_peak_rss_bytes=32649236480 proof_bytes=1276755 public_values_bytes=4186 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
(251020 lines at level debug left out here; they are in out/m5/gpu-512x512-20261124T214847Z.prove.txt)
verifying the proof 512x512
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

RUN proof=512x512 label=m1-full cpus=all cpu_list=all cpus_allowed=128 cpu_quota=40.96 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
SAMPLES proof=512x512 prover=cuda samples=500 gpu_mem_mib=27315 gpu_util_percent=100 gpu_server_rss_kib=31557060 prove_rss_kib=1977100
CPU proof=512x512 samples=499 mean_cpu_busy_percent=11.8 mean_gpu_server_cpu_percent=1302.7 mean_prove_cpu_percent=1.5
CONTAINER proof=512x512 samples=499 mean_cpus=13.08 periods=25336 throttled_periods=38 throttled_s=4.959
RESULT prove prover=cuda kind=compressed mode=checked prompt=512 reply=512 weights_bytes=128057104 hints_bytes=782698496 cycles=not-counted gas=not-counted client_s=0.682 setup_s=11.712 prove_s=2484.701 sp1_verify_s=0.071 peak_rss_bytes=2022309888 gpu_server_peak_rss_bytes=32649236480 proof_bytes=1276755 public_values_bytes=4186 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
GPU RUN DONE: 1 proof(s) made and verified, 2540 s
$ cat out/m9/gpu-m2/m9-runs-m2.log
M9 runs on machine 2, 2026-11-24T21:30:31Z; time left 1 hours
machine: 192 CPUs online; the quota of the container: 2304000 100000
CPU(s):                                  192
Model name:                              INTEL(R) XEON(R) PLATINUM 8558
Thread(s) per core:                      2
Core(s) per socket:                      48
Socket(s):                               2
CPU(s) scaling MHz:                      21%
NUMA node(s):                            4
MemTotal:       2113417908 kB
MemAvailable:   2068580740 kB
memory.max of the container: 734532730880
/dev/shm: 131072000 KiB
every CPU of the container: 23; half: 11; a quarter, at least 8: 8
SP1's log: RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
== 2026-11-24T21:30:35Z run m2-R1: 16x16 
AFFINITY proof=16x16 gpu_server_children: sp1-native-runn=0-191
AFFINITY proof=16x16 prove=0-191 gpu_server=0-191
AFFINITY proof=smallest prove=0-191 gpu_server=0-191
CONTAINER proof=16x16 samples=189 mean_cpus=11.28 periods=9787 throttled_periods=1226 throttled_s=157.181
CONTAINER proof=smallest samples=4 mean_cpus=1.23 periods=206 throttled_periods=0 throttled_s=0.000
CPU proof=16x16 samples=189 mean_cpu_busy_percent=6.6 mean_gpu_server_cpu_percent=1123.6 mean_prove_cpu_percent=0.4
CPU proof=smallest samples=4 mean_cpu_busy_percent=1.1 mean_gpu_server_cpu_percent=95.5 mean_prove_cpu_percent=3.1
GPU RUN DONE: 2 proof(s) made and verified, 1011 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=not-counted gas=not-counted client_s=1.196 setup_s=18.353 prove_s=960.820 sp1_verify_s=0.133 peak_rss_bytes=454762496 gpu_server_peak_rss_bytes=24980197376 proof_bytes=1272787 public_values_bytes=218 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=1.306 setup_s=18.760 prove_s=3.000 sp1_verify_s=0.129 peak_rss_bytes=40894464 gpu_server_peak_rss_bytes=12434694144 proof_bytes=1272695 public_values_bytes=126 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
RUN proof=16x16 label=m2-R1 cpus=all cpu_list=all cpus_allowed=192 cpu_quota=23.04 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
RUN proof=smallest label=m2-R1 cpus=all cpu_list=all cpus_allowed=192 cpu_quota=23.04 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
SAMPLES proof=16x16 prover=cuda samples=190 gpu_mem_mib=27247 gpu_util_percent=100 gpu_server_rss_kib=24069688 prove_rss_kib=303564
SAMPLES proof=smallest prover=cuda samples=5 gpu_mem_mib=10613 gpu_util_percent=1 gpu_server_rss_kib=11734800 prove_rss_kib=38536
SERVER-ENV proof=16x16 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
SERVER-ENV proof=smallest RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
run m2-R1: done (2026-11-24T21:47:26Z)
== 2026-11-24T21:47:26Z the runs of 16 + 16 tokens, by proving time (RESULT lines)
  m2-R1: 960.820 s; options: none
M9 RUNS DONE: 1 run(s) of 16 + 16 tokens (2026-11-24T21:47:26Z, 1015 s)
$ perl -pe 's/\e\[[0-9;]*m//g' out/m9/gpu-m2/gpu-run-m2-R1.log
request 16x16, prover cuda, time cap 1 hours, a sample every 5 s
configuration m2-R1: CPUs all (all), 192 CPUs this script may run on, the container's quota 23.04 CPUs
NVIDIA L40S, 46068 MiB, 570.211.01
Linux 5.15.0-186-generic x86_64
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
RUN proof=smallest label=m2-R1 cpus=all cpu_list=all cpus_allowed=192 cpu_quota=23.04 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
start 2026-11-24T21:30:35Z: proof smallest, prover cuda, compressed
AFFINITY proof=smallest prove=0-191 gpu_server=0-191
SERVER-ENV proof=smallest RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
end   2026-11-24T21:31:01Z: proof smallest, exit code 0, 26 s by the clock of this script
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
the guest program is the recorded one (crates/verifier/program.txt)
hints values 2036 bytes 8144 sha256 218e0b28d20edb0dc917772e30256b0aa57ee435fd83e296257bbf2366b2e84a
native check of the hints, as the guest makes it:
hints digest 123b6710949faf5e63bff9557a21415585582b744e734032b6807422757afa50
seed d9e514582fc49b47adcd96c4d629bc3c5d46219e383c16ace76b8bf4f72db686
checked logits 5e88f50a40f32321b431f9b2acadda60003e32570aa6518580fa83505b149895
CHECKED hints=2036 challenges=260 weight_pass=2592 linear_rows=2708 attention=1224
proving: prover cuda, kind compressed, prompt 4 reply 5
2026-11-24T21:30:36.456972Z  INFO initializing cuda prover
Running sp1-gpu-server 6.10.0 with device 0
2026-11-24T21:30:36.953908Z  WARN sp1_gpu_server::server: Failed to remove orphaned socket: No such file or directory (os error 2)
2026-11-24T21:30:36.954050Z  INFO sp1_gpu_server::server: Server listening @ /tmp/sp1-cuda-0.sock
2026-11-24T21:30:37.050489Z  INFO sp1_gpu_server::server: Connection accepted
2026-11-24T21:30:55.736352Z  INFO sp1_gpu_server::server: Running setup
2026-11-24T21:30:55.811102Z  INFO starting proof generation mode=Compressed
2026-11-24T21:30:55.811536Z  INFO sp1_gpu_server::server: Proving with mode: Compressed
2026-11-24T21:30:58.942026Z  INFO sp1_gpu_server::server: Destroying key
proof file: 1272695 bytes, sha256 5393655c3639729115512f5ce3514f5722b552ff4e9585f50898d450172b0569, a compressed proof for SP1 circuit version v6.1.0
check: the public values are the claim and the digest of the native logits
SP1's client: the proof verifies, with exit code 0
public values: 126 bytes: 01000000d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d40a000000696e74677074322d7631040000000d000000230000000d0000000d000000050000001d0000001d0000001d0000001d0000001d000000bc3385612cee950d06b707667671472e73ddbf13d70ca732446b044f71370519
committed: mode 1 commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 semantics intgpt2-v1 prompt 4 tokens reply 5 tokens
committed: digest of the logits bc3385612cee950d06b707667671472e73ddbf13d70ca732446b044f71370519
memory: peak resident memory of this process 40894464 bytes; no other process is in this figure
memory: child process sp1-gpu-server: peak resident memory 12434694144 bytes, not included above
RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=1.306 setup_s=18.760 prove_s=3.000 sp1_verify_s=0.129 peak_rss_bytes=40894464 gpu_server_peak_rss_bytes=12434694144 proof_bytes=1272695 public_values_bytes=126 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
(155 lines at level debug left out here; they are in out/m5/gpu-smallest-20261124T213035Z.prove.txt)
verifying the proof smallest
expected program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5, guest file of 202456 bytes with sha256 c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c, SP1 6.10.0
expected claim: mode checked commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 semantics intgpt2-v1 prompt 4 tokens reply 5 tokens
proof file: 1272695 bytes, sha256 5393655c3639729115512f5ce3514f5722b552ff4e9585f50898d450172b0569
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 126 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 94 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values bc3385612cee950d06b707667671472e73ddbf13d70ca732446b044f71370519 (a test aid)
VERIFIED
RUN proof=16x16 label=m2-R1 cpus=all cpu_list=all cpus_allowed=192 cpu_quota=23.04 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
start 2026-11-24T21:31:01Z: proof 16x16, prover cuda, compressed
AFFINITY proof=16x16 prove=0-191 gpu_server=0-191
SERVER-ENV proof=16x16 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
AFFINITY proof=16x16 gpu_server_children: sp1-native-runn=0-191
end   2026-11-24T21:47:25Z: proof 16x16, exit code 0, 984 s by the clock of this script
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
the guest program is the recorded one (crates/verifier/program.txt)
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
native check of the hints, as the guest makes it:
hints digest 50d87b1dc7aec93263ae0a2c83339941b65a491072c93e0225886d1ca0cdaa29
seed 62b5ce3e4270aa46e3249019e7c2c05eabf9506a15dc4658ae151a5a0ab294d7
checked logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
CHECKED hints=3829264 challenges=147025 weight_pass=123532032 linear_rows=5534992 attention=1331712
proving: prover cuda, kind compressed, prompt 16 reply 16
2026-11-24T21:31:05.069952Z  INFO initializing cuda prover
Running sp1-gpu-server 6.10.0 with device 0
2026-11-24T21:31:05.558496Z  INFO sp1_gpu_server::server: Server listening @ /tmp/sp1-cuda-0.sock
2026-11-24T21:31:05.565512Z  INFO sp1_gpu_server::server: Connection accepted
2026-11-24T21:31:23.844609Z  INFO sp1_gpu_server::server: Running setup
2026-11-24T21:31:23.918944Z  INFO starting proof generation mode=Compressed
2026-11-24T21:31:24.908166Z  INFO sp1_gpu_server::server: Proving with mode: Compressed
2026-11-24T21:47:24.873066Z  INFO sp1_gpu_server::server: Destroying key
proof file: 1272787 bytes, sha256 efb47e7555f5f1624b88d271b6248baa6846559a7580b09e97a913308cd22b9a, a compressed proof for SP1 circuit version v6.1.0
check: the public values are the claim and the digest of the native logits
SP1's client: the proof verifies, with exit code 0
public values: 218 bytes: 010000009143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a0a000000696e74677074322d763110000000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f0100000101000010000000340600000b0000001a090000a81700000d000000c6000000c600000001000000280000004d040000f61e00000b0000003a0100004d040000f61e00002902000015738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: digest of the logits 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466
memory: peak resident memory of this process 454762496 bytes; no other process is in this figure
memory: child process sp1-gpu-server: peak resident memory 24980197376 bytes, not included above
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=not-counted gas=not-counted client_s=1.196 setup_s=18.353 prove_s=960.820 sp1_verify_s=0.133 peak_rss_bytes=454762496 gpu_server_peak_rss_bytes=24980197376 proof_bytes=1272787 public_values_bytes=218 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
(42621 lines at level debug left out here; they are in out/m5/gpu-16x16-20261124T213035Z.prove.txt)
verifying the proof 16x16
expected program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5, guest file of 202456 bytes with sha256 c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c, SP1 6.10.0
expected claim: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
proof file: 1272787 bytes, sha256 efb47e7555f5f1624b88d271b6248baa6846559a7580b09e97a913308cd22b9a
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 218 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 186 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466 (a test aid)
VERIFIED

RUN proof=smallest label=m2-R1 cpus=all cpu_list=all cpus_allowed=192 cpu_quota=23.04 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
SAMPLES proof=smallest prover=cuda samples=5 gpu_mem_mib=10613 gpu_util_percent=1 gpu_server_rss_kib=11734800 prove_rss_kib=38536
CPU proof=smallest samples=4 mean_cpu_busy_percent=1.1 mean_gpu_server_cpu_percent=95.5 mean_prove_cpu_percent=3.1
CONTAINER proof=smallest samples=4 mean_cpus=1.23 periods=206 throttled_periods=0 throttled_s=0.000
RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=1.306 setup_s=18.760 prove_s=3.000 sp1_verify_s=0.129 peak_rss_bytes=40894464 gpu_server_peak_rss_bytes=12434694144 proof_bytes=1272695 public_values_bytes=126 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
RUN proof=16x16 label=m2-R1 cpus=all cpu_list=all cpus_allowed=192 cpu_quota=23.04 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
SAMPLES proof=16x16 prover=cuda samples=190 gpu_mem_mib=27247 gpu_util_percent=100 gpu_server_rss_kib=24069688 prove_rss_kib=303564
CPU proof=16x16 samples=189 mean_cpu_busy_percent=6.6 mean_gpu_server_cpu_percent=1123.6 mean_prove_cpu_percent=0.4
CONTAINER proof=16x16 samples=189 mean_cpus=11.28 periods=9787 throttled_periods=1226 throttled_s=157.181
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=not-counted gas=not-counted client_s=1.196 setup_s=18.353 prove_s=960.820 sp1_verify_s=0.133 peak_rss_bytes=454762496 gpu_server_peak_rss_bytes=24980197376 proof_bytes=1272787 public_values_bytes=218 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
GPU RUN DONE: 2 proof(s) made and verified, 1011 s
```

### 4. The samples of the machines

Every table of samples, whole.

```
$ cat out/m9/gpu-m1/gpu-16x16-20261124T210255Z.samples.csv
seconds,gpu_mem_mib,gpu_util_percent,gpu_server_rss_kib,prove_rss_kib,cpu_busy_percent,gpu_server_cpu_percent,prove_cpu_percent,time_unix,container_cpus,periods,throttled_periods,throttled_s
0,0,0,0,82024,,,,1795554191.288715,,,,
5,489,0,6495200,304848,1.7,,36.8,1795554196.346744,1.03,50,0,0.000
10,2165,0,11019792,304848,1.8,117.9,0.0,1795554201.440119,1.21,51,0,0.000
15,10199,0,12420932,165340,2.0,119.1,5.1,1795554206.531187,1.39,51,0,0.000
20,25553,0,17627048,165340,9.8,1109.4,0.0,1795554211.627285,11.17,51,2,0.016
25,25553,92,17236320,165340,13.3,1573.6,0.0,1795554216.710559,15.81,51,0,0.000
30,25553,2,18404004,165340,9.7,1106.5,0.0,1795554221.787962,11.00,51,0,0.000
35,25553,99,16296448,165340,13.3,1499.4,0.0,1795554226.875122,15.14,51,1,0.003
40,25585,22,17439532,165340,12.4,1457.1,0.0,1795554231.963825,14.61,50,0,0.000
46,25617,81,17449128,165340,13.4,1580.7,0.0,1795554237.048105,15.85,51,0,0.000
51,25617,7,17594716,165340,13.7,1635.9,0.0,1795554242.114663,16.39,51,0,0.000
56,25617,88,17267768,165340,12.6,1485.4,0.0,1795554247.198243,14.65,51,0,0.000
61,25617,90,17412296,165340,13.5,1598.6,0.0,1795554252.279354,16.14,51,0,0.000
66,25617,91,17654884,165340,12.7,1435.7,0.0,1795554257.355175,14.55,50,0,0.000
71,25617,93,17799952,165340,13.5,1609.3,0.0,1795554262.440074,15.96,51,0,0.000
76,25617,86,18368328,165340,12.7,1495.5,0.0,1795554267.520472,15.02,51,0,0.000
81,25617,69,18559236,165340,13.4,1592.1,0.0,1795554272.597539,15.93,51,0,0.000
86,25617,78,17739752,165340,11.9,1399.2,0.0,1795554277.681880,14.20,51,0,0.000
91,25617,94,17466964,165340,13.3,1582.5,0.0,1795554282.771197,15.70,51,0,0.000
96,25617,84,17473832,165340,13.6,1436.1,0.0,1795554287.851799,14.51,50,0,0.000
101,25617,95,16892796,165340,12.3,1444.2,0.0,1795554292.922302,14.48,51,0,0.000
107,25617,90,17221112,165340,12.3,1450.0,0.0,1795554298.009884,14.57,51,0,0.000
112,25617,89,17700124,165340,12.3,1405.3,0.0,1795554303.096331,13.91,51,0,0.000
117,25617,94,17529484,165340,11.7,1370.0,0.0,1795554308.180169,13.88,51,0,0.000
122,25617,84,17832656,165340,12.9,1492.7,0.0,1795554313.272506,14.99,51,0,0.000
127,25617,48,17233336,165340,13.2,1519.9,0.0,1795554318.352329,15.22,50,0,0.000
132,25617,92,18146276,165340,12.3,1415.2,0.0,1795554323.419892,13.97,51,0,0.000
137,25617,97,17487304,165340,11.7,1347.5,0.0,1795554328.493372,13.77,51,0,0.000
142,25617,71,17225560,165340,12.7,1497.2,0.0,1795554333.569749,15.05,51,0,0.000
147,25617,84,17393724,165340,12.3,1425.4,0.0,1795554338.657412,14.29,50,0,0.000
152,25617,97,18219864,165340,11.5,1349.0,0.0,1795554343.745114,13.59,51,0,0.000
157,25617,75,16959016,165340,12.3,1453.0,0.0,1795554348.825660,14.47,51,0,0.000
162,25617,45,17012984,165340,10.7,1235.7,0.0,1795554353.911195,12.58,51,1,0.012
167,25617,0,22067340,165340,9.1,1037.9,0.0,1795554358.985111,10.32,51,0,0.000
173,27345,90,21062996,165340,12.7,1501.4,0.0,1795554364.069404,15.03,51,0,0.000
178,27345,99,17315368,165340,11.9,1403.1,0.0,1795554369.144852,14.20,50,1,0.075
183,27409,87,15468056,165340,9.1,1042.3,0.0,1795554374.235704,10.38,51,0,0.000
188,27441,0,19225296,165340,10.4,1197.0,0.0,1795554379.322538,12.04,51,0,0.000
193,27441,0,21886516,165340,12.2,1435.0,0.0,1795554384.407381,14.27,51,1,0.002
198,27441,89,18621284,165340,13.2,1565.4,0.0,1795554389.483640,15.59,51,1,0.019
203,27441,89,15734136,165340,10.2,1174.4,0.0,1795554394.567763,12.00,50,0,0.000
208,27441,79,18224040,165340,10.9,1269.4,0.0,1795554399.651835,12.69,51,0,0.000
213,27441,0,21306040,165340,9.2,1050.3,0.0,1795554404.721859,10.56,51,1,0.003
218,27441,0,22838652,165340,10.0,1147.0,0.0,1795554409.796957,11.28,51,0,0.000
223,27441,67,20069936,165340,12.8,1521.9,0.0,1795554414.876744,15.36,51,0,0.000
228,27441,97,17055532,165340,11.4,1322.4,0.0,1795554419.963272,13.35,50,0,0.000
234,27441,68,20588552,165340,11.3,1331.4,0.0,1795554425.039467,13.26,51,0,0.000
239,27441,16,21695520,165340,12.8,1464.0,0.0,1795554430.123078,14.40,51,0,0.000
244,27441,99,19926512,165340,11.9,1391.7,0.0,1795554435.203050,14.30,51,0,0.000
249,27441,31,19013156,165340,11.6,1360.7,0.0,1795554440.277306,13.31,51,0,0.000
254,27441,99,18522084,165340,12.6,1479.9,0.0,1795554445.354275,15.15,50,0,0.000
259,27441,50,23406072,165340,12.8,1488.6,0.0,1795554450.434208,14.95,51,0,0.000
264,27441,85,16853400,165340,12.7,1497.2,0.0,1795554455.510710,14.90,51,0,0.000
269,27441,0,19515600,165340,11.6,1360.0,0.0,1795554460.595437,13.69,51,0,0.000
274,27441,3,22042404,165340,10.7,1248.9,0.0,1795554465.664633,12.50,50,0,0.000
279,27441,84,19456444,165340,13.4,1595.1,0.0,1795554470.751402,15.98,51,0,0.000
284,27441,89,18655348,165340,11.7,1372.6,0.0,1795554475.836239,13.76,51,0,0.000
289,27441,0,20945652,165340,11.1,1283.9,0.0,1795554480.919555,12.87,51,1,0.122
294,27441,0,24172104,165340,12.5,1473.8,0.0,1795554485.988363,14.72,51,1,0.002
300,27441,86,19603628,165340,10.2,1183.4,0.0,1795554491.056599,11.95,50,0,0.000
305,27441,57,17764960,165340,11.4,1330.0,0.0,1795554496.131616,13.25,51,0,0.000
310,27441,0,21395508,165340,12.1,1425.2,0.0,1795554501.214073,13.97,51,0,0.000
315,27441,71,18740616,165340,13.4,1594.9,0.0,1795554506.297401,16.33,51,1,0.001
320,27441,42,18887900,165340,11.9,1405.9,0.0,1795554511.381043,13.93,51,0,0.000
325,27441,99,17982932,165340,13.0,1530.3,0.0,1795554516.466345,15.46,50,1,0.002
330,27441,0,20472420,165340,11.2,1310.6,0.0,1795554521.557783,13.01,51,1,0.177
335,27441,95,19365308,165340,12.6,1481.9,0.0,1795554526.639724,14.94,51,0,0.000
340,27441,62,17249056,165340,12.3,1451.2,0.0,1795554531.726843,14.56,51,0,0.000
345,27441,74,18825284,165340,10.5,1212.6,0.0,1795554536.797879,12.16,51,0,0.000
350,27441,27,20489592,165340,12.2,1441.2,0.0,1795554541.882786,14.43,51,0,0.000
355,27441,24,19360256,165340,13.0,1546.0,0.0,1795554546.952785,15.47,50,0,0.000
361,27441,0,20358228,165340,12.5,1480.5,0.0,1795554552.026083,14.56,51,0,0.000
366,27441,30,19081412,165340,12.5,1470.2,0.0,1795554557.099736,14.99,51,0,0.000
371,27441,40,18852072,165340,11.5,1287.6,0.0,1795554562.166065,12.78,50,0,0.000
376,27441,21,19607952,165340,12.8,1449.5,0.0,1795554567.243565,14.69,51,0,0.000
381,27441,86,16147784,165340,11.7,1369.9,0.0,1795554572.331469,13.70,51,0,0.000
386,27441,0,19630772,165340,8.7,984.3,0.0,1795554577.408986,9.92,51,0,0.000
391,27441,82,17365692,165340,11.3,1324.4,0.0,1795554582.497042,13.30,51,0,0.000
396,27441,35,17265812,165340,8.9,1005.3,0.0,1795554587.588869,10.13,51,0,0.000
401,27441,100,19372696,165340,10.9,1270.6,0.0,1795554592.666560,12.72,50,0,0.000
406,27441,84,19736764,165340,11.5,1362.5,0.0,1795554597.736781,13.62,51,0,0.000
411,27441,97,18203796,165340,11.9,1341.0,0.0,1795554602.815272,13.39,51,0,0.000
416,27441,99,19124384,165340,12.2,1433.7,0.0,1795554607.889546,14.27,51,0,0.000
421,27441,97,17808308,165340,10.6,1231.0,0.0,1795554612.970389,12.53,51,0,0.000
427,27441,95,19048088,165340,11.6,1363.5,0.0,1795554618.041605,13.66,50,0,0.000
432,27441,88,19559116,165340,12.3,1447.1,0.2,1795554623.115630,14.40,51,0,0.000
437,27441,45,16463020,165340,11.0,1275.2,0.0,1795554628.197010,12.82,51,0,0.000
442,27441,6,19828464,165340,11.0,1237.7,0.0,1795554633.280273,12.30,51,0,0.000
447,27441,89,18857820,165340,13.0,1454.9,0.0,1795554638.359851,14.41,50,0,0.000
452,27441,0,20884824,165340,11.3,1329.0,0.0,1795554643.440463,13.36,51,0,0.000
457,27441,23,19001360,165340,11.0,1294.3,0.0,1795554648.515121,13.23,51,0,0.000
462,27441,23,18160548,165340,10.8,1276.7,0.0,1795554653.594746,12.76,51,0,0.000
467,27441,0,21100424,165340,10.1,1168.4,0.0,1795554658.662776,11.54,50,1,0.035
472,27441,92,17742592,165340,10.7,1251.7,0.0,1795554663.734472,12.71,51,0,0.000
477,27441,64,19065384,165340,9.8,1140.2,0.0,1795554668.821404,11.09,51,0,0.000
482,27441,0,21584104,165340,9.9,1133.5,0.0,1795554673.894946,11.58,51,0,0.000
487,27441,77,19619216,165340,10.4,1218.3,0.0,1795554678.979904,12.22,51,0,0.000
493,27441,99,18651524,165340,10.5,1216.5,0.0,1795554684.060476,12.24,50,0,0.000
498,27441,98,18408520,165340,9.3,1064.7,0.0,1795554689.143749,10.60,51,0,0.000
503,27441,29,16261700,165340,10.4,1216.8,0.0,1795554694.214375,12.08,51,0,0.000
508,27441,93,14646204,165340,5.3,559.4,0.0,1795554699.295010,5.70,51,0,0.000
513,27441,100,14094740,165340,5.5,567.9,0.0,1795554704.375594,5.73,51,0,0.000
518,27441,75,13817684,165340,6.3,687.4,0.0,1795554709.466538,6.89,50,0,0.000
$ cat out/m9/gpu-m1/gpu-16x16-20261124T211154Z.samples.csv
seconds,gpu_mem_mib,gpu_util_percent,gpu_server_rss_kib,prove_rss_kib,cpu_busy_percent,gpu_server_cpu_percent,prove_cpu_percent,time_unix,container_cpus,periods,throttled_periods,throttled_s
0,0,100,0,85908,,,,1795554715.677159,,,,
5,489,2,6493236,303940,1.6,,45.5,1795554720.740917,1.02,50,0,0.000
10,527,0,10808404,303940,1.7,110.2,0.0,1795554725.842869,1.13,51,0,0.000
15,10199,0,12328252,164368,1.9,117.5,5.7,1795554730.929820,1.30,51,0,0.000
21,25583,86,16013876,164368,7.0,755.2,0.0,1795554736.017349,7.83,51,0,0.000
26,25585,0,18326400,164368,7.0,776.9,0.0,1795554741.095956,7.78,51,0,0.000
31,25585,75,18341452,164368,8.6,992.9,0.0,1795554746.177105,9.85,51,0,0.000
36,25617,99,16838536,164368,6.9,767.9,0.0,1795554751.258207,7.85,50,0,0.000
41,25617,76,16645304,164368,6.7,746.0,0.0,1795554756.339756,7.39,51,0,0.000
46,25617,0,19069384,164368,7.9,888.0,0.0,1795554761.419980,8.85,51,0,0.000
51,25617,91,16893944,164368,8.1,919.7,0.0,1795554766.498257,9.34,51,0,0.000
56,25617,25,16212872,164368,6.9,766.1,0.0,1795554771.582306,7.65,51,0,0.000
61,25617,0,18900392,164368,8.3,897.0,0.0,1795554776.663213,8.95,50,0,0.000
66,25617,89,17604456,164368,7.9,887.2,0.0,1795554781.745243,8.99,51,0,0.000
71,25617,64,15952892,164368,6.6,710.5,0.0,1795554786.823231,7.06,51,0,0.000
76,25617,0,18716448,164368,7.8,883.4,0.0,1795554791.901952,8.83,51,0,0.000
81,25617,92,16468824,164368,8.6,988.8,0.0,1795554796.979390,9.99,51,0,0.000
87,25617,80,17526172,164368,9.5,1094.3,0.0,1795554802.058521,10.94,50,0,0.000
92,25617,93,17127024,164368,8.4,956.8,0.0,1795554807.140118,9.59,51,0,0.000
97,25617,43,17955040,164368,9.1,1046.2,0.0,1795554812.214381,10.42,51,0,0.000
102,25617,82,17039188,164368,9.5,1074.8,0.0,1795554817.302067,10.92,51,0,0.000
107,25617,49,17632132,164368,8.5,942.5,0.0,1795554822.382351,9.37,51,0,0.000
112,25617,92,17529820,164368,9.2,1065.7,0.0,1795554827.461391,10.73,50,0,0.000
117,25617,63,17796492,164368,8.5,962.5,0.0,1795554832.539724,9.59,51,0,0.000
122,25617,96,17772204,164368,9.6,1099.2,0.0,1795554837.620796,11.00,51,0,0.000
127,25617,90,17706952,164368,8.8,1011.6,0.0,1795554842.697480,10.22,51,0,0.000
132,25617,54,16555492,164368,8.8,994.9,0.0,1795554847.777918,10.01,51,0,0.000
137,25617,82,17576848,164368,8.9,1026.2,0.0,1795554852.854750,10.22,50,0,0.000
142,25617,92,17514960,164368,8.9,1024.3,0.0,1795554857.933960,10.24,51,0,0.000
148,25617,85,17824916,164368,9.1,1038.3,0.0,1795554863.009533,10.48,51,0,0.000
153,25617,92,17146800,164368,9.0,1019.9,0.0,1795554868.089681,10.23,51,0,0.000
158,25617,0,18102608,164368,9.4,1081.3,0.0,1795554873.167691,10.77,50,0,0.000
163,25617,67,17556216,164368,8.5,965.3,0.0,1795554878.251193,9.74,51,0,0.000
168,25617,96,17377256,164368,8.9,1012.6,0.0,1795554883.326605,10.32,51,0,0.000
173,25617,48,17823932,164368,9.2,1045.2,0.0,1795554888.401305,10.51,51,0,0.000
178,25617,31,18308152,164368,8.4,946.7,0.0,1795554893.476713,9.58,51,0,0.000
183,25617,98,18260428,164368,8.5,965.5,0.0,1795554898.557582,9.58,50,0,0.000
188,27377,99,18028776,164368,8.7,983.3,0.0,1795554903.635449,9.93,51,0,0.000
193,27377,26,17616296,164368,9.0,1034.6,0.2,1795554908.718264,10.43,51,0,0.000
198,27409,98,16533424,164368,7.8,863.1,0.0,1795554913.799443,8.62,51,0,0.000
203,27441,4,22061752,164368,8.9,1015.7,0.0,1795554918.877508,10.21,51,0,0.000
208,27441,85,18973720,164368,10.0,1167.7,0.0,1795554923.961119,11.72,50,0,0.000
214,27441,95,17846264,164368,8.7,1001.0,0.0,1795554929.039467,10.00,51,0,0.000
219,27441,100,20574924,164368,9.7,1130.2,0.0,1795554934.119103,11.26,51,0,0.000
224,27441,97,17066708,164368,8.7,992.7,0.0,1795554939.202086,10.01,51,0,0.000
229,27441,98,17745596,164368,8.7,992.3,0.0,1795554944.285447,9.97,51,0,0.000
234,27441,31,19050732,164368,9.7,1068.8,0.0,1795554949.366914,10.70,50,0,0.000
239,27441,88,18011008,164368,9.4,1087.8,0.0,1795554954.443836,10.90,51,0,0.000
244,27441,3,21293316,164368,8.5,974.4,0.0,1795554959.523998,9.78,51,0,0.000
249,27441,0,23152424,164368,8.4,950.9,0.0,1795554964.609095,9.52,51,0,0.000
254,27441,100,18326036,164368,9.6,1105.7,0.0,1795554969.684750,11.13,51,0,0.000
259,27441,0,20478344,164368,8.3,940.4,0.0,1795554974.764407,9.35,50,0,0.000
264,27441,44,19435572,164368,10.1,1174.6,0.0,1795554979.844181,11.77,51,0,0.000
269,27441,87,17909668,164368,8.1,918.3,0.0,1795554984.923825,9.26,51,0,0.000
275,27441,99,18925436,164368,9.3,1058.6,0.0,1795554990.000463,10.63,51,0,0.000
280,27441,95,19638828,164368,9.1,1051.8,0.0,1795554995.077824,10.51,51,0,0.000
285,27441,48,21417916,164368,8.3,953.9,0.0,1795555000.161195,9.52,50,0,0.000
290,27441,97,19582692,164368,9.5,1092.1,0.0,1795555005.241999,10.98,51,0,0.000
295,27441,80,20276772,164368,8.1,911.8,0.0,1795555010.319617,9.05,51,0,0.000
300,27441,97,19604300,164368,9.7,1122.2,0.0,1795555015.402333,11.26,51,0,0.000
305,27441,95,16260164,164368,9.0,1032.1,0.0,1795555020.481908,10.41,51,0,0.000
310,27441,96,16836196,164368,8.7,975.1,0.0,1795555025.557292,9.80,50,0,0.000
315,27441,15,20012896,164368,8.7,998.2,0.0,1795555030.637309,9.96,51,0,0.000
320,27441,94,17811144,164368,9.3,1066.1,0.0,1795555035.716628,10.74,51,0,0.000
325,27441,51,15888368,164368,7.8,873.2,0.0,1795555040.798404,8.65,51,0,0.000
330,27441,81,18010292,164368,7.2,809.7,0.0,1795555045.870574,8.17,51,0,0.000
335,27441,0,21947088,164368,7.5,839.6,0.0,1795555050.948580,8.44,50,0,0.000
341,27441,69,21368636,164368,8.2,930.1,0.0,1795555056.028544,9.27,51,0,0.000
346,27441,87,19283912,164368,8.6,975.2,0.0,1795555061.111269,9.87,51,0,0.000
351,27441,58,16586808,164368,7.1,793.9,0.0,1795555066.193025,7.93,51,0,0.000
356,27441,29,20802984,164368,8.2,914.6,0.0,1795555071.277188,9.08,51,0,0.000
361,27441,3,23417676,164368,9.2,1063.2,0.0,1795555076.357255,10.68,50,0,0.000
366,27441,85,19464684,164368,9.4,1086.2,0.0,1795555081.439561,10.88,51,0,0.000
371,27441,88,17736972,164368,8.5,960.0,0.0,1795555086.519472,9.70,51,0,0.000
376,27441,84,15378064,164368,10.9,891.7,0.0,1795555091.593731,8.92,51,0,0.000
381,27441,44,16475152,164368,14.6,918.3,0.0,1795555096.675744,9.10,51,0,0.000
386,27441,77,21168468,164368,8.4,870.7,0.0,1795555101.763065,8.85,50,0,0.000
391,27441,0,23136252,164368,8.4,914.0,0.0,1795555106.843921,9.00,51,0,0.000
396,27441,20,22340740,164368,9.6,1070.5,0.0,1795555111.925676,10.76,51,0,0.000
402,27441,97,19634152,164368,9.3,1035.9,0.0,1795555117.007243,10.50,51,0,0.000
407,27441,92,15576548,164368,8.0,819.9,0.0,1795555122.088833,8.20,51,0,0.000
412,27441,70,15261164,164368,7.0,728.1,0.0,1795555127.170706,7.31,51,0,0.000
417,27441,0,21893760,164368,7.4,790.5,0.0,1795555132.249011,7.89,50,0,0.000
422,27441,83,20332064,164368,9.4,1043.2,0.0,1795555137.324299,10.42,51,0,0.000
427,27441,86,15470184,164368,7.1,734.7,0.0,1795555142.399479,7.53,51,0,0.000
432,27441,82,16566756,164368,8.4,922.0,0.0,1795555147.481410,9.22,51,0,0.000
437,27441,69,19899268,164368,9.0,997.4,0.0,1795555152.565605,9.84,50,0,0.000
442,27441,87,17358312,164368,9.4,1059.0,0.0,1795555157.644723,10.69,51,0,0.000
447,27441,87,19414296,164368,9.5,1048.9,0.0,1795555162.727513,10.56,51,0,0.000
452,27441,96,19660152,164368,9.1,1003.2,0.0,1795555167.808763,10.08,51,0,0.000
457,27441,94,17380052,164368,9.3,1033.9,0.0,1795555172.886414,10.33,51,0,0.000
462,27441,87,20474352,164368,9.4,1048.1,0.0,1795555177.965566,10.42,50,0,0.000
468,27441,94,16918092,164368,9.0,999.8,0.0,1795555183.050262,10.13,51,0,0.000
473,27441,0,20837852,164368,8.8,969.6,0.0,1795555188.135328,9.69,51,0,0.000
478,27441,96,20578404,164368,8.8,975.7,0.0,1795555193.216321,9.69,51,0,0.000
483,27441,100,19119748,164368,9.1,995.3,0.0,1795555198.292716,10.16,51,0,0.000
488,27441,86,16733208,164368,7.3,760.9,0.0,1795555203.365807,7.65,50,0,0.000
493,27441,58,19673884,164368,7.8,840.8,0.0,1795555208.447659,8.39,51,0,0.000
498,27441,97,20915104,164368,7.7,820.9,0.0,1795555213.522209,8.10,51,0,0.000
503,27441,81,20740520,164368,8.8,955.4,0.0,1795555218.605301,9.65,51,0,0.000
508,27441,95,16391564,164368,7.4,789.9,0.0,1795555223.681433,7.91,51,0,0.000
513,27441,86,16812824,164368,7.6,820.5,0.0,1795555228.763405,8.24,50,0,0.000
518,27441,89,19834020,164368,7.7,828.6,0.0,1795555233.840912,8.29,51,0,0.000
523,27441,78,20804068,164368,8.6,945.4,0.0,1795555238.919184,9.32,51,0,0.000
528,27441,94,15992988,164368,6.0,606.3,0.0,1795555243.998247,6.23,51,0,0.000
534,27441,45,17667104,164368,7.0,741.3,0.2,1795555249.074413,7.36,51,0,0.000
539,27441,94,14869744,164368,7.8,837.9,0.0,1795555254.157266,8.48,50,0,0.000
544,27441,97,14430936,164368,4.5,414.6,0.0,1795555259.232036,4.15,51,0,0.000
549,27441,90,13962352,164368,4.6,415.6,0.0,1795555264.305913,4.13,51,0,0.000
554,27441,83,14302104,164368,5.1,503.9,0.0,1795555269.393073,5.12,51,0,0.000
$ cat out/m9/gpu-m1/gpu-16x16-20261124T212114Z.samples.csv
seconds,gpu_mem_mib,gpu_util_percent,gpu_server_rss_kib,prove_rss_kib,cpu_busy_percent,gpu_server_cpu_percent,prove_cpu_percent,time_unix,container_cpus,periods,throttled_periods,throttled_s
0,0,0,0,82992,,,,1795555275.539584,,,,
5,489,0,6491332,303920,2.0,,46.6,1795555280.600999,1.01,51,0,0.000
10,495,0,10728516,303920,2.0,107.1,0.0,1795555285.706480,1.10,51,0,0.000
15,10199,0,12089032,164348,2.2,115.7,6.1,1795555290.796215,1.23,51,0,0.000
20,16471,2,17825976,164348,6.1,538.5,0.0,1795555295.884657,5.65,51,0,0.000
25,25553,100,17456664,164348,6.0,597.4,0.0,1795555300.972314,6.08,51,0,0.000
31,25553,98,16036348,164348,5.6,559.9,0.0,1795555306.045539,5.61,50,0,0.000
36,25553,86,16572236,164348,5.8,583.6,0.0,1795555311.114398,5.84,51,0,0.000
41,25553,0,18880604,164348,6.2,640.0,0.0,1795555316.198395,6.41,51,0,0.000
46,25585,0,18368920,164348,6.2,638.9,0.0,1795555321.267858,6.42,50,0,0.000
51,25585,99,16513520,164348,6.1,619.5,0.0,1795555326.345580,6.27,51,0,0.000
56,25585,77,16138132,164348,5.9,574.4,0.0,1795555331.425171,5.75,51,0,0.000
61,25585,0,19224828,164348,6.4,666.3,0.0,1795555336.499987,6.67,51,0,0.000
66,25585,96,18196556,164348,6.4,652.4,0.0,1795555341.584332,6.54,51,0,0.000
71,25585,86,16672912,164348,5.9,603.7,0.0,1795555346.666377,6.10,50,0,0.000
76,25585,85,15706872,164348,5.5,539.6,0.0,1795555351.748855,5.43,51,0,0.000
81,25585,0,18344512,164348,6.3,644.2,0.0,1795555356.826578,6.41,51,0,0.000
86,25585,0,18491744,164348,6.7,696.3,0.0,1795555361.905742,7.00,51,0,0.000
91,25585,95,16731404,164348,6.4,592.9,0.0,1795555366.979979,6.00,51,0,0.000
97,25585,98,15866396,164348,5.9,574.4,0.0,1795555372.062293,5.78,50,0,0.000
102,25585,0,18222624,164348,6.4,645.4,0.0,1795555377.140640,6.44,51,0,0.000
107,25585,0,18677300,164348,6.4,652.0,0.0,1795555382.214725,6.55,51,0,0.000
112,25585,85,17178020,164348,6.3,655.4,0.0,1795555387.288834,6.61,51,0,0.000
117,25585,78,15958296,164348,6.8,563.3,0.0,1795555392.372914,5.66,51,0,0.000
122,25585,0,19020992,164348,6.5,660.0,0.0,1795555397.454350,6.58,50,0,0.000
127,25585,0,18352196,164348,6.2,669.4,0.0,1795555402.526257,6.73,51,0,0.000
132,25585,93,16007576,164348,5.7,576.1,0.0,1795555407.600620,5.84,51,0,0.000
137,25585,67,16030496,164348,5.6,594.7,0.0,1795555412.682479,5.95,51,0,0.000
142,25585,0,18994324,164348,5.8,623.1,0.0,1795555417.760208,6.23,50,0,0.000
147,25585,97,17996760,164348,6.8,671.4,0.0,1795555422.841455,6.74,51,0,0.000
152,25585,94,16594464,164348,6.2,590.3,0.0,1795555427.915045,5.99,51,0,0.000
157,25585,42,16700640,164348,5.9,561.6,0.0,1795555432.997189,5.62,51,0,0.000
163,25585,0,18983200,164348,6.8,663.4,0.0,1795555438.072385,6.65,51,0,0.000
168,25585,99,18374416,164348,6.5,667.3,0.0,1795555443.139522,6.75,50,0,0.000
173,25585,99,15945744,164348,5.1,525.6,0.0,1795555448.212006,5.29,51,0,0.000
178,25585,43,16265732,164348,5.7,574.4,0.0,1795555453.292769,5.73,51,0,0.000
183,25585,0,19257008,164348,6.1,654.0,0.0,1795555458.369894,6.53,51,0,0.000
188,25585,95,17291664,164348,6.5,655.2,0.0,1795555463.449326,6.63,50,0,0.000
193,25585,84,15978192,164348,6.1,540.4,0.0,1795555468.531273,5.43,51,0,0.000
198,25585,43,16948752,164348,5.7,546.2,0.0,1795555473.611854,5.44,51,0,0.000
203,25585,0,18982136,164348,6.3,635.9,0.0,1795555478.690567,6.47,51,0,0.000
208,25585,87,18330652,164348,6.4,652.7,0.0,1795555483.768541,6.60,50,0,0.000
213,25585,100,16719784,164348,5.4,519.7,0.0,1795555488.847189,5.31,51,0,0.000
218,25617,53,15939076,164348,5.5,544.6,0.0,1795555493.924717,5.46,51,0,0.000
224,25617,0,19598060,164348,6.4,645.3,0.0,1795555499.008563,6.54,51,0,0.000
229,25617,97,17803160,164348,7.3,725.6,0.0,1795555504.090615,7.53,51,0,0.000
234,25617,4,20814448,164348,6.4,661.7,0.0,1795555509.170479,6.64,51,0,0.000
239,27313,0,20251020,164348,7.1,739.6,0.0,1795555514.243002,7.46,50,0,0.000
244,27313,40,20269292,164348,6.9,718.5,0.0,1795555519.326402,7.22,51,0,0.000
249,27345,0,20879880,164348,6.5,667.3,0.0,1795555524.407073,6.70,51,0,0.000
254,27377,0,21878048,164348,6.8,702.2,0.0,1795555529.485798,7.06,51,0,0.000
259,27377,0,19027200,164348,6.4,648.6,0.0,1795555534.573891,6.50,51,0,0.000
264,27377,0,21023120,164348,6.4,664.9,0.0,1795555539.655169,6.65,50,0,0.000
269,27377,0,20141484,164348,6.4,654.8,0.0,1795555544.734839,6.56,51,0,0.000
274,27377,79,17232168,164348,6.5,671.2,0.0,1795555549.811740,6.71,51,0,0.000
279,27377,71,15547696,164348,6.4,653.8,0.0,1795555554.887931,6.60,51,0,0.000
284,27377,42,15360844,164348,6.5,670.7,0.0,1795555559.971556,6.71,51,0,0.000
290,27377,97,15497312,164348,7.2,761.1,0.0,1795555565.045637,7.67,50,0,0.000
295,27377,100,15438684,164348,6.9,710.7,0.0,1795555570.123049,7.12,51,0,0.000
300,27377,99,17107856,164348,6.5,677.2,0.0,1795555575.206714,6.79,51,0,0.000
305,27377,99,21457420,164348,6.2,640.9,0.0,1795555580.288345,6.42,51,0,0.000
310,27377,0,21395852,164348,6.1,611.6,0.0,1795555585.377777,6.11,51,0,0.000
315,27377,99,21191456,164348,6.5,676.9,0.0,1795555590.457347,6.76,50,0,0.000
320,27377,0,21053552,164348,6.8,704.9,0.0,1795555595.536628,7.10,51,0,0.000
325,27377,27,22412012,164348,7.3,779.7,0.0,1795555600.621194,7.79,51,0,0.000
330,27377,6,23648432,164348,6.5,675.3,0.0,1795555605.698936,6.77,51,0,0.000
335,27377,53,21627524,164348,6.8,711.6,0.0,1795555610.772198,7.13,51,0,0.000
340,27377,0,22382632,164348,6.6,674.8,0.0,1795555615.844093,6.79,50,0,0.000
345,27377,0,22357008,164348,6.3,648.2,0.0,1795555620.926172,6.53,51,0,0.000
351,27377,0,23598624,164348,6.5,681.5,0.0,1795555626.002247,6.82,51,0,0.000
356,27409,0,22292876,164348,6.3,642.4,0.0,1795555631.081867,6.48,51,0,0.000
361,27409,41,19034640,164348,6.7,696.4,0.0,1795555636.154041,6.97,50,0,0.000
366,27409,0,21807148,164348,7.0,733.7,0.0,1795555641.225683,7.34,51,0,0.000
371,27409,100,18001908,164348,7.5,763.5,0.0,1795555646.305117,7.68,51,0,0.000
376,27409,79,15927952,164348,6.5,669.5,0.0,1795555651.388537,6.72,51,0,0.000
381,27409,95,16718120,164348,7.1,745.0,0.0,1795555656.464416,7.50,50,0,0.000
386,27409,85,19558972,164348,7.2,758.0,0.0,1795555661.543731,7.59,51,0,0.000
391,27409,0,22024028,164348,6.8,710.7,0.0,1795555666.621025,7.10,51,0,0.000
396,27409,10,22392240,164348,7.2,765.9,0.0,1795555671.701306,7.65,51,0,0.000
401,27409,0,21108588,164348,7.3,743.4,0.0,1795555676.780741,7.48,51,0,0.000
406,27409,0,22498028,164348,7.3,731.4,0.0,1795555681.857756,7.31,50,0,0.000
411,27409,0,23663496,164348,6.9,717.6,0.0,1795555686.931740,7.22,51,0,0.000
417,27409,6,23803636,164348,6.9,722.6,0.0,1795555692.008759,7.26,51,0,0.000
422,27409,0,24070312,164348,6.0,608.1,0.0,1795555697.089783,6.08,51,0,0.000
427,27409,10,20375088,164348,6.9,729.9,0.0,1795555702.170643,7.35,50,0,0.000
432,27409,0,20136672,164348,6.8,709.6,0.0,1795555707.252361,7.15,51,0,0.000
437,27409,11,20701012,164348,7.2,762.5,0.0,1795555712.332898,7.59,51,0,0.000
442,27409,82,19363604,164348,8.0,864.7,0.0,1795555717.412641,8.67,51,0,0.000
447,27409,18,22315464,164348,7.1,755.0,0.0,1795555722.494419,7.56,51,0,0.000
452,27409,10,23634736,164348,6.6,677.2,0.0,1795555727.572171,6.79,51,0,0.000
457,27409,99,21270268,164348,6.3,642.2,0.0,1795555732.651241,6.43,50,0,0.000
462,27409,7,23875208,164348,6.8,701.8,0.0,1795555737.728290,7.04,51,0,0.000
467,27409,0,23559196,164348,6.3,651.8,0.0,1795555742.798108,6.54,51,0,0.000
472,27409,5,21385880,164348,7.0,733.5,0.0,1795555747.870856,7.35,51,0,0.000
477,27409,62,21535664,164348,6.6,685.8,0.0,1795555752.949808,6.86,50,0,0.000
483,27409,0,23799272,164348,6.5,665.3,0.0,1795555758.030028,6.68,51,0,0.000
488,27409,97,20984300,164348,7.1,746.7,0.0,1795555763.106344,7.48,51,0,0.000
493,27409,0,22704348,164348,7.0,734.5,0.0,1795555768.181172,7.38,51,0,0.000
498,27409,0,22832360,164348,7.0,746.9,0.0,1795555773.262368,7.47,50,0,0.000
503,27409,28,21951324,164348,7.3,753.5,0.0,1795555778.339529,7.58,51,0,0.000
508,27409,0,24196716,164348,6.5,668.4,0.0,1795555783.415915,6.69,51,0,0.000
513,27409,0,23176432,164348,5.6,559.2,0.0,1795555788.496518,5.60,51,0,0.000
518,27409,0,23042844,164348,6.9,722.9,0.0,1795555793.573070,7.25,51,0,0.000
523,27409,0,20739204,164348,6.9,723.6,0.0,1795555798.649728,7.30,50,0,0.000
528,27409,0,20575136,164348,7.1,726.4,0.0,1795555803.734245,7.25,51,0,0.000
533,27409,86,17044500,164348,7.0,741.7,0.0,1795555808.816896,7.48,51,0,0.000
538,27409,82,17883752,164348,6.6,656.2,0.0,1795555813.897280,6.61,51,0,0.000
543,27409,98,17333036,164348,9.2,803.0,0.0,1795555818.980630,8.07,51,0,0.000
549,27409,98,18852536,164348,7.8,789.3,0.0,1795555824.060677,7.86,50,0,0.000
554,27409,0,22326980,164348,6.4,699.0,0.0,1795555829.134590,7.00,51,0,0.000
559,27409,77,21367936,164348,6.6,722.8,0.0,1795555834.221816,7.24,51,0,0.000
564,27409,0,22313732,164348,6.5,695.3,0.0,1795555839.302569,7.00,51,0,0.000
569,27409,0,21245752,164348,6.6,705.7,0.0,1795555844.384810,7.11,51,0,0.000
574,27409,8,22051584,164348,7.0,704.3,0.0,1795555849.461002,7.07,50,0,0.000
579,27409,0,21936416,164348,7.1,721.1,0.0,1795555854.542724,7.25,51,0,0.000
584,27409,69,20431840,164348,7.1,710.0,0.0,1795555859.619436,7.07,51,0,0.000
589,27409,0,21603420,164348,6.6,703.0,0.0,1795555864.706450,7.06,51,0,0.000
594,27409,51,20308592,164348,7.2,701.2,0.0,1795555869.781595,7.04,51,0,0.000
599,27409,3,20464304,164348,6.9,691.3,0.0,1795555874.861497,6.95,50,0,0.000
604,27409,94,20795972,164348,7.8,706.9,0.0,1795555879.945196,7.13,51,0,0.000
610,27409,100,17527240,164348,7.1,703.9,0.0,1795555885.021661,7.13,51,0,0.000
615,27409,62,17012160,164348,7.6,638.6,0.0,1795555890.111933,6.40,51,0,0.000
620,27409,100,15091076,164348,8.4,575.5,0.0,1795555895.187624,5.78,51,0,0.000
625,27409,99,15108888,164348,5.6,533.9,0.0,1795555900.271513,5.32,51,0,0.000
630,27409,99,15034580,164348,5.1,526.8,0.0,1795555905.351285,5.31,50,0,0.000
635,27409,86,15043100,164348,5.2,533.9,0.0,1795555910.439533,5.34,51,0,0.000
640,27409,99,15077836,164348,5.4,566.3,0.0,1795555915.517675,5.68,51,0,0.000
645,27409,100,15138264,164348,5.5,562.9,0.0,1795555920.602478,5.64,51,0,0.000
650,27409,38,15234476,164348,5.3,547.4,0.0,1795555925.689163,5.48,51,0,0.000
655,27409,73,16402240,164348,5.0,516.8,0.0,1795555930.772910,5.17,51,0,0.000
660,27409,59,17977120,164348,5.2,532.0,0.0,1795555935.850191,5.33,50,0,0.000
665,27409,0,21447536,164348,5.3,537.5,0.0,1795555940.926561,5.37,51,0,0.000
670,27409,0,21302116,164348,5.5,570.4,0.0,1795555946.000040,5.73,51,0,0.000
676,27409,67,16328072,164348,5.6,593.3,0.0,1795555951.077224,5.90,51,0,0.000
681,27409,99,14508632,164348,4.0,387.0,0.0,1795555956.153995,3.93,50,0,0.000
686,27409,90,13969124,164348,3.7,339.1,0.0,1795555961.236854,3.41,51,0,0.000
691,27409,78,13968532,164348,3.8,355.7,0.0,1795555966.309908,3.52,51,0,0.000
$ cat out/m9/gpu-m1/gpu-16x16-20261124T213251Z.samples.csv
seconds,gpu_mem_mib,gpu_util_percent,gpu_server_rss_kib,prove_rss_kib,cpu_busy_percent,gpu_server_cpu_percent,prove_cpu_percent,time_unix,container_cpus,periods,throttled_periods,throttled_s
0,0,0,0,114960,,,,1795555971.751642,,,,
5,489,0,6499232,304620,1.8,,31.2,1795555976.820080,1.02,51,0,0.000
10,2165,0,11053904,304620,1.9,114.7,0.0,1795555981.914700,1.17,51,0,0.000
16,10263,0,12376228,165112,2.0,128.5,5.1,1795555987.004634,1.40,51,0,0.000
21,25519,63,16551468,165112,9.6,1020.3,0.0,1795555992.095362,10.41,51,2,0.180
26,25521,91,19094448,165112,12.3,1422.2,0.0,1795555997.178999,13.91,51,0,0.000
31,25521,92,16722600,165112,10.5,1189.5,0.0,1795556002.264644,12.26,50,0,0.000
36,25521,80,17157596,165112,12.4,1427.8,0.0,1795556007.350079,14.26,51,0,0.000
41,25521,100,17469472,165112,12.3,1445.5,0.0,1795556012.438303,14.55,51,0,0.000
46,25521,18,18293444,165112,12.8,1482.1,0.0,1795556017.525565,14.98,51,0,0.000
51,25521,76,18261860,165112,12.0,1385.0,0.0,1795556022.601561,14.00,51,0,0.000
56,25521,86,17613108,165112,12.1,1412.8,0.0,1795556027.690602,14.12,51,0,0.000
61,25521,100,17139444,165112,12.0,1388.4,0.0,1795556032.779679,13.98,51,0,0.000
66,25521,38,18067256,165112,12.2,1405.7,0.0,1795556037.859199,13.84,50,0,0.000
71,25521,97,17831560,165112,11.4,1306.7,0.0,1795556042.940371,13.33,51,0,0.000
77,25521,98,17572308,165112,12.7,1475.9,0.0,1795556048.020241,14.79,51,0,0.000
82,25521,78,18525776,165112,10.7,1222.5,0.0,1795556053.096807,12.03,51,0,0.000
87,25521,82,17714792,165112,12.3,1436.8,0.0,1795556058.176780,14.60,51,0,0.000
92,25521,88,17895108,165112,11.3,1299.0,0.0,1795556063.247801,13.03,50,0,0.000
97,25521,81,17800288,165112,12.2,1417.7,0.0,1795556068.337954,14.21,51,0,0.000
102,25521,81,18240004,165112,11.2,1283.5,0.0,1795556073.416119,12.54,51,1,0.001
107,25521,93,17976032,165112,11.6,1340.0,0.0,1795556078.512011,13.71,51,0,0.000
112,25521,86,17351420,165112,12.2,1419.2,0.0,1795556083.580782,14.24,51,0,0.000
117,25521,35,17982072,165112,11.1,1274.6,0.0,1795556088.670213,12.69,51,0,0.000
122,25521,95,18099832,165112,12.5,1441.9,0.0,1795556093.749224,14.43,50,0,0.000
127,25521,95,18272988,165112,12.1,1404.9,0.0,1795556098.824524,13.95,51,0,0.000
132,25521,100,17149372,165112,10.4,1164.4,0.0,1795556103.895906,11.88,51,0,0.000
137,25521,36,17872484,165112,11.9,1386.0,0.0,1795556108.972274,13.77,51,0,0.000
143,25521,100,17545044,165112,11.7,1331.0,0.0,1795556114.053719,13.44,50,0,0.000
148,25521,100,18146712,165112,11.9,1346.3,0.0,1795556119.132859,13.77,51,0,0.000
153,25521,91,17760048,165112,12.2,1365.4,0.0,1795556124.211043,13.76,51,0,0.000
158,25521,82,17740612,165112,10.8,1221.5,0.0,1795556129.294082,12.16,51,0,0.000
163,25523,91,19135664,165112,12.0,1389.8,0.0,1795556134.378769,14.04,51,0,0.000
168,27315,99,16986808,165112,8.7,977.4,0.0,1795556139.463759,9.82,50,1,0.001
173,27315,82,19386452,165112,11.2,1281.5,0.0,1795556144.544863,12.80,51,0,0.000
178,27379,87,21350412,165112,11.4,1310.5,0.0,1795556149.622049,12.89,51,0,0.000
183,27379,72,19879816,165112,13.3,1534.9,0.0,1795556154.706085,15.44,51,0,0.000
188,27379,40,19147056,165112,12.2,1420.1,0.0,1795556159.786267,14.06,51,0,0.000
193,27379,48,21189220,165112,12.2,1363.7,0.0,1795556164.866321,13.94,50,1,0.000
198,27379,100,19600324,165112,13.0,1512.8,0.0,1795556169.943185,15.01,51,0,0.000
204,27379,73,18772372,165112,11.4,1307.5,0.0,1795556175.024011,13.27,51,0,0.000
209,27379,94,16387472,165112,12.3,1429.8,0.0,1795556180.110721,14.30,51,0,0.000
214,27379,78,20002772,165112,11.5,1317.2,0.0,1795556185.181233,13.18,51,1,0.055
219,27379,77,19535644,165112,13.8,1632.5,0.0,1795556190.269622,16.07,51,0,0.000
224,27379,48,17879428,165112,12.0,1372.4,0.0,1795556195.352674,14.00,50,0,0.000
229,27379,0,21870736,165112,13.4,1578.7,0.0,1795556200.430926,15.50,51,0,0.000
234,27379,93,17447528,165112,11.5,1316.4,0.0,1795556205.509292,13.51,51,0,0.000
239,27379,90,17392904,165112,9.8,1110.5,0.0,1795556210.580779,11.10,51,0,0.000
244,27379,81,18793016,165112,11.0,1267.2,0.0,1795556215.647525,12.71,50,0,0.000
249,27379,95,21883120,165112,11.5,1323.5,0.0,1795556220.733290,13.03,51,0,0.000
254,27379,91,19799608,165112,13.1,1519.4,0.0,1795556225.804166,15.46,51,0,0.000
259,27379,86,15977384,165112,10.3,1187.0,0.0,1795556230.868518,11.89,50,1,0.081
264,27379,36,16306280,165112,9.3,1048.7,0.0,1795556235.946189,10.54,51,0,0.000
270,27379,0,21690468,165112,9.8,1116.7,0.0,1795556241.032504,11.18,51,0,0.000
275,27379,100,18656388,165112,13.3,1574.6,0.0,1795556246.115229,15.69,51,0,0.000
280,27379,84,19351012,165112,11.4,1317.4,0.0,1795556251.198934,13.29,51,0,0.000
285,27379,100,20755032,165112,12.8,1501.8,0.0,1795556256.281029,14.94,51,0,0.000
290,27379,97,19146080,165112,12.9,1499.6,0.0,1795556261.358382,15.13,50,0,0.000
295,27379,34,21120884,165112,12.4,1444.1,0.0,1795556266.437271,14.50,51,0,0.000
300,27379,43,16761032,165112,12.2,1424.2,0.0,1795556271.528660,14.11,51,0,0.000
305,27379,96,19795880,165112,11.0,1266.7,0.0,1795556276.608111,12.79,51,0,0.000
310,27379,100,19581956,165112,13.6,1588.4,0.0,1795556281.685387,15.94,51,0,0.000
315,27379,36,19987944,165112,10.9,1240.2,0.0,1795556286.765239,12.34,50,0,0.000
320,27379,0,21137656,165112,12.8,1495.7,0.0,1795556291.847024,14.85,51,0,0.000
325,27379,86,17015396,165112,11.7,1350.4,0.0,1795556296.925433,13.67,51,0,0.000
330,27379,74,20043676,165112,11.1,1267.5,0.0,1795556301.997855,12.70,51,0,0.000
336,27379,18,21365324,165112,13.6,1312.2,0.0,1795556307.073487,13.26,51,0,0.000
341,27379,87,17552508,165112,13.8,1482.3,0.0,1795556312.160322,15.20,50,0,0.000
346,27379,40,20259276,165112,13.1,1380.7,0.0,1795556317.236409,13.79,51,1,0.100
351,27379,3,21015352,165112,14.3,1708.5,0.0,1795556322.316824,17.08,51,0,0.000
356,27379,37,20113076,165112,13.2,1566.5,0.0,1795556327.389943,15.59,51,0,0.000
361,27379,97,18280708,165112,11.8,1384.1,0.0,1795556332.473720,14.02,51,0,0.000
366,27379,3,20098492,165112,11.3,1270.6,0.0,1795556337.554600,12.72,50,1,0.010
371,27379,89,19463652,165112,12.7,1492.3,0.0,1795556342.634949,14.92,51,0,0.000
376,27379,76,16947764,165112,10.3,1116.5,0.0,1795556347.712220,11.28,51,0,0.000
381,27379,100,17701288,165112,11.6,1344.6,0.0,1795556352.791624,13.45,51,0,0.000
386,27379,80,19242016,165112,11.5,1347.2,0.0,1795556357.882631,13.41,51,0,0.000
391,27379,61,18058812,165112,12.3,1457.2,0.0,1795556362.963833,14.75,50,0,0.000
397,27379,0,21739044,165112,9.5,1086.0,0.0,1795556368.042259,10.74,51,0,0.000
402,27379,73,20112068,165112,12.7,1499.8,0.0,1795556373.129914,15.11,51,0,0.000
407,27379,78,17816132,165112,10.9,1262.5,0.0,1795556378.199951,12.68,51,0,0.000
412,27379,90,19342072,165112,12.0,1406.9,0.0,1795556383.279608,14.10,51,0,0.000
417,27379,45,19877896,165112,11.0,1285.6,0.0,1795556388.363402,12.87,50,0,0.000
422,27379,76,19092944,165112,12.2,1441.4,0.0,1795556393.449778,14.41,51,0,0.000
427,27379,95,17295444,165112,10.9,1277.7,0.0,1795556398.521829,12.72,51,0,0.000
432,27379,54,19295572,165112,10.1,1147.8,0.0,1795556403.603392,11.55,51,0,0.000
437,27379,96,19170236,165112,12.3,1445.0,0.0,1795556408.677532,14.32,51,0,0.000
442,27379,97,18052944,165112,10.0,1159.2,0.0,1795556413.749526,11.85,50,0,0.000
447,27379,0,21097548,165112,10.9,1278.3,0.0,1795556418.825309,12.49,51,0,0.000
452,27379,48,21820140,165112,10.9,1275.0,0.0,1795556423.900005,13.02,51,1,0.004
457,27379,88,17375828,165112,7.9,889.2,0.0,1795556428.994257,9.03,51,0,0.000
463,27379,26,18689308,165112,9.0,1033.7,0.0,1795556434.084202,10.23,51,0,0.000
468,27379,42,20563820,165112,11.0,1290.9,0.0,1795556439.165468,12.71,50,0,0.000
473,27379,79,19458688,165112,11.5,1346.8,0.0,1795556444.254783,13.72,51,0,0.000
478,27379,92,18861836,165112,10.6,1243.4,0.0,1795556449.340301,12.35,51,0,0.000
483,27379,68,17011768,165112,9.7,1125.4,0.0,1795556454.410242,11.39,51,1,0.019
488,27379,0,23159656,165112,9.3,1069.2,0.0,1795556459.491620,10.35,51,0,0.000
493,27379,85,15287384,165112,10.0,1154.4,0.0,1795556464.573961,11.87,51,0,0.000
498,27379,79,14768136,165112,5.3,559.1,0.0,1795556469.645244,5.60,50,0,0.000
503,27379,98,14285368,165112,5.3,556.6,0.0,1795556474.717114,5.59,51,0,0.000
508,27379,64,14036952,165112,5.8,603.5,0.0,1795556479.799643,6.03,51,0,0.000
$ cat out/m9/gpu-m1/gpu-16x16-20261124T214125Z.samples.csv
seconds,gpu_mem_mib,gpu_util_percent,gpu_server_rss_kib,prove_rss_kib,cpu_busy_percent,gpu_server_cpu_percent,prove_cpu_percent,time_unix,container_cpus,periods,throttled_periods,throttled_s
0,0,0,0,86388,,,,1795556485.210933,,,,
5,489,0,6496368,304316,1.6,,38.1,1795556490.275749,1.03,51,0,0.000
10,2197,0,10931176,304316,1.8,117.5,0.0,1795556495.373368,1.18,51,0,0.000
15,10263,0,12410304,164680,2.0,118.3,5.9,1795556500.463742,1.42,50,0,0.000
20,25487,99,20515948,164680,14.8,1756.4,0.0,1795556505.557107,17.74,51,9,2.425
25,25489,89,20824532,164680,13.7,1574.8,0.0,1795556510.632385,15.50,51,1,0.069
30,25489,68,19766164,164680,12.5,1463.8,0.0,1795556515.714538,14.96,51,0,0.000
35,25489,84,20101404,164680,14.1,1635.6,0.0,1795556520.797248,16.82,51,0,0.000
40,25489,86,19494228,164680,13.8,1641.7,0.0,1795556525.875636,16.53,51,0,0.000
45,25489,54,20535184,164680,12.9,1518.7,0.0,1795556530.952993,14.91,50,0,0.000
51,25489,93,20097144,164680,11.8,1386.4,0.0,1795556536.036629,14.06,51,0,0.000
56,25489,81,20501640,164680,13.3,1568.1,0.0,1795556541.118606,15.85,51,1,0.044
61,25489,86,19876516,164680,14.5,1717.5,0.0,1795556546.201502,17.17,51,0,0.000
66,25489,100,19918104,164680,13.5,1609.3,0.0,1795556551.278036,16.19,51,0,0.000
71,25489,95,20622132,164680,13.2,1571.0,0.0,1795556556.355789,15.52,50,0,0.000
76,25489,91,19807952,164680,13.2,1560.0,0.0,1795556561.441956,15.86,51,0,0.000
81,25489,95,19095240,164680,13.2,1562.2,0.0,1795556566.522954,15.53,51,0,0.000
86,25489,94,19698344,164680,13.4,1590.7,0.0,1795556571.600497,15.73,51,1,0.033
91,25489,95,19366912,164680,13.4,1570.4,0.0,1795556576.679716,15.77,51,0,0.000
96,25489,78,19379988,164680,13.7,1626.8,0.0,1795556581.760495,16.41,50,0,0.000
101,25489,26,19473248,164680,13.6,1611.8,0.0,1795556586.844485,16.32,51,1,0.057
106,25489,25,20254104,164680,13.6,1620.3,0.0,1795556591.918425,16.00,51,0,0.000
112,25489,85,20233824,164680,12.7,1492.9,0.0,1795556597.004743,15.22,51,0,0.000
117,25489,75,20520088,164680,12.2,1443.9,0.0,1795556602.089177,14.43,51,0,0.000
122,25489,100,20347404,164680,13.7,1629.3,0.0,1795556607.168265,16.17,50,0,0.000
127,25489,76,20243572,164680,12.5,1484.6,0.0,1795556612.253527,14.71,51,0,0.000
132,25489,82,19991160,164680,12.1,1391.1,0.0,1795556617.328664,13.84,51,0,0.000
137,25489,79,19238656,164680,13.2,1368.4,0.0,1795556622.416290,14.04,51,0,0.000
142,25489,100,19188460,164680,14.9,1613.2,0.0,1795556627.489440,16.43,51,0,0.000
147,25489,95,19849772,164680,13.1,1467.9,0.0,1795556632.561247,14.54,50,0,0.000
152,25489,90,20028172,164680,13.4,1404.7,0.0,1795556637.640907,14.20,51,0,0.000
157,25489,96,21284928,164680,12.9,1371.6,0.0,1795556642.717599,13.66,51,0,0.000
162,27249,63,26860372,164680,13.0,1534.1,0.0,1795556647.800824,15.40,51,3,0.233
167,27249,93,22793580,164680,13.9,1655.3,0.0,1795556652.879604,16.63,51,0,0.000
172,27313,69,23102632,164680,15.7,1897.4,0.2,1795556657.962890,18.96,50,1,0.026
178,27313,67,23968100,164680,15.1,1665.1,0.0,1795556663.035920,16.48,51,1,0.193
183,27313,81,23101884,164680,17.1,1859.8,0.0,1795556668.121099,18.84,51,0,0.000
188,27313,100,22471668,164680,16.2,1571.7,0.0,1795556673.205737,15.74,51,0,0.000
193,27313,76,23641308,164680,17.0,1917.7,0.0,1795556678.293030,19.17,51,1,0.001
198,27313,85,26179508,164680,15.2,1638.3,0.0,1795556683.375861,16.15,51,2,0.295
203,27313,24,24174392,164680,26.4,1703.9,0.0,1795556688.451653,17.03,50,1,0.076
208,27313,16,24342612,164680,25.4,1931.4,0.0,1795556693.529728,19.58,51,0,0.000
213,27313,99,22044672,164680,15.1,1705.1,0.0,1795556698.610069,17.10,51,1,0.005
218,27313,99,25277352,164680,15.8,1785.2,0.0,1795556703.674855,17.67,51,0,0.000
223,27313,79,23401944,164680,27.3,1722.5,0.0,1795556708.755857,17.31,50,0,0.000
228,27313,88,23704440,164680,15.7,1788.2,0.0,1795556713.835611,18.03,51,2,0.226
233,27313,91,25269860,164680,17.1,1601.6,0.0,1795556718.918459,15.91,51,0,0.000
238,27313,81,23709672,164680,29.1,1519.4,0.0,1795556723.983885,15.29,51,0,0.000
244,27313,89,23190660,164680,14.9,1689.7,0.0,1795556729.052101,16.93,50,1,0.004
249,27313,68,23000292,164680,14.7,1657.4,0.0,1795556734.126695,16.56,51,1,0.011
254,27313,38,23635492,164680,28.0,1884.8,0.0,1795556739.204960,18.92,51,0,0.000
259,27313,87,21955012,164680,13.8,1545.4,0.0,1795556744.282338,15.47,51,0,0.000
264,27313,6,23409368,164680,23.5,1874.6,0.0,1795556749.366374,18.78,50,0,0.000
269,27313,33,24852840,164680,17.5,1584.4,0.0,1795556754.425121,15.84,51,0,0.000
274,27313,99,23284060,164680,13.5,1604.7,0.0,1795556759.498737,16.09,51,0,0.000
279,27313,90,23902160,164680,13.6,1612.0,0.0,1795556764.573409,16.03,51,0,0.000
284,27313,100,21487500,164680,14.9,1791.9,0.0,1795556769.652055,18.03,50,0,0.000
289,27313,96,24681448,164680,14.4,1675.0,0.0,1795556774.729334,16.75,51,1,0.010
294,27313,67,22240768,164680,13.6,1628.6,0.0,1795556779.808369,16.27,51,0,0.000
299,27315,96,23803904,164680,14.8,1770.6,0.0,1795556784.886074,17.74,51,1,0.198
304,27315,77,25366676,164680,13.5,1607.1,0.0,1795556789.957999,16.02,50,0,0.000
310,27315,28,24792248,164680,15.2,1838.5,0.0,1795556795.036431,18.26,51,0,0.000
315,27315,94,24096640,164680,13.5,1606.9,0.0,1795556800.113404,16.00,51,1,0.168
320,27315,88,23149512,164680,13.2,1575.7,0.0,1795556805.181666,15.92,51,0,0.000
325,27315,46,22173604,164680,15.0,1701.6,0.0,1795556810.263875,16.89,50,0,0.000
330,27315,83,20885476,164680,13.7,1514.6,0.0,1795556815.345892,15.46,51,0,0.000
335,27315,80,22100416,164680,13.0,1437.7,0.0,1795556820.424328,14.43,51,0,0.000
340,27315,91,25033036,164680,13.0,1445.4,0.0,1795556825.493773,14.44,51,0,0.000
345,27315,99,23115316,164680,14.3,1602.0,0.0,1795556830.574671,15.96,51,0,0.000
350,27315,93,22039676,164680,15.0,1696.8,0.0,1795556835.646077,16.92,50,0,0.000
355,27315,45,23910156,164680,13.7,1520.5,0.0,1795556840.718651,15.26,51,0,0.000
360,27315,75,23940628,164680,14.8,1671.7,0.0,1795556845.790415,16.66,51,0,0.000
365,27315,69,23935328,164680,13.7,1523.5,0.0,1795556850.868756,15.43,51,0,0.000
370,27315,97,22385212,164680,15.7,1743.2,0.0,1795556855.945592,17.33,50,0,0.000
376,27315,97,24564520,164680,14.2,1562.8,0.0,1795556861.015758,15.83,51,0,0.000
381,27315,83,23008728,164680,14.3,1591.5,0.0,1795556866.083797,15.87,51,1,0.059
386,27315,66,23882864,164680,13.5,1507.1,0.0,1795556871.168854,15.03,50,0,0.000
391,27315,85,21575100,164680,13.5,1503.2,0.0,1795556876.245624,15.13,51,0,0.000
396,27315,28,23700520,164680,13.3,1460.1,0.0,1795556881.316803,14.54,51,0,0.000
401,27315,30,24104128,164680,13.5,1516.1,0.0,1795556886.392787,15.07,51,0,0.000
406,27315,98,22046156,164680,13.8,1538.9,0.0,1795556891.474176,15.55,51,0,0.000
411,27315,90,22844496,164680,13.4,1489.8,0.0,1795556896.556400,14.91,50,0,0.000
416,27315,100,22077556,164680,13.5,1509.4,0.2,1795556901.646082,14.99,51,0,0.000
421,27315,88,15599508,164680,7.5,733.4,0.0,1795556906.712913,7.44,51,0,0.000
426,27315,84,14856864,164680,6.2,566.9,0.0,1795556911.800683,5.71,51,0,0.000
431,27315,97,15554380,164680,6.9,660.4,0.0,1795556916.875959,6.59,51,0,0.000
436,27315,48,14478708,164680,5.0,414.0,0.0,1795556921.945262,4.17,50,0,0.000
$ cat out/m9/gpu-m1/gpu-512x512-20261124T214847Z.samples.csv
seconds,gpu_mem_mib,gpu_util_percent,gpu_server_rss_kib,prove_rss_kib,cpu_busy_percent,gpu_server_cpu_percent,prove_cpu_percent,time_unix,container_cpus,periods,throttled_periods,throttled_s
0,0,0,0,87988,,,,1795556927.469350,,,,
5,0,0,0,1665480,2.5,,100.0,1795556932.533954,1.02,51,0,0.000
10,0,0,0,1665480,4.7,,100.0,1795556937.603683,1.02,51,0,0.000
15,0,0,0,1665480,4.1,,100.0,1795556942.671328,1.02,50,0,0.000
20,0,0,0,1665480,5.1,,100.2,1795556947.743254,1.02,51,0,0.000
25,0,0,0,1665480,5.0,,100.0,1795556952.816568,1.02,51,0,0.000
30,0,0,0,1665480,4.9,,100.2,1795556957.884494,1.02,51,0,0.000
35,0,0,0,1814668,5.0,,100.0,1795556962.965332,1.03,50,0,0.000
41,489,0,6495464,1087176,2.9,,35.1,1795556968.036390,1.03,51,0,0.000
46,2165,0,11041400,1087176,5.0,115.9,0.0,1795556973.129388,1.18,51,0,0.000
51,10199,0,12291460,1977100,3.6,104.3,23.8,1795556978.224889,1.31,51,0,0.000
56,10199,0,14344768,198272,5.3,109.3,2.8,1795556983.304320,1.16,51,0,0.000
61,10199,0,16963872,198272,5.7,106.7,0.0,1795556988.382334,1.82,51,0,0.000
66,25457,39,23894436,198272,15.2,1595.7,0.0,1795556993.476553,16.09,51,4,1.215
71,25457,94,23508140,198272,14.5,1625.4,0.0,1795556998.565534,16.28,50,1,0.091
76,25457,95,23399252,198272,13.6,1498.2,0.0,1795557003.645755,14.85,51,0,0.000
81,25457,80,24358712,198272,13.8,1522.1,0.0,1795557008.730430,15.33,51,0,0.000
86,25457,89,24280280,198272,13.2,1461.8,0.0,1795557013.812378,14.72,51,0,0.000
91,25457,45,23877040,198272,14.1,1577.1,0.0,1795557018.884275,15.52,51,0,0.000
96,25457,100,24076328,198272,13.2,1459.6,0.0,1795557023.964697,14.94,50,0,0.000
102,25457,76,23469928,198272,12.7,1376.7,0.0,1795557029.049883,13.75,51,0,0.000
107,25457,45,23920048,198272,13.9,1528.4,0.0,1795557034.132192,15.22,51,0,0.000
112,25457,93,23290804,198272,14.0,1380.7,0.0,1795557039.202405,13.95,51,0,0.000
117,25457,93,23625608,198272,14.9,1458.0,0.0,1795557044.279117,14.50,51,0,0.000
122,25457,35,23338164,198272,13.2,1262.0,0.0,1795557049.364188,12.56,50,0,0.000
127,25457,57,23521916,198272,19.5,1472.4,0.0,1795557054.447884,14.76,51,1,0.020
132,25457,31,23997756,198272,15.9,1608.7,0.0,1795557059.530587,16.27,51,0,0.000
137,25457,50,23438736,198272,14.4,1413.4,0.0,1795557064.605125,14.15,51,0,0.000
142,25457,91,23231292,198272,13.4,1397.6,0.0,1795557069.680466,14.00,51,0,0.000
147,25457,25,22852400,198272,11.6,1359.4,0.0,1795557074.760858,13.33,50,0,0.000
152,25457,78,23432604,198272,11.2,1319.7,0.0,1795557079.845181,13.36,51,0,0.000
157,25457,59,23555676,198272,11.4,1337.0,0.0,1795557084.921722,13.53,51,0,0.000
162,25457,99,24191428,198272,11.1,1288.8,0.0,1795557089.999069,12.99,51,0,0.000
168,25457,98,23440464,198272,11.5,1349.5,0.0,1795557095.076491,13.55,51,0,0.000
173,25457,95,23555476,198272,11.3,1330.4,0.0,1795557100.156306,13.22,50,0,0.000
178,25457,61,22985004,198272,11.1,1282.9,0.0,1795557105.235995,13.13,51,0,0.000
183,25457,63,23743500,198272,11.8,1371.0,0.0,1795557110.314801,14.05,51,0,0.000
188,25457,100,24014864,198272,11.9,1396.6,0.0,1795557115.395560,14.01,51,0,0.000
193,25457,97,22096256,198272,9.9,1145.6,0.0,1795557120.476863,11.63,51,0,0.000
198,25457,99,25995328,198272,12.0,1410.3,0.0,1795557125.546444,14.12,50,0,0.000
203,25457,98,27238208,198272,9.4,1054.1,0.0,1795557130.630767,10.91,51,0,0.000
208,25457,52,21943772,198272,9.6,1115.0,0.0,1795557135.707632,10.84,51,0,0.000
213,25459,26,23583520,198272,11.8,1375.1,0.0,1795557140.789274,14.26,51,0,0.000
218,25459,98,26400944,198272,11.8,1373.9,0.0,1795557145.855570,13.95,50,0,0.000
223,25459,71,27985240,198272,10.1,1154.6,0.0,1795557150.929826,11.41,51,0,0.000
229,25459,32,25656852,198272,9.4,1061.9,0.2,1795557156.000809,11.13,51,0,0.000
234,25459,82,23191808,198272,10.1,1166.3,0.0,1795557161.084989,11.81,51,0,0.000
239,25459,35,23901752,198272,11.3,1308.1,0.0,1795557166.169569,13.25,50,0,0.000
244,25459,30,24132724,198272,10.4,1208.1,0.0,1795557171.247191,12.00,51,0,0.000
249,25459,84,24127904,198272,11.6,1351.3,0.0,1795557176.324754,13.83,51,0,0.000
254,25459,88,26883316,198272,10.6,1219.3,0.0,1795557181.398483,12.42,51,0,0.000
259,25459,86,25486344,198272,15.3,1029.0,0.0,1795557186.479828,10.37,51,0,0.000
264,25459,83,21813548,198272,9.5,1054.6,0.0,1795557191.563485,10.68,50,0,0.000
269,25459,97,23575552,198272,12.2,1438.1,0.0,1795557196.634952,14.52,51,0,0.000
274,25459,72,25117364,198272,11.6,1338.8,0.0,1795557201.714121,13.71,51,0,0.000
279,25459,52,26685528,198272,10.5,1153.5,0.0,1795557206.800673,11.66,51,0,0.000
284,25459,28,23940712,198272,9.5,1078.9,0.0,1795557211.887178,10.85,51,0,0.000
289,25459,77,21285700,198272,11.4,1325.2,0.0,1795557216.965073,13.48,50,0,0.000
295,25459,99,25162284,198272,12.2,1421.7,0.0,1795557222.041429,14.52,51,0,0.000
300,25459,33,27535212,198272,11.1,1291.5,0.0,1795557227.114267,13.19,51,0,0.000
305,25459,33,25009088,198272,8.8,987.6,0.0,1795557232.179463,9.99,51,0,0.000
310,25459,29,23733660,198272,10.2,1183.1,0.0,1795557237.268551,11.70,50,0,0.000
315,25459,64,23597920,198272,12.3,1432.0,0.0,1795557242.341093,14.84,51,0,0.000
320,25459,93,26522464,198272,10.8,1248.8,0.0,1795557247.413829,12.66,51,0,0.000
325,25459,100,25613624,198272,9.5,1073.4,0.0,1795557252.488963,10.81,51,0,0.000
330,25459,85,22867612,198272,10.8,1260.2,0.0,1795557257.568534,12.88,50,0,0.000
335,25459,36,23168992,198272,11.9,1394.5,0.0,1795557262.640773,14.04,51,0,0.000
340,25459,58,25457548,198272,10.4,1201.8,0.0,1795557267.710818,12.22,51,0,0.000
345,25459,86,24971336,198272,11.4,1328.6,0.0,1795557272.789689,13.41,51,0,0.000
350,25459,92,24097032,198272,10.3,1176.3,0.0,1795557277.856613,12.08,50,0,0.000
355,25459,82,24163116,198272,9.7,1116.1,0.0,1795557282.937235,11.24,51,0,0.000
361,25459,100,23890496,198272,11.7,1371.6,0.0,1795557288.024845,13.89,51,0,0.000
366,25459,91,27237396,198272,12.1,1407.5,0.0,1795557293.090923,14.26,51,0,0.000
371,25459,100,26111508,198272,8.1,889.7,0.0,1795557298.164525,9.04,50,0,0.000
376,25459,78,22134644,198272,9.7,1111.9,0.0,1795557303.238251,11.21,51,0,0.000
381,25459,100,22602912,198272,12.0,1400.4,0.0,1795557308.307685,14.34,51,0,0.000
386,25459,97,26303904,198272,11.8,1362.7,0.0,1795557313.383920,13.53,51,0,0.000
391,25459,100,26436816,198272,9.0,1008.7,0.0,1795557318.463943,10.43,50,0,0.000
396,25459,83,23713728,198272,9.4,1068.2,0.0,1795557323.532115,10.82,51,0,0.000
401,25459,80,22707088,198272,10.8,1252.9,0.0,1795557328.607987,12.81,51,0,0.000
406,25459,85,25263664,198272,11.8,1374.0,0.0,1795557333.689738,13.80,51,0,0.000
411,25459,97,26345948,198272,10.9,1258.7,0.0,1795557338.768226,13.01,50,0,0.000
416,25459,49,26239112,198272,9.3,1043.0,0.0,1795557343.842263,10.63,51,1,0.184
421,25459,83,21741856,198272,9.1,1035.8,0.0,1795557348.917774,10.37,51,0,0.000
426,25459,100,23913968,198272,12.0,1403.9,0.0,1795557353.987795,14.10,51,0,0.000
432,25459,69,26122256,198272,11.9,1395.3,0.0,1795557359.052535,13.97,50,0,0.000
437,25459,87,27653264,198272,9.0,1023.7,0.0,1795557364.132040,10.24,51,0,0.000
442,25459,55,26199848,198272,9.8,1135.5,0.0,1795557369.212622,11.39,51,0,0.000
447,25459,49,25299964,198272,9.2,1058.2,0.0,1795557374.288519,10.67,51,0,0.000
452,27283,42,25685228,198272,13.0,1502.6,0.0,1795557379.366903,15.05,50,0,0.000
457,27283,97,26781060,198272,15.0,1793.5,0.0,1795557384.446038,17.84,51,0,0.000
462,27283,91,24470872,198272,10.3,1197.0,0.0,1795557389.519545,11.93,51,0,0.000
467,27283,41,24694612,198272,11.8,1366.7,0.0,1795557394.596728,13.98,51,0,0.000
472,27315,92,26400920,198272,13.8,1649.9,0.0,1795557399.677031,16.54,51,0,0.000
477,27315,92,26032048,198272,11.7,1386.6,0.0,1795557404.748340,13.71,50,0,0.000
482,27315,43,23764652,198272,8.3,941.8,0.0,1795557409.817465,9.56,51,0,0.000
487,27315,97,26668168,198272,14.4,1732.0,0.0,1795557414.894467,17.34,51,1,0.095
492,27315,89,25826072,198272,12.9,1526.6,0.0,1795557419.971502,15.31,51,0,0.000
498,27315,85,25156192,198272,11.7,1379.3,0.0,1795557425.063930,13.71,50,0,0.000
503,27315,97,27920960,198272,14.3,1704.3,0.0,1795557430.150612,17.01,51,1,0.066
508,27315,98,25727960,198272,12.0,1423.5,0.0,1795557435.233393,14.31,51,0,0.000
513,27315,89,21869988,198272,12.0,1296.3,0.0,1795557440.307805,13.09,51,0,0.000
518,27315,84,24215896,198272,13.3,1479.3,0.0,1795557445.390841,14.73,51,0,0.000
523,27315,28,28805744,198272,12.8,1425.6,0.0,1795557450.473020,14.07,51,0,0.000
528,27315,74,25582132,198272,12.0,1311.4,0.0,1795557455.542494,13.45,50,0,0.000
533,27315,100,24479772,198272,14.0,1579.3,0.0,1795557460.614328,15.79,51,0,0.000
538,27315,76,26642964,198272,13.1,1464.2,0.0,1795557465.701484,14.67,51,0,0.000
543,27315,81,26035548,198272,12.4,1368.4,0.0,1795557470.779088,13.62,51,0,0.000
548,27315,99,26862984,198272,11.4,1228.8,0.0,1795557475.848537,12.27,50,0,0.000
553,27315,96,27365828,198272,13.2,1470.0,0.0,1795557480.923817,14.58,51,0,0.000
558,27315,36,26193084,198272,12.6,1385.4,0.0,1795557485.998822,14.06,51,0,0.000
564,27315,77,27576644,198272,12.9,1439.1,0.0,1795557491.073599,14.37,51,0,0.000
569,27315,70,22817252,198272,11.2,1213.0,0.0,1795557496.143325,12.30,50,0,0.000
574,27315,24,26007708,198272,14.9,1700.8,0.0,1795557501.223498,17.04,51,0,0.000
579,27315,45,26733764,198272,18.7,1665.9,0.0,1795557506.301159,16.54,51,0,0.000
584,27315,70,24516404,198272,11.3,1075.6,0.0,1795557511.375373,10.97,51,0,0.000
589,27315,51,24100104,198272,14.0,1570.4,0.0,1795557516.438223,15.82,50,0,0.000
594,27315,88,25091776,198272,13.1,1321.5,0.0,1795557521.508315,13.23,51,0,0.000
599,27315,98,25702424,198272,13.5,1503.0,0.0,1795557526.571690,15.00,51,0,0.000
604,27315,100,24287832,198272,11.4,1002.8,0.0,1795557531.655780,10.09,50,0,0.000
609,27315,88,27212628,198272,16.9,1718.2,0.0,1795557536.728440,17.06,51,1,0.119
614,27315,91,25794828,198272,13.5,1513.0,0.0,1795557541.801353,14.99,51,0,0.000
619,27315,96,26896984,198272,12.2,1439.3,0.0,1795557546.871861,14.47,51,1,0.139
624,27315,95,27292692,198272,14.2,1625.8,0.0,1795557551.945999,16.46,50,0,0.000
630,27315,60,27885512,198272,13.0,1541.4,0.0,1795557557.015388,15.37,51,0,0.000
635,27315,80,25505544,198272,12.6,1492.5,0.0,1795557562.089992,15.02,51,0,0.000
640,27315,96,24113284,198272,13.0,1531.7,0.0,1795557567.171520,15.38,51,0,0.000
645,27315,88,26695800,198272,12.8,1517.4,0.0,1795557572.252716,15.13,50,0,0.000
650,27315,77,26557896,198272,10.4,1211.6,0.0,1795557577.322570,12.02,51,0,0.000
655,27315,64,27295928,198272,10.5,1222.6,0.0,1795557582.408239,12.25,51,0,0.000
660,27315,98,23453096,198272,11.8,1385.2,0.0,1795557587.494111,14.01,51,0,0.000
665,27315,95,25842608,198272,13.6,1622.2,0.0,1795557592.573754,16.14,51,1,0.298
670,27315,46,25671952,198272,12.8,1529.6,0.0,1795557597.657352,15.41,50,0,0.000
675,27315,96,27385724,198272,9.8,1125.3,0.0,1795557602.726663,11.22,51,0,0.000
680,27315,99,23323444,198272,12.9,1527.9,0.0,1795557607.794633,15.32,51,0,0.000
685,27315,95,23390468,198272,12.6,1494.3,0.0,1795557612.867339,14.97,50,0,0.000
690,27315,90,26674932,198272,13.6,1627.5,0.0,1795557617.935868,16.25,51,0,0.000
696,27315,91,27062060,198272,13.4,1595.5,0.0,1795557623.005860,15.74,51,0,0.000
701,27315,39,23203400,198272,9.8,1124.6,0.0,1795557628.089468,11.55,51,0,0.000
706,27315,94,26338512,198272,12.8,1524.0,0.0,1795557633.166814,15.17,50,0,0.000
711,27315,47,23882292,198272,11.4,1337.9,0.0,1795557638.247897,13.51,51,0,0.000
716,27315,100,26490508,198272,13.6,1628.8,0.0,1795557643.331463,16.26,51,0,0.000
721,27315,70,26221432,198272,9.5,1091.1,0.0,1795557648.397962,10.91,51,0,0.000
726,27315,93,24181112,198272,12.9,1541.2,0.0,1795557653.473360,15.41,51,1,0.096
731,27315,99,25346948,198272,11.7,1378.5,0.0,1795557658.547911,13.88,50,0,0.000
736,27315,98,21380588,198272,10.6,1233.3,0.0,1795557663.630672,12.26,51,0,0.000
741,27315,94,26419752,198272,14.7,1753.2,0.0,1795557668.707848,17.60,51,0,0.000
746,27315,49,26660472,198272,12.8,1512.6,0.0,1795557673.778773,15.17,51,0,0.000
751,27315,87,27217520,198272,11.4,1343.5,0.0,1795557678.840787,13.36,50,0,0.000
756,27315,37,25389740,198272,13.0,1546.9,0.0,1795557683.918866,15.60,51,0,0.000
761,27315,97,24158036,198272,12.0,1412.8,0.0,1795557688.999950,14.17,51,0,0.000
767,27315,78,29021024,198272,12.0,1407.5,0.0,1795557694.076595,13.90,51,0,0.000
772,27315,72,26239836,198272,11.8,1380.6,0.0,1795557699.155683,13.97,50,0,0.000
777,27315,87,24194204,198272,11.2,1308.5,0.0,1795557704.217038,13.12,51,0,0.000
782,27315,94,23870216,198272,12.4,1465.7,0.0,1795557709.296242,14.70,51,0,0.000
787,27315,62,25203112,198272,12.6,1479.4,0.0,1795557714.370027,14.72,50,0,0.000
792,27315,87,28875748,198272,11.5,1350.1,0.0,1795557719.435619,13.39,51,0,0.000
797,27315,40,25931756,198272,13.1,1507.3,0.0,1795557724.525511,15.30,51,0,0.000
802,27315,99,24298348,198272,12.6,1468.9,0.0,1795557729.616793,14.65,51,0,0.000
807,27315,76,28552960,198272,13.0,1536.0,0.0,1795557734.690677,15.45,51,0,0.000
812,27315,90,26017500,198272,11.0,1290.1,0.0,1795557739.769255,12.93,50,0,0.000
817,27315,94,25224072,198272,10.4,1195.5,0.0,1795557744.851763,11.79,51,0,0.000
822,27315,100,27039272,198272,16.5,1999.6,0.0,1795557749.936607,19.88,51,0,0.000
828,27315,76,27345732,198272,10.4,1219.2,0.2,1795557755.007376,12.13,51,0,0.000
833,27315,69,25936704,198272,12.0,1408.3,0.0,1795557760.079120,14.38,51,1,0.080
838,27315,98,24812872,198272,12.0,1419.7,0.0,1795557765.142696,14.26,50,0,0.000
843,27315,100,24732984,198272,13.0,1560.9,0.0,1795557770.219832,15.55,51,0,0.000
848,27315,47,27046988,198272,11.3,1333.4,0.0,1795557775.287739,13.42,51,0,0.000
853,27315,86,25432028,198272,11.9,1394.7,0.0,1795557780.362056,13.99,50,0,0.000
858,27315,100,24894344,198272,12.9,1524.7,0.0,1795557785.434640,15.29,51,0,0.000
863,27315,22,27129180,198272,10.3,1199.2,0.0,1795557790.505585,11.95,51,1,0.418
868,27315,84,29502996,198272,12.5,1483.0,0.0,1795557795.571623,14.54,51,0,0.000
873,27315,100,24855240,198272,13.3,1590.1,0.0,1795557800.651865,16.17,50,0,0.000
878,27315,89,26645436,198272,11.6,1366.0,0.0,1795557805.722690,13.73,51,0,0.000
883,27315,89,24582828,198272,11.9,1402.2,0.0,1795557810.796966,14.07,51,0,0.000
888,27315,98,24952696,198272,13.1,1548.1,0.0,1795557815.873028,15.50,51,0,0.000
893,27315,98,26575404,198272,12.5,1478.3,0.0,1795557820.949625,14.82,50,0,0.000
899,27315,90,25842820,198272,12.6,1483.0,0.0,1795557826.022838,14.82,51,0,0.000
904,27315,91,24928272,198272,10.6,1240.6,0.0,1795557831.098777,12.46,51,0,0.000
909,27315,71,24935896,198272,13.1,1559.4,0.0,1795557836.183225,15.63,51,0,0.000
914,27315,67,26573696,198272,14.3,1697.4,0.0,1795557841.255180,16.74,50,0,0.000
919,27315,98,25809080,198272,11.0,1293.1,0.0,1795557846.336323,13.19,51,1,0.012
924,27315,83,25114560,198272,10.8,1256.2,0.0,1795557851.408726,12.59,51,0,0.000
929,27315,85,29339200,198272,10.5,1225.0,0.0,1795557856.487095,12.26,51,0,0.000
934,27315,25,26753888,198272,13.0,1538.6,0.0,1795557861.561030,15.26,50,0,0.000
939,27315,98,27259604,198272,13.7,1618.5,0.0,1795557866.644223,16.34,51,0,0.000
944,27315,84,23799120,198272,11.1,1300.8,0.0,1795557871.714955,12.98,51,0,0.000
949,27315,100,25533164,198272,16.5,2000.2,0.0,1795557876.796597,19.96,51,1,0.101
954,27315,85,29746752,198272,13.0,1543.6,0.0,1795557881.877918,15.57,51,0,0.000
959,27315,57,23670684,198272,11.2,1321.3,0.0,1795557886.945513,13.25,50,0,0.000
965,27315,33,24833368,198272,8.8,998.8,0.0,1795557892.026782,9.99,51,0,0.000
970,27315,34,24362084,198272,12.6,1444.2,0.0,1795557897.107904,14.47,51,1,0.061
975,27315,84,24715960,198272,14.6,1725.1,0.0,1795557902.177738,17.27,51,0,0.000
980,27315,20,25565268,198272,18.7,1438.9,0.0,1795557907.261011,14.35,50,0,0.000
985,27315,37,27263352,198272,13.4,1557.7,0.0,1795557912.332461,15.49,51,0,0.000
990,27315,100,25928384,198272,11.2,1289.5,0.0,1795557917.403295,12.88,51,0,0.000
995,27315,92,22888652,198272,12.4,1338.7,0.0,1795557922.481611,13.54,51,1,0.004
1000,27315,97,25949440,198272,14.2,1564.1,0.0,1795557927.556462,15.60,50,0,0.000
1005,27315,61,28716924,198272,12.4,1357.9,0.0,1795557932.641277,13.46,51,0,0.000
1010,27315,100,27941128,198272,11.9,1281.9,0.0,1795557937.719643,13.00,51,0,0.000
1015,27315,88,26067084,198272,13.7,1535.8,0.0,1795557942.793038,15.29,51,0,0.000
1020,27315,86,26124104,198272,12.2,1335.5,0.0,1795557947.868633,13.31,50,0,0.000
1025,27315,94,26473920,198272,15.7,1784.1,0.0,1795557952.950047,18.07,51,0,0.000
1031,27315,93,26878840,198272,10.9,1172.8,0.0,1795557958.029364,11.69,51,0,0.000
1036,27315,54,25313212,198272,12.2,1343.6,0.0,1795557963.096201,13.41,51,0,0.000
1041,27315,33,25272256,198272,12.6,1395.9,0.0,1795557968.168391,14.12,50,0,0.000
1046,27315,78,23673516,198272,13.4,1498.8,0.0,1795557973.251998,14.97,51,0,0.000
1051,27315,98,24168556,198272,11.7,1279.5,0.0,1795557978.326174,12.84,51,0,0.000
1056,27315,92,27474232,198272,14.1,1288.1,0.0,1795557983.407904,12.78,51,0,0.000
1061,27315,39,26660376,198272,14.0,1565.7,0.0,1795557988.494413,15.70,51,0,0.000
1066,27315,99,24695344,198272,15.9,1586.0,0.0,1795557993.568257,15.91,50,0,0.000
1071,27315,100,28855036,198272,15.3,1628.8,0.0,1795557998.651413,15.97,51,1,0.012
1076,27315,90,28755748,198272,15.5,1409.5,0.0,1795558003.723281,14.36,51,2,0.339
1081,27315,98,22855524,198272,15.9,1497.4,0.0,1795558008.796927,14.93,51,1,0.002
1086,27315,100,26786964,198272,15.3,1598.0,0.0,1795558013.864121,15.77,50,0,0.000
1091,27315,37,26728468,198272,15.5,1443.6,0.0,1795558018.949472,14.52,51,0,0.000
1097,27315,98,24540948,198272,16.2,1552.4,0.0,1795558024.029446,15.69,51,1,0.171
1102,27315,83,25840332,198272,14.8,1367.3,0.0,1795558029.116942,13.63,51,0,0.000
1107,27315,96,23982024,198272,14.7,1356.4,0.0,1795558034.195267,13.76,51,0,0.000
1112,27315,87,26013800,198272,16.4,1572.8,0.0,1795558039.271208,15.59,51,0,0.000
1117,27315,25,24460608,198272,16.7,1608.9,0.0,1795558044.342473,16.10,50,0,0.000
1122,27315,80,27270428,198272,14.3,1295.9,0.0,1795558049.418125,13.03,51,0,0.000
1127,27315,96,29104216,198272,15.5,1462.2,0.0,1795558054.501309,14.49,51,0,0.000
1132,27315,30,27290924,198272,14.4,1320.6,0.0,1795558059.574351,13.49,51,0,0.000
1137,27315,34,26326348,198272,15.4,1448.5,0.0,1795558064.643541,14.44,50,1,0.028
1142,27315,91,27265488,198272,16.3,1536.2,0.0,1795558069.713533,15.26,51,0,0.000
1147,27315,44,26551672,198272,15.3,1429.6,0.0,1795558074.784822,14.42,51,0,0.000
1152,27315,29,22609700,198272,15.6,1474.2,0.0,1795558079.857609,14.87,50,0,0.000
1157,27315,55,26096292,198272,15.8,1497.0,0.0,1795558084.940429,14.89,51,0,0.000
1163,27315,45,27677524,198272,15.3,1426.4,0.0,1795558090.014686,14.32,51,0,0.000
1168,27315,24,28232468,198272,14.4,1318.9,0.0,1795558095.088968,13.17,51,0,0.000
1173,27315,41,25033244,198272,15.3,1435.6,0.0,1795558100.153810,14.48,50,0,0.000
1178,27315,96,24842988,198272,16.5,1604.3,0.0,1795558105.220609,16.09,51,0,0.000
1183,27315,57,26829632,198272,14.4,1321.3,0.0,1795558110.294495,13.19,51,0,0.000
1188,27315,86,25431712,198272,13.9,1253.6,0.0,1795558115.375687,12.54,51,0,0.000
1193,27315,97,25939600,198272,16.6,1630.6,0.0,1795558120.447214,16.03,50,0,0.000
1198,27315,83,24868900,198272,12.9,1438.5,0.0,1795558125.532895,14.73,51,0,0.000
1203,27315,79,25819372,198272,15.0,1578.9,0.0,1795558130.609339,15.51,51,0,0.000
1208,27315,41,26356692,198272,14.8,1482.3,0.0,1795558135.695604,14.96,51,0,0.000
1213,27315,99,25009152,198272,14.4,1383.8,0.0,1795558140.776705,14.08,51,0,0.000
1218,27315,90,23895384,198272,11.4,1235.9,0.0,1795558145.853925,12.39,50,0,0.000
1223,27315,98,25122144,198272,10.3,1204.7,0.0,1795558150.932320,11.97,51,0,0.000
1229,27315,94,25341052,198272,11.8,1397.0,0.0,1795558156.011213,13.91,51,0,0.000
1234,27315,89,22819272,198272,10.7,1245.9,0.0,1795558161.082790,12.57,51,0,0.000
1239,27315,29,25423340,198272,13.6,1615.2,0.0,1795558166.168981,16.11,51,0,0.000
1244,27315,92,24825280,198272,10.3,1208.7,0.0,1795558171.242072,12.22,50,0,0.000
1249,27315,24,25501136,198272,12.1,1422.9,0.0,1795558176.318799,14.11,51,0,0.000
1254,27315,94,25583784,198272,11.8,1376.1,0.0,1795558181.388935,13.88,51,0,0.000
1259,27315,62,27909412,198272,11.8,1379.5,0.0,1795558186.469354,13.66,51,0,0.000
1264,27315,89,23042108,198272,11.5,1342.0,0.0,1795558191.541427,13.44,50,0,0.000
1269,27315,29,28791192,198272,10.1,1156.6,0.0,1795558196.615892,11.46,51,0,0.000
1274,27315,76,24938636,198272,12.1,1425.8,0.0,1795558201.702551,14.46,51,0,0.000
1279,27315,95,26283460,198272,11.8,1373.4,0.0,1795558206.782475,13.86,51,0,0.000
1284,27315,99,26084436,198272,13.1,1557.8,0.0,1795558211.854087,15.64,50,0,0.000
1289,27315,83,27457576,198272,13.1,1563.4,0.0,1795558216.933619,15.58,51,0,0.000
1295,27315,100,23037720,198272,9.5,1105.3,0.0,1795558222.002077,11.08,51,0,0.000
1300,27315,91,25126144,198272,9.8,1129.4,0.0,1795558227.068408,11.33,50,0,0.000
1305,27315,85,24360112,198272,13.0,1539.8,0.0,1795558232.144724,15.37,51,0,0.000
1310,27315,91,26323224,198272,12.5,1486.8,0.0,1795558237.220087,14.74,51,0,0.000
1315,27315,32,24630088,198272,11.8,1355.2,0.0,1795558242.297682,13.65,51,0,0.000
1320,27315,77,25935088,198272,14.1,1641.5,0.0,1795558247.380771,16.38,51,0,0.000
1325,27315,80,25816520,198272,10.7,1242.9,0.0,1795558252.462377,12.59,50,0,0.000
1330,27315,79,25419872,198272,12.6,1502.2,0.0,1795558257.543213,14.92,51,0,0.000
1335,27315,84,27913648,198272,12.5,1478.1,0.0,1795558262.620693,14.87,51,0,0.000
1340,27315,30,24404492,198272,10.1,1169.4,0.0,1795558267.698195,11.69,51,0,0.000
1345,27315,100,24710252,198272,12.4,1459.1,0.0,1795558272.774391,14.49,51,1,0.027
1350,27315,93,22475240,198272,9.0,1030.0,0.0,1795558277.855257,10.46,50,0,0.000
1355,27315,97,28129676,198272,13.4,1593.5,0.0,1795558282.942197,15.91,51,0,0.000
1361,27315,97,27073352,198272,12.1,1429.1,0.0,1795558288.014070,14.29,51,0,0.000
1366,27315,25,26014236,198272,11.8,1393.1,0.0,1795558293.097993,13.92,51,0,0.000
1371,27315,38,22541684,198272,10.3,1199.8,0.0,1795558298.173617,12.07,51,0,0.000
1376,27315,97,27733260,198272,11.7,1359.4,0.0,1795558303.249895,13.42,50,0,0.000
1381,27315,46,24585576,198272,11.0,1289.2,0.0,1795558308.330492,13.02,51,1,0.091
1386,27315,34,23930104,198272,11.8,1396.7,0.0,1795558313.411751,13.96,51,0,0.000
1391,27315,94,26340548,198272,12.7,1492.7,0.0,1795558318.493479,15.02,51,0,0.000
1396,27315,83,23700328,198272,10.1,1173.6,0.0,1795558323.574576,11.87,51,0,0.000
1401,27315,62,24841540,198272,12.2,1442.7,0.0,1795558328.652279,14.47,50,0,0.000
1406,27315,93,25197588,198272,12.0,1413.0,0.0,1795558333.724608,14.15,51,0,0.000
1411,27315,42,24585024,198272,11.8,1388.8,0.0,1795558338.802643,13.91,51,0,0.000
1416,27315,87,24854576,198272,11.9,1407.3,0.0,1795558343.877575,14.08,51,0,0.000
1421,27315,30,27124920,198272,11.7,1383.6,0.0,1795558348.953263,13.65,50,0,0.000
1427,27315,91,23019396,198272,8.3,941.1,0.0,1795558354.028762,9.62,51,0,0.000
1432,27315,98,25877852,198272,14.7,1773.9,0.0,1795558359.105643,17.72,51,0,0.000
1437,27315,82,28019488,198272,10.7,1246.3,0.0,1795558364.179987,12.30,51,0,0.000
1442,27315,71,24867452,198272,12.7,1491.7,0.0,1795558369.256442,15.07,50,0,0.000
1447,27315,68,25916168,198272,11.0,1271.5,0.0,1795558374.336713,12.81,51,0,0.000
1452,27315,63,23731056,198272,11.9,1397.2,0.0,1795558379.419533,14.01,51,0,0.000
1457,27315,39,25816868,198272,11.8,1389.5,0.0,1795558384.483422,13.90,51,0,0.000
1462,27315,38,26304680,198272,11.0,1285.2,0.0,1795558389.557048,12.46,50,0,0.000
1467,27315,56,25390496,198272,11.3,1322.0,0.0,1795558394.642872,13.63,51,0,0.000
1472,27315,88,26503588,198272,11.9,1392.7,0.0,1795558399.724178,13.94,51,0,0.000
1477,27315,66,25144756,198272,13.8,1558.7,0.0,1795558404.811280,15.31,51,0,0.000
1482,27315,98,25131004,198272,12.3,1351.4,0.0,1795558409.891896,13.89,51,0,0.000
1487,27315,82,26779528,198272,12.7,1402.0,0.0,1795558414.977234,13.88,51,1,0.027
1493,27315,38,27142364,198272,13.0,1398.0,0.0,1795558420.057510,13.94,50,0,0.000
1498,27315,86,25178936,198272,11.9,1298.2,0.0,1795558425.139515,13.01,51,0,0.000
1503,27315,48,23226472,198272,9.7,1022.0,0.0,1795558430.228050,10.42,51,0,0.000
1508,27315,43,25152972,198272,13.9,1559.6,0.0,1795558435.302788,15.38,51,0,0.000
1513,27315,5,26254768,198272,16.7,1565.9,0.0,1795558440.370455,15.86,51,0,0.000
1518,27315,91,24073920,198272,13.8,1381.5,0.0,1795558445.446453,13.85,50,0,0.000
1523,27315,98,28289632,198272,12.7,1285.4,0.0,1795558450.525426,12.52,51,1,0.224
1528,27315,77,22798076,198272,13.7,1197.2,0.0,1795558455.603772,12.30,51,0,0.000
1533,27315,52,26936880,198272,15.9,1505.3,0.0,1795558460.674727,14.86,51,0,0.000
1538,27315,90,23846792,198272,11.6,1173.4,0.0,1795558465.744866,11.86,50,0,0.000
1543,27315,89,23391752,198272,12.5,1385.2,0.0,1795558470.823914,13.91,51,0,0.000
1548,27315,83,26071932,198272,12.9,1425.5,0.0,1795558475.894515,14.28,51,0,0.000
1553,27315,83,26668996,198272,13.0,1436.4,0.0,1795558480.969286,14.08,51,0,0.000
1559,27315,98,24511776,198272,12.9,1358.1,0.0,1795558486.056983,13.77,50,0,0.000
1564,27315,91,26646468,198272,13.6,1404.1,0.0,1795558491.136708,14.24,51,0,0.000
1569,27315,96,24435184,198272,12.5,1245.8,0.0,1795558496.218424,12.37,51,0,0.000
1574,27315,90,22392188,198272,12.1,1319.3,0.0,1795558501.289177,13.30,51,0,0.000
1579,27315,99,27245440,198272,15.0,1454.4,0.0,1795558506.372121,14.53,51,0,0.000
1584,27315,84,23720860,198272,13.6,1351.9,0.0,1795558511.450912,13.50,50,0,0.000
1589,27315,97,26218696,198272,14.4,1571.9,0.0,1795558516.527790,15.73,51,0,0.000
1594,27315,82,25256500,198272,9.6,1101.8,0.0,1795558521.598421,11.01,51,0,0.000
1599,27315,32,25440172,198272,13.7,1627.2,0.0,1795558526.668644,16.07,50,0,0.000
1604,27315,45,23712476,198272,10.1,1165.7,0.0,1795558531.748631,11.90,51,0,0.000
1609,27315,98,24558068,198272,11.3,1327.0,0.0,1795558536.830380,13.34,51,0,0.000
1614,27315,100,26379160,198272,11.7,1365.9,0.0,1795558541.912574,13.57,51,0,0.000
1619,27315,86,25181236,198272,12.2,1425.2,0.2,1795558546.987533,14.21,51,0,0.000
1625,27315,85,26910820,198272,10.3,1193.1,0.0,1795558552.050610,11.93,50,0,0.000
1630,27315,43,24581140,198272,12.4,1468.0,0.0,1795558557.129012,14.80,51,0,0.000
1635,27315,100,24970876,198272,11.1,1293.3,0.0,1795558562.204810,12.99,51,0,0.000
1640,27315,68,23502188,198272,10.9,1264.8,0.0,1795558567.282181,12.71,51,0,0.000
1645,27315,99,24815692,198272,12.7,1515.9,0.0,1795558572.366011,15.09,50,0,0.000
1650,27315,66,25368848,198272,12.4,1452.5,0.0,1795558577.439170,14.58,51,0,0.000
1655,27315,96,25903244,198272,13.0,1538.8,0.0,1795558582.516310,15.48,51,0,0.000
1660,27315,96,25643068,198272,8.2,933.9,0.0,1795558587.594888,9.33,51,0,0.000
1665,27315,99,23304276,198272,12.5,1438.6,0.0,1795558592.684791,14.44,51,0,0.000
1670,27315,91,24224148,198272,14.0,1674.6,0.0,1795558597.765326,16.76,50,0,0.000
1675,27315,89,25254624,198272,11.5,1350.7,0.0,1795558602.854246,13.54,51,0,0.000
1680,27315,90,25040500,198272,9.0,1032.1,0.0,1795558607.934209,9.98,51,0,0.000
1686,27315,87,23866572,198272,11.8,1381.4,0.0,1795558613.015735,14.17,51,0,0.000
1691,27315,85,25353120,198272,12.4,1467.3,0.0,1795558618.087116,14.74,51,0,0.000
1696,27315,98,25400204,198272,12.6,1497.8,0.0,1795558623.160292,14.97,50,0,0.000
1701,27315,77,26260712,198272,12.2,1442.2,0.0,1795558628.237866,14.28,51,0,0.000
1706,27315,92,26866232,198272,11.6,1369.4,0.0,1795558633.310920,13.86,51,0,0.000
1711,27315,87,25772440,198272,10.4,1212.1,0.0,1795558638.375964,12.14,51,0,0.000
1716,27315,88,26305728,198272,12.7,1511.4,0.0,1795558643.452796,15.15,50,0,0.000
1721,27315,38,23432088,198272,10.1,1172.6,0.0,1795558648.524807,11.75,51,0,0.000
1726,27315,100,21973820,198272,11.2,1309.1,0.0,1795558653.605786,13.10,51,0,0.000
1731,27315,99,21610652,198272,11.8,1362.9,0.0,1795558658.676633,13.65,51,0,0.000
1736,27315,91,27950176,198272,10.6,1235.0,0.0,1795558663.753875,12.38,50,1,0.168
1741,27315,74,26157124,198272,13.1,1550.5,0.0,1795558668.826890,15.54,51,0,0.000
1746,27315,87,27540344,198272,12.3,1438.6,0.0,1795558673.899241,14.15,51,0,0.000
1751,27315,86,23699076,198272,10.5,1221.7,0.0,1795558678.989556,12.52,51,0,0.000
1757,27315,99,25527776,198272,11.3,1330.0,0.0,1795558684.054794,13.32,50,0,0.000
1762,27315,97,24474252,198272,11.6,1367.3,0.0,1795558689.139918,13.68,51,0,0.000
1767,27315,54,25901936,198272,11.5,1344.7,0.0,1795558694.205854,13.47,51,0,0.000
1772,27315,39,24436300,198272,9.8,1138.3,0.0,1795558699.271762,11.10,51,0,0.000
1777,27315,68,24834420,198272,12.3,1457.3,0.0,1795558704.351021,14.65,50,0,0.000
1782,27315,67,26507320,198272,12.4,1461.3,0.0,1795558709.427622,14.84,51,0,0.000
1787,27315,93,23644604,198272,9.9,1136.3,0.0,1795558714.498753,11.41,51,0,0.000
1792,27315,86,23241348,198272,12.3,1469.2,0.0,1795558719.575635,14.52,51,0,0.000
1797,27315,79,24634268,198272,12.7,1500.6,0.0,1795558724.648773,15.18,50,0,0.000
1802,27315,77,25829028,198272,11.4,1348.4,0.0,1795558729.734303,13.27,51,0,0.000
1807,27315,48,24307644,198272,12.8,1516.9,0.0,1795558734.822863,15.39,51,0,0.000
1812,27315,81,26309764,198272,8.9,1017.9,0.0,1795558739.894761,9.96,51,0,0.000
1817,27315,100,23527444,198272,13.2,1571.3,0.0,1795558744.979371,16.02,51,0,0.000
1823,27315,97,26873820,198272,12.9,1533.1,0.0,1795558750.070882,15.32,51,1,0.082
1828,27315,75,25937132,198272,11.5,1352.6,0.0,1795558755.150524,13.45,50,0,0.000
1833,27315,100,25616396,198272,10.4,1204.9,0.0,1795558760.235743,11.83,51,0,0.000
1838,27315,88,23703184,198272,11.9,1350.7,0.0,1795558765.315343,13.86,51,0,0.000
1843,27315,100,23552816,198272,11.9,1402.2,0.0,1795558770.401764,14.06,51,0,0.000
1848,27315,78,26424492,198272,11.4,1334.1,0.0,1795558775.482411,13.18,51,0,0.000
1853,27315,68,23548428,198272,11.0,1284.0,0.0,1795558780.559982,13.05,50,0,0.000
1858,27315,29,26132792,198272,13.4,1578.7,0.0,1795558785.637042,15.76,51,0,0.000
1863,27315,85,26440932,198272,11.5,1360.3,0.0,1795558790.703965,13.27,51,0,0.000
1868,27315,6,26086252,198272,12.3,1449.3,0.0,1795558795.779755,14.89,51,0,0.000
1873,27315,40,24436036,198272,11.0,1295.7,0.0,1795558800.848946,12.94,50,0,0.000
1878,27315,100,23257452,198272,12.9,1521.7,0.0,1795558805.912974,15.24,51,1,0.044
1883,27315,83,23296156,198272,11.0,1291.9,0.0,1795558810.992344,12.71,51,0,0.000
1889,27315,93,24846748,198272,11.9,1402.0,0.0,1795558816.065041,14.26,50,0,0.000
1894,27315,90,24684052,198272,11.2,1316.7,0.0,1795558821.148045,13.20,51,0,0.000
1899,27315,83,26932392,198272,11.6,1370.4,0.0,1795558826.229549,13.67,51,0,0.000
1904,27315,51,23951992,198272,10.4,1218.2,0.0,1795558831.297877,12.15,51,0,0.000
1909,27315,65,27312560,198272,13.3,1577.9,0.0,1795558836.377070,15.69,51,0,0.000
1914,27315,33,25674984,198272,10.4,1210.1,0.0,1795558841.451289,12.19,50,0,0.000
1919,27315,85,27085364,198272,11.9,1400.4,0.0,1795558846.529109,14.03,51,0,0.000
1924,27315,87,27828492,198272,11.1,1299.4,0.0,1795558851.604661,13.09,51,0,0.000
1929,27315,100,24429808,198272,11.1,1310.8,0.0,1795558856.683558,12.90,51,0,0.000
1934,27315,100,23820060,198272,12.7,1504.9,0.0,1795558861.755617,15.32,50,0,0.000
1939,27315,94,27153528,198272,12.2,1453.6,0.0,1795558866.817863,14.51,51,0,0.000
1944,27315,98,24721804,198272,10.7,1260.0,0.0,1795558871.896315,12.59,51,0,0.000
1949,27315,98,24608368,198272,11.9,1399.4,0.0,1795558876.969604,14.03,51,0,0.000
1955,27315,84,25716776,198272,12.5,1474.0,0.0,1795558882.052992,14.78,50,0,0.000
1960,27315,96,23980428,198272,9.6,1096.2,0.0,1795558887.122086,10.96,51,0,0.000
1965,27315,91,27785972,198272,12.8,1394.1,0.0,1795558892.195507,13.80,51,0,0.000
1970,27315,99,24863056,198272,11.6,1257.9,0.0,1795558897.280457,12.79,51,0,0.000
1975,27315,97,26254756,198272,13.3,1472.4,0.0,1795558902.359803,14.74,50,0,0.000
1980,27315,36,25892504,198272,12.0,1324.3,0.0,1795558907.439536,13.24,51,0,0.000
1985,27315,99,25103820,198272,14.3,1603.3,0.0,1795558912.518202,16.11,51,0,0.000
1990,27315,98,23518288,198272,8.8,896.7,0.0,1795558917.600880,8.95,51,0,0.000
1995,27315,93,22070140,198272,12.6,1398.8,0.0,1795558922.682475,13.90,51,0,0.000
2000,27315,77,24363120,198272,12.9,1427.9,0.0,1795558927.750773,14.30,50,0,0.000
2005,27315,91,26358132,198272,14.4,1617.8,0.0,1795558932.823529,16.31,51,0,0.000
2010,27315,80,26399012,198272,12.5,1318.1,0.0,1795558937.893765,13.18,51,0,0.000
2015,27315,81,25850156,198272,13.6,1522.5,0.0,1795558942.973883,15.24,51,0,0.000
2021,27315,80,25821752,198272,9.8,1031.3,0.0,1795558948.051552,10.31,50,0,0.000
2026,27315,40,25044896,198272,17.4,1529.2,0.0,1795558953.135282,15.30,51,0,0.000
2031,27315,38,26782120,198272,14.5,1535.2,0.0,1795558958.201766,15.01,51,0,0.000
2036,27315,95,26395404,198272,12.2,1339.6,0.0,1795558963.285560,13.66,51,0,0.000
2041,27315,90,25213344,198272,13.6,1257.0,0.0,1795558968.366113,12.39,50,0,0.000
2046,27315,96,24014972,198272,11.1,1075.5,0.0,1795558973.436557,11.02,51,0,0.000
2051,27315,100,24918920,198272,17.1,1619.3,0.0,1795558978.510443,16.22,51,0,0.000
2056,27315,96,24884684,198272,14.4,1500.4,0.0,1795558983.588328,15.02,51,0,0.000
2061,27315,77,26344136,198272,14.8,1374.2,0.0,1795558988.669171,13.73,51,0,0.000
2066,27315,36,24803136,198272,13.5,1212.8,0.0,1795558993.748498,12.05,50,0,0.000
2071,27315,97,24856852,198272,15.1,1542.9,0.0,1795558998.834639,15.24,51,1,0.019
2076,27315,85,27002032,198272,15.9,1343.6,0.0,1795559003.912709,13.77,51,0,0.000
2081,27315,100,24808144,198272,13.6,1214.8,0.2,1795559008.986463,12.02,51,0,0.000
2087,27315,91,24210336,198272,14.9,1378.4,0.0,1795559014.068798,13.87,50,0,0.000
2092,27315,96,23999508,198272,15.4,1444.2,0.0,1795559019.152003,14.57,51,1,0.275
2097,27315,89,23886808,198272,15.9,1499.4,0.0,1795559024.224672,15.04,51,0,0.000
2102,27315,98,25985716,198272,14.1,1517.0,0.0,1795559029.303758,15.00,51,0,0.000
2107,27315,97,26519872,198272,14.4,1506.3,0.0,1795559034.385610,15.04,51,0,0.000
2112,27315,81,25993860,198272,11.1,1188.0,0.0,1795559039.473731,11.90,51,0,0.000
2117,27315,35,22791364,198272,11.8,1087.4,0.0,1795559044.553236,11.06,50,0,0.000
2122,27315,80,26535316,198272,15.2,1523.1,0.0,1795559049.634400,15.22,51,1,0.006
2127,27315,100,25103696,198272,13.5,1394.3,0.0,1795559054.694272,13.99,51,0,0.000
2132,27315,78,25856524,198272,11.2,1316.8,0.0,1795559059.767519,13.01,50,0,0.000
2137,27315,84,22110756,198272,11.5,1355.6,0.0,1795559064.843771,13.77,51,0,0.000
2142,27315,57,21232628,198272,6.8,759.7,0.0,1795559069.914633,7.60,51,0,0.000
2147,27315,81,21100532,198272,6.5,714.0,0.0,1795559074.987458,7.14,51,0,0.000
2153,27315,100,21232840,198272,6.9,775.0,0.0,1795559080.075586,7.75,51,0,0.000
2158,27315,79,21224592,198272,6.6,736.8,0.0,1795559085.166013,7.44,50,0,0.000
2163,27315,97,20740352,198272,6.7,741.6,0.0,1795559090.252492,7.43,51,0,0.000
2168,27315,95,20883848,198272,6.7,740.0,0.0,1795559095.338191,7.47,51,0,0.000
2173,27315,100,24598516,198272,8.4,957.0,0.0,1795559100.419478,9.61,51,0,0.000
2178,27315,97,27564660,198272,12.3,1462.8,0.0,1795559105.493180,14.61,51,0,0.000
2183,27315,90,28474488,198272,13.9,1616.4,0.0,1795559110.568751,15.93,51,0,0.000
2188,27315,77,26916012,198272,13.8,1651.5,0.0,1795559115.643939,16.61,50,0,0.000
2193,27315,95,26306876,198272,13.8,1656.9,0.0,1795559120.720241,16.62,51,0,0.000
2198,27315,68,27925872,198272,14.4,1729.8,0.0,1795559125.803464,17.42,51,0,0.000
2203,27315,59,27113724,198272,13.0,1562.1,0.0,1795559130.875738,15.59,51,0,0.000
2208,27315,93,25925692,198272,14.6,1764.7,0.0,1795559135.955052,17.70,50,0,0.000
2214,27315,100,26991156,198272,14.2,1714.2,0.0,1795559141.034737,17.17,51,1,0.302
2219,27315,100,27636732,198272,12.3,1467.3,0.0,1795559146.119626,14.46,51,0,0.000
2224,27315,47,27264504,198272,13.2,1582.2,0.0,1795559151.204580,16.05,51,0,0.000
2229,27315,85,27025144,198272,13.4,1606.7,0.0,1795559156.279391,16.07,51,1,0.083
2234,27315,95,27757348,198272,13.9,1668.8,0.0,1795559161.358391,16.64,50,0,0.000
2239,27315,89,26990504,198272,13.3,1598.4,0.0,1795559166.444752,15.99,51,1,0.060
2244,27315,84,25694692,198272,13.9,1658.1,0.0,1795559171.538871,16.62,51,0,0.000
2249,27315,86,28377404,198272,13.4,1606.9,0.0,1795559176.613654,16.11,51,0,0.000
2254,27315,99,26368524,198272,10.9,1283.4,0.0,1795559181.693275,12.80,51,0,0.000
2259,27315,92,24717040,198272,12.0,1426.6,0.0,1795559186.769081,14.16,51,0,0.000
2264,27315,97,25188720,198272,13.0,1545.5,0.0,1795559191.855447,15.46,50,0,0.000
2269,27315,33,23606240,198272,12.3,1468.8,0.0,1795559196.935803,14.72,51,0,0.000
2275,27315,90,26180400,198272,12.5,1490.3,0.0,1795559202.010700,14.76,51,0,0.000
2280,27315,47,26772000,198272,11.6,1383.6,0.0,1795559207.094289,14.01,51,0,0.000
2285,27315,91,25080184,198272,11.1,1318.7,0.0,1795559212.171018,13.07,51,0,0.000
2290,27315,78,25329244,198272,12.1,1439.1,0.0,1795559217.257025,14.34,50,0,0.000
2295,27315,100,23359216,198272,12.0,1427.0,0.0,1795559222.336967,14.56,51,0,0.000
2300,27315,88,25514500,198272,13.0,1555.5,0.0,1795559227.402063,15.35,51,0,0.000
2305,27315,53,24991736,198272,9.8,1153.3,0.0,1795559232.483691,11.60,51,0,0.000
2310,27315,70,24484684,198272,12.2,1453.0,0.0,1795559237.559572,14.51,50,0,0.000
2315,27315,90,25361120,198272,12.3,1463.0,0.0,1795559242.639647,14.80,51,0,0.000
2320,27315,37,25941096,198272,10.8,1267.7,0.0,1795559247.725986,12.55,51,0,0.000
2325,27315,79,25521148,198272,11.9,1420.3,0.0,1795559252.808232,14.25,51,0,0.000
2330,27315,28,26592004,198272,12.0,1407.9,0.0,1795559257.891706,14.10,51,0,0.000
2335,27315,100,24933812,198272,11.7,1388.6,0.0,1795559262.966060,13.94,50,0,0.000
2341,27315,99,25259132,198272,12.0,1407.3,0.0,1795559268.045761,14.26,51,0,0.000
2346,27315,58,24643440,198272,12.2,1432.1,0.0,1795559273.128264,14.43,51,0,0.000
2351,27315,85,25599720,198272,10.7,1254.8,0.0,1795559278.194362,12.34,51,0,0.000
2356,27315,84,25381656,198272,11.7,1338.5,0.0,1795559283.278234,13.71,51,0,0.000
2361,27315,100,25289684,198272,11.2,1292.7,0.0,1795559288.350904,12.89,50,0,0.000
2366,27315,68,26283236,198272,10.9,1274.4,0.0,1795559293.432089,12.80,51,0,0.000
2371,27315,79,25633996,198272,10.3,1203.9,0.0,1795559298.503771,11.85,51,0,0.000
2376,27315,58,27069368,198272,9.5,1101.2,0.0,1795559303.589001,11.00,51,0,0.000
2381,27315,81,24012084,198272,9.2,1035.6,0.0,1795559308.669031,10.75,50,0,0.000
2386,27315,100,22941908,198272,10.0,1127.9,0.0,1795559313.735804,11.54,51,0,0.000
2391,27315,91,23970040,198272,12.0,1391.3,0.0,1795559318.814654,14.16,51,0,0.000
2396,27315,99,27478316,198272,11.6,1321.7,0.0,1795559323.887864,13.40,51,0,0.000
2401,27315,86,30242788,198272,8.6,969.2,0.0,1795559328.958570,9.98,50,0,0.000
2407,27315,84,29889292,198272,10.9,1284.6,0.0,1795559334.029393,12.64,51,0,0.000
2412,27315,62,25566704,198272,7.4,838.7,0.0,1795559339.102764,8.59,51,0,0.000
2417,27315,99,27859536,198272,7.1,730.0,0.0,1795559344.177983,7.37,51,0,0.000
2422,27315,100,29890360,198272,7.5,747.2,0.0,1795559349.264621,7.46,50,0,0.000
2427,27315,95,31557060,198272,7.4,733.5,0.0,1795559354.340223,7.32,51,0,0.000
2432,27315,87,23684524,198272,6.3,585.4,0.0,1795559359.417646,5.87,51,0,0.000
2437,27315,81,23490280,198272,6.4,583.0,0.0,1795559364.498757,5.84,51,0,0.000
2442,27315,77,23173496,198272,6.1,557.1,0.0,1795559369.586169,5.61,51,0,0.000
2447,27315,89,23093800,198272,13.8,567.8,0.0,1795559374.667933,5.68,50,0,0.000
2452,27315,92,22550444,198272,5.7,498.4,0.0,1795559379.742205,5.00,51,0,0.000
2457,27315,89,22270476,198272,7.9,537.9,0.0,1795559384.815996,5.41,51,0,0.000
2462,27315,92,22066180,198272,6.5,513.2,0.0,1795559389.898658,5.14,51,0,0.000
2467,27315,98,21738216,198272,8.9,557.7,0.0,1795559394.978645,5.61,51,0,0.000
2473,27315,55,21387720,198272,8.4,541.8,0.0,1795559400.048936,5.39,50,0,0.000
2478,27315,100,21223332,198272,6.7,532.2,0.0,1795559405.124727,5.37,51,0,0.000
2483,27315,100,21035340,198272,6.2,570.6,0.0,1795559410.192938,5.67,51,0,0.000
2488,27315,99,20697160,198272,6.0,550.3,0.0,1795559415.266970,5.55,50,0,0.000
2493,27315,46,20430404,198272,6.2,580.2,0.0,1795559420.335032,5.81,51,0,0.000
2498,27315,66,20008428,198272,5.9,521.3,0.0,1795559425.417759,5.17,51,0,0.000
2503,27315,87,19933140,198272,6.1,557.5,0.0,1795559430.501687,5.52,51,0,0.000
2508,27315,99,19417936,198272,5.7,507.3,0.0,1795559435.580464,5.25,51,0,0.000
2513,27315,78,19265968,198272,6.5,599.6,0.0,1795559440.668978,5.99,50,0,0.000
2518,27315,91,19065332,198272,6.2,566.5,0.0,1795559445.755468,5.69,51,0,0.000
2523,27315,99,18596068,198272,5.9,530.9,0.0,1795559450.836390,5.34,51,0,0.000
2528,27315,44,17946296,198272,6.9,631.8,0.0,1795559455.924589,6.34,51,0,0.000
2534,27315,79,16516452,198272,4.9,374.4,0.0,1795559461.009340,3.76,51,0,0.000
$ cat out/m9/gpu-m1/gpu-smallest-20261124T210255Z.samples.csv
seconds,gpu_mem_mib,gpu_util_percent,gpu_server_rss_kib,prove_rss_kib,cpu_busy_percent,gpu_server_cpu_percent,prove_cpu_percent,time_unix,container_cpus,periods,throttled_periods,throttled_s
0,0,0,0,16944,,,,1795554175.929049,,,,
5,489,0,6506432,39264,1.7,,11.4,1795554180.995897,1.02,51,0,0.000
11,4949,0,11701144,39264,1.9,122.6,0.0,1795554186.097736,1.25,51,0,0.000
$ cat out/m9/gpu-m2/gpu-16x16-20261124T213035Z.samples.csv
seconds,gpu_mem_mib,gpu_util_percent,gpu_server_rss_kib,prove_rss_kib,cpu_busy_percent,gpu_server_cpu_percent,prove_cpu_percent,time_unix,container_cpus,periods,throttled_periods,throttled_s
0,0,0,0,83332,,,,1795555861.784735,,,,
5,477,1,2322508,302844,1.1,,62.1,1795555866.929150,1.06,52,0,0.000
11,487,0,6501596,302844,1.0,100.2,0.0,1795555872.102541,1.04,51,0,0.000
16,493,0,10682340,303564,0.8,100.0,0.0,1795555877.297210,1.05,52,0,0.000
21,4915,0,11553564,303564,1.9,147.0,0.0,1795555882.478086,1.42,52,0,0.000
26,10613,0,12286848,164188,1.7,116.3,8.7,1795555887.681285,1.54,52,0,0.000
31,25581,84,18000756,164188,7.1,1210.4,0.0,1795555892.897349,12.09,52,9,1.594
37,25583,0,18979656,164188,5.8,991.3,0.0,1795555898.068593,9.68,52,6,1.349
42,25583,0,19260004,164188,5.7,986.9,0.0,1795555903.273583,9.94,52,5,0.690
47,25583,66,17159484,164188,5.9,1010.6,0.0,1795555908.477261,10.47,52,3,0.190
52,25583,55,16599244,164188,7.2,1152.6,0.0,1795555913.653945,11.47,52,3,0.128
57,25583,66,15778008,164188,7.4,1170.5,0.0,1795555918.834381,11.85,52,4,0.136
63,25583,89,15827124,164188,6.8,1193.4,0.0,1795555924.009628,12.08,51,8,1.288
68,25583,99,17355448,164188,6.9,1218.7,0.0,1795555929.201583,11.77,52,6,0.646
73,25583,99,18076496,164188,5.8,1053.4,0.0,1795555934.403220,10.66,52,8,1.041
78,25583,0,19356764,164188,5.6,954.8,0.0,1795555939.588037,9.50,52,5,0.857
83,25583,0,18115596,164188,6.2,1041.2,0.0,1795555944.768350,10.82,52,5,0.972
88,25583,0,16521336,164188,6.3,1141.8,0.0,1795555949.947853,11.46,52,5,0.525
94,25583,6,15925456,164188,6.2,1092.3,0.0,1795555955.150502,10.96,52,8,0.813
99,25583,43,15713456,164188,6.4,1143.7,0.0,1795555960.335211,11.53,52,2,0.359
104,25583,97,16660624,164188,7.7,1358.2,0.0,1795555965.516440,13.57,51,7,1.080
109,25583,7,18074588,164188,6.2,1104.2,0.0,1795555970.663355,10.85,52,5,0.488
114,25583,0,19305200,164188,5.8,996.1,0.0,1795555975.864852,9.88,52,7,1.134
120,25583,0,18314480,164188,5.8,989.7,0.0,1795555981.062581,10.07,52,3,0.173
125,25583,0,18024392,164188,5.9,1039.0,0.0,1795555986.221522,10.65,51,5,0.429
130,25583,53,15944392,164188,6.8,1234.7,0.0,1795555991.379015,12.12,52,7,0.866
135,25583,55,15824676,164188,6.1,1057.4,0.0,1795555996.579150,10.97,52,8,0.467
140,25583,75,15864680,164188,6.8,1208.1,0.0,1795556001.778065,12.07,52,6,0.804
145,25583,87,16447800,164188,6.3,1129.8,0.0,1795556006.979548,11.32,52,5,0.750
151,25583,99,17564412,164188,7.3,1296.7,0.0,1795556012.165099,12.79,52,7,0.884
156,25583,88,18297632,164188,5.6,986.1,0.0,1795556017.366994,9.75,52,7,0.897
161,25583,0,19400704,164188,5.6,978.8,0.0,1795556022.572275,9.81,52,3,0.533
166,25583,0,17532544,164188,5.7,1048.9,0.0,1795556027.761987,10.88,52,7,1.007
171,25583,68,16500220,164188,6.5,1139.7,0.0,1795556032.959100,11.27,52,5,0.539
177,25583,79,15886884,164188,6.6,1155.5,0.0,1795556038.162088,11.80,52,6,0.561
182,25583,78,16271464,164188,6.4,1143.7,0.0,1795556043.320104,11.48,51,6,1.098
187,25583,65,17541208,164188,6.5,1141.6,0.0,1795556048.521902,11.51,52,5,0.571
192,25583,0,18605048,164188,6.3,1074.2,0.0,1795556053.717685,10.43,52,4,0.421
197,25583,0,19341056,164188,5.9,1002.1,0.0,1795556058.875429,9.94,52,6,1.055
203,25583,0,18460024,164188,5.3,952.4,0.0,1795556064.068455,9.75,52,6,0.571
208,25583,0,17062064,164188,6.4,1122.4,0.0,1795556069.254568,11.49,52,8,1.352
213,25583,13,15851312,164188,6.4,1119.9,0.0,1795556074.451109,11.20,52,5,0.521
218,25583,67,15810992,164188,6.2,1109.8,0.0,1795556079.632109,11.24,52,6,0.831
223,25583,89,16730312,164188,8.2,1269.7,0.0,1795556084.831123,12.66,52,10,0.896
228,25583,85,17290456,164188,7.8,1233.3,0.0,1795556089.991674,11.99,51,7,0.835
234,25583,84,18369872,164188,6.2,1105.4,0.0,1795556095.194589,11.14,52,6,0.678
239,25583,0,19027264,164188,5.7,1005.6,0.0,1795556100.358365,10.19,52,6,0.641
244,25583,0,19159976,164188,6.1,989.9,0.0,1795556105.539089,9.95,52,4,0.722
249,25583,0,16605592,164188,5.8,1003.5,0.0,1795556110.738730,10.28,52,4,0.392
254,25583,57,15882968,164188,6.1,1051.4,0.0,1795556115.901769,10.61,51,7,0.498
260,25583,73,15750320,164188,7.8,1351.9,0.0,1795556121.104150,13.61,52,6,0.636
265,25583,92,15945480,164188,6.6,1130.0,0.0,1795556126.313750,11.29,52,5,0.852
270,25583,91,17524208,164188,7.2,1182.4,0.0,1795556131.480592,11.69,52,8,0.613
275,25583,90,17939672,164188,6.6,1078.6,0.0,1795556136.661475,10.70,52,5,0.258
280,25583,0,19322004,164188,7.0,1049.5,0.0,1795556141.860109,10.55,52,10,1.079
286,25583,0,18969284,164188,6.4,1035.8,0.0,1795556147.041324,10.52,52,3,0.362
291,25583,0,17982084,164188,5.8,1044.7,0.0,1795556152.220005,10.48,51,3,0.311
296,25583,6,16539676,164188,6.5,1119.8,0.0,1795556157.381317,11.46,52,5,0.314
301,25583,42,15872960,164188,6.2,1062.2,0.0,1795556162.579226,10.74,52,5,0.263
306,25583,97,15746228,164188,7.3,1314.1,0.0,1795556167.779490,13.33,52,9,1.046
311,25583,92,16045820,164188,7.1,1272.9,0.0,1795556172.966243,12.74,52,6,0.776
317,25583,99,17459184,164188,6.5,1151.6,0.0,1795556178.133865,11.65,52,6,0.351
322,25583,48,18371864,164188,6.1,1069.7,0.0,1795556183.310631,10.34,51,4,0.386
327,25583,0,20117680,164188,5.0,887.6,0.0,1795556188.512890,8.95,52,3,0.239
332,25583,0,19790776,164188,6.1,1026.9,0.0,1795556193.690603,10.40,52,3,0.419
337,25583,0,16836776,164188,6.6,1151.1,0.0,1795556198.866556,11.82,52,6,0.700
343,25583,25,17034780,164188,7.5,1300.0,0.0,1795556204.065159,12.74,52,5,1.308
348,25583,4,23561968,164188,6.6,1189.7,0.0,1795556209.279440,11.97,52,9,1.700
353,27247,0,19273632,164188,5.6,947.9,0.0,1795556214.443767,9.77,52,4,0.479
358,27247,90,17463456,164188,7.6,1335.5,0.0,1795556219.642728,13.39,52,11,0.865
363,27247,0,23597248,164188,5.1,906.7,0.0,1795556224.844359,8.69,52,2,0.225
369,27247,0,19223924,164188,6.2,1055.6,0.0,1795556230.035655,10.93,52,6,1.393
374,27247,70,15381308,164188,7.2,1300.8,0.0,1795556235.176667,13.04,51,9,1.042
379,27247,76,20743628,164188,8.1,1340.9,0.0,1795556240.358204,13.31,52,9,0.724
384,27247,0,22879744,164188,6.6,1022.6,0.0,1795556245.538651,10.12,52,6,1.033
389,27247,0,21483620,164188,5.8,1003.9,0.0,1795556250.716557,10.34,51,5,0.692
394,27247,46,15244460,164188,7.2,1288.3,0.0,1795556255.878475,12.89,52,8,0.498
400,27247,98,17358284,164188,7.1,1301.7,0.0,1795556261.021801,13.03,51,11,0.646
405,27247,0,24069688,164188,5.9,1040.0,0.0,1795556266.182034,10.15,52,6,0.549
410,27247,0,21778796,164188,5.8,1010.1,0.0,1795556271.347455,10.12,52,7,0.519
415,27247,0,21193512,164188,7.7,1398.8,0.0,1795556276.497251,14.32,51,8,1.452
420,27247,48,17373604,164188,8.2,1478.4,0.0,1795556281.658411,14.78,52,13,2.372
425,27247,99,19524512,164188,8.2,1475.2,0.0,1795556286.817854,14.68,51,13,2.232
430,27247,0,23824536,164188,5.8,993.2,0.0,1795556291.998464,10.01,52,3,0.185
436,27247,0,20567928,164188,6.5,1161.6,0.0,1795556297.182064,11.90,52,12,1.767
441,27247,70,15947868,164188,7.4,1334.6,0.0,1795556302.343425,13.34,52,9,0.785
446,27247,100,18430380,164188,9.1,1513.8,0.0,1795556307.523164,15.17,51,11,1.693
451,27247,0,21635512,164188,8.2,1332.5,0.0,1795556312.688522,13.13,52,11,1.575
456,27247,0,23523080,164188,6.6,1187.0,0.0,1795556317.873078,11.90,52,5,0.544
462,27247,67,16905200,164188,6.7,1212.0,0.0,1795556323.020836,12.44,51,9,1.265
467,27247,99,16075536,164188,7.5,1305.8,0.0,1795556328.205302,13.12,52,9,1.340
472,27247,18,19729412,164188,8.2,1492.3,0.0,1795556333.347926,14.53,52,8,0.910
477,27247,0,21947040,164188,6.5,1181.0,0.0,1795556338.520825,11.87,51,6,0.980
482,27247,0,21462312,164188,6.6,1161.3,0.0,1795556343.700122,11.79,52,10,2.326
487,27247,7,16265612,164188,7.9,1417.3,0.0,1795556348.877843,14.42,52,12,1.535
493,27247,94,18317492,164188,8.3,1547.3,0.0,1795556354.037338,15.33,52,10,1.322
498,27247,0,24050076,164188,5.2,892.0,0.0,1795556359.224340,9.02,51,2,0.165
503,27247,0,20714668,164188,6.1,1048.9,0.0,1795556364.364356,10.69,52,7,0.340
508,27247,70,15046700,164188,7.1,1287.0,0.0,1795556369.504128,12.91,51,9,0.692
513,27247,87,17030444,164188,7.8,1429.1,0.0,1795556374.681026,14.18,52,6,1.052
518,27247,0,24008940,164188,7.8,1399.0,0.0,1795556379.844494,13.70,52,8,1.249
524,27247,0,22423172,164188,4.6,782.1,0.0,1795556385.014978,8.29,51,6,0.776
529,27247,51,15274244,164188,6.9,1261.9,0.0,1795556390.155892,12.69,52,8,0.831
534,27247,99,17228228,164188,7.7,1382.3,0.0,1795556395.338376,13.79,52,8,0.944
539,27247,0,23404748,164188,7.9,1406.0,0.0,1795556400.484339,14.15,51,10,2.035
544,27247,0,23298160,164188,6.6,1107.5,0.0,1795556405.629085,10.83,51,4,0.447
549,27247,0,17766816,164188,7.7,1406.6,0.0,1795556410.811336,14.29,52,10,0.680
554,27247,81,15372196,164188,8.0,1425.2,0.0,1795556415.965309,14.33,52,10,1.436
560,27247,94,19494664,164188,8.3,1436.0,0.0,1795556421.128992,13.90,51,7,1.154
565,27247,30,21479016,164188,6.3,1078.7,0.0,1795556426.298481,10.89,52,7,1.630
570,27247,99,20253844,164188,8.5,1322.1,0.0,1795556431.477163,13.56,52,12,2.906
575,27247,35,16064896,164188,8.4,1348.7,0.0,1795556436.656363,13.52,52,11,1.013
580,27247,0,21453356,164188,8.3,1429.3,0.0,1795556441.851580,14.24,52,13,1.290
586,27247,0,21645932,164188,4.8,850.3,0.0,1795556447.052141,8.50,52,2,0.644
591,27247,65,16840660,164188,7.8,1367.7,0.0,1795556452.252849,13.77,52,9,1.172
596,27247,95,19375468,164188,8.0,1376.9,0.0,1795556457.435237,13.55,52,11,1.590
601,27247,0,20769960,164188,6.7,1134.1,0.0,1795556462.639228,11.42,52,4,1.036
606,27247,10,17843468,164188,8.2,1486.7,0.0,1795556467.841427,14.94,52,13,2.304
612,27247,95,20836392,164188,7.5,1312.8,0.0,1795556473.038732,13.32,52,10,1.228
617,27247,11,22451296,164188,6.6,1150.6,0.0,1795556478.190186,11.29,51,5,0.491
622,27247,0,21546892,164188,5.5,960.2,0.0,1795556483.347985,9.80,52,4,0.398
627,27247,97,16587168,164188,8.2,1449.9,0.0,1795556488.506853,14.67,51,11,1.624
632,27247,0,22523348,164188,7.7,1378.1,0.0,1795556493.689193,13.39,52,7,1.619
637,27247,0,21096968,164188,6.2,1090.9,0.0,1795556498.875860,11.33,52,9,1.490
643,27247,79,15057236,164188,7.7,1353.9,0.0,1795556504.057467,13.62,52,14,1.464
648,27247,91,21342896,164188,6.5,1113.7,0.0,1795556509.251206,10.76,52,4,0.864
653,27247,0,22837096,164188,6.4,1096.3,0.0,1795556514.444363,11.10,52,7,1.245
658,27247,19,17268912,164188,7.6,1356.1,0.0,1795556519.608108,13.67,51,13,2.920
663,27247,0,21090012,164188,8.3,1389.8,0.0,1795556524.810361,13.96,52,9,1.845
669,27247,0,21951132,164188,15.3,1350.1,0.0,1795556530.012078,13.25,52,9,2.162
674,27247,0,20024744,164188,14.6,1341.6,0.0,1795556535.175607,13.29,52,11,1.909
679,27247,0,20356964,164188,8.2,1442.7,0.0,1795556540.362867,14.57,52,11,0.976
684,27247,54,17500168,164188,8.0,1413.0,0.0,1795556545.540921,14.44,52,9,0.982
689,27247,99,15129004,164188,7.7,1370.3,0.0,1795556550.702189,13.80,51,11,0.762
694,27247,89,18473804,164188,7.7,1347.6,0.2,1795556555.867679,13.34,52,9,0.543
700,27247,0,21425172,164188,6.8,1158.0,0.0,1795556561.045158,11.46,52,5,0.394
705,27247,0,20366952,164188,6.6,1137.8,0.0,1795556566.194593,11.76,51,8,1.611
710,27247,42,15726224,164188,7.8,1401.2,0.0,1795556571.336852,14.08,52,13,1.273
715,27247,37,18687888,164188,8.2,1466.7,0.0,1795556576.499216,14.26,51,9,1.866
720,27247,78,20677232,164188,8.4,1469.9,0.0,1795556581.653626,14.68,52,9,1.180
725,27247,62,20789700,164188,8.2,1449.7,0.0,1795556586.833430,14.57,52,8,0.865
731,27247,3,20844392,164188,7.4,1307.5,0.0,1795556592.015538,13.30,51,7,0.726
736,27247,39,17404472,164188,8.2,1476.3,0.0,1795556597.193442,14.95,52,10,2.766
741,27247,96,15666864,164188,7.8,1382.1,0.0,1795556602.347152,13.92,52,4,0.487
746,27247,17,15274996,164188,6.2,1076.6,0.0,1795556607.493357,10.84,51,4,0.366
751,27247,92,15638904,164188,7.0,1261.5,0.0,1795556612.675186,12.68,52,7,0.540
756,27247,95,16682696,164188,7.3,1304.5,0.0,1795556617.877251,13.08,52,7,0.390
762,27247,70,19765844,164188,7.1,1261.6,0.0,1795556623.037254,12.43,52,6,1.176
767,27247,90,20653524,164188,6.9,1236.1,0.0,1795556628.223910,12.22,51,7,0.898
772,27247,97,20711832,164188,6.8,1172.2,0.0,1795556633.407722,11.78,52,7,0.825
777,27247,0,21188740,164188,8.7,1268.2,0.0,1795556638.567965,12.79,52,6,0.539
782,27247,11,18622896,164188,7.9,1388.6,0.0,1795556643.728169,13.90,51,10,1.458
787,27247,9,16960944,164188,7.3,1328.8,0.0,1795556648.911388,13.41,52,12,2.078
793,27247,94,17706984,164188,7.7,1372.2,0.0,1795556654.055560,13.77,52,7,1.618
798,27247,93,20743368,164188,6.4,1116.4,0.0,1795556659.218197,11.10,51,7,0.715
803,27247,0,22395028,164188,5.1,881.4,0.0,1795556664.398018,8.69,52,4,0.342
808,27247,0,17807512,164188,6.5,1160.9,0.0,1795556669.567893,12.01,52,10,1.070
813,27247,98,15125860,164188,7.1,1233.3,0.0,1795556674.710190,12.41,51,11,1.031
818,27247,97,20609992,164188,6.6,1160.7,0.0,1795556679.853020,11.28,52,8,0.497
823,27247,0,22472436,164188,5.1,904.1,0.0,1795556684.997054,9.17,51,3,0.257
829,27247,0,21686304,164188,5.4,967.1,0.0,1795556690.179653,9.88,52,7,0.620
834,27247,45,15693388,164188,7.2,1265.4,0.0,1795556695.320856,12.72,51,11,1.215
839,27247,89,15285076,164188,7.1,1268.0,0.0,1795556700.484206,12.76,52,11,1.444
844,27247,71,21816220,164188,6.6,1137.1,0.0,1795556705.641961,10.95,52,7,0.453
849,27247,0,23187276,164188,3.8,603.7,0.0,1795556710.825098,6.68,51,3,0.582
855,27247,67,15403368,164188,6.5,1148.4,0.0,1795556716.004160,11.32,52,6,0.503
860,27247,99,20822348,164188,6.2,1096.5,0.0,1795556721.207474,10.80,52,2,0.138
865,27247,0,22922620,164188,3.0,474.7,0.0,1795556726.392597,5.11,52,1,0.064
870,27247,46,16006920,164188,6.4,1126.2,0.0,1795556731.573652,11.29,52,6,0.515
875,27247,97,18227984,164188,6.1,1070.6,0.0,1795556736.774978,10.69,52,6,0.273
880,27247,0,22659216,164188,3.6,617.8,0.0,1795556741.981000,5.90,52,1,0.021
886,27247,0,18611776,164188,5.5,912.0,0.0,1795556747.143755,9.49,52,7,0.144
891,27247,74,15177080,164188,6.1,1071.9,0.0,1795556752.304613,10.77,51,5,0.013
896,27247,0,21182468,164188,5.8,1039.7,0.0,1795556757.467979,10.02,52,4,0.120
901,27247,0,23102800,164188,3.3,529.5,0.0,1795556762.614158,5.68,51,3,0.145
906,27247,55,15302344,164188,5.7,988.5,0.0,1795556767.811628,9.90,52,6,0.235
911,27247,96,19796728,164188,6.4,1145.3,0.0,1795556772.972178,11.18,52,3,0.142
917,27247,0,23024340,164188,3.3,576.8,0.0,1795556778.155497,5.72,52,2,0.467
922,27247,0,16609348,164188,6.2,1058.6,0.0,1795556783.327410,10.89,51,4,0.231
927,27247,75,17207916,164188,7.7,1073.8,0.0,1795556788.508646,10.87,52,7,0.262
932,27247,24,22332036,164188,5.4,942.9,0.0,1795556793.715631,9.09,52,2,0.129
937,27247,0,22182088,164188,4.4,757.6,0.0,1795556798.900381,7.81,52,0,0.000
943,27247,63,17245828,164188,5.9,1022.5,0.0,1795556804.081803,10.29,52,1,0.122
948,27247,99,15176684,164188,7.6,1305.0,0.0,1795556809.288497,13.07,52,9,1.368
953,27247,0,21618988,164188,6.0,1081.9,0.0,1795556814.490717,10.36,52,2,0.022
958,27247,64,14676804,164188,3.2,502.1,0.0,1795556819.686691,5.53,52,1,0.044
963,27247,5,14389748,164188,3.8,577.6,0.0,1795556824.888562,5.84,52,0,0.000
969,27247,22,14300360,164188,4.1,618.1,0.0,1795556830.089476,6.18,52,0,0.000
974,27247,99,13687104,164188,3.8,568.0,0.0,1795556835.293163,5.73,52,0,0.000
979,27247,12,13839336,164188,5.3,815.4,0.0,1795556840.476992,7.91,52,1,0.190
$ cat out/m9/gpu-m2/gpu-smallest-20261124T213035Z.samples.csv
seconds,gpu_mem_mib,gpu_util_percent,gpu_server_rss_kib,prove_rss_kib,cpu_busy_percent,gpu_server_cpu_percent,prove_cpu_percent,time_unix,container_cpus,periods,throttled_periods,throttled_s
0,0,0,0,16028,,,,1795555835.732103,,,,
5,487,0,6490476,37924,0.9,,12.5,1795555840.857536,1.04,51,0,0.000
11,489,0,7637084,37924,1.1,100.2,0.0,1795555846.055815,1.04,52,0,0.000
16,2291,1,10992088,38536,1.3,131.5,0.0,1795555851.224909,1.34,51,0,0.000
21,10613,0,11734800,38536,1.2,150.2,0.0,1795555856.412748,1.49,52,0,0.000
```

### 5. The permit of the GPU server, from its lines at level debug

`model/m5_proof.py --permits` on the output of each proof (`.prove.txt`) and the table of samples beside it. Times
measured (the server's lines carry their time to the microsecond); sums, shares and medians derived.

```
$ python3 -I model/m5_proof.py --permits out/m9/gpu-m1/gpu-16x16-20261124T210255Z.prove.txt out/m9/gpu-m1/gpu-16x16-20261124T211154Z.prove.txt out/m9/gpu-m1/gpu-16x16-20261124T212114Z.prove.txt out/m9/gpu-m1/gpu-16x16-20261124T213251Z.prove.txt out/m9/gpu-m1/gpu-16x16-20261124T214125Z.prove.txt out/m9/gpu-m1/gpu-512x512-20261124T214847Z.prove.txt out/m9/gpu-m1/gpu-smallest-20261124T210255Z.prove.txt out/m9/gpu-m2/gpu-16x16-20261124T213035Z.prove.txt out/m9/gpu-m2/gpu-smallest-20261124T213035Z.prove.txt
== the GPU permit of SP1's server while each proof was made, from its lines at level debug (research/evidence/sp1-findings.md, section H15; times measured, sums and shares derived)
  The server has one permit; a proof holds it from before its shard's traces are on the card until the shard is proved. `Proving shard` is printed once the traces are on the card.
  gpu-16x16-20261124T210255Z: 509.735 s from `Proving with mode` to `Destroying key`; 1,450 permits released in it, held 439.6 s in all (86.2 %), free 70.1 s
    no two permits overlapped; the shortest time from a release to the next taking 0.041 ms
    a core shard: 621 permits, held 289.9 s; before its `Proving shard` 40.1 s of it (13.8 %, over the 621 with such a line)
    a normalize proof: 621 permits, held 123.9 s; before its `Proving shard` 47.4 s of it (38.2 %, over the 621 with such a line)
    a compress proof: 207 permits, held 25.9 s; before its `Proving shard` 2.6 s of it (10.1 %, over the 207 with such a line)
    the set-up of a key: 1 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 90.1 s in all, median 0.063 s, largest 0.697 s
    the permit free: 0.3 s before the first permit; 0.4 s of the 1.2 s after the last core shard's permit, when only recursion proofs were left; 69.4 s between
    the 594 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 1,078.0 s in all, median 1.879 s; core permit held 277.8 s in all, median 0.444 s; between the two permits 318.8 s in all, median 0.544 s; normalize permit held 119.1 s in all, median 0.198 s; 3.52 tasks in flight on average
    samples inside that time: 100, with the GPU at 0 % in 17; at those moments the permit was held, before its `Proving shard` in 7; held, after its `Proving shard` in 1; free in 9
  gpu-16x16-20261124T211154Z: 544.278 s from `Proving with mode` to `Destroying key`; 1,450 permits released in it, held 441.0 s in all (81.0 %), free 103.3 s
    no two permits overlapped; the shortest time from a release to the next taking 0.031 ms
    a core shard: 621 permits, held 296.6 s; before its `Proving shard` 37.3 s of it (12.6 %, over the 621 with such a line)
    a normalize proof: 621 permits, held 119.0 s; before its `Proving shard` 39.1 s of it (32.9 %, over the 621 with such a line)
    a compress proof: 207 permits, held 25.5 s; before its `Proving shard` 2.3 s of it (9.2 %, over the 207 with such a line)
    the set-up of a key: 1 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 78.8 s in all, median 0.056 s, largest 0.667 s
    the permit free: 0.3 s before the first permit; 0.3 s of the 1.2 s after the last core shard's permit, when only recursion proofs were left; 102.7 s between
    the 594 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 1,166.5 s in all, median 1.966 s; core permit held 285.7 s in all, median 0.442 s; between the two permits 372.9 s in all, median 0.613 s; normalize permit held 114.5 s in all, median 0.180 s; 3.56 tasks in flight on average
    samples inside that time: 107, with the GPU at 0 % in 12; at those moments the permit was held, before its `Proving shard` in 2; held, after its `Proving shard` in 3; free in 7
  gpu-16x16-20261124T212114Z: 679.433 s from `Proving with mode` to `Destroying key`; 1,450 permits released in it, held 474.8 s in all (69.9 %), free 204.7 s
    no two permits overlapped; the shortest time from a release to the next taking 0.033 ms
    a core shard: 621 permits, held 329.4 s; before its `Proving shard` 55.9 s of it (17.0 %, over the 621 with such a line)
    a normalize proof: 621 permits, held 117.0 s; before its `Proving shard` 36.5 s of it (31.1 %, over the 621 with such a line)
    a compress proof: 207 permits, held 28.4 s; before its `Proving shard` 2.6 s of it (9.3 %, over the 207 with such a line)
    the set-up of a key: 1 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 95.0 s in all, median 0.054 s, largest 1.032 s
    the permit free: 0.3 s before the first permit; 0.3 s of the 1.2 s after the last core shard's permit, when only recursion proofs were left; 204.1 s between
    the 594 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 1,581.7 s in all, median 2.606 s; core permit held 318.1 s in all, median 0.438 s; between the two permits 486.6 s in all, median 0.785 s; normalize permit held 112.7 s in all, median 0.174 s; 3.68 tasks in flight on average
    samples inside that time: 134, with the GPU at 0 % in 50; at those moments the permit was held, before its `Proving shard` in 0; held, after its `Proving shard` in 6; free in 44
  gpu-16x16-20261124T213251Z: 497.808 s from `Proving with mode` to `Destroying key`; 1,451 permits released in it, held 433.7 s in all (87.1 %), free 64.1 s
    no two permits overlapped; the shortest time from a release to the next taking 0.037 ms
    a core shard, with the fixed key: 621 permits, held 282.9 s; before its `Proving shard` 34.3 s of it (12.1 %, over the 621 with such a line)
    a normalize proof: 621 permits, held 125.1 s; before its `Proving shard` 47.7 s of it (38.2 %, over the 621 with such a line)
    a compress proof: 207 permits, held 25.7 s; before its `Proving shard` 2.6 s of it (10.1 %, over the 207 with such a line)
    the set-up of a key: 2 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 84.6 s in all, median 0.062 s, largest 0.391 s
    the permit free: 0.3 s before the first permit; 0.3 s of the 1.2 s after the last core shard's permit, when only recursion proofs were left; 63.6 s between
    the 594 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 1,088.6 s in all, median 1.896 s; core permit held 272.1 s in all, median 0.439 s; between the two permits 297.9 s in all, median 0.488 s; normalize permit held 120.1 s in all, median 0.199 s; 3.57 tasks in flight on average
    samples inside that time: 98, with the GPU at 0 % in 7; at those moments the permit was held, before its `Proving shard` in 4; held, after its `Proving shard` in 0; free in 3
  gpu-16x16-20261124T214125Z: 426.273 s from `Proving with mode` to `Destroying key`; 1,451 permits released in it, held 421.2 s in all (98.8 %), free 5.1 s
    no two permits overlapped; the shortest time from a release to the next taking 0.033 ms
    a core shard, with the fixed key: 621 permits, held 267.9 s; before its `Proving shard` 5.9 s of it (2.2 %, over the 621 with such a line)
    a normalize proof: 621 permits, held 127.3 s; before its `Proving shard` 48.8 s of it (38.3 %, over the 621 with such a line)
    a compress proof: 207 permits, held 26.0 s; before its `Proving shard` 2.5 s of it (9.7 %, over the 207 with such a line)
    the set-up of a key: 2 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 57.2 s in all, median 0.013 s, largest 0.169 s
    the permit free: 0.3 s before the first permit; 0.2 s of the 1.7 s after the last core shard's permit, when only recursion proofs were left; 4.5 s between
    the 594 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 1,742.8 s in all, median 2.964 s; core permit held 257.0 s in all, median 0.438 s; between the two permits 982.5 s in all, median 1.634 s; normalize permit held 122.5 s in all, median 0.202 s; 7.28 tasks in flight on average
    samples inside that time: 84, with the GPU at 0 % in 1; at those moments the permit was held, before its `Proving shard` in 0; held, after its `Proving shard` in 0; free in 1
  gpu-512x512-20261124T214847Z: 2,481.912 s from `Proving with mode` to `Destroying key`; 8,724 permits released in it, held 2,469.6 s in all (99.5 %), free 12.3 s
    no two permits overlapped; the shortest time from a release to the next taking 0.024 ms
    a core shard, with the fixed key: 3,738 permits, held 1,576.2 s; before its `Proving shard` 66.1 s of it (4.2 %, over the 3,738 with such a line)
    a normalize proof: 3,738 permits, held 736.9 s; before its `Proving shard` 279.5 s of it (37.9 %, over the 3,738 with such a line)
    a compress proof: 1,246 permits, held 156.5 s; before its `Proving shard` 15.6 s of it (10.0 %, over the 1,246 with such a line)
    the set-up of a key: 2 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 361.2 s in all, median 0.027 s, largest 0.174 s
    the permit free: 1.3 s before the first permit; 0.3 s of the 2.1 s after the last core shard's permit, when only recursion proofs were left; 10.6 s between
    the 3,548 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 9,945.8 s in all, median 2.803 s; core permit held 1,498.7 s in all, median 0.432 s; between the two permits 6,176.0 s in all, median 1.732 s; normalize permit held 702.9 s in all, median 0.195 s; 7.38 tasks in flight on average
    samples inside that time: 489, with the GPU at 0 % in 2; at those moments the permit was held, before its `Proving shard` in 0; held, after its `Proving shard` in 0; free in 2
  gpu-smallest-20261124T210255Z: 1.774 s from `Proving with mode` to `Destroying key`; 6 permits released in it, held 0.7 s in all (42.1 %), free 1.0 s
    no two permits overlapped; the shortest time from a release to the next taking 0.138 ms
    a normalize proof: 2 permits, held 0.4 s; before its `Proving shard` 0.1 s of it (35.1 %, over the 2 with such a line)
    a core shard: 2 permits, held 0.3 s; before its `Proving shard` 0.0 s of it (10.3 %, over the 2 with such a line)
    a compress proof: 1 permits, held 0.1 s; before its `Proving shard` 0.0 s of it (4.3 %, over the 1 with such a line)
    the set-up of a key: 1 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 0.2 s in all, median 0.018 s, largest 0.079 s
    the permit free: 0.0 s before the first permit; 0.6 s of the 1.1 s after the last core shard's permit, when only recursion proofs were left; 0.4 s between
    the 1 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 0.2 s in all, median 0.234 s; core permit held 0.2 s in all, median 0.157 s; between the two permits 0.4 s in all, median 0.433 s; normalize permit held 0.2 s in all, median 0.202 s; 0.58 tasks in flight on average
    samples inside that time: 0, with the GPU at 0 % in 0; at those moments the permit was held, before its `Proving shard` in 0; held, after its `Proving shard` in 0; free in 0
  gpu-16x16-20261124T213035Z: 959.965 s from `Proving with mode` to `Destroying key`; 1,450 permits released in it, held 591.7 s in all (61.6 %), free 368.3 s
    no two permits overlapped; the shortest time from a release to the next taking 0.048 ms
    a core shard: 621 permits, held 381.5 s; before its `Proving shard` 70.9 s of it (18.6 %, over the 621 with such a line)
    a normalize proof: 621 permits, held 175.9 s; before its `Proving shard` 77.6 s of it (44.1 %, over the 621 with such a line)
    a compress proof: 207 permits, held 34.3 s; before its `Proving shard` 4.8 s of it (14.0 %, over the 207 with such a line)
    the set-up of a key: 1 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 153.3 s in all, median 0.110 s, largest 1.297 s
    the permit free: 0.5 s before the first permit; 0.7 s of the 1.8 s after the last core shard's permit, when only recursion proofs were left; 367.1 s between
    the 594 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 2,216.2 s in all, median 3.604 s; core permit held 366.7 s in all, median 0.517 s; between the two permits 631.1 s in all, median 1.068 s; normalize permit held 168.8 s in all, median 0.277 s; 3.52 tasks in flight on average
    samples inside that time: 185, with the GPU at 0 % in 73; at those moments the permit was held, before its `Proving shard` in 7; held, after its `Proving shard` in 8; free in 58
  gpu-smallest-20261124T213035Z: 3.130 s from `Proving with mode` to `Destroying key`; 6 permits released in it, held 1.1 s in all (34.8 %), free 2.0 s
    no two permits overlapped; the shortest time from a release to the next taking 0.198 ms
    a normalize proof: 2 permits, held 0.6 s; before its `Proving shard` 0.2 s of it (44.4 %, over the 2 with such a line)
    a core shard: 2 permits, held 0.4 s; before its `Proving shard` 0.1 s of it (18.6 %, over the 2 with such a line)
    a compress proof: 1 permits, held 0.1 s; before its `Proving shard` 0.0 s of it (7.5 %, over the 1 with such a line)
    the set-up of a key: 1 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 0.3 s in all, median 0.041 s, largest 0.141 s
    the permit free: 0.0 s before the first permit; 1.1 s of the 1.8 s after the last core shard's permit, when only recursion proofs were left; 0.9 s between
    the 1 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 0.5 s in all, median 0.466 s; core permit held 0.2 s in all, median 0.227 s; between the two permits 0.7 s in all, median 0.726 s; normalize permit held 0.3 s in all, median 0.305 s; 0.55 tasks in flight on average
    samples inside that time: 1, with the GPU at 0 % in 1; at those moments the permit was held, before its `Proving shard` in 0; held, after its `Proving shard` in 0; free in 1
```

### 6. The proofs verified here, and what the verifier refuses

On this Mac, `scripts/m5-gpu-verify.sh` builds `crates/verifier`, verifies the proof against the tracked request and
the model commitment that the repository records, for the program of `crates/verifier/program.txt`, and then makes
ten changed copies of the proof and the request and verifies each: it must be refused for its expected reason. Then
the two proofs of the synthetic model `synth-c`, which the first run on each machine makes before the request, with
`intgpt2-verify` against the commitment of `tests/fixtures/synth-c.greedy.txt` and the request that
`scripts/m5-bundle.sh` makes for them.

```
$ uname -mrs; sw_vers -productVersion; rustc --version; python3 --version
Darwin 24.6.0 arm64
15.6.1
rustc 1.100.0 (0ef1bc386 2026-11-09)
Python 3.14.7
$ M5_CHANGED=out/m9/changed-gpu-16x16-20261124T210255Z scripts/m5-gpu-verify.sh out/m9/gpu-m1/gpu-16x16-20261124T210255Z.proof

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
    Finished `release` profile [optimized] target(s) in 0.21s
        0.24 real         0.03 user         0.04 sys
            58245120  maximum resident set size

## The proof made on the GPU machine, verified here against the recorded model commitment
$ /usr/bin/time -l crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T210255Z.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a 2>&1 && echo 'exit code 0'
expected program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5, guest file of 202456 bytes with sha256 c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c, SP1 6.10.0
expected claim: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
proof file: 1272787 bytes, sha256 123fcbf8778b05fbad7a7417667f786b8e9a1f9549f128de65a3e53dff2b8184
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 218 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 186 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466 (a test aid)
VERIFIED
        0.32 real         0.04 user         0.01 sys
             8486912  maximum resident set size
             7307696  peak memory footprint
exit code 0

## The changed copies, each with one thing changed
$ python3 -I tests/m5/change.py out/m9/gpu-m1/gpu-16x16-20261124T210255Z.proof tests/requests/gpt2-16x16.txt out/m9/changed-gpu-16x16-20261124T210255Z
in out/m9/changed-gpu-16x16-20261124T210255Z:
  commitment.txt: the request with the first digit of the commitment changed
  semantics.txt: the request with another semantics identifier
  prompt.txt: the request with prompt token 0 changed from 464 to 465
  reply.txt: the request with reply token 15 changed from 553 to 554
  public-values.proof: the proof file with the last reply token changed in its public values, as in reply.txt
  flipped.proof: the proof file with one bit of byte 636393 of 1272787 changed
  half.proof: the first 636393 bytes of the proof file
  short.proof: the proof file without its last byte

## The verifier on the proof, on changed claims, changed public values, a changed and two truncated proofs, and a caller who contradicts the request
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T210255Z.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v1 --mode checked
VERIFIED
CASE 1 pass: accepted, exit code 0
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T210255Z.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --mode plain
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
CASE 2 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T210255Z.proof --request out/m9/changed-gpu-16x16-20261124T210255Z/commitment.txt --commitment 0143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-commitment: the proof is about another claim: another model commitment
CASE 3 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T210255Z.proof --request out/m9/changed-gpu-16x16-20261124T210255Z/semantics.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v2
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
CASE 4 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T210255Z.proof --request out/m9/changed-gpu-16x16-20261124T210255Z/prompt.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 464, expected 465
CASE 5 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T210255Z.proof --request out/m9/changed-gpu-16x16-20261124T210255Z/reply.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-reply: the proof is about another claim: reply token 15 is 553, expected 554
CASE 6 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/changed-gpu-16x16-20261124T210255Z/public-values.proof --request out/m9/changed-gpu-16x16-20261124T210255Z/reply.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED public-values: the public values in the file are not those the proof commits to
CASE 7 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/changed-gpu-16x16-20261124T210255Z/flipped.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
CASE 8 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/changed-gpu-16x16-20261124T210255Z/half.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED file: not a proof file: io error: unexpected end of file
CASE 9 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/changed-gpu-16x16-20261124T210255Z/short.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED file: not a proof file: io error: unexpected end of file
CASE 10 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T210255Z.proof --request tests/requests/gpt2-16x16.txt --commitment 0143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED request: the request file names another model commitment than --commitment
CASE 11 pass: refused for the expected reason, exit code 1
VERIFIER cases=11 faults=0

M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED
$ M5_CHANGED=out/m9/changed-gpu-16x16-20261124T211154Z scripts/m5-gpu-verify.sh out/m9/gpu-m1/gpu-16x16-20261124T211154Z.proof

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
    Finished `release` profile [optimized] target(s) in 0.04s
        0.06 real         0.02 user         0.02 sys
            56000512  maximum resident set size

## The proof made on the GPU machine, verified here against the recorded model commitment
$ /usr/bin/time -l crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T211154Z.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a 2>&1 && echo 'exit code 0'
expected program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5, guest file of 202456 bytes with sha256 c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c, SP1 6.10.0
expected claim: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
proof file: 1272787 bytes, sha256 00cb12f83fed3e3e7fd07a3691936ba628f0f58195577d88f09f94896560fa51
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 218 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 186 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466 (a test aid)
VERIFIED
        0.17 real         0.04 user         0.01 sys
             8028160  maximum resident set size
             6766952  peak memory footprint
exit code 0

## The changed copies, each with one thing changed
$ python3 -I tests/m5/change.py out/m9/gpu-m1/gpu-16x16-20261124T211154Z.proof tests/requests/gpt2-16x16.txt out/m9/changed-gpu-16x16-20261124T211154Z
in out/m9/changed-gpu-16x16-20261124T211154Z:
  commitment.txt: the request with the first digit of the commitment changed
  semantics.txt: the request with another semantics identifier
  prompt.txt: the request with prompt token 0 changed from 464 to 465
  reply.txt: the request with reply token 15 changed from 553 to 554
  public-values.proof: the proof file with the last reply token changed in its public values, as in reply.txt
  flipped.proof: the proof file with one bit of byte 636393 of 1272787 changed
  half.proof: the first 636393 bytes of the proof file
  short.proof: the proof file without its last byte

## The verifier on the proof, on changed claims, changed public values, a changed and two truncated proofs, and a caller who contradicts the request
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T211154Z.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v1 --mode checked
VERIFIED
CASE 1 pass: accepted, exit code 0
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T211154Z.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --mode plain
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
CASE 2 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T211154Z.proof --request out/m9/changed-gpu-16x16-20261124T211154Z/commitment.txt --commitment 0143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-commitment: the proof is about another claim: another model commitment
CASE 3 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T211154Z.proof --request out/m9/changed-gpu-16x16-20261124T211154Z/semantics.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v2
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
CASE 4 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T211154Z.proof --request out/m9/changed-gpu-16x16-20261124T211154Z/prompt.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 464, expected 465
CASE 5 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T211154Z.proof --request out/m9/changed-gpu-16x16-20261124T211154Z/reply.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-reply: the proof is about another claim: reply token 15 is 553, expected 554
CASE 6 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/changed-gpu-16x16-20261124T211154Z/public-values.proof --request out/m9/changed-gpu-16x16-20261124T211154Z/reply.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED public-values: the public values in the file are not those the proof commits to
CASE 7 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/changed-gpu-16x16-20261124T211154Z/flipped.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
CASE 8 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/changed-gpu-16x16-20261124T211154Z/half.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED file: not a proof file: io error: unexpected end of file
CASE 9 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/changed-gpu-16x16-20261124T211154Z/short.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED file: not a proof file: io error: unexpected end of file
CASE 10 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T211154Z.proof --request tests/requests/gpt2-16x16.txt --commitment 0143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED request: the request file names another model commitment than --commitment
CASE 11 pass: refused for the expected reason, exit code 1
VERIFIER cases=11 faults=0

M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED
$ M5_CHANGED=out/m9/changed-gpu-16x16-20261124T212114Z scripts/m5-gpu-verify.sh out/m9/gpu-m1/gpu-16x16-20261124T212114Z.proof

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
    Finished `release` profile [optimized] target(s) in 0.04s
        0.06 real         0.02 user         0.02 sys
            56000512  maximum resident set size

## The proof made on the GPU machine, verified here against the recorded model commitment
$ /usr/bin/time -l crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T212114Z.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a 2>&1 && echo 'exit code 0'
expected program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5, guest file of 202456 bytes with sha256 c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c, SP1 6.10.0
expected claim: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
proof file: 1272787 bytes, sha256 219622939369f2d7f5e2596e1641917b8f6523ce54d6f33ba3025f81f35d808f
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 218 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 186 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466 (a test aid)
VERIFIED
        0.16 real         0.04 user         0.01 sys
             8175616  maximum resident set size
             6914408  peak memory footprint
exit code 0

## The changed copies, each with one thing changed
$ python3 -I tests/m5/change.py out/m9/gpu-m1/gpu-16x16-20261124T212114Z.proof tests/requests/gpt2-16x16.txt out/m9/changed-gpu-16x16-20261124T212114Z
in out/m9/changed-gpu-16x16-20261124T212114Z:
  commitment.txt: the request with the first digit of the commitment changed
  semantics.txt: the request with another semantics identifier
  prompt.txt: the request with prompt token 0 changed from 464 to 465
  reply.txt: the request with reply token 15 changed from 553 to 554
  public-values.proof: the proof file with the last reply token changed in its public values, as in reply.txt
  flipped.proof: the proof file with one bit of byte 636393 of 1272787 changed
  half.proof: the first 636393 bytes of the proof file
  short.proof: the proof file without its last byte

## The verifier on the proof, on changed claims, changed public values, a changed and two truncated proofs, and a caller who contradicts the request
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T212114Z.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v1 --mode checked
VERIFIED
CASE 1 pass: accepted, exit code 0
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T212114Z.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --mode plain
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
CASE 2 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T212114Z.proof --request out/m9/changed-gpu-16x16-20261124T212114Z/commitment.txt --commitment 0143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-commitment: the proof is about another claim: another model commitment
CASE 3 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T212114Z.proof --request out/m9/changed-gpu-16x16-20261124T212114Z/semantics.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v2
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
CASE 4 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T212114Z.proof --request out/m9/changed-gpu-16x16-20261124T212114Z/prompt.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 464, expected 465
CASE 5 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T212114Z.proof --request out/m9/changed-gpu-16x16-20261124T212114Z/reply.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-reply: the proof is about another claim: reply token 15 is 553, expected 554
CASE 6 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/changed-gpu-16x16-20261124T212114Z/public-values.proof --request out/m9/changed-gpu-16x16-20261124T212114Z/reply.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED public-values: the public values in the file are not those the proof commits to
CASE 7 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/changed-gpu-16x16-20261124T212114Z/flipped.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
CASE 8 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/changed-gpu-16x16-20261124T212114Z/half.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED file: not a proof file: io error: unexpected end of file
CASE 9 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/changed-gpu-16x16-20261124T212114Z/short.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED file: not a proof file: io error: unexpected end of file
CASE 10 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T212114Z.proof --request tests/requests/gpt2-16x16.txt --commitment 0143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED request: the request file names another model commitment than --commitment
CASE 11 pass: refused for the expected reason, exit code 1
VERIFIER cases=11 faults=0

M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED
$ M5_CHANGED=out/m9/changed-gpu-16x16-20261124T213251Z scripts/m5-gpu-verify.sh out/m9/gpu-m1/gpu-16x16-20261124T213251Z.proof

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
    Finished `release` profile [optimized] target(s) in 0.04s
        0.06 real         0.02 user         0.02 sys
            55934976  maximum resident set size

## The proof made on the GPU machine, verified here against the recorded model commitment
$ /usr/bin/time -l crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T213251Z.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a 2>&1 && echo 'exit code 0'
expected program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5, guest file of 202456 bytes with sha256 c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c, SP1 6.10.0
expected claim: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
proof file: 1272787 bytes, sha256 8e7f92c4abb2b672d1fc31c96dbd74484006a324203991a9431cc18e50cd55f9
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 218 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 186 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466 (a test aid)
VERIFIED
        0.17 real         0.04 user         0.01 sys
             8028160  maximum resident set size
             6783312  peak memory footprint
exit code 0

## The changed copies, each with one thing changed
$ python3 -I tests/m5/change.py out/m9/gpu-m1/gpu-16x16-20261124T213251Z.proof tests/requests/gpt2-16x16.txt out/m9/changed-gpu-16x16-20261124T213251Z
in out/m9/changed-gpu-16x16-20261124T213251Z:
  commitment.txt: the request with the first digit of the commitment changed
  semantics.txt: the request with another semantics identifier
  prompt.txt: the request with prompt token 0 changed from 464 to 465
  reply.txt: the request with reply token 15 changed from 553 to 554
  public-values.proof: the proof file with the last reply token changed in its public values, as in reply.txt
  flipped.proof: the proof file with one bit of byte 636393 of 1272787 changed
  half.proof: the first 636393 bytes of the proof file
  short.proof: the proof file without its last byte

## The verifier on the proof, on changed claims, changed public values, a changed and two truncated proofs, and a caller who contradicts the request
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T213251Z.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v1 --mode checked
VERIFIED
CASE 1 pass: accepted, exit code 0
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T213251Z.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --mode plain
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
CASE 2 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T213251Z.proof --request out/m9/changed-gpu-16x16-20261124T213251Z/commitment.txt --commitment 0143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-commitment: the proof is about another claim: another model commitment
CASE 3 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T213251Z.proof --request out/m9/changed-gpu-16x16-20261124T213251Z/semantics.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v2
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
CASE 4 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T213251Z.proof --request out/m9/changed-gpu-16x16-20261124T213251Z/prompt.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 464, expected 465
CASE 5 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T213251Z.proof --request out/m9/changed-gpu-16x16-20261124T213251Z/reply.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-reply: the proof is about another claim: reply token 15 is 553, expected 554
CASE 6 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/changed-gpu-16x16-20261124T213251Z/public-values.proof --request out/m9/changed-gpu-16x16-20261124T213251Z/reply.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED public-values: the public values in the file are not those the proof commits to
CASE 7 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/changed-gpu-16x16-20261124T213251Z/flipped.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
CASE 8 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/changed-gpu-16x16-20261124T213251Z/half.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED file: not a proof file: io error: unexpected end of file
CASE 9 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/changed-gpu-16x16-20261124T213251Z/short.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED file: not a proof file: io error: unexpected end of file
CASE 10 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T213251Z.proof --request tests/requests/gpt2-16x16.txt --commitment 0143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED request: the request file names another model commitment than --commitment
CASE 11 pass: refused for the expected reason, exit code 1
VERIFIER cases=11 faults=0

M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED
$ M5_CHANGED=out/m9/changed-gpu-16x16-20261124T214125Z scripts/m5-gpu-verify.sh out/m9/gpu-m1/gpu-16x16-20261124T214125Z.proof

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
    Finished `release` profile [optimized] target(s) in 0.04s
        0.06 real         0.03 user         0.02 sys
            55951360  maximum resident set size

## The proof made on the GPU machine, verified here against the recorded model commitment
$ /usr/bin/time -l crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T214125Z.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a 2>&1 && echo 'exit code 0'
expected program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5, guest file of 202456 bytes with sha256 c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c, SP1 6.10.0
expected claim: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
proof file: 1272787 bytes, sha256 ef04868fc628d398d1d2a60390f4c25210901193009ceb6fadd03098d3b276fc
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 218 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 186 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466 (a test aid)
VERIFIED
        0.16 real         0.04 user         0.01 sys
             8093696  maximum resident set size
             6865256  peak memory footprint
exit code 0

## The changed copies, each with one thing changed
$ python3 -I tests/m5/change.py out/m9/gpu-m1/gpu-16x16-20261124T214125Z.proof tests/requests/gpt2-16x16.txt out/m9/changed-gpu-16x16-20261124T214125Z
in out/m9/changed-gpu-16x16-20261124T214125Z:
  commitment.txt: the request with the first digit of the commitment changed
  semantics.txt: the request with another semantics identifier
  prompt.txt: the request with prompt token 0 changed from 464 to 465
  reply.txt: the request with reply token 15 changed from 553 to 554
  public-values.proof: the proof file with the last reply token changed in its public values, as in reply.txt
  flipped.proof: the proof file with one bit of byte 636393 of 1272787 changed
  half.proof: the first 636393 bytes of the proof file
  short.proof: the proof file without its last byte

## The verifier on the proof, on changed claims, changed public values, a changed and two truncated proofs, and a caller who contradicts the request
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T214125Z.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v1 --mode checked
VERIFIED
CASE 1 pass: accepted, exit code 0
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T214125Z.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --mode plain
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
CASE 2 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T214125Z.proof --request out/m9/changed-gpu-16x16-20261124T214125Z/commitment.txt --commitment 0143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-commitment: the proof is about another claim: another model commitment
CASE 3 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T214125Z.proof --request out/m9/changed-gpu-16x16-20261124T214125Z/semantics.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v2
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
CASE 4 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T214125Z.proof --request out/m9/changed-gpu-16x16-20261124T214125Z/prompt.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 464, expected 465
CASE 5 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T214125Z.proof --request out/m9/changed-gpu-16x16-20261124T214125Z/reply.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-reply: the proof is about another claim: reply token 15 is 553, expected 554
CASE 6 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/changed-gpu-16x16-20261124T214125Z/public-values.proof --request out/m9/changed-gpu-16x16-20261124T214125Z/reply.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED public-values: the public values in the file are not those the proof commits to
CASE 7 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/changed-gpu-16x16-20261124T214125Z/flipped.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
CASE 8 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/changed-gpu-16x16-20261124T214125Z/half.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED file: not a proof file: io error: unexpected end of file
CASE 9 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/changed-gpu-16x16-20261124T214125Z/short.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED file: not a proof file: io error: unexpected end of file
CASE 10 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-16x16-20261124T214125Z.proof --request tests/requests/gpt2-16x16.txt --commitment 0143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED request: the request file names another model commitment than --commitment
CASE 11 pass: refused for the expected reason, exit code 1
VERIFIER cases=11 faults=0

M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED
$ M5_CHANGED=out/m9/changed-gpu-512x512-20261124T214847Z scripts/m5-gpu-verify.sh out/m9/gpu-m1/gpu-512x512-20261124T214847Z.proof tests/requests/gpt2-512x512.txt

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
    Finished `release` profile [optimized] target(s) in 0.04s
        0.06 real         0.02 user         0.02 sys
            56115200  maximum resident set size

## The proof made on the GPU machine, verified here against the recorded model commitment
$ /usr/bin/time -l crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-512x512-20261124T214847Z.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a 2>&1 && echo 'exit code 0'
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
        0.16 real         0.04 user         0.01 sys
             8323072  maximum resident set size
             7061864  peak memory footprint
exit code 0

## The changed copies, each with one thing changed
$ python3 -I tests/m5/change.py out/m9/gpu-m1/gpu-512x512-20261124T214847Z.proof tests/requests/gpt2-512x512.txt out/m9/changed-gpu-512x512-20261124T214847Z
in out/m9/changed-gpu-512x512-20261124T214847Z:
  commitment.txt: the request with the first digit of the commitment changed
  semantics.txt: the request with another semantics identifier
  prompt.txt: the request with prompt token 0 changed from 464 to 465
  reply.txt: the request with reply token 511 changed from 373 to 374
  public-values.proof: the proof file with the last reply token changed in its public values, as in reply.txt
  flipped.proof: the proof file with one bit of byte 638377 of 1276755 changed
  half.proof: the first 638377 bytes of the proof file
  short.proof: the proof file without its last byte

## The verifier on the proof, on changed claims, changed public values, a changed and two truncated proofs, and a caller who contradicts the request
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-512x512-20261124T214847Z.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v1 --mode checked
VERIFIED
CASE 1 pass: accepted, exit code 0
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-512x512-20261124T214847Z.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --mode plain
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
CASE 2 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-512x512-20261124T214847Z.proof --request out/m9/changed-gpu-512x512-20261124T214847Z/commitment.txt --commitment 0143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-commitment: the proof is about another claim: another model commitment
CASE 3 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-512x512-20261124T214847Z.proof --request out/m9/changed-gpu-512x512-20261124T214847Z/semantics.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v2
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
CASE 4 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-512x512-20261124T214847Z.proof --request out/m9/changed-gpu-512x512-20261124T214847Z/prompt.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 464, expected 465
CASE 5 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-512x512-20261124T214847Z.proof --request out/m9/changed-gpu-512x512-20261124T214847Z/reply.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-reply: the proof is about another claim: reply token 511 is 373, expected 374
CASE 6 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/changed-gpu-512x512-20261124T214847Z/public-values.proof --request out/m9/changed-gpu-512x512-20261124T214847Z/reply.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED public-values: the public values in the file are not those the proof commits to
CASE 7 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/changed-gpu-512x512-20261124T214847Z/flipped.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
CASE 8 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/changed-gpu-512x512-20261124T214847Z/half.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED file: not a proof file: io error: unexpected end of file
CASE 9 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/changed-gpu-512x512-20261124T214847Z/short.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED file: not a proof file: io error: unexpected end of file
CASE 10 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-512x512-20261124T214847Z.proof --request tests/requests/gpt2-512x512.txt --commitment 0143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED request: the request file names another model commitment than --commitment
CASE 11 pass: refused for the expected reason, exit code 1
VERIFIER cases=11 faults=0

M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED
$ M5_CHANGED=out/m9/changed-gpu-16x16-20261124T213035Z scripts/m5-gpu-verify.sh out/m9/gpu-m2/gpu-16x16-20261124T213035Z.proof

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
    Finished `release` profile [optimized] target(s) in 0.04s
        0.06 real         0.02 user         0.02 sys
            54181888  maximum resident set size

## The proof made on the GPU machine, verified here against the recorded model commitment
$ /usr/bin/time -l crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m2/gpu-16x16-20261124T213035Z.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a 2>&1 && echo 'exit code 0'
expected program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5, guest file of 202456 bytes with sha256 c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c, SP1 6.10.0
expected claim: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
proof file: 1272787 bytes, sha256 efb47e7555f5f1624b88d271b6248baa6846559a7580b09e97a913308cd22b9a
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 218 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 186 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 15738d5839a06212819e900f949016143a22be1fbb5ac562bbf6783bf97c0466 (a test aid)
VERIFIED
        0.16 real         0.04 user         0.01 sys
             7766016  maximum resident set size
             6504808  peak memory footprint
exit code 0

## The changed copies, each with one thing changed
$ python3 -I tests/m5/change.py out/m9/gpu-m2/gpu-16x16-20261124T213035Z.proof tests/requests/gpt2-16x16.txt out/m9/changed-gpu-16x16-20261124T213035Z
in out/m9/changed-gpu-16x16-20261124T213035Z:
  commitment.txt: the request with the first digit of the commitment changed
  semantics.txt: the request with another semantics identifier
  prompt.txt: the request with prompt token 0 changed from 464 to 465
  reply.txt: the request with reply token 15 changed from 553 to 554
  public-values.proof: the proof file with the last reply token changed in its public values, as in reply.txt
  flipped.proof: the proof file with one bit of byte 636393 of 1272787 changed
  half.proof: the first 636393 bytes of the proof file
  short.proof: the proof file without its last byte

## The verifier on the proof, on changed claims, changed public values, a changed and two truncated proofs, and a caller who contradicts the request
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m2/gpu-16x16-20261124T213035Z.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v1 --mode checked
VERIFIED
CASE 1 pass: accepted, exit code 0
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m2/gpu-16x16-20261124T213035Z.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --mode plain
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
CASE 2 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m2/gpu-16x16-20261124T213035Z.proof --request out/m9/changed-gpu-16x16-20261124T213035Z/commitment.txt --commitment 0143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-commitment: the proof is about another claim: another model commitment
CASE 3 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m2/gpu-16x16-20261124T213035Z.proof --request out/m9/changed-gpu-16x16-20261124T213035Z/semantics.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v2
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
CASE 4 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m2/gpu-16x16-20261124T213035Z.proof --request out/m9/changed-gpu-16x16-20261124T213035Z/prompt.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 464, expected 465
CASE 5 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m2/gpu-16x16-20261124T213035Z.proof --request out/m9/changed-gpu-16x16-20261124T213035Z/reply.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-reply: the proof is about another claim: reply token 15 is 553, expected 554
CASE 6 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/changed-gpu-16x16-20261124T213035Z/public-values.proof --request out/m9/changed-gpu-16x16-20261124T213035Z/reply.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED public-values: the public values in the file are not those the proof commits to
CASE 7 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/changed-gpu-16x16-20261124T213035Z/flipped.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
CASE 8 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/changed-gpu-16x16-20261124T213035Z/half.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED file: not a proof file: io error: unexpected end of file
CASE 9 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/changed-gpu-16x16-20261124T213035Z/short.proof --request tests/requests/gpt2-16x16.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED file: not a proof file: io error: unexpected end of file
CASE 10 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m2/gpu-16x16-20261124T213035Z.proof --request tests/requests/gpt2-16x16.txt --commitment 0143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED request: the request file names another model commitment than --commitment
CASE 11 pass: refused for the expected reason, exit code 1
VERIFIER cases=11 faults=0

M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED
$ target/release/intgpt2 make-request --weights tests/fixtures/synth-c.bin --tokens tests/fixtures/synth-c.tokens.txt --id s0 --prompt 4 --new 5 > out/m9/smallest.txt && cat out/m9/smallest.txt
# A request: the first 4 tokens of sequence s0 of tests/fixtures/synth-c.tokens.txt as the prompt,
# and the greedy reply of 5 tokens that the integer model with this commitment
# writes to them. Made by: intgpt2 make-request (crates/host).
commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4
semantics intgpt2-v1
prompt 13 35 13 13
reply 29 29 29 29 29
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m1/gpu-smallest-20261124T210255Z.proof --request out/m9/smallest.txt --commitment $(sed -n 's/^commitment //p' tests/fixtures/synth-c.greedy.txt); echo "exit code $?"
expected program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5, guest file of 202456 bytes with sha256 c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c, SP1 6.10.0
expected claim: mode checked commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 semantics intgpt2-v1 prompt 4 tokens reply 5 tokens
proof file: 1272695 bytes, sha256 13af2014c8f305bd2cbb0c48c75122099b2c2361ee73867957683ff95062775d
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 126 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 94 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values bc3385612cee950d06b707667671472e73ddbf13d70ca732446b044f71370519 (a test aid)
VERIFIED
exit code 0
$ crates/verifier/target/release/intgpt2-verify --proof out/m9/gpu-m2/gpu-smallest-20261124T213035Z.proof --request out/m9/smallest.txt --commitment $(sed -n 's/^commitment //p' tests/fixtures/synth-c.greedy.txt); echo "exit code $?"
expected program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5, guest file of 202456 bytes with sha256 c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c, SP1 6.10.0
expected claim: mode checked commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 semantics intgpt2-v1 prompt 4 tokens reply 5 tokens
proof file: 1272695 bytes, sha256 5393655c3639729115512f5ce3514f5722b552ff4e9585f50898d450172b0569
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 126 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 94 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values bc3385612cee950d06b707667671472e73ddbf13d70ca732446b044f71370519 (a test aid)
VERIFIED
exit code 0
```

### 7. The bundle, made again at the commit it was made from

```
$ git checkout -q f227c88 && git status --short | wc -l
       0
$ scripts/m5-bundle.sh 16x16 2>&1 | tail -4
           669  m5-bundle/SHA256SUMS
wrote out/m5/m5-bundle.tar: 149340160 bytes, sha256 4473252953aeb791e0a812cd1707bb4a48b5f3406b3a11d01f604e73865e1bd3
On the rented GPU machine: tar xf m5-bundle.tar && cd m5-bundle && sha256sum -c SHA256SUMS &&
tar xf repo.tar && cd zkvm-inference && scripts/m5-gpu-setup.sh ..    (README.md, "Set up", M5)
$ shasum -a 256 out/m5/m5-bundle.tar <the working copy of this repository>/out/m9/m5-bundle-16x16.tar
4473252953aeb791e0a812cd1707bb4a48b5f3406b3a11d01f604e73865e1bd3  out/m5/m5-bundle.tar
4473252953aeb791e0a812cd1707bb4a48b5f3406b3a11d01f604e73865e1bd3  <the working copy of this repository>/out/m9/m5-bundle-16x16.tar
$ git checkout -q m9-feed-gpu-2026-11-25 && git diff --stat f227c88 HEAD -- scripts crates
 crates/README.md | 6 ++++++
 1 file changed, 6 insertions(+)
```

### 8. The figures derived

Run on this file once it was written, in the working copy, with the programs and scripts of the recorded commit. The
first command reads this file and, for `--beside`, the record of M8; the second reads the serving times of
`research/runs/serving-time.md` and the proofs of this file, and gives each proof of 16 + 16 tokens its own multiple.
The projections that the first prints start from the first proof of 16 + 16 tokens in the file, R1, whose
configuration is not that of the full request (R5's); they are printed as the script prints them for every record,
and this record quotes none of them.

```
$ python3 -I model/m5_proof.py --m9
measured inputs: research/runs/M9-exit-test.md; cycles and PGU of GPT-2 124M: research/runs/M3-exit-test.md and research/runs/M7-exit-test.md, as the line of each proof says
== every proof of the file (times, bytes and memory measured; GB = 10^9 bytes, derived)
  1. GPT-2 124M, 16 + 16 tokens, mode checked, prover cuda, compressed
     proving 510.109 s; setting up the key 10.455 s; building SP1's client 0.669 s; one verification by SP1's client 0.074 s
     proof 1,272,787 bytes; public values 218 bytes; peak resident memory of the proving process 453,144,576 bytes = 0.45 GB
     peak resident memory of the GPU server, another process: 24,816,803,840 bytes = 24.82 GB
     3,188,878,237 cycles and 4,347,023,801 PGU (measured, the record of milestone M7, step 3e): 6,251,366 cycles and 8,521,755 PGU per second of proving (derived)
  2. a synthetic model (5,944 bytes of weights), 4 + 5 tokens, mode checked, prover cuda, compressed
     proving 1.701 s; setting up the key 10.474 s; building SP1's client 0.928 s; one verification by SP1's client 0.073 s
     proof 1,272,695 bytes; public values 126 bytes; peak resident memory of the proving process 37,773,312 bytes = 0.04 GB
     peak resident memory of the GPU server, another process: 12,547,014,656 bytes = 12.55 GB
     cycles not counted
  3. GPT-2 124M, 16 + 16 tokens, mode checked, prover cuda, compressed
     proving 544.724 s; setting up the key 10.785 s; building SP1's client 0.677 s; one verification by SP1's client 0.046 s
     proof 1,272,787 bytes; public values 218 bytes; peak resident memory of the proving process 451,870,720 bytes = 0.45 GB
     peak resident memory of the GPU server, another process: 24,777,297,920 bytes = 24.78 GB
     3,188,878,237 cycles and 4,347,023,801 PGU (measured, the record of milestone M7, step 3e): 5,854,117 cycles and 7,980,232 PGU per second of proving (derived)
  4. GPT-2 124M, 16 + 16 tokens, mode checked, prover cuda, compressed
     proving 680.151 s; setting up the key 11.122 s; building SP1's client 0.688 s; one verification by SP1's client 0.038 s
     proof 1,272,787 bytes; public values 218 bytes; peak resident memory of the proving process 452,734,976 bytes = 0.45 GB
     peak resident memory of the GPU server, another process: 24,856,129,536 bytes = 24.86 GB
     3,188,878,237 cycles and 4,347,023,801 PGU (measured, the record of milestone M7, step 3e): 4,688,486 cycles and 6,391,263 PGU per second of proving (derived)
  5. GPT-2 124M, 16 + 16 tokens, mode checked, prover cuda, compressed
     proving 498.207 s; setting up the key 11.078 s; building SP1's client 0.677 s; one verification by SP1's client 0.074 s
     proof 1,272,787 bytes; public values 218 bytes; peak resident memory of the proving process 452,132,864 bytes = 0.45 GB
     peak resident memory of the GPU server, another process: 25,440,055,296 bytes = 25.44 GB
     3,188,878,237 cycles and 4,347,023,801 PGU (measured, the record of milestone M7, step 3e): 6,400,709 cycles and 8,725,337 PGU per second of proving (derived)
  6. GPT-2 124M, 16 + 16 tokens, mode checked, prover cuda, compressed
     proving 426.886 s; setting up the key 10.580 s; building SP1's client 0.676 s; one verification by SP1's client 0.073 s
     proof 1,272,787 bytes; public values 218 bytes; peak resident memory of the proving process 452,104,192 bytes = 0.45 GB
     peak resident memory of the GPU server, another process: 28,021,403,648 bytes = 28.02 GB
     3,188,878,237 cycles and 4,347,023,801 PGU (measured, the record of milestone M7, step 3e): 7,470,093 cycles and 10,183,102 PGU per second of proving (derived)
  7. GPT-2 124M, 512 + 512 tokens, mode checked, prover cuda, compressed
     proving 2484.701 s; setting up the key 11.712 s; building SP1's client 0.682 s; one verification by SP1's client 0.071 s
     proof 1,276,755 bytes; public values 4,186 bytes; peak resident memory of the proving process 2,022,309,888 bytes = 2.02 GB
     peak resident memory of the GPU server, another process: 32,649,236,480 bytes = 32.65 GB
     18,836,985,890 cycles and 21,618,071,690 PGU (measured, the record of milestone M7, step 3e): 7,581,188 cycles and 8,700,472 PGU per second of proving (derived)
  8. GPT-2 124M, 16 + 16 tokens, mode checked, prover cuda, compressed
     proving 960.820 s; setting up the key 18.353 s; building SP1's client 1.196 s; one verification by SP1's client 0.133 s
     proof 1,272,787 bytes; public values 218 bytes; peak resident memory of the proving process 454,762,496 bytes = 0.45 GB
     peak resident memory of the GPU server, another process: 24,980,197,376 bytes = 24.98 GB
     3,188,878,237 cycles and 4,347,023,801 PGU (measured, the record of milestone M7, step 3e): 3,318,913 cycles and 4,524,285 PGU per second of proving (derived)
  9. a synthetic model (5,944 bytes of weights), 4 + 5 tokens, mode checked, prover cuda, compressed
     proving 3.000 s; setting up the key 18.760 s; building SP1's client 1.306 s; one verification by SP1's client 0.129 s
     proof 1,272,695 bytes; public values 126 bytes; peak resident memory of the proving process 40,894,464 bytes = 0.04 GB
     peak resident memory of the GPU server, another process: 12,434,694,144 bytes = 12.43 GB
     cycles not counted
== projections from the proof of 16 + 16 tokens: 510.109 s of proving (measured), 3,188,878,237 cycles and 4,347,023,801 PGU (measured, the record of milestone M7, step 3e)
  6,251,366 cycles per second and 8,521,755 PGU per second (derived)
  The rate of one proof, applied to the recorded cycles and PGU of another request. The fixed part of a proof is inside the rate, and proving need not grow in proportion to either.
  64 + 64 tokens, 4,240,827,121 cycles and 5,478,469,436 PGU (measured in research/runs/M8-64x64.md, step 64x64): 678 s by cycles, 643 s by PGU, that is 11.3 and 10.7 minutes (projected)
  512 + 512 tokens, 18,836,985,890 cycles and 21,618,071,690 PGU (measured in the record of milestone M7, step 3e): 3,013 s by cycles, 2,537 s by PGU, that is 50.2 and 42.3 minutes (projected)
    proved in 2,484.701 s (measured): 0.825 times the projection by cycles, 0.979 times the one by PGU (derived)
== the proof of 512 + 512 tokens, the full request, beside what the proofs of smaller requests project for it
  proved in 2,484.701 s of proving (measured), that is 41.4 minutes (derived)
  from the proof of 16 + 16 tokens, 510.109 s: 3,013 s by cycles and 2,537 s by PGU, as projected above; the proof took 0.825 and 0.979 times these (derived)
== the largest samples while a proof was made (measured every few seconds; a peak between two samples is not seen; GB derived)
  16x16: GPU memory in use 27,441 MiB; GPU server 24,172,104 KiB = 24.75 GB of resident memory; 103 samples
  smallest: GPU memory in use 4,949 MiB; GPU server 11,701,144 KiB = 11.98 GB of resident memory; 3 samples
  16x16: GPU memory in use 27,441 MiB; GPU server 23,417,676 KiB = 23.98 GB of resident memory; 110 samples
  16x16: GPU memory in use 27,409 MiB; GPU server 24,196,716 KiB = 24.78 GB of resident memory; 137 samples
  16x16: GPU memory in use 27,379 MiB; GPU server 23,159,656 KiB = 23.72 GB of resident memory; 101 samples
  16x16: GPU memory in use 27,315 MiB; GPU server 26,860,372 KiB = 27.51 GB of resident memory; 87 samples
  512x512: GPU memory in use 27,315 MiB; GPU server 31,557,060 KiB = 32.31 GB of resident memory; 500 samples
  16x16: GPU memory in use 27,247 MiB; GPU server 24,069,688 KiB = 24.65 GB of resident memory; 190 samples
  smallest: GPU memory in use 10,613 MiB; GPU server 11,734,800 KiB = 12.02 GB of resident memory; 5 samples
== tables of samples: how busy the GPU was, as nvidia-smi gave it at each sample, over the whole command, the set-up of the key included
  gpu-16x16-20261124T210255Z: 103 samples over 518 s; GPU utilisation 0 % in 20 of them and 90 % or more in 29 (measured), 57.9 % on average over the samples (derived); largest GPU memory in use 27,441 MiB (measured)
    CPU, samples with the GPU at 0 %: 19 of the 102 that have CPU columns; the machine 9.3 % busy on average, of all its CPUs; SP1's GPU server 1120.2 % and the proving command 2.2 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 1 to 89 %: 54 of the 102 that have CPU columns; the machine 11.7 % busy on average, of all its CPUs; SP1's GPU server 1367.3 % and the proving command 0.0 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 90 % or more: 29 of the 102 that have CPU columns; the machine 11.6 % busy on average, of all its CPUs; SP1's GPU server 1347.8 % and the proving command 0.0 % of one CPU on average (samples measured, averages derived)
  gpu-16x16-20261124T211154Z: 110 samples over 554 s; GPU utilisation 0 % in 13 of them and 90 % or more in 39 (measured), 67.0 % on average over the samples (derived); largest GPU memory in use 27,441 MiB (measured)
    CPU, samples with the GPU at 0 %: 13 of the 109 that have CPU columns; the machine 7.1 % busy on average, of all its CPUs; SP1's GPU server 781.5 % and the proving command 0.4 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 1 to 89 %: 58 of the 109 that have CPU columns; the machine 8.4 % busy on average, of all its CPUs; SP1's GPU server 937.5 % and the proving command 0.8 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 90 % or more: 38 of the 109 that have CPU columns; the machine 8.5 % busy on average, of all its CPUs; SP1's GPU server 948.6 % and the proving command 0.0 % of one CPU on average (samples measured, averages derived)
  gpu-16x16-20261124T212114Z: 137 samples over 691 s; GPU utilisation 0 % in 53 of them and 90 % or more in 34 (measured), 42.7 % on average over the samples (derived); largest GPU memory in use 27,409 MiB (measured)
    CPU, samples with the GPU at 0 %: 52 of the 136 that have CPU columns; the machine 6.2 % busy on average, of all its CPUs; SP1's GPU server 650.7 % and the proving command 1.0 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 1 to 89 %: 50 of the 136 that have CPU columns; the machine 6.4 % busy on average, of all its CPUs; SP1's GPU server 650.7 % and the proving command 0.0 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 90 % or more: 34 of the 136 that have CPU columns; the machine 6.4 % busy on average, of all its CPUs; SP1's GPU server 629.0 % and the proving command 0.0 % of one CPU on average (samples measured, averages derived)
  gpu-16x16-20261124T213251Z: 101 samples over 508 s; GPU utilisation 0 % in 10 of them and 90 % or more in 34 (measured), 67.7 % on average over the samples (derived); largest GPU memory in use 27,379 MiB (measured)
    CPU, samples with the GPU at 0 %: 9 of the 100 that have CPU columns; the machine 7.9 % busy on average, of all its CPUs; SP1's GPU server 983.5 % and the proving command 4.0 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 1 to 89 %: 57 of the 100 that have CPU columns; the machine 11.4 % busy on average, of all its CPUs; SP1's GPU server 1302.3 % and the proving command 0.0 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 90 % or more: 34 of the 100 that have CPU columns; the machine 11.6 % busy on average, of all its CPUs; SP1's GPU server 1336.8 % and the proving command 0.0 % of one CPU on average (samples measured, averages derived)
  gpu-16x16-20261124T214125Z: 87 samples over 436 s; GPU utilisation 0 % in 4 of them and 90 % or more in 33 (measured), 74.2 % on average over the samples (derived); largest GPU memory in use 27,315 MiB (measured)
    CPU, samples with the GPU at 0 %: 3 of the 86 that have CPU columns; the machine 1.8 % busy on average, of all its CPUs; SP1's GPU server 117.9 % and the proving command 14.7 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 1 to 89 %: 50 of the 86 that have CPU columns; the machine 15.1 % busy on average, of all its CPUs; SP1's GPU server 1557.7 % and the proving command 0.0 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 90 % or more: 33 of the 86 that have CPU columns; the machine 13.9 % busy on average, of all its CPUs; SP1's GPU server 1567.3 % and the proving command 0.0 % of one CPU on average (samples measured, averages derived)
  gpu-512x512-20261124T214847Z: 500 samples over 2,534 s; GPU utilisation 0 % in 13 of them and 90 % or more in 207 (measured), 75.7 % on average over the samples (derived); largest GPU memory in use 27,315 MiB (measured)
    CPU, samples with the GPU at 0 %: 12 of the 499 that have CPU columns; the machine 4.5 % busy on average, of all its CPUs; SP1's GPU server 109.0 % and the proving command 63.5 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 1 to 89 %: 280 of the 499 that have CPU columns; the machine 11.9 % busy on average, of all its CPUs; SP1's GPU server 1322.1 % and the proving command 0.0 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 90 % or more: 207 of the 499 that have CPU columns; the machine 12.1 % busy on average, of all its CPUs; SP1's GPU server 1349.8 % and the proving command 0.0 % of one CPU on average (samples measured, averages derived)
  gpu-smallest-20261124T210255Z: 3 samples over 11 s; GPU utilisation 0 % in 3 of them and 90 % or more in 0 (measured), 0.0 % on average over the samples (derived); largest GPU memory in use 4,949 MiB (measured)
    CPU, samples with the GPU at 0 %: 2 of the 2 that have CPU columns; the machine 1.8 % busy on average, of all its CPUs; SP1's GPU server 122.6 % and the proving command 5.7 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 1 to 89 %: none
    CPU, samples with the GPU at 90 % or more: none
  gpu-16x16-20261124T213035Z: 190 samples over 979 s; GPU utilisation 0 % in 77 of them and 90 % or more in 38 (measured), 39.3 % on average over the samples (derived); largest GPU memory in use 27,247 MiB (measured)
    CPU, samples with the GPU at 0 %: 76 of the 189 that have CPU columns; the machine 6.0 % busy on average, of all its CPUs; SP1's GPU server 1000.2 % and the proving command 0.1 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 1 to 89 %: 75 of the 189 that have CPU columns; the machine 6.8 % busy on average, of all its CPUs; SP1's GPU server 1197.5 % and the proving command 0.8 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 90 % or more: 38 of the 189 that have CPU columns; the machine 7.2 % busy on average, of all its CPUs; SP1's GPU server 1255.9 % and the proving command 0.0 % of one CPU on average (samples measured, averages derived)
  gpu-smallest-20261124T213035Z: 5 samples over 21 s; GPU utilisation 0 % in 4 of them and 90 % or more in 0 (measured), 0.2 % on average over the samples (derived); largest GPU memory in use 10,613 MiB (measured)
    CPU, samples with the GPU at 0 %: 3 of the 4 that have CPU columns; the machine 1.1 % busy on average, of all its CPUs; SP1's GPU server 125.2 % and the proving command 4.2 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 1 to 89 %: 1 of the 4 that have CPU columns; the machine 1.3 % busy on average, of all its CPUs; SP1's GPU server 131.5 % and the proving command 0.0 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 90 % or more: none
== every proof of GPT-2 124M with the configuration of its run (its RUN line; proving times, samples and counters measured; averages, shares and ratios derived). One proof of each configuration: a ratio between two of them is of two runs, not of two configurations
  m1-R1, 16 + 16 tokens: every CPU; the container's quota 40.96 CPUs; SP1's defaults; SP1's log raised by RUST_LOG
     proving 510.109 s, 1.000 times the first proof of this request on machine m1 (m1-R1); 103 samples: the GPU 57.9 % on average, at 0 % in 20 of them (19.4 %); CPUs used on average: the container 13.09, the GPU server 13.18; throttled in 14 of 5,181 periods (0.3 %)
  m1-R2, 16 + 16 tokens: 20 CPUs (0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19); the container's quota 40.96 CPUs; SP1's defaults; SP1's log raised by RUST_LOG
     proving 544.724 s, 1.068 times the first proof of this request on machine m1 (m1-R1); 110 samples: the GPU 67.0 % on average, at 0 % in 13 of them (11.8 %); CPUs used on average: the container 9.18, the GPU server 9.23; throttled in 0 of 5,537 periods (0.0 %)
  m1-R3, 16 + 16 tokens: 10 CPUs (0,1,2,3,4,5,6,7,8,9); the container's quota 40.96 CPUs; SP1's defaults; SP1's log raised by RUST_LOG
     proving 680.151 s, 1.333 times the first proof of this request on machine m1 (m1-R1); 137 samples: the GPU 42.7 % on average, at 0 % in 53 of them (38.7 %); CPUs used on average: the container 6.44, the GPU server 6.45; throttled in 0 of 6,908 periods (0.0 %)
  m1-R4, 16 + 16 tokens: every CPU; the container's quota 40.96 CPUs; SP1_WORKER_VERIFY_INTERMEDIATES=false, SP1_WORKER_USE_FIXED_PK=true; SP1's log raised by RUST_LOG
     proving 498.207 s, 0.977 times the first proof of this request on machine m1 (m1-R1); 101 samples: the GPU 67.7 % on average, at 0 % in 10 of them (9.9 %); CPUs used on average: the container 12.80, the GPU server 12.88; throttled in 11 of 5,081 periods (0.2 %)
  m1-R5, 16 + 16 tokens: every CPU; the container's quota 40.96 CPUs; SP1_WORKER_VERIFY_INTERMEDIATES=false, SP1_WORKER_USE_FIXED_PK=true, SP1_WORKER_NUM_CORE_WORKERS=8; SP1's log raised by RUST_LOG
     proving 426.886 s, 0.837 times the first proof of this request on machine m1 (m1-R1); 87 samples: the GPU 74.2 % on average, at 0 % in 4 of them (4.6 %); CPUs used on average: the container 15.14, the GPU server 15.28; throttled in 31 of 4,367 periods (0.7 %)
  m1-full, 512 + 512 tokens: every CPU; the container's quota 40.96 CPUs; SP1_WORKER_VERIFY_INTERMEDIATES=false, SP1_WORKER_USE_FIXED_PK=true, SP1_WORKER_NUM_CORE_WORKERS=8; SP1's log raised by RUST_LOG
     proving 2,484.701 s, 1.000 times the first proof of this request on machine m1 (m1-full); 500 samples: the GPU 75.7 % on average, at 0 % in 13 of them (2.6 %); CPUs used on average: the container 13.08, the GPU server 13.24; throttled in 38 of 25,336 periods (0.1 %)
  m2-R1, 16 + 16 tokens: every CPU; the container's quota 23.04 CPUs; SP1's defaults; SP1's log raised by RUST_LOG
     proving 960.820 s, 1.000 times the first proof of this request on machine m2 (m2-R1); 190 samples: the GPU 39.3 % on average, at 0 % in 77 of them (40.5 %); CPUs used on average: the container 11.28, the GPU server 11.30; throttled in 1,226 of 9,787 periods (12.5 %)
  16 + 16 tokens, the first proof on each of two machines, with the same settings: m1-R1 510.109 s, m2-R1 960.820 s; m1-R1 over m2-R1 0.531, m2-R1 over m1-R1 1.884
  As a table:
  | Run | Tokens | CPUs | Settings | Proving, s | Over the first on its machine | GPU, mean % | Samples at 0 %, % | Container CPUs, mean | GPU server CPUs, mean | Periods throttled |
  |---|---|---|---|---|---|---|---|---|---|---|
  | m1-R1 | 16 + 16 | all | SP1's defaults | 510.109 | 1.000 | 57.9 | 19.4 | 13.09 | 13.18 | 0.3 % |
  | m1-R2 | 16 + 16 | 20 | SP1's defaults | 544.724 | 1.068 | 67.0 | 11.8 | 9.18 | 9.23 | 0.0 % |
  | m1-R3 | 16 + 16 | 10 | SP1's defaults | 680.151 | 1.333 | 42.7 | 38.7 | 6.44 | 6.45 | 0.0 % |
  | m1-R4 | 16 + 16 | all | SP1_WORKER_VERIFY_INTERMEDIATES=false, SP1_WORKER_USE_FIXED_PK=true | 498.207 | 0.977 | 67.7 | 9.9 | 12.80 | 12.88 | 0.2 % |
  | m1-R5 | 16 + 16 | all | SP1_WORKER_VERIFY_INTERMEDIATES=false, SP1_WORKER_USE_FIXED_PK=true, SP1_WORKER_NUM_CORE_WORKERS=8 | 426.886 | 0.837 | 74.2 | 4.6 | 15.14 | 15.28 | 0.7 % |
  | m1-full | 512 + 512 | all | SP1_WORKER_VERIFY_INTERMEDIATES=false, SP1_WORKER_USE_FIXED_PK=true, SP1_WORKER_NUM_CORE_WORKERS=8 | 2,484.701 | 1.000 | 75.7 | 2.6 | 13.08 | 13.24 | 0.1 % |
  | m2-R1 | 16 + 16 | all | SP1's defaults | 960.820 | 1.000 | 39.3 | 40.5 | 11.28 | 11.30 | 12.5 % |
== each proof beside the proof of the same request by the same program in the other record (proving times measured, ratios derived; one proof each, so a ratio is of two runs)
  16 + 16 tokens: 510.109 s of proving here, 893.255 s there: 0.571 times
  16 + 16 tokens: 544.724 s of proving here, 893.255 s there: 0.610 times
  16 + 16 tokens: 680.151 s of proving here, 893.255 s there: 0.761 times
  16 + 16 tokens: 498.207 s of proving here, 893.255 s there: 0.558 times
  16 + 16 tokens: 426.886 s of proving here, 893.255 s there: 0.478 times
  512 + 512 tokens: 2,484.701 s of proving here, 4,673.533 s there: 0.532 times
  16 + 16 tokens: 960.820 s of proving here, 893.255 s there: 1.076 times
== SP1's own lines while each proof was made (the option --log; level info), with the seconds since the line before (times measured, differences derived)
  Between two of these lines SP1 prints nothing at this level.
  smallest: 8 lines over 12.557 s
         0.000  initializing cuda prover
         0.282  Failed to remove orphaned socket: No such file or directory (os error 2)
         0.000  Server listening @ /tmp/sp1-cuda-0.sock
         0.026  Connection accepted
        10.445  Running setup
         0.030  starting proof generation mode=Compressed
         0.000  Proving with mode: Compressed
         1.774  Destroying key
  16x16: 37 lines over 2,731.833 s
         0.000  initializing cuda prover
         0.282  Server listening @ /tmp/sp1-cuda-0.sock
         0.027  Connection accepted
        10.419  Running setup
         0.036  starting proof generation mode=Compressed
         0.448  Proving with mode: Compressed
       509.735  Destroying key
         3.872  initializing cuda prover
         0.284  Server listening @ /tmp/sp1-cuda-0.sock
         0.027  Connection accepted
        10.750  Running setup
         0.034  starting proof generation mode=Compressed
         0.493  Proving with mode: Compressed
       544.278  Destroying key
         4.053  initializing cuda prover
         0.268  Server listening @ /tmp/sp1-cuda-0.sock
         0.036  Connection accepted
        11.083  Running setup
         0.038  starting proof generation mode=Compressed
         0.757  Proving with mode: Compressed
       679.433  Destroying key
         3.822  initializing cuda prover
         0.277  Server listening @ /tmp/sp1-cuda-0.sock
         0.036  Connection accepted
        11.044  Running setup
         0.034  starting proof generation mode=Compressed
         0.474  Proving with mode: Compressed
         4.484  ProveShard{proof_id=proof_01m87qm1tqe5hs7ve39b76k7pz task_id=local_worker_01m87qm4k7ff9t89cp1vsjhx70}: sp1_prover::worker::prover::core: Initializing fixed PK cache
       493.324  Destroying key
         4.128  initializing cuda prover
         0.282  Server listening @ /tmp/sp1-cuda-0.sock
         0.033  Connection accepted
        10.548  Running setup
         0.033  starting proof generation mode=Compressed
         0.686  Proving with mode: Compressed
         4.649  ProveShard{proof_id=proof_01m87r3qa5fx982am17bdzbk5y task_id=local_worker_01m87r3skqe319nkvxnkd01x4a}: sp1_prover::worker::prover::core: Initializing fixed PK cache
       421.624  Destroying key
  512x512: 8 lines over 2,496.809 s
         0.000  initializing cuda prover
         0.306  Server listening @ /tmp/sp1-cuda-0.sock
         0.019  Connection accepted
        11.682  Running setup
         0.030  starting proof generation mode=Compressed
         2.861  Proving with mode: Compressed
        10.809  ProveShard{proof_id=proof_01m87rjcytfpsb8dj64s49851f task_id=local_worker_01m87rjntffp8s7e8q0rbc919f}: sp1_prover::worker::prover::core: Initializing fixed PK cache
      2471.104  Destroying key
  smallest: 8 lines over 22.485 s
         0.000  initializing cuda prover
         0.497  Failed to remove orphaned socket: No such file or directory (os error 2)
         0.000  Server listening @ /tmp/sp1-cuda-0.sock
         0.096  Connection accepted
        18.686  Running setup
         0.075  starting proof generation mode=Compressed
         0.000  Proving with mode: Compressed
         3.130  Destroying key
  16x16: 7 lines over 979.803 s
         0.000  initializing cuda prover
         0.489  Server listening @ /tmp/sp1-cuda-0.sock
         0.007  Connection accepted
        18.279  Running setup
         0.074  starting proof generation mode=Compressed
         0.989  Proving with mode: Compressed
       959.965  Destroying key
== wall time, largest resident set and, where shown, peak memory footprint of every command shown with /usr/bin/time -l (measured; GB = 10^9 bytes, derived)
      0.24 s      58,245,120 bytes =  0.06 GB  /usr/bin/time -l env -u PROTOC cargo build --release --locke ... '^(warning|error|    Finished)| real |maximum resident'
      0.32 s       8,486,912 bytes =  0.01 GB; footprint 0.01 GB  /usr/bin/time -l crates/verifier/target/release/intgpt2-veri ... 9d6e7ee972e6bbb3901a8d93500a 2>&1 && echo 'exit code 0'
      0.06 s      56,000,512 bytes =  0.06 GB  /usr/bin/time -l env -u PROTOC cargo build --release --locke ... '^(warning|error|    Finished)| real |maximum resident'
      0.17 s       8,028,160 bytes =  0.01 GB; footprint 0.01 GB  /usr/bin/time -l crates/verifier/target/release/intgpt2-veri ... 9d6e7ee972e6bbb3901a8d93500a 2>&1 && echo 'exit code 0'
      0.06 s      56,000,512 bytes =  0.06 GB  /usr/bin/time -l env -u PROTOC cargo build --release --locke ... '^(warning|error|    Finished)| real |maximum resident'
      0.16 s       8,175,616 bytes =  0.01 GB; footprint 0.01 GB  /usr/bin/time -l crates/verifier/target/release/intgpt2-veri ... 9d6e7ee972e6bbb3901a8d93500a 2>&1 && echo 'exit code 0'
      0.06 s      55,934,976 bytes =  0.06 GB  /usr/bin/time -l env -u PROTOC cargo build --release --locke ... '^(warning|error|    Finished)| real |maximum resident'
      0.17 s       8,028,160 bytes =  0.01 GB; footprint 0.01 GB  /usr/bin/time -l crates/verifier/target/release/intgpt2-veri ... 9d6e7ee972e6bbb3901a8d93500a 2>&1 && echo 'exit code 0'
      0.06 s      55,951,360 bytes =  0.06 GB  /usr/bin/time -l env -u PROTOC cargo build --release --locke ... '^(warning|error|    Finished)| real |maximum resident'
      0.16 s       8,093,696 bytes =  0.01 GB; footprint 0.01 GB  /usr/bin/time -l crates/verifier/target/release/intgpt2-veri ... 9d6e7ee972e6bbb3901a8d93500a 2>&1 && echo 'exit code 0'
      0.06 s      56,115,200 bytes =  0.06 GB  /usr/bin/time -l env -u PROTOC cargo build --release --locke ... '^(warning|error|    Finished)| real |maximum resident'
      0.16 s       8,323,072 bytes =  0.01 GB; footprint 0.01 GB  /usr/bin/time -l crates/verifier/target/release/intgpt2-veri ... 9d6e7ee972e6bbb3901a8d93500a 2>&1 && echo 'exit code 0'
      0.06 s      54,181,888 bytes =  0.05 GB  /usr/bin/time -l env -u PROTOC cargo build --release --locke ... '^(warning|error|    Finished)| real |maximum resident'
      0.16 s       7,766,016 bytes =  0.01 GB; footprint 0.01 GB  /usr/bin/time -l crates/verifier/target/release/intgpt2-veri ... 9d6e7ee972e6bbb3901a8d93500a 2>&1 && echo 'exit code 0'
$ python3 -I model/serving.py --proofs research/runs/M9-exit-test.md
measured inputs: serving research/runs/serving-time.md; proving research/runs/M9-exit-test.md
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
      proved in 510.109 s of proving (measured, research/runs/M9-exit-test.md): multiple 1.22 x 10^6 at the faster level, 1.22 x 10^6 over all runs
      proved in 544.724 s of proving (measured, research/runs/M9-exit-test.md): multiple 1.31 x 10^6 at the faster level, 1.30 x 10^6 over all runs
      proved in 680.151 s of proving (measured, research/runs/M9-exit-test.md): multiple 1.63 x 10^6 at the faster level, 1.63 x 10^6 over all runs
      proved in 498.207 s of proving (measured, research/runs/M9-exit-test.md): multiple 1.20 x 10^6 at the faster level, 1.19 x 10^6 over all runs
      proved in 426.886 s of proving (measured, research/runs/M9-exit-test.md): multiple 1.02 x 10^6 at the faster level, 1.02 x 10^6 over all runs
      proved in 960.820 s of proving (measured, research/runs/M9-exit-test.md): multiple 2.30 x 10^6 at the faster level, 2.30 x 10^6 over all runs
  64 + 64 tokens: b = 1.4106e-03 s at max_num_seqs 1024, the faster of 256, 1024; 1.4881e-03 s over all 6 timed runs
      no proof of 64 + 64 tokens in M9-exit-test.md
  512 + 512 tokens: b = 3.0962e-02 s at max_num_seqs 1024, the faster of 256, 1024; 3.1219e-02 s over all 6 timed runs
      proved in 2484.701 s of proving (measured, research/runs/M9-exit-test.md): multiple 8.02 x 10^4 at the faster level, 7.96 x 10^4 over all runs
== one request served alone, a batch of one: not the yardstick, which serves at full load (mean of the runs measured; the rest derived)
  16 + 16 tokens: 0.0209 s at max_num_seqs 256 (5 runs); 0.0216 s at max_num_seqs 1024 (5 runs); mean 0.0212 s
  64 + 64 tokens: 0.0700 s at max_num_seqs 256 (5 runs); 0.0710 s at max_num_seqs 1024 (5 runs); mean 0.0705 s
  512 + 512 tokens: 0.6650 s at max_num_seqs 256 (5 runs); 0.5895 s at max_num_seqs 1024 (5 runs); mean 0.6273 s; proving over it 3.96 x 10^3
== ratios (derived)
  16 + 16 tokens: slowest over fastest timed run at max_num_seqs 1024: 1.110; b at 1024 over b at 256: 0.994; one request alone over b: 51.0
  64 + 64 tokens: slowest over fastest timed run at max_num_seqs 1024: 1.005; b at 1024 over b at 256: 0.901; one request alone over b: 50.0
  512 + 512 tokens: slowest over fastest timed run at max_num_seqs 1024: 1.008; b at 1024 over b at 256: 0.984; one request alone over b: 20.3
== the GPU in the samples of nvidia-smi, one about every second (measured; counts and averages derived)
  1358 samples from 2026/11/23 18:03:30.612 to 2026/11/23 18:26:10.858; 1335 of them with GPU memory in use, in 2 stretches
  stretch 1, 2026/11/23 18:03:39.617 to 2026/11/23 18:09:56.822: 378 samples, utilisation 58.8 % on average, 90 % or more in 1, 70 % or more in 193, 0 % in 10; at most 41,679 MiB
  stretch 2, 2026/11/23 18:10:09.826 to 2026/11/23 18:26:08.786: 957 samples, utilisation 71.1 % on average, 90 % or more in 3, 70 % or more in 739, 0 % in 9; at most 41,723 MiB
  all stretches: utilisation 67.7 % on average, 90 % or more in 4 of 1335 samples. The stretches include loading the model, warming up and the requests served alone, not only the timed runs
```

### 9. What the GPU waited for

**What the source and the logs show** (section H15; section 5, times measured, sums, shares and medians derived;
the table at the top, derived by section 8):

- **The card works behind one permit.** SP1's GPU server has one permit for the card, shared by every kind of proof
  (H15), and in each proof here no two permits overlapped (section 5). A core worker makes a shard's record and its
  traces on the CPU, takes the permit, proves the shard, releases it, then (with SP1's defaults) verifies that proof
  on the CPU and runs the shard's normalize program on the CPU before the normalize proof takes the permit; four core
  workers by default (H15).
- **With SP1's defaults the GPU was idle mostly while no proof held the permit.** Of the samples with the GPU at 0 %
  inside the proving, the permit was free in 9 of 17 on machine 1 (R1) and in 58 of 73 on machine 2, the kind of machine
  of M8; with a quarter of the CPUs on machine 1 (R3), in 44 of 50. With the permit free, no shard and no recursion
  proof had its steps on the CPU done: the card waited for the CPU side of SP1's pipeline.
- **Fewer CPUs left the permit free longer; the time it was held hardly changed.** On machine 1 the permit was free for
  70.1 s with every CPU of the container, 103.3 s with 20 CPUs and 204.7 s with 10, and held for 439.6 s, 441.0 s and
  474.8 s; the median core shard held it 0.444 s, 0.442 s and 0.438 s, and took 1.879 s, 1.966 s and 2.606 s from the
  start of its record on the CPU to taking the permit.
- **More core workers kept the permit busy.** With eight core workers and the settings of R4 (R5), 7.28 tasks of core
  shards were in flight on average, against 3.52 to 3.68 with four; the permit was held 98.8 % of the 426.273 s of
  proving and free 5.1 s, and one sample of the 84 inside the proving had the GPU at 0 %. The median time from the start
  of a shard's record to its core permit was longer, 2.964 s; the lines of section 5 do not divide it, and with eight
  core workers and the four pinned buffers of the core prover (H15) a shard may wait there for a buffer or for the
  permit, which the lines cannot tell apart. The card was rarely without work. In the full request with the same configuration the permit was held 99.5 % of the
  2,481.912 s of proving and free 12.3 s, 7.38 tasks were in flight on average, and 2 of the 489 samples inside the
  proving had the GPU at 0 %, both with the permit free.
- **Inside the permit**, the time before a shard's `Proving shard` line, while its traces were being made and copied
  to the card (they are laid out on the card after that line: H15), was 40.1 s of the 289.9 s that core shards held it
  in R1 and 5.9 s of 267.9 s in R5. For normalize proofs it was 47.4 s and 48.8 s; of the eight chips of the
  recursion, four make their traces on the card, one its main trace on the card and its preprocessed trace on the
  CPU, and three both on the CPU (H15).
- **Per shard, machine 2 was slower on both sides of the permit**: its median core shard took 3.604 s from the start
  of its record to taking the permit (1.879 s on machine 1), 1.068 s between its two permits (0.544 s), and held the
  core permit 0.517 s (0.444 s) and the normalize permit 0.277 s (0.198 s). Its container was throttled in 12.5 % of
  its periods, with a quota of 23.04 CPUs, that of machine 1 in 0.3 %, with 40.96.

**What they do not show (not established):**

- **How much of the time inside the permit the card computed**, and how much it waited for copies between the machine's
  memory and the card or for steps on the CPU inside the proof of a shard: the lines mark only the taking of the
  permit, `Proving shard` and the release. In R1, 1 of the 17 samples at 0 % came after `Proving shard` with the permit
  held; in R3, 6 of 50; on machine 2, 8 of 73.
- **Why machine 2 was slower**, per shard on the CPU and on the card: it differs from machine 1 in its CPUs (another
  model), the quota and throttling of its container, its kernel, its driver and the ECC of its card (the table of
  machines). Machine 1 with 10 CPUs and no throttling still took less per shard from the start of its record to the
  permit (2.606 s) than machine 2 with its quota of 23.04 (3.604 s). One proof on machine 2, and none of these was
  changed alone.
- **What the settings of R4 did.** R4 took 0.977 times the proving time of R1, one proof each; no configuration was run
  twice, so how much two runs of one configuration differ is not known here, and a difference of this size is not
  attributed to the settings. The median gap between a shard's two permits was 0.488 s in R4 against 0.544 s in R1,
  with `SP1_WORKER_VERIFY_INTERMEDIATES=false`, and the median hold of a core permit 0.439 s against 0.444 s, with
  `SP1_WORKER_USE_FIXED_PK=true`. Their part in R5 was not separated from that of the eight core workers. The nearest
  thing to a repeat here is m2-R1 against M8's proof of 16 + 16 tokens: the same settings on the same kind of
  machine, with SP1's log raised and in another rental, 1.076 times (section 8).
- **What `nvidia-smi`'s utilisation says about the card's work**: R2 had a higher average utilisation than R1, 67.0 %
  against 57.9 %, and took longer.
- **Whether the patch of H15 would help** (taking the permit only once a shard's traces are ready): not tried; SP1 was
  not changed.

### 10. The three things the owner asked for, and the stop rules

The owner asked for three things, in this order (`plan/BUILD-PLAN.md`, M9). One proof of each configuration: each
ratio below is of two runs.

1. **A better machine.** With SP1's defaults, 16 + 16 tokens took 510.109 s on machine 1 (a Xeon Gold 6438M host, a
   container of 40.96 CPUs, a card with ECC off, driver 595.91.07) and 960.820 s on machine 2, the kind of machine of
   M8 (a Xeon Platinum 8558 host, 23.04 CPUs, ECC on, driver 570.211.01), where M8 took 893.255 s: machine 1 took 0.531
   times machine 2 and 0.571 times M8 (derived). What made the difference is not established, since the machines differ
   in more than one way; section 9 shows machine 2 slower on both sides of the permit, free 368.3 s against 70.1 s and
   held 591.7 s against 439.6 s (section 5).
2. **Less fully idle time.** The samples with the GPU at 0 %, over each whole command, the set-up of the key included:
   40.5 % on machine 2 with the defaults (32.6 % at M8 on 16 + 16 tokens), 19.4 % on machine 1 with the defaults,
   4.6 % with the configuration of R5 (derived). The permit free: 368.3 s on machine 2, 70.1 s with the defaults on
   machine 1, 5.1 s with R5. In the full request with R5's configuration, 2.6 % of the samples, against 24.3 % at M8;
   the permit was free 12.3 s of 2,481.9 s.
3. **A higher average utilisation.** On average over the samples: 39.3 % on machine 2 with the defaults (42.1 % at M8),
   57.9 % on machine 1 with the defaults, 74.2 % with R5 (derived). In the full request, 75.7 %, against 46.4 % at M8.

**The full request.** With R5's configuration the full request took 2,484.701 s of proving on machine 1, 0.532
times the 4,673.533 s of M8, and its multiple of serving cost became 8.02 x 10^4, from 1.51 x 10^5 (derived; section 8).
One proof, on another machine than M8's and with other settings; which of the two gave how much of the ratio is not
established. Beside it, R5 took 0.478 times the 893.255 s of M8 on 16 + 16 tokens (derived; section 8).

**The stop rules of M9** did not fire: no proof failed, so none twice; the verifier refused no proof, so no setting was
dropped; the reading of part A did not make the runs pointless; and each rental's estimate, with a margin of 30 %, fit
what was left of the cap (the session's report). No change was made to SP1, to the program or to
`crates/verifier/program.txt`; the patch that the reading suggests is written down in H15.

### 11. Tests

In the clone, at the recorded commit: the quick suite, which runs every test that needs no download of GPT-2 and skips,
with `--quick`, the exit tests of milestones M1 to M7 on GPT-2 124M. It holds the tests of everything M9 changed: the
scripts of the GPU machine with their stand-ins (`tests/m5/test_scripts.py`, step 9), `model/m5_proof.py` and
`model/serving.py` on made-up input (`tests/m5/test_m5_proof.py`, `tests/serving/test_serving.py`, steps 1 and 9). M9
changed no program, so the exit tests of M0 to M7 run nothing that it changed.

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
wall time of this script: 222 s
ALL TESTS PASSED
```

### 12. The verifiers, and the round of fixes

Two verifier agents that had not made M9 were started at commit `bea1769`, each in a fresh clone of its own, with no
network downloads and nothing to change outside their clone. Their reports are summarised here; they are not tracked
otherwise.

**Verifier A**, the files and the derived figures: tasks 1 to 5 passed, task 6 failed on one figure.

| Task | Result |
|---|---|
| The SHA-256 of the files of the machines against section 1, and `shasum -a 256 -c sums-mN.txt` | PASS: 44 and 13 `OK`, and the nine `.xz` copies unpack to their files |
| Sections 2, 3 and 4 against the output of their commands | PASS: the 22 commands give their blocks byte for byte |
| Section 5, `--permits` | PASS: byte for byte |
| Section 6, the seven proofs of GPT-2 124M and the two of `synth-c` | PASS: each `M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED`, with the `VERIFIED`, `REFUSED` and `CASE` lines of this record; only times and memory different |
| Section 8, `--m9` and `serving.py --proofs` | PASS: byte for byte |
| Every figure of M9 in the documents, and the words "one proof each" | **failed** on one figure: `research/log.md` gave the time the permit was held with every CPU, 20 and 10 as "between 434 and 475 s", where section 5 gives 439.6 s, 441.0 s and 474.8 s. Noted besides: section 1 said that every file is checked against `sums-mN.txt`, which does not list three files the session made; "42,616 lines at level debug" is R1's count; "the median hold of a core permit stayed 0.439 s" (it was 0.444 s in R1); "which two runs of one configuration may differ by as much" has nothing in M9 behind it, as no configuration was run twice; the ratio of the machines in `RESULTS.md` had its "one proof each" in the next bullet; and four places out of date (`RESULTS.md`, "one proof of each" request; `docs/02-designs.md`, "the two proofs of the full request above"; `CLAUDE.md`, the sizes of the `.prove.txt` files; `plan/PUBLIC-RELEASE-CHECKLIST.md`, "five of 16 + 16") |

**Verifier B**, the review and the light tests: checks 2, 3 and 5 passed, checks 1 and 4 failed.

| Check | Result |
|---|---|
| The citations of section H15 | **failed** on one of 30: "The chips of the recursion make their traces on the GPU" is wrong for three of the eight chips of the recursion's machine, `MemoryConst`, `MemoryVar` and `PublicValues` (`sp1-gpu/crates/tracegen/src/recursion/mod.rs`, 19 to 33 and 65 to 79; `crates/recursion/machine/src/machine.rs`, 89 to 98), and, as round 1 found, for the preprocessed trace of a fourth, `PrefixSumChecks`. The other 29 hold, line numbers included |
| `scripts/m5-gpu-run.sh` and `scripts/m9-gpu-runs.sh` | PASS: `tests/m5/test_scripts.py` passed; the settings and the CPU limit reach the server and its executor, the counters are read with the right units, the debug filter drops the lines at level debug and no other, the plan's rule and stop rules are as the plan words them, and the server's environment is printed only for the variables a run set. Noted: the header of `scripts/m9-gpu-runs.sh` said less than its code about the time left (the code keeps a floor of 30 minutes), and two failed runs may be up to six proving commands |
| `model/m5_proof.py` and `model/serving.py --proofs` | PASS: their tests passed; the outputs that the records of M5, M6, M8, M8-64x64 and the serving run quote are the same as before M9, and those of this record are what the scripts print |
| Sections 9 and 10 | **failed** on three sentences: "for normalize proofs, whose traces the card makes itself" repeats the error of H15; "while its traces were being made, copied and laid out on the card" puts the layout before `Proving shard`, which comes before it (`lib.rs`, 985 and 987 to 1003); and in R5 "because a shard now waited for the permit" says more than section 5 shows: splitting the time at the line `Using fixed PK` with a script of its own, the verifier found the step on the CPU about as long in R4 and R5 and the wait after it longer, a wait for a pinned buffer or for the permit, which the lines cannot tell apart. Noted besides: "the permit shows most of it on the CPU side" is a share that no script prints; `main_tracegen` is used by compress proofs, not by every recursion proof; and `docs/README.md` dated the full request 25 Nov 2026, not 24 Nov 2026 (UTC) |
| The rules | PASS: nothing of the rentals in a tracked file, no claim of soundness or security, dates as the rules ask, nothing under `crates/` changed but `crates/README.md`, `crates/verifier/program.txt` unchanged |

**The first round of fixes**, in the commit after `bea1769`:

- `research/log.md`: the time the permit was held is given as 439.6 s, 441.0 s and 474.8 s, one proof each; and the
  settings of R4 are no longer said to be "within what two runs might differ".
- Section H15: three of the eight chips of the recursion make their traces on the CPU, with file and line, and a note
  that the sentence was corrected (round 1 found that a fourth makes its preprocessed trace on the CPU: below);
  `main_tracegen` is used by compress proofs and, with a fixed key, by core shards.
- Section 9: the time before `Proving shard` is that of making the traces and copying them to the card, the layout
  coming after; normalize proofs make the traces of three of their chips on the CPU; in R5 the longer time to the core
  permit is not put down to the permit, since the wait may be for a buffer; the settings of R4 are said to be one proof
  each, with nothing in M9 to say how much two runs of one configuration differ, and the nearest thing to a repeat,
  m2-R1 against M8 (1.076 times), is named; the median hold of a core permit is given for R4 and R1.
- Section 10: the machines' difference is given by the permit's free and held times of section 5, not as a share.
- Section 1 says which three files the machine's list does not cover; "How to read it" gives the lines at level debug
  of every proof of GPT-2 124M, and says what changed after the recorded commit.
- `scripts/m9-gpu-runs.sh`: its header says the time left must hold 1.5 times the larger of 30 minutes and the slowest
  run, and that two failed runs may be up to six proving commands; a test holds the floor
  (`test_the_time_left_holds_at_least_45_minutes`). No code changed.
- `RESULTS.md` (the status, and "one proof each" beside the ratio of the machines), `docs/02-designs.md` (the two
  proofs of the full request of M6 and M8), `CLAUDE.md` (the sizes of the `.prove.txt` files),
  `plan/PUBLIC-RELEASE-CHECKLIST.md` (six proofs of 16 + 16 tokens at M9) and `docs/README.md` (24 Nov 2026, UTC).
- Left as it was: verifier B's split of the time before the core permit at `Using fixed PK` came from a script of its
  own and is not quoted as a figure; adding it to `model/m5_proof.py` is left for a later milestone.

**Round 1**, at `b3ed7c3`. Verifier A passed three of its four tasks: no line inside a block of sections 1 to 8 had
changed, section 8 was still what the scripts print, and each of its points was fixed as above; it failed the fourth on
one place, the sizes of the `.prove.txt` files that `CLAUDE.md` gave and no line of this record does, and noted that
the last command of section 7 now also lists the header of `scripts/m9-gpu-runs.sh`, which the text beside it did not
say, and that R1 with its repeat may be up to twelve proving commands, not six, as each of its runs makes the smallest
proof first. Verifier B passed two of its four checks, the header and test of `scripts/m9-gpu-runs.sh` and the rules, and
failed two on one detail: of the five chips of the recursion that the fix put on the GPU, `PrefixSumChecks` makes only
its main trace there and its preprocessed trace on the CPU (`sp1-gpu/crates/tracegen/src/recursion/prefix_sum_checks.rs`,
12 to 15; the trait's default, `src/lib.rs`, 369 to 371), in H15 and in section 9.

**The second round of fixes**, in the commit after `b3ed7c3`, wording and comments only:

- H15 and section 9: four chips of the recursion make both their traces on the GPU, `PrefixSumChecks` its main trace,
  and three both on the CPU; section 12 says what round 1 found.
- `CLAUDE.md` gives no sizes of the `.prove.txt` files; the text beside the bundle says what changed under `scripts/`
  after the recorded commit; section 1 says who wrote the three files that the machine's list does not cover.
- `scripts/m9-gpu-runs.sh`: its header gives up to twelve proving commands for R1; the comment of its new test says that
  it tries the floor before the first run only.

**Round 2**, at `e149552`: both verifiers passed every check. Verifier A found no line inside a block of sections 1 to 8
changed, only comments changed in the scripts and tests, its round 1 points fixed, and a source for every figure on an
added line, the counts of chips checked in SP1's source. Verifier B found H15's sentence on the chips of the recursion
and section 9's sentence on normalize proofs as the source says, this section's account of its reports accurate, the
header's count of proving commands as the scripts work, and nothing against the rules. It noted one wording of this
section, on the twelve proving commands of R1, which was corrected after round 2 and not checked again.
