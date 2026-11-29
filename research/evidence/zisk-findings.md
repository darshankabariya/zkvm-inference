# ZisK evidence file (primary sources fetched 20 Nov 2026)

> Evidence file collected on 20 Nov 2026 by an automated reader working from public sources only.
> Quotes are verbatim from the cited source at the cited commit or date. `<scratch>` stands for a local
> working folder that is not part of this repository. Which figures were re-checked by hand is listed in
> `docs/06-sources.md`. This file is partial: sections E and F (throughput, recursion) were not written.

Scope: ZisK zkVM (`0xPolygonHermez/zisk`) and its prover (`0xPolygonHermez/pil2-proofman`).
Everything below was fetched at the time of writing. Nothing is filled from memory.

## Versions and commits read

| Repo | Ref | Commit | Date | How read |
|---|---|---|---|---|
| 0xPolygonHermez/zisk | `main` (default branch) | `8fb64a9e0328a0cafe8ed84cc1ae808279869d6a` | 2026-11-11T19:51:06Z, "Merge pull request #1492 ... oss.scanner-guest-lto" | shallow clone (read-only, nothing built or run) + `gh api` |
| 0xPolygonHermez/zisk | workspace version | `Cargo.toml` L2: `version = "1.4.0-alpha"` | latest release tag `v1.4.0-alpha` = commit `64a1f1664184e76053686745d50c6b9aaa51b034`, published 2026-10-29T14:59:53Z | `gh api` |
| 0xPolygonHermez/pil2-proofman | `main` = tag `v1.4.0-alpha` | `27b2fc20d52d8b8899291505c27e156c7cd8ef9c` | 2026-10-28T16:15:31Z | `gh api` contents (no clone) |

Note: zisk `main` head (11 Nov) is 13 days newer than the `v1.4.0-alpha` tag (29 Oct); `Cargo.toml`
pins proofman crates at `1.4.0-alpha` (crates.io), L182-194.

URL pattern for every zisk file below:
`https://github.com/0xPolygonHermez/zisk/blob/8fb64a9e0328a0cafe8ed84cc1ae808279869d6a/<path>#L<line>`
URL pattern for every pil2-proofman file below:
`https://github.com/0xPolygonHermez/pil2-proofman/blob/27b2fc20d52d8b8899291505c27e156c7cd8ef9c/<path>#L<line>`

Last-commit dates of the key files (from `gh api repos/0xPolygonHermez/zisk/commits?path=...`):
`docs/ziskemu-op-costs.md`, `core/src/zisk_ops_costs.rs`, `emulator/src/emu_costs.rs` -> `6c05624854`, 2026-10-21
("add a version on ziskemu cost and update the costs"); `book/developer/limits.md`, `state-machines/main/pil/main.pil`
-> `dc873fd928`, 2026-10-16; `pil/zisk.pil` -> `68f583f435`, 2026-10-21; `pil/src/air_costs.rs` -> `3a62e190c5`,
2026-10-19; `documents/papers/whitepaper.pdf` -> `6da36c6c2e`, 2026-05-27; `common/src/hash_mode.rs` -> `5383eb72b3`, 2026-10-20.

---

## A. Guest ISA and limits

### A1. ISA

- `book/developer/intro.md` L13-19: "The file `program.elf` is an RV64IMA ELF file, which means: - It uses 64-bit
  registers and operations ... - Each instruction takes 32 bits of binary code - It supports the following RISC-V
  extensions: - I: base integer instructions - M: integer multiplication and division instructions - A: atomic
  instructions"
- same file L21-31: "ZisK supports other RISC-V extensions in order to accommodate other source code compilers like C,
  C++, and Golang: - F: single-precision float instructions: - Supported through a software float library ... - D:
  double-precision float instructions ... - C: compressed instructions"
- `ziskbuild/src/lib.rs` L30: `pub const ZISK_TARGET: &str = "riscv64ima-zisk-zkvm-elf";`
- `ziskbuild/src/lib.rs` L119: `pub(crate) const GUEST_DEFAULT_RUSTFLAG: &str = "target-feature=+unaligned-scalar-mem";`
- `ziskbuild/src/lib.rs` L125: `pub const GUEST_TARGET_FEATURES: &[&str] = &["zba", "zbc", "zbkc", "zbkx", "zicond"];`
  and L127-132: "Zba is proven natively by ZisK ... so guest code may use it unconditionally, the same way it already
  uses the Zbb / Zbs / Zbkb instructions that the base target carries." `pub const GUEST_DEFAULT_TARGET_FEATURES: &[&str] = &["zba"];`
- `transpilers/riscv/Cargo.toml` `[features]`: `default = ["zba_native"]`; "Enable decoding of the RISC-V C
  (compressed, 16-bit) extension in the decoder and transpiler. OFF by default: without it a 2-byte parcel is an illegal
  instruction (IALIGN = 32), matching the EF RISC-V-target standard." `compressed = []`; `float = [...]`.
- `ziskasm/lang/c/README.md` L114-117: "It is built `rv64ima`, deliberately not `rv64imac`. ZisK decodes the compressed
  extension only under the `compressed` cargo feature, which is off by default, so a default ZisK is `IALIGN = 32` and
  rejects 16-bit instructions."
- Ethproofs zkVM table (https://ethproofs.org/docs/zkvms, fetched 2026-11-20): ZisK 1.4.0-alpha, ISA `rv64ima`.

### A2. Vector / SIMD: none

- Complete list of mnemonics the transpiler knows, `transpilers/riscv/src/riscv_inst_name.rs` (enum `RiscvInstName`,
  247 variant lines): Add AddUw Addi Addiw Addw Amo* And Andi Andn Auipc Bclr Bclri Beq Bext Bexti Bge Bgeu Binv Binvi
  Blt Bltu Bne Brev8 Bset Bseti C* (compressed) Clmul Clmulh Clmulr Clz Clzw Cpop Cpopw Csrr* Ctz Ctzw CzeroEqz
  CzeroNez Div* Ebreak Ecall F* (F/D float) Fence FenceI Jal Jalr Lb Lbu Ld Lh Lhu LrD LrW Lui Lw Lwu Max Maxu Min
  Minu Mul Mulh Mulhsu Mulhu Mulw Or OrcB Ori Orn Pack Packh Packw Rem* Reserved Rev8 Rol Rolw Ror Rori Roriw Rorw Sb
  ScD ScW Sd SextB SextH Sh Sh1add Sh1addUw Sh2add Sh2addUw Sh3add Sh3addUw Sll Slli SlliUw Slliw Sllw Slt Slti Sltiu
  Sltu Sra Srai Sraiw Sraw Srl Srli Srliw Srlw Sub Subw Sw Xnor Xor Xori Xperm4 Xperm8 ZextH.
  No vector (V) mnemonic (no `vsetvli`, `vadd`, ...). [counted-from-code]
- `transpilers/riscv/src/riscv_decoder.rs` `decode_32`: major opcodes handled are 3, 7, 15, 19, 23, 27, 35, 47, 51, 55,
  59, 67, 71, 75, 79, 83, 99, 103, 111, 115; L514 fall-through: `_ => (RiscvInstType::Invalid, RiscvInstName::Reserved, 0),`
  Major opcode 87 (0x57, OP-V) is not handled, so RVV instructions decode as Invalid/Reserved. [counted-from-code]
- grep for `vset|rvv|vector extension|simd` in `transpilers/riscv/src`, `book/`, `ziskos/entrypoint/src`: no hits.

### A3. RISC-V -> ZisK transpilation, steps per instruction

- `book/developer/intro.md` L256: "RV64IMA instructions are 32-bit long and 32-bit aligned. ZisK instruction addresses
  are 8-bit (i.e. byte) aligned. Most RV64IMA instructions can be transpiled to one single ZisK instruction, and they
  keep the ROM address of the RISC-V instruction they come from. However, atomic instructions require the combination of
  2, 3 or even 4 ZisK instructions."
- `core/src/zisk_rom.rs` L12-13: "Every RISC-V instruction can generate a different number of Zisk instructions: 1 (in
  most of the cases), 2, 3 or 4 (e.g. in instruction containing some atomic operations)."
