# M0 exit test: transcript

Date: 21 Nov 2026. Milestone M0 of `plan/BUILD-PLAN.md` (toolchain spike). **Result: passed.** The M0 stop
rule (the GPU prover's licence does not allow this use) did not fire.

Everything below ran in SP1's local executor on a laptop. Nothing was proved and no GPU was used. These
figures are measurements of this project's spike programs; they are not a benchmark of SP1.

| | |
|---|---|
| Machine | Apple M4 Pro, 14 cores, 24 GB RAM; macOS 15.6.1 (Darwin 24.6.0), arm64 |
| Rust | rustc 1.99.0 (b940084d7 2026-09-28), cargo 1.99.0 |
| SP1 | release `v6.10.0`, commit `d83ed91f96701209613720708f36ffce0e98ed33`; `cargo-prove sp1 (d83ed91 2026-10-23T15:22:23.918277000Z)`; crates `sp1-sdk`, `sp1-build`, `sp1-zkvm` 6.10.0 from crates.io |
| Guest compiler | the `succinct` toolchain, rustc 1.96.0-dev, target `riscv64im-succinct-zkvm-elf`; `opt-level = 3`, fat LTO, one codegen unit |
| protoc | libprotoc 29.4 |
| Python | 3.14.7 |

How to read it:

- Commands are shown as run from the repository root. `<repo>` stands for the repository root and `~` for
  the home directory; the scripts make that substitution themselves.
- **Cycles** are RISC-V instructions executed, `ecall` included: SP1's
  `ExecutionReport::total_instruction_count()`.
- **PGU** is SP1's prover gas, `ExecutionReport::gas()`. Section 5 shows what it leaves out.
- **Peak memory** has two figures on macOS: the maximum resident set size, and the peak memory footprint,
  which also counts compressed pages and is the steadier of the two between runs.
- Wall times and memory are single runs. Across the seven runs of the largest case that were timed on this
  day (three are shown in this file) wall time ranged from 7.7 to 8.7 s and the footprint from 8.3 to
  9.5 GB. Cycle counts and PGU are the same on every run.
- `python3 -I model/m0_sp1.py` reads the `RESULT` lines of section 4 of this file and reprints the derived
  figures at its end. If this file is replaced by a new run, every derived figure follows.

## 1. Licence of SP1 and of its GPU prover

Read in a shallow clone of the release tag, kept under the ignored `attachments/raw/` and never built or
run. The summary and the quoted clauses are in `research/evidence/sp1-findings.md`, section H1.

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
$ sed -n '302p' attachments/raw/sp1-src/sp1-v6.10.0/.github/workflows/release.yml
          cargo build --release --bin sp1-gpu-server
$ tar -tzvf attachments/raw/m0-licence/gpu-server-asset/sp1_gpu_server_v6.10.0_x86_64.tar.gz | awk '{print $1, $5, $NF}'
-rwxr-xr-x 263979648 sp1-gpu-server
$ shasum -a 256 attachments/raw/m0-licence/gpu-server-asset/sp1_gpu_server_v6.10.0_x86_64.tar.gz | cut -d' ' -f1
20ee4b96fa6e5a2ce8a9da523ee42b75c698658ae1d4366e57b52bdd642f1bdb
$ grep -c -i benchmark attachments/raw/m0-licence/nvidia-cuda-eula.txt attachments/raw/m0-licence/nvidia-driver-licence.txt attachments/raw/m0-licence/succinct-legal-disclaimer.txt
attachments/raw/m0-licence/nvidia-driver-licence.txt:0
attachments/raw/m0-licence/succinct-legal-disclaimer.txt:0
attachments/raw/m0-licence/nvidia-cuda-eula.txt:0
$ grep -rn 'add_global_init_and_finalize_counts' --include='*.rs' attachments/raw/sp1-src/sp1-v6.10.0 | sed 's#attachments/raw/sp1-src/sp1-v6.10.0/##'
crates/core/executor/src/vm/gas.rs:285:    pub fn add_global_init_and_finalize_counts(
```

The three text files in the `grep -c -i benchmark` line are the plain text of
https://docs.nvidia.com/cuda/eula/index.html, https://www.nvidia.com/en-us/drivers/nvidia-license/ and
https://docs.succinct.xyz/legal/disclaimer, fetched with `curl` on 21 Nov 2026 and converted with
`research/evidence/scripts/htmltext.py`. The archive in the `tar` line is the release asset
`sp1_gpu_server_v6.10.0_x86_64.tar.gz`, downloaded to list its contents; it was not run. The last command
is the search behind the statement that SP1's gas report has no caller for the function that would count
memory initialise and finalise rows.

Two lines:

- Research use is allowed: SP1 and its GPU prover are "MIT OR Apache-2.0", with no field-of-use restriction.
- Publishing benchmark measurements is allowed: no applicable text has a clause about benchmarks or
  publication. (A reading of the texts, not legal advice.)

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
```

The "Added sp1up to PATH" line is printed in every case; the profile was not changed. The "openssl not
found" warning had no effect on anything run here. The remaining 313 MB of `~/.sp1` is the toolchain
archive the installer leaves behind.

The first build of the spike then failed in the build script of `sp1-prover-types` 6.10.0 with "Could not
find `protoc`". SP1's install page lists `protoc` as a requirement. It was added inside the checkout:

```
$ scripts/install-protoc.sh
installed: .tools/protoc-29.4 (libprotoc 29.4)
$ du -sh .tools/protoc-29.4
8.4M	.tools/protoc-29.4
```

After the first build, the build output is 1.4 GB under `spike/m0/target` and 188 MB under
`spike/m0/guest/target` (both ignored by git).

## 3. What the exit test checks

`scripts/m0-exit-test.sh` runs the measurements and stops with a non-zero exit code if any value the guest
commits differs from the value computed natively: the input length, the byte sum, the SHA-256 digest (the
host uses the unpatched `sha2` crate), the verdict on an honest and on a wrong hint, and the result of each
field loop (the host uses 128-bit remainders).

## 4. The exit test

```
$ scripts/m0-exit-test.sh
## Tool versions
$ uname -sm
Darwin arm64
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
warning: m0-host@0.1.0: m0-guest built at 2026-11-21 16:46:28
    Finished `release` profile [optimized] target(s) in 0.52s

## Trivial guest: start-up only
$ <repo>/spike/m0/target/release/m0 io none 0
syscalls: SHA_EXTEND 1 SHA_COMPRESS 1 (precompile calls; zero means software hashing)
opcodes: ADDI 238, SD 170, OR 96, BLTU 95, AND 85, SLL 82, SRL 71, LD 54
RESULT io mode=none bytes=0 cycles=1112 gas=3191 wall_s=0.005 cycles_per_s=2.137e5 peak_rss_mb=55 checks_passed=0

## 100 MB input: read only, read and sum, read and hash, read, sum and hash (gas estimation on)
$ <repo>/spike/m0/target/release/m0 io read 100000000
check: length equals native: 100000000 bytes
syscalls: SHA_EXTEND 1 SHA_COMPRESS 1 (precompile calls; zero means software hashing)
opcodes: ADDI 265, SD 178, BLTU 100, OR 97, AND 94, SLL 84, SRL 72, LD 63
RESULT io mode=read bytes=100000000 cycles=1208 gas=3267 wall_s=0.079 cycles_per_s=1.532e4 peak_rss_mb=651 checks_passed=1
           651329536  maximum resident set size
           536544144  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io sum 100000000
check: length equals native: 100000000 bytes
check: byte sum equals native: 12749159508
syscalls: SHA_EXTEND 1 SHA_COMPRESS 1 (precompile calls; zero means software hashing)
opcodes: ADDI 100000283, ADD 100000030, BNE 100000027, LBU 100000007, SD 185, AND 100, BLTU 100, OR 97
RESULT io mode=sum bytes=100000000 cycles=400001273 gas=429193487 wall_s=5.403 cycles_per_s=7.404e7 peak_rss_mb=2250 checks_passed=2
          2250031104  maximum resident set size
          2037303312  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io hash 100000000
check: length equals native: 100000000 bytes
check: sha256 equals native: dbeb92f70cee3f1cf7662738e9a393720291af458f5fcb314b1fa1b476ac5bef
syscalls: SHA_EXTEND 1562502 SHA_COMPRESS 1562502 (precompile calls; zero means software hashing)
opcodes: OR 75000181, AND 62500190, SRL 62500124, SD 37500412, SLL 37500148, LD 12500125, LWU 12500040, SRLW 12500036
RESULT io mode=hash bytes=100000000 cycles=340627428 gas=1268524322 wall_s=5.805 cycles_per_s=5.868e7 peak_rss_mb=5549 checks_passed=2
          5548834816  maximum resident set size
          5342024096  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io both 100000000
check: length equals native: 100000000 bytes
check: byte sum equals native: 12749159508
check: sha256 equals native: dbeb92f70cee3f1cf7662738e9a393720291af458f5fcb314b1fa1b476ac5bef
syscalls: SHA_EXTEND 1562502 SHA_COMPRESS 1562502 (precompile calls; zero means software hashing)
opcodes: ADDI 110938056, BNE 101562558, ADD 100000046, LBU 100000009, OR 75000180, AND 62500193, SRL 62500124, SD 37500418
RESULT io mode=both bytes=100000000 cycles=740627505 gas=1691151270 wall_s=7.700 cycles_per_s=9.618e7 peak_rss_mb=7928 checks_passed=3
          7928496128  maximum resident set size
          8281020920  peak memory footprint

## The same with gas estimation off (bare executor; no cycle count is reported in this mode)
$ <repo>/spike/m0/target/release/m0 io read 100000000 --no-gas
check: length equals native: 100000000 bytes
RESULT io mode=read bytes=100000000 gas=off wall_s=0.082 peak_rss_mb=649 checks_passed=1
           649363456  maximum resident set size
           537346936  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io sum 100000000 --no-gas
check: length equals native: 100000000 bytes
check: byte sum equals native: 12749159508
RESULT io mode=sum bytes=100000000 gas=off wall_s=1.715 peak_rss_mb=649 checks_passed=2
           649281536  maximum resident set size
           538133344  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io hash 100000000 --no-gas
check: length equals native: 100000000 bytes
check: sha256 equals native: dbeb92f70cee3f1cf7662738e9a393720291af458f5fcb314b1fa1b476ac5bef
RESULT io mode=hash bytes=100000000 gas=off wall_s=4.006 peak_rss_mb=649 checks_passed=2
           649101312  maximum resident set size
           535184296  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io both 100000000 --no-gas
check: length equals native: 100000000 bytes
check: byte sum equals native: 12749159508
check: sha256 equals native: dbeb92f70cee3f1cf7662738e9a393720291af458f5fcb314b1fa1b476ac5bef
RESULT io mode=both bytes=100000000 gas=off wall_s=5.617 peak_rss_mb=649 checks_passed=3
           649428992  maximum resident set size
           538182496  peak memory footprint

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
  read only: 1,208 cycles, 3,267 PGU, 0.08 s, peak resident memory 651 MB (measured)
      reading costs 96 cycles and 76 PGU at any size: one HINT_LEN and one HINT_READ syscall (derived: difference from start-up)
  read and sum: 400,001,273 cycles, 429,193,487 PGU, 5.40 s, peak resident memory 2,250 MB (measured)
      above start-up: 4.000 cycles and 4.292 PGU per byte (1.07 PGU per cycle) (derived)
  read and SHA-256: 340,627,428 cycles, 1,268,524,322 PGU, 5.80 s, peak resident memory 5,549 MB (measured)
      above start-up: 3.406 cycles and 12.685 PGU per byte (3.72 PGU per cycle) (derived)
  read, sum and SHA-256: 740,627,505 cycles, 1,691,151,270 PGU, 7.70 s, peak resident memory 7,928 MB (measured)
      above start-up: 7.406 cycles and 16.911 PGU per byte (2.28 PGU per cycle) (derived)
  SHA-256: 1,562,501 blocks; 218.0 cycles and 811.9 PGU per 64-byte block (derived)
== memory rows that the reported gas leaves out (derived)
  per input word: 1 initialise row and 1 finalise row of 30 columns, each with 1 Global row of 241 columns = 542 cells, 494 constraints, 11.10 PGU by SP1's formula
  100 MB: 25,000,000 memory rows and 25,000,000 Global rows = 6.775e+09 cells = 16.8 shards of 402,653,184 cells = 1.387e+08 PGU-equivalent
      against the reported gas of 'read' (3,267 PGU): 4.25e+04 times, so the full figure would be 1.387e+08 PGU-equivalent
      against the reported gas of 'sum' (429,193,487 PGU): 0.323 times, so the full figure would be 5.679e+08 PGU-equivalent
      against the reported gas of 'hash' (1,268,524,322 PGU): 0.109 times, so the full figure would be 1.407e+09 PGU-equivalent
      against the reported gas of 'both' (1,691,151,270 PGU): 0.082 times, so the full figure would be 1.830e+09 PGU-equivalent
  already in the reported gas: 502 cells = 10.17 PGU per word first touched in a shard (1 MemoryLocal row and 2 Global rows)
== executor throughput on this machine (derived from the measured runs)
  sum: 7.40e+07 cycles/s with gas estimation, 2.33e+08 cycles/s without
  hash: 5.87e+07 cycles/s with gas estimation, 8.50e+07 cycles/s without
  both: 9.62e+07 cycles/s with gas estimation, 1.32e+08 cycles/s without
  slowest rate with gas estimation: 5.87e+07 cycles/s; a two-hour run at that rate is 4.2e+11 cycles
      design 2, GPT-2, 10 instr/value (estimate): 1.28e+10 cycles -> 4 minutes in the executor (projected)
      design 2, GPT-2, 40 instr/value (estimate): 2.60e+10 cycles -> 7 minutes in the executor (projected)
      design 1, GPT-2, full request (estimate): 5.67e+11 cycles -> 161 minutes in the executor (projected)
== Q3: reading and hashing inputs, projected from the measured per-byte rates
  GPT-2 hints, int32: 0.783 GB -> 2.67e+09 cycles, 9.93e+09 PGU to read and hash, plus 1.09e+09 PGU-equivalent of initialise and finalise rows; designs.py assumes 1.0e+09 cycles
  GPT-2 weights, int8: 0.124 GB -> 4.23e+08 cycles, 1.58e+09 PGU to read and hash, plus 1.72e+08 PGU-equivalent of initialise and finalise rows
  Llama 3.1 8B hints, int32: 8.586 GB -> 2.92e+10 cycles, 1.09e+11 PGU to read and hash, plus 1.19e+10 PGU-equivalent of initialise and finalise rows; designs.py assumes 1.5e+10 cycles
  GPT-2 design 2 at 10 instr/value, if every other cycle costs 1 PGU (assumption): 2.45e+10 PGU-equivalent, of which hints 45% and weights 7% (projected); in the cycle estimate the hints are 8%
  GPT-2 design 2 at 40 instr/value, if every other cycle costs 1 PGU (assumption): 3.78e+10 PGU-equivalent, of which hints 29% and weights 5% (projected); in the cycle estimate the hints are 4%
== Q2: one multiply-accumulate in the field 2^61 - 1, one million products
  ff_each: 22.00 cycles (measured), 40.99 PGU (measured), of which 2.000 fresh words x 10.17 PGU are first-touch memory rows; 20.65 PGU without them (derived)
  ff_lazy: 8.59 cycles (measured), 28.28 PGU (measured), of which 2.000 fresh words x 10.17 PGU are first-touch memory rows; 7.95 PGU without them (derived)
  i8f_each: 24.00 cycles (measured), 33.29 PGU (measured), of which 1.125 fresh words x 10.17 PGU are first-touch memory rows; 21.85 PGU without them (derived)
  i8f_lazy: 11.00 cycles (measured), 21.08 PGU (measured), of which 1.125 fresh words x 10.17 PGU are first-touch memory rows; 9.64 PGU without them (derived)
  i32f_each: 24.00 cycles (measured), 37.06 PGU (measured), of which 1.500 fresh words x 10.17 PGU are first-touch memory rows; 21.81 PGU without them (derived)
  i32f_lazy: 11.00 cycles (measured), 24.85 PGU (measured), of which 1.500 fresh words x 10.17 PGU are first-touch memory rows; 9.60 PGU without them (derived)
  i8f2_lazy: 19.00 cycles (measured), 38.47 PGU (measured), of which 2.125 fresh words x 10.17 PGU are first-touch memory rows; 16.86 PGU without them (derived)
  designs.py assumes 15 instructions per multiply-accumulate of the check; the spike's two-challenge loop takes 19.0
      sensitivity, GPT-2 design 2 at 10 instr/value: 1.28e+10 cycles at 15, 1.47e+10 at 19 (projected; designs.py is unchanged)
      sensitivity, GPT-2 design 2 at 40 instr/value: 2.60e+10 cycles at 15, 2.79e+10 at 19 (projected; designs.py is unchanged)

M0 EXIT TEST PASSED
```

Wall time of the whole script: 39 s.

## 5. What the figures say

All from section 4; the derived lines are the output of `model/m0_sp1.py` at the end of it.

| Run on 100,000,000 bytes | Cycles | PGU reported | Wall, gas on | Wall, gas off | Peak memory, gas on (resident / footprint) |
|---|---|---|---|---|---|
| start-up only, no input | 1,112 | 3,191 | 0.005 s | | 55 MB resident |
| read only | 1,208 | 3,267 | 0.08 s | 0.08 s | 0.65 GB / 0.54 GB |
| read and sum | 400,001,273 | 429,193,487 | 5.40 s | 1.72 s | 2.25 GB / 2.04 GB |
| read and SHA-256 | 340,627,428 | 1,268,524,322 | 5.80 s | 4.01 s | 5.55 GB / 5.34 GB |
| read, sum and SHA-256 | 740,627,505 | 1,691,151,270 | 7.70 s | 5.62 s | 7.93 GB / 8.28 GB |

With gas estimation off the peak is 0.65 GB resident in every mode.

- Reading is free in cycles: 96 cycles at any size. Its cost is in memory rows, below.
- Summing: 4.000 cycles and 4.292 PGU per byte. The loop is `lbu, add, addi, bne`; the compiler did not
  unroll it.
- SHA-256 through the precompiles: 3.406 cycles and 12.685 PGU per byte; 218.0 cycles and 811.9 PGU per
  64-byte block. `SHA_EXTEND` and `SHA_COMPRESS` were each called 1,562,502 times: one per block of the
  padded message, plus one for the hash of the public values that every SP1 program makes at exit.
- Executor throughput: 5.9 x 10^7 to 9.6 x 10^7 cycles per second with gas estimation on,
  8.5 x 10^7 to 2.3 x 10^8 with it off. Cycle counts are only reported with it on.
- Not in the reported PGU: one initialise and one finalise row per input word, each with a `Global` row.
  For 100 MB that is 6.775 x 10^9 trace cells, 16.8 full shards, or 1.387 x 10^8 PGU by SP1's own formula
  (derived). The read-only run reports 3,267 PGU.

| Field loop, one million products | Cycles per product | PGU per product | PGU without first-touch memory rows (derived) |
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
read once from a fresh buffer, so about half of the reported PGU is the first-touch cost of those words;
the last column removes it.

## 6. The whole test suite

Trimmed to the step headings, the test names and the result lines; cargo's build lines, empty test
binaries and the repeated exit-test output are left out. Wall time: 47 s.

```
$ scripts/test-all.sh
=== 1/5 cost model scripts run (model/model.py, model/designs.py, model/m0_sp1.py)
ok
=== 2/5 packed kernel equals the plain loop (model/kernels)
test tests::packed_matches_plain ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 3/5 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
test tests::embed_matches_euclidean_remainder ... ok
test tests::ff_loops_match_reference ... ok
test tests::splitmix_is_the_published_generator ... ok
test tests::i32f_loops_match_reference ... ok
test tests::i8f_loops_match_reference ... ok
test tests::mul_and_add_match_remainder ... ok
test tests::i8f2_loop_matches_two_single_loops ... ok
test tests::reduce_u128_matches_remainder ... ok
test tests::reduce_i128_matches_euclidean_remainder ... ok
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
=== 4/5 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
test reading_costs_the_same_cycles_at_any_size ... ok
test hint_guest_accepts_an_honest_hint_and_rejects_a_wrong_one ... ok
test field_loops_match_native ... ok
test hashing_uses_the_sha256_precompiles ... ok
test a_changed_input_byte_changes_the_committed_values ... ok
test io_guest_matches_native_in_every_mode ... ok
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.31s
=== 5/5 full-size M0 exit test (scripts/m0-exit-test.sh)
[the output of scripts/m0-exit-test.sh, as in section 4, is left out here]
M0 EXIT TEST PASSED
ALL TESTS PASSED
```

## 7. Larger inputs, and the executor's memory

Not part of the exit test. Run by hand to see how peak memory grows with the input and whether a buffer
the size of the hints of a full GPT-2 request (0.78 GB) can be read at all.

```
$ /usr/bin/time -l spike/m0/target/release/m0 io sum 200000000
check: length equals native: 200000000 bytes
check: byte sum equals native: 25500476964
RESULT io mode=sum bytes=200000000 cycles=800001273 gas=858384167 wall_s=7.354 cycles_per_s=1.088e8 peak_rss_mb=4255 checks_passed=2
          4255481856  maximum resident set size
          4244819472  peak memory footprint
$ /usr/bin/time -l spike/m0/target/release/m0 io sum 400000000
check: length equals native: 400000000 bytes
check: byte sum equals native: 50999764015
RESULT io mode=sum bytes=400000000 cycles=1600001273 gas=1716764562 wall_s=13.401 cycles_per_s=1.194e8 peak_rss_mb=5502 checks_passed=2
          5502386176  maximum resident set size
          8454805912  peak memory footprint
$ /usr/bin/time -l spike/m0/target/release/m0 io read 400000000
check: length equals native: 400000000 bytes
RESULT io mode=read bytes=400000000 cycles=1208 gas=3267 wall_s=0.311 cycles_per_s=3.878e3 peak_rss_mb=2452 checks_passed=1
          2452013056  maximum resident set size
          2440415368  peak memory footprint
$ /usr/bin/time -l spike/m0/target/release/m0 io read 800000000
check: length equals native: 800000000 bytes
RESULT io mode=read bytes=800000000 cycles=1208 gas=3267 wall_s=0.625 cycles_per_s=1.932e3 peak_rss_mb=4853 checks_passed=1
          4853366784  maximum resident set size
          4843179848  peak memory footprint
$ /usr/bin/time -l spike/m0/target/release/m0 io both 100000000
RESULT io mode=both bytes=100000000 cycles=740627505 gas=1691151270 wall_s=7.680 cycles_per_s=9.644e7 peak_rss_mb=7946 checks_passed=3
          7946256384  maximum resident set size
          8303598096  peak memory footprint
$ SP1_WORKER_NUMBER_OF_GAS_EXECUTORS=1 SP1_WORKER_GAS_EXECUTOR_BUFFER_SIZE=1 /usr/bin/time -l spike/m0/target/release/m0 io both 100000000
RESULT io mode=both bytes=100000000 cycles=740627505 gas=1691151270 wall_s=11.632 cycles_per_s=6.367e7 peak_rss_mb=7099 checks_passed=3
          7099383808  maximum resident set size
          6888134104  peak memory footprint
$ /usr/bin/time -l spike/m0/target/release/m0 io both 100000000
RESULT io mode=both bytes=100000000 cycles=740627505 gas=1691151270 wall_s=7.687 cycles_per_s=9.634e7 peak_rss_mb=8119 checks_passed=3
          8118681600  maximum resident set size
          8329501272  peak memory footprint
$ SP1_WORKER_NUMBER_OF_GAS_EXECUTORS=1 SP1_WORKER_GAS_EXECUTOR_BUFFER_SIZE=1 /usr/bin/time -l spike/m0/target/release/m0 io both 100000000
RESULT io mode=both bytes=100000000 cycles=740627505 gas=1691151270 wall_s=11.715 cycles_per_s=6.322e7 peak_rss_mb=7101 checks_passed=3
          7101136896  maximum resident set size
          6891787856  peak memory footprint
```

(The last four commands are shown without their `check:` lines.)

- An 800 MB buffer is read in 1,208 cycles and 0.6 s, with a peak of 4.8 GB: about six times the input,
  for the host's copy, SP1's copies and the guest's memory.
- With gas estimation on, the footprint grew with the length of the run: 2.0, 4.2 and 8.5 GB for the sum
  over 100, 200 and 400 MB. SP1 passes the execution trace to its gas estimator in chunks of 2^27 memory
  entries, about 2 GiB each (`crates/core/executor/src/opts.rs` at `d83ed91`).
- The number of chunks alive is limited by the number of gas workers: with one worker and a buffer of one
  instead of the default two and two, the same run peaked at 6.9 GB instead of 8.3 GB, took 11.6 to 11.7 s
  instead of 7.7 s, and reported the same cycles and PGU. That suggests the footprint levels off on long
  runs at a few chunks. This is an inference from these runs and the source, not a measurement of a long
  run.
