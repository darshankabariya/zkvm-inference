# 06. Sources

Every source used, with the commit or date read. All were read on 20 Nov 2026 unless stated. Longer quotes
and file-and-line references are in `research/evidence/`. Figures measured in this repository are in
`research/runs/`.

## Benchmark and model

- inference-proofs benchmark: https://inferenceproofs.ai/checks and https://inferenceproofs.ai (release v1.0,
  runs to 2026-11-16; site content under CC BY 4.0). Yardstick definition; serving rate 11,876 tokens/s per
  H200 for Llama 3.1 8B; the two listed systems' multiples (62,160 and 1,317).
- Llama 3.1 8B shape: https://huggingface.co/unsloth/Meta-Llama-3.1-8B-Instruct/blob/a2856192dd7c25b842431f39c179a6c2c2f627d1/config.json
  (a public mirror of the model's config; 8,030,261,248 parameters).
- GPT-2 124M shape: 12 layers, width 768, MLP 3072, 12 heads, vocabulary 50,257 (the standard published
  configuration; confirmed on 21 Nov 2026 from the `config.json` listed under "Milestone M1" below).
  Licence: "Modified MIT License",
  https://github.com/openai/gpt-2/blob/9b63575ef42771a015060c964af2c3da4cf7c8ab/LICENSE
  (read 21 Nov 2026; that commit was the head of the repository then and on 22 Nov 2026, when the file
  was fetched again); it asks that content created with GPT-2 be labelled as such.

## Design documents quoted

- stele at `df602ca` (20 Nov 2026): https://github.com/AbdelStark/stele/blob/df602ca36828f4290145289ed3f2a6c9d36cc1d1/docs/rfcs/RFC-0001-first-principles-and-architecture.md
  (decision D1 and section 1), `docs/cost-model.md` (N_act = 90,112 per token and layer).
- tessera at `0f93332` (18 Nov 2026): https://github.com/AbdelStark/tessera/blob/0f93332a3a72ebb0c076de2d2896147008429275/docs/perf/v0.1/decision.md
  (unit costs measured on one H100: 134.7 ps per committed element, 297.0 ps per lookup, 84.6 ps per
  tree-level element).

## SP1

- https://github.com/succinctlabs/sp1/blob/0cd151a8d7beaaad4ad245c8f37515d6b4f72597/crates/core/executor/src/artifacts/rv64im_costs.json ,
  `rv64im_complexity.json`, `crates/core/executor/src/vm/gas.rs` lines 95 to 98,
  `crates/core/executor/src/report.rs` line 17, `crates/core/executor/src/opts.rs` lines 9 to 16,
  `crates/primitives/src/fri_params.rs`.
- https://github.com/succinctlabs/sp1/pull/2871 (merged 16 Jul 2026): 525M cycles in 77.99 s on one RTX 4090.
- https://docs.succinct.xyz/docs/provers/setup/faq and https://docs.succinct.xyz/docs/sp1/prover-network/faq
  (undated pages).
- https://blog.succinct.xyz/introducing-flock/ (25 Jun 2026): the "ten thousand to a million times" sentence.

Read on 21 Nov 2026 for milestone M0 (file-and-line references in `research/evidence/sp1-findings.md`,
section H):

- SP1 release `v6.10.0`, https://github.com/succinctlabs/sp1/tree/d83ed91f96701209613720708f36ffce0e98ed33 :
  `LICENSE-MIT`, `LICENSE-APACHE`, `Cargo.toml`, the manifests under `sp1-gpu/crates/` and `crates/cuda/`,
  `crates/cuda/src/server.rs`, `sp1-gpu/README.md`, `.github/workflows/release.yml`, `sp1up/install`,
  `sp1up/sp1up`, `crates/cli/src/commands/install_toolchain.rs`, `crates/core/executor/src/vm/gas.rs`,
  `report.rs`, `opts.rs`, `build.rs`, `crates/core/machine/src/utils/prove.rs`,
  `crates/core/machine/src/memory/global.rs`,
  `crates/prover/src/worker/controller/global.rs`, `crates/prover/src/worker/prover/execute.rs`,
  `crates/zkvm/lib/src/io.rs`, `crates/zkvm/entrypoint/src/lib.rs`, `crates/sdk/src/prover/execute.rs`,
  and the two cost tables `rv64im_costs.json` and `rv64im_complexity.json`.
- The release asset `sp1_gpu_server_v6.10.0_x86_64.tar.gz` from
  https://github.com/succinctlabs/sp1/releases/tag/v6.10.0 (contents listed, not run).
- SP1 documentation, https://docs.succinct.xyz/docs/sp1/ (undated pages): `getting-started/install`,
  `getting-started/quickstart`, `getting-started/hardware-requirements`, `writing-programs/setup`,
  `writing-programs/compiling`, `generating-proofs/basics`, `generating-proofs/advanced`,
  `generating-proofs/hardware-acceleration`, `optimizing-programs/basics`,
  `optimizing-programs/cycle-tracking`, `optimizing-programs/precompiles`, `optimizing-programs/prover-gas`.
- https://docs.succinct.xyz/legal/disclaimer (undated page).
- NVIDIA's licences for what the GPU prover needs on its host: https://docs.nvidia.com/cuda/eula/index.html
  (text dated 26 Jan 2026) and https://www.nvidia.com/en-us/drivers/nvidia-license/ (text marked
  "v. February 25, 2025"; its section 2.8 limits GeForce drivers to owned hardware outside data centres).
