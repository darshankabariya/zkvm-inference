# The benchmark adapter on one rented H200: record

Date: run on 2 Dec 2026 (UTC) on a rented GPU machine with one NVIDIA H200, recorded here on 3 Dec 2026. **Result:
the full request of GPT-2 124M, 512 + 512 tokens, went through the adapter for the inference-proofs benchmark from
start to end: proved in 2,680.421 s with the prover bound to 15 CPUs, verified on a CPU in 0.217 s (measured, one
run).** This is a rehearsal for item 6 of `plan/ROADMAP.md`, "A benchmark adapter"; it is not its exit test, which
asks for a session of the benchmark itself, run through the benchmark's public inclusion issue.

## What ran

- **The adapter:** a draft in a fork of the benchmark's repository, not proposed there:
  https://github.com/darshankabariya/inference-proofs/pull/1, at its commit `25f6e5a7`. It pins this repository at
  `b428baf966918c88d967ab99ba1d1b359343deef`, the merge of pull request #38, which tracks the two guest programs.
- **What was done on the machine:** the steps of the adapter's Dockerfile, run natively rather than as an image
  build: the downloads, each held to its SHA-256; `scripts/place-programs.sh`; the builds of `intgpt2-host`,
  `crates/sp1` with the feature `cuda`, and `crates/verifier`. Then the adapter's `entrypoint` with the
  benchmark's subcommands, in this order: `setup`, `commit`, `prove` (one request, batch 1), `verify` and
  `perturb`.
- **The request:** the first of the benchmark's 15 prompts for its GPT-2 rung (512 tokens, beacon round
  33867489), with a reply of 512 tokens.
- **The CPUs:** `prove` ran under `taskset -c 0-14`, 15 CPUs, as the benchmark's hosted jobs bind a prover
  (`docs/runbooks/hf-jobs.md`, line 19, at `dae2811`). `verify` ran with `CUDA_VISIBLE_DEVICES` empty, so with no
  GPU, and was not bound to CPUs (hosted jobs give it 8).
- **The machine:** one NVIDIA H200 (143,771 MiB), driver 595.91.07, the driver's CUDA 13.2; an Intel Xeon
  Platinum 8468, of which the container saw 192 CPUs; the image `nvidia/cuda:12.9.1-devel-ubuntu24.04`.

## Steps

The seconds are the wall time of each call of `entrypoint`, taken by the script around it; the phases of `prove`
are the adapter's own (its `out.json`). All measured, one run.

| Step | Seconds | Result |
|---|---|---|
| setup | 20.534 | the integer weights file written from the downloaded model |
| commit | 0.669 | commitment `9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a`, the one of `research/runs/M1-exit-test.md` and `INTEGRATION.md` |
| prove | 2,680.421 | one proof; no warnings |
| weights | 0.605 | phase of `prove` |
| generation | 18.942 | phase of `prove` |
| witness | 7.436 | phase of `prove` |
| proving | 2,653.367 | phase of `prove`: `intgpt2-sp1 prove --prover cuda` |
| verify | 0.217 | `accept`, `VERIFIED` |
| perturb | 48.412 | the commitments of W and W' as on the development laptop (below) |

- **The proof:** 1,276,763 bytes, SHA-256 `6530cde5116ab9039e5af49638652191221cd2db7cf567827d3c6b402bfde59f`. Like
  every proof, it is not tracked.
- **The reply:** the same 512 tokens as the adapter's run of the same prompt on the development laptop, an Apple
  M4 Pro, on 1 Dec 2026, at every position (that run is not recorded in this repository).
- **The verifier read no weights:** in a trace of its `open` calls, nothing under the folder of the model.
- **`perturb`:** one F32 weight of `h.0.attn.c_attn.weight`, element (765, 0), moved by 1,722 steps toward zero,
  so that its int8 code went from -36 to -35; the commitments of W and W' are `9143b1e2...500a` and
  `fb03510c46b2ca83929467ac685136f27dbcac0a7c261aaa16d560a4bbf46841`, the laptop's.
