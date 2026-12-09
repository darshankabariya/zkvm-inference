# Could the inference-proofs benchmark run build B? A reading

Read on 9 Dec 2026. Nothing was built or run for this note, and no one was contacted. It reads three things:

- the benchmark's runner and its adapter of this repository's first design, at the benchmark's commit `bf33f043`
  (4 Dec 2026);
- the benchmark's records of its three sessions of 4 Dec 2026;
- build B's prover and records in this repository at `e64df93` (9 Dec 2026).

**Short answer: the machine is not what stops it; the adapter is.**

- **The machine.** On the hosted H200 where the benchmark proved the first design on 4 Dec, nothing read here would
  stop build B. Its peak memory, card memory, CPUs and disk are within what those sessions' machines recorded.
- **`/dev/shm`.** The blocker of the rehearsal of 2 Dec does not arise in hosted mode, whose `/dev/shm` the sessions
  recorded above 2 TB. In the runner's Docker mode it would likely stop build B's SP1 step as it would the first
  design's.
- **`/tmp`.** The second blocker, a `/tmp` that cannot run programs, is met the way the current adapter meets it,
  with `TMPDIR` pointed at a folder under `/io`.
- **The adapter.** The adapter the benchmark has builds, commits, proves and verifies the first design. Build B
  needs a new one (section 4).
- **Before any of that:** build B's code at a public commit, its guest program recorded, and a verifier that needs
  no weights file and that compares the nine sizes as well as the claim. That is Part 4 of the work of 9 Dec and the
  review's finding F1 (`research/review-2026-12-09-verifier.md`).

Nothing here shows that build B would run under the benchmark's runner: it was not tried in either mode.

## 1. What was read