- The canonical Apache-2.0 text, https://www.apache.org/licenses/LICENSE-2.0.txt , for comparison.
- The patched `sha2` crate, tag `patch-sha2-0.10.9-sp1-6.10.0` of
  https://github.com/sp1-patches/RustCrypto-hashes (a build dependency of every guest program; fetched
  by Cargo, not copied here).
- Protocol Buffers compiler 29.4, https://github.com/protocolbuffers/protobuf/releases/tag/v29.4 (a build
  tool; downloaded by `scripts/install-protoc.sh`, not tracked).

Measured here on 21 Nov 2026, in SP1's local executor: `research/runs/M0-exit-test.md`.

## Milestone M1: the integer GPT-2

Read or downloaded on 21 Nov 2026. What was read of each paper is stated in
`research/evidence/integer-schemes.md`; none was read in full.

- GPT-2 124M weights, configuration and tokenizer files: https://huggingface.co/openai-community/gpt2 at
  revision `607a30d783dfa663caf39e06633721c8d4cfcd7e` (`model.safetensors`, `config.json`,
  `tokenizer.json`, `tokenizer_config.json`, `vocab.json`, `merges.txt`). Sizes and SHA-256 values are in
  `scripts/m1-setup.sh`. Downloaded into the ignored `attachments/raw/gpt2/`; not tracked. The model card
  at that revision declares `license: mit`.
- GPT-2's licence text: https://github.com/openai/gpt-2/blob/9b63575ef42771a015060c964af2c3da4cf7c8ab/LICENSE
  ("Modified MIT License", "Software Copyright (c) 2019 OpenAI"). It requires that "The above copyright
  notice and this permission notice shall be included in all copies or substantial portions of the
  Software", and says they "need not be included with content created by the Software".
- Jacob et al., "Quantization and Training of Neural Networks for Efficient Integer-Arithmetic-Only
  Inference", https://arxiv.org/abs/1712.05877 (15 Dec 2017): abstract page.
- Kim et al., "I-BERT: Integer-only BERT Quantization", https://arxiv.org/abs/2101.01321 (v3, 8 Jun 2021):
  abstract page, and the text through https://ar5iv.labs.arxiv.org/html/2101.01321 for sections 3.6 and
  C.2.
- Lin et al., "FQ-ViT: Post-Training Quantization for Fully Quantized Vision Transformer",
  https://arxiv.org/abs/2111.13824 (v4, 17 Feb 2023): abstract page.
- Hu et al., "I-LLM: Efficient Integer-Only Inference for Fully-Quantized Low-Bit Large Language Models",
  https://arxiv.org/abs/2405.17849 (v2, 5 Jun 2024): abstract page and https://arxiv.org/html/2405.17849v2 .
- Sun et al., "zkLLM: Zero Knowledge Proofs for Large Language Models", https://arxiv.org/abs/2404.16109
  (24 Apr 2024): abstract page.