- `book/developer/intro.md` L48-51: "ZisK: - Supports 3 64-bit registers, named a, b and c, plus a 1-bit flag register
  ... - Instructions always use a and b registers as operands, and c and flag registers as result, e.g. c = a AND b, flag = 0"
- `transpilers/riscv/src/riscv2zisk_context.rs` L122: `// ZisK supports the IMAC RISC-V instruction set`
- Whitepaper (in repo, `documents/papers/whitepaper.pdf`, "This document describes ZisK v0.16.1 [48cf7cc - 2026-20-03]"),
  p.4: "The transpilation is a deterministic, one-to-one rewriting from RISC-V instructions into one or more ZisK
  instructions; it is performed by a trusted off-chain tool and is not itself part of the proof. We therefore treat the
  transpiler as part of the trusted computing base."
- Zba `.uw` forms are 2 ZisK steps: `core/src/zisk_ops_costs.rs` L38-40: "sh<n>add and slli.uw are proven natively (a
  single Binary / BinaryExtension operation); the .uw shift-and-adds are transpiled to `and` + native sh<n>add, and
  add.uw to `and` + `add`, so their cost is the one of the sequence: one extra main step plus both ops."

Mapping of the instructions of interest (all 1 RISC-V instruction -> 1 ZisK instruction = 1 Main step):

| RISC-V | transpiler line (`riscv2zisk_context.rs`) | ZisK op (`core/src/zisk_ops.rs`) |
|---|---|---|
| lb | L220 `RiscvInstName::Lb => self.load_op(riscv_instruction, "signextend_b", 1, 4),` | L464 `(SignExtendB, "signextend_b", BinaryE, BINARY_E_COST, 0x27, ...)` |
| lbu | L221 `RiscvInstName::Lbu => self.load_op(riscv_instruction, "copyb", 1, 4),` | L419 `(CopyB, "copyb", Internal, INTERNAL_COST, 0x01, ...)` |
| ld | L226 `RiscvInstName::Ld => self.load_op(riscv_instruction, "copyb", 8, 4),` | copyb, Internal |
| mul | L264 `RiscvInstName::Mul => self.create_register_op(riscv_instruction, "mul", 4),` | L540 `(Mul, "mul", ArithAm32, ARITHAM32_COST, 0xb4, ...)` |
| add | L128-142: `copyb` if rs1==0 or rs2==0, else `self.create_register_op(riscv_instruction, "add", 4);` | L435 `(Add, "add", Binary, BINARY_ADD_COST, 0x0a, ...)` |
| addi | L170-183: nop/hint if rd==0; `copyb` if imm==0; else `self.immediate_op_or_x0_copyb(riscv_instruction, "add", 4);` | add |
| bne | L213 `RiscvInstName::Bne => self.create_branch_op(riscv_instruction, "eq", true, 4),` | L434 `(Eq, "eq", Binary, BINARY_COST, 0x09, ...)` |
| srli | L189 `RiscvInstName::Srli => self.immediate_op(riscv_instruction, "srl", 4),` | L459 `(Srl, "srl", BinaryE, BINARY_E_COST, 0x22, ...)` |
| and | L162 `RiscvInstName::And => self.create_register_op(riscv_instruction, "and", 4),` | L439 `(And, "and", Binary, BINARY_COST, 0x0e, ...)` |

`load_op` (L1156-1180): `zib.src_a("reg", i.rs1 ...); zib.ind_width(w); zib.src_b("ind", i.imm ...); zib.op(op); zib.store("reg", i.rd ...)`
i.e. a = reg[rs1], b = mem[a + imm] with width w, c = op(a,b) stored to reg[rd]. Comment L1151-1152:
"// lb rd, imm(rs1) //    signextend_b([%rs1], [a + imm]) -> [%rd]".

### A4. Address space, memory, ROM, input limits

- `core/src/mem.rs` L117-119: `pub const INPUT_ADDR: u64 = 0x1000_0000;` `pub const MAX_INPUT_SIZE: u64 = 0x8000_0000; // 2GB`
- `core/src/mem.rs` L126-128: `pub const RAM_ADDR: u64 = 0xa0000000;` `pub const RAM_SIZE: u64 = 0x20000000; // 512M`
- `core/src/mem.rs` L205-207: `pub const ROM_ADDR: u64 = 0x9000_0000;` `pub const ROM_SIZE: u64 = 0x08000000; // 128M`
- `pil/config.pil` L5: `const int ADDR_BITS = 32;`
- `state-machines/mem/pil/mem.pil` L20-22: "Initially the distance between address could up to 2^(36+3) bits = 2^39 =
  512 GB, but executor use only 32 bits for address, so the maximum memory size is 4 GB"
- `pil/zisk.pil` L95-97:
  `Mem(N: 2**22, base_address: 0xA000_0000, size_mb: 512, large_mem: 1, dual_mem: 1, lanes_x_row: 4);`
  `Mem(N: 2**22, base_address: 0x1000_0000, size_mb: 2048, large_mem: 1, free_input_mem: 1, enable_flag: enable_input_data) alias InputData;`
  `RomData(N: 2**22, base_address: 0x9000_0000, size_mb: 128, enable_flag: enable_rom_data, lanes_x_row: 2);`
- `book/developer/limits.md` L13-23 (summary table, verbatim):

  | Name | Limit | Max usage | Percentage |
  | :---- | :---- | :---- | :---- |
  | INPUT SIZE | < 2 GB | 20 MB (ETH) | 1 % |
  | ROM SIZE | 127 MB | 4 MB (ETH) | 3 % |
  | RAM SIZE | 507.75 MB | 256 MB (ETH) | 50 % |
  | TRACE SIZE | 32 GB | 7 GB (ETH) | 22 % |
  | MAX STEPS | 2^36 = 64 G | 2 G (ETH) | 3 % |
  | PROGRAM LENGTH | 2^22 = 4M | 600 k (ETH) | 14 % |
  | PHYS MEM (ASM) | 64 GB | N/A | N/A |
  | PHYS MEM (EMU) | 32 GB | N/A | N/A |
  | MEM COUNT & PLAN SLOTS | 6 GB | < 2 GB | 33 % |