| Source | Where | What it gave |
|---|---|---|
| The benchmark's runner | `harness/src/iproofs/adapter.py` at `bf33f043` ([link](https://github.com/ai-verification-observatory/inference-proofs/blob/bf33f0435c5ca79c7b49a33fe9bd4ac9da02d041/harness/src/iproofs/adapter.py)); the file last changed at `7dca7c6b`, 30 Nov 2026 | Docker mode: the arguments of `docker create` (lines 271 to 335). Hosted mode: `HostedRunner` (lines 637 to 700) |
| The benchmark's hosted H200 profile | `rfcs/0006-reference-hardware-and-cost.md` at `bf33f043`, lines 52 to 62 and 170 | the minimum machine of `prover-h200-hosted` |
| The adapter of the first design | `systems/zkvm-inference/` at `bf33f043` (`system.yaml`, `Dockerfile`, `entrypoint`); the folder last changed at `a195524f`, 4 Dec 2026. It pins this repository at `b428baf` (`system.yaml`, lines 7 to 9), as the draft in the fork did (https://github.com/darshankabariya/inference-proofs/pull/1, `research/runs/adapter-rehearsal.md`) | how the first design is built, committed, proved and verified there |
| The benchmark's records of its three sessions of 4 Dec 2026 | `preview/zkvm-inference/slot-{1,2,3}/manifest.json` and `run.json` at `bf33f043`; SHA-256 below | the machines as the benchmark recorded them, and the first design's memory there |
| The rehearsal of 2 Dec 2026 | `research/runs/adapter-rehearsal.md`, "What the benchmark's runner would meet" | the two blockers |
| SP1 6.10.0 | `research/evidence/sp1-findings.md`, the notes of M5 (shared memory, the GPU server) and H18 (where the native executor is written) | what SP1 writes and runs, and where |
| Build B | `crates/tensor-host/src/card.rs`, `crates/tensor-host/src/model.rs`, `crates/tensor/model-prove/src/store.rs` and `witness.rs`, `scripts/m20-gpu.sh`; the records `M19-full.md`, `M21-card.md`, `M22-card.md`, `M27-h200.md` | where the prover writes, its memory, what it runs |

The six session files, with their SHA-256: `slot-1/manifest.json` `52cc4fac…4054`, `slot-2/manifest.json`
`10ccf3cc…f521`, `slot-3/manifest.json` `520b1349…007c`, `slot-1/run.json` `8bcd5c26…1a7d`, `slot-2/run.json`
`70224a87…84d5`, `slot-3/run.json` `22112f12…6b57`. Their figures are asserted here: the benchmark measured them,
and this repository has not reproduced them.

## 2. The two blockers of 2 Dec, for build B

The rehearsal ran the first design's adapter natively on a rented H200. It found two things that would stop
`prove` under the runner's Docker mode (`research/runs/adapter-rehearsal.md`).

| Blocker | What the rehearsal found | Hosted mode, as the sessions of 4 Dec ran | Build B |
|---|---|---|---|
| `/dev/shm` | SP1's executor used up to 3,504,620 KiB there while proving. The runner sets no size for it, so Docker's default applies: 65,536 KiB in a container started with the runner's flags (measured). `adapter.py` at `bf33f043` still passes no `--shm-size` (lines 271 to 335) | The sessions recorded 2,144,787,095,552, 2,144,787,111,936 and 3,117,615,976,448 bytes of `/dev/shm` (`manifest.json`, `machine.container.shm_bytes`; asserted) | Its SP1 step uses the same released GPU server. That server runs the guest natively in a child process and keeps the guest's memory and a ring of trace chunks in POSIX shared memory; SP1's own comment sizes the ring at "~5 × 256 MiB × 10/9 ≈ 1.43 GiB" from the executor's constants (`sp1-findings.md`, notes of M5). Whether a guest as small as build B's fills it was not read, and how much build B uses was not measured. Docker mode: likely the same blocker. Hosted mode: none seen |
| A `/tmp` that cannot run programs | Under the runner's flags, `/tmp` is mounted `noexec` (`--tmpfs /tmp:rw,size=1g,mode=1777`, `adapter.py` line 310; `/proc/mounts` in the rehearsal). SP1 writes its native executor, 3,021,552 bytes, into `std::env::temp_dir()` and runs it (`sp1-findings.md`, H18) | The adapter sets `TMPDIR=/io/work/tmp` for `prove` (`entrypoint`, lines 49 to 52 and 337). The first design was proved there on 4 Dec | The same SDK and server, so the same need (read; not observed for build B). A new adapter sets `TMPDIR` the same way for `card-sp1-prove`. Not established: whether anything else of SP1 or its server writes to `temp_dir()` (H18) |

## 3. Build B's prover: where it writes, its memory, what it runs

**The mapped store.** Build B has two ways to hold the witness.

- **On a card,** `tensor card-prove` holds it in memory. The witness is prepared with no folder
  (`prepare_with(…, None, …)`, `crates/tensor-host/src/card.rs` line 85), so no file is mapped. This is what every
  card run since M20 used.
- **On a CPU only,** `tensor model-prove … STORE` writes two files into the folder `STORE`: `cells-<pid>` and
  `outputs-<pid>` (`witness.rs` line 975). Each is created, set to its length, mapped shared and removed at once
  (`store.rs`, lines 146 to 156), so it takes disk space until the process ends without showing in the folder. For
  GPT-2 124M's full request they take 31.4 GB (derived; `research/runs/M19-full.md`, line 103). An adapter for the
  card has no use for this path.

**Peak memory.**

| Figure | Value | Grade, source |
|---|---|---|
| The tensor proof's process, M27 on an H200 | 39,668.8 MB (`getrusage`); 38,739,064 KiB (`/usr/bin/time`) | measured; `research/runs/M27-h200.md`, lines 285 and 288 |
| The same on the card | 33,417 MB of 150,121 MB (`card_peak_MB`, `card_memory_MB`) | measured; same line 285 |
| The highest process peak in the card records M20 to M27 | 41,206.5 MB, with the inputs laid out by the host (`lay=host`). On an H200, 41,142.8 MB at M21, before the inputs were laid out on the card | measured; `M22-card.md`, line 539 (an L40S); `M21-card.md`, line 260 |
| SP1's step: the client's process | 188,936 KiB | measured; `M27-h200.md`, line 299 |
| SP1's step: the GPU server's memory, on the host and on the card | not recorded | — |
| `R` of the weights file, once a model (`tensor model-root`, on the laptop) | 4,669.7 MB | measured; `M27-h200.md`, line 309 |
| CPUs | 15 threads on 15 of the machine's 16 CPUs, bound by `taskset` | measured; `M27-h200.md`, line 285; `scripts/m20-gpu.sh`, line 278 |

**What it executes, and from where.**

- **Its own binary:** `tensor`, built in `crates/tensor-host` with the features `card` and `cuda`. Its card code is
  built by NVIDIA's compiler for `CARD_ARCH`, `sm_90` on an H200 (`scripts/m20-gpu.sh`, lines 246 to 251).
- **SP1's GPU server:** from `$HOME/.sp1/bin/sp1-gpu-server`, the released binary. In the record's runs it was
  started by the script before a second try and otherwise by SP1's client, with its socket at
  `/tmp/sp1-cuda-0.sock` (`scripts/m20-gpu.sh`, lines 286 to 291). A socket needs no right to run programs.
- **SP1's native executor:** written into `temp_dir()` and run, as section 2 says. It is the only program found that
  is run from a temporary folder.
- **The guest program:** not built on the machine. Its file is placed where SP1's build reads it
  (`SP1_SKIP_PROGRAM_BUILD=true`).

**What it writes.** For M27 on the H200 (measured, `M27-h200.md`):

- the tensor proof, 6,295,904 bytes;
- the claim, 4,162 bytes;
- SP1's compressed proof, 1,276,835 bytes, with 4,266 bytes of public values.

**What it reads.**

- The integer weights file, 128,057,104 bytes. That is the `prover_keep_bytes` of the benchmark's sessions too.
- A request file in the format that `intgpt2 make-request` writes (`tests/requests/gpt2-512x512.txt`). That is the
  format the first design's adapter already makes.

## 4. Against the benchmark's machine, and what a new adapter would change

**The machine.** Build B's needs from its records, beside the profile's minimum (RFC-0006 at `bf33f043`, lines 52
to 62) and the sessions' machines (`manifest.json`, asserted):

| | Build B's records | The profile's minimum | The three sessions of 4 Dec |
|---|---|---|---|
| Card | 33,417 MB at its peak | an H200 SXM, 140,000 MiB | an H200, 143,771 MiB |
| CPUs | 15 | 15 on the card's NUMA node, 23 in all | 15 bound by `taskset` (48 to 62, 0 to 14, 56 to 70); quotas of 23, 23 and 26 |
| Host memory | 39,668.8 MB at its peak (M27); 41,206.5 MB the highest since M20 | 200 GiB | cgroup limits of 256,000,000,000, 256,000,000,000 and 360,000,000,000 bytes |
| `/dev/shm` | not measured | not in the profile | over 2 TB (section 2) |
| Disk | the files of section 3 | 500 GiB free | 29,876,782,440,448, 29,008,060,317,696 and 10,987,035,889,664 bytes free at the start |

The first design's own `prove` on those machines peaked at 28,112,261,120, 27,977,043,968 and 26,283,491,328 bytes
of host memory, and 28,233.875, 28,229.875 and 28,205.875 MiB on the card (`run.json`,
`prove_host_memory_peak_anon` and `prove_gpu_memory_peak`; asserted). That is the same SP1 server proving another
guest; it says nothing of build B's SP1 step.

**The adapter.** What the benchmark's adapter does now for the first design (`systems/zkvm-inference/` at
`bf33f043`), and what build B would need instead:

