# M6 exit test: transcript

Date: the proof was made on 23 Nov 2026 (UTC) on a rented GPU machine and recorded here on 23 Nov 2026 (local
time). **Result: the exit test of M6 in `plan/BUILD-PLAN.md`, "512 + 512 proved and verified; `docs/01` and
`docs/02` updated with measured figures; README states what was measured", is met.**

**What was proved is the checked guest on GPT-2 124M, the full request of 512 + 512 tokens**
(`tests/requests/gpt2-512x512.txt`: the first 512 tokens of the sequence `long1024` of
`tests/prompts/long.tokens.txt` and the integer model's greedy reply of 512 tokens), with SP1 6.10.0's CUDA
prover, as one compressed proof. The guest program is the one of milestone M3, unchanged, and so are the
scripts of milestone M5 that made the proof. Before it, as in every run of the script, the small synthetic
proof. **One proof of one request, made once, on one machine.** These are measurements of this project's
programs, not a benchmark of SP1 or of the card.

**No security claim is made.** `VERIFIED` means that SP1's verifier accepts the proof for the recorded guest
program and that the public values are the claim. A refusal shows that this change was refused, and nothing
about changes that were not tried. `specs/SPEC-0002-checked-matmul.md` is a draft that nobody has reviewed, and
the guest program is unaudited.

**Who ran what.** The commands on the GPU machine were run on 23 Nov 2026 by the session that directs the
build, which rented the machine on the owner's go-ahead in that session and copied the files off it; the
machine has been given back. The build session that writes this rented nothing, paid nothing, contacted nothing
and has no GPU. It read the files that were copied off, verified the proof on the laptop, made the bundle again
and ran the test suite. **What sections 2 to 4 show cannot be run again without such a machine**: it is what the
logs say. The machine is described by its hardware only. Nothing of the rental is recorded: no provider, no
host, no address, no price.

What the exit test asks for, and where it is shown:

| Asked for | Evidence |
|---|---|
| (1) 512 + 512 proved | sections 2 and 3: the set-up ended with `SET UP`; the log of the run has the `RESULT prove` line of the proof of 512 + 512 tokens, 6358.076 s of proving, a compressed proof of 1,276,755 bytes with the SHA-256 `00c8c139941c663fc872221b8340a3f6f68aa76e751b1d990839004df5428aa6`, and `VERIFIED` on that machine |
| (2) and verified | section 5: on this Mac `scripts/m5-gpu-verify.sh` prints `VERIFIED` with exit code 0 against the recorded model commitment and the tracked request, and the 10 changed cases are each refused for the expected reason (`M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED`) |
| (3) `docs/01` and `docs/02` updated with measured figures | `docs/01-baseline.md`, section 6, and `docs/02-designs.md`, "Design 2, proved on a GPU" and its paragraph "What the proof of the full request measured, and what it did not". Their figures are those of sections 3, 4 and 7 here; what was not measured, the time to serve GPT-2 124M among it, is said there, and no cost-versus-serving multiple of GPT-2 124M is stated |
| (4) README states what was measured | `README.md`, the status at the top and "Milestone M6" under "What has been run": one compressed proof of one request, made once on one machine, no security claim, no multiple of serving cost |
| Beside: `model/m5_proof.py` reads this record and sets the proof beside the projections | section 7: `python3 -I model/m5_proof.py --m6` |
| Beside: the whole test suite still passes | section 8 |
| Beside: what P-8 and P-9 had left pending is now D-009 and D-010 in the documents | `research/log.md`, the entry of 23 Nov 2026 on milestone M6, lists the files and what was left as history |

| | |
|---|---|
| GPU machine | one NVIDIA L40S, 46,068 MiB, driver 570.211.01, CUDA 12.8; Ubuntu 24.04.5 LTS container, kernel Linux 5.15.0-186, x86-64; two Intel Xeon Platinum 8558, of which 192 logical CPUs are visible; 99G of disk free; 131,072,000 KiB of `/dev/shm`. All printed by the set-up script (section 2): the same as the machine of part B of M5 (`research/runs/M5-exit-test.md`, section B1), apart from the free disk |
| Limits of that container | not recorded for this run |
| SP1 | release `v6.10.0`, commit `d83ed91`; SP1's GPU server of that release (`sp1-gpu-server --version` in section 2) |
| Guest program | 204,360 bytes, SHA-256 `8b2b9942...bf06`; verifying-key hash `0x0071c455...87fe`; both printed on the GPU machine and here, and the same as in `crates/verifier/program.txt` (sections 2, 3 and 5) |
| This Mac | Apple M4 Pro, macOS (Darwin 24.6.0, arm64), rustc 1.99.0, Python 3.14.7 (section 5) |
| Installed on this Mac | nothing new outside the clone and the caches of cargo and uv. Inside the clone, deleted with it afterwards: `protoc` 29.4 in `.tools/`, the Python environment of `convert/`, GPT-2 124M and the integer weights file, made by the commands of section 6, and the build output |

How to read it:

- **Recorded at commit `520722f` (`520722f97f8885a7cb7fdd468eb515a8ea4af0df`) of branch
  `m6-full-request-2026-11-23`, in one fresh clone**, between 23 Nov 2026 19:44 and 23 Nov 2026 20:19 local
  time. That commit holds every program, script and test that this record runs; after it, documents were
  changed and this file was written, and no program, script or test was. The clone had no downloaded files, no
  Python environment and no build output; what a command needed, the commands above it made. From outside the
  clone came the tools of `README.md`, "Set up", the packages in the caches of cargo and uv, and the ten files
  copied off the GPU machine, which section 1 names and which are not tracked.
- **Order.** The commands of sections 1 and 5 ran first, then those of section 7's first block, then those of
  section 6 and the suite of section 8. The commands of sections 2 to 4 only read the files of the GPU machine
  and were run in the same clone while the suite ran. Section 7's second block was run on this file once it
  was written.
- **The files of the GPU machine**: `gpu-setup.log` (the output of `scripts/m5-gpu-setup.sh`),
  `gpu-run-512x512-20261123T111732Z.log` (the log of `scripts/m5-gpu-run.sh`), and for the two proofs,
  `smallest` and `512x512`, the proof file, the table of samples, and the text output of the proving command
  and of the verifying command, all with the stamp `20261123T111732Z`, the time the run started. Whoever
  repeats this on another machine needs them in `out/m6/gpu`, with the SHA-256 of section 1. The set-up log is
  quoted in part (section 2 has the command that cuts it); the log of the run and the tables of samples are
  quoted whole and hold nothing that had to be taken out. The two text files of each proof are not quoted:
  every one of their lines is a line of the log (section 1, the last command).
- Commands are shown as run from the repository root. `<repo>` stands for the repository root and
  `<the working copy of this repository>` for the checkout that the files were copied from.
- The `RESULT prove` lines and the `SAMPLES` lines are read as in part B of M5 (`research/runs/M5-exit-test.md`,
  part B, "How to read it"). On the GPU machine the executor and the prover run in SP1's GPU server, another
  process, whose peak resident memory is `gpu_server_peak_rss_bytes`; `peak_rss_bytes` is the command's own.
  The processes that the server starts are not read, so the total memory of the machine is not known.
- **GPU memory and utilisation are samples**, one about every 5 s, as `nvidia-smi` gave them at that moment. A
  peak of memory between two samples is not seen, and utilisation is what `nvidia-smi` reports, not a
  measurement of how much of the card's work was useful.
- **Grades** (defined in `README.md`). *Measured*: a figure that a command in the logs or in this record printed
  about its own run. *Derived*: arithmetic on measured figures, done by `model/m5_proof.py`: rates, ratios,
  averages, minutes, GB. *Projected*: the rate of a proof applied to a request that was not proved by it.
- The counts of cycles and of gas of the request are those of milestone M3's record, from SP1's executor.
  SP1's provers report neither. The proof was made without `--count`, so the executor was not run on the GPU
  machine.

**What the logs do not show, as the session that made the run reports it.** These are not in any file that was
read here, except where a section is named:

- The bundle was made with `scripts/m5-bundle.sh 512x512` at commit `a385273`, the head of the branch of M5 and
  the start of this branch, and was 915,578,880 bytes with the SHA-256 `80571b23...f75f0`. Section 6 makes it
  again from that commit and gets that size and that SHA-256, and the file in the working copy has them too;
  that this file is the one copied to the machine, no log prints.
- On the machine the run was started as `scripts/m5-gpu-run.sh 512x512`, with the default cap of 3 hours. The
  first line of the log (section 3) names the request and the cap; it does not print the command.
- The provider's listing gave the same machine as the runs of part B of M5. The logs print the same card,
  memory, driver, CUDA version, kernel, system and processors (sections 2 and 3); that it is the same machine
  they cannot show.
- A first machine rented that morning never finished loading its container and was given back with nothing run
  on it.
- The machine of the run was rented from 10:38Z to 13:41Z on 23 Nov 2026. The run ended at about 13:04:26Z, the
  time of the last `end` line of section 3, and the machine stayed idle from then until it was given back,
  because the session's watcher of the run missed its end.

### 1. The clone, and the files of the GPU machine

A fresh clone at the recorded commit, with nothing uncommitted, and the ten files that were copied off the GPU
machine copied into `out/m6/gpu`, which git ignores. Their SHA-256 below are, file by file, the ten that the
session that made the run reported with the files. The last command prints how many lines of the four text
files of the two proofs are not lines of the log of the run: none, so the log holds them whole (a first form of
this check, with `grep -F -f`, stopped with `grep: out of memory` on the long line of the public values; this
one was run in its place, after section 7's first block).

```
$ git clone -q <the working copy of this repository> clean
$ cd clean
$ git checkout -q m6-full-request-2026-11-23
$ git rev-parse HEAD
520722f97f8885a7cb7fdd468eb515a8ea4af0df
$ git status --short | wc -l
       0
$ mkdir -p out/m6/gpu && cp <the working copy of this repository>/out/m6/gpu/* out/m6/gpu/ && ls out/m6/gpu
gpu-512x512-20261123T111732Z.proof
gpu-512x512-20261123T111732Z.prove.txt
gpu-512x512-20261123T111732Z.samples.csv
gpu-512x512-20261123T111732Z.verify.txt
gpu-run-512x512-20261123T111732Z.log
gpu-setup.log
gpu-smallest-20261123T111732Z.proof
gpu-smallest-20261123T111732Z.prove.txt
gpu-smallest-20261123T111732Z.samples.csv
gpu-smallest-20261123T111732Z.verify.txt
$ shasum -a 256 out/m6/gpu/*
00c8c139941c663fc872221b8340a3f6f68aa76e751b1d990839004df5428aa6  out/m6/gpu/gpu-512x512-20261123T111732Z.proof
b914e80498e86530ad6f154ddca9f393335abdf243788baad68d376ef9069cc0  out/m6/gpu/gpu-512x512-20261123T111732Z.prove.txt
e7f82c7a5a15eb3a7901205f4b6fa238860cc0c14252dd4e260499601c8e029e  out/m6/gpu/gpu-512x512-20261123T111732Z.samples.csv
b5a8d154b76b4dad021b1e1c53917040fd38648de6950cd67ef11e895c0024ea  out/m6/gpu/gpu-512x512-20261123T111732Z.verify.txt
c72156c08bb91c889f3dfb8bbe98798ea08221fce58af14c471f664a716676d8  out/m6/gpu/gpu-run-512x512-20261123T111732Z.log
4d8706ed877a992142d56ac18547a5e15e7eb5c5cd358cd38b9780cfa1d7201c  out/m6/gpu/gpu-setup.log
78dac37554610e3b93247b56e9fc93505e7789f550fde5aa34c837138d0b8f54  out/m6/gpu/gpu-smallest-20261123T111732Z.proof
2f61a83a87bcb4c44edc0968fddb17906f49893933cd014f8abc1a25975473ca  out/m6/gpu/gpu-smallest-20261123T111732Z.prove.txt
2efa1721d314caa0c9df3bce4bae223b1c29041b50a61cab9c5987f9cd02fe7f  out/m6/gpu/gpu-smallest-20261123T111732Z.samples.csv
6c585d1569069dd2b8e37508d948e0bd5af9bc505d519dc3029867bb2b90163a  out/m6/gpu/gpu-smallest-20261123T111732Z.verify.txt
$ git status --short | wc -l
       0
$ awk 'NR == FNR { seen[$0]; next } !($0 in seen)' out/m6/gpu/gpu-run-512x512-20261123T111732Z.log out/m6/gpu/gpu-*-20261123T111732Z.prove.txt out/m6/gpu/gpu-*-20261123T111732Z.verify.txt | wc -l
       0
```

### 2. The GPU machine and its set-up

`scripts/m5-gpu-setup.sh`, run from the unpacked bundle, ended with `SET UP` and `EXIT 0`; the lines
`10:50:19Z` and `11:16:49Z` are its start and its end. As at part B of M5, the script installed `apt` packages,
Rust and `protoc`, fetched SP1's GPU server and NVIDIA's CUDA runtime library, built `crates/sp1` with the
feature `cuda` and `crates/verifier`, and required the program and its verifying key, computed there, to be the
recorded ones. The command is the one of section B1 of `research/runs/M5-exit-test.md`: it leaves out the lines
of `apt-get`, the box of `nvidia-smi` apart from its first line, the messages of `rustup-init`, the line of
`lscpu` on the scaling of the CPUs and the two lines of `/proc/meminfo`, and the blank lines; the remaining
lines are complete.

```
$ grep -E '^(20|===|\| NVIDIA-SMI|Linux|Architecture|CPU\(s\):|Model name|Thread|Core|Socket|disk|system|card|CUDA|ACCEPTED|rustc|installed|libcudart|sp1-gpu-server|warning|    Finished|PROGRAM|IDENTICAL|SET UP|EXIT)' out/m6/gpu/gpu-setup.log
2026-11-23T10:50:19Z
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
warning: intgpt2-sp1@0.1.0: Build skipped for intgpt2-guest at 2026-11-23 11:14:15 due to SP1_SKIP_PROGRAM_BUILD flag
    Finished `release` profile [optimized] target(s) in 2m 44s
    Finished `release` profile [optimized] target(s) in 24.29s
=== 7/7 the program of this build, and its verifying key as computed here
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
IDENTICAL: the program and its verifying key, computed on this machine, are the recorded ones
SET UP. Next: scripts/m5-gpu-run.sh
EXIT 0
2026-11-23T11:16:49Z
```

### 3. The run

`scripts/m5-gpu-run.sh 512x512` in the background, after the set-up (the first line: the request, the CUDA
prover, the time cap of 3 hours, which is the default, and the interval of the samples). It made the smallest
proof, the checked guest on `synth-c` with 4 + 5 tokens, and then the proof of the request of 512 + 512 tokens,
each at the first attempt; verified both on that machine against the model commitment that the repository
records; and ended with `GPU RUN DONE`. The log is whole. The proof of 512 + 512 tokens took 6358.076 s of
proving; the 6389 s of its `end` line also hold the native check of the hints and the set-up of the key, which
took 17.022 s; SP1's client took 0.993 s to build. The hints it read have the SHA-256 of the hints in the bundle
made again in section 6, and the digest of the logits of its native check is the one of the record of milestone
M3 for this request (section 5). Two lines of the log print the public values of a proof in hexadecimal: the
claim, which holds the model commitment, the prompt and the reply as token ids, and the digest of the logits;
for the proof of 512 + 512 tokens it is one long line.

```
$ cat out/m6/gpu/gpu-run-512x512-20261123T111732Z.log
request 512x512, prover cuda, time cap 3 hours, a sample every 5 s
NVIDIA L40S, 46068 MiB, 570.211.01
Linux 5.15.0-186-generic x86_64
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
start 2026-11-23T11:17:32Z: proof smallest, prover cuda, compressed
end   2026-11-23T11:17:57Z: proof smallest, exit code 0, 25 s by the clock of this script
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
the guest program is the recorded one (crates/verifier/program.txt)
hints values 2036 bytes 8144 sha256 218e0b28d20edb0dc917772e30256b0aa57ee435fd83e296257bbf2366b2e84a
native check of the hints, as the guest makes it:
seed e318e800d6ce3174035d4abf3e2d46b7f3f6bd5451883d7b8285f4aaf9991c61
checked logits 5e88f50a40f32321b431f9b2acadda60003e32570aa6518580fa83505b149895
CHECKED hints=2036 challenges=260 weight_pass=2592 linear_rows=2708 attention=1224
proving: prover cuda, kind compressed, prompt 4 reply 5
Running sp1-gpu-server 6.10.0 with device 0
proof file: 1272695 bytes, sha256 78dac37554610e3b93247b56e9fc93505e7789f550fde5aa34c837138d0b8f54, a compressed proof for SP1 circuit version v6.1.0
check: the public values are the claim and the digest of the native logits
SP1's client: the proof verifies, with exit code 0
public values: 126 bytes: 01000000d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d40a000000696e74677074322d7631040000000d000000230000000d0000000d000000050000001d0000001d0000001d0000001d0000001d0000005e88f50a40f32321b431f9b2acadda60003e32570aa6518580fa83505b149895
committed: mode 1 commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 semantics intgpt2-v1 prompt 4 tokens reply 5 tokens
committed: sha256 of the logits 5e88f50a40f32321b431f9b2acadda60003e32570aa6518580fa83505b149895
memory: peak resident memory of this process 40308736 bytes; no other process is in this figure
memory: child process sp1-gpu-server: peak resident memory 12471848960 bytes, not included above
RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=1.295 setup_s=17.060 prove_s=2.792 sp1_verify_s=0.124 peak_rss_bytes=40308736 gpu_server_peak_rss_bytes=12471848960 proof_bytes=1272695 public_values_bytes=126 vkey=0x0071c455e117adc28cba85cb41b6203f78442c1ec57eb03b1f3fbde4ed8087fe
verifying the proof smallest
expected program: verifying key hash 0x0071c455e117adc28cba85cb41b6203f78442c1ec57eb03b1f3fbde4ed8087fe, guest file of 204360 bytes with sha256 8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06, SP1 6.10.0
expected claim: mode checked commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 semantics intgpt2-v1 prompt 4 tokens reply 5 tokens
proof file: 1272695 bytes, sha256 78dac37554610e3b93247b56e9fc93505e7789f550fde5aa34c837138d0b8f54
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 126 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 94 bytes, followed by a digest of 32 bytes
reported, not required: sha256 of the logits in the public values 5e88f50a40f32321b431f9b2acadda60003e32570aa6518580fa83505b149895 (a test aid)
VERIFIED
start 2026-11-23T11:17:57Z: proof 512x512, prover cuda, compressed
end   2026-11-23T13:04:26Z: proof 512x512, exit code 0, 6389 s by the clock of this script
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
the guest program is the recorded one (crates/verifier/program.txt)
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
native check of the hints, as the guest makes it:
seed 92be2c12fa779e663e6b6a3d4a15fd640ab52722d3dad793b812dd2d404d1341
checked logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
CHECKED hints=195674624 challenges=289873 weight_pass=123532032 linear_rows=177119744 attention=188891136
proving: prover cuda, kind compressed, prompt 512 reply 512
Running sp1-gpu-server 6.10.0 with device 0
proof file: 1276755 bytes, sha256 00c8c139941c663fc872221b8340a3f6f68aa76e751b1d990839004df5428aa6, a compressed proof for SP1 circuit version v6.1.0
check: the public values are the claim and the digest of the native logits
SP1's client: the proof verifies, with exit code 0
public values: 4186 bytes: 010000009143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a0a000000696e74677074322d763100020000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f01000001010000140d00006c1900001e010000b7220000f8030000541200001f0100005f020000fd0300000d0000005f05000026020000881f000067140000a1020000310200009701000024030000e00200007b01000006010000289b00000b000000db0100006a02000006010000622e00005d0d0000ff010000890d0000a1020000540b000040040000251b000022010000d20900001303000006010000f54200000b0000002a770000de02000069600000220100005b0400005d860000900200007a050000571400000d0000001430000001010000ec5f0000910300001e010000f00b00001f0100000101000034060000fb0600000b000000ef02000006010000853500000b000000220100009f1000005e0200003d3b000049010000960d00007f0900000d000000ac0c0000fd3100001f01000001010000b2190000040100001e0100007c0600000b000000ef02000001010000326300001e0100004c2000000b00000022010000d0010000a80c0000591a00008c1b00003f010000670d0000241800001c010000b107000006010000bc050000101e00001c0100008e1300004901000006010000360500001e01000006010000660200000d000000226a0000fc010000f78500000601000025120000aa030000cb0400001302000046010000de0200001e010000970200003b1b000026020000785300000d000000a27300003f01000006010000cb1d0000c70600001e01000006010000aa1e0000e10100000f030000a70100001c01000020000000824200009a090000351e0000a00100001b0f000097020000bd180000a60100001202000057020000df7600001c010000aa0400000d0000007106000006010000bd180000de2900003f010000010100007a05000057020000df7600007b01000006010000e0020000911e00000b00000063040000ba0400001e0100000601000043a600002e07000006010000911e0000d3010000130b0000050200007d0600000b0000000b020000060100008242000075450000cc080000db01000006010000d4450000fc040000de11000001000000712d000059010000b10d00001c010000a116000006010000134f0000a5060000ad07000084a700000d0000006e010000280000007c0300000b0200002902000013020000d1010000dd1900000b000000000e0000a1020000ee0200009701000050080000760600000d0000006e0100002800000026020000060100003b2000001f01000068020000fd0300006a02000006010000000c0000ad6d00000b00000022010000c2020000460100003a010000cc010000b3020000b10d000001000000cb100000fb0a000007000000186a0000270a0000c6000000dc000000dc000000dc0000006b9100002f350000060100004c0600001e01000001010000470500001e0100004a0c00000b00000089010000e81900006302000006010000470500003e010000a51900000e0200003b3e0000c6000000dc000000dc000000dc0000006302000097010000e70e000019000000c6000000dc000000dc000000dc000000dc000000dc000000dc000000dc000000a105000091020000c6000000dc000000dc000000dc000000a80900001c03000091020000c6000000dc000000dc000000dc00000049010000c40700001f010000e70e000019000000c6000000dc000000dc000000dc000000dc000000dc000000dc000000dc000000a8090000ed3d0000c4070000c6000000dc000000dc000000dc000000a1050000e85600001c010000310900004901000006010000e2570000b01400001900000001010000612b00000b000000a0050000152b0000942d00000b000000010100007a050000270e0000f36b00000b000000de020000718d00000b0000002a1d00001f0100000101000006170000474d00000b00000001010000826d00005f01000080360000173500000b00000001010000cd020000f51700004c1800000b000000b6160000275f00000b00000092180000398900000b00000001010000870f00001e01000006010000484b00000b000000220100002a4f0000c11c00008901000013120000410100000b0000003a010000cc0200000d0e00001c010000f1040000eb0600000601000000170000ca0200009d2300009702000094120000ca0800003f010000e7a200000d0000002a120000950200001f010000a2020000431200009e020000750400000601000005050000220100000a090000730c00006e030000900700001f01000006010000241800000d000000ea03000006010000e30d000047080000ba250000000500001e0600003e0e0000a304000013030000ff01000082030000090800001f0100000101000095050000a4050000551400007bad00000d0000007f01000023160000f30300001f010000bc19000094440000a60100000601000061060000220100007c060000a6010000060100002c2400000d0000006a21000006010000080a00001e010000964c00000b000000e4010000ba04000009030000de0200000d0b0000af24000090020000771d00000b000000220100006301000001010000a00100000c0000009f2b0000e40100005a0a0000620700005b0400008e0d00002c03000006010000289b0000a80c0000ef150000a60100004c2000000d000000cf4100003a520000894b0000718d000092360000060100002915000063040000bc1700002201000076010000ef100000fe010000060100001a090000504e000046010000000200009913000006010000289b00000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000b00000022010000060100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 512 tokens reply 512 tokens
committed: sha256 of the logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
memory: peak resident memory of this process 2487296000 bytes; no other process is in this figure
memory: child process sp1-gpu-server: peak resident memory 32282886144 bytes, not included above
RESULT prove prover=cuda kind=compressed mode=checked prompt=512 reply=512 weights_bytes=128057104 hints_bytes=782698496 cycles=not-counted gas=not-counted client_s=0.993 setup_s=17.022 prove_s=6358.076 sp1_verify_s=0.128 peak_rss_bytes=2487296000 gpu_server_peak_rss_bytes=32282886144 proof_bytes=1276755 public_values_bytes=4186 vkey=0x0071c455e117adc28cba85cb41b6203f78442c1ec57eb03b1f3fbde4ed8087fe
verifying the proof 512x512
expected program: verifying key hash 0x0071c455e117adc28cba85cb41b6203f78442c1ec57eb03b1f3fbde4ed8087fe, guest file of 204360 bytes with sha256 8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06, SP1 6.10.0
expected claim: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 512 tokens reply 512 tokens
proof file: 1276755 bytes, sha256 00c8c139941c663fc872221b8340a3f6f68aa76e751b1d990839004df5428aa6
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 4186 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 4154 bytes, followed by a digest of 32 bytes
reported, not required: sha256 of the logits in the public values fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43 (a test aid)
VERIFIED

SAMPLES proof=smallest prover=cuda samples=5 gpu_mem_mib=11341 gpu_util_percent=1 gpu_server_rss_kib=12047488 prove_rss_kib=37964
RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=1.295 setup_s=17.060 prove_s=2.792 sp1_verify_s=0.124 peak_rss_bytes=40308736 gpu_server_peak_rss_bytes=12471848960 proof_bytes=1272695 public_values_bytes=126 vkey=0x0071c455e117adc28cba85cb41b6203f78442c1ec57eb03b1f3fbde4ed8087fe
SAMPLES proof=512x512 prover=cuda samples=1241 gpu_mem_mib=27249 gpu_util_percent=100 gpu_server_rss_kib=31255704 prove_rss_kib=1713300
RESULT prove prover=cuda kind=compressed mode=checked prompt=512 reply=512 weights_bytes=128057104 hints_bytes=782698496 cycles=not-counted gas=not-counted client_s=0.993 setup_s=17.022 prove_s=6358.076 sp1_verify_s=0.128 peak_rss_bytes=2487296000 gpu_server_peak_rss_bytes=32282886144 proof_bytes=1276755 public_values_bytes=4186 vkey=0x0071c455e117adc28cba85cb41b6203f78442c1ec57eb03b1f3fbde4ed8087fe
GPU RUN DONE: 2 proof(s) made and verified, 6414 s
```

### 4. The samples of the GPU machine

The table of samples of the proof of 512 + 512 tokens, whole, and that of the smallest proof. Columns: seconds
since the start of the command, GPU memory in use in MiB, GPU utilisation in percent, the resident memory in KiB
of the GPU server and of the proving command. Zeros in the first rows are from before the server was up. The
table covers the whole command, the set-up of the key included; `model/m5_proof.py` prints the counts and the
average (section 7).

```
$ cat out/m6/gpu/gpu-512x512-20261123T111732Z.samples.csv
seconds,gpu_mem_mib,gpu_util_percent,gpu_server_rss_kib,prove_rss_kib
0,0,0,0,71320
5,0,0,0,1713300
11,481,2,3770796,1088956
16,487,0,6504068,1088956
21,2291,9,10935512,1089572
26,10613,3,11615964,1119820
31,10613,0,13472844,200608
36,10613,0,15288544,200608
41,10613,0,16029100,200608
46,12181,0,22051528,200608
52,25583,0,22707444,200608
57,25583,0,23168644,200608
62,25583,0,22817584,200608
67,25583,0,22675836,200608
72,25583,0,21687388,200608
77,25583,0,21432548,200608
82,25583,0,20874400,200608
87,25583,58,20451632,200608
93,25583,74,19509724,200608
98,25583,70,19916596,200608
103,25583,33,19604420,200608
108,25583,32,19714184,200608
113,25583,83,19603936,200608
118,25583,85,19667868,200608
123,25583,89,20631700,200608
128,25583,99,21222648,200608
133,25583,99,22089976,200608
139,25583,17,21813564,200608
144,25583,0,22953612,200608
149,25583,0,22575220,200608
154,25583,0,23024864,200608
159,25583,0,22541216,200608
164,25583,0,22857296,200608
170,25583,0,22829288,200608
175,25583,0,22902412,200608
181,25583,0,22411136,200608
186,25583,0,21930904,200608
191,25583,0,22273484,200608
196,25583,0,21548116,200608
201,25583,0,20211948,200608
206,25583,71,20340196,200608
211,25583,48,19774240,200608
216,25583,65,19944904,200608
221,25583,29,20081816,200608
227,25583,23,19484544,200608
232,25583,94,19842132,200608
237,25583,78,19868880,200608
242,25583,96,19448592,200608
247,25583,94,19646448,200608
252,25583,89,20340112,200608
257,25583,98,21105060,200608
262,25583,96,22030224,200608
267,25583,9,21946132,200608
273,25583,0,23063820,200608
278,25583,0,22872092,200608
283,25583,0,23234580,200608
288,25583,0,22174744,200608
293,25583,0,21876196,200608
298,25583,63,20141868,200608
303,25583,54,20310648,200608
308,25583,30,19689236,200608
314,25583,68,19495508,200608
319,25583,67,19417412,200608
324,25583,86,19402448,200608
329,25583,85,19957984,200608
334,25583,93,20629520,200608
339,25583,38,21171396,200608
344,25583,39,20533808,200608
349,25583,68,19752060,200608
354,25583,95,19660720,200608
360,25583,88,19768368,200608
365,25583,99,19935432,200608
370,25583,97,20645160,200608
375,25583,92,20725004,200608
380,25583,96,21367020,200608
385,25583,70,21252948,200608
390,25583,99,21538020,200608
395,25583,94,21280344,200608
400,25583,33,22304000,200608
405,25583,85,20889980,200608
412,25583,85,20651744,200608
417,25583,89,20583556,200608
422,25583,60,21370016,200608
427,25583,66,21525796,200608
432,25583,92,22277368,200608
438,25583,0,22039476,200608
443,25583,0,23310496,200608
448,25583,0,22928088,200608
453,25583,0,23264704,200608
458,25583,0,22977724,200608
463,25583,0,23142724,200608
468,25583,0,22014508,200608
473,25583,0,21824860,200608
478,25583,0,20991200,200608
484,25583,0,20677920,200608
489,25583,16,19961808,200608
494,25583,39,20227232,200608
499,25583,69,20094396,200608
504,25583,67,19906504,200608
509,25583,57,19975516,200608
514,25583,62,20060036,200608
519,25583,97,20005912,200608
524,25583,55,19832132,200608
531,25583,2,19882148,200608
536,25583,29,20015808,200608
541,25583,98,19823332,200608
546,25583,87,19804428,200608
551,25583,97,19862320,200608
556,25583,74,20491540,200608
561,25583,97,20603044,200608
566,25583,81,21342376,200608
571,25583,70,21631364,200608
577,25583,60,22113176,200608
582,25583,79,22271188,200608
587,25583,0,22669716,200608
592,25583,0,23385156,200608
597,25583,0,22951036,200608
602,25583,0,23285440,200608
607,25583,0,22574988,200608
612,25583,39,21643880,200608
618,25583,59,21008040,200608
623,25583,65,20617288,200608
628,25583,65,19872852,200608
633,25583,36,19740036,200608
638,25583,60,20002660,200608
643,25583,91,19929268,200608
648,25583,98,20004600,200608
653,25583,88,20191396,200608
658,25583,96,20754164,200608
664,25583,88,20912344,200608
669,25583,58,21619884,200608
674,25583,78,21292352,200608
679,25583,62,21463264,200608
684,25583,85,22219660,200608
689,25583,99,22395072,200608
694,25583,2,22235024,200608
699,25583,0,23299856,200608
704,25583,0,23116380,200608
710,25583,0,23395216,200608
715,25583,0,22972216,200608
720,25583,0,22997816,200608
725,25583,12,22152796,200608
730,25583,0,21737956,200608
735,25583,61,20048228,200608
740,25583,54,20646384,200608
745,25583,76,20068404,200608
750,25583,49,19917164,200608
756,25583,70,19995532,200608
761,25583,36,19921400,200608
766,25583,0,21026548,200608
772,25583,0,20970104,200608
777,25583,70,20073316,200608
782,25583,21,19765896,200608
787,25583,2,19773644,200608
793,25583,11,19821048,200608
798,25583,77,19686312,200608
803,25583,97,19795372,200608
808,25583,86,19826328,200608
813,25583,95,20863148,200608
818,25583,85,20741596,200608
823,25583,99,21493124,200608
828,25583,95,22327864,200608
834,25583,99,22229656,200608
839,25583,12,23189460,200608
844,25583,0,22193320,200608
849,25583,0,23378924,200608
854,25583,0,23017544,200608
859,25583,0,23462956,200608
864,25583,0,23010812,200608
869,25583,0,23582032,200608
874,25583,0,23286120,200608
880,25583,0,23591708,200608
885,25583,84,21481756,200608
892,25583,95,21977364,200608
897,25583,85,22018500,200608
902,25583,80,22373600,200608
907,25583,1,22267136,200608
912,25583,0,23550952,200608
918,25583,0,23060324,200608
923,25583,0,23355036,200608
928,25583,0,23114868,200608
933,25583,0,23310076,200608
938,25583,0,22593408,200608
943,25583,0,22352024,200608
948,25583,8,21683924,200608
953,25583,0,21247600,200608
958,25583,9,20645900,200608
963,25583,0,20650152,200608
969,25583,22,20281100,200608
974,25583,40,19705088,200608
979,25583,35,19674140,200608
984,25583,85,20003316,200608
989,25583,90,19815600,200608
994,25583,92,20682132,200608
999,25583,79,20667532,200608
1004,25583,94,19801396,200608
1011,25583,80,19856020,200608
1016,25583,73,19830828,200608
1021,25583,80,19918276,200608
1026,25583,95,19931544,200608
1031,25583,97,20497036,200608
1037,25583,98,20626344,200608
1042,25583,92,21530068,200608
1047,25583,39,21553524,200608
1052,25583,71,22442696,200608
1057,25583,0,22883180,200608
1062,25583,0,23295228,200608
1067,25583,0,23224212,200608
1072,25583,0,23446632,200608
1078,25583,0,23010488,200608
1083,25583,38,22793980,200608
1088,25583,1,21082144,200608
1093,25583,28,20853696,200608
1098,25583,59,19971844,200608
1103,25583,99,21164584,200608
1108,25583,0,23397396,200608
1113,25583,0,22015940,200608
1118,25583,54,19843008,200608
1124,25583,12,22101588,200608
1129,25583,0,22991952,200608
1134,25583,0,22392268,200608
1139,25583,35,19925588,200608
1144,25583,79,20537476,200608
1149,25583,0,23379496,200608
1154,25583,0,21433196,200608
1159,25583,43,19882244,200608
1164,25583,94,21518392,200608
1170,25583,0,22997320,200608
1175,25583,0,21795544,200608
1180,25583,40,19700392,200608
1185,25583,99,20622388,200608
1190,25583,0,23395508,200608
1195,25583,0,22301372,200608
1200,25583,69,19891768,200608
1205,25583,12,20015860,200608
1210,25583,49,19729404,200608
1216,25583,48,19807820,200608
1221,25583,95,19920776,200608
1226,25583,96,19738848,200608
1231,25583,88,19838544,200608
1236,25583,93,20424096,200608
1241,25583,88,20791228,200608
1246,25583,94,19941740,200608
1252,25583,92,19922312,200608
1257,25583,92,20769592,200608
1262,25583,80,20860112,200608
1267,25583,96,21415532,200608
1272,25583,15,21380592,200608
1278,25583,95,22262696,200608
1283,25583,1,22215124,200608
1288,25583,10,22817892,200608
1293,25583,0,22937144,200608
1298,25583,0,23339240,200608
1303,25583,0,23044652,200608
1308,25583,0,23331644,200608
1313,25583,0,22961784,200608
1318,25583,0,23280748,200608
1324,25583,0,21832200,200608
1329,25583,0,21234548,200608
1334,25583,72,20286248,200608
1339,25583,39,20121760,200608
1344,25583,43,19926800,200608
1349,25583,90,19773100,200608
1354,25583,93,19751392,200608
1359,25583,81,20494564,200608
1364,25583,32,19897696,200608
1371,25583,16,19988780,200608
1376,25583,99,19901092,200608
1381,25583,88,20020960,200608
1386,25583,80,20654292,200608
1391,25583,69,20851668,200608
1396,25583,97,20897628,200608
1401,25583,96,20785940,200608
1406,25583,93,21460144,200608
1411,25583,93,21534204,200608
1417,25583,77,22074220,200608
1422,25583,0,23045512,200608
1427,25583,0,23455616,200608
1432,25583,0,23086264,200608
1437,25583,0,23195732,200608
1442,25583,0,22850620,200608
1447,25583,0,23457536,200608
1452,25583,0,22634496,200608
1457,25583,0,21657072,200608
1462,25583,36,20740312,200608
1468,25583,25,20354516,200608
1473,25583,8,19883288,200608
1478,25583,22,19729000,200608
1483,25583,68,19876216,200608
1488,25583,60,19692996,200608
1493,25583,96,19907284,200608
1498,25583,83,19828792,200608
1503,25583,97,20532484,200608
1508,25583,91,20009580,200608
1514,25583,99,20645672,200608
1520,25583,91,21260112,200608
1525,25583,94,22180092,200608
1530,25583,7,21896484,200608
1535,25583,0,23280412,200608
1540,25583,0,22989184,200608
1545,25583,0,23385208,200608
1550,25583,0,22960288,200608
1555,25583,0,22002988,200608
1560,25583,62,21445344,200608
1566,25583,0,21108456,200608
1571,25583,0,20553596,200608
1576,25583,68,20702612,200608
1581,25583,2,19940900,200608
1586,25583,4,19802052,200608
1591,25583,69,19733168,200608
1596,25583,66,20011548,200608
1601,25583,94,19748440,200608
1606,25583,3,19794148,200608
1612,25583,99,19787260,200608
1617,25583,84,20029856,200608
1622,25583,79,21473220,200608
1627,25583,88,21310672,200608
1632,25583,68,22308216,200608
1637,25583,20,22273144,200608
1642,25583,10,23286392,200608
1648,25583,0,23116236,200608
1653,25583,0,23417172,200608
1658,25583,0,22861276,200608
1663,25583,0,23193904,200608
1668,25583,0,22684612,200608
1673,25583,0,22534560,200608
1678,25583,0,22274768,200608
1683,25583,0,22441028,200608
1688,25583,69,20727980,200608
1694,25583,50,20268144,200608
1699,25583,20,20030216,200608
1704,25583,59,19976796,200608
1709,25583,39,20097060,200608
1714,25583,68,19781948,200608
1719,25583,84,19843524,200608
1724,25583,39,20520412,200608
1730,25583,75,20105464,200608
1736,25583,11,19880124,200608
1741,25583,95,19851384,200608
1746,25583,93,19909036,200608
1751,25583,96,19892928,200608
1756,25583,82,20505448,200608
1761,25583,96,20695436,200608
1766,25583,80,21622424,200608
1771,25583,95,21818708,200608
1776,25583,40,22226548,200608
1782,25583,99,22488632,200608
1787,25583,7,22346500,200608
1792,25583,0,23314148,200608
1797,25583,0,23085700,200608
1802,25583,0,23414112,200608
1807,25583,0,22885484,200608
1812,25583,0,22709476,200608
1817,25583,0,21448168,200608
1822,25583,0,20726408,200608
1828,25583,53,19982072,200608
1833,25583,70,20026012,200608
1838,25583,20,19897916,200608
1843,25583,70,19731752,200608
1848,25583,96,19872844,200608
1853,25583,80,20002608,200608
1858,25583,99,20628336,200608
1863,25583,100,20702084,200608
1868,25583,95,21564436,200608
1874,25583,99,21392884,200608
1879,25583,0,23388276,200608
1884,25583,0,23118348,200608
1889,25583,0,23313528,200608
1894,25583,0,22531328,200608
1899,25583,0,21841320,200608
1904,25583,0,20962204,200608
1909,25583,1,20806596,200608
1914,25583,2,19892828,200608
1919,25583,37,20247448,200608
1925,25583,51,19932996,200608
1930,25583,64,19868256,200608
1935,25583,91,19924044,200608
1940,25583,49,19841132,200608
1945,25583,99,19800332,200608
1950,25583,97,19843940,200608
1955,25583,87,19879968,200608
1960,25583,85,20704424,200608
1965,25583,71,21468124,200608
1971,25583,99,21602288,200608
1976,25583,91,22457596,200608
1981,25583,91,22049980,200608
1986,25583,98,22125620,200608
1991,25583,0,22425104,200608
1996,25583,16,24516516,200608
2001,25583,25,22867880,200608
2006,25583,76,22636404,200608
2012,27247,11,22448328,200608
2017,27247,2,21074596,200608
2022,27247,81,22499268,200608
2027,27247,52,23424472,200608
2032,27247,19,26073416,200608
2037,27247,24,24020620,200608
2042,27247,0,23784280,200608
2047,27247,24,22149848,200608
2053,27247,5,19547008,200608
2058,27247,78,18892704,200608
2063,27247,99,18942928,200608
2068,27247,75,23474620,200608
2073,27247,4,24701792,200608
2078,27247,0,23957812,200608
2083,27247,70,21724584,200608
2088,27247,66,20456704,200608
2094,27247,93,21655916,200608
2099,27247,6,24350404,200608
2104,27247,34,24306740,200608
2109,27247,0,23639508,200608
2114,27247,24,23248280,200608
2119,27247,81,21089448,200608
2124,27247,99,19264336,200608
2129,27247,86,22988884,200608
2135,27247,0,25141396,200608
2140,27247,63,24450616,200608
2145,27247,46,22768964,200608
2150,27247,46,19077508,200608
2155,27247,87,19085120,200608
2160,27247,83,19711144,200608
2165,27247,86,20802128,200608
2170,27247,99,21549168,200608
2175,27247,97,22384668,200608
2181,27247,96,22955972,200608
2186,27247,99,22928192,200608
2191,27247,19,24700348,200608
2196,27247,48,23624076,200608
2201,27247,80,21372648,200608
2206,27247,11,20712220,200608
2212,27247,94,23418224,200608
2217,27247,0,25008300,200608
2222,27247,0,25022704,200608
2227,27247,7,22756748,200608
2233,27247,24,22249820,200608
2238,27247,13,20683748,200608
2243,27247,78,19136228,200608
2248,27247,7,23461196,200608
2253,27247,11,24665440,200608
2258,27247,26,24444116,200608
2263,27247,0,25474744,200608
2268,27247,99,23595872,200608
2273,27247,0,24066040,200608
2279,27247,73,21519388,200608
2284,27247,97,20711512,200608
2289,27247,78,21029572,200608
2294,27247,66,21075440,200608
2299,27247,68,22839128,200608
2304,27247,54,23130684,200608
2309,27247,88,21410128,200608
2314,27247,17,22128708,200608
2319,27247,96,19874820,200608
2325,27247,85,22614816,200608
2330,27247,26,24500140,200608
2336,27247,10,26099940,200608
2341,27247,0,25161800,200608
2346,27247,0,22696852,200608
2351,27247,64,23672096,200608
2356,27247,9,26410236,200608
2361,27247,13,25719780,200608
2366,27247,15,22759100,200608
2371,27247,85,19736596,200608
2376,27247,22,19739072,200608
2382,27247,93,20896252,200608
2387,27247,12,21109956,200608
2392,27247,0,23975664,200608
2397,27247,0,24380476,200608
2402,27247,22,24576692,200608
2407,27247,0,25883952,200608
2412,27247,0,24020236,200608
2417,27247,2,19439724,200608
2422,27247,56,19996128,200608
2428,27247,1,21514044,200608
2433,27247,3,20706844,200608
2438,27247,56,22617024,200608
2443,27247,0,21779796,200608
2448,27247,24,21004256,200608
2453,27247,49,21740856,200608
2458,27247,0,21219756,200608
2463,27247,31,21337736,200608
2469,27247,22,23021048,200608
2474,27247,0,22548924,200608
2479,27247,48,21031100,200608
2484,27247,68,20185244,200608
2489,27247,99,20959352,200608
2494,27247,4,26170728,200608
2499,27247,91,23975412,200608
2504,27247,0,26196764,200608
2510,27247,0,20877892,200608
2515,27247,94,19012584,200608
2520,27247,87,22662640,200608
2525,27247,0,23490392,200608
2530,27247,73,21265392,200608
2535,27247,32,20429792,200608
2540,27247,0,21446004,200608
2545,27247,99,19819252,200608
2551,27247,66,22282588,200608
2556,27247,0,24486844,200608
2561,27247,0,26101472,200608
2566,27247,59,24133596,200608
2572,27247,0,23953196,200608
2577,27247,70,21855920,200608
2582,27247,64,20816000,200608
2587,27247,93,20723292,200608
2592,27247,66,23748560,200608
2597,27247,3,26425200,200608
2602,27247,0,25108868,200608
2607,27247,68,22033868,200608
2613,27247,54,22185764,200608
2618,27247,21,22241496,200608
2623,27247,0,26975772,200608
2628,27247,0,26600004,200608
2633,27247,0,21831304,200608
2638,27247,91,19392196,200608
2643,27247,94,19399524,200608
2648,27247,4,22741772,200608
2653,27247,1,25360520,200608
2659,27247,2,22520384,200608
2664,27247,0,23149028,200608
2669,27247,82,18985160,200608
2674,27247,68,21662876,200608
2679,27247,99,24295668,200608
2684,27247,81,22443864,200608
2690,27247,64,22423916,200608
2696,27247,0,24918080,200608
2701,27247,0,25744836,200608
2706,27247,0,21104240,200608
2711,27247,70,18938864,200608
2716,27247,83,18907184,200608
2721,27247,1,22022844,200608
2726,27247,24,23073296,200608
2731,27247,1,24272796,200608
2736,27247,0,23495012,200608
2742,27247,85,22551180,200608
2747,27247,80,22339584,200608
2752,27247,71,21994080,200608
2757,27247,58,23334316,200608
2762,27247,87,24077092,200608
2767,27247,29,23494084,200608
2772,27247,0,24958568,200608
2777,27247,39,21768380,200608
2782,27247,42,21517244,200608
2788,27247,35,23435016,200608
2793,27247,0,22654388,200608
2798,27247,59,22508064,200608
2803,27247,0,24533608,200608
2808,27247,86,22302884,200608
2813,27247,0,25177700,200608
2818,27247,17,21557356,200608
2823,27247,67,20838576,200608
2829,27247,57,20143112,200608
2834,27247,87,20386452,200608
2839,27247,96,21162896,200608
2844,27247,17,21979028,200608
2849,27247,96,20875928,200608
2854,27247,97,20133708,200608
2859,27247,0,24114396,200608
2864,27247,94,22519916,200608
2869,27247,81,20275648,200608
2874,27247,71,21760900,200608
2880,27247,39,21980356,200608
2885,27247,83,25827856,200608
2890,27247,0,24362732,200608
2895,27247,0,23533924,200608
2900,27247,20,21575248,200608
2905,27247,96,20019300,200608
2910,27247,40,21641292,200608
2915,27247,60,22985400,200608
2920,27247,57,21391920,200608
2926,27247,95,21245340,200608
2932,27247,5,23557996,200608
2937,27247,93,24127536,200608
2942,27247,64,24491820,200608
2947,27247,0,25273268,200608
2953,27247,80,21015780,200608
2958,27247,44,23194320,200608
2963,27247,0,23284920,200608
2968,27247,0,21973644,200608
2973,27247,41,20672152,200608
2978,27247,99,21203404,200608
2983,27247,97,22689368,200608
2988,27247,97,21243204,200608
2993,27247,77,20958592,200608
2998,27247,99,20312500,200608
3004,27247,98,25014268,200608
3009,27247,0,27573080,200608
3014,27247,0,23117028,200608
3019,27247,47,18914712,200608
3024,27247,0,22363528,200608
3029,27247,60,21101240,200608
3034,27247,93,22299888,200608
3039,27247,69,21206568,200608
3045,27247,39,21994284,200608
3051,27247,95,23329996,200608
3056,27247,0,24828936,200608
3061,27247,92,22557444,200608
3066,27247,0,21385960,200608
3071,27247,69,19985072,200608
3076,27247,58,19110168,200608
3081,27247,53,19605276,200608
3086,27247,98,18895136,200608
3091,27247,90,19340948,200608
3097,27247,23,23522348,200608
3102,27247,0,25994600,200608
3107,27247,65,23885440,200608
3112,27247,1,23104620,200608
3117,27247,46,20716716,200608
3122,27247,0,20185404,200608
3127,27247,3,22643568,200608
3132,27247,37,24603272,200608
3137,27247,10,24795144,200608
3143,27247,78,19565592,200608
3148,27247,1,22634724,200608
3153,27247,0,23041880,200608
3158,27247,76,19439680,200608
3163,27247,0,23172856,200608
3168,27247,0,25551544,200608
3173,27247,0,24232068,200608
3178,27247,37,19845008,200608
3183,27247,63,20032004,200608
3189,27247,67,19608432,200608
3194,27247,88,19049488,200608
3199,27247,34,22691040,200608
3204,27247,0,25643820,200608
3209,27247,0,25550076,200608
3214,27247,0,22369420,200608
3219,27247,69,20645112,200608
3224,27247,49,20788540,200608
3229,27247,90,20670064,200608
3235,27247,81,20802492,200608
3240,27247,96,20860452,200608
3245,27247,66,24041756,200608
3250,27247,42,23593508,200608
3255,27247,69,24774328,200608
3260,27247,99,24830476,200608
3265,27247,54,20095064,200608
3270,27247,87,20239200,200608
3276,27247,48,21549372,200608
3281,27247,62,23075696,200608
3286,27247,40,24908164,200608
3292,27247,87,23550888,200608
3297,27247,0,24820520,200608
3303,27247,0,24836988,200608
3308,27247,67,20122880,200608
3313,27247,71,19353264,200608
3318,27247,88,19735676,200608
3323,27247,91,23357648,200608
3328,27247,0,26757100,200608
3333,27247,0,23967680,200608
3338,27247,93,23007156,200608
3343,27247,66,23572016,200608
3349,27247,11,23288656,200608
3354,27247,85,20204288,200608
3359,27247,95,22167800,200608
3364,27247,0,21306064,200608
3369,27247,31,21470776,200608
3374,27247,82,20769700,200608
3379,27247,18,22851352,200608
3384,27247,5,24961932,200608
3389,27247,68,20339332,200608
3395,27247,82,23141248,200608
3400,27247,99,20004020,200608
3405,27247,38,19928388,200608
3411,27247,99,20868232,200608
3416,27247,87,20179296,200608
3421,27247,31,22414620,200608
3426,27247,97,22688608,200608
3431,27247,3,24946008,200608
3436,27247,1,24176324,200608
3441,27247,50,23514856,200608
3446,27247,11,26599236,200608
3452,27247,0,21763516,200608
3457,27247,3,24353152,200608
3462,27247,0,24460280,200608
3467,27247,74,23561884,200608
3472,27247,0,24123948,200608
3477,27247,31,23451564,200608
3482,27247,0,22489968,200608
3487,27247,5,21217784,200608
3492,27247,50,20085736,200608
3498,27247,85,21562520,200608
3503,27247,97,22508204,200608
3508,27247,64,20186108,200608
3513,27247,55,23108772,200608
3518,27247,5,26401772,200608
3523,27247,10,24577780,200608
3528,27247,9,24056508,200608
3533,27247,35,20560972,200608
3539,27247,0,24918456,200608
3544,27247,43,21181572,200608
3549,27247,25,23744956,200608
3554,27247,0,23735088,200608
3559,27247,0,22981080,200608
3564,27247,0,24085960,200608
3569,27247,33,23298184,200608
3574,27247,96,21092684,200608
3580,27247,44,21697988,200608
3585,27247,36,20291248,200608
3590,27247,51,20830468,200608
3595,27247,94,20393448,200608
3600,27247,27,21388168,200608
3605,27247,46,22723256,200608
3610,27247,66,24496264,200608
3615,27247,28,24162656,200608
3621,27247,65,22871520,200608
3626,27247,62,21696012,200608
3631,27247,61,19623528,200608
3636,27247,78,21031748,200608
3641,27247,78,22312660,200608
3646,27247,97,22243012,200608
3652,27247,42,22757008,200608
3657,27247,93,22799724,200608
3662,27247,0,25313464,200608
3667,27247,0,24447356,200608
3672,27247,0,23780204,200608
3678,27247,21,22954948,200608
3683,27247,0,21720640,200608
3688,27247,0,24660052,200608
3693,27247,42,24107796,200608
3698,27247,0,22140732,200608
3703,27247,0,23963568,200608
3708,27247,39,19510424,200608
3713,27247,65,18904616,200608
3718,27247,80,22439784,200608
3724,27247,0,24769000,200608
3729,27247,0,26381048,200608
3734,27247,0,21182512,200608
3739,27247,17,19501780,200608
3744,27247,0,21014208,200608
3749,27247,56,20793148,200608
3754,27247,15,20510112,200608
3759,27247,1,22545260,200608
3764,27247,69,20589720,200608
3771,27247,76,20825144,200608
3776,27247,60,19324516,200608
3781,27247,87,20497036,200608
3786,27247,47,23992328,200608
3791,27247,66,23446488,200608
3796,27247,95,21858416,200608
3801,27247,89,22216184,200608
3806,27247,92,23625904,200608
3812,27247,77,23629988,200608
3817,27247,19,25130408,200608
3822,27247,38,23558960,200608
3827,27247,63,23138576,200608
3832,27247,79,21681688,200608
3837,27247,64,20620944,200608
3842,27247,10,19311940,200608
3847,27247,23,21013276,200608
3853,27247,81,20598400,200608
3858,27247,76,22466252,200608
3863,27247,63,21685332,200608
3868,27247,96,21303400,200608
3873,27247,37,22027552,200608
3878,27247,99,24028668,200608
3883,27247,5,20943324,200608
3888,27247,86,22089012,200608
3893,27247,4,23464548,200608
3899,27247,23,19296452,200608
3904,27247,2,22702620,200608
3909,27247,0,24541300,200608
3914,27247,0,23783140,200608
3919,27247,69,21942144,200608
3924,27247,24,21327240,200608
3929,27247,0,22471572,200608
3934,27247,0,22731640,200608
3939,27247,71,21524696,200608
3945,27247,67,21158228,200608
3950,27247,67,21259656,200608
3955,27247,5,20814012,200608
3960,27247,75,19303804,200608
3965,27247,90,21240388,200608
3970,27247,54,22743888,200608
3975,27247,0,24227144,200608
3980,27247,56,23426620,200608
3986,27247,0,23515500,200608
3991,27247,4,24249884,200608
3996,27247,15,21344668,200608
4001,27247,27,23727668,200608
4006,27247,41,22909152,200608
4012,27247,34,22251280,200608
4017,27247,38,18970264,200608
4022,27247,93,20880768,200608
4027,27247,84,21485484,200608
4032,27247,12,22632040,200608
4037,27247,78,20922676,200608
4042,27247,89,22075484,200608
4047,27247,92,24138056,200608
4053,27247,78,20585148,200608
4058,27247,96,20759624,200608
4063,27247,87,20951736,200608
4068,27247,60,21095520,200608
4073,27247,100,22479044,200608
4078,27247,2,24018540,200608
4083,27247,36,22700812,200608
4088,27247,0,24802944,200608
4094,27247,99,22714208,200608
4099,27247,79,23082596,200608
4104,27247,73,20161796,200608
4109,27247,78,21645356,200608
4114,27247,77,21472780,200608
4119,27247,51,22351388,200608
4124,27247,0,22415760,200608
4132,27247,68,25239780,200608
4137,27247,0,24944192,200608
4142,27247,2,25024344,200608
4147,27247,0,24308480,200608
4152,27247,0,21365236,200608
4157,27247,27,21436844,200608
4162,27247,33,23890916,200608
4168,27247,10,24433372,200608
4173,27247,70,19566832,200608
4178,27247,97,21392976,200608
4183,27247,70,24633072,200608
4188,27247,97,23943016,200608
4193,27247,58,23830760,200608
4198,27247,49,21547580,200608
4203,27247,99,22959308,200608
4208,27247,19,22844912,200608
4213,27247,41,24282888,200608
4219,27247,79,23397312,200608
4224,27247,0,23732576,200608
4229,27247,0,23731832,200608
4234,27247,0,22596500,200608
4239,27247,0,22990392,200608
4244,27247,0,22510920,200608
4251,27247,3,21394692,200608
4256,27247,82,19480984,200608
4261,27247,79,20915540,200608
4266,27247,84,21232692,200608
4272,27247,86,22265892,200608
4277,27247,46,25299220,200608
4282,27247,0,22291120,200608
4287,27247,88,22090208,200608
4292,27247,71,22253412,200608
4297,27247,49,22409904,200608
4302,27247,96,23425152,200608
4307,27247,0,24616592,200608
4313,27247,98,21308584,200608
4318,27247,12,22498276,200608
4323,27247,97,24842124,200608
4328,27247,0,24458584,200608
4333,27247,0,22136680,200608
4338,27247,79,20891372,200608
4343,27247,4,20624312,200608
4348,27247,97,20856488,200608
4353,27247,28,19636492,200608
4359,27247,34,21179368,200608
4364,27247,0,23416972,200608
4369,27247,0,26396508,200608
4374,27247,0,25050712,200608
4379,27247,0,23416792,200608
4384,27247,28,22730812,200608
4389,27247,6,23440256,200608
4394,27247,0,25290532,200608
4399,27247,0,23552080,200608
4405,27247,0,22710784,200608
4410,27247,74,22027448,200608
4415,27247,60,22036072,200608
4420,27247,10,23920316,200608
4425,27247,63,21808728,200608
4430,27247,99,20725500,200608
4435,27247,69,20093000,200608
4440,27247,97,20118100,200608
4446,27247,57,19988948,200608
4451,27247,14,22129708,200608
4456,27247,96,23902296,200608
4461,27247,52,24697492,200608
4466,27247,44,23518312,200608
4471,27247,4,24818324,200608
4476,27247,79,21579992,200608
4481,27247,99,20934596,200608
4486,27247,72,21459640,200608
4492,27247,0,21443864,200608
4497,27247,66,19510936,200608
4503,27247,65,22494244,200608
4508,27247,67,22058660,200608
4513,27247,6,20229812,200608
4518,27247,9,20644516,200608
4523,27247,65,20581276,200608
4528,27247,64,21228360,200608
4533,27247,63,20482036,200608
4538,27247,57,22576996,200608
4544,27247,95,23725724,200608
4549,27247,59,26041296,200608
4554,27247,0,24411456,200608
4559,27247,0,23828148,200608
4564,27247,0,25169960,200608
4569,27247,0,24484364,200608
4574,27247,0,24984920,200608
4579,27247,0,22993700,200608
4584,27247,53,19584552,200608
4590,27247,44,19541776,200608
4595,27247,57,22456672,200608
4600,27247,61,21682756,200608
4605,27247,60,21454440,200608
4611,27247,5,20472648,200608
4616,27247,99,20382096,200608
4621,27247,12,23082768,200608
4626,27247,95,22272064,200608
4631,27247,90,20771056,200608
4636,27247,67,22813352,200608
4641,27247,0,21968496,200608
4646,27247,63,20607872,200608
4652,27247,86,22399596,200608
4657,27247,97,20711564,200608
4662,27247,0,23316012,200608
4667,27247,1,22118344,200608
4672,27247,97,18849236,200608
4677,27247,98,19054768,200608
4682,27247,29,20804688,200608
4687,27247,79,22459836,200608
4692,27247,76,20488024,200608
4698,27247,0,23947196,200608
4703,27247,70,24512392,200608
4708,27247,78,21697036,200608
4713,27247,82,20297108,200608
4718,27247,63,20607252,200608
4723,27247,94,20605712,200608
4728,27247,0,25556432,200608
4733,27247,0,25955648,200608
4738,27247,35,23609256,200608
4744,27247,86,22545448,200608
4749,27247,66,20579708,200608
4754,27247,43,21033972,200608
4759,27247,0,25668880,200608
4764,27247,0,25463616,200608
4769,27247,46,22361900,200608
4774,27247,68,21315104,200608
4779,27247,12,21636816,200608
4784,27247,95,20547928,200608
4790,27247,92,21813420,200608
4795,27247,21,22198796,200608
4800,27247,29,23963008,200608
4805,27247,99,21538160,200608
4810,27247,0,21829076,200608
4815,27247,67,21151980,200608
4820,27247,37,21832900,200608
4825,27247,90,21286200,200608
4831,27247,62,22015924,200608
4836,27247,0,22870336,200608
4841,27247,1,21752880,200608
4846,27247,66,21525300,200608
4852,27247,0,21859824,200608
4857,27247,96,20140884,200608
4862,27249,63,20844776,200608
4868,27249,30,20667608,200608
4873,27249,97,19869136,200608
4878,27249,64,20758540,200608
4883,27249,53,22507096,200608
4888,27249,0,23133440,200608
4893,27249,40,21728380,200608
4898,27249,74,20917020,200608
4903,27249,5,21367712,200608
4908,27249,85,21245572,200608
4914,27249,70,20843580,200608
4919,27249,96,21567388,200608
4924,27249,97,22344624,200608
4929,27249,1,22792948,200608
4934,27249,99,20840508,200608
4939,27249,85,20711732,200608
4944,27249,89,22445772,200608
4949,27249,0,25332068,200608
4954,27249,16,22204432,200608
4960,27249,75,23186232,200608
4965,27249,24,21462528,200608
4971,27249,71,20703960,200608
4976,27249,53,20210980,200608
4981,27249,96,21005152,200608
4986,27249,97,21192432,200608
4991,27249,97,23090612,200608
4996,27249,0,24562476,200608
5001,27249,26,20851108,200608
5006,27249,57,18920080,200608
5011,27249,97,22161032,200608
5016,27249,99,21313348,200608
5022,27249,38,22417100,200608
5027,27249,75,22889996,200608
5032,27249,0,24974076,200608
5037,27249,0,23034436,200608
5042,27249,66,22868584,200608
5047,27249,0,22619312,200608
5052,27249,0,24466688,200608
5057,27249,0,23851412,200608
5062,27249,81,19598352,200608
5068,27249,67,20525388,200608
5073,27249,58,21026252,200608
5078,27249,99,22068504,200608
5083,27249,90,21112108,200608
5088,27249,25,20435392,200608
5093,27249,45,21733444,200608
5098,27249,97,19964384,200608
5103,27249,88,21044684,200608
5108,27249,85,21978148,200608
5114,27249,94,19004360,200608
5119,27249,80,20771864,200608
5124,27249,10,24452500,200608
5129,27249,55,24341144,200608
5134,27249,74,23502076,200608
5139,27249,0,24626384,200608
5144,27249,0,23036528,200608
5149,27249,0,21551952,200608
5155,27249,86,21230428,200608
5160,27249,98,21836864,200608
5165,27249,95,22844676,200608
5170,27249,0,23952980,200608
5175,27249,0,25236256,200608
5180,27249,13,21216936,200608
5185,27249,69,20304864,200608
5190,27249,81,19249392,200608
5195,27249,100,20468140,200608
5201,27249,0,22645008,200608
5206,27249,16,20387868,200608
5212,27249,99,19245572,200608
5217,27249,100,20032816,200608
5222,27249,0,23038184,200608
5227,27249,48,25060016,200608
5232,27249,0,23130188,200608
5237,27249,12,22919116,200608
5243,27249,68,22449228,200608
5248,27249,93,23360572,200608
5253,27249,84,23210576,200608
5258,27249,8,23837308,200608
5263,27249,0,23598384,200608
5268,27249,29,21930156,200608
5273,27249,18,19972812,200608
5278,27249,4,21563440,200608
5284,27249,96,22393624,200608
5289,27249,19,20259540,200608
5294,27249,100,20727916,200608
5299,27249,9,24523836,200608
5304,27249,100,23154308,200608
5309,27249,11,24300588,200608
5314,27249,0,23431220,200608
5319,27249,2,23700712,200608
5325,27249,20,24191100,200608
5332,27249,0,23744456,200608
5337,27249,21,20087720,200608
5342,27249,43,20925388,200608
5347,27249,32,20555736,200608
5352,27249,5,20803828,200608
5357,27249,95,21693208,200608
5362,27249,94,21351216,200608
5367,27249,93,24403008,200608
5372,27249,78,23388712,200608
5378,27249,0,24507456,200608
5383,27249,56,21235600,200608
5388,27249,96,20841484,200608
5393,27249,95,21838940,200608
5398,27249,97,20808596,200608
5403,27249,44,21232960,200608
5408,27249,4,19889680,200608
5413,27249,64,19621988,200608
5418,27249,24,20712392,200608
5424,27249,97,19509048,200608
5429,27249,29,19518116,200608
5434,27249,69,19044528,200608
5439,27249,98,19257004,200608
5444,27249,1,19662568,200608
5450,27249,74,19652524,200608
5455,27249,97,20353112,200608
5461,27249,27,19851344,200608
5466,27249,0,23731992,200608
5471,27249,65,22229988,200608
5476,27249,68,22513260,200608
5481,27249,97,21696776,200608
5486,27249,82,20353972,200608
5491,27249,90,21467904,200608
5496,27249,72,23302564,200608
5502,27249,0,24358420,200608
5507,27249,0,24019712,200608
5512,27249,0,23691020,200608
5517,27249,0,23129728,200608
5522,27249,1,22856196,200608
5527,27249,0,23161456,200608
5532,27249,37,20938476,200608
5537,27249,99,20663952,200608
5542,27249,49,24375464,200608
5548,27249,0,26394276,200608
5553,27249,0,25023044,200608
5558,27249,65,21790044,200608
5563,27249,0,21612652,200608
5568,27249,97,20782288,200608
5573,27249,69,22835608,200608
5578,27249,0,24400744,200608
5583,27249,32,24262080,200608
5589,27249,12,21314652,200608
5594,27249,96,21886836,200608
5599,27249,95,21425884,200608
5604,27249,4,20970576,200608
5609,27249,72,22318860,200608
5614,27249,49,23863232,200608
5619,27249,0,25654064,200608
5624,27249,0,25495112,200608
5629,27249,46,23521104,200608
5634,27249,41,19743404,200608
5640,27249,9,20449764,200608
5645,27249,70,19728272,200608
5650,27249,66,20515408,200608
5655,27249,90,20483876,200608
5660,27249,3,22018028,200608
5665,27249,17,25261976,200608
5670,27249,23,25262724,200608
5675,27249,0,25224544,200608
5681,27249,0,24929376,200608
5686,27249,0,23825088,200608
5692,27249,86,22017504,200608
5697,27249,99,22089776,200608
5702,27249,0,24901600,200608
5708,27249,13,23548368,200608
5713,27249,1,23421312,200608
5718,27249,75,21691100,200608
5723,27249,63,21155824,200608
5728,27249,83,19339228,200608
5733,27249,61,19813312,200608
5738,27249,34,20691056,200608
5743,27249,99,19727452,200608
5749,27249,93,20455480,200608
5754,27249,78,20500484,200608
5759,27249,65,20997616,200608
5764,27249,65,21292240,200608
5769,27249,46,22097956,200608
5774,27249,81,22119488,200608
5779,27249,81,22199384,200608
5784,27249,72,23005764,200608
5789,27249,14,23534048,200608
5795,27249,91,22198544,200608
5800,27249,33,23066984,200608
5805,27249,44,19254856,200608
5812,27249,22,19723072,200608
5817,27249,91,19082176,200608
5822,27249,88,18919588,200608
5827,27249,81,19047848,200608
5832,27249,71,21141080,200608
5838,27249,0,23404300,200608
5843,27249,0,23298152,200608
5848,27249,17,24647232,200608
5853,27249,69,22996808,200608
5858,27249,70,21551616,200608
5863,27249,60,21159352,200608
5868,27249,79,21357148,200608
5873,27249,63,22422320,200608
5879,27249,0,23635564,200608
5884,27249,0,24852564,200608
5889,27249,0,20936016,200608
5894,27249,65,20129672,200608
5899,27249,84,21202860,200608
5904,27249,97,23581964,200608
5909,27249,0,24968516,200608
5914,27249,0,23281960,200608
5919,27249,64,20249152,200608
5924,27249,29,20359584,200608
5931,27249,97,19930952,200608
5936,27249,15,21661496,200608
5941,27249,0,24808288,200608
5946,27249,0,23285408,200608
5951,27249,56,19897336,200608
5956,27249,78,21156464,200608
5962,27249,18,23688308,200608
5967,27249,0,24357472,200608
5972,27249,65,20245484,200608
5977,27249,82,20480760,200608
5982,27249,97,23540384,200608
5987,27249,0,24319300,200608
5992,27249,28,21387400,200608
5997,27249,39,19913308,200608
6003,27249,95,20993460,200608
6008,27249,0,24982460,200608
6013,27249,0,24883084,200608
6018,27249,66,23132784,200608
6023,27249,77,19814640,200608
6028,27249,76,19883132,200608
6033,27249,60,22325512,200608
6038,27249,0,24755408,200608
6044,27249,0,24480256,200608
6049,27249,49,20576808,200608
6054,27249,17,20241984,200608
6059,27249,98,21207084,200608
6064,27249,97,23577388,200608
6069,27249,0,25021304,200608
6074,27249,28,23489340,200608
6079,27249,80,20183788,200608
6084,27249,42,19893596,200608
6090,27249,79,21254612,200608
6095,27249,68,22495036,200608
6100,27249,0,24906000,200608
6105,27249,35,21077580,200608
6110,27249,33,19931912,200608
6115,27249,33,21340096,200608
6120,27249,95,23653956,200608
6125,27249,0,24723892,200608
6130,27249,51,23739804,200608
6136,27249,56,21175460,200608
6141,27249,31,19780288,200608
6146,27249,97,19953464,200608
6151,27249,99,22324048,200608
6156,27249,0,24813636,200608
6161,27249,2,23793940,200608
6166,27249,0,24263016,200608
6172,27249,60,21275600,200608
6177,27249,67,20695112,200608
6182,27249,63,21943624,200608
6188,27249,91,25302536,200608
6193,27249,0,31160376,200608
6198,27249,0,28241100,200608
6203,27249,1,26725688,200608
6208,27249,62,28953000,200608
6213,27249,85,31255704,200608
6218,27249,27,22910216,200608
6223,27249,100,22460780,200608
6228,27249,63,22311164,200608
6234,27249,82,22282884,200608
6239,27249,80,21924164,200608
6244,27249,95,21699056,200608
6249,27249,11,21378444,200608
6254,27249,58,21298040,200608
6259,27249,82,21208852,200608
6264,27249,63,20829508,200608
6269,27249,67,20665012,200608
6274,27249,100,20568828,200608
6280,27249,95,20216524,200608
6285,27249,97,20090496,200608
6292,27249,70,19785444,200608
6297,27249,0,19912340,200608
6302,27249,99,19646752,200608
6307,27249,38,19119956,200608
6312,27249,0,19421520,200608
6317,27249,91,18777568,200608
6322,27249,20,18844812,200608
6327,27249,77,18793208,200608
6332,27249,93,18352208,200608
6338,27249,55,18068348,200608
6343,27249,52,18336108,200608
6348,27249,80,17892636,200608
6353,27249,43,17576952,200608
6358,27249,31,17731184,200608
6363,27249,100,17232824,200608
6368,27249,69,17032836,200608
6373,27249,0,17280064,200608
6379,27249,80,15870244,200608
6384,27249,70,15392100,200608
```

```
$ cat out/m6/gpu/gpu-smallest-20261123T111732Z.samples.csv
seconds,gpu_mem_mib,gpu_util_percent,gpu_server_rss_kib,prove_rss_kib
0,0,0,0,15072
5,487,0,6492556,37228
10,491,1,9653776,37228
15,3603,0,11205096,37964
20,11341,0,12047488,37964
```

### 5. The proof verified here, and what the verifier refuses

`scripts/m5-gpu-verify.sh` builds the verifier, verifies the proof against the model commitment that the
repository records (`tests/expected/gpt2-int.digests.txt`, not the one of the request file) and the tracked
request `tests/requests/gpt2-512x512.txt`, makes changed copies with `tests/m5/change.py` and verifies each.
`M5_CHANGED=out/m6/gpu-changed` puts the copies under `out/m6` instead of the default `out/m5/gpu-changed`. The
cases: 1 is the proof as it is. 2 to 6 change the claim (the mode the caller expects, the model commitment in
the request and in the caller's, the semantics identifier, prompt token 0 from 464 to 465, reply token 511 from
373 to 374). 7 is the proof file with the last reply token changed in its public values, and the request with
the same change, so the two agree. 8 is the proof file with one bit of byte 638,377 of 1,276,755 changed, 9 the
first half of it, 10 the file without its last byte. 11 passes the recorded commitment to the caller and a
request that names another. Each case has exit code 1 and the word expected. The first run of the newly built
command took 0.51 s, the second, below the block, 0.03 s.

```
$ M5_CHANGED=out/m6/gpu-changed scripts/m5-gpu-verify.sh out/m6/gpu/gpu-512x512-20261123T111732Z.proof tests/requests/gpt2-512x512.txt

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
    Finished `release` profile [optimized] target(s) in 21.80s
       21.83 real        85.96 user         7.11 sys
           706052096  maximum resident set size

## The proof made on the GPU machine, verified here against the recorded model commitment
$ /usr/bin/time -l crates/verifier/target/release/intgpt2-verify --proof out/m6/gpu/gpu-512x512-20261123T111732Z.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a 2>&1 && echo 'exit code 0'
expected program: verifying key hash 0x0071c455e117adc28cba85cb41b6203f78442c1ec57eb03b1f3fbde4ed8087fe, guest file of 204360 bytes with sha256 8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06, SP1 6.10.0
expected claim: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 512 tokens reply 512 tokens
proof file: 1276755 bytes, sha256 00c8c139941c663fc872221b8340a3f6f68aa76e751b1d990839004df5428aa6
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 4186 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 4154 bytes, followed by a digest of 32 bytes
reported, not required: sha256 of the logits in the public values fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43 (a test aid)
VERIFIED
        0.51 real         0.05 user         0.02 sys
             8617984  maximum resident set size
             7405976  peak memory footprint
exit code 0

## The changed copies, each with one thing changed
$ python3 -I tests/m5/change.py out/m6/gpu/gpu-512x512-20261123T111732Z.proof tests/requests/gpt2-512x512.txt out/m6/gpu-changed
in out/m6/gpu-changed:
  commitment.txt: the request with the first digit of the commitment changed
  semantics.txt: the request with another semantics identifier
  prompt.txt: the request with prompt token 0 changed from 464 to 465
  reply.txt: the request with reply token 511 changed from 373 to 374
  public-values.proof: the proof file with the last reply token changed in its public values, as in reply.txt
  flipped.proof: the proof file with one bit of byte 638377 of 1276755 changed
  half.proof: the first 638377 bytes of the proof file
  short.proof: the proof file without its last byte

## The verifier on the proof, on changed claims, changed public values, a changed and two truncated proofs, and a caller who contradicts the request
$ crates/verifier/target/release/intgpt2-verify --proof out/m6/gpu/gpu-512x512-20261123T111732Z.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v1 --mode checked
VERIFIED
CASE 1 pass: accepted, exit code 0
$ crates/verifier/target/release/intgpt2-verify --proof out/m6/gpu/gpu-512x512-20261123T111732Z.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --mode plain
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
CASE 2 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m6/gpu/gpu-512x512-20261123T111732Z.proof --request out/m6/gpu-changed/commitment.txt --commitment 0143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-commitment: the proof is about another claim: another model commitment
CASE 3 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m6/gpu/gpu-512x512-20261123T111732Z.proof --request out/m6/gpu-changed/semantics.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v2
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
CASE 4 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m6/gpu/gpu-512x512-20261123T111732Z.proof --request out/m6/gpu-changed/prompt.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 464, expected 465
CASE 5 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m6/gpu/gpu-512x512-20261123T111732Z.proof --request out/m6/gpu-changed/reply.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-reply: the proof is about another claim: reply token 511 is 373, expected 374
CASE 6 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m6/gpu-changed/public-values.proof --request out/m6/gpu-changed/reply.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED public-values: the public values in the file are not those the proof commits to
CASE 7 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m6/gpu-changed/flipped.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
CASE 8 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m6/gpu-changed/half.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED file: not a proof file: io error: unexpected end of file
CASE 9 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m6/gpu-changed/short.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED file: not a proof file: io error: unexpected end of file
CASE 10 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m6/gpu/gpu-512x512-20261123T111732Z.proof --request tests/requests/gpt2-512x512.txt --commitment 0143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED request: the request file names another model commitment than --commitment
CASE 11 pass: refused for the expected reason, exit code 1
VERIFIER cases=11 faults=0

M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED
```

The proof verified once more, with the wall time and memory of the command; the smallest proof of the run,
against its own request, which `intgpt2 make-request` makes, and the commitment recorded for `synth-c`; and the
lines of the record of milestone M3 that have the SHA-256 of the logits that the proof's public values end with:
there the native run, the native check of the hints and the guest in SP1's executor gave it for this request.

```
$ /usr/bin/time -l crates/verifier/target/release/intgpt2-verify --proof out/m6/gpu/gpu-512x512-20261123T111732Z.proof --request tests/requests/gpt2-512x512.txt --commitment $(sed -n "s/^commitment //p" tests/expected/gpt2-int.digests.txt) 2>&1 | grep -E "^(VERIFIED|REFUSED)| real |maximum resident|footprint"
VERIFIED
        0.03 real         0.02 user         0.00 sys
             8077312  maximum resident set size
             6848872  peak memory footprint
$ cargo build --release 2>&1 | tail -1
    Finished `release` profile [optimized] target(s) in 3.50s
$ target/release/intgpt2 make-request --weights tests/fixtures/synth-c.bin --tokens tests/fixtures/synth-c.tokens.txt --id s0 --prompt 4 --new 5 > out/m6/synth-c-4x5.txt
$ crates/verifier/target/release/intgpt2-verify --proof out/m6/gpu/gpu-smallest-20261123T111732Z.proof --request out/m6/synth-c-4x5.txt --commitment $(sed -n "s/^commitment //p" tests/fixtures/synth-c.greedy.txt)
expected program: verifying key hash 0x0071c455e117adc28cba85cb41b6203f78442c1ec57eb03b1f3fbde4ed8087fe, guest file of 204360 bytes with sha256 8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06, SP1 6.10.0
expected claim: mode checked commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 semantics intgpt2-v1 prompt 4 tokens reply 5 tokens
proof file: 1272695 bytes, sha256 78dac37554610e3b93247b56e9fc93505e7789f550fde5aa34c837138d0b8f54
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 126 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 94 bytes, followed by a digest of 32 bytes
reported, not required: sha256 of the logits in the public values 5e88f50a40f32321b431f9b2acadda60003e32570aa6518580fa83505b149895 (a test aid)
VERIFIED
$ grep fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43 research/runs/M3-exit-test.md
request prompt 512 reply 512 logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43 values 25731584
checked logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
checked logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
committed: sha256 of the logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
native: sha256 of the logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
check: sha256 of the logits equals native: fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
check: sha256 of the logits of the native run with hinted products equals both: fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
```

### 6. The bundle, made again at the commit it was made from

The set-up of the same clone for the bundle and the test suite: `protoc`, GPT-2 124M and the integer weights
file, a build of `crates/sp1`, which builds the guest, and its `PROGRAM` line. Then the bundle of the run,
made again by `scripts/m5-bundle.sh 512x512` at commit `a385273`; the clone is put back at the recorded commit
after it. The tar has the size and the SHA-256 that the session that made the run reported, and so has the file
in the working copy, whose `commit.txt` names that commit. Its request is the tracked one.

```
$ scripts/install-protoc.sh
installed: .tools/protoc-29.4 (libprotoc 29.4)
$ scripts/m1-setup.sh 2>&1 | tail -5
531M	attachments/raw/gpt2
 128057104 out/gpt2-int.bin
uv keeps the packages it downloaded in its own cache, outside this checkout (uv cache dir).

M1 SET-UP DONE (wall time of this script: 62 s)
$ shasum -a 256 out/gpt2-int.bin | cut -d' ' -f1
9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
$ source scripts/env.sh && (cd crates/sp1 && cargo build --release --locked 2>&1 | grep -E '^(warning: intgpt2-sp1|error)|^    Finished')
warning: intgpt2-sp1@0.1.0: rustc +succinct --version: "rustc 1.96.0-dev\n"
warning: intgpt2-sp1@0.1.0: intgpt2-guest built at 2026-11-23 19:47:43
    Finished `release` profile [optimized] target(s) in 1m 28s
$ crates/sp1/target/release/intgpt2-sp1 program
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
$ git checkout -q a385273531989df2a1db115476b188a5f20923a7 && scripts/m5-bundle.sh 512x512; git checkout -q m6-full-request-2026-11-23 && git rev-parse HEAD
intgpt2 witness: 9 positions, 14 threads, 0.00 s (weights file read before the clock started; writing out/m5/m5-bundle/requests/smallest.hints.bin included)
hints values 2036 bytes 8144 sha256 218e0b28d20edb0dc917772e30256b0aa57ee435fd83e296257bbf2366b2e84a
intgpt2 witness: 1024 positions, 14 threads, 3.52 s (weights file read before the clock started; writing out/m5/m5-bundle/requests/512x512.hints.bin included)
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
commit a385273531989df2a1db115476b188a5f20923a7
files in the bundle, with their sizes in bytes:
            41  m5-bundle/commit.txt
     128057104  m5-bundle/gpt2-int.bin
        204360  m5-bundle/intgpt2-guest
       4587520  m5-bundle/repo.tar
     782698496  m5-bundle/requests/512x512.hints.bin
          4747  m5-bundle/requests/512x512.txt
          8144  m5-bundle/requests/smallest.hints.bin
           378  m5-bundle/requests/smallest.txt
           673  m5-bundle/SHA256SUMS
wrote out/m5/m5-bundle.tar: 915578880 bytes, sha256 80571b23d45844db97e5680e61fe303a95118c06db4a47919ea04cd0007f75f0
On the rented GPU machine: tar xf m5-bundle.tar && cd m5-bundle && sha256sum -c SHA256SUMS &&
tar xf repo.tar && cd zkvm-inference && scripts/m5-gpu-setup.sh ..    (README.md, "Set up", M5)
520722f97f8885a7cb7fdd468eb515a8ea4af0df
$ shasum -a 256 out/m5/m5-bundle.tar | cut -d' ' -f1; ls -l out/m5/m5-bundle.tar | awk '{print $5}'
80571b23d45844db97e5680e61fe303a95118c06db4a47919ea04cd0007f75f0
915578880
$ shasum -a 256 <the working copy of this repository>/out/m5/m5-bundle.tar | cut -d' ' -f1; cat <the working copy of this repository>/out/m5/m5-bundle/commit.txt
80571b23d45844db97e5680e61fe303a95118c06db4a47919ea04cd0007f75f0
a385273531989df2a1db115476b188a5f20923a7
$ shasum -a 256 out/m5/m5-bundle/requests/512x512.txt tests/requests/gpt2-512x512.txt
18380e9e73a344ae8572c406fce2d38adb3527f89af78b5558793e2b38d64753  out/m5/m5-bundle/requests/512x512.txt
18380e9e73a344ae8572c406fce2d38adb3527f89af78b5558793e2b38d64753  tests/requests/gpt2-512x512.txt
$ git status --short | wc -l
       0
```

### 7. The figures derived

The script on the log of section 3 and the table of samples of section 4, with the record of milestone M5 as the
starting points of the projections (`--bases`): the proofs of 16 + 16 and 64 + 64 tokens of its part B. The
rate of each proof is derived from its proving time and the cycles and gas of its request in the record of
milestone M3; the projections apply the rate of a short proof to the full request.

```
$ python3 -I model/m5_proof.py out/m6/gpu/gpu-run-512x512-20261123T111732Z.log out/m6/gpu/gpu-512x512-20261123T111732Z.samples.csv --bases research/runs/M5-exit-test.md
measured inputs: out/m6/gpu/gpu-run-512x512-20261123T111732Z.log, out/m6/gpu/gpu-512x512-20261123T111732Z.samples.csv; projected from the proofs of GPT-2 124M on a GPU in: research/runs/M5-exit-test.md; cycles and PGU of GPT-2 124M: research/runs/M3-exit-test.md
== every proof of the file (times, bytes and memory measured; GB = 10^9 bytes, derived)
  1. a synthetic model (5,944 bytes of weights), 4 + 5 tokens, mode checked, prover cuda, compressed
     proving 2.792 s; setting up the key 17.060 s; building SP1's client 1.295 s; one verification by SP1's client 0.124 s
     proof 1,272,695 bytes; public values 126 bytes; peak resident memory of the proving process 40,308,736 bytes = 0.04 GB
     peak resident memory of the GPU server, another process: 12,471,848,960 bytes = 12.47 GB
     cycles not counted
  2. GPT-2 124M, 512 + 512 tokens, mode checked, prover cuda, compressed
     proving 6358.076 s; setting up the key 17.022 s; building SP1's client 0.993 s; one verification by SP1's client 0.128 s
     proof 1,276,755 bytes; public values 4,186 bytes; peak resident memory of the proving process 2,487,296,000 bytes = 2.49 GB
     peak resident memory of the GPU server, another process: 32,282,886,144 bytes = 32.28 GB
     22,108,731,834 cycles and 31,330,818,140 PGU (measured, the record of milestone M3): 3,477,268 cycles and 4,927,720 PGU per second of proving (derived)
== projections from the proof of 16 + 16 tokens: 1048.124 s of proving (measured), 3,260,186,740 cycles and 4,557,022,592 PGU (measured, the record of milestone M3)
  3,110,497 cycles per second and 4,347,790 PGU per second (derived)
  The rate of one proof, applied to the recorded cycles and PGU of another request. The fixed part of a proof is inside the rate, and proving need not grow in proportion to either.
  64 + 64 tokens, 4,536,845,609 cycles and 6,345,161,780 PGU (measured at milestone M3): 1,459 s by cycles, 1,459 s by PGU, that is 24.3 and 24.3 minutes (projected)
  512 + 512 tokens, 22,108,731,834 cycles and 31,330,818,140 PGU (measured at milestone M3): 7,108 s by cycles, 7,206 s by PGU, that is 118.5 and 120.1 minutes (projected)
    proved in 6,358.076 s (measured): 0.895 times the projection by cycles, 0.882 times the one by PGU (derived)
== projections from the proof of 64 + 64 tokens: 1441.584 s of proving (measured), 4,536,845,609 cycles and 6,345,161,780 PGU (measured, the record of milestone M3)
  3,147,125 cycles per second and 4,401,521 PGU per second (derived)
  The rate of one proof, applied to the recorded cycles and PGU of another request. The fixed part of a proof is inside the rate, and proving need not grow in proportion to either.
  512 + 512 tokens, 22,108,731,834 cycles and 31,330,818,140 PGU (measured at milestone M3): 7,025 s by cycles, 7,118 s by PGU, that is 117.1 and 118.6 minutes (projected)
    proved in 6,358.076 s (measured): 0.905 times the projection by cycles, 0.893 times the one by PGU (derived)
== the proof of 512 + 512 tokens, the full request, beside what the proofs of smaller requests project for it
  proved in 6,358.076 s of proving (measured), that is 106.0 minutes (derived)
  from the proof of 16 + 16 tokens, 1,048.124 s: 7,108 s by cycles and 7,206 s by PGU, as projected above; the proof took 0.895 and 0.882 times these (derived)
  from the proof of 64 + 64 tokens, 1,441.584 s: 7,025 s by cycles and 7,118 s by PGU, as projected above; the proof took 0.905 and 0.893 times these (derived)
== the largest samples while a proof was made (measured every few seconds; a peak between two samples is not seen; GB derived)
  smallest: GPU memory in use 11,341 MiB; GPU server 12,047,488 KiB = 12.34 GB of resident memory; 5 samples
  512x512: GPU memory in use 27,249 MiB; GPU server 31,255,704 KiB = 32.01 GB of resident memory; 1241 samples
== tables of samples: how busy the GPU was, as nvidia-smi gave it at each sample, over the whole command, the set-up of the key included
  gpu-512x512-20261123T111732Z: 1241 samples over 6,384 s; GPU utilisation 0 % in 317 of them and 90 % or more in 228 (measured), 45.4 % on average over the samples (derived); largest GPU memory in use 27,249 MiB (measured)
$ git status --short | wc -l
       0
```

The same on this file, which holds the log and the tables of samples of the run, whole, and the timed commands
of this record: `--m6` is `research/runs/M6-exit-test.md` with `--bases research/runs/M5-exit-test.md`. The
figures of the proofs and of the samples are those of the block above; the last part lists the commands shown
with `/usr/bin/time -l`.

```
$ python3 -I model/m5_proof.py --m6
measured inputs: research/runs/M6-exit-test.md; projected from the proofs of GPT-2 124M on a GPU in: research/runs/M5-exit-test.md; cycles and PGU of GPT-2 124M: research/runs/M3-exit-test.md
== every proof of the file (times, bytes and memory measured; GB = 10^9 bytes, derived)
  1. a synthetic model (5,944 bytes of weights), 4 + 5 tokens, mode checked, prover cuda, compressed
     proving 2.792 s; setting up the key 17.060 s; building SP1's client 1.295 s; one verification by SP1's client 0.124 s
     proof 1,272,695 bytes; public values 126 bytes; peak resident memory of the proving process 40,308,736 bytes = 0.04 GB
     peak resident memory of the GPU server, another process: 12,471,848,960 bytes = 12.47 GB
     cycles not counted
  2. GPT-2 124M, 512 + 512 tokens, mode checked, prover cuda, compressed
     proving 6358.076 s; setting up the key 17.022 s; building SP1's client 0.993 s; one verification by SP1's client 0.128 s
     proof 1,276,755 bytes; public values 4,186 bytes; peak resident memory of the proving process 2,487,296,000 bytes = 2.49 GB
     peak resident memory of the GPU server, another process: 32,282,886,144 bytes = 32.28 GB
     22,108,731,834 cycles and 31,330,818,140 PGU (measured, the record of milestone M3): 3,477,268 cycles and 4,927,720 PGU per second of proving (derived)
== projections from the proof of 16 + 16 tokens: 1048.124 s of proving (measured), 3,260,186,740 cycles and 4,557,022,592 PGU (measured, the record of milestone M3)
  3,110,497 cycles per second and 4,347,790 PGU per second (derived)
  The rate of one proof, applied to the recorded cycles and PGU of another request. The fixed part of a proof is inside the rate, and proving need not grow in proportion to either.
  64 + 64 tokens, 4,536,845,609 cycles and 6,345,161,780 PGU (measured at milestone M3): 1,459 s by cycles, 1,459 s by PGU, that is 24.3 and 24.3 minutes (projected)
  512 + 512 tokens, 22,108,731,834 cycles and 31,330,818,140 PGU (measured at milestone M3): 7,108 s by cycles, 7,206 s by PGU, that is 118.5 and 120.1 minutes (projected)
    proved in 6,358.076 s (measured): 0.895 times the projection by cycles, 0.882 times the one by PGU (derived)
== projections from the proof of 64 + 64 tokens: 1441.584 s of proving (measured), 4,536,845,609 cycles and 6,345,161,780 PGU (measured, the record of milestone M3)
  3,147,125 cycles per second and 4,401,521 PGU per second (derived)
  The rate of one proof, applied to the recorded cycles and PGU of another request. The fixed part of a proof is inside the rate, and proving need not grow in proportion to either.
  512 + 512 tokens, 22,108,731,834 cycles and 31,330,818,140 PGU (measured at milestone M3): 7,025 s by cycles, 7,118 s by PGU, that is 117.1 and 118.6 minutes (projected)
    proved in 6,358.076 s (measured): 0.905 times the projection by cycles, 0.893 times the one by PGU (derived)
== the proof of 512 + 512 tokens, the full request, beside what the proofs of smaller requests project for it
  proved in 6,358.076 s of proving (measured), that is 106.0 minutes (derived)
  from the proof of 16 + 16 tokens, 1,048.124 s: 7,108 s by cycles and 7,206 s by PGU, as projected above; the proof took 0.895 and 0.882 times these (derived)
  from the proof of 64 + 64 tokens, 1,441.584 s: 7,025 s by cycles and 7,118 s by PGU, as projected above; the proof took 0.905 and 0.893 times these (derived)
== the largest samples while a proof was made (measured every few seconds; a peak between two samples is not seen; GB derived)
  smallest: GPU memory in use 11,341 MiB; GPU server 12,047,488 KiB = 12.34 GB of resident memory; 5 samples
  512x512: GPU memory in use 27,249 MiB; GPU server 31,255,704 KiB = 32.01 GB of resident memory; 1241 samples
== tables of samples: how busy the GPU was, as nvidia-smi gave it at each sample, over the whole command, the set-up of the key included
  gpu-512x512-20261123T111732Z: 1241 samples over 6,384 s; GPU utilisation 0 % in 317 of them and 90 % or more in 228 (measured), 45.4 % on average over the samples (derived); largest GPU memory in use 27,249 MiB (measured)
  gpu-smallest-20261123T111732Z: 5 samples over 20 s; GPU utilisation 0 % in 4 of them and 90 % or more in 0 (measured), 0.2 % on average over the samples (derived); largest GPU memory in use 11,341 MiB (measured)
== wall time, largest resident set and, where shown, peak memory footprint of every command shown with /usr/bin/time -l (measured; GB = 10^9 bytes, derived)
     21.83 s     706,052,096 bytes =  0.71 GB  /usr/bin/time -l env -u PROTOC cargo build --release --locke ... '^(warning|error|    Finished)| real |maximum resident'
      0.51 s       8,617,984 bytes =  0.01 GB; footprint 0.01 GB  /usr/bin/time -l crates/verifier/target/release/intgpt2-veri ... 9d6e7ee972e6bbb3901a8d93500a 2>&1 && echo 'exit code 0'
      0.03 s       8,077,312 bytes =  0.01 GB; footprint 0.01 GB  /usr/bin/time -l crates/verifier/target/release/intgpt2-veri ... "^(VERIFIED|REFUSED)| real |maximum resident|footprint"
   1838.18 s  10,730,455,040 bytes = 10.73 GB; footprint 0.00 GB  /usr/bin/time -l scripts/test-all.sh
```

### 8. The whole test suite

`scripts/test-all.sh` without `--quick`, in the same clone, after the commands above, with nothing uncommitted:
every test of the repository, the exit tests of M0 to M5 (part A) included, which make real proofs of a
synthetic model with SP1's CPU prover. It does not need the files of the GPU machine. Trimmed to the headings
of its steps and of the exit tests, the results of the tests, the lines that say what was compared, the cases,
the sweeps, and the last lines; the results of test binaries that hold no test, the `RESULT` and `SAMPLES`
lines of its CPU proofs and the timed commands inside it are left out. The whole output is 3,075 lines.

```
$ /usr/bin/time -l scripts/test-all.sh
=== 1/15 cost model scripts run (model/model.py, designs.py, m0_sp1.py, m1_products.py, m1_runs.py, m2_guest.py, m3_bounds.py, m3_checked.py, m4_tamper.py, m5_proof.py)
=== 2/15 packed kernel equals the plain loop (model/kernels)
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 3/15 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
=== 4/15 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.73s
=== 5/15 integer GPT-2, Python: primitives against the test vectors, synthetic models against plain integers; the check of the matrix products a second time in Python, on the synthetic models (convert/tests)
Ran 26 tests in 3.992s
OK
=== 6/15 integer GPT-2, Rust: the same vectors and synthetic models, the claim encoding, the native reference of a request, the check of the matrix products and the witness, and the native side of the tamper cases with a sweep over every hint of a request (crates/model, claim, check, host), first with overflow checks, then optimised
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.45s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.52s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.16s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.72s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.38s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.42s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.70s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 7/15 crates/model and crates/check have no floating point and compile for SP1's guest target
=== 8/15 the guest in SP1's executor, in mode plain and in mode checked, equals the native forward pass on the synthetic models; claims and hints it must refuse; the tamper cases, each refused for its reason; the guest program holds no path of this machine and is the one the verifier accepts proofs of; its inner loops can be read; the command prove with SP1's mock prover (crates/sp1, crates/guest)
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.90s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.85s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.55s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.86s
=== 9/15 the verifier on files that are no proofs and on forged ones, and its comparison of claims; the scripts of milestone M5 on made-up input; model/m5_proof.py on made-up lines (crates/verifier, tests/m5)
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.41s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.26s
test result: ok. 0 passed; 0 failed; 10 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Ran 28 tests in 44.894s
OK
Ran 21 tests in 0.301s
OK
=== 10/15 full-size M0 exit test (scripts/m0-exit-test.sh)
## Machine
## Tool versions
## Build host and guests
## Trivial guest: start-up only
## 100 MB input: read only, read and sum, read and hash, read, sum and hash (gas estimation on)
check: length equals native: 100000000 bytes
check: length equals native: 100000000 bytes
check: byte sum equals native: 12749159508
check: length equals native: 100000000 bytes
check: sha256 equals native: dbeb92f70cee3f1cf7662738e9a393720291af458f5fcb314b1fa1b476ac5bef
check: length equals native: 100000000 bytes
check: byte sum equals native: 12749159508
check: sha256 equals native: dbeb92f70cee3f1cf7662738e9a393720291af458f5fcb314b1fa1b476ac5bef
## The same with gas estimation off (bare executor; no cycle count is reported in this mode)
check: length equals native: 100000000 bytes
check: length equals native: 100000000 bytes
check: byte sum equals native: 12749159508
check: length equals native: 100000000 bytes
check: sha256 equals native: dbeb92f70cee3f1cf7662738e9a393720291af458f5fcb314b1fa1b476ac5bef
check: length equals native: 100000000 bytes
check: byte sum equals native: 12749159508
check: sha256 equals native: dbeb92f70cee3f1cf7662738e9a393720291af458f5fcb314b1fa1b476ac5bef
## Hint: an honest hint is accepted, a wrong one is rejected
## Field 2^61 - 1: cycles per multiply-accumulate over 1000000 products
## Derived figures, computed from the RESULT lines above
wall time of this script: 36 s
M0 EXIT TEST PASSED
=== 11/15 M1 exit test on GPT-2 124M (scripts/m1-exit-test.sh)
## Machine
## Tool versions
## Clause 1: SPEC-0003 is written
## Inputs: the download, the prompt set, the weights file
## Clause 2: NumPy and native Rust agree bit for bit on the 20 prompts
IDENTICAL: every digest of the NumPy run equals that of the Rust run
## The same for the greedy replies of 16 tokens
IDENTICAL: the greedy replies of the NumPy run equal those of the Rust run
## The same for one sequence of 1,024 tokens (the context length)
IDENTICAL: every digest of the NumPy run equals that of the Rust run
## Against the digests recorded on the development machine (tests/expected/)
## Clause 3: the fidelity report
## The first attempt of this milestone, measured again: head matrix stored plainly
## Unit tests that need the downloaded files
Ran 5 tests in 2.269s
OK
## Derived figures, computed from the lines above
wall time of this script: 118 s
M1 EXIT TEST PASSED
=== 12/15 M2 exit test, GPT-2 124M in the guest, mode plain (scripts/m2-exit-test.sh)
## Machine
## Tool versions
## Build: the native command, then the SP1 side, which compiles the guest for RISC-V
## Tests first: guest against native on the synthetic models, and the claims the guest must refuse
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.83s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.83s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.37s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.74s
## The request: 16 prompt tokens of the tracked prompt set, and the integer model's own greedy reply of 16
IDENTICAL: the request made from this weights file is the tracked request
## Estimate of the run, made before the first run from the dimensions and the M0 rates
## Clause 1: guest output equals native output bit for bit on the 16 + 16 request
check: public values are the claim as given: 186 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 16 tokens
check: sha256 of the logits equals native: 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
IDENTICAL: the digest of the logits the guest committed is the digest the native command printed: 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
## Clauses 2 and 3: the cycle count, and the instructions per multiply-add against docs/01 (derived from the lines above)
wall time of this script: 267 s
M2 EXIT TEST PASSED
=== 13/15 M3 exit test, GPT-2 124M in the guest, mode checked (scripts/m3-exit-test.sh)
## Machine
## Tool versions
## Build: the native command, then the SP1 side, which compiles the guest for RISC-V
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
## Tests first, natively: field arithmetic, the seed and the challenges against vectors made with Python integers; each check accepts the product and rejects a changed value; mode checked on the synthetic models
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.37s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.40s
## Tests first, in the guest: both modes against native on the synthetic models; one wrong hinted value makes the guest fail; the guest program holds no path of this machine
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.83s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.82s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.40s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.69s
## The request: 16 prompt tokens of the tracked prompt set, and the integer model's own greedy reply of 16 (the request of the M2 exit test)
IDENTICAL: the request made from this weights file is the tracked request
## The witness: the native run that writes the hints, and the check of them run natively
## Clause 1: the same request passes in mode checked
check: public values are the claim as given: 186 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 16 tokens
check: sha256 of the logits equals native: 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
check: sha256 of the logits of the native run with hinted products equals both: 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
IDENTICAL: the digest of the logits the guest committed in mode checked is the digest the native command printed: 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
## Clauses 2 and 3: the cycle count; cycles per multiply-accumulate of the check and per other value (derived from the lines above)
## Clause 3: what model/designs.py prints when it reads its rates from this run
wall time of this script: 66 s
M3 EXIT TEST PASSED
=== 14/15 M4 exit test, the tamper cases on GPT-2 124M in the guest (scripts/m4-exit-test.sh)
## Machine
## Tool versions
## Build: the native command, then the SP1 side, which compiles the guest for RISC-V
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
IDENTICAL: the guest program is the one of the record of milestone M3 (research/runs/M3-exit-test.md)
## Tests first, natively, on the synthetic models: the order of the hints as SPEC-0002 writes it is the order of the forward pass; every hinted value changed in turn is rejected by the check of its own place; every tamper case ends for the expected reason
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.68s
## Tests first, in the guest, on the synthetic models: every tamper case stops the guest for the expected reason, with exit code 1 and no public values; a seeded sample of changed hints; what a stop for another reason looks like to the harness; exit code 3; no exit code without gas estimation
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.69s
## The wider sweep, natively: on each synthetic model, every hinted value of one request (a prompt of 4 tokens and the greedy reply of 5) changed in four ways, one value at a time. The native check and the guest share crates/check; this is not a run of the guest
## The request on GPT-2 124M: 16 prompt tokens of the tracked prompt set, and the integer model's own greedy reply of 16 (the request of the M2 and M3 exit tests)
IDENTICAL: the request made from this weights file is the tracked request
## The cases on GPT-2 124M, natively: the steps of the guest run as native code on the changed inputs, with the first requirement that fails. Seconds, before any guest run
## A seeded sample of changed hints on GPT-2 124M, natively: two hinted values of each of the seven kinds of product, each changed in four ways
## The exit test: every case on GPT-2 124M in the guest, in mode checked, cheapest first
CASE 01 pass weight-first-byte | change: the first byte of the weights file (offset 0 of 128057104) has its lowest bit flipped; claim and hints as they were | expected: commitment: the SHA-256 of the weights file is not the commitment of the claim | native: commitment: the SHA-256 of the weights file is not the commitment of the claim | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:322:5: the SHA-256 of the weights file is not the model commitment | cycles=436201320 gas=1624441145 wall_s=9.1
CASE 02 pass weight-middle-byte | change: the byte in the middle of the weights file (offset 64028552 of 128057104) has its lowest bit flipped; claim and hints as they were | expected: commitment: the SHA-256 of the weights file is not the commitment of the claim | native: commitment: the SHA-256 of the weights file is not the commitment of the claim | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:322:5: the SHA-256 of the weights file is not the model commitment | cycles=436201320 gas=1624441145 wall_s=9.1
CASE 03 pass weight-last-byte | change: the last byte of the weights file (offset 128057103 of 128057104) has its lowest bit flipped; claim and hints as they were | expected: commitment: the SHA-256 of the weights file is not the commitment of the claim | native: commitment: the SHA-256 of the weights file is not the commitment of the claim | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:322:5: the SHA-256 of the weights file is not the model commitment | cycles=436201320 gas=1624441145 wall_s=9.3
CASE 04 pass hints-one-byte-short | change: the last byte of the hints left out: 15317055 bytes | expected: hints: not a whole number of 32-bit values | native: hints: not a whole number of 32-bit values | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:291:5: the hints are not a whole number of aligned 32-bit values | cycles=504729983 gas=1845806987 wall_s=10.7
CASE 05 pass hints-one-value-short | change: the last hinted value left out: 3829263 values | expected: length of the hints: 3829263 values where the request implies 3829264 | native: length of the hints: 3829263 values where the request implies 3829264 | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:363:14: the hints do not have the length the request implies: Length { expected: Some(3829264), found: 3829263 } | cycles=504733094 gas=1845809930 wall_s=10.7
CASE 06 pass hints-one-value-long | change: one value more, a zero, after the last: 3829265 values | expected: length of the hints: 3829265 values where the request implies 3829264 | native: length of the hints: 3829265 values where the request implies 3829264 | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:363:14: the hints do not have the length the request implies: Length { expected: Some(3829264), found: 3829265 } | cycles=504732817 gas=1845809665 wall_s=10.7
CASE 07 pass hint-first-value | change: the first hinted value (hint 0: product 1 (query, key and value), block 0, head 0, position 0, entry 0) plus 1 | expected: check: product 1 (query, key and value), block 0, head 0, position 0 | native: check: product 1 (query, key and value), block 0, head 0, position 0 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 0 } | cycles=540360558 gas=1880891112 wall_s=10.7
CASE 08 pass hint-absorbed | change: hint 17281 (product 1 (query, key and value), block 0, head 0, position 7, entry 1153) plus 1, a change that the requantisation rounds away: the operands of every product, the residual stream and every logit stay as they were, so nothing but the check can notice it | expected: check: product 1 (query, key and value), block 0, head 0, position 7 | native: check: product 1 (query, key and value), block 0, head 0, position 7 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 7 } | cycles=540748058 gas=1881241273 wall_s=10.7
CASE 09 pass hints-neighbours-exchanged | change: hints 1152 and 1153 exchanged, two neighbours among the results of one position (product 1 (query, key and value), block 0, head 0, position 0, entry 1152) | expected: check: product 1 (query, key and value), block 0, head 0, position 0 | native: check: product 1 (query, key and value), block 0, head 0, position 0 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 0 } | cycles=540360558 gas=1880891112 wall_s=10.7
CASE 10 pass hints-far-apart-exchanged | change: hints 2 and 3829261 exchanged (product 1 (query, key and value), block 0, head 0, position 0, entry 2; and product 6 (second MLP matrix), block 11, head 0, position 31, entry 765): the first of the two is the first check to fail | expected: check: product 1 (query, key and value), block 0, head 0, position 0 | native: check: product 1 (query, key and value), block 0, head 0, position 0 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 0 } | cycles=540360558 gas=1880891112 wall_s=10.7
CASE 11 pass prompt-first-token-old-hints | change: prompt token 0 changed from 464 to 465; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 0 | native: check: product 1 (query, key and value), block 0, head 0, position 0 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 0 } | cycles=540360556 gas=1880891111 wall_s=10.7
CASE 12 pass hint-product-1 | change: hint 119944 (product 1 (query, key and value), block 1, head 0, position 1, entry 1000) plus 1 | expected: check: product 1 (query, key and value), block 1, head 0, position 1 | native: check: product 1 (query, key and value), block 1, head 0, position 1 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 1, head: 0, position: 1 } | cycles=689192779 gas=2025549257 wall_s=12.9
CASE 13 pass hint-product-2 | change: hint 392047 (product 2 (scores), block 3, head 7, position 3, entry 1) minus 1 | expected: check: product 2 (scores), block 3, head 7, position 3 | native: check: product 2 (scores), block 3, head 7, position 3 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Scores, block: 3, head: 7, position: 3 } | cycles=989885256 gas=2316757190 wall_s=18.2
CASE 14 pass hint-product-3 | change: hint 620456 (product 3 (mix), block 5, head 2, position 6, entry 32) plus 1 | expected: check: product 3 (mix), block 5, head 2, position 6 | native: check: product 3 (mix), block 5, head 2, position 6 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Mix, block: 5, head: 2, position: 6 } | cycles=1286646322 gas=2604862775 wall_s=21.6
CASE 15 pass hint-product-4 | change: hint 870844 (product 4 (projection), block 7, head 0, position 8, entry 700) minus 1 | expected: check: product 4 (projection), block 7, head 0, position 8 | native: check: product 4 (projection), block 7, head 0, position 8 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Proj, block: 7, head: 0, position: 8 } | cycles=1597767575 gas=2906437292 wall_s=21.9
CASE 16 pass hint-product-5 | change: hint 1145663 (product 5 (first MLP matrix), block 9, head 0, position 11, entry 3071) plus 1 | expected: check: product 5 (first MLP matrix), block 9, head 0, position 11 | native: check: product 5 (first MLP matrix), block 9, head 0, position 11 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Fc, block: 9, head: 0, position: 11 } | cycles=1943375140 gas=3241314976 wall_s=28.0
CASE 17 pass hint-product-6 | change: hint 1398149 (product 6 (second MLP matrix), block 11, head 0, position 13, entry 5) minus 1 | expected: check: product 6 (second MLP matrix), block 11, head 0, position 13 | native: check: product 6 (second MLP matrix), block 11, head 0, position 13 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: MlpProj, block: 11, head: 0, position: 13 } | cycles=2289851393 gas=3577162344 wall_s=28.4
CASE 18 pass prompt-last-token-old-hints | change: prompt token 15 (the last) changed from 257 to 258; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 15 | native: check: product 1 (query, key and value), block 0, head 0, position 15 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 15 } | cycles=2291300612 gas=3578696704 wall_s=28.3
CASE 19 pass reply-first-token-old-hints | change: reply token 0 (the first; it is the input of position 16) changed from 1588 to 1589; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 16 | native: check: product 1 (query, key and value), block 0, head 0, position 16 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 16 } | cycles=2291355947 gas=3578746712 wall_s=28.3
CASE 20 pass reply-middle-token-old-hints | change: reply token 8 (the middle; it is the input of position 24) changed from 40 to 41; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 24 | native: check: product 1 (query, key and value), block 0, head 0, position 24 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 24 } | cycles=2291798813 gas=3579146899 wall_s=28.4
CASE 21 pass hint-product-7 | change: hint 3355568 (product 7 (output head), block 12, head 0, position 23, entry 25128) with its top bit flipped | expected: check: product 7 (output head), block 12, head 0, position 23 | native: check: product 7 (output head), block 12, head 0, position 23 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Head, block: 12, head: 0, position: 23 } | cycles=3195431438 gas=4466104890 wall_s=36.6
CASE 22 pass reply-last-token-old-hints | change: reply token 15 (the last; it is the input of position 31) changed from 553 to 554; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 31 | native: check: product 1 (query, key and value), block 0, head 0, position 31 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 31 } | cycles=3212442187 gas=4483473415 wall_s=37.0
CASE 23 pass hint-last-value | change: the last hinted value (hint 3829263: product 6 (second MLP matrix), block 11, head 0, position 31, entry 767) minus 1 | expected: check: product 6 (second MLP matrix), block 11, head 0, position 31 | native: check: product 6 (second MLP matrix), block 11, head 0, position 31 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: MlpProj, block: 11, head: 0, position: 31 } | cycles=3221463316 gas=4496367116 wall_s=36.5
CASE 24 pass prompt-token-hints-made-again | change: prompt token 15 changed from 257 to 258; the hints made again by the witness for the changed prompt and the old reply. The greedy reply to the changed prompt has token 13 where the old reply has 1588, at reply token 0 | expected: top-token rule: reply token 0 is not the top token of the logits before it | native: top-token rule: reply token 0 is not the top token of the logits before it | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:266:9: a reply token is not the top token of the logits before it | cycles=3222181234 gas=4496913249 wall_s=36.6
CASE 25 pass reply-first-token-hints-made-again | change: reply token 0 (the first) changed from 1588 to 1589; the hints made again by the witness for the changed reply | expected: top-token rule: reply token 0 is not the top token of the logits before it | native: top-token rule: reply token 0 is not the top token of the logits before it | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:266:9: a reply token is not the top token of the logits before it | cycles=3222181206 gas=4496912836 wall_s=36.9
CASE 26 pass reply-middle-token-hints-made-again | change: reply token 8 (the middle) changed from 40 to 41; the hints made again by the witness for the changed reply | expected: top-token rule: reply token 8 is not the top token of the logits before it | native: top-token rule: reply token 8 is not the top token of the logits before it | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:266:9: a reply token is not the top token of the logits before it | cycles=3227810016 gas=4501141075 wall_s=38.2
CASE 27 pass reply-last-token-hints-made-again | change: reply token 15 (the last) changed from 553 to 554; the hints made again by the witness for the changed reply | expected: top-token rule: reply token 15 is not the top token of the logits before it | native: top-token rule: reply token 15 is not the top token of the logits before it | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:266:9: a reply token is not the top token of the logits before it | cycles=3232735145 gas=4504839353 wall_s=39.1
CASE 28 pass another-model-with-its-own-commitment | change: the byte at offset 128057103 of the weights file has its lowest bit flipped, the commitment of the claim is the SHA-256 of the changed file, and the hints are made again: a request about another model, whose greedy reply to this prompt is the same reply. Not a rejection: this shows what the guest cannot refuse | expected: accepted | native: accepted | guest: exit code 0, 218 bytes of public values, no panic | cycles=3260186740 gas=4557022592 wall_s=38.1
CASE 29 pass control | change: nothing changed: the honest request under the same harness | expected: accepted | native: accepted | guest: exit code 0, 218 bytes of public values, no panic | cycles=3260186740 gas=4557022592 wall_s=37.7
TAMPER cases=29 passed=29 failed=0 guest_wall_s=666.0
## The clauses of the exit test, counted from the lines above
## The control against the record of milestone M3: the same program on the same request must execute the same cycles
IDENTICAL: the control executed the cycles and reported the prover gas of the run of milestone M3 on the same request
## Figures derived from the lines above
wall time of this script: 757 s
M4 EXIT TEST PASSED
=== 15/15 M5 exit test, part A, real proofs with SP1's CPU prover and the bundle for the GPU machine (scripts/m5-exit-test.sh)
## Machine
## Tool versions
## Build: the native command; the verifier, which needs neither the SP1 SDK nor protoc nor the Succinct toolchain; the SP1 side with the prover, which compiles the guest; the trivial guest of milestone M0, a second program
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
IDENTICAL: the guest program is the one of the record of milestone M3 (research/runs/M3-exit-test.md)
IDENTICAL: the verifying key of this guest is the one the verifier has
## Tests that need no proof: the verifier on files that are no proofs and on forged ones, the comparison of claims, the reader of requests
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.42s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.24s
test result: ok. 0 passed; 0 failed; 10 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
## Tests that need no proof: the command prove with SP1's mock prover (a mock proof is no proof), what it refuses to prove; the program file of the verifier is what this build gives
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.83s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.40s
## Tests of the scripts for the GPU machine and of model/m5_proof.py, on made-up input
Ran 28 tests in 41.178s
OK
Ran 21 tests in 0.309s
OK
## Which synthetic model: the same request, 4 prompt tokens of sequence s0 and the greedy reply of 5, on each of the three, run in SP1's executor
## The real proof: the checked guest on synth-c, compressed, with SP1's CPU prover
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
check: the public values are the claim and the digest of the native logits
## It is accepted by the verifier, which has no weights, no hints and no prover
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 126 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 94 bytes, followed by a digest of 32 bytes
## The proofs that must be refused: a core proof of the same run; a run that stopped (one hinted value changed; exit code 1); another program (the trivial guest of milestone M0); SP1's mock
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
## The verifier on changed claims, changed public values, changed and truncated proofs, a proof of another program, a run that did not end with exit code 0, a proof of another kind, and a mock
CASE 1 pass: accepted, exit code 0
CASE 2 pass: refused for the expected reason, exit code 1
CASE 3 pass: refused for the expected reason, exit code 1
CASE 4 pass: refused for the expected reason, exit code 1
CASE 5 pass: refused for the expected reason, exit code 1
CASE 6 pass: refused for the expected reason, exit code 1
CASE 7 pass: refused for the expected reason, exit code 1
CASE 8 pass: refused for the expected reason, exit code 1
CASE 9 pass: refused for the expected reason, exit code 1
CASE 10 pass: refused for the expected reason, exit code 1
CASE 11 pass: refused for the expected reason, exit code 1
CASE 12 pass: refused for the expected reason, exit code 1
CASE 13 pass: refused for the expected reason, exit code 1
CASE 14 pass: refused for the expected reason, exit code 1
CASE 15 pass: refused for the expected reason, exit code 1
VERIFIER cases=15 faults=0
## The same proofs as tests, with sweeps: every byte of the public values, a seeded sample of places of the proof, every field of the statement inside the proof
REFUSALS truncated or extended proof tried=27 refused=27
REFUSALS changed public values tried=129 refused=129
REFUSALS changed claims tried=16 refused=16
REFUSALS changed statement tried=187 reasons={"exit-code": 1, "file": 8, "program": 8, "proof": 138, "public-values": 32} (file: the places of the digest itself, where nothing changed)
REFUSALS another encoding tried=100 refused=100 of which 39 read as the same proof, reasons={"file": 39, "proof": 61}
REFUSALS changed proof: one bit tried=440 refused=440 seed=20261122 reasons={"file": 17, "proof": 391, "public-values": 26, "version": 6}
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.16s
## The scripts for the GPU machine: the bundle, made from HEAD
## The bundle unpacked as on the GPU machine: the checksums, the repository without .git, and a build of crates/sp1 with the cuda feature from the guest file of the bundle, without a build of the guest (SP1_SKIP_PROGRAM_BUILD). On this machine the CUDA prover compiles and cannot run: SP1's launcher of the GPU server exists for x86-64 only
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
IDENTICAL: the program of the build from the bundle is the recorded one
## The decisions of scripts/m5-gpu-setup.sh on made-up nvidia-smi output (tests/m5/test_scripts.py has more such cases)
## A whole run of scripts/m5-gpu-run.sh on this machine: the smallest proof only, with the CPU prover and a stand-in for nvidia-smi (its figures of a GPU are made up: 1234 MiB, 56 %)
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
check: the public values are the claim and the digest of the native logits
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 126 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 94 bytes, followed by a digest of 32 bytes
GPU RUN DONE: 1 proof(s) made and verified, 51 s
## Figures derived from the lines above
## On disk, as du prints it (powers of 1024)
wall time of this script: 374 s
M5 EXIT TEST, PART A, PASSED
wall time of this script: 1838 s
ALL TESTS PASSED
     1838.18 real      5368.55 user       495.04 sys
         10730455040  maximum resident set size
             3768656  peak memory footprint
$ git status --short | wc -l
       0
```

### 9. Not done, and limits

- **One proof of the full request, made once.** How its time or memory varies from run to run was not
  measured. The small synthetic proof was made three times on such machines, with 3.214 s, 6.171 s and
  2.792 s of proving (measured; the first two in `research/runs/M5-exit-test.md`, sections B2 and B9). That
  the full request took 0.882 to 0.905 times the projections from the two short proofs (section 7) rests on
  one run of each request; how much of it is the request and how much the run is not known.
- **The time to serve GPT-2 124M was not measured**, on this card or on any other, and the machine was given
  back. So the cost-versus-serving multiple of the yardstick is not known for this model, and no document
  states one; the multiples of `docs/01-baseline.md` and `docs/02-designs.md` stay those of Llama 3.1 8B.
- **What limited the rate was not measured.** The GPU was at 0 % in 317 of the 1241 samples and at 45.4 % on
  average (section 7). The limits of the container were not recorded for this run.
- The memory of the processes that SP1's GPU server starts, the use of `/dev/shm`, the peak of GPU memory
  between two samples and the peak of the whole machine are not known.
- The time of the stages inside proving (execution, core proof, recursion) was not separated.
- One model of card, one driver, one build of SP1. Another card, another driver and SP1's `--log` were not
  tried. The guest file was not built on the GPU machine: it came with the bundle; the verifying key computed
  there is the recorded one.
- The sweeps of part A of M5 (changed places of a proof, encodings) were not made on this proof. No wrong but
  accepted proof was looked for. The verifier was not read by a second person, and it rests on SP1's.
- What the rental cost is not recorded here. The time this milestone took was not measured.