- Qu et al., "zkGPT: An Efficient Non-interactive Zero-knowledge Proof Framework for LLM Inference",
  https://eprint.iacr.org/2025/1184 (received 24 Jun 2025): the ePrint page.
- inference-proofs benchmark, https://inferenceproofs.ai/checks : the definition of its fidelity figure.
- SP1 release `v6.10.0` at `d83ed91`, `crates/build/src/command/local.rs` and `utils.rs`, and
  `crates/build/src/lib.rs`: how SP1 builds a guest program (toolchain, target, compiler flags), for the
  check that `crates/model` compiles for the guest target.
- Python packages, from PyPI through `uv`, versions in `convert/uv.lock`: NumPy, PyTorch, transformers,
  safetensors, tokenizers. Rust crate `sha2` 0.10.9, in `Cargo.lock`.

## Milestone M2: the plain guest

Read on 22 Nov 2026. File-and-line references are in `research/evidence/sp1-findings.md`, section H8.

- SP1 release `v6.10.0` at `d83ed91`, https://github.com/succinctlabs/sp1 : the cycle tracker
  (`crates/core/executor/src/minimal/write.rs`, `crates/core/executor/src/minimal/arch/portable/mod.rs`,
  `crates/prover/src/worker/prover/execute.rs`, the feature `profiling` in `crates/sdk/Cargo.toml`); the
  guest's output and input calls (`crates/zkvm/lib/src/io.rs`, `crates/zkvm/entrypoint/src/lib.rs`); the
  guest's allocator and memory layout (`crates/zkvm/entrypoint/src/allocators/`,
  `crates/zkvm/entrypoint/build.rs`); the execution report (`crates/core/executor/src/report.rs`,
  `crates/core/executor/src/vm/gas.rs`); the options of the executor
  (`crates/core/executor/src/opts.rs`); `BuildArgs` of `sp1-build` (`crates/build/src/lib.rs`); and the
  row `LoadWord` of the cost table (`crates/core/executor/src/artifacts/rv64im_costs.json` and
  `rv64im_complexity.json`).
- SP1's documentation page on cycle tracking,
  https://docs.succinct.xyz/docs/sp1/optimizing-programs/cycle-tracking (fetched 21 Nov 2026; the page
  carries no date).
- Rust crates, from crates.io through Cargo: `sp1-zkvm` 6.10.0 in the guest, `sp1-sdk` and `sp1-build`
  6.10.0 and `tokio` on the host side; versions of everything they pull in are in `crates/guest/Cargo.lock`
  and `crates/sp1/Cargo.lock`. The guest's `sha2` is the patched crate listed under SP1 above, at the same
  tag.

Measured here on 22 Nov 2026, in SP1's local executor: `research/runs/M2-exit-test.md`.

## Milestone M3: the checked guest

Read on 22 Nov 2026. File-and-line references are in `research/evidence/sp1-findings.md`, sections H9
and H10.

- SP1 release `v6.10.0` at `d83ed91`, https://github.com/succinctlabs/sp1 : where an input buffer lands
  in the guest's memory and the limits of the input (`crates/zkvm/lib/src/io.rs`,
  `crates/zkvm/lib/src/lib.rs`, `crates/zkvm/entrypoint/src/lib.rs`, `crates/zkvm/entrypoint/build.rs`);
  how a buffer is handed to the executor (`crates/core/machine/src/io.rs`); the memory limit of the
  portable executor (`crates/core/executor/src/minimal/arch/portable/cow.rs`,
  `crates/core/executor/src/opts.rs`). For the correction of the milestone: when an instruction costs a
  row of the table `StateBump` (`crates/core/executor/src/vm.rs`,
  `crates/core/executor/src/instruction.rs`, `crates/core/executor/src/vm/gas.rs`, and the row in
  `crates/core/executor/src/artifacts/rv64im_costs.json` and `rv64im_complexity.json`); what the
  executor takes from a guest's ELF file (`crates/core/executor/src/disassembler/elf.rs`); and how
  `sp1-build` passes compiler flags and where it starts the guest's build (`crates/build/src/lib.rs`,
  `crates/build/src/command/utils.rs`, `crates/build/src/command/local.rs`).

Measured here on 22 Nov 2026, in SP1's local executor: `research/runs/M3-exit-test.md`.

## Milestone M4: the tamper tests