- **The build:** 143 s for the three builds on that machine, from the log's marks. `git archive` of the pinned
  commit gave the digest of the adapter's lock file with that image's git 2.43.0. The program that `intgpt2-sp1
  program` reports is the one of `crates/verifier/program.txt`.

## What the benchmark's runner would meet

The benchmark runs an adapter in a container with no network, a read-only root and a `/tmp` of 1 GB (its
`harness/src/iproofs/adapter.py`, L235-L257, read at commit `dae2811`). Two things seen in this run would stop
`prove` there as it stands:

- **`/dev/shm`:** SP1's executor used up to 3,504,620 KiB there (3.34 GiB) while proving, sampled every 15 s. The
  runner sets no size for it, so Docker's default of 64 MB would apply (`df` in a container started with the
  runner's flags: 65,536 KiB).
- **A `/tmp` that cannot run programs:** with the runner's flags, `/tmp` is mounted `rw,nosuid,nodev,noexec`
  (read from `/proc/mounts` in such a container), and a program copied there does not start ("Permission
  denied"). SP1 6.10.0 writes its native executor (3,021,552 bytes here) into `std::env::temp_dir()` and runs it
  (`sp1-core-executor-runner` 6.10.0, `src/lib.rs`, lines 63 to 108). `temp_dir()` follows `TMPDIR`, so an adapter
  can point it at a folder that may run programs; not done or tested yet.

Also seen: no network connection of the prover's processes to another machine, in 179 samples 15 s apart (`ss`;
a short connection between two samples would not show). Nothing else over 1 MB was written outside the adapter's
`/io` while proving.

## What this is not

- **Not the benchmark.** The steps ran natively, not in the adapter's image, and not through the benchmark's
  harness, its container or its prompts session.
- **One run.** How the time varies from run to run on this machine is not known.
- **Not set beside the L40S times** of milestones M9 and M12: no control ran on this machine, and machines differ
  (`research/runs/M12-full-requests.md`).
- **No memory figure:** in the container, `free` gives the host's memory, not the run's.

## GPU-hours

Every start of a rented machine for item 6, with the GPU-hours billed for it (measured, the rental's own record).
The total and its share of the item's cap are derived by `python3 -I model/adapter_rehearsal.py`.

| Start | Date (UTC) | GPU-hours | What happened |
|---|---|---|---|
| 1 | 30 Nov 2026 | 0.461 | no SSH connection reached the machine; nothing ran |
| 2 | 30 Nov 2026 | 0.041 | the machine refused the SSH key; nothing ran |
| 3 | 2 Dec 2026 | 0.050 | the same refusal; its log: "bad ownership or modes for file /root/.ssh/authorized_keys" |
| 4 | 2 Dec 2026 | 1.051 | this record, with a start-up script that keeps that file the owner's and private |

```
$ python3 -I model/adapter_rehearsal.py
The benchmark adapter on one rented H200, 2 Dec 2026 (research/runs/adapter-rehearsal.md)
  prove    2,680.421 s = 0.745 GPU-hours of the one GPU (seconds measured; hours derived)
  proving  2,653.367 s = 0.737 GPU-hours of the one GPU (seconds measured; hours derived)

GPU-hours billed for each start of a rented machine for item 6 (measured):
  start 1, 30 Nov 2026: 0.461
  start 2, 30 Nov 2026: 0.041
  start 3, 2 Dec 2026: 0.050
  start 4, 2 Dec 2026: 1.051
  in all: 1.603 GPU-hours, 40 % of the item's cap of 4 (derived)
```

## Sources

- The benchmark's repository, read at commit `dae2811`: `harness/src/iproofs/adapter.py` (the runner's flags) and
  RFC-0005 (the adapter contract).
- SP1 6.10.0: `sp1-core-executor-runner`, `src/lib.rs`, as published on crates.io.
- The adapter: https://github.com/darshankabariya/inference-proofs/pull/1, commit `25f6e5a7`.
