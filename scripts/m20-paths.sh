# Sourced by scripts/m20-bundle.sh, and read by tests/m20/test_scripts.py: which tracked files go to a rented
# machine for roadmap items 14 and 15 (milestones M20 and M21). A rented machine is someone else's disk, so a bundle
# holds what its run reads and nothing else of this repository.

# The run (scripts/m20-gpu.sh): the script; the decision about the card (scripts/m5-gpu-setup.sh --decide, with the
# file it sources); what cargo reads to build the command `tensor` with the card's passes (crates/tensor-host, and
# crates/tensor-card, whose cuda/card.cu nvcc builds) and to run the card's check (crates/tensor-card's tests, with
# the synthetic models, of GPT-2, since milestone M29 of Gemma 3's integers and since M30 of Llama 3's, and the request
# of 16 + 16 tokens they read): the crates they depend on (crates/gemma3 since M29, crates/llama3 since M30), with the
# files of the targets their manifests declare,
# which cargo looks for even when it builds none of them, with crates/claim, which crates/tensor/model-prove's tests
# use and whose manifest cargo reads with the workspace's, the top-level manifest whose [workspace.package]
# crates/model, crates/gemma3, crates/llama3 and crates/claim inherit, and the folders of the three guest programs, whose manifests
# SP1's build reads even when it builds no program (SP1_SKIP_PROGRAM_BUILD); the full request; GPT-2 124M's
# description, which the command reads and the guest commits the SHA-256 of (milestone M28); and the licences.
# Since milestone M32 also the run of the three models (scripts/m32-gpu.sh, which the bundle has beside
# scripts/m20-gpu.sh): Gemma 3 270M's and Llama 3.2 1B's requests of 16 + 16 and 512 + 512 tokens and their
# descriptions, and the three programs that serve the models. The models' files are not the repository's and never
# go into the bundle: they go to the machine beside it (scripts/m32-gpu.sh, --inputs). Since milestone M34 also the
# run of GPT-2 124M alone (scripts/m34-gpu.sh, beside the other two) and the program that serves it the benchmark's way
# (scripts/serve-ladder.py).
M20_PATHS=(
  scripts/m20-gpu.sh
  scripts/m32-gpu.sh
  scripts/m34-gpu.sh
  scripts/serve-gpt2-dtype.py
  scripts/serve-ladder.py
  scripts/serve-gemma3.py
  scripts/serve-llama3.py
  scripts/m5-gpu-setup.sh
  scripts/env.sh
  Cargo.toml
  crates/model/Cargo.toml
  crates/model/src
  crates/gemma3/Cargo.toml
  crates/gemma3/src
  crates/llama3/Cargo.toml
  crates/llama3/src
  crates/claim/Cargo.toml
  crates/claim/src
  crates/tensor/Cargo.toml
  crates/tensor/Cargo.lock
  crates/tensor/verify/Cargo.toml
  crates/tensor/verify/src
  crates/tensor/prove/Cargo.toml
  crates/tensor/prove/src
  crates/tensor/prove/examples
  crates/tensor/full/Cargo.toml
  crates/tensor/full/src
  crates/tensor/full-prove/Cargo.toml
  crates/tensor/full-prove/src
  crates/tensor/model/Cargo.toml
  crates/tensor/model/src
  crates/tensor/model-prove/Cargo.toml
  crates/tensor/model-prove/src
  crates/tensor-host/Cargo.toml
  crates/tensor-host/Cargo.lock
  crates/tensor-host/build.rs
  crates/tensor-host/src
  crates/tensor-card/Cargo.toml
  crates/tensor-card/Cargo.lock
  crates/tensor-card/build.rs
  crates/tensor-card/include
  crates/tensor-card/ffi
  crates/tensor-card/cuda/card.cu
  crates/tensor-card/src
  crates/tensor-card/tests
  crates/tensor-gpu/include
  crates/tensor-guest
  crates/tensor-full-guest
  crates/tensor-model-guest
  tests/fixtures/synth-a.bin
  tests/fixtures/synth-b.bin
  tests/fixtures/gemma3-synth-a.bin
  tests/fixtures/gemma3-synth-b.bin
  tests/fixtures/gemma3-synth-c.bin
  tests/fixtures/llama3-synth-a.bin
  tests/fixtures/llama3-synth-b.bin
  tests/fixtures/llama3-synth-c.bin
  tests/requests/gpt2-16x16.txt
  tests/requests/gpt2-512x512.txt
  tests/requests/gemma3-16x16.txt
  tests/requests/gemma3-512x512.txt
  tests/requests/llama3-1b-16x16.txt
  tests/requests/llama3-1b-512x512.txt
  descriptions/gpt2-124m.txt
  descriptions/gemma-3-270m.txt
  descriptions/llama-3.2-1b.txt
  LICENSE-APACHE
  LICENSE-MIT
  NOTICE
)

# The bundle of scripts/m5-bundle.sh inside this one, for SP1's set-up and the control, is made without these
# (M5_BUNDLE_LEAVE_OUT): those of scripts/m16-paths.sh, which name M20's own files too, since M16's bundle leaves
# them out as well, and since milestones M32 and M34 the scripts of their runs. No step of scripts/m5-gpu-setup.sh or
# of `scripts/m5-gpu-run.sh smallest` reads them.
source "$(dirname "${BASH_SOURCE[0]}")/m16-paths.sh"
M20_M5_LEAVE_OUT=(
  "${M16_M5_LEAVE_OUT[@]}"
  scripts/m32-gpu.sh
  scripts/m34-gpu.sh
)