| Step | The adapter at `bf33f043` | For build B |
|---|---|---|
| Source | this repository at `b428baf` (`system.yaml`, lines 7 to 9), which has no part of build B | a public commit with build B, its guest program recorded in `programs/` with a `program.txt` (Part 4), and the guest's sizes question settled (F1) |
| Image | a CUDA image for building; Rust 1.99.0, protoc 29.4 and SP1's GPU server 6.10.0, each held to its SHA-256 (`Dockerfile`, lines 13 and 27 to 29); built by the benchmark's images workflow (`system.yaml`, line 10) | the same base and tools: M27's builds used Rust 1.99.0 (`M27-h200.md`, line 201) |
| Fetch, then an offline build | the crates of the top-level workspace, `crates/sp1`, `crates/verifier`, the two guests and SP1's executor runner (`Dockerfile`, lines 46 to 61) | also the crates of `crates/tensor-host` with `card` and `cuda`, and of the whole request's guest, `crates/tensor-model-guest`, over whose manifest SP1's build runs `cargo metadata` (the same reason as in the Dockerfile's comment) |
| Build | `scripts/place-programs.sh`, then `intgpt2-host`, `crates/sp1` with `cuda` and `crates/verifier` (`Dockerfile`, lines 66 to 70) | `place-programs.sh` extended to the third program; `crates/tensor-host` with `card,cuda` and `CARD_ARCH=sm_90`; a verifier crate of build B. Since M26 build B's records come from a build for the machine's own CPU (`-C target-cpu=native`, `M27-h200.md`, line 202). The image is built on the workflow's machine, not the H200, so the image needs a build for a stated CPU level, whose times were not measured |
| `commit` | `intgpt2 commit`: SHA-256 of the integer weights file (`entrypoint`, lines 191 to 196) | `tensor model-root`: `R`, the commitment the claim of build B holds (`SPEC-0001`, section 10), with the SHA-256 beside it. How the benchmark's records take a commitment of another kind was not read |
| `prove` | `intgpt2 make-request` for each request, then for each one `intgpt2 witness` and `intgpt2-sp1 prove --prover cuda` with `TMPDIR` under `/io/work` and three settings of SP1's workers (`entrypoint`, lines 274 to 343, 58 and 59) | the same request files; then for each request `tensor card-prove … 28` (a piece of 2^28, as M27) and `tensor card-sp1-prove … cuda`, with the same `TMPDIR`. M27 set none of the three worker settings: a new adapter uses the records' settings or records its own |
| What is released | one proof file per request | SP1's compressed proof, 1,276,835 bytes in M27, and the claim; the tensor proof, 6,295,904 bytes, if a reader is to check it natively. The runner's limits on a proof's parts were not read against these files |
| `verify` | `intgpt2-verify` on a request file from the harness's record, with no card, no weights and `--memory 32g` (`adapter.py`, lines 211 and 321) | `tensor card-sp1-verify` takes the weights file and sets SP1's key up from the program (`card.rs`, lines 215 to 248), so it does not fit. It needs a verifier built for the recorded program's key, with no weights file, that compares the public values with the claim, then `C`, then GPT-2 124M's nine sizes: Part 4's verifier, after F1 |
| `perturb` | one entry of the safetensors file changed, and the commitment of the result made again (`entrypoint`, line 476) | the same change, with `R` of the result made again by `tensor model-root` |
| `score` | `intgpt2 greedy` (`entrypoint`, line 530) | unchanged: build B proves the same integer model under the same semantics, `intgpt2-v1`, so the replies, and the fidelity check's result (`research/runs/fidelity-gate.md`), do not change |

## 5. Not known

- Whether build B runs under the benchmark's runner at all, in either mode: not tried.
- Build B's use of `/dev/shm`, and the memory of SP1's GPU server on the host and on the card during build B's SP1
  step: not measured.
- The time of a build B binary built for a CPU level that the image can carry: not measured. No time is given in
  this note.
- What else of SP1 or its server writes to `temp_dir()` (H18).
- The benchmark's rules for a commitment that is not a file's SHA-256, and its limits on a proof's parts, for build
  B's files: not read.

No security claim is made here. A proof that the benchmark's verifier accepts would mean what `VERIFIED` means in
this repository and nothing more.