Read on 22 Nov 2026. File-and-line references are in `research/evidence/sp1-findings.md`, section H11.

- SP1 release `v6.10.0` at `d83ed91`, https://github.com/succinctlabs/sp1 : how a panic of the guest
  ends (`crates/zkvm/entrypoint/src/syscalls/sys.rs`, `crates/zkvm/entrypoint/src/syscalls/halt.rs`);
  how the executor takes the exit code and what the guest writes to its standard error and to its
  public values (`crates/core/executor/src/minimal/ecall.rs`,
  `crates/core/executor/src/minimal/write.rs`); how the host asks for the guest's standard error
  (`crates/sdk/src/prover/execute.rs`, and SP1's test of it in `crates/sdk/src/lib.rs`); where the
  exit code enters the report and why it does not without gas estimation
  (`crates/core/executor/src/estimating.rs`, `crates/core/executor/src/vm/gas.rs`,
  `crates/core/executor/src/report.rs`, `crates/prover/src/worker/prover/execute.rs`); the exit code
  for a prover's bad input and the comment on what should use it (`crates/zkvm/lib/src/lib.rs`,
  `crates/zkvm/lib/src/io.rs`); and which exit codes the verifiers accept
  (`crates/core/executor/src/context.rs`, `crates/sdk/src/prover.rs`,
  `crates/verifier/src/compressed/internal.rs`). One comment is quoted, with its file and lines.

Measured here on 22 Nov 2026, in SP1's local executor: `research/runs/M4-exit-test.md`.

## Milestone M5, part A: the first proofs, the verifier, the card and the terms

Read on 22 Nov 2026. File-and-line references, quotes and what was not read are in
`research/evidence/sp1-findings.md`, sections H12 and H13.

- SP1 release `v6.10.0` at `d83ed91`, https://github.com/succinctlabs/sp1 : the clients and their proofs
  (`crates/sdk/src/client.rs`, `crates/sdk/src/prover.rs`, `crates/sdk/src/proof.rs`,
  `crates/sdk/src/mock/mod.rs`, `crates/sdk/src/cpu/`, `crates/sdk/src/cuda/`); the verifier of compressed
  proofs (`crates/verifier/src/`); what a compressed proof states
  (`crates/recursion/executor/src/public_values.rs`); the hash of a verifying key
  (`crates/hypercube/src/verifier/hashable_key.rs`); the options of the local prover
  (`crates/prover/src/worker/config.rs`, `builder.rs`, `crates/core/executor/src/opts.rs`); the launcher
  and client of the GPU server (`crates/cuda/src/server.rs`, `client.rs`), the server
  (`sp1-gpu/crates/server/src/`) and how it sizes itself
  (`sp1-gpu/crates/prover_components/src/builder.rs`); the native executor's shared memory
  (`crates/core/runner/src/native.rs`, `crates/core/jit/src/shm.rs`); building without the guest
  (`crates/build/src/build.rs`); the release workflow (`.github/workflows/release.yml`).
- The released archive of SP1's GPU server of release 6.10.0, listed and read with `llvm-objdump` and
  `strings`, not run on this laptop (run on the rented GPU machine at part B).
- `p3-koala-bear` 0.4.3-succinct, from crates.io, `src/koala_bear.rs`: how a field element is read.
- NVIDIA: the table of compute capabilities, https://developer.nvidia.com/cuda/gpus ; the L40S product
  page, https://www.nvidia.com/en-us/data-center/l40s/ ; the driver licence, "v. February 25, 2025",
  https://www.nvidia.com/en-us/drivers/nvidia-license/ ; the CUDA toolkit release notes,
  https://docs.nvidia.com/cuda/cuda-toolkit-release-notes/index.html . All fetched 22 Nov 2026; the pages
  carry no date unless one is given.
- Docker's documentation on the default size of `/dev/shm`, https://docs.docker.com/engine/containers/run/ ,
  and Ubuntu's package list on the glibc of 22.04, https://packages.ubuntu.com/jammy/libc6 ; both looked up
  22 Nov 2026.
- The terms of use of the rental provider, read on 22 Nov 2026. Not tracked, and the provider is not named
  (section H13; `../plan/DECISIONS.md`, D-014).
