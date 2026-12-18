# SP1 (Succinct) evidence file: cost of proving a transformer forward pass on one GPU

> Evidence file collected on 20 Nov 2026 by an automated reader working from public sources only.
> Quotes are verbatim from the cited source at the cited commit or date. `<scratch>` stands for a local
> working folder that is not part of this repository. Which figures were re-checked by hand is listed in
> `docs/06-sources.md`. 

Collected 20 Nov 2026. Every fact below was fetched that day. Nothing is filled from memory.

## 0. What was read

- Repo: https://github.com/succinctlabs/sp1 , default branch `main`.
- Commit read: `0cd151a8d7beaaad4ad245c8f37515d6b4f72597` (committer date 2026-11-19T01:10:28Z, "feat(sdk): add StdinTooLarge proof request error (#3040)"). Shallow clone at `<scratch>/sp1-src` (never built or run).
- Version at that commit: workspace `version = "6.10.0"` (`Cargo.toml` line 2); file `SP1_CIRCUIT_VERSION` contains `v6.1.0`. Latest release tag: `v6.10.0`, published 2026-10-23T15:31:08Z, commit `d83ed91f96701209613720708f36ffce0e98ed33` (from `gh api repos/succinctlabs/sp1/releases`).
- "SP1 Hypercube" = SP1 V6. Docs intro page (https://docs.succinct.xyz/docs/sp1/introduction, fetched 20 Nov 2026, page shows no date): "SP1 V6 introduces Hypercube, a new multilinear proof system".
- Code links below use the form `https://github.com/succinctlabs/sp1/blob/0cd151a8d7beaaad4ad245c8f37515d6b4f72597/<path>#L<line>`; written as `<path>:<line> @0cd151a`.
- Docs pages (docs.succinct.xyz) carry no page date and the sitemap has no `lastmod`; they are cited as "fetched 20 Nov 2026".
- Grades: asserted = vendor statement; counted-from-code = read from the repo at the commit above; measured-by-third-party = measured by someone outside Succinct (named).

---

## A. Guest ISA and limits

### A1. ISA = RV64IM, no vector/SIMD, atomics lowered

- `crates/build/src/lib.rs:17 @0cd151a`: `pub const DEFAULT_TARGET: &str = "riscv64im-succinct-zkvm-elf";`
- `crates/build/src/lib.rs:28-36 @0cd151a` (clang flags for C guests): `"--target=riscv64-unknown-none-elf", "-march=rv64im", "-mabi=lp64", "-ffreestanding", "-fno-builtin", ...`
- `crates/build/src/command/utils.rs:52-58 @0cd151a`: rustc flag `"passes=lower-atomic"` (atomics are lowered; no A extension).
- `crates/core/executor/src/program.rs:86 @0cd151a`: `/// Disassemble a RV64IM ELF to a program that be executed by the VM.`
- Docs, https://docs.succinct.xyz/docs/sp1/hypercube/ (fetched 20 Nov 2026): "The goal of the SP1 Hypercube Protocol is to prove the correctness of a program in the RISC V (RV64IM) instruction set."
- Opcode enum, `crates/core/executor/src/opcode.rs:46-153 @0cd151a`: 53 variants, `ADD = 0 ... LUI = 49, ECALL = 50, EBREAK = 51, UNIMP = 52`. It holds RV64I + M + the W variants (ADDW, SUBW, SLLW, SRLW, SRAW, MULW, DIVW, DIVUW, REMW, REMUW) and LD/SD/LWU. There is no vector, float, compressed or atomic opcode. Undecodable instructions become `Instruction::unimp()` (`crates/core/executor/src/disassembler/rrs.rs:55-56, 330-362, 451`).
- RVV / SIMD: **not found as a supported feature**. Evidence of absence: target `riscv64im`, `-march=rv64im`, and the opcode enum above. The only "vector" hits in the docs are host-side AVX for the CPU prover (https://docs.succinct.xyz/docs/sp1/generating-proofs/hardware-acceleration: "SP1 can achieve significant CPU performance improvements through AVX vector instruction extensions").
- Blog (asserted), https://blog.succinct.xyz/sp1-hypercube-is-now-live-on-mainnet/ (published 2026-02-19): "we've mathematically verified all 62 RISC-V opcodes against the official RISC-V Sail specification."

### A2. Memory / address space

- Proof-side address width 48 bits: `crates/primitives/src/consts.rs:8 @0cd151a`: `pub const MAXIMUM_MEMORY_SIZE: u64 = (1u64 << 48) - 1;` Addresses are 3 limbs of 16 bits in every memory column struct (for example `pub addr: [T; 3]` in `crates/core/machine/src/memory/local.rs`), and `crates/core/machine/src/operations/address.rs:52`: "The memory address is constrained to be `>= 2^16` and less than 2^48."
- Guest heap default 2^37 bytes (128 GiB), settable up to 2^48: `crates/zkvm/entrypoint/build.rs:9-14 @0cd151a`:
  ```rust
  let max_memory: u64 = if let Some(s) = option_env!("SP1_ZKVM_MAX_MEMORY") {
      s.parse().expect("SP1_ZKVM_MAX_MEMORY must be a valid integer!")
  } else {
      1 << 37
  };
  assert!(max_memory <= 1u64 << 48, "SP1_ZKVM_MAX_MEMORY must not exceed 2^48");
  ```
  Reserved input region default `1 << 34` (16 GiB), env `SP1_ZKVM_INPUT_REGION_SIZE` (same file, lines 16-20).
- Executor address tracking is 40 bits: `crates/core/executor/src/vm/memory.rs:13-14 @0cd151a`: "The address space is 40 bits, and we store a single bit for each 8 bye aligned address. `const LOG_MAX_ADDR: usize = 40;`" and `crates/primitives/src/consts.rs:10-11`: "The maximum log2 size of native executor's memory `pub const MAX_JIT_LOG_ADDR: usize = 40;`".
- Host RAM limit of the executor, default 24 GiB, configurable: `crates/core/executor/src/opts.rs:46-51 @0cd151a`:
  ```rust
  /// Default memory limit for SP1 programs, note this value has different semantics
  /// on different implementation. For native executor, it is the limit on total
  /// process memory(resident set size, or RSS) of this entire child process. For
  /// portable executor, it is merely the limit on created memory entries. This
  /// means the actual memory usage for portable executor will exceed this limit.
  pub const DEFAULT_MEMORY_LIMIT: u64 = 24 * 1024 * 1024 * 1024;
  ```
  read from env `MEMORY_LIMIT` (same file, lines 121-124).
- Docs, https://docs.succinct.xyz/docs/sp1/writing-programs/proof-aggregation (fetched 20 Nov 2026): "By default, the executor stops a program that uses more than 24 GiB of host RAM. For local proving, you can change this limit with the MEMORY_LIMIT environment variable."
- Memory is word addressed (8-byte words): `crates/core/executor/src/vm/gas.rs:208-209`: "// Round down to the nearest 8-byte aligned address. `let addr = if addr > 31 { addr & !0b111 } else { addr };`". A `Word` is "An array of four u16 limbs to represent a 64-bit value." (`crates/hypercube/src/word.rs:16`).
- Program size limit: `crates/core/executor/src/program.rs:27-28 @0cd151a`: "/// The maximum number of instructions in a program. `pub const MAX_PROGRAM_SIZE: usize = 1 << 22;`"
- Can a guest hold 8 GB of data? Counted from code: yes in address-space terms (default heap 2^37 bytes, proof-side 2^48, executor 2^40). The default host limit of 24 GiB RSS is the binding default. A statement from Succinct that an 8 GB guest was run: **not found**.

### A3. Shard size

- Shards are cut by trace area and table height, not by a fixed cycle count. `crates/core/executor/src/opts.rs:9-16 @0cd151a`:
  ```rust
  const MAX_SHARD_SIZE: usize = 1 << 24;

  /// The trace area threshold for a shard.
  pub const ELEMENT_THRESHOLD: u64 = (1 << 28) + (1 << 27);
  /// The height threshold for a shard.
  pub const HEIGHT_THRESHOLD: u64 = 1 << 22;
  /// Whether shards default to the full [`ELEMENT_THRESHOLD`] on 24 GB-class GPUs.
  pub const DEFAULT_FULL_SIZE_SHARDS: bool = false;
  ```
  `shard_size` field doc (line 81): "The size of a shard in terms of cycles. Used for estimating event counts when allocating records." Default `MAX_SHARD_SIZE` = 2^24 (env `SHARD_SIZE`); `local_gpu_opts()` also sets `log2_shard_size = 24`.
- Cut rule, `crates/core/executor/src/vm/shapes.rs:240-244 @0cd151a`:
  ```rust
  pub fn check_shard_limit(&self) -> bool {
      !self.is_commit_on
          && (self.trace_area >= self.sharding_threshold.element_threshold
              || self.max_height >= self.sharding_threshold.height_threshold)
  }
  ```
- Per-chip row cap 2^22: `crates/prover/src/components.rs:16-19 @0cd151a`: `pub const CORE_LOG_STACKING_HEIGHT: u32 = 21; pub const CORE_MAX_LOG_ROW_COUNT: usize = 22; const_assert!(HEIGHT_THRESHOLD <= (1 << CORE_MAX_LOG_ROW_COUNT));`
- GPU dependence, `sp1-gpu/crates/prover_components/src/builder.rs:34-52 @0cd151a`:
  ```rust
  let gpu_memory_gb: usize = (((cuda_memory_info().unwrap().1 as f64) / gb).ceil() as usize) + 4;
  if gpu_memory_gb < 24 {
      panic!("Unsupported GPU memory: {gpu_memory_gb}, must be at least 24GB");
  }
  let shard_threshold = if !opts.full_size_shards && gpu_memory_gb <= 30 {
      ELEMENT_THRESHOLD - (1 << 26) - (1 << 25) - (1 << 24)
  } else {
      ELEMENT_THRESHOLD
  };
  ```
- Docs, https://docs.succinct.xyz/docs/sp1/hypercube/ (fetched 20 Nov 2026): "the computation is divided into \"shards\", consisting of roughly 2^22 RISC V instructions each."
- Derived: ELEMENT_THRESHOLD = 2^28 + 2^27 = 268,435,456 + 134,217,728 = **402,653,184** trace cells. Reduced threshold on GPUs reporting <= 30 GB (after the +4): 402,653,184 - 67,108,864 - 33,554,432 - 16,777,216 = **285,212,672** cells. HEIGHT_THRESHOLD = **4,194,304** rows in any one chip.

---

## B. Proof system

- Field: KoalaBear, p = 2^31 - 2^24 + 1. `crates/primitives/src/lib.rs:28-31 @0cd151a`: `pub type SP1Field = KoalaBear;` / "// The extension field in SP1: the degree-4 binomial extension of `SP1Field` with polynomial x^4-3. `pub type SP1ExtensionField = BinomialExtensionField<SP1Field, 4>;`". Docs security model (https://docs.succinct.xyz/docs/sp1/security/security-model, fetched 20 Nov 2026): "SP1 Hypercube utilizes the Poseidon2 hash function over the Koalabear field P=2^31-2^24+1."
- Extension degree: 4 for challenges (above). Separately, a degree-7 extension is used only for the elliptic curve of the global memory argument (see D).
- Arithmetization: per-instruction AIR tables ("chips"), multilinear, sumcheck based (zerocheck) + LogUp-GKR lookups + "jagged" PCS over stacked BaseFold. Docs https://docs.succinct.xyz/docs/sp1/hypercube/ list the sub-protocols: "Zerocheck Protocol ... Jagged PCS https://eprint.iacr.org/2025/917 ... LogUp GKR https://eprint.iacr.org/2023/1284 ... Basefold https://eprint.iacr.org/2024/1571 ... Multiset Hash". Docs https://docs.succinct.xyz/docs/sp1/hypercube/shards: "The Hypercube proof-system is a (multilinear) polynomial based interactive oracle proof (IOP). ... committing to a single polynomial that contains the entire trace (as a concatenation of the columns), and then using an adapter, called the Jagged Polynomial Commitment Scheme (PCS)". Docs https://docs.succinct.xyz/docs/sp1/hypercube/pcs: "This is the standard Basefold, the multilinear version of FRI."
- Code: `crates/hypercube/src/verifier/config.rs:11-14 @0cd151a`: "/// The basefold configuration (field, extension field, challenger, tensor commitment scheme) /// for SP1. `pub type SP1BasefoldConfig = Poseidon2KoalaBear16BasefoldConfig;`". Shard proof fields (`crates/hypercube/src/prover/shard.rs:782-789`): `main_commitment, opened_values, logup_gkr_proof, evaluation_proof, zerocheck_proof, public_values`. There is one main-trace commitment; no permutation-trace commitment.
- Constraint degree: `crates/hypercube/src/chip.rs:16-17 @0cd151a`: "/// The maximum constraint degree for a chip. `pub const MAX_CONSTRAINT_DEGREE: usize = 3;`". No next-row constraints: `crates/prover/scripts/gen_soundcalc_toml.rs:166`: `# SP1 has no "next row" constraints.`
- Hash: Poseidon2 over KoalaBear, width 16. Docs security model: "The Poseidon2 is parameterized with a width of 16 field elements and SBOX degree of 3. There are 8 external rounds with and 20 internal rounds." `gen_soundcalc_toml.rs:150-153`: `protocol_family = "JAGGED"`, `field = "KoalaBear^4"`, `hash_size_bits = 248`.
- Rate / blowup, `crates/primitives/src/fri_params.rs:5-7,17-18 @0cd151a`: `pub const CORE_LOG_BLOWUP: usize = 2; pub const RECURSION_LOG_BLOWUP: usize = 2; pub const SP1_SHRINK_WRAP_POW_BITS: usize = 22;` `pub const SHRINK_LOG_BLOWUP: usize = 3; pub const WRAP_LOG_BLOWUP: usize = 3;` So core rate = 1/4.
- Security target and queries, same file lines 44-59:
  ```rust
  pub const SP1_TARGET_BITS_OF_SECURITY: usize = 100;
  pub const SP1_PROOF_OF_WORK_BITS: usize = 16;
  ...
  // For unique decoding, we need to query at least half the symbols in the codeword.
  let rate = 1.0 / (1 << log_blowup) as f64;
  let half_rate_plus_half = 0.5 + (rate / 2.0);
  (-((SP1_TARGET_BITS_OF_SECURITY - grinding_bits) as f64) / half_rate_plus_half.log2()).ceil()
  ```
  Derived query count for core: rate = 0.25; 0.5 + 0.125 = 0.625; log2(0.625) = -0.67807; (100 - 16) / 0.67807 = 123.88; ceil = **124 queries**.
- Other grinding: `crates/hypercube/src/verifier/shard.rs:41`: `pub const GKR_GRINDING_BITS: usize = 12;`; `slop/crates/basefold/src/verifier.rs:16`: `pub const BATCH_GRINDING_BITS: usize = 5;`
- Stated security (asserted): docs security model: "SP1 Hypercube does not rely on proximity gap conjectures. Rather, it relies on proximity gap theorems established in (https://eprint.iacr.org/2020/654.pdf), while operating in the unique decoding regime. The FRI parameters are available at crates/primitives/src/fri_params.rs." and for the memory-argument curve: "the selected elliptic curve provides at least 100 bits of security against known attacks." The only number for the hash-based part is the code constant `SP1_TARGET_BITS_OF_SECURITY = 100`.
- Zero knowledge (asserted, same page): "While our implementations of Groth16 and PLONK are zero-knowledge, individual STARK proofs in SP1 do not currently satisfy the zero-knowledge property."
- Audit scope caveat, `slop/README.md @0cd151a`: "As of November 2025, only the jagged, BaseFold, stacked BaseFold, and sumcheck **verifiers** are audited."

---

## C. Trace cost per instruction

### C1. There is no CPU chip. One instruction = one row in one opcode chip

- Docs https://docs.succinct.xyz/docs/sp1/hypercube/shards: "The computation trace is logically set in tables, where each table corresponds to one of the RISC V instructions (e.g., ADDI, MUL, LSHIFT, etc)."
- Opcode to chip map, `crates/core/executor/src/vm/shapes.rs:353-389 @0cd151a`:
  ```rust
  Opcode::ADD => RiscvAirId::Add,
  Opcode::ADDI => RiscvAirId::Addi,
  Opcode::ADDW => RiscvAirId::Addw,
  ...
  Opcode::XOR | Opcode::OR | Opcode::AND => RiscvAirId::Bitwise,
  Opcode::SLT | Opcode::SLTU => RiscvAirId::Lt,
  Opcode::MUL | Opcode::MULH | Opcode::MULHU | Opcode::MULHSU | Opcode::MULW => { RiscvAirId::Mul }
  ...
  Opcode::SLL | Opcode::SLLW => RiscvAirId::ShiftLeft,
  Opcode::SRLW | Opcode::SRAW | Opcode::SRL | Opcode::SRA => RiscvAirId::ShiftRight,
  Opcode::LB | Opcode::LBU => RiscvAirId::LoadByte,
  Opcode::LH | Opcode::LHU => RiscvAirId::LoadHalf,
  Opcode::LW | Opcode::LWU => RiscvAirId::LoadWord,
  Opcode::LD => RiscvAirId::LoadDouble,
  ...
  Opcode::BEQ | Opcode::BNE | Opcode::BLT | Opcode::BGE | Opcode::BLTU | Opcode::BGEU => { RiscvAirId::Branch }
  ```
  Special cases in `handle_instruction` (lines 268-281): ALU with rd = x0 goes to `AluX0`; load with rd = x0 goes to `LoadX0`.
- Immediate forms, `crates/core/executor/src/disassembler/rrs.rs @0cd151a`: `process_addi` -> `Opcode::ADDI` (line 130-132); `process_addiw` -> `Opcode::ADDW` (386-388); `process_andi` -> `Instruction::from_i_type(Opcode::AND, ...)` (158-160); `process_srli` -> `Instruction::from_i_type_shamt(Opcode::SRL, ...)` (174-176); `process_ld` -> `Opcode::LD` (406-408); `process_lbu` -> `Opcode::LBU` (214-216); `process_mul` -> `Opcode::MUL` (297-299); `process_mulw` -> `Opcode::MULW` (415-417); `process_bne` -> `Opcode::BNE` (238-240).
- Each opcode chip carries its own CPU state and register-access columns: for example `AddCols` = `state: CPUState<T>`, `adapter: RTypeReader<T>`, `add_operation: AddOperation<T>`, `is_real: T` (`crates/core/machine/src/alu/add_sub/add.rs:46-63`). `CPUState` = `clk_high, clk_16_24, clk_0_16, pc: [T; 3]` = 6 columns (`crates/core/machine/src/adapter/state.rs:27-32`).

### C2. SP1's own cost table (the best source)

- File `crates/core/executor/src/artifacts/rv64im_costs.json @0cd151a`. Meaning of the number, `crates/hypercube/src/chip.rs:151-161`:
  ```rust
  /// Returns the cost of a row in the chip.
  pub fn cost(&self) -> u64 {
      let preprocessed_cols = self.preprocessed_width();
      let main_cols = self.width();
      (preprocessed_cols + main_cols) as u64
  }
  ```
  So cost = preprocessed columns + main columns per row. The table is checked against the machine by test `core_air_cost_consistency` (`crates/core/machine/src/riscv/mod.rs:1762-1770`).
- File `crates/core/executor/src/artifacts/rv64im_complexity.json` = number of constraints per chip (test `core_air_complexity_consistency`, same file lines 1772-1785: `chip.num_constraints as u64, expected`).
- Entries quoted verbatim from the two JSON files (supervisor mode = normal programs; the `...User` chips are for the experimental untrusted-program mode):

| Instruction | Chip (`RiscvAirId`) | `rv64im_costs.json` (cols/row) | `rv64im_complexity.json` (constraints) |
|---|---|---|---|
| lb / lbu | `"LoadByte"` | 47 | 32 |
| ld | `"LoadDouble"` | 39 | 24 |
| lh/lhu, lw/lwu | `"LoadHalf"`, `"LoadWord"` | 44, 44 | 33, 33 |
| mul (and mulh*, mulw) | `"Mul"` | 82 | 61 |
| add | `"Add"` | 33 | 16 |
| addi | `"Addi"` | 30 | 15 |
| addw / addiw | `"Addw"` | 36 | 21 |
| sub | `"Sub"` | 33 | 16 |
| bne (all branches) | `"Branch"` | 45 | 49 |
| srl / srli / sra / srai (+W) | `"ShiftRight"` | 69 | 78 |
| sll / slli | `"ShiftLeft"` | 65 | 69 |
| and / andi / or / xor | `"Bitwise"` | 51 | 20 |
| slt / sltu | `"Lt"` | 44 | 42 |
| sb, sd | `"StoreByte"`, `"StoreDouble"` | 50, 39 | 32, 23 |
| ALU with rd = x0 | `"AluX0"` | 34 | 17 |
| div/rem | `"DivRem"` | 246 | 348 |
| jal, jalr, lui/auipc | `"Jal"`, `"Jalr"`, `"UType"` | 31, 35, 31 | 24, 26, 19 |
| ecall | `"SyscallInstrs"` | 65 | 93 |

- Shared / system chips from the same files:

| Chip | cols/row | constraints | Rows |
|---|---|---|---|
| `"Program"` | 17 | 0 | one per program instruction (preprocessed), not per cycle |
| `"Byte"` | 13 | 0 | 2^16 per shard (`BYTE_NUM_ROWS`) |
| `"Range"` | 3 | 0 | 2^17 per shard (`RANGE_NUM_ROWS`) |
| `"MemoryLocal"` | 20 | 4 | one per distinct word first touched in the shard |
| `"Global"` | 241 | 216 | two per `MemoryLocal` row; one per global init/finalize row; one per deferred syscall |
| `"MemoryGlobalInit"` | 30 | 31 | one per word initialised (whole program) |
| `"MemoryGlobalFinalize"` | 30 | 31 | one per word finalised (whole program) |
| `"MemoryBump"` | 15 | 5 | 32 rows each time the high 24 bits of clk change |
| `"StateBump"` | 14 | 8 | occasional |

- Only three chips have preprocessed columns (`grep "fn preprocessed_width"` in `crates/core/machine/src`: `bytes/trace.rs`, `program/trusted.rs`, `range/trace.rs`). For every opcode chip the cost number is main columns only.
  - Program: preprocessed `pc: [T; 3]` + `InstructionCols` (opcode, op_a, op_b: Word, op_c: Word, op_a_0, imm_b, imm_c = 13) = 16, plus 1 main multiplicity column = 17 (`crates/core/machine/src/program/trusted.rs:22-35`, `program/instruction.rs:9-33`).
  - Byte: 7 preprocessed (`b, c, and, or, xor, ltu, msb`) + 6 multiplicity = 13 (`crates/core/machine/src/bytes/columns.rs`).
  - Range: 2 preprocessed (`a, bits`) + 1 multiplicity = 3 (`crates/core/machine/src/range/columns.rs`).
- Permutation / lookup columns: none are committed. Lookups ("interactions") are proven by LogUp-GKR over the main trace (`prove_logup_gkr` in `crates/hypercube/src/prover/shard.rs:696-705`; `gen_soundcalc_toml.rs`: `logup_type = "multivariate"`). The cost table therefore has no permutation term.

### C3. Column counts cross-checked against the Rust structs (all @0cd151a)

Building blocks: `CPUState` 6; `RegisterAccessCols` = `prev_value: Word` 4 + `RegisterAccessTimestamp {prev_low, diff_low_limb}` 2 = 6; `MemoryAccessCols` = `prev_value: Word` 4 + `MemoryAccessTimestamp {prev_high, prev_low, compare_low, diff_low_limb, diff_high_limb}` 5 = 9 (`crates/core/machine/src/memory/consistency/columns.rs`); `RTypeReader` = op_a 1 + 6 + op_a_0 1 + op_b 1 + 6 + op_c 1 + 6 = 22 (`adapter/register/r_type.rs:33-41`); `ITypeReader` = 1 + 6 + 1 + 1 + 6 + `op_c_imm: Word` 4 = 19 (`adapter/register/i_type.rs:28-35`); `ALUTypeReader` = 1 + 6 + 1 + 1 + 6 + `op_c: Word` 4 + 6 + imm_c 1 = 26 (`adapter/register/alu_type.rs:34-43`); `AddressOperation` = `AddrAddOperation.value: [T; 3]` + `top_two_limb_inv` = 4.

- `AddCols` (`alu/add_sub/add.rs:46-63`): 6 + 22 + `AddOperation.value: Word` 4 + is_real 1 = **33**.
- `AddiCols` (`alu/add_sub/addi.rs:47-62`): 6 + 19 + 4 + 1 = **30**.
- `LoadByteColumns` (`memory/instructions/load/load_byte.rs:48-84`): 6 + 19 + 4 + 9 + offset_bit 3 + selected_limb 1 + selected_limb_low_byte 1 + selected_byte 1 + msb 1 + is_lb 1 + is_lbu 1 = **47**.
- `LoadDoubleColumns` (`memory/instructions/load/load_double.rs:47-65`): 6 + 19 + 4 + 9 + is_real 1 = **39**.
- `MulCols` (`alu/mul/mod.rs:46-76`): 6 + 22 + `a: Word` 4 + `MulOperation` 45 + 5 selectors = **82**. `MulOperation` (`operations/mul.rs:35-63`): `carry: [T; 16]` + `product: [T; 16]` + `b_lower_byte` 4 + `c_lower_byte` 4 + b_msb 1 + c_msb 1 + product_msb 1 + b_sign_extend 1 + c_sign_extend 1 = 45. The product is computed over 8-bit limbs of a 128-bit result.
- `BranchColumns` (`control_flow/branch/columns.rs:19-49`): 6 + 19 + next_pc 3 + 6 selectors + is_branching 1 + `LtOperationSigned` 10 = **45**.
- `ShiftRightCols` (`alu/sr/mod.rs:48-108`): 6 + 26 + a 4 + b_msb 1 + srw_msb 1 + c_bits 6 + 4 (sra_msb_v0123, v_0123, v_012, v_01) + lower_limb 4 + higher_limb 4 + limb_result 4 + shift_u16 4 + 5 selectors = **69**.
- `BitwiseCols` (`alu/bitwise/mod.rs:50-71`): 6 + 26 + `BitwiseU16Operation` 16 (b_low_bytes 4 + c_low_bytes 4 + byte results 8) + 3 selectors = **51**.

All eight agree with `rv64im_costs.json`.

### C4. Lookups (interactions) per row, manual count from the `eval` code (not asserted by any file; may be off by a small number)

Per row: `CPUState::eval` = receive_state + send_state + 2 byte lookups = 4 (`adapter/state.rs:71-103`). Register access = 2 byte lookups (timestamp) + 1 Memory send + 1 Memory receive = 4 (`air/memory.rs:118-216, 332-360`). Memory access = 2 byte lookups + 2 Memory = 4 (`air/memory.rs:20-65, 262-327`). Program lookup = 1. `RTypeReader`/`ALUTypeReader` = 1 + 3 x 4 = 13; `ITypeReader` = 1 + 2 x 4 = 9.

| Chip | Count | Breakdown |
|---|---|---|
| Add | 21 | 4 + 13 + 4 u16 range checks |
| Addi | 17 | 4 + 9 + 4 |
| LoadByte | 23 | 4 + 9 + address 4 + memory 4 + 1 u8 pair + 1 MSB |
| LoadDouble | 21 | 4 + 9 + address 4 + memory 4 |
| Mul | 52 | 4 + 13 + 35 (8 for b,c bytes; 2 MSB; 1 product MSB; 16 carry; 8 product byte pairs) |
| Branch | 19 | 4 + 9 + 3 (compare) + 3 (next_pc range) |
| ShiftRight | 29 | 4 + 13 + 1 + 8 + 3 |
| Bitwise | 25 | 4 + 13 + 8 byte ops |

### C5. Prover gas formula (code at this commit)

- `crates/core/executor/src/vm/gas.rs:95-98 @0cd151a`:
  ```rust
  let (complexity, trace_area) = self.get_costs();
  // Use integer arithmetic to avoid f64 precision warnings
  // 0.3 * trace_area + 0.1 * complexity ≈ (3 * trace_area + complexity) / 10
  let gas = (3 * trace_area + complexity) / 10;
  ```
- `crates/core/executor/src/report.rs:15-17, 74-80 @0cd151a`:
  ```rust
  /// This constant is chosen for backwards compatibility with the V4 gas model: with this factor,
  /// the gas costs of op-succinct blocks in V6 will approximately match those in V4.
  const GAS_NORMALIZATION_FACTOR: u64 = 191;
  ...
  /// Normalize the internal gas so that op-succinct blocks have approximately the same gas
  /// on v4 and v6.
  pub fn gas(&self) -> Option<u64> {
      self.gas.map(|g| g * 10 / GAS_NORMALIZATION_FACTOR)
  }
  ```
- So reported gas (PGU) = (3 x trace_area + complexity) / 191, with trace_area = sum(rows x cols) and complexity = sum(rows x constraints).
- Per-cycle system rows in the gas model, `gas.rs:338-348`:
  ```rust
  let bump_clk_high_num_events = 32 * bump_clk_high as u64;
  self.system_chips_counts[RiscvAirId::MemoryBump] += bump_clk_high_num_events;
  self.system_chips_counts[RiscvAirId::MemoryLocal] += touched_addresses;
  self.system_chips_counts[RiscvAirId::StateBump] += needs_state_bump as u64;
  self.system_chips_counts[RiscvAirId::Global] += 2 * touched_addresses + syscall_sent as u64;
  self.system_chips_counts[RiscvAirId::SyscallCore] += syscall_sent as u64;
  ```
- Docs (asserted), https://docs.succinct.xyz/docs/sp1/optimizing-programs/prover-gas (fetched 20 Nov 2026): "Prover gas has been roughly calibrated to be of a similar magnitude to RISC-V cycle count." The same page describes the method as linear regression on shard shapes and mentions "SP1 V4"; that text does not match the v6 code above (see caveats).

### C6. Derived per-instruction gas (arithmetic; label: derived)

PGU per row = (3 x cols + constraints) / 191:
- LoadByte (3 x 47 + 32) = 173 -> 0.906
- LoadDouble (3 x 39 + 24) = 141 -> 0.738
- Mul (3 x 82 + 61) = 307 -> 1.607
- Add (3 x 33 + 16) = 115 -> 0.602
- Addi (3 x 30 + 15) = 105 -> 0.550
- Branch (3 x 45 + 49) = 184 -> 0.963
- ShiftRight (3 x 69 + 78) = 285 -> 1.492
- Bitwise (3 x 51 + 20) = 173 -> 0.906

Byte loop "lbu, lbu, mul, add, addi, bne" (6 instructions): columns 47 + 47 + 82 + 33 + 30 + 45 = **284 cells**; constraints 32 + 32 + 61 + 16 + 15 + 49 = 205; lookups 23 + 23 + 52 + 21 + 17 + 19 = 155; gas (3 x 284 + 205) / 191 = 1057 / 191 = **5.53 PGU per iteration** = 0.92 PGU per cycle. With a second pointer bump (7 instructions): 314 cells, 220 constraints, 1162 / 191 = 6.08 PGU.
If the compiler emits `mulw`/`addw` (32-bit accumulators): Mul stays 82; `Addw` is 36 cols, 21 constraints.

---

## D. Memory checking

### D1. Scheme

- Within a shard: offline memory checking through the shard's LogUp (interaction) argument. Each access sends the previous (timestamp, address, value) tuple and receives the new one, kind `Memory`, scope `Local`. `crates/core/machine/src/air/memory.rs:55-65 @0cd151a`: "// The previous values get sent with multiplicity = 1, for \"read\". `self.send(AirInteraction::new(prev_values, do_check.clone(), InteractionKind::Memory), InteractionScope::Local);` // The current values get \"received\", i.e. multiplicity = -1". Timestamp order is enforced with two range lookups on the difference (same file, lines 262-327).
- Registers use the same argument and the same address space: `memory/consistency/columns.rs:46-50`: "Register Access Timestamp. The register accesses use the same argument as the memory accesses, and shares the same space as the memory. ... we ensure that all register accesses have the high limb of the timestamp and previous timestamp to be equal. This is done through adding in a \"shadow\" read, through the `MemoryBump` chip."
- Across shards: multiset hash on an elliptic curve. Docs https://docs.succinct.xyz/docs/sp1/hypercube/global (fetched 20 Nov 2026): "To check consistency of memory between different shards, we utilize a multi-set hash function. ... For the global memory argument we use the classical offline memory-checking protocol of Blum et al. ... The multiset hash is obtained by using the Poseidon2 hash function to hash into an elliptic curve, and we use addition over the curve to combine hashes of different sets." Docs security model: "SP1 assumes that the discrete logarithm problem on the elliptic curve over the degree-7 extension of KoalaBear is computationally hard." Code: `crates/core/machine/src/global/mod.rs` uses `SepticCurve`, `SepticDigest`, `SepticExtension`.

### D2. Cost per memory access (inside the opcode chip row)

- 9 columns (`MemoryAccessCols`) + 2 Memory interactions + 2 byte lookups. Register access: 6 columns + 2 Memory interactions + 2 byte lookups. These are already inside the per-chip totals of C2.

### D3. Per-shard boundary cost for each distinct word touched in the shard

- One `MemoryLocal` row (20 columns; `NUM_LOCAL_MEMORY_ENTRIES_PER_ROW: usize = 1`, `memory/local.rs:24`) holding initial and final (clk, value) for the address; it sends two messages of kind `Global` (`memory/local.rs:294-312` and `338-356`; the two `InteractionKind::Global` sends are at lines 310 and 354).
- Each message is one row of the `Global` chip, 241 columns (`GlobalCols`: `message: [T; 8], kind, message_0_16bit_limb, message_0_8bit_limb, interaction: GlobalInteractionOperation<T>, is_real, is_receive, is_send, index, accumulation: GlobalAccumulationOperation<T>`, `global/mod.rs:59-72`).
- Sharding code, `crates/core/executor/src/vm/shapes.rs:179-188 @0cd151a`:
  ```rust
  // Increment for each touched address in memory local
  self.trace_area += touched_addresses * self.costs[RiscvAirId::MemoryLocal];
  ...
  // Increment for all the global interactions
  self.trace_area +=
      self.costs[RiscvAirId::Global] * (2 * touched_addresses + syscall_sent as u64);
  ```
- Derived: per distinct 8-byte word per shard = 20 + 2 x 241 = **502 cells**, 4 + 2 x 216 = 436 constraints, gas (3 x 502 + 436) / 191 = 1942 / 191 = **10.17 PGU**. A word holds 8 weight bytes, so a sequential scan of fresh weights costs 502 / 8 = 62.75 cells per weight byte for the boundary, against 284 / 1 cells per loop iteration.
- Registers: "// Assume that all registers will be touched in each shard. `local_mem_counts: 32`" (`shapes.rs:77-78`).

### D4. Whole-program boundary (global init / finalize)

- One `MemoryGlobalInit` row and one `MemoryGlobalFinalize` row (30 columns each, `MemoryInitCols`, `memory/global.rs:254-298`) per touched word, and each such row emits one `GlobalInteractionEvent`, that is one more `Global` row (241) (`memory/global.rs:118-144`). `crates/core/executor/src/opts.rs:220`: `let cost_per_memory = costs[&RiscvAirId::MemoryGlobalInit] + costs[&RiscvAirId::Global];`
- Derived: 30 + 241 = **271 cells per init row and per finalize row**.
- These events are deferred into separate memory shards: `opts.rs:230-234`: "// Allocate `2/3` of the trace area to the usual trace area. ... // Allocate `3/10` of the trace area to `MemoryGlobal` and `PageProtGlobal`."

### D5. Large read-only memory and program data

- Data in the ELF (memory image): no init rows, the initial multiset digest is part of the verifying key. `crates/hypercube/src/verifier/config.rs:76-77`: "/// The starting global digest of the program, after incorporating the initial memory. `pub initial_global_cumulative_sum: SepticDigest<C::F>,`"; computed by one curve lift per image word in `crates/core/executor/src/program.rs:170-194`. But every image word gets a finalize row, touched or not. `crates/core/machine/src/utils/prove.rs:142-143, 168-188 @0cd151a`:
  ```rust
  // Add all the finalize addresses to the touched addresses.
  touched_addresses.extend(minimal_executor.program().memory_image.keys().copied());
  ...
  // Initialize the memory addresses that were touched during execution.
  // We don't initialize the memory addresses that were in the program image, since they were
  // initialized in the MemoryProgram chip.
  let memory_init_events = touched_addresses
      .iter()
      .filter(|addr| !minimal_executor.program().memory_image.contains_key(*addr))
      .filter(|addr| !hint_addrs.contains(*addr))
      .map(|addr| MemoryInitializeFinalizeEvent::initialize(*addr, 0));
  ...
  // Finalize the memory addresses that were touched during execution.
  for addr in &touched_addresses {
  ```
- Data read from stdin (hints): init rows carry the hinted values ("// Initialize the all the hints written during execution. `record.global_memory_initialize_events.extend(hint_init_events);`", `prove.rs:159-167`), and the words also get finalize rows.
- There is no separate read-only memory table and no cheaper path for read-only data in the core machine. (The recursion machine is different; docs https://docs.succinct.xyz/docs/sp1/hypercube/recursion: "it is circuit based and so only requires a read-only memory argument".) A vendor statement about large read-only guest memory: **not found**.
- Derived for 8 GB of weights = 10^9 words: via stdin, 2 x 10^9 rows x 271 = 5.42 x 10^11 cells; via ELF image, 10^9 x 271 = 2.71 x 10^11 cells plus 10^9 curve lifts at setup. In shards of 402,653,184 cells: 5.42 x 10^11 / 4.03 x 10^8 = about 1,346 shard-equivalents (stdin) or about 673 (ELF image).
- Gas model gap: `ReportGenerator::add_global_init_and_finalize_counts` (`gas.rs:285-314`) would count these rows, but `grep -rn add_global_init_and_finalize_counts crates` finds only its definition, no caller, at this commit. Reported PGU therefore appears not to include global init/finalize rows.

---

## E. Published prover throughput on GPU

### E1. Vendor statements (asserted)

1. Docs for prover operators, https://docs.succinct.xyz/docs/provers/setup/faq (fetched 20 Nov 2026, no page date): "In our experience, we tend to observe ~2 million PGU/s of proving throughput per GPU node for higher performance GPUs (ex. RTX 4090/5090) and closer to 1m PGU/s for less powerful GPUs (ex. L4). Other factors such as GPU bandwidth / PCIe lane count, CPU cores/clock speed, CPU memory speed and network bandwidth can also affect overall performance." Context: SP1 Cluster, compressed proofs. Version not stated on the page; the example log beside it is dated 2025-09-10.
2. Same page, example bench output: "Running 1x Fibonacci Compressed for 5 million cycles... Completed after 5.969402833s ... Total Cycles: 5000000 | Aggregate MHz: 0.84" (log timestamp 2025-09-10; hardware not stated). Deployment pages show "Proof request completed after 6.531405385s ... Aggregate MHz: 0.77" (https://docs.succinct.xyz/docs/provers/setup/deployment/docker-compose) and "Proof request completed after 3.016538313s ... Aggregate MHz: 1.66" (https://docs.succinct.xyz/docs/provers/setup/deployment/kubernetes), both "Fibonacci Compressed for 5 million cycles", hardware not stated. These are small programs dominated by fixed overhead.
3. Same FAQ: "One proof keeps roughly 70 to 90 NVIDIA L4 GPUs busy. Faster GPUs reach the limit at a lower count." and "RTX 5090 and 4090 GPUs perform best. Use GPUs with at least 24 GB of VRAM." and "For SP1 v6, use a GPU with at least 24 GB of VRAM. More VRAM does not always improve performance."
4. Blog, https://blog.succinct.xyz/real-time-proving-16-gpus/ (published 2025-11-18, modified 2026-04-01): "The latest version of the SP1 Hypercube zkVM proves 99.7% of L1 Ethereum blocks on 16 NVIDIA RTX 5090 GPUs under 12s, and 95.4% of blocks under 10s." and "On a random set of 954 blocks, taken between block number 23807739 and 23812008". Pre-release Hypercube build (Nov 2025). Whether the time includes recursion to one proof is not stated in the post.
5. Blog, https://blog.succinct.xyz/sp1-hypercube-is-now-live-on-mainnet/ (published 2026-02-19): "SP1 Hypercube became the first zkVM to prove 99.7% of Ethereum blocks in under 12 seconds with just 16 NVIDIA RTX 5090 GPUs." "4x faster than SP1 Turbo for compute-heavy workloads", "2x faster for precompile-heavy Ethereum proving workloads", "12.5x GPU efficiency improvement in just 6 months (from 200 GPUs down to 16)", "A cluster capable of proving 99.7% of mainnet blocks can be built for under $100,000 with optimized hardware".
6. Blog, https://blog.succinct.xyz/sp1-hypercube/ (published 2025-05-20): "in our tests, 93% of blocks were proved in under 12 seconds, with an average proving time of just 10.3 seconds." "our measurements exclude the time required to fetch Merkle proofs via Ethereum RPCs". "a cluster capable of real-time proving > 90% of mainnet blocks with SP1 Hypercube requires ~160 4090 GPUs and can be built for ~$300-400k." "up to a 5x improvement for compute heavy workloads like loop and fibonacci and up to 2x for precompile-heavy workloads like Ethereum proving vs. SP1 Turbo".
7. Blog, https://blog.succinct.xyz/succinct-2025-recap/ (published 2025-12-29): "Using SP1 Hypercube, we proved 93% of Ethereum blocks in under 12 seconds across 200 GPUs."
8. Docs, https://docs.succinct.xyz/docs/sp1/prover-network/faq (fetched 20 Nov 2026): "An average Ethereum block ranges between 300-500M PGUs (including Merkle proof verification for storage and execution of transactions) with our keccak and secp256k1 precompiles." "For a Tendermint light client, the average resource consumption is ~100M PGUs". "We consider programs with <2M PGUs to be \"small\" and by default, the fixed overhead of proving will dominate the proof latency." Limits table: "Maximum gas limit | 1,000,000,000,000 PGUs (1 trillion)"; "Maximum timeout | 24 hours from submission".
9. Docs, https://docs.succinct.xyz/docs/sp1/prover-network/reserved-capacity: "infrastructure optimized to meet specific performance targets, such as generating proofs in under 30 seconds or sustaining a minimum proving rate of 10 MPGUs/s."
10. Blog, https://blog.succinct.xyz/introducing-flock/ (published 2026-06-25, by Ron Rothblum of Succinct): "As Justin Thaler lays out, for state-of-the-art zkVMs, proving a computation can cost ten thousand to a million times more than simply performing it." and "The gap widens sharply against general-purpose zkVMs, which run four to six orders of magnitude over native execution."

### E2. First-party measurements in pull requests (asserted, but with raw numbers and one named GPU)

11. PR #2871 "perf(gpu): faster Poseidon2-16 internal layer", https://github.com/succinctlabs/sp1/pull/2871 , merged 2026-07-16, merge commit `83ddde4f2dedefc14483f1bc0d594e5151f523a1`: "RTX 4090, CUDA 13.1." "`cargo run --release -p sp1-gpu-perf --bin node --features native-gnark,experimental -- --program v6/rsp --mode core` (525M cycles), 4 runs each ... baseline | 79.35 s ... this PR | 77.99 s". Workload: RSP (Ethereum block execution), core mode, no recursion. The `node` binary builds one local node with `ProverSemaphore::new(1)` (`sp1-gpu/crates/prover_components/src/builder.rs:106-107`: "// Create a prover permits, assuming a single proof happens at a time."), and the timer wraps `client.prove_with_mode(...)` only (`sp1-gpu/crates/perf/src/bin/node.rs`), so execution inside the prove call is included and setup is excluded. Same PR, micro-benchmarks on the RTX 4090: "`sp1-gpu-commit` `commit` | 2^28 | 76.150 ms | 68.525 ms"; "`sp1-gpu-shard-prover` `prove_trusted_evaluations` | 2^28 | 66.714 ms | 64.190 ms".
12. PR #2916, https://github.com/succinctlabs/sp1/pull/2916 , merged 2026-07-30: "RTX 4090 (`CUDA_ARCHS=89`), `cargo bench -p sp1-gpu-logup-gkr --bench gkr`, `random/core_2^25` ... `prove` | 42.79 ms | 41.8–42.0 ms".
13. PR #2847 (closed, not merged, opened 2026-06-16), https://github.com/succinctlabs/sp1/pull/2847 : "RTX 5090 (32 GB), block 21740136, `--mode core`: ... APC 1 ... Shards 25 | Core time 18.43 s". Uses the experimental auto-precompile feature; cycle count not given.
14. Supported GPU architectures, `sp1-gpu/README.md @0cd151a`: "**Ada Lovelace** (RTX 4090, 4080, etc.): `CUDA_ARCHS=\"89\"` - **Hopper** (H100): `CUDA_ARCHS=\"90\"` - **Blackwell data center** (B100, B200): `CUDA_ARCHS=\"100\"` - **Blackwell GeForce** (RTX 5090): `CUDA_ARCHS=\"120\"`". Docs hardware page: "SP1 currently supports GPUs with CUDA Compute Capability >= 8.0 (e.g., A100, RTX 30/40 series, H100). We recommend GPUs with at least 24 GB VRAM." A throughput figure on H100 or H200: **not found**.

### E3. Derived figures (arithmetic shown)

- From item 11: 525,000,000 cycles / 77.99 s = **6.73 x 10^6 cycles/s on one RTX 4090, core proof only, RSP workload** (baseline 525,000,000 / 79.35 = 6.62 x 10^6). RSP is precompile heavy, so cycles understate its trace; PGU for this run is not given.
- From items 4 and 8: 300-500 x 10^6 PGU per block / (12 s x 16 GPUs) = 300e6 / 192 = 1.56 x 10^6 to 500e6 / 192 = 2.60 x 10^6 PGU per second per RTX 5090, as a lower bound (99.7% of blocks finished in under 12 s). This pairs a Nov 2025 latency claim with a PGU range read from the docs on 20 Nov 2026.
- From item 1 and C6: at 2 x 10^6 PGU/s per RTX 4090/5090 node and 5.53 PGU per loop iteration, 2e6 / 5.53 = 3.6 x 10^5 loop iterations per second per GPU; 10^12 iterations = 5.53 x 10^12 PGU = 2.77 x 10^6 GPU-seconds = about 32 GPU-days. This excludes the memory boundary rows of D3/D4 and uses a vendor "in our experience" figure. Also 5.53 x 10^12 PGU is above the Prover Network limit of 10^12 PGU per request (item 8).
- From item 13: 25 shards / 18.43 s = 1.36 shards per second on one RTX 5090 (core only); at most 402,653,184 cells per shard this bounds the rate at 1.36 x 4.03e8 = 5.5 x 10^8 trace cells per second (upper bound, shards need not be full).

---

## F. Recursion / aggregation overhead

- Structure (docs, https://docs.succinct.xyz/docs/sp1/hypercube/recursion, fetched 20 Nov 2026): "we first apply a \"normalization\" step. The normalize step is a proof-system that proves the correctness of the verification of each core shard, but uses a single uniform shape." "a separate \"compress\" proof-system that take a small (typically 3-4) of shards and proves them jointly ... in a tree like manner until we reach a single \"compressed\" proof." "first the compressed proof is first fed into another proof-system referred to as \"shrink\". ... After this switch we finally compose with the Groth16 proof-system."
- Code constants @0cd151a: `crates/prover/src/shapes.rs:71`: `pub const DEFAULT_ARITY: usize = 4;` `crates/prover/src/worker/config.rs:183,193`: `DEFAULT_MAX_REDUCE_ARITY: usize = 4`, `DEFAULT_MAX_COMPOSE_ARITY: usize = 4`. `crates/prover/src/components.rs:30-38`: "// NOTE: This constant is not bound deterministically to the trace area of the compress shape used in the prover. ... `pub const RECURSION_LOG_TRACE_AREA: usize = 27;` ... `pub const SHRINK_LOG_TRACE_AREA: usize = 25;`". `sp1-gpu/crates/prover_components/src/builder.rs:15-19`: `pub const RECURSION_TRACE_ALLOCATION: usize = 1 << 27; pub const SHRINK_TRACE_ALLOCATION: usize = 1 << 25;` "/// Taken from \"Total number of Cells\" when generating traces for wrap. Plus an extra 5%. `pub const WRAP_TRACE_ALLOCATION: usize = 85_376_340;`". Compress shape heights: `crates/prover/compress_shape.json` (`"Select": 1087808, "ExtAlu": 795264, "MemoryVar": 661984, "BaseAlu": 592384, "MemoryConst": 492320, "PrefixSumChecks": 224608, "Poseidon2WideDeg3": 158368, "PublicValues": 16`).
- Derived from those constants (not a measured time): one normalize proof per core shard plus a 4-ary tree gives 1 + 1/3 = 1.33 recursion proofs per core shard, each allocated 2^27 = 134,217,728 cells. 1.33 x 134,217,728 = 1.79 x 10^8 cells per core shard, against at most 4.03 x 10^8 (or 2.85 x 10^8 on a 24 GB GPU) cells for the core shard: about 44% (or 63%) extra trace cells if core shards are full.
- Published time of compress relative to core for v6: **not found**. Nearest statements:
  - Docs security model (asserted): "The main downside of using PLONK is that it incurs a higher proving cost than Groth16 by 3-4x. This cost will be negligible for large proofs, whose runtime is dominated by the compress stage."
  - Docs network FAQ (asserted): "if you generate Groth16 or PLONK proofs on the prover network, you will encounter a fixed overhead for the STARK -> SNARK wrapping step (~6s and ~70s respectively)."
  - Docs hardware page (asserted): "The final wrapping step requires roughly 14GB of memory for Groth16 and 60GB for PLONK."
  - PR #3017 (open, 2026-10-21, not in main), https://github.com/succinctlabs/sp1/pull/3017 , RTX 5090 + Threadripper 7970X, gnark step only: "Later proofs, total | 8.3 to 8.4 [Groth16 before] | 2.8 to 3.0 [Groth16 now] | 105 to 109 [PLONK before] | 5.4 to 5.5 [PLONK now]"; "The STARK steps before the gnark step took 3.6 to 20 s in both runs".
  - measured-by-third-party (unaffiliated GitHub user, `author_association: NONE`), issue #2674, https://github.com/succinctlabs/sp1/issues/2674 , opened 2026-03-23, SP1 v6.0.0, one RTX 4090 24 GB, AMD EPYC 7542, Fibonacci: "Cycle Count | 795,909 cycles | Prove Time | 48.78s" in Groth16 mode; log lines "Reading R1CS took 18.384197042s", "Generating proof took 14.357214023s", "nbConstraints=15965950". No reply from maintainers on the issue at fetch time.

---

## G. Precompile mechanism

- How (docs, https://docs.succinct.xyz/docs/sp1/optimizing-programs/precompile-specification, fetched 20 Nov 2026): "Precompiles are built into the SP1 zkVM and accelerate commonly used operations such as elliptic curve arithmetic and hashing. Under the hood, precompiles are implemented as custom STARK tables dedicated to proving one or few operations. They typically improve the performance of executing expensive operations in SP1 by a few orders of magnitude." "Inside the zkVM, precompiles are exposed as system calls executed through the ecall RISC-V instruction. Each precompile has a unique system call number and implements an interface for the computation." "SP1 also has been designed specifically to make it easy for external contributors to create and extend the zkVM with their own precompiles."
- Steps in the repo guide `crates/core/machine/src/syscall/precompiles/README.md @0cd151a` ("# Guide to Adding Precompiles in SP1"): define the chip struct and column struct; implement the `Syscall` trait (execution); implement `MachineAir`, `Air`, `BaseAir`; add a `PrecompileEvent` variant; add a `SyscallCode` variant and `from_u32` arm; register in `default_syscall_map`; add to `get_chips_and_costs`; expose `syscall_custom_op` in `zkvm/entrypoint/src/syscalls/` with `asm!("ecall", in("t0") crate::syscalls::CUSTOM_OP, in("a0") x, in("a1") y)`. Parts of this guide use older names (`shard: T`, `arg1: u32`, `default_syscall_map`); it was not rewritten for v6.
- Syscall number layout, `crates/core/executor/src/syscall_code.rs:10-25 @0cd151a`: "A system call is invoked by the the `ecall` instruction with a specific value in register t0. ... Byte 0: The system call identifier. Byte 1: Whether the handler of the system call has its own table."
- Adding one changes the machine (the `RiscvAir` enum in `crates/core/machine/src/riscv/mod.rs:97-342`), hence the verifying keys and recursion circuits. A user-level plugin mechanism that keeps the official circuits: **not found**. Docs security model: "users should use SP1 Hypercube with the official release's circuits, verification keys, and verifier configuration."
- Existing precompiles with a chip at this commit (`SyscallCode::as_air_id`, `syscall_code.rs:321-374`), with cols/row from `rv64im_costs.json`:
  - Hashes: `SHA_EXTEND` (`ShaExtend` 128 cols x 48 rows per call), `SHA_COMPRESS` (`ShaCompress` 206 x 80 rows), `KECCAK_PERMUTE` (`KeccakPermute` 2640 x 24 rows), `POSEIDON2` (`Poseidon2` 348 x 1 row). Rows per call from `crates/core/executor/src/air.rs:473-480`: `Self::ShaCompress => 80, Self::ShaExtend => 48, Self::KeccakPermute => 24, _ => 1`. The three multi-row hashes also have a control chip (`ShaExtendControl` 18, `ShaCompressControl` 53, `KeccakPermuteControl` 634 cols).
  - Curves: `ED_ADD` (1347), `ED_DECOMPRESS` (1123), `SECP256K1_ADD` (1599) / `_DOUBLE` (1591), `SECP256R1_ADD` (1599) / `_DOUBLE` (1591), `BN254_ADD` (1599) / `_DOUBLE` (1591), `BLS12381_ADD` (2399) / `_DOUBLE` (2391).
  - Field towers: `BLS12381_FP_ADD/SUB/MUL` (`Bls12381FpOpAssign` 450), `BLS12381_FP2_ADD/SUB` (880), `BLS12381_FP2_MUL` (1639), `BN254_FP_ADD/SUB/MUL` (306), `BN254_FP2_ADD/SUB` (592), `BN254_FP2_MUL` (1095).
  - Big integers: `UINT256_MUL` -> `Uint256MulMod` (371 cols); `UINT256_ADD_CARRY`, `UINT256_MUL_CARRY` -> `Uint256Ops` (477 cols).
  - System: `MPROTECT`, `SIG_RETURN` (experimental untrusted-program mode).
- Generic big-integer operations: yes, three.
  - `sys_bigint` / `syscall_uint256_mulmod`: docs https://docs.succinct.xyz/docs/sp1/security/safe-precompile-usage: "The sys_bigint precompile efficiently constrains the computation of (x * y) % modulus, where x, y, modulus are all uint256."
  - `crates/zkvm/entrypoint/src/syscalls/uint256_ops.rs @0cd151a`: "/// Uint256 addition operation with carry. /// Computes (a + b + c) and returns: - d: the low 256 bits (result % 2^256) - e: the high 256 bits (result // 2^256)" and "/// Uint256 multiply-add operation with carry. /// Computes (a * b + c) and returns: - d: the low 256 bits ... - e: the high 256 bits".
- Vector / matrix operations: **none found**. No precompile takes a variable-length array or does a dot product. `U256XU2048_MUL` ("Multiplication operation between a 256-bit and a 2048-bit unsigned integer.", `crates/zkvm/entrypoint/src/syscalls/u256x2048_mul.rs`) has a syscall number but no chip: `as_air_id` returns `None` for it and the executor handler is `panic!("This method should be deprecated.");` (`crates/core/executor/src/minimal/precompiles/uint256x2048.rs`). The same holds for `SECP256K1_DECOMPRESS`, `SECP256R1_DECOMPRESS`, `BLS12381_DECOMPRESS`.
- Precompile work is moved out of the CPU shards: `SP1CoreOpts::default` keeps only `Bls12381Field, Bn254Field, Sha256, Poseidon2, U256Ops` events in the shard that issued them (`retained_events_presets`, `opts.rs:142-147`); other precompile events are deferred to precompile shards, which costs one `Global` row per call (`2 * touched_addresses + syscall_sent`).
- Patched crates route normal Rust code to precompiles (docs https://docs.succinct.xyz/docs/sp1/optimizing-programs/precompiles lists patches for sha2, sha3, tiny-keccak, k256, p256, secp256k1, curve25519-dalek, bls12_381, substrate-bn, crypto-bigint, rsa at "SP1 6.10.0").

---

## H. Read and run at the installed version (21 Nov 2026, milestone M0)

> Added 21 Nov 2026 at milestone M0. Sections A to G above were read at `0cd151a`; this section
> is what was read at the release that was installed, and what was then run. Quotes are verbatim and
> short. Paths are relative to the SP1 repository; `@d83ed91` stands for
> `https://github.com/succinctlabs/sp1/blob/d83ed91f96701209613720708f36ffce0e98ed33/<path>#L<line>`.
> Nothing in the clone was built or run. Measurements: `research/runs/M0-exit-test.md`.

### H0. What was read and installed

- Release tag `v6.10.0`, commit `d83ed91f96701209613720708f36ffce0e98ed33` (committer date
  2026-10-23T07:32:25-07:00), the latest release on 21 Nov 2026 (`https://api.github.com/repos/succinctlabs/sp1/releases`).
  Workspace `version = "6.10.0"`, `rust-version = "1.91.1"` (`Cargo.toml:2,9 @d83ed91`); `SP1_CIRCUIT_VERSION`
  contains `v6.1.0`.
- Installed: `cargo prove --version` prints `cargo-prove sp1 (d83ed91 2026-10-23T15:22:23.918277000Z)`.
  The crates the spike compiles are `sp1-sdk`, `sp1-build` and `sp1-zkvm` 6.10.0 from crates.io.
- Documentation pages under https://docs.succinct.xyz/docs/sp1/ fetched 21 Nov 2026 (the pages carry no
  date): `getting-started/install`, `getting-started/quickstart`, `getting-started/hardware-requirements`,
  `writing-programs/setup`, `writing-programs/compiling`, `generating-proofs/basics`,
  `generating-proofs/advanced`, `generating-proofs/hardware-acceleration`, `optimizing-programs/basics`,
  `optimizing-programs/cycle-tracking`, `optimizing-programs/precompiles`, `optimizing-programs/prover-gas`;
  and https://docs.succinct.xyz/legal/disclaimer.

### H1. Licence of SP1 and of its GPU prover

Summary (a reading of the licence texts, not legal advice):

- **Research use: allowed.** SP1 and its GPU prover are under "MIT OR Apache-2.0". Neither licence
  restricts the field of use.
- **Publishing benchmark measurements: allowed.** No licence text that applies has a clause about
  benchmarks, performance results or publication.
- **Open, and outside SP1's licence: which GPU the prover may run on when the GPU is rented.** The
  proving host also needs NVIDIA's driver. Section 2.8 of the driver's licence limits "GeForce or Titan
  SOFTWARE" to hardware "you own" and excludes "datacenter deployment", and the plan assumes rented
  RTX 5090 cards. See "What section 2.8 means for the plan" below.

What was read:

| Item | Finding |
|---|---|
| Root licence files | `LICENSE-MIT` and `LICENSE-APACHE` `@d83ed91`; no other licence, notice or terms file anywhere in the tree (searched for `LICEN*`, `COPYING*`, `NOTICE*`, `EULA*`, `TERMS*`) |
| Workspace manifest | `Cargo.toml:4 @d83ed91`: `license = "MIT OR Apache-2.0"` |
| GPU prover crates | all 19 crates under `sp1-gpu/crates/*/Cargo.toml` (line 6) have `license.workspace = true`; `crates/cuda/Cargo.toml` has `license = { workspace = true }`. There is no licence file under `sp1-gpu/` |
| Third-party code in the GPU prover | `sp1-gpu/crates/sys/sppark/` and four headers under `sp1-gpu/crates/sys/include/fields/` carry "SPDX-License-Identifier: Apache-2.0" (Supranational LLC; one file by Dag Arne Osvik). No other copyright header was found under `sp1-gpu/` |
| Prebuilt binary | The SDK downloads `sp1_gpu_server_v6.10.0_x86_64.tar.gz` from the repository's release page (`crates/cuda/src/server.rs:84-87` and `:106 @d83ed91`, which build the address `https://github.com/succinctlabs/sp1/releases/download/v6.10.0/sp1_gpu_server_v6.10.0_x86_64.tar.gz`). The archive (141,003,249 bytes, SHA-256 `20ee4b96fa6e5a2ce8a9da523ee42b75c698658ae1d4366e57b52bdd642f1bdb`, listed on 21 Nov 2026 without running it) holds one file, `sp1-gpu-server`, and no licence text. The release workflow builds it from the repository with `cargo build --release --bin sp1-gpu-server` (`.github/workflows/release.yml:302 @d83ed91`), so the repository's licence is the only one attached to it |
| Container image | none: "Docker and the NVIDIA Container Toolkit are no longer required." (hardware-acceleration page, fetched 21 Nov 2026) |
| Disclaimer page linked from the README | warranty and liability only; "This disclaimer supplements, and does not modify or supersede, any license terms" (https://docs.succinct.xyz/legal/disclaimer, fetched 21 Nov 2026) |

Recorded in `research/runs/M0-exit-test.md`, section 1. Its first block: the commands that fetch the
source, the archive, the disclaimer page and the two NVIDIA pages named below; the searches of the
source; the listing, size and digest of the archive; and the count of the word "benchmark" in the three
pages. Its second block: the commands that print the clauses of NVIDIA's two licences quoted below, and
the two lists of cards from SP1's own material.

The clauses:

- `LICENSE-MIT @d83ed91`: "Permission is hereby granted, free of charge, to any person obtaining a copy
  of this software and associated documentation files (the "Software"), to deal in the Software without
  restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute,
  sublicense, and/or sell copies of the Software".
- `LICENSE-APACHE:66-71 @d83ed91`, section 2: "each Contributor hereby grants to You a perpetual,
  worldwide, non-exclusive, no-charge, royalty-free, irrevocable copyright license to reproduce, prepare
  Derivative Works of, publicly display, publicly perform, sublicense, and distribute the Work".
  The file is the standard Apache-2.0 text with the copyright line filled in (compared word for word with
  https://www.apache.org/licenses/LICENSE-2.0.txt).
- `LICENSE-APACHE:138-141 @d83ed91`, section 6: "This License does not grant permission to use the trade
  names, trademarks, service marks, or product names of the Licensor, except as required for reasonable
  and customary use in describing the origin of the Work". Naming SP1 as the system that was measured is
  that kind of use; nothing more is granted.

What the GPU prover needs that SP1's licence does not cover. The released binary links NVIDIA's CUDA
runtime dynamically (`sp1-gpu/crates/sys/build.rs:266 @d83ed91`: `cargo:rustc-link-lib=cudart`; the
binary's dynamic section lists `libcudart.so.12`), and the documentation asks for "The CUDA 12 runtime and
a compatible NVIDIA driver". Both come from NVIDIA under NVIDIA's terms. The two texts were read twice
on 21 Nov 2026. The first reading looked for what they grant and for the word "benchmark", and missed
section 2.8 of the driver licence; an audit of the M0 branch found it. The second reading looked for
anything that limits where, or on what hardware, the software may run.

- CUDA end-user licence, https://docs.nvidia.com/cuda/eula/index.html (text "Last updated: January 26,
  2026"). Read in full: chapter 1, the agreement, and chapter 2, the supplement, up to its Attachment B.
  The page says at its head what the licence covers: "The CUDA Toolkit End User License Agreement applies
  to the NVIDIA CUDA Toolkit, the NVIDIA CUDA Samples, the NVIDIA Display Driver, NVIDIA Nsight tools
  (Visual Studio Edition), and the associated documentation on CUDA APIs, programming model and
  development tools." Section 1.1.1 grants the right to "Install and use the SDK". Section 2.1: "The SDK
  is licensed for you to develop applications only for use in systems with NVIDIA GPUs." No clause of
  those two chapters concerns data centres, rented hardware, the product line of the card, benchmarks
  or publication.
  Attachment B, the licences of third-party components, was searched and not read: the words
  "benchmark", "datacenter", "data center", "cloud", "hosting", "GeForce" and "Titan" occur nowhere in
  the page.
- NVIDIA driver licence, https://www.nvidia.com/en-us/drivers/nvidia-license/ (text marked
  "v. February 25, 2025"). Read in full, sections 1 to 20.
  - Section 1.1 grants, "Subject to the terms of this Agreement", the right to "Install and use copies
    of the SOFTWARE" and to "Deploy, for your own use, the SOFTWARE on infrastructure you own or lease".
  - Section 2.1 licenses the software only for use with processors and GPUs designed by NVIDIA and sold
    by it, directly or indirectly (a summary, not a quote).
  - Section 2.7: "Except as expressly granted in this Agreement, you may not sell, rent, sublicense,
    distribute or transfer the SOFTWARE or provide commercial hosting services with the SOFTWARE." This
    project would rent a host; it would not offer one.
  - **Section 2.8: "You agree that GeForce or Titan SOFTWARE: (i) is licensed for use only on GeForce or
    Titan hardware products you own, and (ii) is not licensed for datacenter deployment."**
  - No section concerns benchmarks, performance results or publication, and the word "benchmark" does
    not occur in the page.

What section 2.8 means for the plan. This is a reading of the text, not legal advice; nothing was asked
of NVIDIA or of a lawyer.

- The plan prices the first proofs on rented RTX 5090 cards (`plan/ARCHITECTURE.md`, "Size and cost"),
  and the published SP1 rate behind those figures was reported on RTX 5090 cards
  (`docs/01-baseline.md`, section 3.4). The RTX 5090 is a GeForce product: SP1's own README lists it as
  "Blackwell GeForce" (`sp1-gpu/README.md:15 @d83ed91`).
- A rented card is not one "you own", and a rental host may be a "datacenter deployment". Read as
  written, section 2.8 may therefore not license a GeForce driver for the set-up the plan assumes, even
  though section 1.1 allows leased infrastructure in general.
- Not established: what "GeForce or Titan SOFTWARE" covers (the agreement does not define it, and it
  was not checked which driver package a rented Linux host runs, or under which terms it was installed
  there); who is bound on a rented host, where the provider installs the driver and the tenant only
  uses it; and what counts as "datacenter deployment", which the agreement does not define either.
- The terms may depend on where the host's driver came from. The CUDA licence says it applies to "the
  NVIDIA Display Driver" delivered with the toolkit (quoted above), and that licence has no clause like
  section 2.8. Whether a driver installed that way is free of section 2.8 was not established either.
- It does not change the answer for SP1. The limit is in the terms of NVIDIA's driver, not in SP1's
  licence, so the M0 stop rule, which is about the GPU prover's licence, did not fire. Whether the GPU
  provers of the other five zkVMs can run without that driver was not checked.
- What it changes: before any GPU is rented at milestone M5, the card has to be chosen with section 2.8
  in view. SP1's material names cards outside the GeForce line: "SP1 supports GPUs with Compute
  Capability 8.0 or higher (e.g., A100, RTX 30/40 series, H100)" (hardware-acceleration page, fetched
  21 Nov 2026), and "Hopper" (H100) and "Blackwell data center" (B100, B200) among its examples of
  architectures the GPU prover can be compiled for (`sp1-gpu/README.md:13-14 @d83ed91`). For such a
  card the text read has no limit of this kind: section 2.8 names only GeForce and Titan, and section
  1.1 allows leased infrastructure. The rental price and the rate in the plan's cost table would both
  have to be replaced. (The cost table held a rental price until 27 Nov 2026: `plan/DECISIONS.md`, D-014.)
  No rental price of such a card is recorded in this repository. No rate that names SP1 6.x on one had been
  collected at that time (part B of M5 made two since, H12): this repository has a third-party measurement of the previous generation, SP1 5.2.3, on one
  L40S (2.37 M cycles per second; `docs/01-baseline.md`, section 3.4), and an undated remark in SP1's
  documentation for prover operators, "closer to 1m PGU/s for less powerful GPUs (ex. L4)" (E1, item 1).

Not read: the licence of NVIDIA's cuPQC SDK, which only the optional `nvidia-ntt` build feature needs
(`sp1-gpu/README.md @d83ed91`; the release build does not enable it); the terms of whichever GPU rental
provider is used at M5; the terms of Succinct's hosted prover network, which this project does not use.

### H2. What the installer does

Read before running; the two scripts served on 21 Nov 2026 were byte-identical to `sp1up/install` and
`sp1up/sp1up` at `d83ed91` (SHA-256 `5f2b9762...3a7b` and `55d4f6ef...a71d`).

| Step | What it does |
|---|---|
| `curl -L https://sp1up.succinct.xyz \| bash` | creates `~/.sp1/bin`, downloads the `sp1up` script (19 kB) from the repository's `main` branch into it, and appends a `PATH` line to the shell profile unless `~/.sp1/bin` is already on `PATH` |
| `sp1up --version v6.10.0` | downloads `cargo_prove_v6.10.0_darwin_arm64.tar.gz` (18 MB) from the release page into `~/.sp1/bin`, then runs `cargo prove install-toolchain` |
| `cargo prove install-toolchain` | removes everything in `~/.sp1` except `bin`, `circuits` and `toolchains`; downloads `rust-toolchain-aarch64-apple-darwin.tar.gz` (313 MB) from release `succinct-1.96.0-64bit-v3` of `succinctlabs/rust` (`crates/cli/src/lib.rs:12 @d83ed91`); unpacks it under `~/.sp1/toolchains/`; runs `rustup toolchain link succinct <that folder>` (`crates/cli/src/commands/install_toolchain.rs @d83ed91`) |

No step uses `sudo`. On disk afterwards (measured on the development machine): `~/.sp1` 1.3 GB, of which
the toolchain 1.0 GB, the downloaded toolchain archive 313 MB (the installer leaves it; it can be deleted)
and `cargo-prove` 49 MB. The commands behind these sizes and behind the three download sizes in the table
are in `research/runs/M0-exit-test.md`, section 2; the first two are as `du` prints them, in powers of
1024, the others are byte counts divided by 10^6 or 10^3.

SP1's install page also lists Docker and `protoc` as requirements. Docker was not needed for anything in
M0 (it is used for reproducible guest builds). `protoc` is needed: the build script of `sp1-prover-types`
6.10.0 fails without it.

### H3. Sections A2, C5, D4 and D5 re-read at `d83ed91`

Every quote in those sections was found again at the same or a neighbouring line. Line numbers at
`d83ed91`:

- A2: `crates/primitives/src/consts.rs:8,11`; `crates/zkvm/entrypoint/build.rs:9-20` (guest memory
  2^37 bytes, input region 2^34 bytes by default); `crates/core/executor/src/vm/memory.rs:14`;
  `crates/core/executor/src/opts.rs:51,121-123` (24 GiB default, `MEMORY_LIMIT`);
  `crates/core/executor/src/program.rs:28`.
- C5: `crates/core/executor/src/vm/gas.rs:95-98` and `crates/core/executor/src/report.rs:17,77-80`.
  Reported gas is still (3 x trace area + constraint count) / 191. System rows per cycle:
  `gas.rs:338-348`.
- D4: `crates/core/executor/src/opts.rs:220,230-232`; `crates/core/machine/src/memory/global.rs:118-144`
  (each initialise or finalise event emits one `GlobalInteractionEvent`).
- D5: `crates/core/machine/src/utils/prove.rs:135-191` (`emit_globals`), and the same logic in the
  production path, `crates/prover/src/worker/controller/global.rs:134-148`: "hints get init events whose
  value is the hint chunk, not 0".
- Chip costs used by `model/m0_sp1.py`, from `crates/core/executor/src/artifacts/rv64im_costs.json` and
  `rv64im_complexity.json`: `MemoryGlobalInit` 30 columns and 31 constraints, `MemoryGlobalFinalize` 30
  and 31, `Global` 241 and 216, `MemoryLocal` 20 and 4.

**The gas model gap is still there.** `add_global_init_and_finalize_counts` is defined at
`crates/core/executor/src/vm/gas.rs:285 @d83ed91` and a search of every `.rs` file in the repository finds
no caller. No other code adds `MemoryGlobalInit` or `MemoryGlobalFinalize` rows to the gas report. The run
agrees: a guest that reads 100 MB and does nothing else reports 3,267 PGU (measured,
`research/runs/M0-exit-test.md`), 76 more than a guest that reads nothing (derived). The rows the report
leaves out are derived in `model/m0_sp1.py`: 542 cells per input word, 6.775 x 10^9 cells for 100 MB.

One difference from the documentation, not from the earlier reading: the page `generating-proofs/advanced`
describes a bump allocator as the default and a 1 GB input limit with the embedded allocator. At `d83ed91`
the default features of `sp1-zkvm` are `["libm", "lib"]` (`crates/zkvm/entrypoint/Cargo.toml:30`), `bump`
is the opt-in feature, and the input region is 2^34 bytes. An 800 MB buffer was read in the spike.

### H4. The executor, as used in M0

- Which executor: the native (JIT) executor is selected only for x86-64 Linux; every other host,
  including arm64 macOS, gets the portable one (`crates/core/executor/src/build.rs:4-27 @d83ed91`). All
  M0 figures are from the portable executor.
- A client that executes but cannot prove: `ProverClient::builder().light()`
  (`crates/sdk/src/client.rs:163 @d83ed91`); `client.execute(elf, stdin)` with the options `calculate_gas`,
  `with_hook`, `cycle_limit` (`crates/sdk/src/prover/execute.rs @d83ed91`).
- Cycle counts come with gas estimation: with `calculate_gas(false)` the report is empty
  (`crates/prover/src/worker/prover/execute.rs:97-99 @d83ed91`: `return Ok(ExecutionReport::default());`).
- Gas depends on chunking: "Gas estimation treats each trace chunk as a shard for memory-boundary
  accounting" (`crates/core/executor/src/opts.rs:25 @d83ed91`), with chunks of 134,217,728 memory entries
  (`opts.rs:35`). So the first-touch rows in the reported gas are counted per 2^27-entry chunk, not per
  proving shard.
- Every program hashes its public values with SHA-256 at exit; a guest that commits nothing still makes
  one `SHA_EXTEND` and one `SHA_COMPRESS` call (measured).

### H5. Input and hints

- Guest API, `crates/zkvm/lib/src/io.rs @d83ed91`: `read_vec` (line 42), `read` (90), `commit`,
  `commit_slice`, `hint` (165), `hint_slice` (177), `write`. Line 54: "The input stream is
  prover-controlled".
- One buffer is read by two syscalls whatever its size: `syscall_hint_len` and `syscall_hint_read`
  (`crates/zkvm/entrypoint/src/lib.rs:81-143 @d83ed91`). No guest instruction copies the data.
- Other mechanisms: the `unconstrained!` macro (`crates/zkvm/lib/src/unconstrained.rs:10`), hooks
  (`crates/sdk/src/prover/execute.rs:57`, `with_hook`), proofs as input
  (`crates/core/machine/src/io.rs:60`, `write_proof`; `crates/zkvm/lib/src/verify.rs`).
- SHA-256 precompiles are reached by patching `sha2` (precompiles page, fetched 21 Nov 2026); the tag
  for `sha2` 0.10.9 is `patch-sha2-0.10.9-sp1-6.10.0` in `https://github.com/sp1-patches/RustCrypto-hashes`.

### H6. GPU prover requirements, for M5

"Linux x86_64", "The CUDA 12 runtime and a compatible NVIDIA driver", "GPU: 24GB or more VRAM"
(hardware-acceleration page, fetched 21 Nov 2026). `crates/cuda/src/server.rs:3 @d83ed91` compiles the
server launcher only for `target_arch = "x86_64"`. Nothing of this was run. Which card may be used when
the GPU is rented is a separate, open question under NVIDIA's driver licence: H1, "What section 2.8 means
for the plan".

### H7. Not verified

- That the crates on crates.io at 6.10.0 are built from `d83ed91`. The version numbers match and the
  measured behaviour matches the source read, but the published crates were not diffed against the tag.
- Proving of any kind, and host memory while proving.
- The executor's memory use beyond the sizes in the transcript.

### H8. The cycle tracker and the guest build, as used in milestone M2

> Added 22 Nov 2026 at milestone M2. Read in the same clone of release `v6.10.0` at `d83ed91`,
> which was not built or run. Measurements: `research/runs/M2-exit-test.md`.

- **Markers.** A guest marks a region by writing two lines to standard output: one that starts with
  `cycle-tracker-report-start:` and one that starts with `cycle-tracker-report-end:`, each followed by a
  name (`crates/core/executor/src/minimal/write.rs:117-119 @d83ed91`). The executor recognises them only
  when it is compiled with its feature `profiling` (`write.rs:99,131`); without the feature the lines are
  printed like any other output (`write.rs:176-177`).
- **What is counted.** On the start marker the executor stores its `global_clk` under the name; on the
  end marker it adds the difference to a total for that name and counts one invocation
  (`crates/core/executor/src/minimal/arch/portable/mod.rs:330,344-349`). `global_clk` goes up by one per
  executed instruction outside unconstrained mode (`mod.rs:694`). The totals reach the
  `ExecutionReport` as the fields `cycle_tracker` and `invocation_tracker`
  (`crates/prover/src/worker/prover/execute.rs:285,350`), also when gas estimation is on; SP1's own test
  `test_cycle_tracker_across_chunks` covers that case (`crates/sdk/src/lib.rs:216`).
- **How to turn it on.** `sp1-sdk` has the feature `profiling` (`crates/sdk/Cargo.toml:122-126`). SP1's
  documentation says the same: "To enable cycle tracking, use the profiling feature for sp1-sdk", and the
  two fields "are only populated when the profiling feature is enabled for sp1-sdk"
  (https://docs.succinct.xyz/docs/sp1/optimizing-programs/cycle-tracking, fetched 21 Nov 2026).
- **How the guest of M2 writes a marker.** The documentation's examples use `println!`. The guest calls
  `sp1_zkvm::io::write(1, bytes)` with a constant string instead (`crates/zkvm/lib/src/io.rs:189`), which
  is one `write` syscall and no formatting. A region with nothing in it then has 6 cycles (measured).
- **Cycles.** `ExecutionReport::total_instruction_count()` is the sum of the per-opcode counts
  (`crates/core/executor/src/report.rs:45-47`); every syscall is one `ECALL` among them. The report's
  `syscall_counts` hold only the syscalls that have a table of their own
  (`crates/core/executor/src/vm/gas.rs:82,89`), which is why a run shows `SHA_EXTEND` and `SHA_COMPRESS`
  there and not `write`.
- **Guest build.** `sp1_build::build_program_with_args` takes `BuildArgs`, whose field `locked` adds
  `--locked` to the guest's `cargo build` (`crates/build/src/lib.rs:152`,
  `crates/build/src/command/utils.rs:42-43`). `crates/sp1/build.rs` sets it, so the guest is compiled
  with the versions of its tracked `Cargo.lock`. A build pinned further, for a reproducible program
  identity (`sp1-build` can build in Docker), was not tried. (Since the correction of milestone M3 the
  build script also keeps the paths of the checkout out of the program: section H10.)
- **Cost table.** The rows of the guest's inner loop, re-read at `d83ed91` in
  `crates/core/executor/src/artifacts/rv64im_costs.json` and `rv64im_complexity.json` (columns /
  constraints): `LoadByte` 47 / 32, `LoadWord` 44 / 33, `Mul` 82 / 61, `Add` 33 / 16, `Addw` 36 / 21,
  `Addi` 30 / 15, `Branch` 45 / 49. Section C2 has the same values, read at `0cd151a`. `model/model.py`
  holds all but `LoadWord`, which `model/m2_guest.py` adds.
- **Not verified:** that the count of a region is exact to the instruction at its two ends. The 6 cycles
  of an empty region are what one measured pair of markers shows; the instructions that set up a marker
  inside a larger region may differ by a few. With the 1009 product calls of the run of M2 this is
  about 6,054 cycles in 23,485,833,589 (`model/m2_guest.py` prints both figures).

### H9. Large inputs, the guest's memory and the executor's memory, as used in milestone M3

> Added 22 Nov 2026 at milestone M3. Read in the same clone of release `v6.10.0` at `d83ed91`,
> which was not built or run. Measurements: `research/runs/M3-exit-test.md`.

- **Where an input buffer lands.** `sp1_zkvm::io::read_vec` (`crates/zkvm/lib/src/io.rs:42`) calls
  `read_vec_raw` (`crates/zkvm/entrypoint/src/lib.rs:81`). With the default allocator (the feature `bump`
  off) the buffer is not allocated on the heap: it is read to the address held in
  `EMBEDDED_RESERVED_INPUT_PTR`, which starts at `EMBEDDED_RESERVED_INPUT_START = MAX_MEMORY -
  EMBEDDED_RESERVED_INPUT_REGION_SIZE` (`lib.rs:44-45`) and is advanced after each read by the buffer's
  capacity, `(len / 8 * 8) + 8` (`lib.rs:101,113`). Both constants are multiples of eight by default
  (2^37 and 2^34, `crates/zkvm/entrypoint/build.rs:9-20`), so every input buffer starts at an address
  that is a multiple of eight. The guest of M3 relies on this to look at the hints as 32-bit integers
  without copying them, and checks the alignment before it does (`as_i32s` in
  `crates/guest/src/main.rs`).
- **Limits on the input.** One buffer may not be longer than the input region, and the region may not
  run past `MAX_MEMORY`: "Input region overflowed." (`lib.rs:96-98,108-110`). By default that is 2^34
  bytes of input inside 2^37 bytes of guest memory. The weights file and the hints of a request of
  512 + 512 tokens are 0.91 GB together (derived, `model/m3_checked.py`), 5.3 % of the region.
- **Reading past the input.** A guest that calls `read_vec` when the input stream is empty is halted
  with exit code 3, not 1: `empty_input_stream_halt` (`io.rs:62`) calls `halt_invalid_hint`
  (`crates/zkvm/lib/src/lib.rs:35`: `syscall_halt(3)`). The comment there gives the reason: "so a
  malicious prover cannot forge a regular panic (exit code 1) by withholding hint data". The guest of M3
  stops with a panic, exit code 1, when a check fails or the hints have the wrong length. Whether those
  cases should halt with code 3 as well, and what the exit code means for a proof, was not looked into;
  it is listed among the open points of `specs/SPEC-0002-checked-matmul.md`.
- **Handing a large buffer to the executor.** `SP1Stdin::write_slice` copies the slice
  (`crates/core/machine/src/io.rs:52-54`: `self.buffer.push(slice.to_vec())`); `write_vec` takes the
  vector as it is (`io.rs:56-58`). `crates/sp1` passes the hints with `write_vec`.
- **The executor's memory limit.** The portable executor, the one used on arm64 macOS (H4), counts
  created memory entries of eight bytes and stops at `memory_limit / 8` of them
  (`crates/core/executor/src/minimal/arch/portable/cow.rs:115-118`); the default limit is 24 GiB
  (`crates/core/executor/src/opts.rs:51`). It is a count of guest memory words, not a bound on the host
  process. What the host process took is in the transcript: its peak memory footprint for each run in
  mode checked, from the request of 16 + 16 tokens to that of 512 + 512 (measured, one run each;
  `research/runs/M3-exit-test.md`, section 4).
- **A disassembler.** The `succinct` Rust toolchain that `sp1up` installs ships `llvm-objdump` under
  `lib/rustlib/<host>/bin/` of its sysroot (seen on the development machine; `rustc +succinct --print
  sysroot` prints the sysroot). `model/guest_loops.py` uses it to print the inner loops of the guest.
- **Not verified:** proving of any kind. That the alignment of input buffers is something SP1 promises:
  it is how the code at this tag behaves, and the guest checks it at run time instead of assuming it.


### H10. Prover gas depends on where the code lies; the guest build and the folder of the checkout

> Added 22 Nov 2026 with the correction of milestone M3 after its review. Read in the
> same clone of release `v6.10.0` at `d83ed91`, which was not built or run. Measurements:
> `research/runs/M3-exit-test.md`, sections 2, 4, 5 and 8.

The fault: the same request, run by the same commands in two clean checkouts, reported a prover gas that
differed by one unit, with the same cycles, regions, opcode counts and digests. What was read to find
out why:

- **A row that depends on the address of an instruction.** Besides the row of its opcode, an instruction
  can cost a row of the table `StateBump`. `needs_state_bump` (`crates/core/executor/src/vm.rs:970-980
  @d83ed91`):
  ```rust
  let bump2 = !instruction.is_with_correct_next_pc()
      && next_pc == self.pc().wrapping_add(4)
      && (next_pc >> 16) != (self.pc() >> 16);
  ```
  That is: an instruction that is not a branch or a jump (`is_with_correct_next_pc`,
  `crates/core/executor/src/instruction.rs:210`) and after which execution goes on at the next address,
  when that address is in another block of 2^16 bytes. The gas estimator counts one `StateBump` row for
  it (`crates/core/executor/src/vm/gas.rs:345`), and a row of that table is 14 columns and 8 constraints
  (`crates/core/executor/src/artifacts/rv64im_costs.json` and `rv64im_complexity.json`), which the
  formula of C5 turns into gas. So the reported gas depends on which instruction happens to lie at the
  last address of a 2^16-byte block of the code, and on how often it runs. The cycle count does not.
- **Where the guest's code lies depends on the strings before it.** In the guest's ELF the read-only
  data comes first and the code after it (the image starts at `STACK_TOP`,
  `crates/build/src/command/utils.rs:60-72`). The compiler puts the names of source files into the
  read-only data, for the messages of panics, and by default as absolute paths. A checkout in a folder
  with a longer path therefore has longer strings and its code a little further on, with another
  instruction at the block boundary. The guest's code crosses one such boundary. (The section table
  behind the first and the last sentence was read with `llvm-objdump -h` when this was written and not
  recorded then. Since milestone M4 a command prints it, `python3 -I model/guest_loops.py --sections`,
  with the number of multiples of 2^16 inside the code; its output for the guest of the records is in
  `research/runs/M4-exit-test.md`, section 5.)
- **What the executor takes from the ELF.** `Elf::decode`
  (`crates/core/executor/src/disassembler/elf.rs:89-230`): the entry point (`:106`), every `PT_LOAD`
  segment, read word by word into the first memory, and into the instructions if the segment is
  executable (`process_load_segment`, `:233-357`), and a `PT_NOTE` segment that can name a region for
  untrusted code (`:157`). From the symbol table it takes the address of one symbol by name, if there
  is one (`__SUCCINCT_TRAP_CONTEXT`, `:16,119-131`; the guest of this repository has none), and, with
  the feature `profiling`, the names and addresses of functions for the profiler (`:173-187`). The names
  in the symbol table do not reach the program or its first memory.
- **How a build script passes compiler flags.** `BuildArgs` has a field `rustflags`
  (`crates/build/src/lib.rs:140-146`: "extra flags to invokes `rustc` with"), which
  `get_rust_compiler_flags` appends to SP1's own flags (`crates/build/src/command/utils.rs:82-84`). The
  guest's build is started in the folder of the guest with its symbolic links resolved
  (`crates/build/src/command/local.rs:17-18,93`). `BuildArgs` also has `docker`: "Run compilation using
  a Docker container for reproducible builds." (`crates/build/src/lib.rs:121-126`). That was not used.

What was done, in two steps, because the first was not enough.

1. `crates/sp1/build.rs` passes two `--remap-path-prefix` flags of `rustc`, so that the compiler writes
   cargo's home as `cargo-home` and the repository root as `zkvm-inference`. The guest then holds no
   path of the machine it was built on (`crates/sp1/tests/program.rs`).
2. With that alone the file still differed from folder to folder: the two clones of the second
   recording of the transcript print two SHA-256 of the file, and the program of that step, built in a
   third folder, differs from them also in what the executor loads (measured; transcript, section 8,
   third part). The names of the symbols of this repository's crates hold a hash, and the hash is
   another in each of the three folders. The names are not loaded. But in the third folder the hash of
   the guest is written with one character fewer and the file is shorter; the ELF header holds the
   offset of the section table, which follows the names, and the header lies inside the first load
   segment, at the image base, so a byte of it is part of the program's first memory (the last step
   found by comparing two files during the correction, not recorded). The hashes come from cargo, and
   they differed for exactly the packages that lay outside the guest's workspace: `model`, `claim` and
   `check`, and the guest, which depends on them. `crates/guest` now reaches the three through
   symbolic links inside its own folder, which puts them inside its workspace. Built that way the whole
   file is the same in every folder that was tried (measured: the same line of `intgpt2-sp1 program`,
   size and SHA-256 of the file, in three folders with paths of three lengths; transcript, sections 2,
   5 and 8). Why cargo's hash depends on the folder for a package outside the workspace was not read
   in cargo's source; that it does, and that it does not for a package inside, is what the builds
   show.

The gas of the requests is the same in the folders of the transcript (measured). Section 8 of the
transcript also runs the program as it was built before the correction in two folders: there the gas of
the request of 16 + 16 tokens differs by one unit (the two figures measured, their difference derived by
the block that prints them).

- **Not verified:** that another machine, another operating system or another build of the toolchain
  gives the same program; that was not tried, and SP1's Docker build, which is meant for it, was not
  used. How many `StateBump` rows a run has: the report does not show it, so the explanation above is
  what the source says and what the runs of section 8 agree with, not a count. Whether the verification
  key of the program, which is SP1's identity of a program, is the same in two folders: no key was
  computed. The guests of `spike/m0` are built as before.


### H11. How a guest that stops reaches the host: exit code, message, public values; exit code 3

> Added 22 Nov 2026 at milestone M4 (tamper tests). Read in the same clone of release `v6.10.0`
> at `d83ed91`, which was not built or run. Measurements: `research/runs/M4-exit-test.md` and the tests
> of `crates/sp1/tests/tamper.rs`. Nothing was proved; everything here is about SP1's local executor,
> except the last two parts, which are about what SP1's verifiers do and were read, not run.

- **A panic of the guest.** `sys_panic` writes the message to file descriptor 2 and halts with exit code
  1 (`crates/zkvm/entrypoint/src/syscalls/sys.rs:56-59`: `sys_write(2, msg_ptr, len);
  syscall_halt(1);`). Before that the standard library of the guest has written its own lines to the
  same descriptor. What arrives on the host for a failed check of this guest (seen in the runs, not read
  in the source of the Succinct Rust toolchain): a line `thread '<unnamed>' (1) panicked at
  check/src/checked.rs:167:13:`, the message, a line `stack backtrace:`, a note, and the message once
  more. The file name is relative to the guest's workspace because of how the guest is built (H10).
- **The halt commits the public values written so far.** `syscall_halt`
  (`crates/zkvm/entrypoint/src/syscalls/halt.rs:18-21`, "Before halting, the syscall will commit to the
  public values") finishes the hash of whatever the guest wrote to the public-values descriptor and
  hands it to the executor, then issues the `HALT` call with the exit code (`halt.rs:61`). The guest of
  this repository writes its public values as its last step, so a run that stops earlier has written
  none: the executor returns an empty public-values stream for it (measured in every case of
  `research/runs/M4-exit-test.md`: "0 bytes of public values").
- **The executor.** `HALT` stores the exit code (`crates/core/executor/src/minimal/ecall.rs:167-170`).
  A write to descriptor 1 or 2 is split into lines; each line goes to a consumer, if the caller gave
  one, and is otherwise printed on the host's standard error with the prefix `stdout:` or `stderr:`
  (`crates/core/executor/src/minimal/write.rs:67-79,132-184`). A consumer is a `tokio` watch channel
  that holds a bounded text: `const OUTPUT_SNAPSHOT_MAX_BYTES: usize = 2 * 1024;` (`write.rs:10`). A
  write to the public-values descriptor is appended to the stream the executor returns
  (`write.rs:212-213`). `client.execute` does not fail for a guest that panicked: it returns the public
  values and the report.
- **How the host of this repository reads the message.** `ExecuteRequest::stderr(sender)`: "Publish the
  latest 2 KiB snapshot of guest `stderr`." (`crates/sdk/src/prover/execute.rs:173-180`). SP1's own
  test does the same and looks for the panic in the text (`test_execute_panic`,
  `crates/sdk/src/lib.rs:103-116`). `crates/sp1/src/lib.rs` passes such a channel on every run and
  parses the panic out of it (`parse_panic`). The messages of this guest are far below 2 KiB.
- **The exit code is reported only with gas estimation on.** The exit code reaches the
  `ExecutionReport` from the executor that estimates gas: `self.gas_calculator.set_exit_code(result.b)`
  on `HALT` (`crates/core/executor/src/estimating.rs:465-467`), copied into the report
  (`crates/core/executor/src/vm/gas.rs:107,112-114`) and merged over the chunks of a run
  (`crates/core/executor/src/report.rs:115-116`). With `calculate_gas(false)` that executor is not run:
  `if !self.calculate_gas { return Ok(ExecutionReport::default()); }`
  (`crates/prover/src/worker/prover/execute.rs:97-99`), and the default report has exit code 0. The
  function returns the public values and their digest from the bare executor (`execute.rs:289-290`) and
  no exit code. **Measured:** the same wrong hint gives a report with exit code 1 with gas estimation
  on and exit code 0 with it off, with the same panic message and no public values both times
  (`crates/sp1/tests/tamper.rs`, `without_gas_estimation_sp1_reports_no_exit_code`). Consequences here:
  `Run::exit_code` of `crates/sp1` returns nothing for a run without gas estimation, the tamper tests
  run with it on, and `intgpt2-sp1 execute --no-gas` no longer prints an exit code. Earlier records: the
  one run of this repository's guest without gas estimation printed `guest: exit code 0`
  (`research/runs/M2-exit-test.md`, section 4). That zero was the default of the report. What showed
  that the guest ran to its end is the comparison of its public values with the native values in the
  same output. The runs of `spike/m0` without gas estimation compare committed values in the same way,
  and its hint example ran with gas estimation on.
- **Exit code 3, and what SP1 says hint checks should call.** `crates/zkvm/lib/src/lib.rs:24-37
  @d83ed91` defines `halt_invalid_hint`, which calls `syscall_halt(3)`. Its comment, lines 27 to 30,
  quoted from SP1's source:

  > "This exists to disambiguate hint-validation failures from regular Rust panics (which use exit
  > code 1). Patches should call this on any hint check that would otherwise panic, so a malicious
  > prover cannot forge a "panicked" proof by feeding wrong hints."

  The macro `invalid_hint!` (`lib.rs:68`) does the same after writing a message to descriptor 2. SP1
  itself calls `halt_invalid_hint` when a guest reads from an empty input stream
  (`crates/zkvm/lib/src/io.rs:62-72,108`), which is the one way the guest of this repository ends with
  code 3: a claim in mode checked and no third input buffer (measured, `crates/sp1/tests/tamper.rs`).
  Every requirement the guest itself makes ends in a panic, exit code 1: the commitment, the length of
  the hints, each check, the top-token rule (measured for each, `research/runs/M4-exit-test.md`).
  "Patches" in the comment are SP1's patched cryptography crates, which take results as hints and
  check them; the comment does not speak of guest programs in general, and whether it is meant for
  them was not asked of anyone.
- **Which exit codes SP1's verifiers accept.** `StatusCode` (`crates/core/executor/src/context.rs:10-60`)
  knows three codes, "`0` (success), `1` (panic), and `3` (invalid prover hint)", and
  `is_accepted_code` accepts a code other than 0 only in a build with the feature `experimental`
  (`context.rs:56-60`). `Prover::verify` takes an optional status code: "If the status code is not set,
  the verification process will check for success." (`crates/sdk/src/prover.rs:71`; `verify_proof`,
  `prover.rs:143-150`, compares the exit code in the proof's public values with it). The stand-alone
  verifier for compressed proofs refuses a non-zero exit code unless built with that feature
  (`crates/verifier/src/compressed/internal.rs:108-113`). `crates/sp1` of this repository does not
  turn the feature on.
- **A run that failed can be proved.** SP1's test `test_e2e_core_panic` proves a program that panics
  and then requires that `verify` with no status code fails, and that `verify` with status code 1
  passes only with the feature `experimental` (`crates/sdk/src/lib.rs:308-333`). So the exit code is
  part of what a proof states, and it is the verifier that decides which code it accepts.

What follows for milestones M5 and M6. This is a record of what was read, for the decisions P-8 and P-9;
the guest was not changed.

1. **The verifier must require exit code 0 and nothing else.** With SP1 6.10.0 that is what
   `verify` does when no status code is given, in a build without the feature `experimental`. The
   verifier of this project must not be built with that feature and must not ask for another code or
   for any code. A proof with another exit code states nothing about a claim.
2. **A failed run says nothing about its claim.** The guest commits its public values last, so a run
   that stopped has none: a proof of it would carry the digest of no bytes and name no commitment, no
   prompt and no reply. And the prover chooses the hints and the weights file, so it can make the
   guest stop on a true claim. Nobody should read a failed run, proved or not, as "the reply is not
   the model's reply".
3. **Exit code 1 or 3 for a failed check changes nothing for a verifier that accepts only 0.** The
   difference would matter to someone who gave a meaning to a proof with code 1. This design has no
   such reader. If the guest were to follow SP1's convention all the same, the question is which of its
   requirements are "hint checks" in SP1's sense: the checks of the products and the length of the
   hints are; the commitment of the weights file is a check of prover-supplied input too; the
   top-token rule is the statement itself. That is the open point of `specs/SPEC-0002`, section 14.
4. **The exit code is not in the executor's report without gas estimation** (above). Whatever M5
   builds to run the guest before proving must not take "exit code 0" from such a report as a sign of
   success.

- **Not verified:** proving of any kind, and so nothing above about proofs and verifiers was run: it is
  what the source says. How the exit code is constrained inside SP1's proof system. Whether the 2 KiB
  bound can cut a panic message of this guest (its longest message is a failed check with four
  numbers; no case came near the bound). The panic handler of the guest's standard library, which is
  in the Succinct Rust toolchain and was not read: the shape of its output is what the runs show.


### H12. Proving and verifying, as used in milestone M5; what SP1's GPU prover needs on the rented machine

> Added 22 Nov 2026 at milestone M5, part A (no GPU). Read in the same clone of release `v6.10.0`
> at `d83ed91`, which was not built or run; the crates `sp1-sdk` and `sp1-verifier` 6.10.0 as cargo
> downloads them have the same `src` folders as the tag (`diff -rq`, no output;
> `research/runs/M5-exit-test.md`, part A, section 5). Measurements: that file. What is said here about
> the CUDA prover and about x86-64 Linux was read and not run then; part B ran some of it, and
> the note at the end of this section says which.

- **Three clients.** `ProverClient::builder()` gives `.cpu()`, `.mock()` and, with the feature `cuda` of
  `sp1-sdk`, `.cuda()` (`crates/sdk/src/client.rs`). Each has `setup(elf)`, `prove(&pk, stdin)` with
  `.core()` or `.compressed()`, and `verify(&proof, vk, None)`, where no status code means that exit code
  0 is required (`crates/sdk/src/prover.rs:71,143-150`). `crates/sp1/src/prove.rs` uses these and nothing
  else.
- **Which kind of proof the verifier crate verifies.** `sp1-verifier` has modules `compressed`, `groth16`
  and `plonk` (`crates/verifier/src/lib.rs`). A core proof is verified only by the prover's own code
  (`SP1Verifier::verify`, `crates/prover/src/verify.rs`, reached through the SDK's client). So a verifier
  without the SDK is a verifier of compressed proofs. Its module `compressed` is in the default feature
  `full`; the recursion programs it accepts are fixed by the Merkle root of their keys, which is compiled in
  (a file of 41 bytes, `crates/verifier/src/recursion_vks.rs`), so it downloads nothing.
- **What `SP1CompressedVerifier` checks** (`crates/verifier/src/compressed/internal.rs:85-155`): the shard
  proof of the last recursion step; the number of public values; exit code 0, unless built with the
  feature `experimental`; the digest that binds the recursion public values; that the key of the last
  step is in the tree of allowed keys; that the proof is complete; and that the program's verifying key
  has the hash the caller gives. `verify_compressed_with_public_values` (`:159`) also requires the bytes
  the caller gives to have the SHA-256 (or Blake3 hash) the proof commits to.
- **Where a compressed proof says what it is about.** Its recursion public values
  (`crates/recursion/executor/src/public_values.rs`): `committed_value_digest` (line 46), the SHA-256 of
  the bytes the guest committed, one field element per byte; `sp1_vk_digest` (103), the hash of the
  program's verifying key, eight field elements; `exit_code` (125). `crates/verifier` of this repository
  reads these three to say why it refuses a proof, and then calls SP1's verifier.
- **The doc comment on single-shard proofs.** `crates/verifier/src/compressed/mod.rs:51-53` says that the
  verifier rejects proofs of very short programs with `CompressedError::SingleShard`. The enum has no such
  variant at this tag, and the proof of the trivial guest of M0 is accepted when its own key is given
  (measured: `a_proof_of_another_program_is_refused_for_that_and_for_nothing_else` in
  `crates/verifier/tests/real.rs`).
- **A field element has more than one encoding in a proof file.** It is written as a 32-bit word and read
  with `KoalaBear::from_canonical_u32` (`p3-koala-bear` 0.4.3-succinct, `src/koala_bear.rs:92-97`), which
  does not require the word to be below the modulus in a release build: the word plus the modulus reads
  as the same element. `crates/verifier` therefore encodes what it read again and refuses a file that is
  not that encoding. Measured: of 100 proof files with the modulus added to one word, those that read as
  the same proof are refused for their encoding (`another_encoding_of_the_proof_is_refused`). This is
  about the bytes of a file, not about what a proof states.
- **A mock proof is no proof.** `MockProver` runs the executor and fills a proof with zeros
  (`create_dummy_recursion_proof`, `crates/hypercube/src/verifier/proof.rs:190`), and its `verify` returns
  `Ok(())` for a core or compressed proof without looking at it (`crates/sdk/src/mock/mod.rs:107`). The
  mock is not verified by the code that verifies a real proof. `crates/verifier` refuses one.
- **A run that stopped can be proved, and the proof is refused.** H11 read this; it is now measured, with
  a compressed proof of the checked guest on a request with one changed hint: SP1's client says
  `Unexpected exit code: 1`, SP1's verifier crate called directly says that a non-zero exit code needs the
  feature `experimental`, and `intgpt2-verify` refuses with the reason `exit-code`. The proof commits no
  public values.
- **The memory of the CPU prover** follows from how many shards are worked on at once: four provers
  (`crates/prover/src/worker/builder.rs:332`) and by default four core workers and eight recursion workers
  (`crates/prover/src/worker/config.rs:181-200`), each number read from the environment
  (`SP1_WORKER_NUM_CORE_WORKERS` and so on). The proofs of M5, part A, were made with one worker of each
  kind; the memory with the defaults was not recorded.
- **Building without the guest.** `sp1-build` skips the build of a program if `SP1_SKIP_PROGRAM_BUILD` is
  `true` and then takes the ELF from where the build would have put it:
  `<guest>/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/<name>`
  (`crates/build/src/build.rs:95-111`, `generate_elf_paths`). It still runs `cargo metadata` on the guest's
  manifest, which fetches the guest's dependencies, the patched `sha2` included. Tried on the development
  machine: `crates/sp1` builds that way from the unpacked bundle, with the feature `cuda`, and prints the
  recorded `PROGRAM` line (measured).
- **The GPU server.** The client starts `~/.sp1/bin/sp1-gpu-server` as a child process
  (`crates/cuda/src/server.rs:35-45`), after downloading it from the release page if it is missing or its
  `--version` is another one; the download is not checked against a digest (`server.rs:81-140`).
  `scripts/m5-gpu-setup.sh` fetches it first and checks the SHA-256 recorded in H1. On another
  architecture than x86-64 the launcher panics (`server.rs:225`; measured on the development machine). The
  client gives the new server ten tries of 100 ms to open its socket in `/tmp`
  (`crates/cuda/src/client.rs:154-160,211`), so a server that starts slowly makes the attempt fail. The
  server opens its socket only after it has set up the card (`sp1-gpu/crates/server/src/main.rs`, then
  `Server::run` in `server.rs`). For that case `scripts/m5-gpu-run.sh` starts a server itself before a second
  and third try: the client still starts one of its own, but connects at once to the socket that is there,
  and the second server, which then puts its own socket in that place, stays idle. A request to the server has a 32-bit
  length (`client.rs:185`), so an input of 4 GiB or more cannot be sent; that of 512 + 512 tokens is
  0.91 GB (derived, `model/m3_checked.py`).
- **What the released server binary needs**, read from the archive without running it (transcript, part A,
  section 5): `libcudart.so.12`, `libstdc++`, `libgcc_s` and a glibc with the symbols of 2.34, which Ubuntu
  22.04 has (glibc 2.35, https://packages.ubuntu.com/jammy/libc6 , looked up 22 Nov 2026). It was built with
  CUDA 12.8.1 (`.github/workflows/release.yml:272`). The string `sm_89`, the compute capability of the
  L40S, occurs 112 times in it, which suggests that it holds code for that card. NVIDIA's CUDA release notes
  give Linux driver 570.26 or later for CUDA 12.8 and 570.124.06 for its update 1
  (https://docs.nvidia.com/cuda/cuda-toolkit-release-notes/index.html, fetched 22 Nov 2026).
- **The server sizes itself by the card**: it stops below 24 GB, with 4 GB added to what the card reports,
  and uses smaller shards up to 30 GB of the same count (`sp1-gpu/crates/prover_components/src/builder.rs:33-47`).
- **Shared memory.** On x86-64 Linux the executor runs the guest natively in a child process of whoever
  executes, here of the GPU server, and keeps two things in POSIX shared memory: the guest's memory and a
  ring of trace chunks (`crates/core/runner/src/native.rs:450-462`; `crates/core/jit/src/shm.rs:285,629`,
  `shm_open`), which Linux puts in `/dev/shm`. SP1's own comment puts the ring at "~5 × 256 MiB × 10/9 ≈
  1.43 GiB" (`crates/core/executor/src/opts.rs:21`). A container of Docker that is started without another
  size has 64 MB of `/dev/shm` ("If you omit the size entirely, the system uses 64m",
  https://docs.docker.com/engine/containers/run/ , looked up 22 Nov 2026) and would not hold it.
  `scripts/m5-gpu-setup.sh` asks for 4 GiB, an estimate with room to spare. `crates/sp1` itself is built with
  the feature `profiling`, with which the portable executor is used
  (`crates/core/executor/src/build.rs:10-26`), so its own executor runs do not need this.
- **Not verified by part A:** everything about the CUDA prover and the native executor beyond what the source
  says. Whether SP1's verifier is correct. How the kinds of proof compare in security; nothing here is a
  statement about that.

**Note after part B of M5 (23 Nov 2026).** On a rented GPU machine, one NVIDIA L40S (46,068 MiB), driver
570.211.01, CUDA 12.8, Ubuntu 24.04.5 on x86-64, 22 Nov 2026, from the logs of
`research/runs/M5-exit-test.md`, part B. What was read above and is now run: SP1's GPU server of release
6.10.0, with the CUDA runtime from NVIDIA's package and `libcudart.so.12`, starts and proves; the client that
starts the server connected to it at the first attempt, for the smallest proof and for the request of 16 + 16
tokens, and in a second run for the smallest proof and for 64 + 64 tokens, so the scripts' second try was not
needed; `SP1_SKIP_PROGRAM_BUILD` builds `crates/sp1` around a guest file built elsewhere on this platform too,
and SP1's verifying key of that program, computed there, is the recorded one; the peak of the server's
resident memory was read from `/proc`; the verifier (`crates/verifier`) compiled there without the Succinct
toolchain, which the set-up script does not install. The container had 131,072,000 KiB of `/dev/shm`, above
the 4 GiB the script asks for; how much of it was used was not measured. Still read and not run: the memory of
the processes the server starts (the executor of the guest); what the server does on a card with 24 to 30 GB
of memory; everything about the request of 512 + 512 tokens.

**Note after milestone M6 (23 Nov 2026).** On a rented machine whose set-up log prints the same card, driver,
CUDA version, system and processors, from the logs of `research/runs/M6-exit-test.md`: the request of
512 + 512 tokens, whose input of weights and hints is below the 32-bit length of a request to the server, was
proved by the server of release 6.10.0 at the first attempt, in 6358.076 s of proving, with at most 27,249 MiB
of GPU memory in use in the samples and a peak resident memory of 32,282,886,144 bytes for the server
(measured). Still read and not run: the memory of the processes the server starts; what the server does on a
card with 24 to 30 GB of memory.


### H13. The card for milestone M5 against section 2.8 of NVIDIA's driver licence, and the rental provider's terms

> Added 22 Nov 2026 at milestone M5, part A. This is the check that the stop rule of M5
> (`plan/BUILD-PLAN.md`) asks for before any GPU is rented. It is a reading of texts, not legal advice;
> nothing was asked of NVIDIA, of the provider or of a lawyer. The commands behind the statements on
> NVIDIA's pages are in `research/runs/M5-exit-test.md`, part A, section 5.

**The card: NVIDIA L40S.**

| Question | What was found |
|---|---|
| Is it a GeForce or Titan card? | No. NVIDIA's table of compute capabilities lists "NVIDIA L40S" in its column "Data Center", beside L4 and L40, at compute capability 8.9; the GeForce cards are in the column "Workstation/Consumer" (https://developer.nvidia.com/cuda/gpus, fetched 22 Nov 2026, the page has no date). Its product page is under https://www.nvidia.com/en-us/data-center/l40s/ (fetched 22 Nov 2026): "NVIDIA Ada Lovelace architecture", "48GB GDDR6 with ECC"; the words "GeForce" and "Titan" do not occur on it |
| Can SP1's prover run on it? | By SP1's documentation, yes: compute capability 8.0 or higher (H1) and 24 GB or more (H6). The released server holds the string `sm_89` (H12). Run at part B of M5 and at milestone M6, on one L40S, and it worked (the notes at the end of H12). A third party measured SP1 5.2.3, the generation before, on one L40S (`docs/01-baseline.md`, section 3.4) |
| What does section 2.8 say? | "You agree that GeForce or Titan SOFTWARE: (i) is licensed for use only on GeForce or Titan hardware products you own, and (ii) is not licensed for datacenter deployment." (H1; https://www.nvidia.com/en-us/drivers/nvidia-license/, "v. February 25, 2025"; fetched again on 22 Nov 2026: the same version line and the same length of text, 43,980 characters, as the page read at milestone M0) |
| Why it is read as not reaching this card | The section names GeForce or Titan software and GeForce or Titan hardware, and no other. By NVIDIA's own pages the L40S is neither. Section 1.1 grants the right to deploy the software "for your own use ... on infrastructure you own or lease" (H1). No other section of that licence was found to limit a card to owned hardware or to exclude a data centre (H1 lists what was read) |

What was not established:

- What "GeForce or Titan SOFTWARE" covers; the licence does not define it. A Linux driver package serves
  several product lines, so a driver on a host with an L40S may be the same file that also serves GeForce
  cards. The reading above takes the sentence to be about GeForce and Titan products.
- Which driver package a rented host runs, who installed it and under which terms; and who is bound by
  them, the provider that installs the driver or the tenant that only uses it.
- Whether a licence of NVIDIA other than the two read at M0 applies to a data-centre card or its driver.
- That a rented machine has the card it is offered with. `scripts/m5-gpu-setup.sh` reads the name that
  the driver reports and refuses one that contains GeForce or Titan.

**The rental provider's terms** were read on 22 Nov 2026, before anything was rented, in the version then in force;
the reading is kept outside the repository. On it, no tracked file names the provider and no figure here is
computed from its prices; costs are stated in GPU-hours (`plan/DECISIONS.md`, D-014). No script of this repository
contacts a provider, and renting is in none of them. Nothing secret goes to a rented machine
(`scripts/m5-bundle.sh`), and the proofs and logs are copied off it before it is given back. The money figures of
the first estimates used a rental index per RTX 5090-hour (week of 16 Nov 2026, asserted), read from ethproofs, which
by ethproofs' own description and source code is the median of the hourly prices of the RTX 5090 offers of a rental
marketplace (`crosscut-findings.md`, section 1.0); on 27 Nov 2026 the index and every figure computed from it were
taken out of the tracked files and replaced by GPU-hours.

### H14. Poseidon2 and Keccak in a guest, the gas formula, and a guest's standard error, as used in milestone M7

Read on 24 Nov 2026 in the source of the crates of release 6.10.0 in cargo's registry
(`~/.cargo/registry/src/index.crates.io-*/`), for the digest of the hints by Poseidon2 (`plan/DECISIONS.md`,
D-011) and the measurements of milestone M7 (`research/runs/M7-exit-test.md`). Read, and where the last
column says so, also run.

| What | Where (file, lines) | How M7 uses it |
|---|---|---|
| The Poseidon2 syscall: `syscall_poseidon2(inout: &mut Poseidon2State)`, one `ecall` with the code `POSEIDON2 = 0x00_00_01_33` in `t0` and the address of the state in `a0`; the permutation of the state in place | `sp1-zkvm-6.10.0/src/syscalls/poseidon2.rs`, 4 to 22; `src/syscalls/mod.rs`, 184 to 185 | the guest calls it through `Poseidon2State` (next row), with no unsafe code of its own |
| `Poseidon2State`: 16 `u32`, `#[repr(C)] #[repr(align(8))]`, starting at zero; `absorb_field_block_unchecked` writes 8 elements over elements 0 to 7 and permutes, and its comment says that an element at or above the modulus makes the proof fail to verify; `absorb_byte_block` reads 24 bytes as 8 elements of 3 bytes, little-endian; `output` returns elements 0 to 7. `WIDTH = 16`, `RATE = 8`, `BYTE_BLOCK_SIZE = 24` | `sp1-lib-6.10.0/src/poseidon2.rs`, 1 to 72 | the guest's sponge (`crates/guest/src/main.rs`, `Precompile`) |
| `Poseidon2ByteHash::hash`: the number of bytes, `usize` little-endian, in a first block of 24 bytes; then the blocks of 24 bytes; the last one filled up with zeros; the output | same file, 74 to 109 | the construction of the digest of `SPEC-0002`, section 6; `crates/sp1/tests/digest.rs` implements it a second time from that section, byte by byte, with the permutation natively, and holds the repository's digest to it (run) |
| The executor's precompile: the address must be a multiple of 8; it reads 8 words of 64 bits as 16 `u32`, takes each as a field element with `from_canonical_u32`, applies `sp1_hypercube::inner_perm()` and writes back `as_canonical_u32` | `sp1-core-executor-6.10.0/src/minimal/precompiles/poseidon2.rs`, 7 to 42 | `crates/sp1/src/digest.rs` applies the permutation natively in the same way |
| `inner_perm()` is `sp1_primitives::poseidon2_init()`; that is `slop_koala_bear::my_kb_16_perm()`, 8 full and 20 partial rounds over KoalaBear with SP1's constants; `SP1Field = KoalaBear`; `SP1Perm` its type | `sp1-hypercube-6.10.0/src/util.rs`, 16 to 18; `sp1-primitives-6.10.0/src/lib.rs`, 28 and 1133 to 1145; `slop-koala-bear-6.10.0/src/koala_bear_poseidon2.rs`, 48 to 60 | the native permutation of `crates/sp1/src/digest.rs`; no constant is copied into this repository |
| `from_canonical_u32` and `as_canonical_u32` (traits `AbstractField` and `PrimeField32`, re-exported by `slop-algebra`); `Permutation::permute` (re-exported by `slop-symmetric`) | `p3-field-0.4.3-succinct/src/field.rs`, 46 and 255; `p3-symmetric-0.4.3-succinct/src/permutation.rs`, 2 to 8; `slop-algebra-6.10.0/src/lib.rs`, 5; `slop-symmetric-6.10.0/src/lib.rs`, 2 | the two crates are new dependencies of `crates/sp1`, at the version of its lockfile |
| The Keccak syscall: `syscall_keccak_permute(state: *mut [u64; 25])`, a safe `extern "C"` function | `sp1-zkvm-6.10.0/src/syscalls/keccak_permute.rs`, 12 to 25 | the variant of the guest with the feature `hints-keccak`, measured and not recorded |
| Keccak-256 as `tiny-keccak` 2.0.2 defines it: the delimiter 0x01, the rate of 136 bytes for 256 bits | `tiny-keccak-2.0.2/src/keccak.rs`, 20 to 36; `src/lib.rs`, 352 to 355 (the padding) and 476 to 478 (the rate, 200 - 256 / 4 bytes) | the variant's digest, and its native counterpart; the run compares them (run) |
| The prover gas: `gas = (3 * trace_area + complexity) / 10` over the rows of every chip (instructions by kind, syscalls by rows per event, memory and global rows); a memory word that an instruction touches for the first time in a shard, or after a syscall touched it, adds one `MemoryLocal` row and two `Global` rows | `sp1-core-executor-6.10.0/src/vm/gas.rs`, 69 to 109, 124 to 204 and 206 to 348 | what makes a precompile cheap in gas is few rows per byte and few words the guest itself touches; the measured figures of M7 are the only figures used |
| The gas the report gives is that internal figure times 10, divided by `GAS_NORMALIZATION_FACTOR = 191` | `sp1-core-executor-6.10.0/src/report.rs`, 17 and 74 to 80 | none: every gas figure of M7 is the report's |
| The cost per row of each chip (`Poseidon2` 348, `KeccakPermute` 2640, `ShaCompress` 206, `ShaExtend` 128, `MemoryLocal` 20, `Global` 241, ...) and its complexity | `sp1-core-executor-6.10.0/src/artifacts/rv64im_costs.json`; `src/artifacts/rv64im_complexity.json` | read to choose what to measure; not used in any figure |
| What a guest writes to file descriptor 2 is handed, line by line, to the consumer of standard error that the host gave the SDK, which keeps the last 2 KiB; without a consumer the executor prints it with `stderr:` in front | `sp1-core-executor-6.10.0/src/minimal/write.rs`, 67 to 76 and 132 to 176 | the guest writes the digest of its hints there (`hints digest`, then 64 hexadecimal digits), and the host compares it with its own (run: every run of mode checked since change 1) |
| `read_vec` takes the length of the next input, rounds the capacity up to a multiple of 8, and reads into the reserved input region, so even an empty input has an address that is a multiple of 8 | `sp1-zkvm-6.10.0/src/lib.rs`, 81 to 121 | the guest looks at the hints as 32-bit values before it hashes them; an empty list of hints is hashed too (run: `crates/sp1/tests/digest.rs`) |
| `BuildArgs::features`, passed to cargo as `--features`; the guest is compiled into `target/elf-compilation` of the guest's own workspace | `sp1-build-6.10.0/src/lib.rs`, 18 and 139; `src/command/utils.rs`, 33 to 35; `src/command/local.rs`, 97 | `crates/sp1/build.rs` passes `INTGPT2_GUEST_FEATURES`; `scripts/m7-keccak.sh` builds the variant, keeps a copy of the command, and builds the recorded program again |

What was not done: the variant with Keccak-256 was measured in the executor only, and nothing of the
security of either sponge is claimed here or anywhere (`SPEC-0002`, section 9). The overwrite mode of SP1's
sponge, the padding by a length block and the use of 3 bytes per element are SP1's construction, read in its
source; this repository did not analyse them.

### H15. SP1's GPU server read in its source: how it starts, what it reads, where it waits (milestone M9)

> Added 25 Nov 2026 at milestone M9, part A. Read in a shallow clone of SP1 at tag `v6.10.0`, commit
> `d83ed91f96701209613720708f36ffce0e98ed33` (`git clone --depth 1 --branch v6.10.0
> https://github.com/succinctlabs/sp1.git`, into the ignored `attachments/raw/m9-sp1/`); nothing there was built
> or run. Its files are those of the clone that H12 read (`diff -rq -x .git`, no output). For the files of
> `crates/` cited below, the crates of this release in cargo's registry have the same text (`diff -rq` of
> `sp1-cuda-6.10.0/src` and `sp1-prover-6.10.0/src/worker`, `diff -q` of `opts.rs` and `permits.rs`; no output).
> Paths are relative to the clone; "lines" are of the files at that commit. Read, not run, except where the end
> of this section says what milestone M9 ran.

**Where the server's source is.** The server is the package `sp1-gpu-server` in `sp1-gpu/crates/server`, inside
SP1's repository, with the GPU prover in the other crates of `sp1-gpu/crates/`. No `sp1-gpu-*` crate is in cargo's
registry on the development machine, and `crates/sp1/Cargo.lock` names only the client, `sp1-cuda`. **Not
established:** that the prebuilt server which `scripts/m5-gpu-setup.sh` fetches, `sp1_gpu_server_v6.10.0_x86_64.tar.gz`,
checked by the SHA-256 recorded in H1, was built from this source. SP1's release workflow builds it with `cargo
build --release --bin sp1-gpu-server`, default features, CUDA 12.8.1 and the Rust that `rustup install stable` gave
that day (`.github/workflows/release.yml`, lines 235 to 314); nobody here built it again to compare.

**How the server starts, and with what environment.**

| What | Where (file, lines) |
|---|---|
| The client starts `~/.sp1/bin/sp1-gpu-server` as a child process with `CUDA_VISIBLE_DEVICES` set to the card's number, its standard output and error inherited, and `kill_on_drop`; it calls no `env_clear`, so the server inherits the client's whole environment ("Child processes will inherit environment variables from their parent process by default", the documentation of `std::process::Command`, `library/std/src/process.rs`, line 812, in the source of Rust 1.100.0; tokio 1.52.1's `Command` wraps that one, `src/process/mod.rs`, 252 to 275) | `crates/cuda/src/server.rs`, 19 to 45 |
| The server's only option is `--version`; it reads `CUDA_VISIBLE_DEVICES`, binds `/tmp/sp1-cuda-N.sock` and serves the requests `Setup`, `ProveWithMode` and `Destroy`, printing `Running setup`, `Proving with mode` and `Destroying key` at level info | `sp1-gpu/crates/server/src/main.rs`, 14 to 41; `src/server.rs`, 41 to 186 |
| Its log: `tracing_subscriber::fmt::init()`, which filters by `RUST_LOG` and prints only errors when it is not set (tracing-subscriber 0.3.23, the version of SP1's `Cargo.lock`, lines 9317 to 9319: `src/fmt/mod.rs`, 1200 to 1204, and `src/filter/env/mod.rs`, 289 to 293). `intgpt2-sp1 prove --log` sets `RUST_LOG=info` when it is not set (`crates/sp1/src/main.rs` of this repository, 117 to 122), which is how the logs of M8 got the server's lines | `sp1-gpu/crates/server/src/main.rs`, 23 |
| The prover is built when the first `Setup` arrives, by `cuda_worker_builder_with_machine`, so the settings below are read then, from the server's environment | `sp1-gpu/crates/server/src/server.rs`, 133 to 151 |
| The executor that runs the guest is a child process of the server, started with piped input and output and no change of environment or of CPU affinity | `crates/core/runner/src/native.rs`, 148 to 154 and 501 to 520 |

**The settings it reads.** All are environment variables, read when the prover is built. Defaults as the code
gives them; what each controls as the code that uses it shows.

| Variable (default) | What it controls | Where |
|---|---|---|
| `SP1_WORKER_NUM_CORE_WORKERS` (4), `SP1_WORKER_CORE_BUFFER_SIZE` (4) | how many core shards are worked on at once: each core worker makes a shard's record on the CPU, proves the shard, then submits its normalize proof and waits for it before it takes another shard | `crates/prover/src/worker/config.rs`, 84 to 91 and 188 to 189; `prover/core.rs`, 308 to 739 and 914 to 930 |
| `SP1_WORKER_VERIFY_INTERMEDIATES` (true) | whether every core and recursion shard proof is verified on the CPU after its permit is released | `config.rs`, 64 to 68; `prover/core.rs`, 670 to 682; `prover/recursion.rs`, 315 to 332 and 343 to 360 |
| `SP1_WORKER_USE_FIXED_PK` (false) | true: the core proving key is set up once and every core shard is proved with it (`prove_shard_with_pk`); false: each core shard makes the program's preprocessed traces on the CPU and commits them on the GPU again (`setup_and_prove_shard`, which calls `setup_from_preprocessed_data_and_traces`). Also keeps the executor between proofs | `config.rs`, 58 to 62; `prover/core.rs`, 627 to 662 and 905; `sp1-gpu/crates/shard_prover/src/prover.rs`, 226 to 372; `src/setup.rs`, 83 to 110; `controller/mod.rs`, 95 |
| `SP1_WORKER_NUM_SPLICING_WORKERS` (2), `SP1_WORKER_SPLICING_BUFFER_SIZE` (2) | the workers that run the trace chunks of the executor again to cut them into shards | `config.rs`, 29 to 36 and 181 to 182; `controller/mod.rs`, 126 to 137; `controller/core.rs`, 335 to 359 |
| `SP1_WORKER_NUM_PREPARE_REDUCE_WORKERS` (4), `SP1_WORKER_NUM_RECURSION_EXECUTOR_WORKERS` (4), `SP1_WORKER_NUM_RECURSION_PROVER_WORKERS` (8) and their buffer sizes (4, 4, 8) | the recursion: a recursion executor worker runs the recursion program on the CPU, a prover worker proves its record on the GPU | `config.rs`, 115 to 139 and 196 to 201; `prover/recursion.rs`, 205 to 272 and 544 to 583 |
| `SP1_WORKER_MAX_COMPOSE_ARITY` (4) | the shape of the recursion tree (`retrieve_or_compute_reduce_shape`). Not to be changed here: the recursion programs a verifier accepts are fixed (H12) | `config.rs`, 140 to 145 |
| `SP1_WORKER_MAX_REDUCE_ARITY` (4), `SP1_WORKER_NUMBER_OF_SEND_SPLICE_WORKERS_PER_SPLICE` (2), `SP1_WORKER_SEND_SPLICE_INPUT_BUFFER_SIZE_PER_SPLICE` (2), `SP1_WORKER_GLOBAL_MEMORY_BUFFER_SIZE` (twice the splicing workers), `SP1_WORKER_NUM_SETUP_WORKERS` (2), `SP1_WORKER_SETUP_BUFFER_SIZE` (2), `SP1_WORKER_NORMALIZE_PROGRAM_CACHE_SIZE` (5), `SP1_WORKER_NUM_DEFERRED_WORKERS` (4), `SP1_WORKER_DEFERRED_BUFFER_SIZE` (2) | read; what each does was not followed further | `config.rs`, 37 to 56, 92 to 103 and 159 to 167 |
| `TRACE_CHUNK_SLOTS` (5), `MINIMAL_TRACE_CHUNK_THRESHOLD` (16,777,216 entries), `MEMORY_LIMIT` (24 GiB), `HEIGHT_THRESHOLD`, `GAS_TRACE_CHUNK_THRESHOLD`, `GAS_TRACE_CHUNK_SLOTS` | the executor's ring of trace chunks in shared memory, the limit on the resident memory of the executor's process (`native.rs`, 522 to 560), and the shards' height; `SHARD_SIZE` and `ELEMENT_THRESHOLD` are read too, but the GPU prover replaces them (shards of 2^24 cycles, the element threshold from the card's memory), and `FULL_SIZE_SHARDS` changes nothing on a card with more than 30 GB | `crates/core/executor/src/opts.rs`, 99 to 163; `sp1-gpu/crates/prover_components/src/builder.rs`, 26 to 55 |
| `RAYON_NUM_THREADS` (none) | the threads of rayon's pool, on which the traces are made on the CPU; without it, `std::thread::available_parallelism`, which on Linux is the smaller of the CPUs in the process's affinity mask and the cgroup's CPU quota (read in the source of Rust 1.100.0, `library/std/src/sys/thread/unix.rs`, 156 to 200 and 839 to 900; which Rust built the server is not known) | rayon-core 1.13.0 (SP1's `Cargo.lock`, 5669 to 5670), `src/lib.rs`, 457 to 485 |
| `RUST_LOG` (none) | the server's log filter, above | `sp1-gpu/crates/server/src/main.rs`, 23 |
| `WITHOUT_VK_VERIFICATION`, `SP1_RECORD_WRITE_DIR`, `SP1_RECORD_MAX_ARITY_INPUT`, `SP1_RECORD_SHRINK_INPUT`, `SP1_GPU_ZEROCHECK_TIMING` and the zerocheck's other switches | not for these runs: the first exists only with the feature `experimental`, which the release does not name; the next three write records to disk; the last adds lines at level info about the zerocheck's timing, and what it costs the GPU was not read | `sp1-gpu/crates/prover_components/src/builder.rs`, 136 to 146; `crates/prover/src/worker/builder.rs`, 361 to 370; `prover/core.rs`, 907 to 911; `prover/recursion.rs`, 556 and 1068; `sp1-gpu/crates/zerocheck/src/prover.rs`, 207, 598 and 2447 |

Fixed in the code, with no setting: **one GPU permit**, "assuming a single proof happens at a time", shared by the
core, compress, shrink and wrap provers (`sp1-gpu/crates/prover_components/src/builder.rs`, 106 to 107 and 129 to
134); and **four pinned host buffers** of trace per prover (the `4` of `new_cuda_prover` at lines 77, 95, 119 and
125; `src/components.rs`, 99 to 105), each held from before a shard's traces are made until its proof ends
(`sp1-gpu/crates/shard_prover/src/prover.rs`, 164 to 166, 250 and 315), so at most four shards are between those
two points at once.

**Where the traces of a core shard are made.** Of the RISC-V chips only `Global` makes its main trace on the GPU;
"Other chips don't have `CudaTracegenAir` implemented yet" (`sp1-gpu/crates/tracegen/src/riscv/mod.rs`, 9 to 16;
`src/riscv/global.rs`, 61 to 63). The others are made on the CPU, in rayon's pool, chip by chip into the pinned
buffer (`sp1-gpu/crates/jagged_tracegen/src/lib.rs`, 719 to 806, the rayon task at 760 to 784), and so are the
preprocessed traces of a shard (368 to 429). Of the eight chips of the recursion's machine (`compress_machine`,
`crates/recursion/machine/src/machine.rs`, 89 to 98), four make their main and their preprocessed traces on the
GPU (`BaseAlu`, `ExtAlu`, `Poseidon2Wide`, `Select`); `PrefixSumChecks` makes its main trace on the GPU and its
preprocessed trace on the CPU, since it overrides only `supports_device_main_tracegen`
(`sp1-gpu/crates/tracegen/src/recursion/prefix_sum_checks.rs`, 12 to 15; the default, `src/lib.rs`, 369 to 371); and
three make both on the CPU: `MemoryConst`, `MemoryVar` and `PublicValues`, for which the `supports_device_*`
functions return false (`sp1-gpu/crates/tracegen/src/recursion/mod.rs`, 19 to 33 and 65 to 79). (Corrected in the
rounds of fixes after the verifiers of M9: this sentence said first that all the chips of the recursion make their
traces on the GPU, then that five do.) Before that, still on the CPU, the
core worker runs the shard's chunk again to make its record and its dependencies (`crates/prover/src/worker/prover/core.rs`,
335 to 581).

**How the permit is taken and released.** The permit is a tokio semaphore of one (`crates/hypercube/src/prover/permits.rs`,
34 to 56). For a core shard (`full_tracegen`, `sp1-gpu/crates/jagged_tracegen/src/lib.rs`, 954 to 1006): the host
traces are started (966 to 970), then the permit is awaited (972 to 974), and only then, holding it, are the host
traces copied to the card as they come in and the device traces made (976 to 983), the traces laid out on the card
(987 to 1003), and the shard proved (`sp1-gpu/crates/shard_prover/src/prover.rs`, 254 to 311); the core worker
releases the permit after that (`crates/prover/src/worker/prover/core.rs`, 663 to 665), then verifies the proof on
the CPU if `SP1_WORKER_VERIFY_INTERMEDIATES` is true (670 to 682), then submits the shard's normalize proof and
waits for it (684 to 704). `main_tracegen`, used by compress proofs and, with a fixed key, by core shards, takes the
permit in the same place (881 to 919, at 897 to 898); a normalize proof goes through `setup_and_prove_shard` and
`full_tracegen`, as a core shard does without a fixed key (`prover/recursion.rs`, 336 to 340). A recursion proof: the recursion program runs on the CPU
(`prover/recursion.rs`, 209 to 235), the proof takes the permit (300 to 342), and the proof is verified on the CPU
after it (315 to 360). **So the card can be reserved while the CPU still makes the shard's traces**, and nothing
else can use it then. When the permit is released, its hold time is logged at level debug (`permits.rs`, 27 to 31).

**Which log lines would give the times of the stages**, if the server's `RUST_LOG` raised their targets to debug;
each line of the server carries its time, in UTC to the microsecond, as the logs of M8 show:

| Target | Line | Where |
|---|---|---|
| `sp1_hypercube::prover::permits` | `permit acquired for` and the time the permit was held, when it is released; with the spans of the targets below enabled, the line names them, so a core shard's permit (span `core setup and prove`, or `core prove with pk` with a fixed key) is told from the others | `crates/hypercube/src/prover/permits.rs`, 27 to 31; spans `acquire` and `acquire permit` in `sp1-gpu/crates/jagged_tracegen/src/lib.rs`, 974 and 898; `generate all traces` and `generate main traces` in `sp1-gpu/crates/shard_prover/src/prover.rs`, 267 and 343; `core setup and prove`, `core prove with pk` and `normalize prove shard` in `crates/prover/src/worker/prover/core.rs`, 659, 647 and 701 |
| `sp1_gpu_jagged_tracegen` | `Proving shard`, then one line per chip and the total of cells: printed once a shard's traces are on the card, so the time from the permit's start to it is the wait for the host traces inside the permit | `sp1-gpu/crates/jagged_tracegen/src/lib.rs`, 985 and 1037 to 1057 |
| `sp1_prover::worker` | `tracing chunk at clk range` when a core worker starts a shard's record (`prover/core.rs`, 355 to 359); a line per trace chunk of the executor and `minimal Executor finished. elapsed: ..., mhz: ...` (`controller/core.rs`, 317 to 322 and 364 to 368); `starting new shard at clk` (`controller/splicing.rs`, 204); `submitting task of kind` and `task succeeded` (`client/local.rs`, 193; `node/full/init.rs`, 595) | as named |

At level info none of these print, which is why the logs of M8 have nothing between `Proving with mode:
Compressed` and `Destroying key` (`research/runs/M8-exit-test.md`, section 9).

**What the reading allows, as hypotheses for the runs of M9 and nothing more.** The GPU can be idle (a) inside a
permit, waiting for a shard's host traces; (b) with the permit free, when every core worker is in a step on the CPU
or waiting for its normalize proof, four workers by default; (c) while the CPU also verifies every shard proof. More
CPUs, or less work on them, would shorten (a); more core workers might shorten (b). Which of these happens, and how
often, only a log of a run shows.

**A patch for a later milestone, written down and not made** (`plan/BUILD-PLAN.md`, M9: no change to SP1): wait for
a shard's host traces before awaiting the permit in `full_tracegen` and `main_tracegen`, so that another proof can
use the card meanwhile; and make the number of pinned buffers a setting. Whether either would help is not
established.

**Since, milestone M12 (28 Nov 2026): made and measured, no gain shown.** The patch is
`patches/sp1-gpu-server-v6.10.0-permit.patch`; a server built with it from the source of tag `v6.10.0` on a
rented machine with one L40S proved the request of 16 + 16 tokens of both models in 0.996 times the time of the
released server's two proofs (derived from four proofs, one of each), with the permit held 98.2 % to 99.0 % of
the time by either. A difference of 0.4 % between one run of each shows nothing. With eight pinned buffers for
the core prover (the release has 4) the patched build took 1.029 times its own time with four. The patched
build is not SP1's code and Succinct Labs has not reviewed it. `research/runs/M12-exit-test.md`, sections 9 and
12; `python3 -I model/m12_stage2.py --proofs`.

Not done: nothing in the clone was built or run; the prebuilt server was not compared with this source; tokio's own
defaults and the rest of the GPU prover's code were not read.

**What milestone M9 ran of this reading** (`research/runs/M9-exit-test.md`, sections 3 and 5; with the prebuilt
server of release 6.10.0 on two machines with one L40S each). The variables given to the proving command were in the
server's environment (its `SERVER-ENV` lines, read from `/proc/PID/environ`); with `SP1_WORKER_USE_FIXED_PK=true` the
server printed `Initializing fixed PK cache` and its core shards took the path `core prove with pk`; with
`SP1_WORKER_NUM_CORE_WORKERS=8` about twice as many core shards were in flight. The CPUs that `taskset` allowed the
proving command were those of the server and of its child `sp1-native-runn`, the executor of the guest (its `AFFINITY`
lines). With `RUST_LOG` raised for the targets above, the server printed the lines named in the table, with the span
names that it gives; in each of the six proofs of 16 + 16 tokens no two permits overlapped. What those lines show is in
section 9 of that record.

### H16. What ends a shard, and what a word of memory costs the first time a shard touches it (milestone M10)

Read on 26 Nov 2026 for milestone M10, after the first proof of the second model was cut into more shards than its
prover gas suggested (`research/runs/M10-exit-test.md`). Read in the crate `sp1-core-executor` 6.10.0 as cargo's
registry holds it, the version that `crates/sp1/Cargo.lock` pins; nothing was built or run for this reading. SHA-256
of the three files read: `src/vm/shapes.rs` `4cce6298...f8c8`, `src/opts.rs` `863e58da...f6fb`,
`src/artifacts/rv64im_costs.json` `145b352b...d4e7`.

| What | Where | Value |
|---|---|---|
| A shard ends when its trace area reaches a threshold, or a table reaches a largest height | `src/vm/shapes.rs`, `check_shard_limit`, 240 to 244; called after every instruction in `src/splicing.rs`, 52 to 63 | "`self.trace_area >= self.sharding_threshold.element_threshold \|\| self.max_height >= self.sharding_threshold.height_threshold`" (quoted) |
| The two thresholds | `src/opts.rs`, 12 and 14 | `ELEMENT_THRESHOLD` = 2^28 + 2^27 = 402,653,184 elements; `HEIGHT_THRESHOLD` = 2^22 rows. Both can be set by environment variables of those names (129 to 135); not tried |
| A word of memory counts once in a shard, the first time an instruction reads or writes it there | `src/vm/shapes.rs`, `handle_mem_event`, 98 to 108: the address rounded down to 8 bytes, "`is_first_read_this_shard = self.shard_start_clk > clk`" (quoted), where `clk` is when the word was last touched |
| What that costs | `update_heights_and_area`, 175 to 188 | one row of the table `MemoryLocal` and two rows of the table `Global` for each such word |
| Elements per row | `src/artifacts/rv64im_costs.json` | `MemoryLocal` 20, `Global` 241, so 502 elements for a word; for scale `Add` 33, `Mul` 82, `LoadByte` 47 |
| Prover gas counts these rows on another cadence than the shards | `src/opts.rs`, 23 to 35, the comment on `GAS_TRACE_CHUNK_THRESHOLD` = 2^27 memory entries | "smaller chunks => more boundaries => more re-counted \"first read this shard\" rows => higher gas" (quoted): the gas estimate treats a chunk of that size as a shard for this purpose, whatever the real shards are |

**What follows for this repository's guests, as a reading.** Code that walks over more memory than a shard can hold
pays 502 elements for every word it meets, again in every shard, on top of its instructions; a shard of such code
holds fewer cycles, so the same cycles and the same prover gas become more shards. The pass over a weight matrix in
`crates/check` (`Linear::new`, by `dot_column`) goes column by column: one step reads one weight, a byte in a word
of its own because the next row is `n` bytes further, and one pair of challenges, two words. For a matrix with few
rows a shard covers many columns and meets the same words again. For the head matrix of Gemma 3 270M, 262,144 rows,
a shard does not cover one column, so every step meets three words new to the shard.

**What the proofs of M10 show of it** (`python3 -I model/m5_proof.py --chunks` on each proof's output; lengths
measured, the rest derived; the output is in `research/runs/M10-exit-test.md`, section 7). The proof of 16 + 16
tokens: 990 of its 1,873 shards, its commonest band, hold about 3.03 million cycles each where its longest hold 7.66
million; if both were cut for their area, the short ones carry 80.2 more elements per cycle, 1,524 per step of the
pass, which is 3.04 times 502. The proof of the full request: the same commonest band, 2.93 million cycles a shard
against 7.40 million, and 3.15 such words a step; 6,858 shards against the 3,548 of GPT-2's, 1.933 times, for 1.784
times the prover gas. GPT-2's proofs of the same two requests at milestone M9 have no band of 24 to 26 million units
with 1 % of their shards or more.

**Not established.** That the prebuilt GPU server, which makes the shards on the rented machine, runs this code
(section H15: its build was not compared with the source); the lengths fit the rule, which is evidence and not
proof. Why the shards at the start of both proofs of 16 + 16 tokens are short (the bands of 18 to 20 and of 22 to
24 million units: 112 and 325 shards of the second model's proof, 52 and 154 of GPT-2's, about twice as many for a
weights file about twice as large): the guest hashes its weights file there, and what a SHA-256 precompile row
costs was not read. Whether a pass row by row would be cheaper in all: it would meet fewer new words, and would
need the sums in memory instead of in registers; nothing was measured, and the pass is code of `crates/check`,
which milestone M10 does not change.

**Since, milestone M12 (28 Nov 2026): the pass was changed, and the new programs have fewer shards.** (The programs of M12 also
hold another change, a claim of several requests; no program with the new pass alone was proved.) The pass over every weight
matrix now goes block after block of 1,024 rows, inside a block column after column
(`crates/check/src/field.rs`, `pass`), with every value the same. On one rented machine with one L40S, with
SP1's released GPU server, the request of 16 + 16 tokens of Gemma 3 270M was cut into 1,230 shards where the
program before had 1,873 on the same machine, and took 0.705 times the time, for 0.969 times the prover gas;
that of GPT-2 124M into 559 where it had 594, 0.953 times the time. The full request of Gemma 3 270M: 6,205
shards where the proof of M10 had 6,858. With the programs of M12 the two models take the same seconds per unit
of prover gas on that machine (derived, one proof each: `research/runs/M12-exit-test.md`, sections 9 and 11;
`python3 -I model/m12_stage2.py --proofs`). On another machine with one L40S, a faster one (the third rented for M12), with the released
server: the full requests took 115.058 s (GPT-2 124M) and 113.732 s (Gemma 3 270M) per 10^9 PGU, and the
programs before M12, on 16 + 16 tokens, 97.454 s and 135.562 s (derived, one proof each:
`research/runs/M12-full-requests.md`, section 17). The reading above is evidence still, not proof: the
server's build was not compared with the source.


### H17. The 256-bit multiply-add, what a new table takes, the map of recursion keys, the GPU prover's fallback (milestone M13)

Read on 29 Nov 2026 for milestone M13 (`plan/BUILD-PLAN.md`, "Milestone M13"), which costs an inner-product
operation for SP1 without building one. Read in the crates of release 6.10.0 as cargo's registry holds them, the
versions that `crates/sp1/Cargo.lock` pins, and for `sp1-gpu/` and SP1's scripts in the copy of tag `v6.10.0`
(commit `d83ed91`) under the ignored `attachments/raw/sp1-src/`, whose files of the same names are byte for byte
those of the registry (ten compared: `research/runs/M13-exit-test.md`, section 2, where the SHA-256 of every file
read is listed too). Nothing of SP1 was built or run for this reading. Paths are relative to each crate (`R/` for
the registry's `sp1-*-6.10.0/`, `clone/` for the copy).

**The 256-bit multiply-add.**

| What | Where | Value |
|---|---|---|
| The guest's system call | `sp1-zkvm-6.10.0/src/syscalls/uint256_ops.rs`, 40 to 74 (the function at 52); `src/syscalls/mod.rs`, 177 to 178 | `syscall_uint256_mul_with_carry(a, b, c, d, e)`: five pointers to `[u64; 4]`, aligned on 8 bytes; one `ecall` with `UINT256_MUL_CARRY = 0x00_01_01_31` in `t0` and the pointers in `a0` to `a4`; "Computes (a * b + c)", `d` the low 256 bits and `e` the high 256 bits (quoted). A `pub extern "C" fn`, so a safe call from Rust |
| The code's bytes | `sp1-core-executor-6.10.0/src/syscall_code.rs`, 12 to 25 | byte 0 the identifier, byte 1 "whether the handler of the system call has its own table" (here 1), byte 2 unused, "each syscall instruction increments the clock by 256 additionally" (quoted). The cycles this repository reports are instructions executed (`src/report.rs`, 45 to 47; `crates/sp1/src/lib.rs`, 151 to 154), so the `ecall` counts as one |
| What the executor does | `sp1-core-executor-6.10.0/src/vm/syscall/uint256_ops.rs`, 71 to 126 | `a` and `b` from the call's two arguments, the pointers to `c`, `d` and `e` read from registers x12, x13 and x14 (81 to 89); four words read from each of `a`, `b` and `c`, four written to each of `d` and `e`, each slice at a clock of its own (107 to 125): 20 words of memory and 3 registers a call. `touched_addresses` gives 20 for it (`src/syscall_code.rs`, 473) |
| Its table | `src/air.rs`, 471 to 480; `src/artifacts/rv64im_costs.json`, line 43; `src/artifacts/rv64im_complexity.json`, line 41 | `Uint256Ops`: one row a call (every table but three hashes has one row an event), **477 columns, 297 constraints** |
| The table's columns | `sp1-core-machine-6.10.0/src/syscall/precompiles/uint256_ops/air.rs`, 58 to 113 | the clock; five pointers with four address additions each; three register reads; the 12 words read with their bytes (`MemoryAccessColsU8`); the 8 words written; the arithmetic (`FieldOpCols<U256Field>`); three selectors |
| The arithmetic | same file, 350 to 374 | `a * b + c` over the limbs of the three, with the "modulus" 2^256: `eval_add_mul_and_carry`, whose result is `d` and whose carry is `e` (376 to 394) |
| `c` and `d` may be one place | same file, 328 to 394; the executor, 105 to 125 | `c` is read at the call's clock plus 2 and `d` written at plus 3; nothing requires the two pointers to differ, so `d` may overwrite `c` (an accumulator in place). Read, not proved |
| Retained in the shard that made it | `src/opts.rs`, 142 to 147; `src/retain.rs`, 17 to 18 and 36 | `SP1CoreOpts::default` keeps the events of `UINT256_ADD_CARRY` and `UINT256_MUL_CARRY` in their shard, as those of SHA-256 and Poseidon2 |
| How the gas model and the sharding count a retained call | `src/vm/gas.rs`, 265 to 272 and 338 to 348; `src/vm/shapes.rs`, 153 to 173 and 175 to 211; `src/estimating.rs`, 469 to 474; `src/splicing.rs`, 480 to 486 | the table's rows are added; the flag `syscall_sent` is not set, so the call adds **no row of `Global` and none of `SyscallCore`**, which a deferred call adds |
| The words a retained call touches | `src/estimating.rs`, 546 to 562; `src/vm/gas.rs`, 206 to 219 | each of the 20 goes through `handle_mem_event`, as an instruction's access does, with the flag unset: a word that the shard meets for the first time adds one row of `MemoryLocal` and two of `Global` (502 elements, H16), and **an instruction that touches the word afterwards adds nothing**. The extra count when an instruction touches a word that a call touched holds for deferred calls, in the sharding (the last row of this table) |
| The `ecall` itself | `rv64im_costs.json`, line 3; `rv64im_complexity.json`, line 3 | one row of `SyscallInstrs`: 65 columns, 93 constraints |
| What one call costs in prover gas | the formula of C5 and H14 (`src/vm/gas.rs`, 95 to 98; `src/report.rs`, 17 and 74 to 80) | the rows above, (3 x 477 + 297) + (3 x 65 + 93) = 2,016 units of the internal figure, 10.555 PGU, before the instructions that prepare the operands and the words the call meets first in the shard (derived: `python3 -I model/m13_precompile.py`) |
| What "the first time in a shard" means for the gas | `src/opts.rs`, 23 to 35; `sp1-prover-6.10.0/src/worker/prover/execute.rs`, 184 to 190 | the gas estimate treats each chunk of `GAS_TRACE_CHUNK_THRESHOLD` = 2^27 memory entries as a shard for this count, whatever the proving shards are ("each chunk is treated as a shard for memory-boundary accounting", quoted; H4 and H16 read it first). So code that makes more memory accesses a term, as a call of the 256-bit operation does (20 words against a loop's 3), meets more chunks and pays more first reads for the same data. Read, not measured |
| Aside: deferred calls | `src/splicing.rs`, 484 and 492; `src/estimating.rs`, 455 and 473 | the sharding sets the flag before a deferred call runs, the gas model after it: in the sharding a deferred call's words are counted again when an instruction next touches them, and in the gas model they are not. Read, not run; nothing in M13 uses a deferred call |

**What a new table takes in v6.10.0.** SP1's guide (`R/sp1-core-machine-6.10.0/src/syscall/precompiles/README.md`) is
not the code of this release: `impl Syscall for`, `default_syscall_map` and `estimate_area` are in no `.rs` file of
`sp1-core-executor`, `sp1-core-machine`, `sp1-zkvm` or `sp1-prover` 6.10.0, and `num_extra_cycles` only in code that is
commented out (`sp1-core-machine-6.10.0/src/syscall/instructions/mod.rs`, 131 and 143). The places that name the
256-bit table and its call are the guide that holds for this release:

| Part | Where (6.10.0) |
|---|---|
| The guest's call and its code | `sp1-zkvm`: `src/syscalls/uint256_ops.rs`; `src/syscalls/mod.rs`, 177 to 178 |
| The code, its table, its counts | `sp1-core-executor`: `src/syscall_code.rs` (the variant 167 to 168; `from_u32` 239; `uint256_op_map` 300 to 307; `as_air_id` 352 to 353 and its user form 410 to 411; `touched_addresses` 473; `touched_pages` 521) |
| Running it, in both executors | `src/vm/syscall.rs`, 373 to 374, and `src/vm/syscall/uint256_ops.rs`; `src/minimal/ecall.rs`, 163 to 164, and `src/minimal/precompiles/uint256_ops.rs` |
| Its event | `src/events/precompiles/uint256_ops.rs`; `src/events/precompiles/mod.rs`, 87, 147 and 200 |
| Its identifier, its rows | `src/air.rs`, 103 to 105, 440 to 469 (`is_precompile`), 471 to 480 |
| Its cost and complexity, for the gas model | `src/artifacts/rv64im_costs.json` (read by `src/vm/gas.rs`, 41, `src/vm/shapes.rs`, 58, and `src/utils.rs`, 105), `rv64im_complexity.json` and `rv64im_complexity_mprotect.json` (`src/vm/gas.rs`, 373 and 375); held to the machine by the tests `core_air_cost_consistency` and `core_air_complexity_consistency` (`sp1-core-machine-6.10.0/src/riscv/mod.rs`, 1762 to 1785) |
| Kept in its shard | `src/retain.rs`; `src/opts.rs`, 142 to 147 |
| The table | `sp1-core-machine`: `src/syscall/precompiles/uint256_ops/` (`mod.rs`: trace; `air.rs`: columns and constraints) |
| The machine | `src/riscv/mod.rs`: the enum `RiscvAir`, 97 to 342 (the two variants 307 to 309); the list of `machine()`, 349 to 806 (440 to 441); the clusters of tables a shard may have, 569 to 594 (a cluster of its own, for deferred events) and 717 to 759 (the extensions of the core cluster, among them `Uint256Ops` and `Poseidon2`, in groups of none, one and all); `get_chips_and_costs`, 827 to 1460 (1057 to 1064) |

**A call has a fixed number of rows.** `RiscvAirId::rows_per_event` gives one number for each table
(`R/sp1-core-executor-6.10.0/src/air.rs`, 471 to 480: 80 for `ShaCompress`, 48 for `ShaExtend`, 24 for
`KeccakPermute`, 1 for every other), and the gas model, the sharding and the report multiply the calls of a table
by it (`src/vm/gas.rs`, 83, 90, 268 and 361; `src/vm/shapes.rs`, 161; `src/utils.rs`, 128); a table's own trace counts
its rows the same way (`sp1-core-machine-6.10.0/src/syscall/precompiles/sha256/compress/trace.rs`, 30 to 36: "Each
compress syscall takes 80 rows", quoted). So a dedicated inner-product table either takes a fixed number of terms a
call, and a longer dot is several calls, or SP1's accounting of rows changes with it. Read, not tried.

A table has a user twin for SP1's mode of untrusted programs (feature `mprotect`) in 50 of the 72 tables of
`RiscvAir`; the other 22 have none (counted from `src/riscv/mod.rs`, 97 to 342), among them `Sha256Extend`,
`Sha256Compress` and `KeccakP`, whose calls are received by control tables that do have twins
(`Sha256ExtendControlUser`, `Sha256CompressControlUser`, `KeccakPControlUser`; the clusters of mode `mprotect`, 596 to 622).
Every table that receives a call has one, but for `Mprotect` and `SigReturn`, which exist only for that mode (the
clusters of mode `mprotect`, 620 to 621). A twin is needed only for mode `mprotect`: the release's map of keys, 32
clusters (below), is of the machine without it, so a fork that keeps that mode off needs none. The file
`src/vm/chip_complexity.json` of `sp1-core-executor` is read by no `.rs` file of SP1 6.10.0 and its values differ
from the files above (427 constraints for `Uint256Ops`); nothing here uses it.

**The map of recursion keys.**

| What | Where | Value |
|---|---|---|
| The shapes a recursion program can have | `R/sp1-prover-6.10.0/src/shapes.rs`, 702 to 740 | one "normalize" shape for every combination of four parameters (742 to 755; 697 to 700) and every cluster of tables of the core machine, then the compose shapes of arity 1 to 4 (`DEFAULT_ARITY`, 71), the deferred and the shrink shape |
| Their number | the constants: `MAX_PROGRAM_SIZE` = 2^22 (`sp1-core-executor-6.10.0/src/program.rs`, 28), `CORE_LOG_STACKING_HEIGHT` = 21 and `CORE_MAX_LOG_ROW_COUNT` = 22 (`sp1-prover-6.10.0/src/components.rs`, 16 to 17), `PADDED_ELEMENT_THRESHOLD` = 2^28 + 2^27 + 2^21 (`shapes.rs`, 95 to 96), 16, 2 and 7 preprocessed columns of the program, range and byte tables | 5,808 combinations for each of 32 clusters (8 of the core cluster, 1 special, 1 of the memory boundary, 22 of precompiles), and 6 more: **185,862 shapes** (derived: `python3 -I model/m13_precompile.py`) |
| The map the release ships | `R/sp1-prover-6.10.0/src/vk_map.bin`, 7,434,488 bytes | a count of 8 bytes, then 40 bytes a key (8 field elements of 4 bytes, an index of 8): **185,862 keys**, their indices a permutation of 0 to 185,861; `vk_map_dummy.bin`, 400,008 bytes, the same layout with 10,000 (counted from the files: `python3 -I model/m13_precompile.py --sp1 DIR`). The plan's reading of the count was right |
| How the prover takes it | `src/recursion.rs`, 47 to 111 | the file is compiled in (57); `from_map` fills the map up with dummy keys to the number of shapes the machine has, "This allows us to build partial vk maps for development purposes" (64 to 78, quoted), and commits a Merkle tree over the keys (83 to 86) |
| How it is built | `src/shapes.rs`, `build_vk_map`, 471 to 520 and on; `clone/crates/prover/scripts/build_recursion_vks.rs`, 1 to 44 | every shape's recursion program compiled and set up, by workers whose numbers are parameters; the script takes a range of shapes, `--start` and `--end`. **The source gives no time** for one key or for the map, and nothing was run |
| A map of the shapes one proof uses | `src/shapes.rs`, `test_build_vk_map`, 1031 to 1133 (feature `experimental`); `clone/sp1-gpu/crates/perf/src/bin/vk_gen.rs`, 1 to 16 and 63 to 116 | prove once, keep the shapes the proof used and the last 12 of the list, build only their keys, prove again with the keys checked. SP1's own development path, on the CPU and on a GPU |
| The root a verifier holds | `R/sp1-verifier-6.10.0/src/recursion_vks.rs`, 7 and 16 to 20; `src/compressed/internal.rs`, 35 to 64 | the verifier of compressed proofs, which `crates/verifier` uses, takes the root and the number of keys from `vk-artifacts/verifier_vks.bin`, 41 bytes: the root (8 field elements), the flag of key checks (1) and **185,862** (decoded). Its fields are private and its only constructor takes that file's values |
| What it requires of a proof | `src/compressed/internal.rs`, 123 to 143 | a Merkle path of the length the count implies, a leaf index below the count, the path from the proof's compress key to the root, and that root in the proof's public values |
| `VK_ROOT_BYTES` | `src/lib.rs`, 21 to 28; `src/tests.rs`, 17 to 23 | the same root as 32 bytes of BN254, for the Groth16 and PLONK verifiers; the plan of M13 cited these lines for the compressed verifier, which reads the file above instead |

**SP1's GPU prover and a table without CUDA code** (`clone/sp1-gpu/`):

| What | Where | Value |
|---|---|---|
| Traces | `crates/tracegen/src/lib.rs`, 65 to 91, 94 to 137 and 141 to 175 | a shard's tables are split into those with a trace generator on the card and the rest; the rest are traced on the CPU, in parallel, and copied to the card |
| Which core tables have one | `crates/tracegen/src/riscv/mod.rs`, 9 to 16 | `Global` alone ("Other chips don't have `CudaTracegenAir` implemented yet", quoted): every other table of the core machine, the 256-bit one among them, is traced on the CPU |
| Constraints | `crates/zerocheck/src/prover.rs`, 1 to 7, 107 (`compile_chips`) and 497 (`upload_machine_bytecode`) | each table's constraints are compiled to bytecode that generic CUDA kernels interpret |

The plan's reading holds: a new table needs no CUDA code. Its trace is CPU work, and milestone M9 found
the card waiting while the CPUs worked (H15); how much a new table would add was not measured.

**What follows for M13, as a reading.** Of SP1 6.10.0's operations, the 256-bit multiply-add is the one the plan
names for the check's sums: a product and a sum with no modulus, in one row. A call costs its table's row and the
`ecall`'s, 10.555 PGU, plus whatever
instructions write its operands and the words it meets first in a shard; it adds no `Global` row, unlike a deferred
call. One call can hold both challenges of a term of the check, in two lanes of 128 bits (step 3 of M13 measures
it). A dedicated table would change the machine (`RiscvAir`, its clusters), so the shapes, so the map of recursion
keys and its root, which `sp1-verifier` reads from a file compiled into it: a fork of `sp1-prover`'s map and of
`sp1-verifier`'s file, as the plan expected. A new table that is retained and its own deferred cluster, as the 256-bit
one is, would make 34 clusters (9 of the core cluster with 7 extensions, 23 of precompiles), 197,478 shapes (derived
by the same script). Whether the 185,862 keys of the clusters that do not hold the new table stay as they are was not
established.

**Where this differs from the plan's reading** (`plan/BUILD-PLAN.md`, "Milestone M13", "What is known"):
- The extra rows for "a word that a system call touched" when an instruction touches it next apply to deferred calls,
  and there in the sharding, not in the gas model; the 256-bit call is retained, and adds neither those nor a
  `Global` row a call.
- `sp1-verifier`'s verifier of compressed proofs takes its root from `vk-artifacts/verifier_vks.bin`, not from
  `src/lib.rs`, 21 to 28, which hold the same root for Groth16 and PLONK.
- Not every table of the core machine has a user twin: 22 of 72 have none. Every table that receives a call has one,
  but for the two that exist only for mode `mprotect`, and a twin is needed only for that mode, which the release's
  map of keys is built without.
- SP1's guide to adding a precompile is not the code of 6.10.0; the list above, from the 256-bit table's own files,
  replaces it for this release.

**Not established.** How long building a map of 185,862 keys takes, or one key; whether a partial map of the shapes
the proofs use is enough for a fork's verifier beside the padding of `from_map` (read, not tried); whether the keys
of the clusters without a new table would stay valid; the GPU's time for a table traced on the CPU. That
`c` and `d` may be the same place is read in the constraints and the executor, not proved by running a proof.

### H18. Where SP1's native executor is written and run from (item 6 of the roadmap, the benchmark adapter)

Read on 3 Dec 2026, after the adapter's rehearsal on one H200 (`research/runs/adapter-rehearsal.md`) found a file of
SP1 written to `/tmp` and run from there. Read in the crate of release 6.10.0 as cargo's registry holds it, the
version that `crates/sp1/Cargo.lock` pins: `sp1-core-executor-runner-6.10.0/src/lib.rs` (SHA-256
`9372789be5f7ed120c8ee4b205c2a5a52688e5b3c66a4b74308850153fea155e`). Nothing of SP1 was built for this reading.

| What | Where | Value |
|---|---|---|
| A path given at build time | `src/lib.rs`, 39 to 42 | if the build saw `SP1_CORE_RUNNER_OVERRIDE_BINARY`, the executor is that file, and nothing is written |
| Otherwise, the file's name and folder | same file, 63 to 67 | `sp1-native-runner-bin-` and a hash of the embedded binary, in `std::env::temp_dir()` |
| An existing file is trusted | same file, 69 to 72 | if a file of that name exists, it is used as it is |
| How it is written | same file, 74 to 108 | the embedded bytes are written under a name with the process's id, made `0o755`, then renamed to the name above |

- `std::env::temp_dir()` is `TMPDIR` when it is set, and `/tmp` otherwise, on Unix (asserted: the documentation of
  Rust's standard library, https://doc.rust-lang.org/std/env/fn.temp_dir.html, read 3 Dec 2026).
- In the rehearsal the file had 3,021,552 bytes, and a process named after it ran while proving (measured, one run).
- **Consequence for the benchmark:** its runner mounts `/tmp` without the right to run programs (`noexec`; the
  record above), so the prover needs `TMPDIR` pointed at a folder that allows it, or a build with
  `SP1_CORE_RUNNER_OVERRIDE_BINARY`.

**Not established.** Whether pointing `TMPDIR` elsewhere is enough under the benchmark's runner (not tried); what
else of SP1 or its GPU server writes to `temp_dir()`.

### H19. SP1's released GPU server on compute capability 12.0: one RTX PRO 6000 Blackwell Server Edition

Run on 3 Dec 2026 (`research/runs/rtx-pro-6000-gpt2.md`). Before it, the released server had been run here on
compute capability 8.9 (L40S, milestones M5 to M12) and on one H200 (`research/runs/adapter-rehearsal.md`).

| What | Value | Grade |
|---|---|---|
| The card | "NVIDIA RTX PRO 6000 Blackwell Server Edition, 97887 MiB", driver 580.173.02, whose CUDA version `nvidia-smi` gives as 13.0 | measured |
| Its compute capability, and the card's kind | 12.0, in the column "Data Center" of NVIDIA's table, beside "NVIDIA RTX PRO 4500 Blackwell Server Edition"; the Workstation and Max-Q editions of the RTX PRO 6000 stand at 12.0 in the column "Workstation/Consumer" (https://developer.nvidia.com/cuda/gpus, read 3 Dec 2026, the page has no date) | asserted |
| The server | SP1 6.10.0's released `sp1-gpu-server`, 263,979,648 bytes, SHA-256 `4043fe250c471515e144f4ae722b7ea3afd9bdc257609d3bcd9fea6247f74537`, the file of every proof since M12; `libcudart.so.12` of the image `nvidia/cuda:12.9.1-devel-ubuntu24.04` | measured |
| `scripts/m5-gpu-setup.sh` on the card | "ACCEPTED: 1 card(s), none GeForce or Titan, CUDA 13.0" | measured |
| Proofs | the smallest proof, of a synthetic model, and the control of GPT-2 124M (the program before M12, 16 + 16 tokens), each made and verified on the machine; the control verified on the laptop too, with its ten changed copies refused | measured, one proof each |

- **Consequence:** the released server, unchanged, proves on this card; no build of SP1 was needed for it.
- The control had the same 594 shards as on an L40S, range for range, and its GPU permit was held 98.0 % of the time
  (H15). The permit for its core shards was held 218.8 s, against 267.3 s on machine 3 of M12; for its normalize
  proofs 190.5 s, against 124.7 s. Times of one proof on each of two machines that differ in more than the card.

**Not established.** Whether the released binary holds code compiled for compute capability 12.0 or the driver
compiles it when the server loads (its strings were not read for `sm_120`, as they were for `sm_89` in H12; SP1's
README names `CUDA_ARCHS="120"` for "Blackwell GeForce", item 14 of the table above); whether the recursion proofs
were slower because of the card, its code or the container's CPUs (its quota held it back in 627 of 4,717 periods);
the Workstation and Max-Q editions; the full request on this card.

### H20. SP1's WHIR and BaseFold verifiers, their parameters and Merkle trees; Poseidon2 in a guest (milestone M14)

Read on 7 Dec 2026 for milestone M14 (`plan/ROADMAP.md`, item 11; `research/runs/M14-exit-test.md`), which counts what
a verifier of a tensor-style proof hashes and multiplies in SP1's guest. Read in the crates of release 6.10.0 as cargo's
registry holds them, the versions that `spike/m14/Cargo.lock` pins. Their `.cargo_vcs_info.json` gives commit `d83ed91`
or `3c3aab8` of https://github.com/succinctlabs/sp1 (`5309d4d` of SP1's fork of Plonky3 for `p3-koala-bear`). For some
crates it marks the tree as changed when the crate was packaged (`"dirty": true`): `slop-whir`, `slop-merkle-tree`,
`sp1-prover`, `sp1-core-executor` and `p3-koala-bear`. The lines cited are the crates' own. Nothing of SP1 was changed;
the parameters were copied into `model/m14_verifier.py` to count, not run as SP1's verifiers.

| File (crate 6.10.0 unless named) | SHA-256 | Lines | What was read |
|---|---|---|---|
| `slop-whir`, `src/config.rs` | `e5202fe9515d89293e0c4fc525edd26fb905153c5153ef76672b0c63a54ae32f` | 78 to 121 | `big_beautiful_whir_config`: folding factor 4; a first domain of 2^21 with an interleaved height of 2^20; three rounds of 84, 21 and 12 queries on domains of 2^20, 2^19 and 2^18; 9 final queries; a final polynomial of degree 2^8; 2 out-of-domain samples a round; proof-of-work bits of 16 for the queries |
| `slop-whir`, `src/prover.rs` | `e547124377be4d6ff97c59a36f3d4caec8d4bf03b67b7a734c04b0c74e678a0f` | 1299 to 1304 | the one use of that configuration: a test of 2^28 elements of KoalaBear, `#[ignore = "test used for benchmarking"]` (quoted) |
| `slop-whir`, `src/verifier.rs` | `d40d5a1f62fa42f1b3d138916683171ceff8733780e9b4e7aa6c7a5b65b73016` | 276 to 371, 470 to 495 | the queries of each round open the previous round's tree, a leaf the 2^(folding factor) values folded at a query; the final queries open the last tree; the loop over several commitments opened with the same queries |
| `slop-basefold`, `src/verifier.rs` | `63ff50a71042fe76578e252e63b8d5a4fd63ee4ba0f0ce08e0ea4954ba7e6901` | 228 to 285, 321 to 420 | the commitments of the columns opened at height log_len + log_blowup, a leaf a row of the columns; then one fold by 2 a round, each round a tree one level lower, a leaf a pair of elements of the extension |
| `slop-merkle-tree`, `src/tcs.rs` | `ba0b2c55f107c0f3992d3f4de9524e9471164522a925c64c89c0f7ac07b3e56c` | 102 to 175 | `verify_tensor_openings`: every path checked alone, the leaf hashed, then one compression a level (139 to 175) |
| `slop-koala-bear`, `src/koala_bear_poseidon2.rs` | `fd83fef4bee6148db526236180f7437ea149790bc86269ef23b626f1c59c82f7` | 30 to 34 | the extension `BinomialExtensionField<KoalaBear, 4>`; the leaf hasher `PaddingFreeSponge<KoalaPerm, 16, 8, 8>` (rate 8); the compressor `TruncatedPermutation<KoalaPerm, 2, 8, 16>` (one permutation for two digests of 8) |
| `slop-primitives`, `src/lib.rs` | `508f9712ac7fdd5ab0503db0faf0c4b380466743912e5348b01b318c24cf119f` | the whole file | `FriConfig`, as `core_fri_config` builds it: log_blowup, number of queries, proof-of-work bits |
| `sp1-primitives`, `src/fri_params.rs` | `4dc24214ff0b5ab8e364b6bed6c35ec20a29b60deec45b11890fb830490d2c95` | 5, 9 to 15, 44 to 59 | `core_fri_config`: `CORE_LOG_BLOWUP` = 2 and `unique_decoding_queries(2)` queries, a formula of two constants of lines 44 and 45, 100 and 16; `model/m14_verifier.py` evaluates it to 124. This repository claims no security level for it |
| `sp1-prover`, `src/components.rs` | `f65de7167613219ac9e8923d52b1b8da825e953e3fbe14955726183d6654d33b` | 16, 59 to 66 | the verifier of SP1's core proofs built from `core_fri_config()` with `CORE_LOG_STACKING_HEIGHT` = 21 |
| `p3-koala-bear` 0.4.3-succinct, `src/extension.rs` | `d0627f82d7cd224996f9287145d870ad36a61876471c232c4ab4597ee894a354` | 40 to 45 | the extension of degree 4 is by x^4 = 3; `spike/m14/verify` uses the same, and `model/m14_verifier.py` checks that it is a field |
| `sp1-lib`, `src/poseidon2.rs` | `5f9e8a34ed944e4b2918a1d2583002805e73f9ac9e6f9588c8900b07f9f09d14` | 1 to 110 | `Poseidon2State` (16 words; `permute` makes one call of the precompile) and `Poseidon2ByteHash::hash`: the length first, as a block of 24 bytes, then the input 24 bytes a block, 3 bytes an element. `sp1-zkvm`, `src/syscalls/poseidon2.rs` (`28df15cf884ddf9fde734d35f3fcab30c00ccd17c9b1b9041743abb2b47f95a3`), line 4, re-exports both |
| `sp1-core-executor`, `src/minimal/precompiles/poseidon2.rs` | `04af3dffe4da356eae017292bf6ac99ba257fb44efd4770f6f18baeb9686a422` | 1 to 30 | the executor's handler: 8 words of 64 bits at an address aligned on 8 bytes, read and written in place, permuted by SP1's own permutation (`inner_perm`) |
| `sp1-sdk`, `src/client.rs`; `src/prover/execute.rs` | `99ce57972e7eae1f75ca0730a6d67bccce428650fa5630972e0c5fdd3597f76c`; `a19b97bff9daec40a91ec0eb8d833642c0ba89b1db3fd2b5ecab6c4b07f375c0` | 163 to 165; 149 to 152 | `ProverClient::builder().light()`, a client that executes and verifies but does not prove; `execute(elf, stdin).calculate_gas(true)` |
| `sp1-core-executor`, `src/report.rs` | `6a1cb6b082855e3dab2e1aac59196ff92510758a8fe4f5011816e1c9004b46fc` | 29, 37 to 47, 77 | `syscall_counts` (the calls of each precompile, which `model/m14_verifier.py` checks against the input), `exit_code`, `total_instruction_count`, `gas()` |

- **Consequence for M14:** both openings were counted from SP1's own parameters: one with few queries (WHIR), one
  with many (BaseFold as SP1's core proofs use it). Their trees, leaves and hashes are SP1's, so each level of a path
  is one call of the precompile that `spike/m14` measured. No figure of the WHIR paper is used.
- **Left out of the count:** the proof-of-work checks (one hash each, a few an opening); the evaluations at the
  out-of-domain samples. Paths that share nodes are counted whole: an upper bound.

**Not established.** What either verifier costs when run as SP1's code in a guest (not run); whether a tensor proof
would use either configuration; any security level, which this repository does not give for any parameter set.

### H21. The shape of SP1's Poseidon2, for the bench of roadmap item 13

Read on 7 Dec 2026 for roadmap item 13 (`plan/ROADMAP.md`; `crates/tensor-gpu`), whose bench times a permutation of
the shape of SP1's Poseidon2 on a card: build B hashes its trees with it (`docs/07-stage4-build-b.md`, section 1).
Read in the crates of release 6.10.0 as cargo's registry holds them, the versions `crates/tensor-host/Cargo.lock` and
`crates/sp1/Cargo.lock` pin; `.cargo_vcs_info.json` of `sp1-primitives` gives commit `3c3aab8`. Nothing was copied but
the shape: no constant of the permutation is written in this repository (the bench draws its own, so its output is
not SP1's).

| File (crate) | SHA-256 | Lines | What was read |
|---|---|---|---|
| `sp1-primitives` 6.10.0, `src/lib.rs` | `0ba053582bcc29d99982e9d701464228c012f42d281a565c90ae374c7bbfdb47` | 40 to 45, 1133 to 1145 | the round constants of width 16 and 30 rounds, "created by a RNG" (quoted); `poseidon2_init` calls `slop_koala_bear::my_kb_16_perm`; `SP1Perm` is `Poseidon2<SP1Field, Poseidon2ExternalMatrixGeneral, SP1DiffusionMatrix, 16, 3>`: width 16 and the S-box x^3 |
| `slop-koala-bear` 6.10.0, `src/koala_bear_poseidon2.rs` | `fd83fef4bee6148db526236180f7437ea149790bc86269ef23b626f1c59c82f7` | 48 to 61 | `my_kb_16_perm`: 8 full rounds (`ROUNDS_F`) and 20 partial (`ROUNDS_P`), the external layer `Poseidon2ExternalMatrixGeneral`, the internal `DiffusionMatrixKoalaBear` |
| `p3-poseidon2` 0.4.3-succinct, `src/lib.rs` | `c28665ff539ab5bdc8c085e2aba640d912c949ce430d23df32512c778d909520` | 109 to 132, 177 to 200 | the order: the external layer, then 4 full rounds (constants added to all 16 words, the S-box on all, the external layer), 20 partial (a constant added to the first word, the S-box on it, the internal layer), 4 full rounds |
| `p3-poseidon2` 0.4.3-succinct, `src/matrix.rs` | `6c79f8036c4a44dad2f176a65daf4f75ef64b62c84c3b748f40f95faba999087` | 40 to 56, 92 to 160 | the external layer: the 4 x 4 matrix of rows (2 3 1 1), (1 2 3 1), (1 1 2 3), (3 1 1 2) on each four words, in 8 additions and 2 doublings, then to each word the sum of the words in its place in the four groups |
| `p3-poseidon2` 0.4.3-succinct, `src/diffusion.rs` | `0972498cd900465012a60ba27910bd1686da969605c2a5593b730df6fec57161` | 20 to 29 | the internal layer: the sum of the 16 words, then each word times its entry of a diagonal, plus that sum |

- **Consequence for the bench:** `include/zk/perm.cuh` (`shape_permute`) has these rounds, layers and S-box over
  KoalaBear, in Montgomery form, with constants drawn from SplitMix64. Its diagonal is 16 general elements multiplied
  in full; SP1's `DiffusionMatrixKoalaBear` was not read, and if its entries are small and multiplied by shifts, a
  call of SP1's costs less than the bench's, never more. `bench check` holds the card's permutation to the host's.
- **Not established:** that the bench's time a call is SP1's own on that card (SP1's GPU code was not read or run);
  anything about the permutation's security, which this repository does not assess.

### H22. The version a proof of SP1 6.10.0 carries, which its verifier compares (milestones M20 and M21)

Read on 8 Dec 2026, when the line of SP1's verifier on the first card's proof named `v6.1.0`, where
`model/m20_card.py` had expected the crates' version, 6.10.0. Read in the crates of release 6.10.0 as cargo's registry
holds them, the versions `crates/tensor-host/Cargo.lock` pins; `.cargo_vcs_info.json` of `sp1-sdk` and `sp1-prover`
gives commit `d83ed91`.

| File (crate) | SHA-256 | Lines | What was read |
|---|---|---|---|
| `sp1-prover` 6.10.0, `SP1_CIRCUIT_VERSION` | `6e08f6ed82d942b8178a610de497297e2e4c1a3f7f864b26e0afd0c301f227cd` | all (six bytes, no newline) | `v6.1.0` |
| `sp1-prover` 6.10.0, `src/lib.rs` | `0ec524121b1398d8585c86700c4401b42d00bb6137ec853c3b5a65c03e1d282e` | 15 to 19 | `SP1_CIRCUIT_VERSION`, that file's text; its comment: "The global version for all components of SP1", to be "updated whenever any step in verifying an SP1 proof changes" |
| `sp1-prover` 6.10.0, `src/worker/controller/mod.rs` | `47e6b7775e421b5c873a87e04bb40c70b56cf5fe80e0ef13ef16c7354802330c` | 514 to 520 | a proof made is paired with its public values and `sp1_version: SP1_CIRCUIT_VERSION` |
| `sp1-sdk` 6.10.0, `src/proof.rs` | `965e9e80e556c763aabed44a0f361e0c2af2b7cf55961b82ad2cf07c1fc497ed` | 60 to 80 | `SP1ProofWithPublicValues` keeps that version in its field `sp1_version` |
| `sp1-sdk` 6.10.0, `src/prover.rs` | `7b31ea979a6ff09067aeb8e05379ac30c2611f869ba7e34e04d6fb5e87276c45` | 53 to 56, 78, 143 to 155 | `Prover::version` is `SP1_CIRCUIT_VERSION`; `verify` passes it to `verify_proof`, which returns `VersionMismatch` when the proof's `sp1_version` differs, before it reads the proof |

- **Consequence for M20 and M21:** the field `sp1_version` of the lines `RESULT card_sp1_verify` is the proof's
  circuit version, `v6.1.0` for SP1 6.10.0, and SP1's verifier accepts a proof only if that version is its own. The
  crates' version is the one `Cargo.lock` pins, `=6.10.0`. `model/m20_card.py` requires `v6.1.0` since this
  reading. This is not a security property: the version is a string the proof carries.

### H23. The guest's two allocators, and SP1's profiler of a guest's cycles (milestone M24)

Read on 8 Dec 2026, for roadmap item 18, in the crates of release 6.10.0 as cargo's registry holds them
(`.cargo_vcs_info.json` of `sp1-zkvm` gives commit `d83ed91`).

| File (crate) | SHA-256 | Lines | What was read |
|---|---|---|---|
| `sp1-zkvm` 6.10.0, `Cargo.toml` | `7c37cbb367fd1daa5d37c6590eba5d62913b9ed2d32d83a2d8c388eff9bd433b` | 37 | the feature `bump`, off by default, with no dependency of its own |
| `sp1-zkvm` 6.10.0, `src/allocators/mod.rs` | `20be62be4ddb6308eb8fdddab6b472f8f094fcc3ca1a32d1e06ae8510da6242c` | all | with `bump` the module `bump` is the allocator; without it, `embedded` |
| `sp1-zkvm` 6.10.0, `src/allocators/embedded.rs` | `7e01cf449e5c1fb25d4e0960fbb45d1e880e622c3c76d7ead27c1defd7044b1e` | all | the default: `embedded_alloc::TlsfHeap`, which allocates and frees; a region at the top of memory is kept for the inputs |
| `sp1-zkvm` 6.10.0, `src/allocators/bump.rs` | `e33f20f777e99031a0a08d40b34ce8c8f11a16c861fd05fdcef3b8dfb685855d` | all | `alloc` is `sys_alloc_aligned`; `dealloc` does nothing |
| `sp1-zkvm` 6.10.0, `src/syscalls/memory.rs` | `95d550307439b621238c8d4f23ec87d30d6b68180b4d3a11f30911e7369339d5` | 15 to 55 | with `bump`, `sys_alloc_aligned` moves one pointer up from the end of the program, and panics with "Memory limit exceeded" past `MAXIMUM_MEMORY_SIZE` |
| `sp1-zkvm` 6.10.0, `src/lib.rs` | `c3fa0eee3e084d9feb192b9d03dfe77c3b98023c2f28c754a0cb39a7a0f59bb0` | 72 to 142, 181 to 185, 225 to 226 | with `bump` an input is read into memory the allocator gives; without it, into the reserved region. The heap's end is `MAXIMUM_MEMORY_SIZE` with `bump` |
| `sp1-core-executor` 6.10.0, `src/minimal/arch/portable/mod.rs` | `390d9e04696147ac741f2d1cb8a1d8f77fab4d0f6a29d4768d6fdbb852e5cc0f` | 486 to 505 | with the feature `profiling`, the variable `TRACE_FILE` makes the executor write a trace of sampled cycles by function, one sample every `TRACE_SAMPLE_RATE` cycles |

- **Consequence for M24:** `crates/tensor-model-guest` takes `sp1-zkvm` with the feature `bump`. Nothing the guest
  allocates is given back, so its memory grows with the statement; a run past SP1's memory panics and gives no proof.
  The guest's runs on GPT-2 124M's full request ended, at pieces of 2^25 and 2^28; how much memory they took was not
  measured. The two recorded guests and the slice's and the block's guests keep the default allocator.
- **The profiler** was used once, in a build of `crates/tensor-host` with `sp1-sdk`'s feature `profiling` turned on
  in a temporary change that was not committed, on M20's proof, one sample every 2,000 cycles: about three tenths of
  the samples were inside the default allocator. That is what pointed at the allocator; it is a sampled profile
  read once and not a figure of a record. The measurement is the trial of `research/runs/M24-guest.md`: 190,778,784
  PGU reported with the default allocator and 150,963,988 with `bump`, the rest of the guest the same.
- The feature `experimental` of SP1's crates stays off; `bump` and `profiling` are other features.

### H24. SP1's permutation over several states at once: the field's packed form (milestone M26)

Read on 9 Dec 2026, for roadmap item 20, in the crates of release 6.10.0 and the two of Plonky3 they pin, as
cargo's registry holds them (`slop-koala-bear` 6.10.0's `Cargo.toml` asks for `p3-koala-bear` `=0.4.3-succinct`).

| File (crate) | SHA-256 | What was read |
|---|---|---|
| `sp1-primitives` 6.10.0, `src/lib.rs` | `0ba053582bcc29d99982e9d701464228c012f42d281a565c90ae374c7bbfdb47` | `poseidon2_init` returns `slop_koala_bear::my_kb_16_perm()`; `SP1Perm` is `Poseidon2<SP1Field, Poseidon2ExternalMatrixGeneral, DiffusionMatrixKoalaBear, 16, 3>` |
| `slop-koala-bear` 6.10.0, `src/lib.rs` and `src/koala_bear_poseidon2.rs` | `1f638f6db2d5ceefa78ae9a17bef0366310222bf88a35d30b7014520f35ae12e`, `fd83fef4bee6148db526236180f7437ea149790bc86269ef23b626f1c59c82f7` | the crate gives `p3_koala_bear`'s names again; `my_kb_16_perm` makes the permutation from the crate's own constants |
| `slop-algebra` 6.10.0, `src/lib.rs` | `69fde71039ee5f05351916095ff740a31231935bcd48042c64bc5a2799d3c960` | it gives `p3_field`'s names again (`Field`, `PackedValue`) |
| `p3-koala-bear` 0.4.3-succinct, `src/koala_bear.rs` and `src/lib.rs` | `50952e7152f768ce2845a9fc7502bdd90d150f66a446162beba138dc1885cfab`, `9e75972daa053a3010412649a386e6dd43765db5ff99508c880227d9f9395be7` | `Field::Packing` of KoalaBear is chosen when the crate is compiled: NEON's form on aarch64, AVX-512's on x86-64 with `avx512f` and rustc 1.89 or later, AVX2's with `avx2`, and the field itself otherwise |
| `p3-koala-bear` 0.4.3-succinct, `src/x86_64_avx512/poseidon2.rs` | `43ab1bd4f027cda0e89a78a0bc5e73db1c50845997beab93fbe7ecf75de752a0` | `DiffusionMatrixKoalaBear` is a `DiffusionPermutation` of the packed form too, at widths 16 and 24 (the same in the folders of AVX2 and NEON) |
| `p3-poseidon2` 0.4.3-succinct, `src/lib.rs` | `c28665ff539ab5bdc8c085e2aba640d912c949ce430d23df32512c778d909520` | lines 169 to 203: `Poseidon2` is a `Permutation<[AF; WIDTH]>` for any `AF: AbstractField` over its field, with the same rounds and the same constants |
| `p3-field` 0.4.3-succinct, `src/packed.rs` | `cb7cfac0872bf9c24744acf40042caf6a90d75546173c86be2b870a094ee68c6` | `PackedValue`: `WIDTH`, `from_fn`, `as_slice` |

- **Consequence for M26:** `tensor_host::native_many` hands SP1's permutation 16 values of `Field::Packing`, each
  holding one element of `WIDTH` states, and reads the states back. The permutation is the object `poseidon2_init`
  returns, with SP1's constants; no constant of it is written in this repository. `crates/tensor-host/tests/many.rs`
  holds it to the permutation of one state, state for state.
- **The width depends on the build.** On the laptop (aarch64) it is 4. On x86-64 a build without flags has the
  field itself, a width of 1; `scripts/m20-gpu.sh` builds `crates/tensor-host` with `-C target-cpu=native` since
  M26, and the record's line `RESULT card_trees` gives the width a run had. The guests are not built with that
  flag: the machine builds no guest (`SP1_SKIP_PROGRAM_BUILD`).
- Not read: how the packed forms multiply. They are held to the plain form by the test above on this machine's
  build, and on a card's machine by the proof's bytes, which are compared with the CPU prover's.
- The feature `experimental` of SP1's crates stays off.

### H25. The constants of SP1's permutation, read when the program runs (milestone M36)

Read on 16 Dec 2026, for the trees on the card, in the files of H24's table (`slop-koala-bear` 6.10.0,
`src/koala_bear_poseidon2.rs`; `p3-poseidon2` 0.4.3-succinct, `src/lib.rs`), as cargo's registry holds them.

- `slop-koala-bear` exports the rounds' constants that its permutation is made with: `KoalaBear_BEGIN_EXT_CONSTS` and
  `KoalaBear_END_EXT_CONSTS`, four rounds of 16 words each, and `KoalaBear_PARTIAL_CONSTS`, a word for each of the 20
  partial rounds.
- The internal layer, `DiffusionMatrixKoalaBear`, exports no constants. Applied to the 16 unit vectors it gives the
  columns of its matrix, which is a diagonal plus one value everywhere. `sp1_perm` checks that form and stops if it
  does not hold.
- **Consequence for M36:** `tensor_host::sp1_perm` takes every constant from SP1's crate at run time and hands them to
  the card. None is written in this repository. That the whole is SP1's permutation is checked and not assumed: each
  engine compares it with SP1's before its first tree, and `tensor card-trees` on millions of states.

### H26. The public values' bytes, and a saved proof read again (milestone M40)

Read on 19 Dec 2026, for the session's two orders, in cargo's registry at the pinned versions.

- `sp1-primitives` 6.10.0, `src/io.rs`: `SP1PublicValues::as_slice` returns the buffer's bytes, the same bytes as
  `to_vec`, which `card.rs` already compared with the claim, `C` and the description's SHA-256. Since M40 the line
  `card_sp1_prove` also gives their SHA-256 (`public_values_sha256`), so that a session's two orders can be held to
  each other on a card.
- `sp1-sdk` 6.10.0, `src/proof.rs`: `SP1ProofWithPublicValues::load` reads a file that `save` wrote (bincode), as
  `tensor card-sp1-verify` reads it; `crates/tensor-host/tests/session.rs` reads each order's SP1 proofs with it and
  compares their public values.
- **Consequence for M40:** under `CARD_SP1=after` the session builds SP1's client, which starts SP1's GPU server (H15's
  table above), only after its last tensor proof and after giving the card back,
  so the server starts with the card as the session left it. How much memory the server then takes is for a card to
  show: the server sizes itself by the card (H12 above), and no card has run the order yet.
