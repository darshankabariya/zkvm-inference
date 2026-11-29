# RISC Zero zkVM: primary-source evidence (collected 20 Nov 2026)

> Evidence file collected on 20 Nov 2026 by an automated reader working from public sources only.
> Quotes are verbatim from the cited source at the cited commit or date. `<scratch>` stands for a local
> working folder that is not part of this repository. Which figures were re-checked by hand is listed in
> `docs/06-sources.md`. This file is partial: sections E to G (throughput, recursion, accelerators) were not written.

All facts below were fetched at the time of writing. Nothing is filled from memory.
Grades: `counted-from-code` (read in the source at a pinned commit), `asserted` (vendor statement),
`third-party` (statement by someone other than RISC Zero; who is named), `derived` (my arithmetic, shown).

## 0. Versions and commits read

| What | Value | Source |
|---|---|---|
| Repo default branch | `main` | `gh api repos/risc0/risc0` (pushed_at 2026-11-12T21:23:16Z) |
| Head of `main` read | `5e1be36a7fcadf98f341e348d9314e5f1d519046` (2026-11-12T21:23:13Z) "Cleanup: drop stale files, forks and xtasks superseded by bump (#3840)" | `gh api repos/risc0/risc0/commits/main` |
| Latest non-prerelease | `v3.1.0`, published 2026-11-10T23:26:01Z, tag commit `22c5fb90522cb4d9427d4af6c05e747d20be2b7f` | `gh api repos/risc0/risc0/releases`, `.../tags` |
| main vs v3.1.0 | main is 7 commits ahead, 297 files changed, none under `risc0/circuit`, `risc0/zkp/`, `risc0/zkvm/src` (docs, README, rzup, xtask only) | `gh api repos/risc0/risc0/compare/v3.1.0...5e1be36` |
| Crate versions at head | `risc0-zkvm` 3.1.0, `risc0-circuit-rv32im` 4.1.0, `risc0-circuit-recursion` 4.1.0, `risc0-circuit-keccak` 4.1.0, `risc0-zkp` 3.0.6, `risc0-bigint2` 1.4.14, `risc0-groth16` 3.0.6 | https://github.com/risc0/risc0/blob/5e1be36a7fcadf98f341e348d9314e5f1d519046/Cargo.toml (lines 63-88) |
| Circuit identifier | `ProtocolInfo(*b"RV32IM:v2rev3___")` | https://github.com/risc0/risc0/blob/5e1be36a7fcadf98f341e348d9314e5f1d519046/risc0/circuit/rv32im/src/zirgen/info.rs#L23 |
| Circuit source (DSL) | "The circuits are generated from [zirgen v3.1.0](https://github.com/risc0/zirgen/tree/v3.1.0)." zirgen tag `v3.1.0` = `37d5d7c49b98cba9065bbf2d4fa73a53d05507a6`; zirgen main head `66c77b6dc911d9f63cc31786ed6510349f94a404` (2026-11-11) is 1 commit ahead, touching only `BOOTSTRAP.md`, `README.md` | v3.1.0 release notes (`gh api repos/risc0/risc0/releases/tags/v3.1.0`); `gh api repos/risc0/zirgen/compare/v3.1.0...66c77b6` |
| Other lines | A prerelease `v5.0.0-rc.1` exists (published 2026-01-15, branch `release-5.0`, commit `1983e18b3e367ca3ea411caaf4463166820ace76`, empty release notes). Not the default branch; not read. | `gh api repos/risc0/risc0/releases` |

Context on v3.1.0 (release notes, 2026-11-10): "This release fixes multiple soundness and zero-knowledge issues in the RISC Zero zkVM proof system. [...] The rv32im and recursion circuits are regenerated (`risc0-circuit-rv32im` 4.1.0, `risc0-circuit-recursion` 4.1.0), the rv32im seal format and circuit identifier changed, and the control root is new."

Shallow clone used for grepping: `<scratch>/risc0-src` (HEAD 5e1be36a7fcadf98f341e348d9314e5f1d519046). Nothing was built or run from it.

URL prefix used below: `R0 = https://github.com/risc0/risc0/blob/5e1be36a7fcadf98f341e348d9314e5f1d519046` and `ZG = https://github.com/risc0/zirgen/blob/66c77b6dc911d9f63cc31786ed6510349f94a404` (identical to tag v3.1.0 for all `.zir` files).

---

## A. Guest ISA and limits

### A1. ISA = RV32IM, no other extensions