- `book/developer/limits.md` L33: "Some very specific programs might require a higher input data size. Increasing the
  input data size would require PIL modification, assigning a larger virtual address space for the assembly, and it would
  consume more physical memory."
- L35: "We have plans to add to ZisK the support to consume input data as a stream. ... In this case, the shared memory
  would be used as a ring buffer, becoming virtually infinite."
- L41: "Currently, ZisK maps the ROM to the virtual address space between addresses 0x9000_0000 and 0x97FF_FFFF, i.e. 128
  MB. ... This leaves an effective limit of 126 MB for the program." (The summary table in the same file says 127 MB:
  internal inconsistency in the page.)
- L61: "This leaves an effective program RAM limit of 507.75 MB."
- L65: "Increasing the RAM size would require PIL modification ..."
- L83: "Currently, the maximum number of steps is 2^36 = 68719476736 (64 G steps) = 0x1000000000, as per PIL
  configuration. Note that the emulator's default cap is one step below that value, i.e. 2^36 - 1"
- L93: "The current limit is 2^22 = 4 M instructions, as per PIL configuration."
- `pil/config.pil` L1-2: `const int MAIN_STEP_BITS = 36;` `const int MAX_STEPS = 1 << MAIN_STEP_BITS;`
- `core/src/zisk_definitions.rs` L3-7: `pub const DEFAULT_MAX_STEPS: u64 = 0xF_FFFF_FFFF;` ... `pub const CHUNK_SIZE_BITS: usize = 18;` `pub const CHUNK_SIZE: u64 = 1 << CHUNK_SIZE_BITS;`
- Release notes v1.4.0-alpha (2026-10-29, https://github.com/0xPolygonHermez/zisk/releases/tag/v1.4.0-alpha): "Increased
  the guest input region to **2 GB**."
- Release notes v0.16.0 (2026-03-12): "The step limit has been increased from **2^32 to 2^36 steps** (64 Gigasteps)."

Read-only program data lives in the Rom AIR next to the instructions (so it shares the 2^22-row ROM budget):
- `state-machines/rom/pil/rom.pil` L8-20: columns are shared, "CODE / DATA": `col rom is_data; // is_data = 0  is_data = 1`,
  `col rom line; // line  address`, `a_offset_imm0 // value[0][0]` ... `jmp_offset1 // value[3][1]`; L37-40 four
  `mem_op(op: flags, mem_step: MEMORY_INIT_STEP, addr: line + {0,8,16,24}, ...)` per data row.
- `state-machines/rom/src/custom_rom.rs` L98-106: "Fill data rows from ro_data_64, starting after all code instruction
  rows. Each ROM data row packs 4 consecutive u64 values as per rom.pil"; L121-126: `if data_row_index >= RomRomTrace::<F>::NUM_ROWS { return Err(RomError::RomTooLarge { ... }) }`
- `book/developer/profiling.md` "ROM USAGE": "The ROM holds two things that consume rows: - the **program instructions**
  (one row each), and - the **ROM/RAM initialization** operations, which are packed **4 per row**"
- `pil/zisk.pil` L92: `Rom(N: 2**22);`
- derived: 2^22 rows x 4 words x 8 bytes = 2^27 bytes = 128 MB of initialised data if the ROM held no instructions at
  all, which equals the 128 MB ROM address window.

Can a guest hold 8 GB of data? No, per the limits above: input < 2 GB, ROM (code + read-only data) 128 MB window,
RAM 512 MB, 32-bit addresses (4 GB total address space). 8 GB of weights does not fit in any region or in the address
space. [counted-from-code + asserted in book]

### A5. Segment / chunk sizes

- `pil/zisk.pil` L91: `Main(N: 2**22, lanes_x_row: 4);`
- `state-machines/main/pil/main.pil` L24-35: "A "lane" is the full set of columns that proves ONE execution step. With
  `lanes_x_row` > 1 each row packs that many CONSECUTIVE steps ... A segment therefore holds N * lanes_x_row steps" ;
  `const int STEPS = N * lanes_x_row;`
- derived: Main segment = 2^22 x 4 = 2^24 = 16,777,216 steps.
- `state-machines/main/pil/main.pil` L703: `range_check(main_segment, min: 0, max: ((2**MAIN_STEP_BITS)/STEPS) - 1);`
  derived: 2^36 / 2^24 = 4096 Main segments at most per execution.
- Emulation/planning chunk: `core/src/zisk_definitions.rs` L6-7 `CHUNK_SIZE_BITS: usize = 18` (2^18 = 262,144 steps).
- Other instance heights (rows): Mem 2^22 (x4 lanes, x2 with dual), InputData 2^22, RomData 2^22 (x2 lanes), MemAlign
  2^21 / MemAlignLarge 2^23, MemAlign*Byte 2^22 / *Large 2^23, Arith 2^21, Binary* 2^22, BinaryAdd* 2^22,
  BinaryAddHi* 2^22, BinaryExtension* 2^22 (`pil/zisk.pil` L95-130).
- derived, for the note's workload: 10^12 loop iterations is at least 10^12 steps; 10^12 / 2^36 = 10^12 / 68,719,476,736
  = 14.55, so even at ONE step per iteration it exceeds the single-execution step limit 14.6 times; at 6 instructions per
  iteration, 6x10^12 / 2^36 = 87.3 times.

---

## B. Proof system

- Field and extension. Whitepaper p.3 (v0.16.1): "we use the Goldilocks prime field p = 2^64 - 2^32 + 1 ... We also fix
  a finite extension field K of F, primarily for the security of the underlying proving system; concretely, ZisK targets
  128-bit security. In particular, we use the third Goldilocks extension F[X]/(X^3 - X - 1), whose order |K| = p^3 ~
  2^192".
  Current code, pil2-proofman `setup/pil2-stark/src/types/security/mod.rs` L4-7:
  `pub fn goldilocks_safe_extension_field_size() -> f64 { let p = ((1u128 << 64) - (1 << 32) + 1) as f64; p * p * p }`;
  `setup/pil2-stark/src/types/stark_struct.rs` L277 `const EXT: usize = 3;`; zisk `pil/src/pil_helpers/traces.rs`
  `type FieldExtension<F> = [F; 3];`.
  (pil2-proofman also contains `fields/src/goldilocks_quintic_extension.rs`; the security solver used by setup uses p^3.)
- Arithmetization: PIL2 multi-AIR ("airgroup Zisk { ... }", `pil/zisk.pil` L83) with `std_lookup.pil`,
  `std_permutation.pil`, `std_direct.pil`, `std_range_check.pil` buses; whitepaper p.3: "Section 3 presents the
  arithmetization framework: AIRs, bus interactions, and LogUp-based circuit satisfiability."
- Aggregation: per-instance proofs -> (compressor) -> recursive1 -> recursive2 (binary/ternary aggregation) ->
  `vadcop_final` -> `vadcop_final_compressed` -> optional recursivef + final SNARK. Names from pil2-proofman
  `common/src/hash_family.rs`. Whitepaper p.31: "ZisK assembles its proof as the aggregation tree illustrated in Figure
  5 ... internal nodes are recursive verifiers ... On top of the aggregation tree sits a single Final Verifier, which is
  the only node that performs the global checks". The expansion of the acronym "VADCOP" is not defined in either repo
  (code search for "Variable Degree" returned 0 hits in both).
- Commitment hash (current default = BLAKE3, binary Merkle tree):
  pil2-proofman `common/src/hash_family.rs` L29 `pub const FAMILIES: &[&str] = &["Poseidon1", "Poseidon2", "blake3"];`
  L47 `pub const DEFAULT_HASH_ID: &str = "blake3";` L50-56 `merkle_tree_arity`: `"blake3" => 2` (Poseidon families use
  `GOLDILOCKS_POSEIDON_MERKLE_TREE_ARITY`; zisk `common/src/hash_mode.rs` L33-38 gives Poseidon1/2 => 4, Blake3 => 2).
  zisk `common/src/hash_mode.rs` L19-23: "Blake3 hashing. // The default tracks proofman's `hash_family::DEFAULT_HASH_ID`"
  `#[default] Blake3,`.
  Release notes v1.4.0-alpha: "**Pilfflonk support as the final SNARK, with BLAKE3 as the default published setup**".
  `fri` security solver is called with `hash_size_bits: 256` (stark_info.rs L351).
  CONTRADICTION with the whitepaper (v0.16.1), which instantiates hashing with Poseidon2 (p.30: "which we instantiate as
  a Poseidon2 hash of the accumulator vector"); the code on main defaults to BLAKE3 and keeps Poseidon1/Poseidon2 as
  selectable families.
- Blowup / rate of the basic (per-AIR) proofs: zisk `common/src/hash_mode.rs` L41-48: "Trace blowup factor for this
  mode." `HashMode::Poseidon1 => 2, HashMode::Poseidon2 => 2, HashMode::Blake3 => 2`. pil2-proofman
  `setup/pil2-stark/src/types/stark_struct.rs` L553 `let initial_blowup_factor = settings.initial_blowup_factor.unwrap_or(1);`
  (log2; test comment L756 "20 + 1 (default blowup)"). zisk `setup/starkstructs.blake3.json` overrides only
  `"Keccakf": {"hasCompressor": true}, "Poseidon2KoalaBear": {"hasCompressor": true}`. => rate 1/2 for basic AIRs.
  Later layers: `final_blowup_factor("blake3") => 4` (log2, i.e. 2^4; comment L166 "blake3 takes 4 at 2^18 rows"),
  `compressed_final_blowup_factor("blake3") => 5`; recursion rate 2^-3 ("at the recursion's rate of 2^-3", L344).
- Low-degree test: FRI for basic AIRs and recursion by default; STIR for the compressed final:
  `hash_family.rs` L261-268 "Whether the `vadcop_final_compressed` proof is built with STIR when no test is asked for.
  Fibonacci: blake3 249,359 B against 274,719 FRI" `"blake3" | "Poseidon1" | "Poseidon2" => true`. Release notes
  v1.4.0-alpha: "**STIR low-degree test:** the compressed proof is now **under 256 KB**."
- Security target: pil2-proofman `setup/pil2-stark/src/output/stark_info.rs` L329-332: "Solve the security parameters
  (query counts, grinding) of the low-degree test the stark struct selects ... The 128-bit JBR target and the geometry
  (rate, tree arity, pow bits) come from the stark struct" ; L352-353 `target_security_bits: 128,` `regime: DecodingRegime::Jbr,`
  (`regimes.rs` L4-5 "Johnson bound regime (JBR)"). Grinding: `default_grinding_bits`: `"Poseidon1" | "Poseidon2" => 16,
  "blake3" => 24` (L328-334); recursion `"blake3" => 24` (L349-355); final `"blake3" => 27` (L137-143).
  Query count example in the solver's own unit test, pil2-proofman `setup/pil2-stark/src/types/security/pcs/fri.rs`
  L493-519 `test_main_params`: `Fri::new(test_config(1 << 22, 0.5, 61, vec![3, 3, 3, 3, 3, 3], 16))` (tree arity 4,
  16 grinding bits) -> `assert_eq!(sec.n_queries, 228)` and `assert_eq!(fri.total_security_bits(), 128);`.
  The query count for the BLAKE3 default (24 grinding bits) is not stated in a file I read (it is written into the
  generated `starkinfo.json` at setup time, which is not in the repo).
  Secondary: CryptoSlate 2026-08-19 says of the Aug 2026 four-GPU claim "the project claims 128-bit security for the new
  result" / "Project claims 128-bit provable security".
- Final SNARK: release notes v1.4.0-alpha: "**pilfflonk is the final SNARK** for both hash modes, with a GPU prover and
  Solidity verifiers. BLAKE3 is the default published setup. PLONK remains selectable with `--plonk`".

---

## C. Trace cost per instruction

Two kinds of width are available, both pinned to commit 8fb64a9:

(1) Stage-1 witness columns per row, counted from the generated trace-row definitions
`pil/src/pil_helpers/traces.rs` ("autogenerated from the PILOUT file", `PILOUT_HASH =
"c985c4fbfdae98db9beef1ccabb157c23068381622890bb41801a661262fcbef"`) and cross-checked by hand against the PIL files.
[counted-from-code]

(2) "Total" columns in base-field elements over all committed stages (stage 1 + stage 2 incl. intermediate polynomials +
quotient), which is what ZisK's own cost model uses. Source: `docs/ziskemu-op-costs.md` L3-7: "Source: `SUMMARY` lines of
`build/setup.log` (*Total* column) and the instances in `pil/zisk.pil`. Rule: cost per operation = ceil(Total /
ops_per_row) x rows_per_op, where *ops_per_row* is `lanes_x_row` / `op_x_row` / `LANES`. When several instances can prove
an opcode, **Current** is the cheapest one and **Max** the most expensive one among those able to prove it."
Definition of "Total": pil2-proofman `setup/pil2-stark/src/pil/info.rs` L203-207 `summary.push_str(&format!("| Stage{}: {} ", i, n_cols_base_field)) ... "| StageQ: {} "`,
L223-228 `"| Total: {} | nConstraints: {} | nExpressions: {}", n_columns_base_field, ...`, L255 `println!("SUMMARY | {} | {}", setup.name, summary);`.
[asserted by vendor doc; the setup.log itself is not in the repo]

| AIR (instance in `pil/zisk.pil`) | rows N | ops per row | stage-1 witness cols/row (1) | Total cols/row (2) | ziskemu cost per op (2) |
|---|---|---|---|---|---|
| Main | 2^22 | 4 steps | 152 (= 38 per step) | 245 | `MAIN_COST` 62 = ceil(245/4) |
| Mem (RAM, dual) | 2^22 | 4 lanes, each R+R or W+R | 48 (= 12 per lane) | 87 | 22 per lane; read 11, write 18 |
| InputData | 2^22 | 1 | 9 | 29 | `INPUT_READ_COST` 29 |
| RomData | 2^22 | 2 | 10 (= 5 per lane) | 22 | `ROM_READ_COST` 11 |
| MemAlign / MemAlignLarge | 2^21 / 2^23 | 1 row per "clock" | 32 | 50 | 50 per row; 2/3/3/5 rows per op |
| MemAlignReadByte(/Large) | 2^22 / 2^23 | 1 | 10 | 25 | `MEM_ALIGN_READ_BYTE_COST` 25 |
| MemAlignWriteByte | 2^22 | 1 | 14 | 32 | 32 |
| MemAlignByte(/Large) | 2^22 / 2^23 | 1 | 16 | 34 | (34 = Max) |
| Arith | 2^21 | 1 | 45 | 97 | `ARITHAM32_COST` 97 |
| Binary / BinaryLarge / BinaryHuge | 2^22 | 1 / 2 / 4 | 39 / 78 / 156 (39 per op) | 60 / 114 / 219 | `BINARY_COST` 55 (60 max) |
| BinaryAdd / Large / Huge | 2^22 | 1 / 2 / 4 | 11 / 22 / 44 (11 per op) | 26 / 46 / 83 | `BINARY_ADD_COST` 21 |
| BinaryAddHi / Large / Huge | 2^22 | 2 / 4 / 8 | 12 / 24 / 48 (6 per op) | 30 / 51 / 93 | `BINARY_ADD_HI_COST` 12 |
| BinaryExtension / Large | 2^22 | 1 / 2 | 34 / 68 (34 per op) | 58 / 110 | `BINARY_E_COST` 55 |
| Rom | 2^22 | - | 1 (+ committed rom cols) | 16 | `ROM_COST = 16 << 22` (fixed) |

Hand count of Main (per lane, `state-machines/main/pil/main.pil` L121-192 and L313-319, `stack_enabled = 0`, `RC = 2`):
a[2], b[2], c[2], flag, pc, a_src_imm, a_src_mem, a_offset_imm0, a_imm1, is_precompiled, b_src_imm, b_src_mem,
b_offset_imm0, b_imm1, b_src_ind, ind_width, is_external_op, op, store_pc, store_mem, store_ind, store_offset, set_pc,
jmp_offset1, jmp_offset2, m32, addr1, a_reg_prev_mem_step, b_reg_prev_mem_step, store_reg_prev_mem_step,
store_reg_prev_value[2], a_src_reg, b_src_reg, store_reg = 38; x 4 lanes = 152. Matches `MainTraceRow`.

Published cost table, verbatim rows (`docs/ziskemu-op-costs.md` L17-28):

| Cost | Opcodes | Instances (Total / ops x row -> cost) | Previous | Current | Max |
|---|---|---|---:|---:|---:|
| `MAIN_COST` (per step) | all | Main 245/4 -> 62 | 68 | **62** | 62 |
| `BINARY_COST` | minu, min, maxu, max, ltu, lt, eq, sub, leu, le, and, or, xor, *_w, brev8, andn, orn, xnor, sh1add, sh2add, sh3add, unal8 | Binary 60/1 -> 60, BinaryLarge 114/2 -> 57, BinaryHuge 219/4 -> 55 | 60 | **55** | 60 |
| `BINARY_ADD_COST` | add | BinaryAdd 26/1 -> 26, BinaryAddLarge 46/2 -> 23, BinaryAddHuge 83/4 -> 21, Binary* 55-60 | 25 | **21** | 60 |
| `BINARY_ADD_HI_COST` | add (hi shape, add_hi breakdown) | BinaryAddHi 30/2 -> 15, BinaryAddHiLarge 51/4 -> 13, BinaryAddHiHuge 93/8 -> 12, BinaryAdd* 21-26, Binary* 55-60 | 15 | **12** | 60 |
| `BINARY_E_COST` | sll, srl, sra, *_w, signextend_*, rev8, pack*, rol*, ror*, clz*, ctz*, cpop*, orc_b, bclr, bext, binv, bset, clmul*, xperm*, czero_* | BinaryExtension 58/1 -> 58, BinaryExtensionLarge 110/2 -> 55 | 56 | **55** | 58 |
| `ARITHAM32_COST` / `ARITHA32_COST` | mul*, div*, rem* | Arith 97/1 -> 97 | 97 | **97** | 97 |

Memory rows of the same doc (L68-82):

| Cost | Instances | Previous | Current | Max |
|---|---|---:|---:|---:|
| `MEM_READ_COST` | Mem 87/4 -> 22 per lane; dual RAM (R+R / W+R) -> 11..22 per access | 16 | **11** (1) | 22 |
| `MEM_WRITE_COST` | Mem 87/4 -> 22 per lane | 18 | **18** (1) | 22 |
| `INPUT_READ_COST` | InputData 29/1 | 29 | **29** | 29 |
| `ROM_READ_COST` / `ROM_INIT_COST` | RomData 22/2 -> 11 | 14 | **11** | 11 |
| `MEM_ALIGN_COST` | MemAlign 50, MemAlignLarge 50 | 53 | **50** | 50 |
| `MEM_ALIGN_READ_UNALIGNED_1_COST` | 2 x MEM_ALIGN | 106 | **100** | 100 |
| `MEM_ALIGN_READ_UNALIGNED_2_COST` | 3 x MEM_ALIGN | 159 | **150** | 150 |
| `MEM_ALIGN_WRITE_UNALIGNED_1_COST` | 3 x MEM_ALIGN | 159 | **150** | 150 |
| `MEM_ALIGN_WRITE_UNALIGNED_2_COST` | 5 x MEM_ALIGN | 265 | **250** | 250 |
| `MEM_ALIGN_READ_BYTE_COST` | MemAlignReadByte 25, MemAlignReadByteLarge 25, MemAlignByte 34 | 25 | **25** | 34 |
| `MEM_ALIGN_WRITE_BYTE_COST` | MemAlignWriteByte 32, MemAlignByte 34 | 32 | **32** | 34 |
| `ROM_COST` | Rom 16 x 2^22 | 16 << 22 | **16 << 22** | 16 << 22 |
| `TABLES_COST` | VirtualTableZisk1 65 + VirtualTableZisk0 39, x 2^21 | 105 << 21 | **104 << 21** | 104 << 21 |

Footnote (1), L84-86: "Dual RAM: a lane proves R+R or W+R, so an access costs between 11 (full dual lane) and 22 (alone in
its lane). Since not all dual lanes are full, each access is charged a conservative factor of the dual operation cost
(22): read ceil(22 x 0.5) = 11, write ceil(22 x 0.8) = 18."

Same numbers in code: `core/src/zisk_ops_costs.rs` L8 `pub const ZISK_COSTS_VERSION: u32 = 1;` L10-14 "Cost definitions:
Area x Op // Area is the total number of columns of the air (SUMMARY Total in build/setup.log) ... an instance packing k
operations per row ... costs ceil(Total / k) per operation." L15 `INTERNAL_COST: u64 = 0;` L16 `BINARY_COST: u64 =
219_u64.div_ceil(4);` L17 `BINARY_ADD_COST: u64 = 83_u64.div_ceil(4);` L18 `BINARY_E_COST: u64 = 110_u64.div_ceil(2);`
L19-20 `ARITHA32_COST: u64 = 97; ARITHAM32_COST: u64 = 97;` L36 `MAIN_COST: u64 = 245_u64.div_ceil(4);`
`emulator/src/emu_costs.rs` L10-14 `MEM_DUAL_OP_COST: u64 = 87_u64.div_ceil(4);` ... `MEM_READ_COST` / `MEM_WRITE_COST`;
L16 `MEM_ALIGN_READ_BYTE_COST: u64 = 25;` L19 `MEM_ALIGN_COST: u64 = 50;` L25 `ROM_READ_COST: u64 = 22_u64.div_ceil(2);`
L28 `INPUT_READ_COST: u64 = 29;` L30-32 `ROM_COST: usize = 16 << 22; TABLES_COST: usize = (65 + 39) << 21; BASE_COST`.

How the model adds up (`emulator/src/stats/stats_costs.rs` L126):
`self.ops.total_cost() + self.mops.get_cost() + self.steps * MAIN_COST`
and for reads (`emulator/src/stats/mem_operations_stats.rs` L429-439):
`self.aligned_8b * read_cost` ;
`self.unaligned_1b * (MEM_ALIGN_READ_BYTE_COST + read_cost) + self.unaligned_2b_single * (MEM_ALIGN_READ_UNALIGNED_1_COST + read_cost) + self.unaligned_2b_double * (MEM_ALIGN_READ_UNALIGNED_2_COST + 2 * read_cost) + ... + self.unaligned_8b_double * (MEM_ALIGN_READ_UNALIGNED_2_COST + 2 * read_cost)`

Per-instruction state machines and ziskemu cost (cost unit = base-field columns of proof area per op; all sums DERIVED
from the constants above, using the "Current" cheapest instance):

| RISC-V | Main | op machine | memory machines | derived cost |
|---|---|---|---|---|
| lbu (RAM byte) | 1 step, 62 | none (`copyb` is Internal, cost 0) | MemAlignReadByte 1 row (25) + Mem aligned read (11) | 62 + 0 + 25 + 11 = 98 |
| lbu (ROM-data byte) | 62 | none | MemAlignReadByte (25) + RomData read (11) | 62 + 25 + 11 = 98 |
| lbu (input byte) | 62 | none | MemAlignReadByte (25) + InputData read (29) | 62 + 25 + 29 = 116 |
| lb (signed) | 62 | BinaryExtension `signextend_b` (55) | as lbu | 98 + 55 = 153 (RAM/ROM), 116 + 55 = 171 (input) |
| ld, 8-aligned address | 62 | none (`copyb`) | Mem aligned read (11); RomData 11; InputData 29 | 62 + 11 = 73 (RAM/ROM), 62 + 29 = 91 (input) |
| ld, unaligned address | 62 | none | MemAlign 3 rows (150) + 2 aligned reads (2 x 11) | 62 + 150 + 22 = 234 (RAM) |
| mul | 62 | Arith 1 row (97) | none (registers are inside Main) | 62 + 97 = 159 |
| add | 62 | BinaryAdd (21), or BinaryAddHi (12) for the "hi" shape | none | 62 + 21 = 83, or 62 + 12 = 74 |
| addi | 62 | same as add (op `add`, b = immediate) | none | 83 or 74 |
| bne | 62 | Binary `eq` (55) | none | 62 + 55 = 117 |
| srli | 62 | BinaryExtension `srl` (55) | none | 62 + 55 = 117 |
| and | 62 | Binary `and` (55) | none | 62 + 55 = 117 |

Narrow / unaligned read versus aligned 8-byte read (memory part only, DERIVED from the constants):
- aligned 8-byte RAM read: 11. 1-byte RAM read: 25 + 11 = 36, i.e. 36/11 = 3.27x. 2- or 4-byte read inside one word:
  100 + 11 = 111 (10.1x). Read crossing an 8-byte boundary (incl. any unaligned 8-byte read): 150 + 2x11 = 172 (15.6x).
- input region: aligned 29; 1-byte 25 + 29 = 54 (1.86x).
- including the Main step: lbu 98 vs ld 73 = 1.34x (RAM).
- `book/developer/profiling.md` (Key concepts): "**Aligned**: an access is *aligned* only when it reads/writes exactly
  **8 bytes** and its address is a **multiple of 8**. This is the natural, cheapest memory access (one memory row, no
  alignment state machine). Every other access (1/2/4 bytes, or 8 bytes at a non-8-aligned address) is **unaligned** and
  costs more." ... "a flat distribution (as above, for the reads) means the code is walking a byte buffer and paying the
  unaligned cost on every step -- a candidate for reading whole words instead."
- `state-machines/mem/pil/mem_align_byte.pil` L6: "// Specific low cost machine for specific byte unaligned memory access."
  L66 `permutation_assumes(MEMORY_ID, [MEMORY_LOAD_OP, mem_addr, step, 8, ...mem_read_values ]);` (it consumes one
  aligned 8-byte read of the containing word) and L98 `permutation_proves(MEMORY_ID, [MEMORY_LOAD_OP, main_addr, step, 1, byte_value, 0]);`
- `state-machines/mem/pil/mem_align.pil` L16-61: four subprograms: read in one word = 2 clocks ("[R] ... [V]"), write in
  one word = 3 ("[R] [W] [V]"), read spanning two words = 3 ("[R] [V] [R]"), write spanning two words = 5.

Frequent-operations tables (FROPS) can remove the op-machine row entirely for small operands:
- `core/src/frops.rs` L4-5: "A triple `(op, a, b)` that recurs enormously is cheaper to prove as one row of a fixed
  lookup table whose multiplicity is incremented at runtime than as a fresh state-machine row."
- `core/src/frops_regions.rs` (generated; `FROPS_TABLE_ROWS: u64 = 23353078`): `mul` (0xb4) "low_rect: a < 4096 && b <
  219"; `add` (0x0a) "low_rect: a < 4013 && b < 69"; `eq` (0x09) "low_rect: a < 2051 && b < 260"; `signextend_b` (0x27)
  "low_rect: a == 0 && b < 257"; `and` (0x0e) "low_rect: a < 1436 && b < 257".
- `book/developer/profiling.md`: "These frequent operations are analyzed, detected, and **pre-calculated**, becoming part
  of the BASE cost but representing significant savings."
- Implication for int8 matmul (not measured): only products whose 64-bit operands fall in those boxes hit the table;
  sign-extended negative int8 values are large 64-bit numbers and do not. Boxes are generated from execution traces by
  `frops-analyzer` ("@generated by frops-analyzer"), i.e. tuned to ZisK's own workloads.

Inner loop of the note (derived from the table above, no FROPS hits, weights in the input region because ROM is capped
at 128 MB, activations in RAM, signed bytes): lb(input) 171 + lb(RAM) 153 + mul 159 + add 83 + addi 83 + bne 117 = 766
column-cells per iteration over 6 Main steps; with unsigned loads (lbu): 116 + 98 + 159 + 83 + 83 + 117 = 656. A real
loop has two pointer bumps or an index; this is only the six instructions named in the brief.

Per-instance prover memory printed by setup (`pil/src/air_costs.rs`, "measured rather than modelled": "Each `SUMMARY`
line of `build/setup.log` ends with it"): `Main`: 18.83 GB; `Rom`: 5.39 GB; `Mem`: 8.45 GB; `InputData`: 4.58 GB;
`RomData`: 4.14 GB; `MemAlignReadByte`: 4.33 GB; `MemAlignReadByteLarge`: 8.65 GB; `Arith`: 4.41 GB; `Binary`: 6.51 GB;
`BinaryHuge`: 18.17 GB; `BinaryAdd`: 4.39 GB; `BinaryAddHuge`: 7.95 GB; `BinaryExtension`: 6.39 GB;
`BinaryExtensionLarge`: 9.64 GB; `Keccakf`: 20.08 GB. Doc comment: "The peak memory the prover needs to prove one
instance ... It is not the committed trace: the extended-domain evaluations, the Merkle trees and the FRI folding steps
all dwarf it".

---

## D. Memory checking

- Scheme (`state-machines/mem/pil/mem.pil` L9-17): "Memory is sorted by address and step for all memory accesses to
  prove the correctness of memory. This verifies that, within the same memory address, `mem_steps` (acting like
  timestamps) are incremental. Additionally, each time the address changes, it must be greater than the previous address
  to prevent repeated addresses. There are three types of memory: - Mutable (read/write) memory. The dual_mem feature can
  be enabled for this memory type. - Immutable (read-only) memory, with a single write at initialization. - Immutable
  free-input memory, always reading the same value for each address."
- Bus: `mem.pil` L690-693 `permutation_proves(MEMORY_ID, expressions: [mem_op[lane], addr[lane] * bytes, step[lane], bytes, ...value[lane]] ...)`;
  Main side `main.pil` L352-356 / L368-373 / L394-399 `mem_op(sel: ..., op: MEMORY_LOAD_OP ..., mem_step: ..., addr: ..., value: ...)`
  -> `permutation_assumes` (`mem.pil` L783-786). So: sorted-by-(address, timestamp) table + permutation (multiset) bus.
- Timestamps: `main.pil` L236-243: "We have 4 mem_steps for each main_step to do two reads and one write ... The
  conversion is like mem_step = 1 + main_step * 4 + mem_slot. The mem_slot is the position of operation inside de
  main_step, 0,1 for read, 2,3 for write."
- Per-access columns (RAM `Mem`, per lane, hand count `mem.pil` L147-149, L171-172, L210, L231, L493, L510-514): addr,
  step, addr_changes, step_dual, sel_dual, value[2], wr, previous_step, l_increment, h_increment, read_same_addr = 12
  stage-1 columns per lane; 4 lanes per row (48); a lane holds 1 access, or 2 with dual memory. Range checks per lane:
  `l_increment` (22 bits), `h_increment` (16 bits), and for dual lanes `step_dual - step - wr` (22 bits).
- Dual memory (`mem.pil` L76-84): "The dual memory feature groups the common parts of an operation, allowing the same
  lane to validate two read operations (RR) or one write operation followed by a read operation (WR). These operations
  must be performed on the same address and the value must be the same; the only difference is the step (timestamp). ...
  this is only permitted if both operations are in the same chunk."
- Aligned only (`mem.pil` L681-684): "The Memory component is only able to prove aligned memory access, since we force
  the bus address to be a multiple of bytes and the width to be exactly bytes ... the main can also use widths of 4, 2, 1
  and addresses that are not multiples of bytes. These are handled with the Memory Align component". See C for MemAlign
  and MemAlignByte row counts.
- Registers are NOT in the memory machine (`main.pil` L246-250): "Move registers from memory to main, using a linked
  operations list to guarantee the integrity of register operations"; `core/src/mem.rs` L103-105: "40 registers of 8
  bytes each ... All of them but r0 are held in the main trace, not in memory." Whitepaper p.19: "the register region is
  carved out of memory's domain and handled internally by the Main chip ... with a per-register linked-step argument".
- Per-segment boundary cost:
  - Mem: continuation air values only (`mem.pil` L249-250 `airval previous_segment_value[RC]; airval previous_segment_step, previous_segment_addr;`
    L273-274 `segment_last_*`), one `direct_update_assumes` + one `direct_update_proves` on `MEMORY_CONTINUATION_ID`
    per segment (L258-306), plus 2 x 2 16-bit range checks on distances (L369-392) and padding only in the last segment
    (L576-636). No per-row cost.
  - Main: registers are reloaded at the end of every flush window (`main.pil` L274-278: "we reload all registers at the
    end of every flush window (at most 2^22 main steps ...)"; L603-614 `FLUSH_COUNT = STEPS >> 22; FLUSH_SIZE = 2**22;`
    `airval last_reg_value[FLUSH_COUNT][REGS_IN_MAIN][RC]; airval last_reg_mem_step[FLUSH_COUNT][REGS_IN_MAIN];`).
    derived: FLUSH_COUNT = 2^24 >> 22 = 4, REGS_IN_MAIN = 39 - 1 + 1 = 39, so 4 x 39 x (2 + 1) = 468 air values and
    4 x 39 = 156 range checks + bus terms per Main segment of 2^24 steps (air values, not rows).
- Read-only program data: `RomData` machine (`state-machines/mem/pil/rom_data.pil` L4-15): "This state machine proves
  all read accesses to a read-only memory. To prove these accesses, it groups all accesses to the same address together
  (consecutive lanes with the same addr). The first access to each address must be an initialization operation
  (MEMORY_ROM_INIT_OP) generated by the Rom state machine, which contains these initializations alongside the program
  instructions. ... This mechanism eliminates the need for address ordering or explicit address range checks."
  Columns per lane (L43-46): addr_change, addr, step, value[2] = 5; 2 lanes per row.
  Cost of the init is charged per touched word: `ROM_INIT_COST = ROM_READ_COST` = 11 and the data occupies Rom rows
  (4 words per row, A4).
- Large inputs: `InputData` = `Mem(... size_mb: 2048, ... free_input_mem: 1 ...)` (`pil/zisk.pil` L96). `mem.pil` L42-43:
  "free_input_mem = if memory is a free input memory, memory without write, all access are reads with same value, this
  value it's stablished by executor." L187-207: values are split in four 16-bit chunks, each range-checked; L413-416:
  "In this type of memory, addresses need to be ordered. However, execution typically accesses a full range of addresses.
  To avoid wasting a range check, we assume that addresses are consecutive ... If the executor detects that an address
  has not been accessed, it must be added but not sent to the bus." Columns: 9 per row (addr, step, addr_changes, sel,
  value_word[4], is_free_read), 1 lane per row, Total 29.
  Whitepaper p.20: "The input data is also considered the region for the hint stream ...: they carry no writes, their
  values are treated as unconstrained inputs supplied by the executor, and all accesses to the same address must agree on
  that value."
  Bulk copy of input into RAM has its own precompile (`dma_inputcpy`, see G).
- Whitepaper p.20 (v0.16.1): "To enforce correctness, all submitted operations are sorted globally by address, then by
  step within the same address. ... Writes are additionally subject to a silent write prohibition: every write must
  produce a message on the Memory Bus".

---

## G. Precompile mechanism (code part)

- Invocation: a CSR write that the transpiler turns into one precompile ZisK instruction.
  `ziskos/entrypoint/src/syscalls/mod.rs` L108-113: "Two direct operands: `csrs port, a` followed by `add x0, b, x0`.
  The transpiler folds the pair into a single precompiled instruction with a = $a and b = $b (the `add` is never
  executed), so the precompile receives both addresses without a parameter struct in memory."
  `definitions/src/syscall.rs` L1-38: "// Syscall 0x800 - 0x84F (80 syscalls)" `SYSCALL_KECCAKF_ID: u16 = 0x800` ...
  `SYSCALL_POSEIDON2_KOALABEAR_ID: u16 = 0x821`.
  `core/src/mem.rs` L82-83: "The precompiled are implemented via ecall." (older wording; current path is the CSR port.)
- Proving side: Main sends `(op, a, b, c, flag, main_step, extended_arg)` on the operation bus
  (`main.pil` L432-439 `assumes_operation(... main_step: STEP[lane] * is_precompiled[lane], extended_arg: jmp_offset1[lane] * is_precompiled[lane], sel: is_external_op[lane]);`),
  a dedicated AIR proves it and reads/writes its operands through the memory bus
  (`mem.pil` L738-753 `precompiled_mem_op / precompiled_mem_load / precompiled_mem_store`).
  Whitepaper p.22: "Each precompile is an independent instruction executor chip that owns the full proof obligation for
  its operation. ... A precompile typically reads its inputs and writes its outputs directly from the memory state
  through the Memory Bus ... Adding a new precompile requires only defining a new chip and wiring it to the appropriate
  buses, with no changes to any existing chip."
  `book/getting_started/precompiles.md` L3-9: "Precompiles are built-in system functions within ZisK's operating system
  that accelerate computationally expensive and frequently used operations ... Precompiles are primarily used to patch
  third-party crates, replacing costly operations with system calls."
- No user-level plug-in API was found: a new precompile needs a new opcode in `core/src/zisk_ops.rs`, a CSR id in
  `definitions/src/syscall.rs`, a transpiler case, a PIL AIR instantiated in `pil/zisk.pil`, witness code and a new
  setup (book limits.md: PIL changes "require ... a new ZisK setup").
- Existing list. Transpiler table `riscv2zisk_context.rs` L41-76 `const CSR_PRECOMPILED: [&str; 34] = ["keccak",
  "arith256", "arith256_mod", "secp256k1_add", "secp256k1_dbl", "sha256", "bn254_curve_add", "bn254_curve_dbl",
  "bn254_complex_add", "bn254_complex_sub", "bn254_complex_mul", "arith384_mod", "bls12_381_curve_add",
  "bls12_381_curve_dbl", "bls12_381_complex_add", "bls12_381_complex_sub", "bls12_381_complex_mul", "add256",
  "poseidon2", "dma_memcpy", "dma_memcmp", "dma_inputcpy", "dma_memset", "secp256r1_add", "secp256r1_dbl", "blake2b",
  "profile", "poseidon1", "jump_dest", "babyjubjub_add", "blake3", "blake2s", "ed25519_add", "poseidon2_koalabear"];`
- Per-call cost (`docs/ziskemu-op-costs.md` L32-48, "Current" column, area only): keccak 41,513; sha256 8,784;
  poseidon1/2 5,488; poseidon2_koalabear 14,970; blake2b (per round) 1,864; blake2s 9,200; blake3 6,188; arith256 /
  arith256_mod 864 ("Arith256X 54 x 16"); secp256k1 add/dbl 1,152; bn254 ops 1,248; secp256r1 1,440; arith384_mod /
  bls12_381_* 1,920 ("ArithEq384 80 x 24"); babyjubjub/ed25519 add 1,744; add256 104 ("Add256 104 x 1"); jump_dest 33 per
  64-bit word. L96-101: "The precompile costs above are only the area of their airs. The memory accesses of a precompile
  are charged on top, in the MEMORY bucket ... (each aligned word read or written at the RAM/ROM/input cost)."
- DMA (bulk memory) per-row costs (L50-64): `DMA_COST` 63; `DMA_PRE_POST_COST` 104; aligned loop
  `DMA_64_ALIGNED_MEMCPY_COST` "Dma64AlignedMemCpy 67/8 (8.4/word)"; memset "35/8 (4.4/word)"; memcmp "50/4"; inputcpy
  "77/4"; `DMA_UNALIGNED_COST` 42.
  `precompiles/dma/README.md`: "ZisK accelerates the four standard C bulk-memory routines -- `memcpy`, `memmove`,
  `memset` and `memcmp` -- with dedicated DMA precompile circuits instead of proving them as byte-by-byte RISC-V loops.
  ... Acceleration is transparent: guests just call the standard functions."
- Generic big-integer or vector/matrix arithmetic? Big-integer: only fixed-width ones: `add256` ("`a + b + cin = cout |
  c`", `ziskos/entrypoint/src/syscalls/add256.rs` L18-19), `arith256` ("performing a 256-bit multiplication and addition:
  `a * b + c = dh | dl`", `arith256.rs` L19-20), `arith256_mod`, `arith384_mod`. The ArithEq framework is restricted:
  `precompiles/arith_eq/src/README.md`: "You can define new 256-bit operations by specifying up to **three equations per
  operation** ... **all terms in an equation must be at most quadratic (degree <= 2)**." No vector, matrix, dot-product
  or SIMD precompile exists in the opcode table (`core/src/zisk_ops.rs` L417-599) or in `pil/zisk.pil`.
