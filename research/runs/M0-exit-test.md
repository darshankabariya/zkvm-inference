# M0 exit test: transcript

Date: 21 Nov 2026. Milestone M0 of `plan/BUILD-PLAN.md` (toolchain spike). **Result: passed.** The M0 stop
rule (the GPU prover's licence does not allow this use) did not fire. One limit outside that licence is
open for milestone M5: NVIDIA's driver licence and rented GeForce cards (end of section 1).

Everything below ran in SP1's local executor on a laptop. Nothing was proved and no GPU was used. These
figures are measurements of this project's spike programs; they are not a benchmark of SP1.

| | |
|---|---|
| Machine | Apple M4 Pro, 14 cores, 24 GB of memory (`hw.memsize` 25,769,803,776 bytes); macOS 15.6.1 (Darwin 24.6.0), arm64. Printed under "Machine" in section 4 |
| Rust | rustc 1.99.0 (b940084d7 2026-09-28), cargo 1.99.0 |
| SP1 | release `v6.10.0`, commit `d83ed91f96701209613720708f36ffce0e98ed33`; `cargo-prove sp1 (d83ed91 2026-10-23T15:22:23.918277000Z)`; crates `sp1-sdk`, `sp1-build`, `sp1-zkvm` 6.10.0 from crates.io |
| Guest compiler | the `succinct` toolchain, rustc 1.96.0-dev, target `riscv64im-succinct-zkvm-elf`; `opt-level = 3`, fat LTO, one codegen unit |
| protoc | libprotoc 29.4 |
| Python | 3.14.7 |

How to read it:

- Commands are shown as run from the repository root. `<repo>` stands for the repository root and `~` for
  the home directory. The scripts make that substitution in their own output; in section 6 it was made
  afterwards with `sed`.
- **What was recorded when.** Section 2 is from the first session of 21 Nov 2026. Sections 4, 6
  and 7 were recorded later the same day, in a fresh clone of this repository at the commit that added
  `scripts/m0-extra-runs.sh` (`e3340b1`), in this order: the first three runs of section 6, then section
  4, then section 7. The fourth run of section 6 was made after those, in a second fresh clone at commit
  `2c304d4`, which has the same scripts. `model/m0_sp1.py` was changed after that only in what it prints
  about cases that were run more than once (section 8); on the log of section 4 it still prints the
  block shown there. Together these runs replace an earlier recording, whose text quoted a few
  figures from runs it did not show. Every cycle count and PGU figure came out the same as in that
  recording, and the same in every run here. Wall times and memory differ from run to run; section 8
  says by how much. The first block of section 1 was recorded after all of these, in another fresh
  clone, at commit `f5943a8`. It replaces a recording from the first session that did not show how the
  files it reads were fetched; section 1 says what differs. The second block of section 1, on NVIDIA's
  terms, was recorded last, in a further fresh clone at commit `02827a6`. It adds to the first block
  and replaces nothing.
- **Cycles** are RISC-V instructions executed, `ecall` included: SP1's
  `ExecutionReport::total_instruction_count()`.
- **PGU** is SP1's prover gas, `ExecutionReport::gas()`. Section 5 shows what it leaves out.
- **Peak memory** has two figures on macOS, both printed in bytes by `/usr/bin/time -l`: the maximum
  resident set size, and the peak memory footprint, which also counts compressed pages. The scripts run
  each large case under `/usr/bin/time -l` and keep those two lines. Where `/usr/bin/time -l` stands in
  front of a whole script (section 6), its resident figure is that of the largest single process the
  script started, and its footprint line describes only the shell and is left out. GB means 10^9 bytes,
  except in the output of `du`, which counts in powers of 1024.
- **Grades** (defined in `README.md`). *Measured*: a figure that a command in this file printed about
  its own run: cycle counts, PGU, wall times, memory, sizes. That includes three figures the `m0` command
  computes itself and prints in its `RESULT` lines: `cycles_per_mac` and `gas_per_mac` (its run over n
  products minus its run over none, divided by n) and `cycles_per_s` (its cycle count over its own
  clock). *Derived*: everything `model/m0_sp1.py` computes afterwards from those lines, for example the
  96 cycles of reading (a difference between two runs), every per-byte and per-block figure, the rate
  with gas estimation off (the cycle count of one run over the wall time of another), the ranges over
  repeated runs, and the memory rows. *Projected*: a derived rate applied to a workload that was not run.
- Wall times and memory figures are single runs, except for the 100 MB cases, which also ran inside the
  test suite (section 6) and are repeated in section 7. Section 8 gives the range over every recorded
  run of a case.
- `python3 -I model/m0_sp1.py` reads the `RESULT` lines, the per-opcode lines and the memory lines of
  this file. Where a case occurs more than once it takes its main figures from the first occurrence,
  which is the run of section 4. Its output therefore repeats the derived block at the end of section 4
  line for line down to the heading `== wall time and peak memory`; from there on it also covers the runs
  of sections 6 and 7, and that part is shown in section 8. If this file is replaced by a new run, every
  derived figure follows.

## 1. Licence of SP1 and of its GPU prover

Read in a shallow clone of the release tag, kept under the ignored `attachments/raw/` and never built or
run. The summary and the quoted clauses are in `research/evidence/sp1-findings.md`, section H1.

The first block below was recorded on 21 Nov 2026 in a fresh clone of this repository at commit `f5943a8`,
where `attachments/` holds nothing but its README. Every file under `attachments/raw/` that a command
reads is made by a command above it: the `git clone` line fetches SP1's source, the first `curl` line
the archive of the GPU prover's server (the one large download; the `stat` line gives its size), and the
other three `curl` lines the three licence pages. The `git clone` line prints progress messages, which
are left out; the `mkdir` and `curl` lines print nothing. Everything else is shown as printed.

```
$ git clone --depth 1 --branch v6.10.0 https://github.com/succinctlabs/sp1.git attachments/raw/sp1-src/sp1-v6.10.0
$ git -C attachments/raw/sp1-src/sp1-v6.10.0 rev-parse HEAD
d83ed91f96701209613720708f36ffce0e98ed33
$ (cd attachments/raw/sp1-src/sp1-v6.10.0 && find . -path ./.git -prune -o \( -iname 'LICEN*' -o -iname 'COPYING*' -o -iname 'NOTICE*' -o -iname 'EULA*' -o -iname 'TERMS*' \) -print | sort)
./LICENSE-APACHE
./LICENSE-MIT
$ grep -n '^license' attachments/raw/sp1-src/sp1-v6.10.0/Cargo.toml
4:license = "MIT OR Apache-2.0"
$ grep -h -n 'license' attachments/raw/sp1-src/sp1-v6.10.0/sp1-gpu/crates/*/Cargo.toml attachments/raw/sp1-src/sp1-v6.10.0/crates/cuda/Cargo.toml | sort | uniq -c
  19 6:license.workspace = true
   1 7:license = { workspace = true }
$ grep -rIh -i 'copyright\|SPDX' attachments/raw/sp1-src/sp1-v6.10.0/sp1-gpu attachments/raw/sp1-src/sp1-v6.10.0/crates/cuda | sed 's/^[[:space:]]*//' | sort | uniq -c
   1 // Copyright 2022-2025 Dag Arne Osvik
  23 // Copyright Supranational LLC
   1 // Copyright Supranational LLC 2024
  24 // SPDX-License-Identifier: Apache-2.0
$ sed -n '84,87p' attachments/raw/sp1-src/sp1-v6.10.0/crates/cuda/src/server.rs
            let version = format!("v{}", sp1_primitives::SP1_CRATE_VERSION);
            let repo = "succinctlabs/sp1";
            let static_url = format!("https://github.com/{repo}/releases/download");
            let asset_name = format!("sp1_gpu_server_{version}_x86_64.tar.gz");
$ sed -n '106p' attachments/raw/sp1-src/sp1-v6.10.0/crates/cuda/src/server.rs
                    let url = format!("{static_url}/{version}/{asset_name}");
$ sed -n '302p' attachments/raw/sp1-src/sp1-v6.10.0/.github/workflows/release.yml
          cargo build --release --bin sp1-gpu-server
$ mkdir -p attachments/raw/m0-licence/gpu-server-asset
$ curl -fsSL -o attachments/raw/m0-licence/gpu-server-asset/sp1_gpu_server_v6.10.0_x86_64.tar.gz https://github.com/succinctlabs/sp1/releases/download/v6.10.0/sp1_gpu_server_v6.10.0_x86_64.tar.gz
$ tar -tzvf attachments/raw/m0-licence/gpu-server-asset/sp1_gpu_server_v6.10.0_x86_64.tar.gz | awk '{print $1, $5, $NF}'
-rwxr-xr-x 263979648 sp1-gpu-server
$ shasum -a 256 attachments/raw/m0-licence/gpu-server-asset/sp1_gpu_server_v6.10.0_x86_64.tar.gz | cut -d' ' -f1
20ee4b96fa6e5a2ce8a9da523ee42b75c698658ae1d4366e57b52bdd642f1bdb
$ stat -f '%z bytes' attachments/raw/m0-licence/gpu-server-asset/sp1_gpu_server_v6.10.0_x86_64.tar.gz
141003249 bytes
$ curl -fsSL -o attachments/raw/m0-licence/nvidia-cuda-eula.html https://docs.nvidia.com/cuda/eula/index.html
$ curl -fsSL -o attachments/raw/m0-licence/nvidia-driver-licence.html https://www.nvidia.com/en-us/drivers/nvidia-license/
$ curl -fsSL -o attachments/raw/m0-licence/succinct-legal-disclaimer.html https://docs.succinct.xyz/legal/disclaimer
$ for n in nvidia-cuda-eula nvidia-driver-licence succinct-legal-disclaimer; do python3 -I research/evidence/scripts/htmltext.py attachments/raw/m0-licence/$n.html attachments/raw/m0-licence/$n.txt; done
attachments/raw/m0-licence/nvidia-cuda-eula.txt 77321
attachments/raw/m0-licence/nvidia-driver-licence.txt 43980
attachments/raw/m0-licence/succinct-legal-disclaimer.txt 5419
$ grep -c -i benchmark attachments/raw/m0-licence/nvidia-cuda-eula.txt attachments/raw/m0-licence/nvidia-driver-licence.txt attachments/raw/m0-licence/succinct-legal-disclaimer.txt | sort
attachments/raw/m0-licence/nvidia-cuda-eula.txt:0
attachments/raw/m0-licence/nvidia-driver-licence.txt:0
attachments/raw/m0-licence/succinct-legal-disclaimer.txt:0
$ grep -rn 'add_global_init_and_finalize_counts' --include='*.rs' attachments/raw/sp1-src/sp1-v6.10.0 | sed 's#attachments/raw/sp1-src/sp1-v6.10.0/##'
crates/core/executor/src/vm/gas.rs:285:    pub fn add_global_init_and_finalize_counts(
```

What the lines are:

- **The archive.** The two `sed` lines on `crates/cuda/src/server.rs` show where SP1's SDK builds the
  address it downloads the GPU prover's server from; the first `curl` line fetches that address for
  release `v6.10.0`. The archive was downloaded to list its contents. It was not unpacked by these
  commands and nothing in it was run. The `stat` line gives its size in bytes (`stat -f` is the form
  of the command on macOS).
- **The three pages** are NVIDIA's CUDA licence, NVIDIA's driver licence and Succinct's disclaimer, as
  served on 21 Nov 2026. Their addresses carry no version, so a later fetch may give other text. The
  two NVIDIA texts carry a date of their own, which the second block below prints.
  `research/evidence/scripts/htmltext.py` removes the markup and writes the text as a single line; the
  number it prints after each file name is the length of that text in characters. Because each text is
  one line, `grep -c` prints 0 when the word occurs nowhere in it and would print 1 otherwise. The
  `| sort` after it fixes the order of the three lines (see below).
- **The last command** is the search behind the statement that SP1's gas report has no caller for the
  function that would count memory initialise and finalise rows.

What differs from the first recording of this section, which this block replaces:

- The lines `sed -n '106p'`, `mkdir`, `curl` and `for n in ...` are new. The first recording read the
  archive and the three text files without showing how they were made.
- Every command the two recordings share printed the same values.
- The `grep -c` line now ends in `| sort`, and its three lines are in sorted order. The first recording
  had no `| sort` and showed the lines in an order that was neither sorted nor the order of the
  arguments, which is the order the system's `grep` prints them in. The likely reason: in the
  interactive shell of the development machine `grep` is a function that runs ugrep, and the command
  typed there three times without `| sort` printed the lines in two different orders. With `| sort`
  both programs print what is shown.
- The archive and the three pages fetched for this recording are byte for byte the ones fetched in the
  first session: the SHA-256 of the archive is the one recorded then, and the SHA-256 of each page and
  of its text was compared with the copy kept from that session. That copy is not tracked, so the
  comparison of the pages cannot be repeated from a clone.

**Second block: NVIDIA's terms for the driver and the CUDA runtime.** The recordings above looked in
NVIDIA's two texts only for what they grant and for the word "benchmark". An audit of this record then
found that the driver licence has a limit that bears on the planned use, its section 2.8. Both texts
were read again for anything that limits where, or on what hardware, the software may run: the driver
licence in full (sections 1 to 20), and of the CUDA page the agreement and its supplement in full
(chapters 1 and 2, up to Attachment B). Attachment B, the licences of third-party components, was only
searched, for the words in the `grep -c` line below. The reading is in
`research/evidence/sp1-findings.md`, section H1; the block prints the clauses quoted there.

The block was recorded on 21 Nov 2026 in a fresh clone of this repository at commit `02827a6`, where
`attachments/` holds nothing but its README. It can be run on its own or after the first block: it
makes the folder, fetches the two NVIDIA pages again (into the same files; the text lengths are those
of the first block) and fetches two more files, SP1's documentation page on hardware acceleration and
the README of SP1's GPU prover at commit `d83ed91`. The `mkdir` and `curl` lines print nothing.
Everything is shown as printed.

```
$ mkdir -p attachments/raw/m0-licence
$ curl -fsSL -o attachments/raw/m0-licence/nvidia-cuda-eula.html https://docs.nvidia.com/cuda/eula/index.html
$ curl -fsSL -o attachments/raw/m0-licence/nvidia-driver-licence.html https://www.nvidia.com/en-us/drivers/nvidia-license/
$ curl -fsSL -o attachments/raw/m0-licence/sp1-hardware-acceleration.html https://docs.succinct.xyz/docs/sp1/generating-proofs/hardware-acceleration
$ curl -fsSL -o attachments/raw/m0-licence/sp1-gpu-readme.md https://raw.githubusercontent.com/succinctlabs/sp1/d83ed91f96701209613720708f36ffce0e98ed33/sp1-gpu/README.md
$ for n in nvidia-cuda-eula nvidia-driver-licence sp1-hardware-acceleration; do python3 -I research/evidence/scripts/htmltext.py attachments/raw/m0-licence/$n.html attachments/raw/m0-licence/$n.txt; done
attachments/raw/m0-licence/nvidia-cuda-eula.txt 77321
attachments/raw/m0-licence/nvidia-driver-licence.txt 43980
attachments/raw/m0-licence/sp1-hardware-acceleration.txt 3853
$ grep -o -E '\(v\. [A-Za-z]+ [0-9]+, [0-9]+\)' attachments/raw/m0-licence/nvidia-driver-licence.txt
(v. February 25, 2025)
$ grep -o -E 'c\. Deploy[^.]*lease' attachments/raw/m0-licence/nvidia-driver-licence.txt
c. Deploy, for your own use, the SOFTWARE on infrastructure you own or lease
$ grep -o -E '2\.[78] [^.]*\.' attachments/raw/m0-licence/nvidia-driver-licence.txt
2.7 Except as expressly granted in this Agreement, you may not sell, rent, sublicense, distribute or transfer the SOFTWARE or provide commercial hosting services with the SOFTWARE.
2.8 You agree that GeForce or Titan SOFTWARE: (i) is licensed for use only on GeForce or Titan hardware products you own, and (ii) is not licensed for datacenter deployment.
$ grep -o -i -E 'geforce or titan|datacenter' attachments/raw/m0-licence/nvidia-driver-licence.txt | sort | uniq -c
   1 datacenter
   2 GeForce or Titan
$ grep -o -E 'Last updated: [A-Za-z]+ [0-9]+, [0-9]+' attachments/raw/m0-licence/nvidia-cuda-eula.txt
Last updated: January 26, 2026
$ grep -o -E 'The CUDA Toolkit End User License Agreement applies to [^.]*\.' attachments/raw/m0-licence/nvidia-cuda-eula.txt
The CUDA Toolkit End User License Agreement applies to the NVIDIA CUDA Toolkit, the NVIDIA CUDA Samples, the NVIDIA Display Driver, NVIDIA Nsight tools (Visual Studio Edition), and the associated documentation on CUDA APIs, programming model and development tools.
$ grep -o -E 'The SDK is licensed for you to develop applications[^.]*\.' attachments/raw/m0-licence/nvidia-cuda-eula.txt
The SDK is licensed for you to develop applications only for use in systems with NVIDIA GPUs.
$ grep -c -i -E 'datacenter|data center|cloud|hosting|geforce|titan' attachments/raw/m0-licence/nvidia-cuda-eula.txt attachments/raw/m0-licence/nvidia-driver-licence.txt | sort
attachments/raw/m0-licence/nvidia-cuda-eula.txt:0
attachments/raw/m0-licence/nvidia-driver-licence.txt:1
$ grep -o -E 'SP1 supports GPUs with Compute Capability [^)]*\)' attachments/raw/m0-licence/sp1-hardware-acceleration.txt
SP1 supports GPUs with Compute Capability 8.0 or higher (e.g., A100, RTX 30/40 series, H100)
$ sed -n '12,15p' attachments/raw/m0-licence/sp1-gpu-readme.md
- **Ada Lovelace** (RTX 4090, 4080, etc.): `CUDA_ARCHS="89"`
- **Hopper** (H100): `CUDA_ARCHS="90"`
- **Blackwell data center** (B100, B200): `CUDA_ARCHS="100"`
- **Blackwell GeForce** (RTX 5090): `CUDA_ARCHS="120"`
```

What the lines are (the quoted lines are short passages of NVIDIA's and Succinct's texts, printed by the
commands shown):

- **The dates.** `(v. February 25, 2025)` is the version mark at the end of the driver licence, and
  `Last updated: January 26, 2026` the date at the head of the CUDA licence.
- **`c. Deploy ...`** is item c of section 1.1 of the driver licence, one of the things the licence
  grants. The search pattern ends at the word "lease".
- **`2.7` and `2.8`** are two of the limits in section 2 of the driver licence, each printed whole. The
  command after them counts the words of 2.8 in the whole page: "GeForce or Titan" occurs twice and
  "datacenter" once, and 2.8 holds all three.
- **The CUDA licence.** The first sentence printed stands at the head of the page and says what that
  licence applies to; a driver delivered with the CUDA toolkit is on the list. The second is its
  section 2.1. The `grep -c` line searches both pages for six words in any letter case. Each text is
  one line, so it prints 0 for the CUDA page: none of the six occurs there. The 1 for the driver page
  says only that at least one occurs, which section 2.8 and the menus of that web page both account
  for.
- **The last two commands** show which cards SP1's own material names. The documentation page gives
  examples of supported cards. Lines 12 to 15 of `sp1-gpu/README.md` at `d83ed91` are that file's
  examples of GPU architectures the prover can be compiled for; the RTX 5090 is the one called
  "Blackwell GeForce".

Two lines:

- Research use is allowed: SP1 and its GPU prover are "MIT OR Apache-2.0", with no field-of-use restriction.
- Publishing benchmark measurements is allowed: no applicable text has a clause about benchmarks or
  publication. (A reading of the texts, not legal advice.)

One limit that these two lines do not cover, because it is not in SP1's licence: section 2.8 of NVIDIA's
driver licence, printed in the second block, licenses "GeForce or Titan SOFTWARE" only for hardware
"you own" and not "for datacenter deployment". The plan prices the first proofs, milestones M5 and M6,
on rented RTX 5090 cards, which are GeForce products. Whether section 2.8 reaches that set-up was not
established, and no GPU was used in M0. The card to rent has to be checked against it before M5
(`research/evidence/sp1-findings.md`, section H1; `docs/05-open-questions.md`, Q18). The M0 stop rule
is about the licence of the GPU prover itself and did not fire.

## 2. Installing the SP1 toolchain

Both scripts were read first; what they do is written down in `research/evidence/sp1-findings.md`, section
H2. The installer was run with `~/.sp1/bin` already on `PATH`, so that it did not edit the shell profile.
Progress bars and the banner are removed.

```
$ curl -sS -L -o install.sh https://sp1up.succinct.xyz        # into a scratch folder
$ shasum -a 256 install.sh
5f2b976287501d3f5feb62a2a96bbdfd1f5232c9badaf7547ed837c0366f3a7b  install.sh
$ PATH="$HOME/.sp1/bin:$PATH" bash install.sh
🚀 Installing sp1up...

warning: openssl not found. You may need to install it manually on MacOS via Homebrew (brew install openssl).

✅ Installation complete!

🔍 Detected shell: zsh
🔗 Added sp1up to PATH

To start using sp1up, please run:

▶ source ~/.zshenv
▶ sp1up

🎉 Enjoy using sp1up! For help, type 'sp1up --help'
$ shasum -a 256 ~/.sp1/bin/sp1up
55d4f6ef8e79e04a7ccd064f75c6a6b44a1694b21cd41aa8e7d0d53eb880a71d  ~/.sp1/bin/sp1up
$ time sp1up --version v6.10.0
sp1up: installing SP1 (version v6.10.0, tag v6.10.0)
sp1up: downloading cargo_prove_v6.10.0_darwin_arm64.tar.gz
sp1up: installed - cargo-prove sp1 (d83ed91 2026-10-23T15:22:23.918277000Z)
sp1up: installing rust toolchain
Successfully cleaned up ~/.sp1 directory.
Successfully created ~/.sp1 directory.
info: no toolchain installed for 'succinct'
Successfully removed existing toolchain.
Successfully linked toolchain to rustup.
sp1up: installed rust toolchain
sp1up: done!
sp1up --version v6.10.0  2.36s user 4.32s system 3% cpu 3:16.73 total
$ cargo prove --version
cargo-prove sp1 (d83ed91 2026-10-23T15:22:23.918277000Z)
$ rustc +succinct --version
rustc 1.96.0-dev
$ rustc +succinct --print target-list | grep succinct
riscv32im-succinct-zkvm-elf
riscv64im-succinct-zkvm-elf
$ rustup toolchain list | grep succinct
succinct
$ file ~/.sp1/bin/cargo-prove
~/.sp1/bin/cargo-prove: Mach-O 64-bit executable arm64
$ du -sh ~/.sp1 ~/.sp1/bin ~/.sp1/toolchains
1.3G	~/.sp1
 47M	~/.sp1/bin
1.0G	~/.sp1/toolchains
$ stat -f '%z bytes  %N' ~/.sp1/bin/sp1up ~/.sp1/bin/cargo-prove ~/.sp1/rust-toolchain-aarch64-apple-darwin.tar.gz
19341 bytes  ~/.sp1/bin/sp1up
48965616 bytes  ~/.sp1/bin/cargo-prove
313088381 bytes  ~/.sp1/rust-toolchain-aarch64-apple-darwin.tar.gz
$ curl -sIL --max-time 30 https://github.com/succinctlabs/sp1/releases/download/v6.10.0/cargo_prove_v6.10.0_darwin_arm64.tar.gz | grep -i '^content-length' | tail -1
content-length: 18135238
$ curl -sIL --max-time 30 https://github.com/succinctlabs/rust/releases/download/succinct-1.96.0-64bit-v3/rust-toolchain-aarch64-apple-darwin.tar.gz | grep -i '^content-length' | tail -1
content-length: 313088381
```

The "Added sp1up to PATH" line is printed in every case; the profile was not changed. The "openssl not
found" warning had no effect on anything run here. `du` counts in powers of 1024; the `stat` and `curl`
lines are in bytes. The `stat` and `curl` commands of this section were run later the same day than the
rest of it. `cargo-prove` is 48,965,616 bytes on disk (49 MB) and 18,135,238 bytes as a download (18 MB).
The 313,088,381-byte file (313 MB) is the toolchain archive, which the installer leaves behind; the
release asset has the same size.

The first build of the spike then failed in the build script of `sp1-prover-types` 6.10.0 with "Could not
find `protoc`". SP1's install page lists `protoc` as a requirement. It was added inside the checkout:

```
$ scripts/install-protoc.sh
installed: .tools/protoc-29.4 (libprotoc 29.4)
$ du -sh .tools/protoc-29.4
8.4M	.tools/protoc-29.4
$ for a in osx-aarch_64 osx-x86_64 linux-x86_64 linux-aarch_64; do printf '%s ' "$a"; curl -sIL --max-time 30 "https://github.com/protocolbuffers/protobuf/releases/download/v29.4/protoc-29.4-$a.zip" | grep -i '^content-length' | tail -1; done
osx-aarch_64 content-length: 2290923
osx-x86_64 content-length: 2382240
linux-x86_64 content-length: 3288836
linux-aarch_64 content-length: 3256817
```

The last command lists the size in bytes of the archive that the script downloads on each platform it
knows. The time and the disk space that building the spike takes are recorded in section 6.

## 3. What the exit test checks

`scripts/m0-exit-test.sh` runs the measurements and stops with a non-zero exit code if any value the guest
commits differs from the value computed natively: the input length, the byte sum, the SHA-256 digest (the
host uses the unpatched `sha2` crate), the verdict on an honest and on a wrong hint, and the result of each
field loop (the host uses 128-bit remainders).

## 4. The exit test

```
$ scripts/m0-exit-test.sh

## Machine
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

## Tool versions
$ rustc --version
rustc 1.99.0 (b940084d7 2026-09-28)
$ cargo --version
cargo 1.99.0 (5f94df478 2026-08-27)
$ cargo prove --version
cargo-prove sp1 (d83ed91 2026-10-23T15:22:23.918277000Z)
$ rustc +succinct --version
rustc 1.96.0-dev
$ <repo>/.tools/protoc-29.4/bin/protoc --version
libprotoc 29.4
$ python3 --version
Python 3.14.7

## Build host and guests
$ (cd spike/m0 && cargo build --release)
warning: m0-host@0.1.0: rustc +succinct --version: "rustc 1.96.0-dev\n"
warning: m0-host@0.1.0: m0-guest built at 2026-11-21 17:23:30
    Finished `release` profile [optimized] target(s) in 0.15s

## Trivial guest: start-up only
$ <repo>/spike/m0/target/release/m0 io none 0
syscalls: SHA_EXTEND 1 SHA_COMPRESS 1 (precompile calls; zero means software hashing)
opcodes: ADDI 238, SD 170, OR 96, BLTU 95, AND 85, SLL 82, SRL 71, LD 54
RESULT io mode=none bytes=0 cycles=1112 gas=3191 wall_s=0.005 cycles_per_s=2.210e5 peak_rss_mb=60 checks_passed=0

## 100 MB input: read only, read and sum, read and hash, read, sum and hash (gas estimation on)
$ <repo>/spike/m0/target/release/m0 io read 100000000
check: length equals native: 100000000 bytes
syscalls: SHA_EXTEND 1 SHA_COMPRESS 1 (precompile calls; zero means software hashing)
opcodes: ADDI 265, SD 178, BLTU 100, OR 97, AND 94, SLL 84, SRL 72, LD 63
RESULT io mode=read bytes=100000000 cycles=1208 gas=3267 wall_s=0.095 cycles_per_s=1.278e4 peak_rss_mb=656 checks_passed=1
           656244736  maximum resident set size
           539886528  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io sum 100000000
check: length equals native: 100000000 bytes
check: byte sum equals native: 12749159508
syscalls: SHA_EXTEND 1 SHA_COMPRESS 1 (precompile calls; zero means software hashing)
opcodes: ADDI 100000283, ADD 100000030, BNE 100000027, LBU 100000007, SD 185, AND 100, BLTU 100, OR 97
RESULT io mode=sum bytes=100000000 cycles=400001273 gas=429193487 wall_s=5.394 cycles_per_s=7.416e7 peak_rss_mb=2258 checks_passed=2
          2258010112  maximum resident set size
          2040973376  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io hash 100000000
check: length equals native: 100000000 bytes
check: sha256 equals native: dbeb92f70cee3f1cf7662738e9a393720291af458f5fcb314b1fa1b476ac5bef
syscalls: SHA_EXTEND 1562502 SHA_COMPRESS 1562502 (precompile calls; zero means software hashing)
opcodes: OR 75000181, AND 62500190, SRL 62500124, SD 37500412, SLL 37500148, LD 12500125, LWU 12500040, SRLW 12500036
RESULT io mode=hash bytes=100000000 cycles=340627428 gas=1268524322 wall_s=5.586 cycles_per_s=6.098e7 peak_rss_mb=5595 checks_passed=2
          5595283456  maximum resident set size
          5383852568  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io both 100000000
check: length equals native: 100000000 bytes
check: byte sum equals native: 12749159508
check: sha256 equals native: dbeb92f70cee3f1cf7662738e9a393720291af458f5fcb314b1fa1b476ac5bef
syscalls: SHA_EXTEND 1562502 SHA_COMPRESS 1562502 (precompile calls; zero means software hashing)
opcodes: ADDI 110938056, BNE 101562558, ADD 100000046, LBU 100000009, OR 75000180, AND 62500193, SRL 62500124, SD 37500418
RESULT io mode=both bytes=100000000 cycles=740627505 gas=1691151270 wall_s=7.274 cycles_per_s=1.018e8 peak_rss_mb=8400 checks_passed=3
          8400191488  maximum resident set size
          8188107256  peak memory footprint

## The same with gas estimation off (bare executor; no cycle count is reported in this mode)
$ <repo>/spike/m0/target/release/m0 io read 100000000 --no-gas
check: length equals native: 100000000 bytes
RESULT io mode=read bytes=100000000 gas=off wall_s=0.082 peak_rss_mb=653 checks_passed=1
           653393920  maximum resident set size
           539558776  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io sum 100000000 --no-gas
check: length equals native: 100000000 bytes
check: byte sum equals native: 12749159508
RESULT io mode=sum bytes=100000000 gas=off wall_s=1.694 peak_rss_mb=654 checks_passed=2
           654016512  maximum resident set size
           540214184  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io hash 100000000 --no-gas
check: length equals native: 100000000 bytes
check: sha256 equals native: dbeb92f70cee3f1cf7662738e9a393720291af458f5fcb314b1fa1b476ac5bef
RESULT io mode=hash bytes=100000000 gas=off wall_s=3.872 peak_rss_mb=654 checks_passed=2
           654065664  maximum resident set size
           539820944  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io both 100000000 --no-gas
check: length equals native: 100000000 bytes
check: byte sum equals native: 12749159508
check: sha256 equals native: dbeb92f70cee3f1cf7662738e9a393720291af458f5fcb314b1fa1b476ac5bef
RESULT io mode=both bytes=100000000 gas=off wall_s=5.627 peak_rss_mb=654 checks_passed=3
           654393344  maximum resident set size
           539853736  peak memory footprint

## Hint: an honest hint is accepted, a wrong one is rejected
$ <repo>/spike/m0/target/release/m0 hint
host: a=1000000007 b=12345 hint=(q=81004, r=5627) honest=true
guest: accepted, committed (a, b, q, r) = (1000000007, 12345, 81004, 5627)
RESULT hint honest=true exit_code=0 cycles=1522
$ <repo>/spike/m0/target/release/m0 hint --bad
stderr: 
stderr: thread '<unnamed>' (1) panicked at src/bin/hint.rs:17:5:
stderr: hint rejected
stderr: stack backtrace:
stderr: note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.
stderr: hint rejected
host: a=1000000007 b=12345 hint=(q=81005, r=5627) honest=false
guest: rejected the hint, exit code 1
RESULT hint honest=false exit_code=1 cycles=3966

## Field 2^61 - 1: cycles per multiply-accumulate over 1000000 products
$ <repo>/spike/m0/target/release/m0 field 1000000
ff_each: field x field, product and accumulator reduced every step
  check: result equals native: [999552033437682508]
  instructions per multiply-accumulate by opcode: ADD 4.00, ADDI 2.00, SLL 2.00, SRL 2.00, AND 2.00, LD 2.00, SLTU 2.00, SUB 2.00, BNE 1.00, MUL 1.00, MULHU 1.00, OR 1.00
RESULT field loop=ff_each n=1000000 cycles_n=22001464 cycles_0=1457 cycles_per_mac=22.000 gas_n=40993177 gas_0=3553 gas_per_mac=40.990
ff_lazy: field x field, u128 accumulator, one reduction per 32 products
  check: result equals native: [999552033437682508]
  instructions per multiply-accumulate by opcode: ADD 3.09, LD 2.00, SLTU 1.03, MUL 1.00, MULHU 1.00, AND 0.16, SRL 0.09, ADDI 0.06, SUB 0.06, BNE 0.03, OR 0.03, SLL 0.03
RESULT field loop=ff_lazy n=1000000 cycles_n=8595258 cycles_0=1499 cycles_per_mac=8.594 gas_n=28287007 gas_0=3588 gas_per_mac=28.283
i8f_each: int8 x field, int8 mapped into the field, reduced every step
  check: result equals native: [2126292009310575605]
  instructions per multiply-accumulate by opcode: ADD 5.00, AND 4.00, ADDI 2.00, SLTU 2.00, SUB 2.00, SLL 1.00, SRL 1.00, BNE 1.00, LB 1.00, LD 1.00, MUL 1.00, MULHU 1.00, OR 1.00, SRA 1.00
RESULT field loop=i8f_each n=1000000 cycles_n=24001465 cycles_0=1457 cycles_per_mac=24.000 gas_n=33295543 gas_0=3553 gas_per_mac=33.292
i8f_lazy: int8 x field, i128 accumulator, one reduction at the end
  check: result equals native: [2126292009310575605]
  instructions per multiply-accumulate by opcode: ADD 3.00, ADDI 2.00, SLTU 1.00, BNE 1.00, LB 1.00, LD 1.00, MUL 1.00, MULH 1.00
RESULT field loop=i8f_lazy n=1000000 cycles_n=11001489 cycles_0=1475 cycles_per_mac=11.000 gas_n=21080851 gas_0=3568 gas_per_mac=21.077
i32f_each: int32 x field, int32 mapped into the field, reduced every step
  check: result equals native: [1755841811142093648]
  instructions per multiply-accumulate by opcode: ADD 5.00, AND 4.00, ADDI 2.00, SLTU 2.00, SUB 2.00, SLL 1.00, SRL 1.00, BNE 1.00, LD 1.00, LW 1.00, MUL 1.00, MULHU 1.00, OR 1.00, SRA 1.00
RESULT field loop=i32f_each n=1000000 cycles_n=24001464 cycles_0=1456 cycles_per_mac=24.000 gas_n=37066485 gas_0=3552 gas_per_mac=37.063
i32f_lazy: int32 x field, i128 accumulator, one reduction at the end
  check: result equals native: [1755841811142093648]
  instructions per multiply-accumulate by opcode: ADD 3.00, ADDI 2.00, BNE 1.00, LD 1.00, LW 1.00, MUL 1.00, MULH 1.00, SLTU 1.00
RESULT field loop=i32f_lazy n=1000000 cycles_n=11001480 cycles_0=1473 cycles_per_mac=11.000 gas_n=24851788 gas_0=3567 gas_per_mac=24.848
i8f2_lazy: int8 x two field elements in one pass (two challenge vectors), two i128 accumulators
  check: result equals native: [2126292009310575605, 1739607159762073965]
  instructions per multiply-accumulate by opcode: ADD 6.00, ADDI 3.00, SLTU 2.00, LD 2.00, MUL 2.00, MULH 2.00, BNE 1.00, LB 1.00
RESULT field loop=i8f2_lazy n=1000000 cycles_n=19001582 cycles_0=1560 cycles_per_mac=19.000 gas_n=38468393 gas_0=3635 gas_per_mac=38.465

## Derived figures, computed from the RESULT lines above
$ python3 -I model/m0_sp1.py <log of this run>
== 100 MB input (100,000,000 bytes = 12,500,000 words), SP1 6.10.0 executor
  start-up only (measured): 1,112 cycles, 3,191 PGU
  read only: 1,208 cycles, 3,267 PGU, 0.10 s, peak resident memory 656 MB (measured)
      reading costs 96 cycles and 76 PGU at any size: one HINT_LEN and one HINT_READ syscall (derived: difference from start-up)
  read and sum: 400,001,273 cycles, 429,193,487 PGU, 5.39 s, peak resident memory 2,258 MB (measured)
      above start-up: 4.000 cycles and 4.292 PGU per byte (1.07 PGU per cycle) (derived)
  read and SHA-256: 340,627,428 cycles, 1,268,524,322 PGU, 5.59 s, peak resident memory 5,595 MB (measured)
      above start-up: 3.406 cycles and 12.685 PGU per byte (3.72 PGU per cycle) (derived)
  read, sum and SHA-256: 740,627,505 cycles, 1,691,151,270 PGU, 7.27 s, peak resident memory 8,400 MB (measured)
      above start-up: 7.406 cycles and 16.911 PGU per byte (2.28 PGU per cycle) (derived)
  SHA-256: 1,562,501 blocks; 218.0 cycles and 811.9 PGU per 64-byte block (derived)
== memory rows that the reported gas leaves out (derived)
  per input word: 1 initialise row and 1 finalise row of 30 columns, each with 1 Global row of 241 columns = 542 cells, 494 constraints, 11.10 PGU by SP1's formula (1.387 per byte)
  100 MB: 25,000,000 memory rows and 25,000,000 Global rows = 6.775e+09 cells = 16.8 shards of 402,653,184 cells = 1.387e+08 PGU-equivalent
      against the reported gas of 'read' (3,267 PGU): 4.25e+04 times, so the full figure would be 1.387e+08 PGU-equivalent
      against the reported gas of 'sum' (429,193,487 PGU): 0.323 times, so the full figure would be 5.679e+08 PGU-equivalent
      against the reported gas of 'hash' (1,268,524,322 PGU): 0.109 times, so the full figure would be 1.407e+09 PGU-equivalent
      against the reported gas of 'both' (1,691,151,270 PGU): 0.082 times, so the full figure would be 1.830e+09 PGU-equivalent
  already in the reported gas: 502 cells = 10.17 PGU per word first touched in a shard (1 MemoryLocal row and 2 Global rows)
== executor throughput on this machine, one run each
  sum: 7.42e+07 cycles/s with gas estimation (measured: the run's own cycles_per_s); 2.36e+08 without (derived: the same cycle count over the wall time of the run without)
  hash: 6.10e+07 cycles/s with gas estimation (measured: the run's own cycles_per_s); 8.80e+07 without (derived: the same cycle count over the wall time of the run without)
  both: 1.02e+08 cycles/s with gas estimation (measured: the run's own cycles_per_s); 1.32e+08 without (derived: the same cycle count over the wall time of the run without)
  range: 6.1e+07 to 1.0e+08 cycles/s with gas estimation (measured), 8.8e+07 to 2.4e+08 without (derived)
  slowest rate with gas estimation: 6.10e+07 cycles/s; a two-hour run at that rate is 4.4e+11 cycles (derived)
      design 2, GPT-2, 10 instr/value (estimate): 1.28e+10 cycles -> 3 minutes in the executor (projected)
      design 2, GPT-2, 40 instr/value (estimate): 2.60e+10 cycles -> 7 minutes in the executor (projected)
      design 1, GPT-2, full request (estimate): 5.67e+11 cycles -> 155 minutes in the executor (projected)
== Q3: reading and hashing inputs, projected from the per-byte rates derived above
  GPT-2 hints, int32: 0.783 GB -> 2.67e+09 cycles, 9.93e+09 PGU to read and hash, plus 1.09e+09 PGU-equivalent of initialise and finalise rows; designs.py assumes 1.0e+09 cycles
  GPT-2 weights, int8: 0.124 GB -> 4.23e+08 cycles, 1.58e+09 PGU to read and hash, plus 1.72e+08 PGU-equivalent of initialise and finalise rows
  Llama 3.1 8B hints, int32: 8.586 GB -> 2.92e+10 cycles, 1.09e+11 PGU to read and hash, plus 1.19e+10 PGU-equivalent of initialise and finalise rows; designs.py assumes 1.5e+10 cycles
  GPT-2 design 2 at 10 instr/value, with the hints at 2.67e+09 cycles instead of the 1.0e+09 assumed: 1.28e+10 -> 1.44e+10 cycles, +13% (projected; designs.py is unchanged)
  GPT-2 design 2 at 40 instr/value, with the hints at 2.67e+09 cycles instead of the 1.0e+09 assumed: 2.60e+10 -> 2.77e+10 cycles, +6% (projected; designs.py is unchanged)
  PGU per cycle of the loops in this run (derived): sum loop 1.07; field loops without their first-touch memory rows 0.87 to 0.94; all together 0.87 to 1.07
  GPT-2 design 2 at 10 instr/value, if every other cycle costs 1 PGU (assumption): 2.45e+10 PGU-equivalent, of which hints 45% and weights 7% (projected); in the cycle estimate the hints are 8%
  GPT-2 design 2 at 40 instr/value, if every other cycle costs 1 PGU (assumption): 3.78e+10 PGU-equivalent, of which hints 29% and weights 5% (projected); in the cycle estimate the hints are 4%
== Q2: one multiply-accumulate in the field 2^61 - 1, one million products
  ff_each: 22.00 cycles (measured), 40.99 PGU (measured), of which 2.000 fresh words x 10.17 PGU are first-touch memory rows (50%); 20.65 PGU without them, 0.94 per cycle (derived)
  ff_lazy: 8.59 cycles (measured), 28.28 PGU (measured), of which 2.000 fresh words x 10.17 PGU are first-touch memory rows (72%); 7.95 PGU without them, 0.92 per cycle (derived)
  i8f_each: 24.00 cycles (measured), 33.29 PGU (measured), of which 1.125 fresh words x 10.17 PGU are first-touch memory rows (34%); 21.85 PGU without them, 0.91 per cycle (derived)
  i8f_lazy: 11.00 cycles (measured), 21.08 PGU (measured), of which 1.125 fresh words x 10.17 PGU are first-touch memory rows (54%); 9.64 PGU without them, 0.88 per cycle (derived)
  i32f_each: 24.00 cycles (measured), 37.06 PGU (measured), of which 1.500 fresh words x 10.17 PGU are first-touch memory rows (41%); 21.81 PGU without them, 0.91 per cycle (derived)
  i32f_lazy: 11.00 cycles (measured), 24.85 PGU (measured), of which 1.500 fresh words x 10.17 PGU are first-touch memory rows (61%); 9.60 PGU without them, 0.87 per cycle (derived)
  i8f2_lazy: 19.00 cycles (measured), 38.47 PGU (measured), of which 2.125 fresh words x 10.17 PGU are first-touch memory rows (56%); 16.86 PGU without them, 0.89 per cycle (derived)
  first-touch memory rows are 34% to 72% of the reported PGU of these loops (derived)
  the pair of products a two-challenge check needs: 19.00 cycles in the lazy loop i8f2_lazy (measured); reduced at every step it would be 2 x 24.00 = 48.00 (derived)
  the loop's own ADDI and BNE, summed from the per-opcode lines (derived): i8f_lazy 3.00 of 11.00 cycles, i32f_lazy 3.00 of 11.00 cycles, i8f2_lazy 4.00 of 19.00 cycles, ff_lazy 0.09 of 8.59 cycles
  designs.py assumes 15 instructions per multiply-accumulate of the check; the spike's two-challenge loop takes 19.0
      sensitivity, GPT-2 design 2 at 10 instr/value: 1.28e+10 cycles at 15, 1.47e+10 at 19 (projected; designs.py is unchanged)
      sensitivity, GPT-2 design 2 at 40 instr/value: 2.60e+10 cycles at 15, 2.79e+10 at 19 (projected; designs.py is unchanged)
== wall time and peak memory of every io run in this transcript (measured; 1 GB = 10^9 bytes)
  none, 0 bytes, gas estimation on: 0.005 s, 0.06 GB resident
  read, 100,000,000 bytes, gas estimation on: 0.095 s, 0.66 GB resident, 0.54 GB footprint
  sum, 100,000,000 bytes, gas estimation on: 5.394 s, 2.26 GB resident, 2.04 GB footprint
  hash, 100,000,000 bytes, gas estimation on: 5.586 s, 5.60 GB resident, 5.38 GB footprint
  both, 100,000,000 bytes, gas estimation on: 7.274 s, 8.40 GB resident, 8.19 GB footprint
  read, 100,000,000 bytes, gas estimation off: 0.082 s, 0.65 GB resident, 0.54 GB footprint
  sum, 100,000,000 bytes, gas estimation off: 1.694 s, 0.65 GB resident, 0.54 GB footprint
  hash, 100,000,000 bytes, gas estimation off: 3.872 s, 0.65 GB resident, 0.54 GB footprint
  both, 100,000,000 bytes, gas estimation off: 5.627 s, 0.65 GB resident, 0.54 GB footprint
== cases run more than once in this transcript: range over the runs (derived)
  no case was run more than once
  largest footprint of any run: 8.19 GB (both, 100,000,000 bytes, gas estimation on)
  largest footprint of a 100,000,000-byte run with SP1's default gas workers: 8.19 GB (both, 100,000,000 bytes, gas estimation on)
  with gas estimation off, over 4 runs: resident 0.65 to 0.65 GB, footprint 0.54 to 0.54 GB
== peak memory footprint against input size, gas estimation on, first run of each case (derived)
  read: 100 MB -> 0.54 GB, 5.4 times the input
  sum: 100 MB -> 2.04 GB

wall time of this script: 36 s

M0 EXIT TEST PASSED
```

## 5. What the figures say

All from section 4. The measured figures are in its `RESULT` and memory lines; the derived ones are the
output of `model/m0_sp1.py` at the end of it.

| Run on 100,000,000 bytes (all measured) | Cycles | PGU reported | Wall, gas on | Wall, gas off | Peak memory, gas on (resident / footprint) |
|---|---|---|---|---|---|
| start-up only, no input | 1,112 | 3,191 | 0.005 s | | 0.06 GB resident |
| read only | 1,208 | 3,267 | 0.095 s | 0.082 s | 0.66 GB / 0.54 GB |
| read and sum | 400,001,273 | 429,193,487 | 5.394 s | 1.694 s | 2.26 GB / 2.04 GB |
| read and SHA-256 | 340,627,428 | 1,268,524,322 | 5.586 s | 3.872 s | 5.60 GB / 5.38 GB |
| read, sum and SHA-256 | 740,627,505 | 1,691,151,270 | 7.274 s | 5.627 s | 8.40 GB / 8.19 GB |

With gas estimation off the peak is 0.65 GB resident and 0.54 GB footprint in every mode (measured).

- Reading is free in cycles: 96 cycles at any size (derived: the read-only run minus the start-up run).
  Its cost is in memory rows, below.
- Summing: 4.000 cycles and 4.292 PGU per byte (derived). The opcode line of that run shows the loop:
  `lbu, add, addi, bne`, each executed once per byte; the compiler did not unroll it.
- SHA-256 through the precompiles: 3.406 cycles and 12.685 PGU per byte; 218.0 cycles and 811.9 PGU per
  64-byte block (derived). `SHA_EXTEND` and `SHA_COMPRESS` were each called 1,562,502 times (measured):
  the 1,562,501 blocks of the padded message, and one more for the hash of the public values that every
  SP1 program makes at exit, which the start-up run shows on its own.
- Executor throughput: 6.1 x 10^7 to 1.0 x 10^8 cycles per second with gas estimation on (measured);
  8.8 x 10^7 to 2.4 x 10^8 with it off (derived, because a run with it off reports no cycle count: the
  count of the run with it on is divided by the wall time of the run with it off).
- Not in the reported PGU: one initialise and one finalise row per input word, each with a `Global` row.
  For 100 MB that is 6.775 x 10^9 trace cells, 16.8 full shards, or 1.387 x 10^8 PGU by SP1's own formula
  (derived). The read-only run reports 3,267 PGU (measured).

| Field loop, one million products | Cycles per product (measured) | PGU per product (measured) | PGU without first-touch memory rows (derived) |
|---|---|---|---|
| field x field, reduced every step | 22.00 | 40.99 | 20.65 |
| field x field, lazy (one reduction per 32 products) | 8.59 | 28.28 | 7.95 |
| int8 x field, reduced every step | 24.00 | 33.29 | 21.85 |
| int8 x field, lazy | 11.00 | 21.08 | 9.64 |
| int32 x field, reduced every step | 24.00 | 37.06 | 21.81 |
| int32 x field, lazy | 11.00 | 24.85 | 9.60 |
| int8 x two field elements, lazy (two challenge vectors) | 19.00 | 38.47 | 16.86 |

The per-opcode lines in section 4 say exactly what each product executes. For the lazy int8 loop:
`lb, ld, mul, mulh, add, add, add, sltu` and the loop's `addi, addi, bne`. In this spike every operand is
read once from a fresh buffer, and the first-touch cost of those words is 34 % to 72 % of the reported
PGU of a loop (derived); the last column removes it.

## 6. The whole test suite, from a fresh clone

Four runs of `scripts/test-all.sh`. Three were made one after the other in a fresh clone, each under
`/usr/bin/time -l`: the first compiles everything, the second finds everything built, the third is
`--quick`. The fourth is the first run in a second fresh clone, made after the documents had been
corrected. The output is trimmed to the step headings, Cargo's `Finished` lines, the test names, the
result lines of the test binaries that hold tests, the scripts' own wall-time lines and two lines of
`/usr/bin/time`. Of the exit test that runs as step 5, the io runs are kept (command, `RESULT` line, memory
lines), because section 8 counts them among the recorded runs; the rest of its output is as in section 4.
Cargo's `Compiling` lines and the empty test binaries are left out.

```
$ git clone -q <the working copy of this repository> clean
$ cd clean
$ scripts/install-protoc.sh
installed: .tools/protoc-29.4 (libprotoc 29.4)
$ /usr/bin/time -l scripts/test-all.sh
=== 1/5 cost model scripts run (model/model.py, model/designs.py, model/m0_sp1.py)
ok
=== 2/5 packed kernel equals the plain loop (model/kernels)
    Finished `release` profile [optimized] target(s) in 0.48s
test tests::packed_matches_plain ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 3/5 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
    Finished `release` profile [optimized] target(s) in 0.44s
test tests::embed_matches_euclidean_remainder ... ok
test tests::splitmix_is_the_published_generator ... ok
test tests::ff_loops_match_reference ... ok
test tests::i8f2_loop_matches_two_single_loops ... ok
test tests::i32f_loops_match_reference ... ok
test tests::i8f_loops_match_reference ... ok
test tests::mul_and_add_match_remainder ... ok
test tests::reduce_u128_matches_remainder ... ok
test tests::reduce_i128_matches_euclidean_remainder ... ok
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 4/5 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
    Finished `release` profile [optimized] target(s) in 49.91s
test reading_costs_the_same_cycles_at_any_size ... ok
test hint_guest_accepts_an_honest_hint_and_rejects_a_wrong_one ... ok
test field_loops_match_native ... ok
test hashing_uses_the_sha256_precompiles ... ok
test a_changed_input_byte_changes_the_committed_values ... ok
test io_guest_matches_native_in_every_mode ... ok
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.81s
=== 5/5 full-size M0 exit test (scripts/m0-exit-test.sh)
[of the exit test's output only the io runs are kept: command, RESULT line, memory lines]
$ <repo>/spike/m0/target/release/m0 io none 0
RESULT io mode=none bytes=0 cycles=1112 gas=3191 wall_s=0.005 cycles_per_s=2.070e5 peak_rss_mb=60 checks_passed=0
$ <repo>/spike/m0/target/release/m0 io read 100000000
RESULT io mode=read bytes=100000000 cycles=1208 gas=3267 wall_s=0.084 cycles_per_s=1.442e4 peak_rss_mb=656 checks_passed=1
           656211968  maximum resident set size
           539919368  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io sum 100000000
RESULT io mode=sum bytes=100000000 cycles=400001273 gas=429193487 wall_s=5.547 cycles_per_s=7.212e7 peak_rss_mb=2256 checks_passed=2
          2255831040  maximum resident set size
          2040514624  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io hash 100000000
RESULT io mode=hash bytes=100000000 cycles=340627428 gas=1268524322 wall_s=5.775 cycles_per_s=5.898e7 peak_rss_mb=5623 checks_passed=2
          5623005184  maximum resident set size
          5409509864  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io both 100000000
RESULT io mode=both bytes=100000000 cycles=740627505 gas=1691151270 wall_s=7.950 cycles_per_s=9.316e7 peak_rss_mb=7489 checks_passed=3
          7488978944  maximum resident set size
          8390515312  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io read 100000000 --no-gas
RESULT io mode=read bytes=100000000 gas=off wall_s=0.083 peak_rss_mb=654 checks_passed=1
           653574144  maximum resident set size
           539771816  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io sum 100000000 --no-gas
RESULT io mode=sum bytes=100000000 gas=off wall_s=1.700 peak_rss_mb=654 checks_passed=2
           654426112  maximum resident set size
           540672984  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io hash 100000000 --no-gas
RESULT io mode=hash bytes=100000000 gas=off wall_s=3.967 peak_rss_mb=654 checks_passed=2
           654376960  maximum resident set size
           539886504  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io both 100000000 --no-gas
RESULT io mode=both bytes=100000000 gas=off wall_s=5.515 peak_rss_mb=655 checks_passed=3
           655048704  maximum resident set size
           540640216  peak memory footprint
wall time of this script: 36 s
M0 EXIT TEST PASSED
wall time of this script: 89 s
ALL TESTS PASSED
       89.16 real       599.89 user        40.40 sys
          7488978944  maximum resident set size
$ du -shc spike/m0/target spike/m0/guest/target
1.4G	spike/m0/target
188M	spike/m0/guest/target
1.6G	total
$ /usr/bin/time -l scripts/test-all.sh
=== 1/5 cost model scripts run (model/model.py, model/designs.py, model/m0_sp1.py)
ok
=== 2/5 packed kernel equals the plain loop (model/kernels)
    Finished `release` profile [optimized] target(s) in 0.03s
test tests::packed_matches_plain ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 3/5 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
    Finished `release` profile [optimized] target(s) in 0.10s
test tests::embed_matches_euclidean_remainder ... ok
test tests::splitmix_is_the_published_generator ... ok
test tests::mul_and_add_match_remainder ... ok
test tests::ff_loops_match_reference ... ok
test tests::i8f_loops_match_reference ... ok
test tests::i8f2_loop_matches_two_single_loops ... ok
test tests::i32f_loops_match_reference ... ok
test tests::reduce_u128_matches_remainder ... ok
test tests::reduce_i128_matches_euclidean_remainder ... ok
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 4/5 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
    Finished `release` profile [optimized] target(s) in 0.42s
test hint_guest_accepts_an_honest_hint_and_rejects_a_wrong_one ... ok
test reading_costs_the_same_cycles_at_any_size ... ok
test field_loops_match_native ... ok
test hashing_uses_the_sha256_precompiles ... ok
test a_changed_input_byte_changes_the_committed_values ... ok
test io_guest_matches_native_in_every_mode ... ok
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.68s
=== 5/5 full-size M0 exit test (scripts/m0-exit-test.sh)
[of the exit test's output only the io runs are kept: command, RESULT line, memory lines]
$ <repo>/spike/m0/target/release/m0 io none 0
RESULT io mode=none bytes=0 cycles=1112 gas=3191 wall_s=0.005 cycles_per_s=2.185e5 peak_rss_mb=60 checks_passed=0
$ <repo>/spike/m0/target/release/m0 io read 100000000
RESULT io mode=read bytes=100000000 cycles=1208 gas=3267 wall_s=0.086 cycles_per_s=1.397e4 peak_rss_mb=656 checks_passed=1
           656621568  maximum resident set size
           539935704  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io sum 100000000
RESULT io mode=sum bytes=100000000 cycles=400001273 gas=429193487 wall_s=5.413 cycles_per_s=7.390e7 peak_rss_mb=2257 checks_passed=2
          2256748544  maximum resident set size
          2041219160  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io hash 100000000
RESULT io mode=hash bytes=100000000 cycles=340627428 gas=1268524322 wall_s=5.605 cycles_per_s=6.077e7 peak_rss_mb=5601 checks_passed=2
          5601492992  maximum resident set size
          5387981336  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io both 100000000
RESULT io mode=both bytes=100000000 cycles=740627505 gas=1691151270 wall_s=7.511 cycles_per_s=9.860e7 peak_rss_mb=8329 checks_passed=3
          8329494528  maximum resident set size
          8271829544  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io read 100000000 --no-gas
RESULT io mode=read bytes=100000000 gas=off wall_s=0.081 peak_rss_mb=654 checks_passed=1
           654131200  maximum resident set size
           540378072  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io sum 100000000 --no-gas
RESULT io mode=sum bytes=100000000 gas=off wall_s=1.695 peak_rss_mb=653 checks_passed=2
           653377536  maximum resident set size
           539575208  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io hash 100000000 --no-gas
RESULT io mode=hash bytes=100000000 gas=off wall_s=3.911 peak_rss_mb=656 checks_passed=2
           655523840  maximum resident set size
           541164504  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io both 100000000 --no-gas
RESULT io mode=both bytes=100000000 gas=off wall_s=5.493 peak_rss_mb=654 checks_passed=3
           654098432  maximum resident set size
           539870168  peak memory footprint
wall time of this script: 35 s
M0 EXIT TEST PASSED
wall time of this script: 37 s
ALL TESTS PASSED
       37.47 real        49.24 user         3.09 sys
          8329494528  maximum resident set size
$ /usr/bin/time -l scripts/test-all.sh --quick
=== 1/5 cost model scripts run (model/model.py, model/designs.py, model/m0_sp1.py)
ok
=== 2/5 packed kernel equals the plain loop (model/kernels)
    Finished `release` profile [optimized] target(s) in 0.03s
test tests::packed_matches_plain ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 3/5 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
    Finished `release` profile [optimized] target(s) in 0.09s
test tests::embed_matches_euclidean_remainder ... ok
test tests::ff_loops_match_reference ... ok
test tests::splitmix_is_the_published_generator ... ok
test tests::i32f_loops_match_reference ... ok
test tests::i8f_loops_match_reference ... ok
test tests::i8f2_loop_matches_two_single_loops ... ok
test tests::mul_and_add_match_remainder ... ok
test tests::reduce_u128_matches_remainder ... ok
test tests::reduce_i128_matches_euclidean_remainder ... ok
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 4/5 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
    Finished `release` profile [optimized] target(s) in 0.41s
test hint_guest_accepts_an_honest_hint_and_rejects_a_wrong_one ... ok
test reading_costs_the_same_cycles_at_any_size ... ok
test field_loops_match_native ... ok
test hashing_uses_the_sha256_precompiles ... ok
test io_guest_matches_native_in_every_mode ... ok
test a_changed_input_byte_changes_the_committed_values ... ok
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.71s
=== 5/5 full-size M0 exit test: skipped (--quick)
wall time of this script: 2 s
ALL TESTS PASSED
        1.92 real         3.00 user         0.53 sys
           822116352  maximum resident set size
```

The fourth run, in a second fresh clone (without `/usr/bin/time`):

```
$ git clone -q <the working copy of this repository> clean2
$ cd clean2
$ scripts/install-protoc.sh
installed: .tools/protoc-29.4 (libprotoc 29.4)
$ scripts/test-all.sh
=== 1/5 cost model scripts run (model/model.py, model/designs.py, model/m0_sp1.py)
ok
=== 2/5 packed kernel equals the plain loop (model/kernels)
    Finished `release` profile [optimized] target(s) in 0.60s
test tests::packed_matches_plain ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 3/5 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
    Finished `release` profile [optimized] target(s) in 0.45s
test tests::embed_matches_euclidean_remainder ... ok
test tests::ff_loops_match_reference ... ok
test tests::i8f2_loop_matches_two_single_loops ... ok
test tests::i8f_loops_match_reference ... ok
test tests::i32f_loops_match_reference ... ok
test tests::mul_and_add_match_remainder ... ok
test tests::splitmix_is_the_published_generator ... ok
test tests::reduce_u128_matches_remainder ... ok
test tests::reduce_i128_matches_euclidean_remainder ... ok
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
=== 4/5 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
    Finished `release` profile [optimized] target(s) in 1m 02s
test reading_costs_the_same_cycles_at_any_size ... ok
test hint_guest_accepts_an_honest_hint_and_rejects_a_wrong_one ... ok
test field_loops_match_native ... ok
test hashing_uses_the_sha256_precompiles ... ok
test a_changed_input_byte_changes_the_committed_values ... ok
test io_guest_matches_native_in_every_mode ... ok
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.67s
=== 5/5 full-size M0 exit test (scripts/m0-exit-test.sh)
[of the exit test's output only the io runs are kept: command, RESULT line, memory lines]
$ <repo>/spike/m0/target/release/m0 io none 0
RESULT io mode=none bytes=0 cycles=1112 gas=3191 wall_s=0.005 cycles_per_s=2.074e5 peak_rss_mb=61 checks_passed=0
$ <repo>/spike/m0/target/release/m0 io read 100000000
RESULT io mode=read bytes=100000000 cycles=1208 gas=3267 wall_s=0.087 cycles_per_s=1.396e4 peak_rss_mb=656 checks_passed=1
           656261120  maximum resident set size
           539919296  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io sum 100000000
RESULT io mode=sum bytes=100000000 cycles=400001273 gas=429193487 wall_s=5.521 cycles_per_s=7.245e7 peak_rss_mb=2258 checks_passed=2
          2258436096  maximum resident set size
          2041022552  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io hash 100000000
RESULT io mode=hash bytes=100000000 cycles=340627428 gas=1268524322 wall_s=5.737 cycles_per_s=5.937e7 peak_rss_mb=5663 checks_passed=2
          5662572544  maximum resident set size
          5449060888  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io both 100000000
RESULT io mode=both bytes=100000000 cycles=740627505 gas=1691151270 wall_s=8.439 cycles_per_s=8.776e7 peak_rss_mb=6911 checks_passed=3
          6910885888  maximum resident set size
          9238830280  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io read 100000000 --no-gas
RESULT io mode=read bytes=100000000 gas=off wall_s=0.078 peak_rss_mb=654 checks_passed=1
           653639680  maximum resident set size
           539821016  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io sum 100000000 --no-gas
RESULT io mode=sum bytes=100000000 gas=off wall_s=1.688 peak_rss_mb=654 checks_passed=2
           653557760  maximum resident set size
           539771816  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io hash 100000000 --no-gas
RESULT io mode=hash bytes=100000000 gas=off wall_s=3.865 peak_rss_mb=654 checks_passed=2
           653934592  maximum resident set size
           539755480  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io both 100000000 --no-gas
RESULT io mode=both bytes=100000000 gas=off wall_s=5.577 peak_rss_mb=654 checks_passed=3
           654344192  maximum resident set size
           540591064  peak memory footprint
wall time of this script: 37 s
M0 EXIT TEST PASSED
wall time of this script: 104 s
ALL TESTS PASSED
```

What these runs say (all measured):

- **First run in a fresh clone:** 89 s in the first clone (89.16 s by `/usr/bin/time`) and 104 s in the
  second, by the script's own line. Cargo's `Finished` line in step 4 gives 49.91 s and 1m 02s for
  compiling the spike together with the SP1 SDK. The crates had been downloaded on this machine before,
  so no download is in these times.
- **Build output** after the first run in the first clone: 1.4G under `spike/m0/target` and 188M under
  `spike/m0/guest/target`, 1.6G in total, as `du` prints them. Git ignores both folders.
- **Once built:** 37 s (37.47 s). With `--quick`: 2 s (1.92 s).
- **Largest process:** a maximum resident set size of 7,488,978,944 bytes (7.49 GB) in the first run and
  8,329,494,528 bytes (8.33 GB) in the second. The same figures stand beside the 100 MB hash-and-sum run
  of the exit test, so that run is the largest process. With `--quick`: 822,116,352 bytes (0.82 GB). The
  fourth run was not put under `/usr/bin/time`.
- **The exit test inside the suite** is slower on its largest case than on its own: the hash-and-sum run
  took 7.950 s, 7.511 s and 8.439 s here, against 7.274 s in section 4. In the fourth run that case also
  had the largest peak footprint recorded, 9,238,830,280 bytes (9.24 GB). Section 8 has the ranges.

## 7. More runs: repeats, one gas worker, larger inputs

Not part of the exit test. `scripts/m0-extra-runs.sh` runs each 100 MB case of the exit test five more
times, runs the largest case with one gas worker, and tries larger inputs, among them a buffer a little
larger than the hints of a full GPT-2 request (0.78 GB). It runs every command under `/usr/bin/time -l`
and prints the lines that carry figures.

```
$ scripts/m0-extra-runs.sh
    Finished `release` profile [optimized] target(s) in 0.47s

## Each 100 MB case of the exit test, 5 more times, gas estimation on
$ <repo>/spike/m0/target/release/m0 io sum 100000000
RESULT io mode=sum bytes=100000000 cycles=400001273 gas=429193487 wall_s=5.421 cycles_per_s=7.378e7 peak_rss_mb=2256 checks_passed=2
          2255880192  maximum resident set size
          2040350808  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io sum 100000000
RESULT io mode=sum bytes=100000000 cycles=400001273 gas=429193487 wall_s=5.399 cycles_per_s=7.408e7 peak_rss_mb=2256 checks_passed=2
          2256207872  maximum resident set size
          2040612928  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io sum 100000000
RESULT io mode=sum bytes=100000000 cycles=400001273 gas=429193487 wall_s=5.390 cycles_per_s=7.421e7 peak_rss_mb=2258 checks_passed=2
          2258059264  maximum resident set size
          2040711208  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io sum 100000000
RESULT io mode=sum bytes=100000000 cycles=400001273 gas=429193487 wall_s=5.404 cycles_per_s=7.402e7 peak_rss_mb=2256 checks_passed=2
          2256306176  maximum resident set size
          2040662080  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io sum 100000000
RESULT io mode=sum bytes=100000000 cycles=400001273 gas=429193487 wall_s=5.426 cycles_per_s=7.372e7 peak_rss_mb=2256 checks_passed=2
          2255863808  maximum resident set size
          2040481832  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io hash 100000000
RESULT io mode=hash bytes=100000000 cycles=340627428 gas=1268524322 wall_s=5.653 cycles_per_s=6.026e7 peak_rss_mb=5562 checks_passed=2
          5561843712  maximum resident set size
          5346185704  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io hash 100000000
RESULT io mode=hash bytes=100000000 cycles=340627428 gas=1268524322 wall_s=5.559 cycles_per_s=6.127e7 peak_rss_mb=5626 checks_passed=2
          5625970688  maximum resident set size
          5412426240  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io hash 100000000
RESULT io mode=hash bytes=100000000 cycles=340627428 gas=1268524322 wall_s=5.586 cycles_per_s=6.098e7 peak_rss_mb=5609 checks_passed=2
          5609291776  maximum resident set size
          5395730968  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io hash 100000000
RESULT io mode=hash bytes=100000000 cycles=340627428 gas=1268524322 wall_s=5.644 cycles_per_s=6.035e7 peak_rss_mb=5561 checks_passed=2
          5561155584  maximum resident set size
          5347676744  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io hash 100000000
RESULT io mode=hash bytes=100000000 cycles=340627428 gas=1268524322 wall_s=5.571 cycles_per_s=6.115e7 peak_rss_mb=5594 checks_passed=2
          5594300416  maximum resident set size
          5380723152  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io both 100000000
RESULT io mode=both bytes=100000000 cycles=740627505 gas=1691151270 wall_s=7.374 cycles_per_s=1.004e8 peak_rss_mb=8421 checks_passed=3
          8420900864  maximum resident set size
          8208751096  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io both 100000000
RESULT io mode=both bytes=100000000 cycles=740627505 gas=1691151270 wall_s=7.350 cycles_per_s=1.008e8 peak_rss_mb=8390 checks_passed=3
          8389574656  maximum resident set size
          8177424864  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io both 100000000
RESULT io mode=both bytes=100000000 cycles=740627505 gas=1691151270 wall_s=7.383 cycles_per_s=1.003e8 peak_rss_mb=8151 checks_passed=3
          8150908928  maximum resident set size
          8104942024  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io both 100000000
RESULT io mode=both bytes=100000000 cycles=740627505 gas=1691151270 wall_s=7.306 cycles_per_s=1.014e8 peak_rss_mb=8408 checks_passed=3
          8407564288  maximum resident set size
          8195512968  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io both 100000000
RESULT io mode=both bytes=100000000 cycles=740627505 gas=1691151270 wall_s=7.397 cycles_per_s=1.001e8 peak_rss_mb=8187 checks_passed=3
          8186953728  maximum resident set size
          8146115064  peak memory footprint

## The same, gas estimation off
$ <repo>/spike/m0/target/release/m0 io sum 100000000 --no-gas
RESULT io mode=sum bytes=100000000 gas=off wall_s=1.700 peak_rss_mb=654 checks_passed=2
           653590528  maximum resident set size
           539739024  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io sum 100000000 --no-gas
RESULT io mode=sum bytes=100000000 gas=off wall_s=1.705 peak_rss_mb=654 checks_passed=2
           654229504  maximum resident set size
           540132312  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io sum 100000000 --no-gas
RESULT io mode=sum bytes=100000000 gas=off wall_s=1.700 peak_rss_mb=654 checks_passed=2
           653574144  maximum resident set size
           539739048  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io sum 100000000 --no-gas
RESULT io mode=sum bytes=100000000 gas=off wall_s=1.702 peak_rss_mb=654 checks_passed=2
           653623296  maximum resident set size
           539853784  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io sum 100000000 --no-gas
RESULT io mode=sum bytes=100000000 gas=off wall_s=1.706 peak_rss_mb=654 checks_passed=2
           653639680  maximum resident set size
           539755432  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io hash 100000000 --no-gas
RESULT io mode=hash bytes=100000000 gas=off wall_s=3.945 peak_rss_mb=653 checks_passed=2
           653049856  maximum resident set size
           539067256  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io hash 100000000 --no-gas
RESULT io mode=hash bytes=100000000 gas=off wall_s=3.927 peak_rss_mb=654 checks_passed=2
           654065664  maximum resident set size
           539788224  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io hash 100000000 --no-gas
RESULT io mode=hash bytes=100000000 gas=off wall_s=3.980 peak_rss_mb=654 checks_passed=2
           654245888  maximum resident set size
           539706328  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io hash 100000000 --no-gas
RESULT io mode=hash bytes=100000000 gas=off wall_s=3.954 peak_rss_mb=654 checks_passed=2
           653656064  maximum resident set size
           539739120  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io hash 100000000 --no-gas
RESULT io mode=hash bytes=100000000 gas=off wall_s=3.930 peak_rss_mb=654 checks_passed=2
           653885440  maximum resident set size
           539624384  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io both 100000000 --no-gas
RESULT io mode=both bytes=100000000 gas=off wall_s=5.475 peak_rss_mb=654 checks_passed=3
           654049280  maximum resident set size
           539804608  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io both 100000000 --no-gas
RESULT io mode=both bytes=100000000 gas=off wall_s=5.527 peak_rss_mb=654 checks_passed=3
           654196736  maximum resident set size
           539788272  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io both 100000000 --no-gas
RESULT io mode=both bytes=100000000 gas=off wall_s=5.685 peak_rss_mb=654 checks_passed=3
           654196736  maximum resident set size
           539837352  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io both 100000000 --no-gas
RESULT io mode=both bytes=100000000 gas=off wall_s=5.612 peak_rss_mb=655 checks_passed=3
           655065088  maximum resident set size
           540574680  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io both 100000000 --no-gas
RESULT io mode=both bytes=100000000 gas=off wall_s=5.523 peak_rss_mb=654 checks_passed=3
           653934592  maximum resident set size
           539689896  peak memory footprint

## The largest case with one gas worker and a buffer of one, instead of SP1's default of two and two
$ env SP1_WORKER_NUMBER_OF_GAS_EXECUTORS=1 SP1_WORKER_GAS_EXECUTOR_BUFFER_SIZE=1 <repo>/spike/m0/target/release/m0 io both 100000000
RESULT io mode=both bytes=100000000 cycles=740627505 gas=1691151270 wall_s=11.585 cycles_per_s=6.393e7 peak_rss_mb=7104 checks_passed=3
          7103594496  maximum resident set size
          6890853944  peak memory footprint
$ env SP1_WORKER_NUMBER_OF_GAS_EXECUTORS=1 SP1_WORKER_GAS_EXECUTOR_BUFFER_SIZE=1 <repo>/spike/m0/target/release/m0 io both 100000000
RESULT io mode=both bytes=100000000 cycles=740627505 gas=1691151270 wall_s=11.565 cycles_per_s=6.404e7 peak_rss_mb=7104 checks_passed=3
          7104233472  maximum resident set size
          6893131296  peak memory footprint
$ env SP1_WORKER_NUMBER_OF_GAS_EXECUTORS=1 SP1_WORKER_GAS_EXECUTOR_BUFFER_SIZE=1 <repo>/spike/m0/target/release/m0 io both 100000000
RESULT io mode=both bytes=100000000 cycles=740627505 gas=1691151270 wall_s=11.616 cycles_per_s=6.376e7 peak_rss_mb=7107 checks_passed=3
          7106560000  maximum resident set size
          6895933008  peak memory footprint

## Larger inputs: sum 200 MB and 400 MB, read 400 MB and 800 MB (gas estimation on)
$ <repo>/spike/m0/target/release/m0 io sum 200000000
RESULT io mode=sum bytes=200000000 cycles=800001273 gas=858384167 wall_s=7.371 cycles_per_s=1.085e8 peak_rss_mb=4261 checks_passed=2
          4261249024  maximum resident set size
          4246785552  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io sum 400000000
RESULT io mode=sum bytes=400000000 cycles=1600001273 gas=1716764562 wall_s=12.861 cycles_per_s=1.244e8 peak_rss_mb=7712 checks_passed=2
          7711703040  maximum resident set size
          8451758536  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io read 400000000
RESULT io mode=read bytes=400000000 cycles=1208 gas=3267 wall_s=0.367 cycles_per_s=3.292e3 peak_rss_mb=2454 checks_passed=1
          2453913600  maximum resident set size
          2441087232  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io read 800000000
RESULT io mode=read bytes=800000000 cycles=1208 gas=3267 wall_s=0.705 cycles_per_s=1.714e3 peak_rss_mb=4861 checks_passed=1
          4860919808  maximum resident set size
          4849209352  peak memory footprint

wall time of this script: 217 s
```

## 8. Ranges over the recorded runs

Computed by `model/m0_sp1.py` from every io run in this file, in the order of the file: the nine runs of
section 4, the three exit tests of section 6 with nine runs each, then section 7.

```
$ python3 -I model/m0_sp1.py | sed -n '/^== wall time and peak memory/,$p'
== wall time and peak memory of every io run in this transcript (measured; 1 GB = 10^9 bytes)
  none, 0 bytes, gas estimation on: 0.005 s, 0.06 GB resident
  read, 100,000,000 bytes, gas estimation on: 0.095 s, 0.66 GB resident, 0.54 GB footprint
  sum, 100,000,000 bytes, gas estimation on: 5.394 s, 2.26 GB resident, 2.04 GB footprint
  hash, 100,000,000 bytes, gas estimation on: 5.586 s, 5.60 GB resident, 5.38 GB footprint
  both, 100,000,000 bytes, gas estimation on: 7.274 s, 8.40 GB resident, 8.19 GB footprint
  read, 100,000,000 bytes, gas estimation off: 0.082 s, 0.65 GB resident, 0.54 GB footprint
  sum, 100,000,000 bytes, gas estimation off: 1.694 s, 0.65 GB resident, 0.54 GB footprint
  hash, 100,000,000 bytes, gas estimation off: 3.872 s, 0.65 GB resident, 0.54 GB footprint
  both, 100,000,000 bytes, gas estimation off: 5.627 s, 0.65 GB resident, 0.54 GB footprint
  none, 0 bytes, gas estimation on: 0.005 s, 0.06 GB resident
  read, 100,000,000 bytes, gas estimation on: 0.084 s, 0.66 GB resident, 0.54 GB footprint
  sum, 100,000,000 bytes, gas estimation on: 5.547 s, 2.26 GB resident, 2.04 GB footprint
  hash, 100,000,000 bytes, gas estimation on: 5.775 s, 5.62 GB resident, 5.41 GB footprint
  both, 100,000,000 bytes, gas estimation on: 7.950 s, 7.49 GB resident, 8.39 GB footprint
  read, 100,000,000 bytes, gas estimation off: 0.083 s, 0.65 GB resident, 0.54 GB footprint
  sum, 100,000,000 bytes, gas estimation off: 1.700 s, 0.65 GB resident, 0.54 GB footprint
  hash, 100,000,000 bytes, gas estimation off: 3.967 s, 0.65 GB resident, 0.54 GB footprint
  both, 100,000,000 bytes, gas estimation off: 5.515 s, 0.66 GB resident, 0.54 GB footprint
  none, 0 bytes, gas estimation on: 0.005 s, 0.06 GB resident
  read, 100,000,000 bytes, gas estimation on: 0.086 s, 0.66 GB resident, 0.54 GB footprint
  sum, 100,000,000 bytes, gas estimation on: 5.413 s, 2.26 GB resident, 2.04 GB footprint
  hash, 100,000,000 bytes, gas estimation on: 5.605 s, 5.60 GB resident, 5.39 GB footprint
  both, 100,000,000 bytes, gas estimation on: 7.511 s, 8.33 GB resident, 8.27 GB footprint
  read, 100,000,000 bytes, gas estimation off: 0.081 s, 0.65 GB resident, 0.54 GB footprint
  sum, 100,000,000 bytes, gas estimation off: 1.695 s, 0.65 GB resident, 0.54 GB footprint
  hash, 100,000,000 bytes, gas estimation off: 3.911 s, 0.66 GB resident, 0.54 GB footprint
  both, 100,000,000 bytes, gas estimation off: 5.493 s, 0.65 GB resident, 0.54 GB footprint
  none, 0 bytes, gas estimation on: 0.005 s, 0.06 GB resident
  read, 100,000,000 bytes, gas estimation on: 0.087 s, 0.66 GB resident, 0.54 GB footprint
  sum, 100,000,000 bytes, gas estimation on: 5.521 s, 2.26 GB resident, 2.04 GB footprint
  hash, 100,000,000 bytes, gas estimation on: 5.737 s, 5.66 GB resident, 5.45 GB footprint
  both, 100,000,000 bytes, gas estimation on: 8.439 s, 6.91 GB resident, 9.24 GB footprint
  read, 100,000,000 bytes, gas estimation off: 0.078 s, 0.65 GB resident, 0.54 GB footprint
  sum, 100,000,000 bytes, gas estimation off: 1.688 s, 0.65 GB resident, 0.54 GB footprint
  hash, 100,000,000 bytes, gas estimation off: 3.865 s, 0.65 GB resident, 0.54 GB footprint
  both, 100,000,000 bytes, gas estimation off: 5.577 s, 0.65 GB resident, 0.54 GB footprint
  sum, 100,000,000 bytes, gas estimation on: 5.421 s, 2.26 GB resident, 2.04 GB footprint
  sum, 100,000,000 bytes, gas estimation on: 5.399 s, 2.26 GB resident, 2.04 GB footprint
  sum, 100,000,000 bytes, gas estimation on: 5.390 s, 2.26 GB resident, 2.04 GB footprint
  sum, 100,000,000 bytes, gas estimation on: 5.404 s, 2.26 GB resident, 2.04 GB footprint
  sum, 100,000,000 bytes, gas estimation on: 5.426 s, 2.26 GB resident, 2.04 GB footprint
  hash, 100,000,000 bytes, gas estimation on: 5.653 s, 5.56 GB resident, 5.35 GB footprint
  hash, 100,000,000 bytes, gas estimation on: 5.559 s, 5.63 GB resident, 5.41 GB footprint
  hash, 100,000,000 bytes, gas estimation on: 5.586 s, 5.61 GB resident, 5.40 GB footprint
  hash, 100,000,000 bytes, gas estimation on: 5.644 s, 5.56 GB resident, 5.35 GB footprint
  hash, 100,000,000 bytes, gas estimation on: 5.571 s, 5.59 GB resident, 5.38 GB footprint
  both, 100,000,000 bytes, gas estimation on: 7.374 s, 8.42 GB resident, 8.21 GB footprint
  both, 100,000,000 bytes, gas estimation on: 7.350 s, 8.39 GB resident, 8.18 GB footprint
  both, 100,000,000 bytes, gas estimation on: 7.383 s, 8.15 GB resident, 8.10 GB footprint
  both, 100,000,000 bytes, gas estimation on: 7.306 s, 8.41 GB resident, 8.20 GB footprint
  both, 100,000,000 bytes, gas estimation on: 7.397 s, 8.19 GB resident, 8.15 GB footprint
  sum, 100,000,000 bytes, gas estimation off: 1.700 s, 0.65 GB resident, 0.54 GB footprint
  sum, 100,000,000 bytes, gas estimation off: 1.705 s, 0.65 GB resident, 0.54 GB footprint
  sum, 100,000,000 bytes, gas estimation off: 1.700 s, 0.65 GB resident, 0.54 GB footprint
  sum, 100,000,000 bytes, gas estimation off: 1.702 s, 0.65 GB resident, 0.54 GB footprint
  sum, 100,000,000 bytes, gas estimation off: 1.706 s, 0.65 GB resident, 0.54 GB footprint
  hash, 100,000,000 bytes, gas estimation off: 3.945 s, 0.65 GB resident, 0.54 GB footprint
  hash, 100,000,000 bytes, gas estimation off: 3.927 s, 0.65 GB resident, 0.54 GB footprint
  hash, 100,000,000 bytes, gas estimation off: 3.980 s, 0.65 GB resident, 0.54 GB footprint
  hash, 100,000,000 bytes, gas estimation off: 3.954 s, 0.65 GB resident, 0.54 GB footprint
  hash, 100,000,000 bytes, gas estimation off: 3.930 s, 0.65 GB resident, 0.54 GB footprint
  both, 100,000,000 bytes, gas estimation off: 5.475 s, 0.65 GB resident, 0.54 GB footprint
  both, 100,000,000 bytes, gas estimation off: 5.527 s, 0.65 GB resident, 0.54 GB footprint
  both, 100,000,000 bytes, gas estimation off: 5.685 s, 0.65 GB resident, 0.54 GB footprint
  both, 100,000,000 bytes, gas estimation off: 5.612 s, 0.66 GB resident, 0.54 GB footprint
  both, 100,000,000 bytes, gas estimation off: 5.523 s, 0.65 GB resident, 0.54 GB footprint
  both, 100,000,000 bytes, gas estimation on, 1 gas worker: 11.585 s, 7.10 GB resident, 6.89 GB footprint
  both, 100,000,000 bytes, gas estimation on, 1 gas worker: 11.565 s, 7.10 GB resident, 6.89 GB footprint
  both, 100,000,000 bytes, gas estimation on, 1 gas worker: 11.616 s, 7.11 GB resident, 6.90 GB footprint
  sum, 200,000,000 bytes, gas estimation on: 7.371 s, 4.26 GB resident, 4.25 GB footprint
  sum, 400,000,000 bytes, gas estimation on: 12.861 s, 7.71 GB resident, 8.45 GB footprint
  read, 400,000,000 bytes, gas estimation on: 0.367 s, 2.45 GB resident, 2.44 GB footprint
  read, 800,000,000 bytes, gas estimation on: 0.705 s, 4.86 GB resident, 4.85 GB footprint
== cases run more than once in this transcript: range over the runs (derived)
  none, 0 bytes, gas estimation on: 4 runs, wall 0.005 to 0.005 s (slowest 0.0% above fastest), resident 0.06 to 0.06 GB, 2.07e+05 to 2.21e+05 cycles/s; cycles and PGU the same in every run
  read, 100,000,000 bytes, gas estimation on: 4 runs, wall 0.084 to 0.095 s (slowest 13.1% above fastest), footprint 0.54 to 0.54 GB, 1.28e+04 to 1.44e+04 cycles/s; cycles and PGU the same in every run
  sum, 100,000,000 bytes, gas estimation on: 9 runs, wall 5.390 to 5.547 s (slowest 2.9% above fastest), footprint 2.04 to 2.04 GB, 7.21e+07 to 7.42e+07 cycles/s; cycles and PGU the same in every run
  hash, 100,000,000 bytes, gas estimation on: 9 runs, wall 5.559 to 5.775 s (slowest 3.9% above fastest), footprint 5.35 to 5.45 GB, 5.90e+07 to 6.13e+07 cycles/s; cycles and PGU the same in every run
  both, 100,000,000 bytes, gas estimation on: 9 runs, wall 7.274 to 8.439 s (slowest 16.0% above fastest), footprint 8.10 to 9.24 GB, 8.78e+07 to 1.02e+08 cycles/s; cycles and PGU the same in every run
  read, 100,000,000 bytes, gas estimation off: 4 runs, wall 0.078 to 0.083 s (slowest 6.4% above fastest), footprint 0.54 to 0.54 GB
  sum, 100,000,000 bytes, gas estimation off: 9 runs, wall 1.688 to 1.706 s (slowest 1.1% above fastest), footprint 0.54 to 0.54 GB
  hash, 100,000,000 bytes, gas estimation off: 9 runs, wall 3.865 to 3.980 s (slowest 3.0% above fastest), footprint 0.54 to 0.54 GB
  both, 100,000,000 bytes, gas estimation off: 9 runs, wall 5.475 to 5.685 s (slowest 3.8% above fastest), footprint 0.54 to 0.54 GB
  both, 100,000,000 bytes, gas estimation on, 1 gas worker: 3 runs, wall 11.565 to 11.616 s (slowest 0.4% above fastest), footprint 6.89 to 6.90 GB, 6.38e+07 to 6.40e+07 cycles/s; cycles and PGU the same in every run, and the same as with SP1's default gas workers
  largest spread in wall time: 16.0% (both, 100,000,000 bytes, gas estimation on)
  spread in wall time of the other cases that take over a second: 0.4% to 3.9%
  the case with the largest spread, by the script that made the run:
      scripts/m0-exit-test.sh: 1 run, wall 7.274 to 7.274 s, footprint 8.19 to 8.19 GB
      scripts/test-all.sh: 3 runs, wall 7.511 to 8.439 s, footprint 8.27 to 9.24 GB
      scripts/m0-extra-runs.sh: 5 runs, wall 7.306 to 7.397 s, footprint 8.10 to 8.21 GB
  largest footprint of any run: 9.24 GB (both, 100,000,000 bytes, gas estimation on)
  largest footprint of a 100,000,000-byte run with SP1's default gas workers: 9.24 GB (both, 100,000,000 bytes, gas estimation on)
  with gas estimation off, over 31 runs: resident 0.65 to 0.66 GB, footprint 0.54 to 0.54 GB
== peak memory footprint against input size, gas estimation on, first run of each case (derived)
  read: 100 MB -> 0.54 GB, 5.4 times the input; 400 MB -> 2.44 GB, 6.1 times the input; 800 MB -> 4.85 GB, 6.1 times the input
  sum: 100 MB -> 2.04 GB; 200 MB -> 4.25 GB; 400 MB -> 8.45 GB
```

What sections 6 to 8 say:

- **Repeats.** Each 100 MB case that sums or hashes has nine recorded runs: one in section 4, three
  inside the test suite (section 6) and five in section 7. Cycle counts and PGU were the same in every
  run. In wall time the slowest run of a case was 0.4 to 3.9 % above the fastest, except for the largest
  case, hash-and-sum with gas estimation on, where it was 16.0 % above: 7.274 to 8.439 s (derived). The
  peak footprint of that case was 8.10 to 9.24 GB (measured). Inside the test suite it took 7.511 to
  8.439 s and peaked at 8.27 to 9.24 GB; in the five repeats of section 7 it took 7.306 to 7.397 s and
  peaked at 8.10 to 8.21 GB (derived). The slowest and largest run of all, 8.439 s and 9.24 GB, came
  directly after a build, in the second clone. Why the runs inside the suite differ was not examined.
- **Larger inputs.** An 800 MB buffer is read in 1,208 cycles and 0.705 s, with a peak footprint of
  4.85 GB (measured), which is 6.1 times the input (derived). Which copies make up that factor was not
  examined.
- **Memory grows with the length of the run when gas estimation is on.** The footprint was 2.04, 4.25 and
  8.45 GB for the sum over 100, 200 and 400 MB (measured). SP1 passes the execution trace to its gas
  estimator in chunks of 2^27 memory entries, which its source puts at 2 GiB each
  (`crates/core/executor/src/opts.rs` at `d83ed91`: "134,217,728 entries = 2 GiB / 16 B per entry").
- **Fewer gas workers, less memory, more time.** With one gas worker and a buffer of one, instead of
  SP1's default of two and two, the largest case peaked at 6.89 to 6.90 GB instead of 8.10 to 9.24 GB,
  took 11.565 to 11.616 s instead of 7.274 to 8.439 s, and reported the same cycles and PGU (measured,
  three runs against nine). That suggests the footprint levels off on long runs at a few chunks. This is
  an inference from these runs and the source, not a measurement of a long run.
- **Largest footprint recorded:** 9.24 GB, in one hash-and-sum run over 100 MB, whose resident set was
  6.91 GB; the sum over 400 MB had 8.45 GB (measured). The machine has 24 GB.

## Note added at milestone M3 (22 Nov 2026)

Nothing above was changed. Section 5 and the sections after it show the output of
`python3 -I model/m0_sp1.py` as it was on 21 Nov 2026, when `model/designs.py` held guesses for design 2:
15 instructions per multiply-accumulate of the check and 10^9 cycles for the hints of GPT-2. Milestone M3
replaced those guesses by rates measured on the checked guest (`research/runs/M3-exit-test.md`).
`model/designs.py` keeps the old guesses so that `model/m0_sp1.py` still prints the same figures; seven of
its lines now say `designs.py assumed ... at this milestone` and `designs.py was unchanged at this
milestone` where the record above has `designs.py assumes` and `designs.py is unchanged`. No figure of
those lines changed.