- Doc (asserted), `R0/website/api_versioned_docs/version-3.1/zkvm/zkvm-specification.md` lines 22-36 (also live at https://dev.risczero.com/api/zkvm/zkvm-specification):
  > "The zkVM implements the `RV32IM` instruction set. This is the `RV32I` base instruction along with the multiplication (`M`) feature. We do not implement `CRS` instructions. [...] We do not implement loads or stores to unaligned addresses. So all addresses must be multiples of `0x4` and all code must be mapped to addresses divisible by `0x4`."
  > "We extend the `RV32IM` ISA by using the `ECALL` instruction. We do this in order to add instructions that are specific to zero knowledge computing."
  > "The zkVM runs programs using a single-thread environment without preemption, so there is also no support for atomic instructions."
- Code (counted-from-code), decoder `R0/risc0/circuit/rv32im/src/execute/rv32im.rs` lines 225-290: the `match (decoded.opcode, decoded.func3, decoded.func7)` table has arms only for opcodes `0b0110011` (R-type incl. M: Mul, MulH, MulHSU, MulHU, Div, DivU, Rem, RemU), `0b0010011` (I-type arith), `0b0000011` (Lb, Lh, Lw, LbU, LhU), `0b0100011` (Sb, Sh, Sw), `0b0110111` (Lui), `0b0010111` (Auipc), `0b1100011` (branches), `0b1101111` (Jal), `0b1100111` (JalR), `0b1110011` (Mret, Eany). Everything else:
  ```rust
  _ => Ok(ctx
      .trap(Exception::IllegalInstruction(decoded.insn, line!()))?
      .then_some(InsnKind::Invalid)),
  ```
- No compressed (C) extension, line 302-305:
  ```rust
  if word & 0x03 != 0x03 {
      ctx.trap(Exception::IllegalInstruction(word, 0))?;
      return Ok(());
  }
  ```
- Guest target triple: `const RISC0_TARGET_TRIPLE: &str = "riscv32im-risc0-zkvm-elf";` (`R0/risc0/build/src/lib.rs#L56`); atomics are compiled away with `"passes=lower-atomic"` (same file, line 458).
- Floating point (asserted), `R0/website/api_versioned_docs/version-3.1/zkvm/optimization.md`: "The RISC Zero zkVM does not implement the RISC-V floating point instructions. As a result, all floating point operations are emulated in software. In contrast to integer operations that take 1-2 cycles, floating point operations can take 60-140 cycles for basic operations such as add, subtract, multiply, and divide."

### A2. RVV / SIMD: not supported

- counted-from-code: the decoder above has no arm for the vector opcode space (OP-V `0b1010111`, vector load/store under `0b0000111`/`0b0100111`); such words fall to the `IllegalInstruction` default arm. `InsnKind` (same file, lines 108-165) has 48 variants: 45 RV32I/M instructions (37 base + 8 M), plus `Eany`, `Mret`, `Invalid`.
- No doc sentence mentioning "vector", "RVV" or "SIMD" was found: `grep -rniE "\brvv\b|simd|vector extension|vector instruction|rv32imv|zve|\bV extension"` over `website/api_versioned_docs/version-3.1`, `website/docs`, `website/api`, `README.md` returned zero hits, and the same search over `risc0/circuit/rv32im/src/execute`, `risc0/zkvm/platform`, `risc0/zkvm/src/guest` returned zero hits. So "RVV unsupported" is counted from the decoder, not from a vendor statement.
- Note: the doc sentence "We do not implement loads or stores to unaligned addresses" is narrower than the code. `step_load` (rv32im.rs lines 456-507) loads the aligned word and extracts a byte with `let shift = 8 * (addr.0 & 3);`, so `lb`/`lbu` work at any byte address; only `lh`/`lhu` at odd addresses and `lw` at non-multiple-of-4 addresses trap (`Exception::LoadAddressMisaligned`).

### A3. Address space and maximum guest memory

- counted-from-code, `R0/risc0/circuit/rv32im/src/execute/platform.rs` lines 18-33:
  ```rust
  pub const WORD_SIZE: usize = 4;
  pub const PAGE_BYTES: usize = 1024;
  pub const MEMORY_BYTES: u64 = 1 << 32;
  pub const MEMORY_PAGES: usize = (MEMORY_BYTES / PAGE_BYTES as u64) as usize;
  pub const MERKLE_TREE_DEPTH: usize = MEMORY_PAGES.ilog2() as usize;
  ...
  pub const ZERO_PAGE_END_ADDR: ByteAddr = ByteAddr(0x0001_0000);
  pub const USER_START_ADDR: ByteAddr = ZERO_PAGE_END_ADDR;
  pub const USER_END_ADDR: ByteAddr = ByteAddr(0xc000_0000);
  pub const KERNEL_START_ADDR: ByteAddr = USER_END_ADDR;
  pub const KERNEL_END_ADDR: ByteAddr = ByteAddr(0xff00_0000);
  ```
- `R0/risc0/zkvm/platform/src/memory.rs` lines 15-16: `pub const GUEST_MIN_MEM: usize = 0x0000_4000;` / `pub const GUEST_MAX_MEM: usize = 0xC000_0000;`
- Doc (asserted), zkvm-specification.md memory-layout table: "`0x00010000 - 0xBFFFFFFF` | ~3 GB | User Memory | Contains code, heap, and stack of the guest program"; "`0xC0000000 - 0xFF000000` | ~1 GB | Kernel Memory".
- Vendor blog (asserted, archived): "R0VM 2.0 introduces 3GB of user memory, a 15x increase over our previous release." (RISC Zero, "Introducing R0VM 2.0", Thursday, April 10, 2025; live URL now 404, read at https://web.archive.org/web/20250410174555/https://risczero.com/blog/introducing-R0VM-2.0)
- derived: user memory = 0xC000_0000 - 0x0001_0000 = 3,221,225,472 - 65,536 = 3,221,159,936 bytes (about 3.0 GiB). **A guest cannot hold 8 GB of data in memory**; the whole address space is 2^32 bytes = 4 GiB and data loads are restricted to user memory in user mode (`check_data_load`, `R0/risc0/circuit/rv32im/src/execute/r0vm.rs` lines 779-783: `addr >= ZERO_PAGE_END_ADDR && self.is_machine_mode() || is_user_memory(addr)`).

### A4. Segment size (cycles = trace rows, power of two)

- Default: `pub const DEFAULT_SEGMENT_LIMIT_PO2: usize = 20;` (`R0/risc0/circuit/rv32im/src/execute/mod.rs#L39`), used when the env does not set one (`R0/risc0/zkvm/src/host/server/exec/executor.rs` lines 186-189).
- Bounds: `R0/risc0/zkp/src/lib.rs` lines 35-38:
  ```rust
  pub const MIN_CYCLES_PO2: usize = 13;
  pub const MIN_CYCLES: usize = 1 << MIN_CYCLES_PO2; // 8K
  pub const MAX_CYCLES_PO2: usize = 24;
  pub const MAX_CYCLES: usize = 1 << MAX_CYCLES_PO2; // 16M
  ```
  and `ExecutorEnvBuilder::segment_limit_po2` doc (`R0/risc0/zkvm/src/host/client/env.rs` lines 178-190): "Given value must be between [risc0_zkp::MIN_CYCLES_PO2] and [risc0_zkp::MAX_CYCLES_PO2] (inclusive)." and "Memory consumption is roughly linear with the segment size, so lowering this value by 1 will cut memory consumpton by about half."
- Largest segment the *default* verifier accepts: `R0/risc0/zkvm/src/receipt.rs` lines 895-899:
  ```rust
  /// Maximum segment size, as a power of two (po2) that the default verifier parameters will accept.
  ///
  /// A default of 21 was selected to reach a target of 97 bits of security under our analysis. Using
  /// a po2 higher than 21 shows a degradation of 1 bit of security per po2, to 94 bits at po2 24.
  pub const DEFAULT_MAX_PO2: usize = 22;
  ```
  (the comment says 21, the constant is 22: internal inconsistency in the source.)
- Usable rows per segment: `segment_threshold = segment_limit - max_insn_cycles` with `MAX_INSN_CYCLES: usize = 25_000` for po2 >= 15 (`R0/risc0/circuit/rv32im/src/lib.rs` lines 45-49; `R0/risc0/circuit/rv32im/src/execute/executor.rs` lines 225-227), and `segment_cycles() = self.user_cycles + self.pager.cycles + RESERVED_CYCLES` (executor.rs lines 456-458) with `RESERVED_CYCLES = LOOKUP_TABLE_CYCLES + CONTROL_DONE_CYCLES = ((1 << 8) + (1 << 16)) / 16 + 1` (platform.rs lines 23-25).
  - derived: RESERVED_CYCLES = (256 + 65,536)/16 + 1 = 4,112 + 1 = 4,113 rows.
  - derived: at po2 = 20 a segment is cut once user + paging + 4,113 > 1,048,576 - 25,000 = 1,023,576, i.e. at most about 1,019,463 rows of user + paging cycles per 2^20-row segment (97.2%).
- Third-party-facing guidance on GPU memory per segment size (Boundless docs, archived repo `boundless-xyz/docs` @ `8c5699e4b75b2e146263be03d2b657a0e71f42c9`, `provers/bento.mdx`): "1 million cycles requires 9~10GB of GPU VRAM / 2 million cycles requires 17~18GB of GPU VRAM / 4 million cycles requires 32~34GB of GPU VRAM"; `provers/performance-optimization.mdx` table: VRAM 8GB -> `SEGMENT_SIZE` max 19; 16GB -> 20; 20GB -> 21; 40GB -> 22.

---

## B. Proof system

| Parameter | Value | Quote / code | Source |
|---|---|---|---|
| Field | BabyBear, p = 15 * 2^27 + 1 = 2,013,265,921 | `pub const P: u32 = 15 * (1 << 27) + 1;` and "Support for the finite field of order `15 * 2^27 + 1`, and its degree 4 extension field." | `R0/risc0/core/src/field/baby_bear.rs` lines 17-19, 84 |
| Extension degree | 4, modulus x^4 + 11 | `const EXT_SIZE: usize = 4;` "The irreducible polynomial `x^4 + 11` was chosen because `11` is the simplest choice of `BETA` for `x^4 + BETA` that makes this polynomial irreducible." | same file lines 375, 382-384 |
| Arithmetization | AIR-style STARK with a second (auxiliary/accum) trace = RAP; DEEP-ALI + FRI | "The core of the proof system is [STARK]-based, implementing [DEEP-ALI & FRI]." "Compared to [ethSTARK], our protocol adds an additional round of interaction to support constraints beyond basic AIR constraints. [...] These enhancements are described well in [From AIRs to RAPs]." | `R0/website/docs/proof-system/proof-system-sequence-diagram.md` lines 11, 37-40 (live: https://dev.risczero.com/proof-system/proof-system-sequence-diagram) |
| Max constraint degree | 5 (hard-coded in the soundness calculator); validity polynomial split in 4 | `// FIXME: get from circuit instead of hard-coding` / `let max_degree = 5.0;` / `let num_segment_polynomials = max_degree - 1.0;` | `R0/risc0/zkp/src/prove/soundness.rs` lines 172-179 |
| Commitment hash | Poseidon2 over BabyBear by default; SHA-256 and Blake2b suites also registered | `hashfn: "poseidon2".to_string(),` in `ProverOpts::default()`; verifier suites `("blake2b".into(), ...), ("poseidon2".into(), Poseidon2HashSuite::new_suite()), ("sha-256".into(), Sha256HashSuite::new_suite())`; segment verify uses `Poseidon2HashSuite::new_suite()` | `R0/risc0/zkvm/src/host/client/prove/opts.rs#L86`; `R0/risc0/zkvm/src/receipt.rs` lines 935-937; `R0/risc0/circuit/rv32im/src/lib.rs#L79` |
| Rate / blowup | rate 1/4, blowup 4 | `/// Inverse of Reed-Solomon Expansion Rate` / `pub const INV_RATE: usize = 4;` | `R0/risc0/zkp/src/lib.rs` lines 45-46 |
| FRI queries | 50 | `/// 50 FRI queries is sufficient to achieve our security target of 97 bits (conjectured security)` / `pub const QUERIES: usize = 50;` | `R0/risc0/zkp/src/lib.rs` lines 40-41 |
| FRI folding | 16, stop at degree 256 | `const FRI_FOLD_PO2: usize = 4;` `pub const FRI_FOLD: usize = 1 << FRI_FOLD_PO2;` `const FRI_MIN_DEGREE: usize = 256;` | `R0/risc0/zkp/src/lib.rs` lines 48-54 |
| ZK padding rows | 1024 | `pub const ZK_CYCLES: usize = 1024;` | `R0/risc0/zkp/src/lib.rs#L42` |
| Security bits (code) | 97 bits conjectured (Toy Problem Conjecture) at 2^20; 95 at 2^24 | "RISC Zero's on-chain verifier contracts target 97 bits of conjectured soundness, using the Toy Problem Conjecture. This target assumes a SEGMENT_SIZE of 2^20 cycles. Increasing SEGMENT_SIZE to the maximum of 2^24 cycles reduces the result to 95 bits of conjectured soundness." | `R0/risc0/zkp/src/prove/soundness.rs` lines 25-29 |
| Security bits (doc) | RISC-V prover 96; recursion prover 99; STARK-to-SNARK 99+ | "Soundness is often quantified in terms of \"[bits]\" — our [on-chain verifier contracts][Verifier Contract] target 96 bits of security." Table rows: "RISC-V Prover \| Random Oracle Model, Toy Problem Conjecture \| 96 \| Yes", "Recursion Prover \| ... \| 99 \| Yes", "STARK-to-SNARK Prover \| ... \| 99+ \| No" | `R0/website/api_versioned_docs/version-3.1/security-model.md` lines 61-67 (live: https://dev.risczero.com/api/security-model) |

- derived: FRI query term alone = rate^queries = (1/4)^50 = 2^-100 (`let fri_error = RHO.powi(crate::QUERIES as i32);`, soundness.rs line 105); the 97/96 figures add the lookup/permutation and constraint terms.
- **Contradiction inside the vendor material**: 96 bits (security-model.md) vs 97 bits (zkp/src/lib.rs, soundness.rs) vs "97 at po2 21, 94 bits at po2 24" (receipt.rs comment) vs "95 bits" at 2^24 (soundness.rs). All are *conjectured* soundness, not proven.
- The formal write-up (`R0/website/static/proof-system-in-detail.tex`, last changed 2023-10-11 per `gh api repos/risc0/risc0/commits?path=...`) states lines 231-232, 272-274: "$\mathbb{F}=\mathbb{F}_{2^{31} - 2^{27} + 1}$, known commonly as the Baby Bear field." "$\mathbb{K}$ is a degree $\mathsf{e}=4$ extension of $\mathbb{F}$." "In our system, $t_i=16$ for all $i$." "$\mathsf{n_{queries}}=50$ is the number of FRI queries" "$\mathsf{d_{final}}=256$ is the degree at which we terminate our FRI algorithm." It describes the older (v1) circuit with HMAC-SHA-256 Fiat-Shamir and PLONK/PLOOKUP grand products; the FRI parameters match the current code.

---

## C. Trace cost per instruction (rv32im v2 circuit, `RV32IM:v2rev3___`)

### C1. Every RV32IM instruction is exactly one cycle = one trace row

- counted-from-code, executor: `R0/risc0/circuit/rv32im/src/execute/executor.rs` lines 553-560:
  ```rust
  #[inline(always)]
  fn on_insn_end(&mut self, _kind: InsnKind) -> Result<()> {
      self.inc_user_cycles(1, None);
  ```
  `on_insn_end` is called once per decoded instruction for every `InsnKind` via `Emulator::step` -> `ctx.on_normal_end(kind)` (`R0/risc0/circuit/rv32im/src/execute/rv32im.rs` lines 307-309) -> `self.ctx.on_insn_end(kind)` (`R0/risc0/circuit/rv32im/src/execute/r0vm.rs` lines 732-734). `_kind` is unused: there is no per-opcode cycle table.
- counted-from-code, prover witness generation: `R0/risc0/circuit/rv32im/src/prove/witgen/preflight.rs` lines 548-553 and 439-441:
  ```rust
  fn on_insn_end(&mut self, kind: InsnKind) -> Result<()> {
      self.add_cycle_insn(CycleState::Decode, self.pc.0, kind);
      self.user_cycle += 1;
      self.user_cycles += 1;
      Ok(())
  }
  ...
  _ => {
      self.add_cycle(state, pc, insn.major(), insn.minor(), 0, Back::None);
  }
  ```
  `add_cycle` pushes one `RawPreflightCycle` (one row) per call (lines 372-399).
- counted-from-code, circuit DSL (zirgen v3.1.0): `ZG/zirgen/circuit/rv32im/v2/dsl/top.zir` lines 80-95, one row selects one of 13 "major" arms:
  ```
  major_onehot := OneHot<13>(major);
  inst_result := major_onehot ->! (
    Misc0(cycle, inst_input), Misc1(cycle, inst_input), Misc2(cycle, inst_input),
    Mul0(cycle, inst_input), Div0(cycle, inst_input), Mem0(cycle, inst_input), Mem1(cycle, inst_input),
    Control0(cycle, inst_input), ECall0(cycle, inst_input), Poseidon0(cycle, inst_input),
    Poseidon1(cycle, inst_input), Sha0(cycle, inst_input), BigInt0(cycle, inst_input)
  );
  ```
  (comments elided). Each arm does fetch + decode + operand read + execute + write-back in that single row.

| Instruction | Cycles (rows) | Circuit arm (major, minor) | DSL evidence |
|---|---|---|---|
| `lb` | 1 (+ paging if the page is not yet loaded in this segment) | Mem0 (5, 0) | `ZG/.../inst_mem.zir` lines 49-65: `component Mem0(cycle: Reg, inst_input: InstInput) { DoCycleTable(cycle); input := MemLoadInput(cycle, inst_input); output := inst_input.minor_onehot -> ( OpLB(input), OpLH(input), OpLW(input), OpLBU(input), OpLHU(input), ...); WriteRd(cycle, input.ii, input.decoded, 1, output); ...` |
| `lbu` | 1 (+ paging) | Mem0 (5, 3) | same; `OpLBU` lines 113-119 |
| `lw` (aligned) | 1 (+ paging) | Mem0 (5, 2) | same; `OpLW` lines 106-111: `input.addr.low0 = 0; input.addr.low1 = 0; input.data` |
| `mul` | 1 | Mul0 (3, 2) | `ZG/.../inst_mul.zir` lines 22-38, `OpMUL` lines 61-65 |
| `add` | 1 | Misc0 (0, 0) | `ZG/.../inst_misc.zir` lines 29-43, `OpADD` lines 89-92 |
| `addi` | 1 | Misc0 (0, 7) | same, `OpADDI` lines 126-129 |
| `and` | 1 | Misc0 (0, 4) | same, `OpAND` lines 109-112: `SimpleOp(input, Denorm(BitwiseAnd(input.rs1, input.rs2)))` |
| `bne` | 1 | Misc1 (1, 6) | same, lines 45-59, `OpBNE` lines 164-168 |
| `srli` | 1 | Div0 (4, 2) | `ZG/.../inst_div.zir` lines 22-38, `OpSRLI` lines 147-151: `shift_mul := DynPo2(input.decoded.rs2); DoDiv(input.rs1, shift_mul, 0, 0).quot` (a right shift is proved as a division by 2^k in the same row) |

(major, minor) come from the enum values in `R0/risc0/circuit/rv32im/src/execute/rv32im.rs` lines 108-165 (`Add = 0`, `And = 4`, `AddI = 7`, `Bne = 14`, `Mul = 26`, `SrlI = 34`, `Lb = 40`, `Lw = 42`, `LbU = 43`) with `major = kind / 8`, `minor = kind % 8` (`preflight.rs` lines 693-701).

- Memory transactions inside one row (counted from the DSL): a load row does `DecodeInst` -> `MemoryRead` of the instruction word (`inst.zir` lines 25-34), `ReadReg` rs1 (`MemoryRead`), `MemoryRead` of the data word, and `WriteRd` (`MemoryWrite`) = 3 reads + 1 write. A register-register row (`add`, `mul`, `and`, `bne`) does instruction fetch + 2 register reads (1 if rs1 == rs2) + 1 write (branches write to a dummy location: `write_addr := ... + (1 - do_write) * 64 + reg`, `inst.zir` lines 70-76). Registers are memory-mapped words (`USER_REGS_ADDR = 0xffff_0080`, platform.rs line 35).

- derived for the workload's inner loop "load weight byte, load activation byte, multiply, add, pointer bump, branch": `lb` + `lb` + `mul` + `add` + `addi` + `bne` = 6 rows; with two pointer bumps (`addi` x2) = 7 rows. Per 10^12 iterations: 6 x 10^12 to 7 x 10^12 user cycles, before paging and per-segment overhead. This is my count of the instruction sequence named in the brief, not a compiler output.

### C2. **Contradiction: the published optimization guide still gives the old (v1 circuit) cycle counts**

`R0/website/api_versioned_docs/version-3.1/zkvm/optimization.md` (live: https://dev.risczero.com/api/zkvm/optimization; file last changed 2026-11-11 in commit `d7708ddbde9b9521c9ffae6c12b8889bd11d0243`, which only fixed links) says:
> "Addition, comparison, jump, shift left, load and store all take one cycle."
> "Bitwise operations (AND, OR, XOR), division, remainder, and shift right take two cycles."

and its appendix table lists `SRLI ... | 2`, `AND rd,rs1,rs2 ... | 2`, `XOR ... | 2`, `DIV ... | 2`, `MUL ... | 1`, `ADD ... | 1`, `ADDI ... | 1`, `BNE ... | 1`, `LB ... | 1 if paged-in 1095 to 5131 otherwise`, `LW ... | 1 if paged-in 1095 to 5131 otherwise`.

The code at the same commit charges 1 cycle for `and` and `srli` (C1) and 322 + 13 per node for paging (D). The doc numbers match none of the constants in the v2 executor; I treat the doc as stale and the code as authoritative for v3.1.0. For the brief's instruction list the two sources agree on `lb/lbu`, `lw`, `mul`, `add`, `addi`, `bne` = 1 cycle and disagree on `and` and `srli` (doc: 2, code: 1).

The same doc also says: "When the read or store address is not a multiple of 4 bytes, the operation is much more expensive. In a simple benchmark, reading an unaligned `u32` value costs 12 cycles, versus 1 cycle for an aligned read." (a software effect of the compiler emitting byte loads; the circuit itself traps on a misaligned `lw`).

### C3. Trace width

- counted-from-code, `R0/risc0/circuit/rv32im/src/zirgen/defs.rs.inc` (whole file, 12 lines):
  ```
  set_field!(BabyBear);
  define_buffer_list! {
  all: [accum,code,data,global,mix,test,],
  rows: [accum,code,data,test,],
  taps: [accum,code,data,],
  globals: [global,mix,],}
  define_tap_buffer! {accum, /*count=*/103, /*groupId=*/0}
  define_tap_buffer! {code, /*count=*/1, /*groupId=*/1}
  define_tap_buffer! {data, /*count=*/211, /*groupId=*/2}
  define_global_buffer! {global, /*count=*/91}
  define_global_buffer! {mix, /*count=*/36}
  define_buffer! {test, /*count=*/211}
  ```
- `R0/risc0/circuit/rv32im/src/zirgen/taps.rs` lines 5578-5581: `group_begin: &[0, 119, 120, 793],` `combos_count: 5,` `reg_count: 315,` `tot_combo_backs: 20,` and `group_names: &["accum", "code", "data"]`.
- `R0/risc0/circuit/rv32im/src/zirgen/info.rs` lines 26, 29: `const OUTPUT_SIZE: usize = 91;` `const MIX_SIZE: usize = 36;`
- Buffers are allocated as `rows = cycles` x `cols = REGCOUNT_*` (`R0/risc0/circuit/rv32im/src/prove/witgen/mod.rs` lines 152-174: `MetaBuffer::new("code", hal, cycles, REGCOUNT_CODE, false)`, `MetaBuffer::new("data", hal, cycles, REGCOUNT_DATA, true)`, `MetaBuffer::new("accum", hal, cycles, REGCOUNT_ACCUM, true)`); `global` and `mix` are single-row.
- So per row: **code (control) 1 + data 211 + accum 103 = 315 BabyBear columns**; plus 91 global and 36 mix values per segment (not per row). Tap count (column, row-offset pairs opened): accum 119, code 1, data 673, total 793 (from `group_begin`).
- derived: main-trace cells for one po2 = 20 segment = 2^20 x 315 = 330,301,440 BabyBear elements before the 4x low-degree extension; 4x LDE = 1,321,205,760 elements (5.28 GB at 4 bytes each). This is arithmetic from the widths, not a published memory figure.
- derived: 315 columns per instruction row, so the 6-row inner loop above occupies 6 x 315 = 1,890 committed base-field cells (7 rows: 2,205).

---

## D. Memory checking

### D1. Scheme

- Two layers (counted-from-code):
  1. **Within a segment**: an offline memory-checking argument over (address, cycle, value) tuples, with LogUp-style accumulators in the `accum` columns. `ZG/zirgen/circuit/rv32im/v2/dsl/mem.zir` lines 5-12, 24-31, 65-75, 83-93:
     > "Memory at this level is addressed by word (so an address in the entire 4GB space fits in a single field element). Each memory address holds two field elements (a ValU32) which represent the high and low short of a word."
     > "Because we use 'paged' memory, we also need to verify that paging behavior is correct. That is: we need to be sure that the VM pages in memory before using it, and that dirty values are paged out. To do this, we add a 'kind' to each memory transaction which is one of: PageIn, Read, Write, PageOut."
     ```
     argument MemoryArg(count: Val, addr: Val, cycle: Val, data: ValU32) { ... MemoryDelta(addr, cycle, dataLow, dataHigh, count); }
     component MemoryIO(memCycle: Val, addr: Val) {
       ret := GetMemoryTxn(addr);
       public oldTxn := MemoryArg(-1, addr, ret.prevCycle, ret.prevData);
       public newTxn := MemoryArg(1, addr, memCycle, ret.data);
       ...
     component IsForward(io: MemoryIO) { IsCycle(io.newTxn.cycle - 1 - io.oldTxn.cycle); }
     ```
     Each access removes the previous (addr, prevCycle, prevData) tuple and adds (addr, cycle, data); ordering is enforced by a lookup of the cycle difference in a cycle table (`CycleArg` / `DoCycleTable`, `inst.zir` lines 17-23). Range checks use U8/U16 lookup tables (`lookups.zir`). The accumulator pass is described in `ZG/zirgen/dsl/passes/Passes.td` lines 129-133: "Identifies the major mux of a circuit (if any), collects all of the arguments it contains, allocates accum registers for them, and generates an evaluation function to compute a LogUp-style grand sum."
     The lookup tables themselves cost rows in every segment: `LOOKUP_TABLE_CYCLES: usize = ((1 << 8) + (1 << 16)) / 16` = 4,112 rows (platform.rs line 23; `fini()` in preflight.rs lines 264-312 emits them).
  2. **Across segments**: memory is a Merkle tree of 1 KiB pages hashed with Poseidon2; each segment pages in what it touches and pages out what it dirtied, proving the pre/post state roots. `R0/risc0/circuit/rv32im/src/prove/witgen/preflight.rs` lines 151-202 (`read_pages` -> `Poseidon2::read_node` / `read_page`; `write_pages` -> `write_page` / `write_node`; `read_root`, `write_root`).
- Vendor rationale (asserted, archived blog "Designing high-performance zkVMs", Friday, September 06, 2024, https://web.archive.org/web/20240907101225/https://risczero.com/blog/designing-high-performance-zkVMs): "In order to implement a zkVM with continuations, we need to choose between running one permutation argument per segment or running a single permutation argument that spans many segments." / "This approach introduces a bit of overhead due to paging costs, but it saves us from a number of headaches in the context of horizontally scaling our proving infrastructure." / "Compared to V1, we're expecting a 2x reduction in the size of the circuit, due to a more efficient memory argument, better compiler technology, and various minor design improvements."
- The docs page `proof-system-sequence-diagram.md` still describes the v1 design ("The permutation argument is currently implemented as a grand product accumulator argument, as in PLONK. We plan to change this to a log derivative accumulator argument in the next version of the circuit."); the v2 circuit read here is that next version.

### D2. Page size and paging cost (counted-from-code)

`R0/risc0/circuit/rv32im/src/execute/pager.rs` lines 28-58:
```rust
pub const PAGE_WORDS: usize = PAGE_BYTES / WORD_SIZE;

const LOAD_ROOT_CYCLES: u32 = 1;
const RESUME_CYCLES: u32 = 2;
const SUSPEND_CYCLES: u32 = 2;
const STORE_ROOT_CYCLES: u32 = 1;

const POSEIDON_PAGING: u32 = 1;
const POSEIDON_LOAD_IN: u32 = 2;
const POSEIDON_DO_OUT: u32 = 1;
const POSEIDON_EXTERNAL: u32 = 8;
const POSEIDON_INTERNAL: u32 = 1;
const POSEIDON_ENTRY: u32 = 1;
pub(crate) const POSEIDON_BLOCK_WORDS: u32 = 8;
pub(crate) const POSEIDON_PAGE_ROUNDS: u32 = PAGE_WORDS as u32 / POSEIDON_BLOCK_WORDS;

pub(crate) const PAGE_CYCLES: u32 = POSEIDON_PAGING + 10 * POSEIDON_PAGE_ROUNDS + POSEIDON_DO_OUT;

pub(crate) const NODE_CYCLES: u32 =
    POSEIDON_PAGING + POSEIDON_LOAD_IN + POSEIDON_EXTERNAL + POSEIDON_INTERNAL + POSEIDON_DO_OUT;

pub(crate) const RESERVED_PAGING_CYCLES: u32 = LOAD_ROOT_CYCLES + POSEIDON_ENTRY + POSEIDON_PAGING
    + RESUME_CYCLES + SUSPEND_CYCLES + POSEIDON_ENTRY + POSEIDON_PAGING + STORE_ROOT_CYCLES;

const NUM_PAGES: usize = 4 * 1024 * 1024;
```
- Page size: `PAGE_BYTES = 1024` (1 KiB = 256 words). 2^32 / 2^10 = 2^22 = 4,194,304 pages; Merkle depth 22.
- derived: `POSEIDON_PAGE_ROUNDS` = 256 / 8 = 32; **PAGE_CYCLES = 1 + 10 x 32 + 1 = 322**; **NODE_CYCLES = 1 + 2 + 8 + 1 + 1 = 13**; RESERVED_PAGING_CYCLES = 1 + 1 + 1 + 2 + 2 + 1 + 1 + 1 = 10 per segment.
- Page-in (first touch of a page in a segment), lines 512-521 and 524-545:
  ```rust
  fn page_in(&mut self, page_idx: u32) -> Result<()> {
      ...
      self.cycles += PAGE_CYCLES;
      self.trace_page_in(PAGE_CYCLES);
      self.fixup_costs(node_idx(page_idx), PageState::Loaded);
  ```
  `fixup_costs` walks from the leaf to the root (`node_idx /= 2`) and for every *internal* node not yet loaded adds `NODE_CYCLES`; if the goal is `Dirty` it adds another `NODE_CYCLES` per node not yet dirty.
- Page-out (first write to a page in a segment), lines 445-458: `if state == PageState::Loaded { self.cycles += PAGE_CYCLES; self.trace_page_out(PAGE_CYCLES); self.fixup_costs(node_idx, PageState::Dirty); ...}`. Only dirty pages are paged out; a page that is only read pays page-in only.
- derived per-event cost:
  - page-in, all 22 ancestors already loaded: 322 rows; with k new ancestors: 322 + 13k; worst case (first page of a segment) 322 + 13 x 22 = 608 rows.
  - page-out of a loaded page: 322 + 13 x (ancestors not yet dirty), at most 322 + 286 = 608.
  - a page that is read then written in a segment: page-in + page-out = 644 to 1,216 rows.
- derived, N distinct read-only pages touched in one segment: rows = 322 N + 13 x (number of distinct internal nodes on their root paths) + 10. For N contiguous pages forming an aligned power-of-two block, internal nodes = (N - 1) inside the block + (22 - log2 N) above it, so rows = 322 N + 13 (N - 1 + 22 - log2 N) + 10, which tends to **335 rows per 1 KiB page = 0.327 rows per byte** (335 / 1024). Example: N = 1,024 pages (1 MiB) -> 322 x 1024 + 13 x (1023 + 12) + 10 = 329,728 + 13,455 + 10 = 343,193 rows, i.e. 32.7% of a 2^20-row segment just to make 1 MiB readable.
- derived ceiling: with at most about 1,019,463 non-reserved rows in a po2 = 20 segment (A4) and 335 rows per read-only page, one segment can page in at most about 1,019,463 / 335 = 3,043 pages = 2.97 MiB even if it executes nothing else. A po2 = 22 segment (4,194,304 - 25,000 - 4,113 = 4,165,191 rows) tops out at about 12,433 pages = 12.1 MiB.
- derived, re-reading: paging is per segment, so data that is read in S different segments is paged in S times. A weight page read once and never again costs 335 rows once; 8 GiB of weights read once = 8 x 2^30 / 1024 pages x 335 = 8,388,608 x 335 = 2.81 x 10^9 rows (cannot be literal, because 8 GiB does not fit in the 3 GiB user space; see A3).
- **Contradiction with the published guide** (asserted, `optimization.md` v3.1, section "Paging"): "A page-in or page-out operation takes between 1094 and 5130 cycles; 1130 cycles on average." and "If a program were to iterate over memory in sequence, it would cost on average 1130 cycles per page, or 1.35 cycles per byte." and "For efficiency, data in memory is split into 1 kB pages." The page size agrees; the cycle numbers do not match any constant in the v2 pager (322 / 13). I treat the doc as describing the v1 circuit. The same doc also says "An exception to this rule is the last segment, where no paging out occurs"; the v2 pager charges page-out at first write regardless of segment (pager.rs lines 453-458).

### D3. Large read-only memory / program data

- There is no ROM or separate program table: the program is loaded into the same paged RAM image and instruction fetch is an ordinary memory read. Doc (asserted): "Note as well that the address of the program counter must be paged-in, as instructions are loaded from memory." (`optimization.md`); DSL: `DecodeInst` does `load_inst := MemoryRead(cycle, pc_addr);` (`inst.zir` lines 25-34). The `code` (control) buffer is 1 column wide and the verifier comment says "We don't have a `code' buffer to verify" (`R0/risc0/circuit/rv32im/src/lib.rs` line 60).
- Image setup (asserted): "The [Image ID] is constructed by loading the RISC-V binary file into the zkVM memory, and then recording a Merkle snapshot of the full machine state." (`proof-system-sequence-diagram.md` lines 28-29). So constant data linked into the ELF is committed by the image ID and is paged in on demand at the D2 cost; it is not free.
- Only vendor advice found for big inputs (asserted, `optimization.md`): "If you are writing a guest with a large input, and only part of it is needed for the computation, consider splitting it into some notion of a chunks and building it as a Merkle tree." and "when you need to read and work with data as raw bytes (or words), it is more efficient to use `env::read_slice`".
- Host input path limits (counted-from-code): `pub const MAX_IO_BYTES: u32 = 1024;` `pub const MAX_IO_WORDS: u32 = 4;` (platform.rs lines 135-136): one host-read ecall moves at most 1,024 bytes, and the word path stores `MAX_IO_WORDS` = 4 words per cycle (`ecall_read`, r0vm.rs lines 453-566). Input read this way is not authenticated by the image ID; the guest must hash it to bind it.
- Nothing was found that states a special mechanism for large read-only memory (no "ROM", "read-only segment" or "immutable page" optimisation in the v3.1 docs or in `pager.rs`): **not found**.

<!-- APPEND-ANCHOR -->
