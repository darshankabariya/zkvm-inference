# Jolt (a16z crypto) — primary-source evidence for the zkVM cost note

> Evidence file collected on 20 Nov 2026 by an automated reader working from public sources only.
> Quotes are verbatim from the cited source at the cited commit or date. `<scratch>` stands for a local
> working folder that is not part of this repository. Which figures were re-checked by hand is listed in
> `docs/06-sources.md`. This file is partial: it stops before the throughput section.

Collected 20 Nov 2026. Every fact below was fetched in this session. Nothing is filled from memory.

- Repo: https://github.com/a16z/jolt — default branch `main`
- Commit read: `fe1cc674aa40a6036ff7310ee2344644bb45093a` (committer date 2026-11-19T23:35:05Z, "chore(deps): bump object from 0.40.0 to 0.41.0 (#2519)")
- Version: root `Cargo.toml` says `name = "jolt"`, `version = "0.1.0"`. Latest GitHub release tag is `v0.3.0-alpha` ("RV64 support", published 2025-10-01, commit `5101ad2143039de6f279613810414c3d071d1f8f`). No release tag exists for the 2026 code; main is ~13 months past the last tag. README: "Jolt is in alpha and is not suitable for production use at this time."
- Method: shallow clone of `main` at the SHA above into `<scratch>/jolt-src` (read-only, nothing built or run); `gh api` GET for PRs, the `gh-pages` benchmark data, and commit dates.
- File URLs below are of the form `https://github.com/a16z/jolt/blob/fe1cc674aa40a6036ff7310ee2344644bb45093a/<path>#L<line>`; "PATH:LINE" means that URL.

Grades used: **asserted** (the project's own statement or the project's own measurement), **measured-by-third-party** (someone outside a16z measured it; named), **counted-from-code** (I read it out of source at the SHA above), **derived** (my arithmetic on quoted numbers, shown).

---

## A. Guest ISA and limits

### A1. ISA = RV64IMAC (asserted + counted-from-code)
- README.md:7 — "This repository currently contains an implementation of Jolt for the RISC-V 64-bit Base Integer Instruction Set + M Standard Extension for Integer Multiplication and Division + A Standard Extension for Atomic Operations + C Standard Extension for Compressed Instructions (RV64IMAC)."
- book/src/how/appendix/risc-v.md:7 — "Jolt currently supports the RV64IMAC instruction set, comprising the 64-bit integer instruction set (RV64I), the integer multiplication/division extension (RV64M), the atomic memory operations extension (RV64A), and the compressed instruction extension (RV64C)."
- book/src/usage/quickstart.md:139 — "`rustup target add riscv64imac-unknown-none-elf`".
- book/src/usage/guests_hosts/guests.md:226 — "any toolchain that produces a bare-metal `riscv64imac-unknown-none-elf` binary can target Jolt ... The guest environment is RV64IMAC with memory-mapped I/O".
- crates/jolt-program/src/expand/mod.rs:10-12 — "Expansion intentionally has no `Xlen` parameter: the `jolt-program` pipeline only supports RV64. RV32/ELF32 inputs are rejected before this module is called."
- common/src/constants.rs:1 — `pub const XLEN: usize = 64;`
- CSR subset only (Zicsr with a whitelist): book/src/how/architecture/emulation.md:23-26 — "CSR access is restricted to a fixed whitelist: `mstatus` (0x300), `mtvec` (0x305), `mscratch` (0x340), `mepc` (0x341), `mcause` (0x342), `mtval` (0x343). Accessing any other CSR panics the tracer."
- M-mode only: emulation.md:9 — "Jolt's RISC-V implementation targets **M-mode-only** execution with **no interrupt hardware**."

### A2. RVV / SIMD: not supported (counted-from-code)
- `tracer/src/instruction/` holds 158 entries (ls). They are the RV64I/M/A instructions, six CSR ops, `andn`, and `virtual_*` / `advice_*` / `inline` / `field_inline` Jolt-specific rows. There is no vector (V), F or D instruction file. Target triple is `riscv64imac` (no `v`, `f`, `d`).
- The only "wide" operations are the hand-written inlines (section G).
- specs/act4-tests.md:35 — "**No F/D (floating-point) coverage** — RV64IMAC only."
- Target triples found in the tree (grep over .rs/.toml/.md/.json): `riscv64imac-unknown-none-elf` (10 hits), `riscv64imac-zero-linux-musl` (2, the std guest), one `riscv32imac-unknown-none-elf` (rustup component list). No `...v...` or `gc` triple.
- grep for "vector extension|RVV|SIMD|zve|zvb" over README, book/, specs/, tracer/src, crates/jolt-riscv, crates/jolt-program, jolt-sdk, jolt-platform: every SIMD hit is about the HOST prover's field arithmetic (NEON/AVX2/AVX-512 in `jolt-field`), none about the guest ISA. No statement that RVV is planned. Item "RVV roadmap": not found.