- For the GPU machine, checked by SHA-256 and not run on this laptop: `rustup-init` 1.29.0
  (https://static.rust-lang.org/rustup/archive/1.29.0/) and NVIDIA's package `nvidia-cuda-runtime-cu12`
  12.8.90 (https://pypi.org/project/nvidia-cuda-runtime-cu12/12.8.90/).
- Rust crates, from crates.io through Cargo: `sp1-verifier`, `sp1-hypercube`, `sp1-primitives`,
  `sp1-recursion-executor` and `slop-algebra` 6.10.0, `bincode` 1.3.3 and `serde`; versions of everything
  they pull in are in `crates/verifier/Cargo.lock`. `crates/sp1` gained `sp1-cuda` 6.10.0 behind a feature,
  and `libc`.

Measured here on 22 Nov 2026, with SP1's CPU prover: `research/runs/M5-exit-test.md`.

## Milestone M5, part B: the proofs of GPT-2 124M on a GPU

Nothing new was read for it. The programs on the GPU machine were those of part A's list for it (SP1's GPU
server of release 6.10.0, `rustup-init` 1.29.0, NVIDIA's `nvidia-cuda-runtime-cu12` 12.8.90), the Ubuntu
packages that `scripts/m5-gpu-setup.sh` names, Rust 1.99.0 and `protoc` 29.4, fetched by that script there.

Measured on the rented GPU machine on 22 Nov 2026 and recorded on 23 Nov 2026: `research/runs/M5-exit-test.md`,
part B.

## Milestone M6: the proof of the full request

Nothing new was read for it, and nothing new was installed on this laptop. The programs on the GPU machine
were those of part B of M5, fetched by `scripts/m5-gpu-setup.sh` there, from the bundle of commit `a385273`
as the record of the run gives it; no log shows which file was copied there, but the bundle made
again at that commit has the recorded size and SHA-256 (`research/runs/M6-exit-test.md`, section 6).

Measured on the rented GPU machine on 23 Nov 2026 and recorded the same day: `research/runs/M6-exit-test.md`.

## Milestone M10: a second architecture

Read on 26 Nov 2026 unless another date stands. What each says and how it was held is in
`research/evidence/gemma3-findings.md`, and for SP1 in `research/evidence/sp1-findings.md`, section H16.

- Gemma 3 270M, Google: https://huggingface.co/google/gemma-3-270m at revision
  `9b0cfec892e2bc2afd938c98eabe4e4a7b1e0ca1`. Its files are behind a form; the list of its files with their sizes,
  SHA-256 and git blob ids is public through the hub's API, and is what this repository's copies are held to.
- The copy the files were downloaded from: https://huggingface.co/unsloth/gemma-3-270m at revision
  `edcf1fe394ee1168e7c5538afd104cfb1f7947e6` (`scripts/m10-setup.sh`).
- Gemma Terms of Use, https://ai.google.dev/gemma/terms ("Last modified: April 1, 2026"), and Gemma Prohibited Use
  Policy, https://ai.google.dev/gemma/prohibited_use_policy ("Last modified: February 21, 2024").
- `transformers` 5.24.0, from PyPI through `uv` (`convert/uv.lock`): `models/gemma3/modeling_gemma3.py` and
  `masking_utils.py`, the code the float reference runs; `sentencepiece` 0.2.3, which reads the model's own
  tokenizer file.
- vLLM 0.11.0 with torch 2.8.0 and transformers 4.57.6, from PyPI, on the rented machine, for the serving run
  (`scripts/serve-gemma3-gpu.sh`; `research/runs/M10-exit-test.md`, section 9).
- SP1's crate `sp1-core-executor` 6.10.0 as cargo's registry holds it: `src/opts.rs`, `src/vm/shapes.rs`,
  `src/splicing.rs`, `src/artifacts/rv64im_costs.json`: what ends a shard and what a word of memory costs the first
  time a shard touches it.

## Milestones M30 and M31: the integer Llama 3

Read on 11 Dec 2026. The files are held to what Hugging Face publishes for each repository at its revision (the
SHA-256 of each large file, the git blob id of each small one), pinned in `scripts/m30-setup.sh`.

- Llama 3.2 1B, Meta: https://huggingface.co/meta-llama/Llama-3.2-1B at revision
  `4e20de362430cd3b72f300e6b0f18e50e7166e08`: its `config.json` (843 bytes, git blob `83b8b2ae…`), `tokenizer.json`
  and `model.safetensors` (2,471,645,608 bytes), downloaded from Meta's repository with a login whose request Meta
  had accepted, and its `LICENSE.txt` and `USE_POLICY.md`.
- Llama 3.1 8B, Meta: https://huggingface.co/meta-llama/Llama-3.1-8B at revision
  `d04e592bb4f6aa9cfee91e2e20afa771667e1d4b`: its `config.json` (826 bytes, git blob `cccf055d…`), from which its
  description was made; its other files, downloaded the same way, are for milestone M31.
- The Llama 3.2 Community License Agreement and the Llama 3.1 Community License Agreement, with Meta's acceptable use
  policy: the files `LICENSE.txt`, `LICENSE` and `USE_POLICY.md` of those repositories at those revisions.

## Milestone M14: a proof verifier's pieces in SP1's guest

Read on 7 Dec 2026. What each file says, with its lines and SHA-256, is in `research/evidence/sp1-findings.md`, section
H20; how the figures use them is in `research/runs/M14-exit-test.md`.

- SP1's crates of release 6.10.0 as cargo's registry holds them, the versions of `spike/m14/Cargo.lock` (at commit `cc8f146`):
  - `slop-whir` (`src/config.rs`, `src/verifier.rs`, `src/prover.rs`);
  - `slop-basefold` (`src/verifier.rs`);
  - `slop-merkle-tree` (`src/tcs.rs`);
  - `slop-koala-bear` (`src/koala_bear_poseidon2.rs`) and `slop-primitives` (`src/lib.rs`);
  - `sp1-primitives` (`src/fri_params.rs`) and `sp1-prover` (`src/components.rs`);
  - `sp1-lib` (`src/poseidon2.rs`) and `sp1-zkvm` (`src/syscalls/poseidon2.rs`);
  - `sp1-core-executor` (`src/minimal/precompiles/poseidon2.rs`, `src/report.rs`);
  - `sp1-sdk` (`src/client.rs`, `src/prover/execute.rs`);
  - SP1's fork of Plonky3, `p3-koala-bear` 0.4.3-succinct (`src/extension.rs`).

  The same files are on docs.rs, for example https://docs.rs/crate/slop-whir/6.10.0/source/src/config.rs. They name
  commit `d83ed91` or `3c3aab8` of https://github.com/succinctlabs/sp1. No new dependency was added: every crate of
  `spike/m14` was already used by `crates/`.
- WHIR, the scheme of Arnon, Chiesa, Fenzi and Yogev: https://eprint.iacr.org/2024/1586. Only its abstract page was
  read: the paper's server refused the automated fetch. No figure of the paper is used; the parameters of the few
  queries are those of SP1's crate `slop-whir`.
- J. Thaler, "Time-Optimal Interactive Proofs for Circuit Evaluation", https://arxiv.org/abs/1304.3812 (first version
  13 Apr 2013, fourth 8 Feb 2017): the abstract page. Its special-purpose protocol for matrix multiplication is how
  `model/m14_verifier.py` counts the rounds of a matrix-product claim.

## Roadmap item 9: build B of Stage 4

Build B is stage 3 since 14 Dec 2026 (`../plan/DECISIONS.md`, D-027); this heading keeps the numbering of its
date. Read on 7 Dec 2026 for `07-stage4-build-b.md`. Links, commits, licences, short quotations and what was not read are
in `research/evidence/stage4-b-readings.md`. No time, proof size or speed of any proof system is taken from these
sources.

- Provers of model inference, for their designs only: FlashProve (https://github.com/anthropics/FlashProve, commit
  `9e2bdd8f`, Apache License 2.0); SASH's zk-inference-prover
  (https://github.com/sg-ai-safety-hub/zk-inference-prover, `eb95bfa8`, Apache License 2.0); DeepProve
  (https://github.com/Lagrange-Labs/deep-prove, `cc1e8e5a`, and ePrint 2026/1112; a licence of its own for testing
  and evaluating only, so only ideas of its paper are used); zkLLM (https://github.com/jvhs0706/zkllm-ccs2024,
  `993311ea`, and arXiv 2404.16109; MIT); zkGPT (ePrint 2025/1184; MIT); VerInf
  (https://github.com/JamesPetrie/VerInf, `91ff5acb`, MIT); Sable (arXiv 2611.14083; its repository MIT); TensorZKP
  (USENIX Security 2026, https://www.usenix.org/system/files/usenixsecurity26-lu-tao.pdf).
- Papers: J. Thaler, arXiv 1304.3812, now read in full (its section 8.2.2); U. Haböck, ePrint 2022/1530; S. Papini
  and U. Haböck, ePrint 2023/1284; WHIR, ePrint 2024/1586, now read in its sections 1 to 6.2 from an Internet
  Archive capture; BaseFold, ePrint 2023/1705; S. Bagad, Y. Domb and J. Thaler, ePrint 2024/1046, and with Q. Dao,
  ePrint 2025/1117.
- The field: Plonky3 (`0d803737`) and Plonky2 (`5d9da5a6`), the source files of Goldilocks and its extensions.
- NVIDIA: the L40S datasheet "3110647. FEB24", the H200 datasheet "3512650. NOV24" (preliminary, by its own
  footnote) and the H100 whitepaper V1.04, Table 1. Asserted. The H200's datasheet prints its tensor-core rates
  with sparsity only; `model/stage4_b.py` takes half, as the H100 whitepaper prints for the H100, which is an
  inference.
- The serving time of GPT-2 124M on one H200: the inference-proofs benchmark, release v1.0, its run of 9 Dec 2026,
  https://github.com/ai-verification-observatory/inference-proofs at commit `df031f53` (read 12 Dec 2026),
  `web/app/data/view.json`; until 12 Dec 2026 this repository used its run of 4 Dec 2026, read at commit
  `5063f86d`. Asserted by the benchmark; not reproduced.

## OpenVM

- https://github.com/openvm-org/openvm/blob/df4e8c5cce33b31e103be78856a6cc66ed08e410/docs/vocs/docs/pages/specs/reference/rust-frontend.mdx
  line 38; column structs under `extensions/rv32im/circuit/src/`.
- https://github.com/axiom-crypto/openvm-eth/tree/gh-pages/benchmarks-dispatch/refs/heads/release-v2.1.0
  (result file ending `41876887148.md`, 4 Nov 2026).
- https://blog.openvm.dev/2.0-beta (15 Apr 2026): 19.4 MHz on one RTX 5090.
  https://blog.openvm.dev/2.0 (29 Jan 2026): execution at 3.8 GHz.

## RISC Zero

- https://github.com/risc0/risc0/blob/5e1be36a7fcadf98f341e348d9314e5f1d519046/risc0/circuit/rv32im/src/zirgen/defs.rs.inc ,
  `risc0/circuit/rv32im/src/execute/pager.rs` lines 28 to 58, `risc0/circuit/rv32im/src/execute/platform.rs`,
  `risc0/zkp/src/lib.rs` lines 35 to 46.

## ZisK

- https://github.com/0xPolygonHermez/zisk/blob/8fb64a9e0328a0cafe8ed84cc1ae808279869d6a/docs/ziskemu-op-costs.md ,
  `book/developer/limits.md`, `pil/zisk.pil`.

## ZKsync Airbender

- https://github.com/matter-labs/zksync-airbender/blob/0decdcdb515e3db01178bf20aac20c18ea6168e2/docs/philosophy_and_logic.md ,
  `docs/subarguments_used.md`, `circuit_defs/unrolled_circuits/*/verifier/src/generated/circuit_layout.rs`.
- https://www.zksync.io/airbender (product page). https://www.zksync.io/blog/introducing-airbender-prime
  (13 Oct 2026). The launch post "Introducing ZKsync Airbender" of 24 Jun 2025, read from a Wayback Machine
  snapshot of 15 Jul 2025.
- https://github.com/ethereum/soundcalc : `reports/airbender.md`, `soundcalc/zkvms/airbender/airbender.toml`
  (configuration dated 24 Feb 2026).

## Jolt

- https://github.com/a16z/jolt/blob/fe1cc674aa40a6036ff7310ee2344644bb45093a/book/src/how/optimizations/inlines.md
  line 149, `scripts/bench/README.md` lines 99 to 130, `book/src/how/akita.md` line 73,
  `book/src/roadmap/streaming.md`, `README.md` line 49.

## Cross-checks

- ethproofs: https://ethproofs.org/api/blocks (public endpoint; blocks 26453679 to 26454875 and 26455107 to
  26455406, both 20 Nov 2026), https://ethproofs.org/clusters . Proving times and cycle counts there are
  reported by the prover teams themselves. ethproofs also publishes a rental price index and a cost per
  proof computed from it; the estimates here used the index until 27 Nov 2026 and use neither since
  (`../plan/DECISIONS.md`, D-014).
- Ethereum Foundation zkEVM benchmark runs: https://github.com/eth-act/zkevm-benchmark-runs/tree/7c1256a7293c39310863912834a4a6ffae75920e/data
  (30 Dec 2025): `proving/1xL40s/10M-gas-limit`, `proving/8x5090/10M-gas-limit`,
  `executions/1xL40s/10M-gas-limit`.

## Prior art

- https://vitalik.eth.limo/general/2024/09/02/gluecp.html (2 Sep 2024).
- https://arxiv.org/abs/2606.05433 (June 2026). https://arxiv.org/abs/2602.17452 (19 Feb 2026).
- https://arxiv.org/abs/2609.10264 (9 Sep 2026). https://arxiv.org/abs/2504.12217 (16 Apr 2025).
  https://eprint.iacr.org/2026/1390 .
- DeepProve, its README: https://github.com/Lagrange-Labs/deep-prove/blob/9d1a53e2ef49ffa2c902b8689cd3c58057a4e662/README.md
  (26 May 2026; read 27 Nov 2026). Self-reported.
- FlashProve (Anthropic): https://github.com/anthropics/FlashProve, and SASH's prover:
  https://github.com/sg-ai-safety-hub/zk-inference-prover. Both public on 29 Nov 2026; named in `README.md` as
  the two systems the inference-proofs benchmark lists (its multiples are under "Benchmark and model"). Their
  code and documents were not read for this repository until 7 Dec 2026, when their designs were read for
  build B of Stage 4 ("Roadmap item 9" above).
- GitHub code search for "freivalds" in `zkonduit/ezkl`, `sg-ai-safety-hub/zk-inference-prover`,
  `ICME-Lab/jolt-atlas`, `ddkang/zkml`, `uiuc-kang-lab/zk-torch`, `risc0/risc0`, `succinctlabs/sp1`,
  `openvm-org/openvm` (counts 9, 68, 1, 0, 0, 0, 0, 0).

## What was re-checked by hand

The evidence files were collected by automated readers. These figures were then checked again, directly
against the source, before being used:

- SP1: the cost and constraint tables, the gas formula, pull request 2871, both documentation quotes.
- OpenVM: the CI result file, the 512 MB memory limit, both blog figures.
- RISC Zero: trace widths, paging constants, FRI parameters.
- ZisK: the cost table and the limits table.
- ethproofs: the per-GPU rates, recomputed from a second, independent fetch
  (`research/evidence/scripts/ethproofs_rates.py`).
- Ethereum Foundation runs: the rates, recomputed from the repository snapshot
  (`research/evidence/scripts/ef_benchmark_rates.py`).
- Airbender: the circuit layouts (extracted with `research/evidence/scripts/airbender_widths.py`), the launch
  post and the product page.
- Jolt: every quote used.
- Prior art: every quote in `03-prior-art.md` except the entries under "Leads not opened".

Not re-checked: OpenVM's per-chip column counts and its boundary-cost derivation; SP1's split of columns by
class; ZisK's per-instruction sums; the reading that RISC Zero uses one row per instruction.

Re-read on 21 Nov 2026 at SP1's release tag `v6.10.0` (commit `d83ed91`), at milestone M0: the SP1
facts on guest memory, the gas formula, the global initialise and finalise rows and the gap in the gas
report (sections A2, C5, D4 and D5 of `research/evidence/sp1-findings.md`). All were found unchanged. The
gap was also confirmed by a run. Not done: a diff of the crates published on crates.io against the tag.

## Evidence scripts

`research/evidence/scripts/` holds the small scripts used for the cross-checks. They read local copies of
public data (`attachments/raw/`, not tracked) and take the path as an argument.