### A3. Guest memory size (counted-from-code + asserted)
- common/src/constants.rs:21-31:
  ```
  pub const RAM_START_ADDRESS: u64 = 0x8000_0000;
  pub const DEFAULT_HEAP_SIZE: u64 = 1024 * 1024 * 32;
  pub const DEFAULT_STACK_SIZE: u64 = 4096;
  ...
  pub const DEFAULT_MAX_TRUSTED_ADVICE_SIZE: u64 = 4096;
  pub const DEFAULT_MAX_UNTRUSTED_ADVICE_SIZE: u64 = 4096;
  pub const DEFAULT_MAX_INPUT_SIZE: u64 = 4096;
  pub const DEFAULT_MAX_OUTPUT_SIZE: u64 = 4096;
  pub const DEFAULT_MAX_TRACE_LENGTH: u64 = 1 << 24;
  ```
  All are per-guest macro attributes (`#[jolt::provable(heap_size = ..., max_trace_length = ..., max_input_size = ...)]`, book/src/usage/troubleshooting.md:14,30; quickstart.md:56).
- The proof-system bound on address space is 64-bit: book/src/how/architecture/ram.md:29-31 — "Layout admission requires `heap_end <= 2^64 - 8` and `lowest_address + 8 * max_ram_K <= 2^64`, where `max_ram_K` is the maximum admitted power-of-two-padded RAM domain".
- RAM is checked per 8-byte doubleword: ram.md:15 — "We treat each 8-byte-aligned doubleword in the guest memory as one "cell" for the purposes of memory checking."
- RAM domain K is sized by the highest touched address and the program image, rounded to a power of two — crates/jolt-prover/src/config.rs:102-112:
  ```
  let ram_k = touched
      .checked_add(1)
      .map(|words| words.max(image_end))
      .and_then(u64::checked_next_power_of_two)
      .and_then(|domain| usize::try_from(domain).ok())
      .ok_or(ProverError::Unsupported {
          reason: "RAM domain does not fit the host address space",
      })?;
  ```
- **derived**: 8 GB of weights = 8·2^30 B / 8 B per cell = 2^30 cells, so K ≥ 2^30 (2^31 once stack/heap/code are added and it rounds up). Nothing in the code forbids K = 2^30–2^31; no test or benchmark in the repo uses a K that large (largest published runs are Fibonacci at 2^30 cycles with tiny memory).

### A4. Trace length: single monolithic proof; largest shipped configuration 2^31 (Akita) ; largest benchmarked 2^30 (asserted)
- No continuations: book/src/roadmap/streaming.md:5-7 — "The way other zkVMs address this issue is a technique commonly referred to as continuations. One breaks the CPU execution into ``shards'' ... Jolt is amenable to a different approach that we call the streaming prover. For arbitrarily long CPU executions, the Jolt prover can keep its memory usage bounded to a few GBs (plus the space required to simply run the program itself) without SNARK recursion."
- streaming.md:21 — "Today, the Jolt prover is not streaming, using under 2 GB of memory per million cycles proved. Work to "stream-ify" the prover is underway."
- Partial streaming exists as an opt-in profile flag at HEAD (book/src/usage/profiling/zkvm_profiling.md:61-125): "`profile --backend optimized --streaming instruction-input` opts into the stage-3 instruction-input streaming kernel ... The full trace remains resident, and the cap bounds the dense state of each kernel that takes it, not the process."
- Default per-guest ceiling: `DEFAULT_MAX_TRACE_LENGTH: u64 = 1 << 24` (constants.rs:31); raised with `max_trace_length`.
- Akita: book/src/how/akita.md:73 — "The default K=16 catalog covers traces through `2^31` cycles."
- Akita one-hot layout limit: akita.md:46-48 — "The streaming witness uses a `u64` mask to distinguish selected address zero from an empty row, so the layout rejects more than 64 trace columns."
- Largest runs the project publishes: Fibonacci at padded 2^30 (640,000,770 trace rows) with Akita, and 2^28 (160,000,770 rows) with Dory nightly; one Dory 2^30 probe (section E).
- scripts/bench/README.md:140-142 — "Fibonacci/Dory `2^30` is omitted for time, not an observed memory failure: its 153.502 GiB RSS is below the supplied target MemTotal of 188.408 GiB".
- "trace rows" are not RISC-V instructions: scripts/bench/README.md:280-282 — "`trace_rows` is the modular trace's `proof_len()` before padding, not a raw RISC-V instruction count. `padded_trace_rows` is the actual `ProverConfig.trace_length`, including the minimum size."
- Padding to a power of two: crates/jolt-prover/src/config.rs:49-51 — "Select the protocol's padded trace domain: the smallest power of two holding every executed row".
- **derived**: 10^12 rows ≈ 2^39.9, i.e. 2^40 padded. That is 2^9 = 512 times the largest configuration the shipped Akita catalog covers (2^31) and 2^10 = 1024 times the largest published run (2^30).

