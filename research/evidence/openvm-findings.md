# OpenVM: primary-source evidence (collected 20 Nov 2026)

> Evidence file collected on 20 Nov 2026 by an automated reader working from public sources only.
> Quotes are verbatim from the cited source at the cited commit or date. `<scratch>` stands for a local
> working folder that is not part of this repository. Which figures were re-checked by hand is listed in
> `docs/06-sources.md`. 

Method: every item below was fetched in this session. Repos were read from shallow clones made in this
session (read-only, nothing built or run) at:

- `openvm-org/openvm` branch `main`, commit `df4e8c5cce33b31e103be78856a6cc66ed08e410` (committer date 2026-11-13T23:30:04Z,
  "docs: recommend the typed verifier interface (#3205)").
- `openvm-org/stark-backend` branch `main`, commit `a6b4761ad9a098f3a166740d22ad60b96400cd65` (2026-11-02T20:59:30Z, "release: v2.1.0 (#401)").

URL pattern for every file quoted from the repos:
`https://github.com/openvm-org/openvm/blob/df4e8c5cce33b31e103be78856a6cc66ed08e410/<path>` and
`https://github.com/openvm-org/stark-backend/blob/a6b4761ad9a098f3a166740d22ad60b96400cd65/<path>`.

Grades: asserted (vendor statement), measured-by-third-party, counted-from-code (I counted fields in a named struct),
derived (my arithmetic, shown).

---

## 0. Version

- Latest release: **v2.1.0**, published 2026-11-04T20:08:00Z, tag commit `05f3b73e7294fbb6d38155abafc98f1fe2bcfb73`
  (`gh api repos/openvm-org/openvm/releases`, `gh api repos/openvm-org/openvm/git/refs/tags`).
  Earlier: v2.0.2 (2026-08-14), v2.0.1 (2026-07-17), v2.0.0 (2026-07-10, tag `15a7ab6baed03d75050dbef2bbad4b4e98fb8dba`),
  v1.7.0 (2026-06-26), v1.6.0 (2026-05-15), v1.5.0 (2026-02-08), v1.4.x (2025-09 to 2026-01).
- `main` HEAD `df4e8c5c` is 9 days after v2.1.0.
- README.md (openvm, main): "As of July 2026, OpenVM v2.0.0 and later are recommended for production use. OpenVM v2.0.0
  completed an external [audit] by [zkSecurity]." and "As of February 2026, the OpenVM RV32IM extension has been formally
  verified in Lean by Nethermind Research."
- v2.0.0 release notes (https://github.com/openvm-org/openvm/releases/tag/v2.0.0, 2026-07-10): "OpenVM v2.0.0 introduces
  the SWIRL proof system, which is implemented in STARK Backend v2.0.0. This release adds the recursive verifier circuit
  for SWIRL, the continuation aggregation pipeline, and the deferral framework ... the VM memory system no longer uses
  memory access adapters." Highlights include "(Circuits/Memory) Remove memory access adapters from the VM memory system."
- v2.1.0 release notes (https://github.com/openvm-org/openvm/releases/tag/v2.1.0, 2026-11-04): "OpenVM v2.1.0 adds optional
  certified STARK verification and includes security and correctness fixes ..."; "(Verifier/SDK/CLI) Added optional STARK
  proof verification with the certified Swirl verifier extracted from its Lean formalization to the SDK and CLI."

**So the "newer proof system" is already the production one.** v1.x = multi-table AIR + FRI (Plonky3) over BabyBear;
v2.x (production since July 2026) = SWIRL = sumcheck + GKR LogUp + stacked PCS opened with WHIR. See section B.

---

## A. Guest ISA and limits

### A1. ISA = RV32IM (no RV64, no vector)

`docs/vocs/docs/pages/specs/openvm/isa.mdx` (main `df4e8c5c`):

- L6: "[RV32IM](#rv32im-extension): An extension supporting the 32-bit RISC-V ISA with multiplication."
- L287-290: "The RV32IM extension introduces OpenVM opcodes which support 32-bit RISC-V via transpilation from a standard
  RV32IM ELF binary ... These consist of opcodes corresponding 1-1 with RV32IM opcodes, as well as additional user IO
  opcodes and phantom sub-instructions".
- L30: "`F` | The field over which the VM operates. | Currently fixed to Baby Bear, but may change to another 31-bit field."
- L31: "`PC_BITS` | The number of bits in the program counter. | Fixed to 30."
- L33: "`LIMB_BITS` | The number of bits in a limb for RISC-V memory emulation. | Fixed to 8."
- L35-36: "`addr_space_height` ... Configurable, must satisfy `addr_space_height <= F::bits() - 2`"; "`pointer_max_bits` | The
  maximum number of bits in a pointer. | Configurable, must satisfy `pointer_max_bits <= F::bits() - 2`".
- L136-141: "VM instructions can access (read or write) a contiguous list of cells (called a **block**) in a single address
  space. The block size is fixed to constant size `4` across all instructions in the ISA. All block accesses must be at
  pointers that are a multiple of the block size (`4`). However, RISC-V instructions like `lb`, `lh`, `sb`, and `sh` still
  work ... because these instructions are implemented by doing a block access of size 4."
- L151-157 address spaces: 0 immediates, 1 registers (bytes), 2 user memory (bytes), 3 user IO (bytes), 4 deferral (field
  elements).
- L80-82: "OpenVM operates under the Harvard architecture, where program code is stored separately from data memory. The
  program code is loaded as read-only memory (ROM) in the VM state prior to execution".
- L343 (load/store): "All load/store instructions always do block accesses of block size `4`, even for LOADB_RV32 and
  STOREB_RV32."
- L340-341: "Memory access to `ptr: i32` in address space `e` is only valid if `0 <= ptr < 2^pointer_max_bits` and `ptr` is
  naturally aligned".

---

## B. Proof system (production, v2.x): SWIRL

`docs/vocs/docs/pages/specs/security/security-model.mdx` (main `df4e8c5c`):

- L3: "OpenVM targets 100 bits of provable security."
- L10-13: "OpenVM uses [SWIRL](https://openvm.dev/swirl.pdf), a sumcheck-based proof system with
  [WHIR](https://eprint.iacr.org/2024/1586) as the polynomial commitment scheme, over the BabyBear field. The interaction
  argument uses GKR LogUp".
- L17-22: "The Fiat-Shamir transformation uses a duplex sponge ... We instantiate the permutation with Poseidon2." /
  "Soundness is based on provable proximity gaps theorems. It does **not** rely on the ethSTARK toy problem conjecture or
  any proximity gaps conjectures."
- L23-28: proof-of-work grinding, "`w <= 20`".
- L67-73 parameter table (verbatim rows):

  | Proof | log_blowup | l_skip | n_stack | w_stack | k_whir | num_rounds | num_queries by round | mu_pow | folding_pow | query_pow | log_final_poly_len | Proximity regime |
  |---|---|---|---|---|---|---|---|---|---|---|---|---|
  | app | 1 | 4 | 20 | 2048 | 4 | 4 | [193, 88, 81, 81] | 15 | 5 | 20 | 8 | unique decoding |
  | leaf | 2 | 4 | 17 | 2048 | 4 | 3 | [118, 84, 81] | 13 | 4 | 20 | 9 | unique decoding |
  | internal-for-leaf | 3 | 2 | 17 | 512 | 4 | 3 | [68, 30, 20] | 20 | 18 | 20 | 7 | list decoding, m = 2 |
  | internal-recursive | 3 | 2 | 17 | 512 | 4 | 3 | [68, 30, 20] | 20 | 18 | 20 | 7 | list decoding, m = 2 |
  | root | 4 | 2 | 18 | 18 | 4 | 3 | [61, 30, 20] | 15 | 15 | 15 | 8 | list decoding, m = 1 |

- L62-65: "`n_stack` is the number of remaining multilinear sumcheck rounds, so each stacked trace has height
  `2^{l_skip + n_stack}`. `w_stack` bounds the number of stacked columns, so each stacked trace has width at most `w_stack`
  and therefore contains at most `2^{l_skip + n_stack} * w_stack` cells."
- L75-80: "`log_up_pow_bits`: 19 for internal layers, 18 otherwise"; "`max_interaction_count = 2^31 - 2^27 + 1` (the BabyBear
  field modulus)"; "`max_constraint_degree`: 3 for `app`, 4 for aggregation circuits".
- L82-83: "The `app` row above is the default SDK configuration, which uses `MAX_APP_LOG_STACKED_HEIGHT = 24`, so
  `n_stack = 24 - l_skip = 20`."
- L95-100: "The `root` STARK proof is wrapped into an EVM-verifiable proof (`static_verifier`) using halo2 with a KZG
  backend ... This step relies on a one-time universal trusted setup."

derived: app-layer cell cap per proof = 2^(4+20) * 2048 = 2^24 * 2^11 = 2^35 = 34,359,738,368 cells; app rate = 1/2
(log_blowup 1).

`stark-backend/docs/stark-backend.md` (main `a6b4761a`), "The Protocol / In Summary":
"1. **Main trace commitment:** commit all present `common_main` traces together with the stacked PCS. ... 3. **LogUp GKR:**
prove that the global LogUp fractional sum is zero using GKR fractional sumcheck. 4. **Batch constraint sumcheck:** batch AIR
zerocheck constraints with LogUp input consistency and reduce them to trace opening claims. 5. **Stacked opening reduction**
... 6. **WHIR opening proof:** prove the stacked PCS openings with WHIR. The PCS is the stacked PCS opened with WHIR."

Same file, "Interactions": "Interaction expressions are evaluated as LogUp input fractions during proving and are checked by
the GKR fractional sumcheck plus the batched constraint sumcheck. **This interaction handling does not materialize additional
trace columns.**"

Same file, "Traces as polynomials": "The trace column polynomial f^ is the prismalinear extension of f. When n >= 0, it has
degree less than 2^l in the D coordinate and is multilinear in the H_n coordinates."

`stark-backend/README.md`: "`openvm-stark-backend`: General purpose STARK proving system with multi-trace and logup support,
using the SWIRL proof system." / "`openvm-cuda-backend`: CUDA implementation of a STARK prover backend".

---

## D (part 1). Memory checking, from the spec

`docs/vocs/docs/pages/specs/architecture/memory.mdx` (main `df4e8c5c`):

- L16: "All memory operations across all chips should happen at distinct timestamps between 1 and 2^timestamp_max_bits (in
  the current implementation, `timestamp_max_bits <= 29`). The memory boundary chip represents the initial memory state on
  the memory bus at timestamp 0."
- L18-26: "There is no single global memory trace. Instead, chips that access memory post interactions on the memory bus,
  and the boundary chips account for the initial and final memory states. ... This follows the offline memory-checking
  argument of [BEGKN92]."
- L34-39: Read: "Receive (`address`, `data`, `prev_timestamp`), Send (`address`, `data`, `new_timestamp`)"; Write: "Receive
  (`address`, `prev_data`, `prev_timestamp`), Send (`address`, `new_data`, `new_timestamp`)".
- L116-119: "Most instruction executors satisfy a stronger property: they increase the timestamp by `1` per memory access,
  and each memory access contributes `4` interactions in the AIR: `2` on the memory bus and `2` range-check interactions."
- L78-82: "We use the **memory boundary chip** (`PersistentBoundaryChip`) to handle them. The `PersistentBoundaryChip`
  commits to both the initial and final memory state. The initial memory is provided as part of the program, and the chip
  produces commitments (Merkle roots) for both the initial and final states. ... The memory boundary chip performs, for
  every touched memory chunk, a send interaction on birth and a receive interaction on death."
- L200-207 buses of the boundary chip: Merkle Bus ("For initial memory rows, it sends a record with `expand_direction = 1`,
  and for final memory rows, it receives a record with `expand_direction = -1`"), Compression Bus ("It sends the values and
  hash arrays for each chunk"), Memory Bus.
- L213: "In this model, there is no central memory/offline checker AIR. Every chip is responsible for doing the necessary
  interactions ... every chip's AIR must have some auxiliary columns for every memory operation. The auxiliary columns
  include `prev_timestamp` and, for Write operations, `prev_data`."

`docs/vocs/docs/pages/specs/architecture/circuit-architecture.mdx`:
- L18-20: "**System AIRs and chips** ... include the program AIR, the VM connector AIR, the memory boundary and memory Merkle
  AIRs, the Poseidon2 periphery AIR (used for Merkle hashing), and shared lookup AIRs (e.g., range checking)."
- L32-34: "there is no CPU AIR that materializes the full execution transcript in one trace matrix."
- L51-53: "For each instruction it handles, an instruction executor AIR receives an execution state from the bus and sends
  the next execution state back. It also looks up the instruction at that `pc` on the program bus".

---

## F (part 1). Aggregation layers, from the spec

`docs/vocs/docs/pages/specs/architecture/continuations.mdx` (main `df4e8c5c`):
- L13-22 layer table: app ("produces one `Proof` per segment"), leaf ("Aggregates up to N_leaf app segment `Proof`s"),
  internal-for-leaf, internal-recursive, root ("Wraps a single internal-recursive `Proof` and verifies user public values
  exist in final memory"), static ("Re-encodes root `Proof` into a fixed, constant-sized format for on-chain verification").
- L49-53 pipelines: "STARK | app -> leaf -> internal-for-leaf -> internal-recursive (repeated at least until one `Proof`
  remains)"; "EVM | ... -> root -> static".

(More sections appended below as they are collected.)

---

## A (part 2). Memory size and segment limits, from code and docs

### A2. Guest memory = 512 MB (2^29 bytes); 8 GB does not fit

- `docs/vocs/docs/pages/specs/reference/rust-frontend.mdx` L38-39 (main `df4e8c5c`): "OpenVM supports 512MB of guest memory,
  with stack growing down from `STACK_TOP = 0x0020_0400`. Program loading starting at `TEXT_START = 0x0020_0800`, and heap
  starting right afterwards."
- `docs/vocs/docs/pages/book/advanced-usage/sdk.mdx` L89: "When using Rust to write the guest program, the VM system
  configuration should keep the default value `pointer_max_bits = 29` to match the hardcoded memory limit of the memory
  allocator. Otherwise, the guest program may fail due to out of bounds memory access in the VM."
- `crates/toolchain/platform/src/memory.rs` L1-4: `pub const MEM_BITS: usize = 29; pub const MEM_SIZE: usize = 1 << MEM_BITS;
  pub const GUEST_MIN_MEM: usize = 0x0000_0400; pub const GUEST_MAX_MEM: usize = MEM_SIZE;`
- `crates/vm/src/system/memory/mod.rs` L30: `pub const POINTER_MAX_BITS: usize = 29;`
- `crates/vm/src/arch/config.rs` L187-198 (`impl Default for MemoryConfig`): `const MAX_CELLS: usize = 1 << 29;` ...
  `addr_spaces[RV32_MEMORY_AS as usize].num_cells = MAX_CELLS;` ... `Self::new(3, addr_spaces, POINTER_MAX_BITS, 29, 17)`
  (arguments: addr_space_height = 3, pointer_max_bits = 29, timestamp_max_bits = 29, decomp = 17).
- Hard ceiling from the field: isa.mdx L36 "`pointer_max_bits` ... must satisfy `pointer_max_bits <= F::bits() - 2`".
  derived: BabyBear is a 31-bit field, so pointer_max_bits <= 29, i.e. at most 2^29 = 536,870,912 one-byte cells per address
  space. 8 GB = 2^33 bytes is 16 times that. With addr_space_height = 3 there are 8 address spaces (1..8); the stock RV32
  load opcodes only read address space 2 (isa.mdx L326: "The address space `e` is `2` for load instructions").
- `timestamp_max_bits`: config.rs L181 "All timestamps must be in the range `[0, 2^timestamp_max_bits)`. Maximum allowed: 29."
  and L250-253 `assert!(memory_config.timestamp_max_bits <= 29, "Timestamp max bits must be <= 29 for LessThan to work in
  31-bit field")`. Timestamps restart at 1 in each segment (memory.mdx L107: "the start timestamp is equal to `1`").

### A3. Segmentation: by trace height, estimated proving memory, and interaction count (not by a fixed cycle count)

- `crates/vm/src/arch/execution_mode/metered/segment_ctx.rs` (main `df4e8c5c`):
  L8 `pub const DEFAULT_SEGMENT_CHECK_INSNS: u64 = 1000;`
  L10 `pub const DEFAULT_MAX_MEMORY: usize = 15 << 30; // 15GiB`
  L19-24 `pub struct SegmentationLimits { pub max_trace_height_bits: u8, pub max_memory: usize, pub max_interactions: u32, }`
  L424 `if !is_constant && padded_height > self.params.max_trace_height {` -> `SegmentationTrigger::Height`
  L455 `if total_memory > self.params.max_memory {` -> `SegmentationTrigger::Memory`
  L468 `if total_interactions > u64::from(self.params.max_interactions) {` -> `SegmentationTrigger::Interactions`
- `crates/vm/src/arch/vm.rs` L920-924: `segmentation_limits: SegmentationLimits { max_trace_height_bits: log_stacked_height,
  max_memory: self.config().as_ref().segmentation_max_memory, max_interactions: <Val<E::SC> as PrimeField32>::ORDER_U32, }`
- `stark-backend/crates/stark-sdk/src/config/mod.rs` L44 (main `a6b4761a`): `pub const MAX_APP_LOG_STACKED_HEIGHT: usize = 24;`
  and L109-117 doc comment of `app_params_with_100_bits_security`: "# Assumptions for 100-bit security - **Max trace height**:
  `log_stacked_height` <= [`MAX_APP_LOG_STACKED_HEIGHT`] (24) - **Max constraints per AIR**: <= 5,000 - **Num AIRs**: <= 100
  - **Max interactions per AIR**: <= 1,000 - **Num trace columns** (unstacked, total across all AIRs): <= 30,000 -
  **`w_stack`** = 2,048, bounding total stacked cells to `w_stack x 2^(n_stack + l_skip)`"; L122-125 `assert!(log_stacked_height
  <= MAX_APP_LOG_STACKED_HEIGHT, ...)`.
- So: default and maximum per-AIR trace height = 2^24 rows (16,777,216); segment also closes when the estimated prover
  memory passes 15 GiB (default, settable) or total interactions pass the field order (2,013,265,921).
- Published CI benchmark (section E) ran with segments of ~3.5M instructions, cut on "height" of the BaseAlu chip at 2^21
  rows (its benchmark CLI uses a smaller stacked height; see E).

---

## C. Trace cost per instruction

### C0. Method

Two independent sources that agree:
(a) struct field counts in the repo at `df4e8c5c` (counted-from-code);
(b) the project's own published benchmark output for the v2.1.0 tag commit `05f3b73e`, which prints `main_cols`,
    `interactions`, `constraints` per AIR:
    https://github.com/openvm-org/openvm/blob/benchmark-results/benchmarks/fibonacci-05f3b73e7294fbb6d38155abafc98f1fe2bcfb73.md
    (branch `benchmark-results`, head `3f95dcbf3a3b237ff109ffebf6c995a6487ebb99`, committed 2026-11-04T17:11:19Z, message
    "Update benchmark results at 05f3b73e7294fbb6d38155abafc98f1fe2bcfb73").

Important for cost: in SWIRL, bus interactions add **no** committed columns (stark-backend.md: "This interaction handling does
not materialize additional trace columns"). They are paid in the GKR LogUp sumcheck instead. So "main_cols" is the whole
committed width; the interaction count is a separate cost driver.

### C1. Shared pieces (counted-from-code, `df4e8c5c`)

- `ExecutionState<T> { pc, timestamp }` = 2 cols (`crates/vm/src/arch/execution.rs` L312-315).
- Execution bridge = 3 interactions per instruction: 1 program-bus lookup of `[pc, opcode, 7 operands]` + 1 execution-bus
  receive + 1 execution-bus send (`crates/vm/src/arch/execution.rs` L402-420, L485-499; `crates/vm/src/system/program/bus.rs`
  L28-47). memory.mdx L154 confirms: "`execute_and_increment_pc` (`3`)".
- Memory access aux columns (`crates/vm/src/system/memory/offline_checker/columns.rs`; `bridge.rs` L25 `pub const AUX_LEN:
  usize = 2;`): `MemoryBaseAuxCols { prev_timestamp, timestamp_lt_aux: LessThanAuxCols<T, AUX_LEN> }` = 1 + 2 = 3 cols;
  `MemoryReadAuxCols { base }` = 3 cols; `MemoryWriteAuxCols<T, N> { base, prev_data: [T; N] }` = 3 + N = 7 cols for N = 4;
  `MemoryReadOrImmediateAuxCols { base, is_immediate, is_zero_aux }` = 5 cols.
- Memory access interactions = 4 each: memory bus receive + send (`bridge.rs` L326-332) and 2 range checks of the timestamp
  difference limbs (`AssertLtSubAir`, `crates/circuits/primitives/src/assert_less_than/mod.rs` L152-156). memory.mdx L116-119:
  "each memory access contributes `4` interactions in the AIR: `2` on the memory bus and `2` range-check interactions."
- Chip width = adapter width + core width (`crates/vm/src/arch/integration_api.rs` L227-229:
  `self.adapter.width() + self.core.width()`).

### C2. Per instruction (RV32_REGISTER_NUM_LIMBS = 4, RV32_CELL_BITS = 8: `crates/toolchain/instructions/src/riscv.rs` L2-3)

| RISC-V insn | OpenVM opcode -> chip (AIR name) | adapter struct (cols) | core struct (cols) | main cols | interactions/row | published main_cols / interactions |
|---|---|---|---|---|---|---|
| add, addi | ADD -> `VmAirWrapper<Rv32BaseAluAdapterAir, BaseAluCoreAir<4, 8>>` | `Rv32BaseAluAdapterCols` 19 | `BaseAluCoreCols` 17 | **36** | **20** | 36 / 20 (fibonacci-05f3b73e) |
| mul | MUL -> `VmAirWrapper<Rv32MultAdapterAir, MultiplicationCoreAir<4, 8>>` | `Rv32MultAdapterCols` 18 | `MultiplicationCoreCols` 13 | **31** | **19** | see C3 / 19 |
| lb (signed) | LOADB -> `VmAirWrapper<Rv32LoadStoreAdapterAir, LoadSignExtendCoreAir<4, 8>>` | `Rv32LoadStoreAdapterCols` 23 | `LoadSignExtendCoreCols` 13 | **36** | **18** | see C3 / 18 |
| lbu | LOADBU -> `VmAirWrapper<Rv32LoadStoreAdapterAir, LoadStoreCoreAir<4>>` | `Rv32LoadStoreAdapterCols` 23 | `LoadStoreCoreCols` 18 | **41** | **17** | 41 / 17 |
| bne | BNE -> `VmAirWrapper<Rv32BranchAdapterAir, BranchEqualCoreAir<4>>` | `Rv32BranchAdapterCols` 10 | `BranchEqualCoreCols` 16 | **26** | **11** | 26 / 11 |

Field-by-field counts (files under `extensions/rv32im/circuit/src/`, commit `df4e8c5c`):

- `adapters/alu.rs` L40-50 `Rv32BaseAluAdapterCols`: from_state 2 + rd_ptr 1 + rs1_ptr 1 + rs2 1 + rs2_as 1 + reads_aux
  [MemoryReadAuxCols; 2] 6 + writes_aux MemoryWriteAuxCols<4> 7 = 19. Interactions (L108-157): 1 bitwise range (immediate)
  + read rs1 4 + read rs2 4 + write rd 4 + execution bridge 3 = 16.
- `base_alu/core.rs` L29-39 `BaseAluCoreCols<T, 4, 8>`: a 4 + b 4 + c 4 + 5 opcode flags = 17. Interactions (L131-140): 4
  bitwise-lookup sends (one per limb). Total chip: 36 cols, 20 interactions.
  ADDI: there is no separate opcode; isa.mdx L304-308 "The operand `e` must be either `0` or `1`. When `e = 0`, the `c`
  operand is expected to be of the form `F::from_u32(c_i16 as i24 as u24 as u32)`" (immediate), so addi is ADD_RV32 with e = 0
  on the same chip, same row width.
- `adapters/mul.rs` L35-42 `Rv32MultAdapterCols`: from_state 2 + rd_ptr 1 + rs1_ptr 1 + rs2_ptr 1 + reads_aux 6 + writes_aux
  7 = 18. Interactions (L83-124): 4 + 4 + 4 + 3 = 15.
- `mul/core.rs` L26-31 `MultiplicationCoreCols<T, 4, 8>`: a 4 + b 4 + c 4 + is_valid 1 = 13. Interactions (L89-93): 4 sends to
  `RangeTupleCheckerBus<2>` (limb, carry). Total chip: 31 cols, 19 interactions.
- `adapters/loadstore.rs` L79-102 `Rv32LoadStoreAdapterCols`: from_state 2 + rs1_ptr 1 + rs1_data 4 + rs1_aux_cols 3 +
  rd_rs2_ptr 1 + read_data_aux 3 + imm 1 + imm_sign 1 + mem_ptr_limbs 2 + mem_as 1 + write_base_aux 3 + needs_write 1 = 23.
  Interactions (L159-280): read rs1 4 + 2 pointer range checks + read 4 + write 4 + execution bridge 3 = 17.
- `load_sign_extend/core.rs` L40-52 `LoadSignExtendCoreCols<T, 4>`: 3 opcode flags + shift_most_sig_bit 1 + data_most_sig_bit 1
  + shifted_read_data 4 + prev_data 4 = 13. Interactions (L136-141): 1 range check. Total chip: 36 cols, 18 interactions.
- `loadstore/core.rs` L53-64 `LoadStoreCoreCols<T, 4>`: flags 4 + is_valid 1 + is_load 1 + read_data 4 + prev_data 4 +
  write_data 4 = 18. Interactions: 0. Total chip: 41 cols, 17 interactions.
- `adapters/branch.rs` L32-37 `Rv32BranchAdapterCols`: from_state 2 + rs1_ptr 1 + rs2_ptr 1 + reads_aux 6 = 10. Interactions
  (L70-102): 4 + 4 + 3 = 11.
- `branch_eq/core.rs` L21-33 `BranchEqualCoreCols<T, 4>`: a 4 + b 4 + cmp_result 1 + imm 1 + beq flag 1 + bne flag 1 +
  diff_inv_marker 4 = 16. Interactions: 0. Total chip: 26 cols, 11 interactions.
- Opcode-to-chip registration: `extensions/rv32im/circuit/src/extension/mod.rs` L143-176 (`BaseAluOpcode` -> base_alu;
  `Rv32LoadStoreOpcode::iter().take(STOREB + 1)` -> load_store; `[LOADB, LOADH]` -> load_sign_extend; `BranchEqualOpcode` ->
  beq) and L466 (`MulOpcode` -> mult).

Published AIR table from the fibonacci benchmark at `05f3b73e` (verbatim rows, "| air_id | air_name | need_rot | interactions |
constraints | constraint_deg |"):
```
| 0 | ProgramAir |  | 1 | 2 | 1 |
| 1 | VmConnectorAir | 1 | 5 | 9 | 3 |
| 13 | VmAirWrapper<Rv32BranchAdapterAir, BranchEqualCoreAir<4> |  | 11 | 11 | 3 |
| 14 | VmAirWrapper<Rv32LoadStoreAdapterAir, LoadSignExtendCoreAir<4, 8> |  | 18 | 18 | 3 |
| 15 | VmAirWrapper<Rv32LoadStoreAdapterAir, LoadStoreCoreAir<4> |  | 17 | 25 | 3 |
| 18 | VmAirWrapper<Rv32BaseAluAdapterAir, BaseAluCoreAir<4, 8> |  | 20 | 22 | 3 |
| 19 | BitwiseOperationLookupAir<8> | 1 | 2 | 19 | 2 |
| 2 | PersistentBoundaryAir<8> |  | 4 | 3 | 3 |
| 21 | Poseidon2PeripheryAir<BabyBearParameters>, 1> |  | 1 | 282 | 3 |
| 22 | VariableRangeCheckerAir | 1 | 1 | 10 | 3 |
| 3 | MemoryMerkleAir<8> | 1 | 4 | 36 | 3 |
| 6 | VmAirWrapper<Rv32MultAdapterAir, MultiplicationCoreAir<4, 8> |  | 19 | 4 | 2 |
| 7 | RangeTupleCheckerAir<2> | 1 | 1 | 8 | 3 |
```
Published widths, same file, table "| group | air_id | air_name | phase | segment | rows | main_cols | cells |" (segment 0):
```
| app_proof | 0 | ProgramAir | prover | 0 | 8,192 | 12 | 98,304 |
| app_proof | 1 | VmConnectorAir | prover | 0 | 2 | 6 | 12 |
| app_proof | 11 | VmAirWrapper<Rv32CondRdWriteAdapterAir, Rv32JalLuiCoreAir> | prover | 0 | 262,144 | 18 | 4,718,592 |
| app_proof | 13 | VmAirWrapper<Rv32BranchAdapterAir, BranchEqualCoreAir<4> | prover | 0 | 524,288 | 26 | 13,631,488 |
| app_proof | 15 | VmAirWrapper<Rv32LoadStoreAdapterAir, LoadStoreCoreAir<4> | prover | 0 | 64 | 41 | 2,624 |
| app_proof | 17 | VmAirWrapper<Rv32BaseAluAdapterAir, LessThanCoreAir<4, 8> | prover | 0 | 1,048,576 | 37 | 38,797,312 |
| app_proof | 18 | VmAirWrapper<Rv32BaseAluAdapterAir, BaseAluCoreAir<4, 8> | prover | 0 | 2,097,152 | 36 | 75,497,472 |
| app_proof | 19 | BitwiseOperationLookupAir<8> | prover | 0 | 65,536 | 18 | 1,179,648 |
| app_proof | 2 | PersistentBoundaryAir<8> | prover | 0 | 64 | 21 | 1,344 |
| app_proof | 21 | Poseidon2PeripheryAir<BabyBearParameters>, 1> | prover | 0 | 256 | 300 | 76,800 |
| app_proof | 22 | VariableRangeCheckerAir | prover | 0 | 262,144 | 4 | 1,048,576 |
| app_proof | 3 | MemoryMerkleAir<8> | prover | 0 | 256 | 33 | 8,448 |
| app_proof | 7 | RangeTupleCheckerAir<2> | prover | 0 | 524,288 | 3 | 1,572,864 |
```
(rows are padded to a power of two; "cells" = rows x main_cols.)

derived, for the int8 matmul inner loop "lb, lb, mul, add, addi, bne" (6 instructions; the two loads taken as signed `lb`):
main cells = 36 + 36 + 31 + 36 + 36 + 26 = 201 cells per iteration (33.5 per instruction);
interactions = 18 + 18 + 19 + 20 + 20 + 11 = 106 per iteration (17.7 per instruction).
With `lbu` instead of `lb`: 41 + 41 + 31 + 36 + 36 + 26 = 211 cells, 17 + 17 + 19 + 20 + 20 + 11 = 104 interactions.
A pointer-bump loop usually needs two addi (one per pointer); then add 36 cells and 20 interactions.
For 10^12 iterations: 2.01 x 10^14 main cells and 1.06 x 10^14 interactions (before power-of-two padding and before the
fixed lookup tables). This is arithmetic on counted widths, not a measurement.

### C3. Additional instructions requested later (lw, srli, and) and confirmation of mul / lb widths

Mapping RISC-V -> OpenVM opcode, `docs/vocs/docs/pages/specs/reference/transpiler.mdx` L101-128 (main `df4e8c5c`), verbatim:
```
| addi        | ADD_RV32 `ind(rd), ind(rs1), utof(sign_extend_24(imm)), 1, 0` if `rd != x0`, otherwise PHANTOM `_, _, disc(Nop)`            |
| andi        | AND_RV32 `ind(rd), ind(rs1), utof(sign_extend_24(imm)), 1, 0` if `rd != x0`, otherwise PHANTOM `_, _, disc(Nop)`            |
| srli        | SRL_RV32 `ind(rd), ind(rs1), utof(zero_extend_24(imm[0:4])), 1, 0` if `rd != x0`, otherwise PHANTOM `_, _, disc(Nop)`       |
| lb          | LOADB_RV32 `ind(rd), ind(rs1), utof(sign_extend_16(imm)), 1, 2, (rd != x0), sign_of(imm)`                                   |
| lw          | LOADW_RV32 `ind(rd), ind(rs1), utof(sign_extend_16(imm)), 1, 2, (rd != x0), sign_of(imm)`                                   |
| lbu         | LOADBU_RV32 `ind(rd), ind(rs1), utof(sign_extend_16(imm)), 1, 2, (rd != x0), sign_of(imm)`                                  |
| bne         | BNE_RV32 `ind(rs1), ind(rs2), itof(imm), 1, 1`                                                                              |
| mul         | MUL_RV32 `ind(rd), ind(rs1), ind(rs2), 1` if `rd != x0`, otherwise PHANTOM `_, _, disc(Nop)`                                |
```
(code: `extensions/rv32im/transpiler/src/rrs.rs` L35-36 `process_addi` -> `from_i_type(BaseAluOpcode::ADD...)`, L83-84
`process_andi` -> `BaseAluOpcode::AND`, L109-110 `process_srli` -> `from_i_type_shamt(ShiftOpcode::SRL...)`, L166-168
`process_lw` -> `Rv32LoadStoreOpcode::LOADW`.)

| RISC-V insn | chip (AIR name) | main cols | interactions/row | source |
|---|---|---|---|---|
| lw (aligned word load) | `VmAirWrapper<Rv32LoadStoreAdapterAir, LoadStoreCoreAir<4>>` (same chip and row as lbu/lhu/sb/sh/sw) | **41** | **17** | counted (23 + 18) and published 41 / 17 |
| ld | not applicable: production ISA is RV32IM, no 64-bit load. (RV64 exists only on the unreleased `develop-v2.x.0` line; see section H.) | - | - | - |
| srli (and srl, sll, sra, slli, srai) | `VmAirWrapper<Rv32BaseAluAdapterAir, ShiftCoreAir<4, 8>>` | **53** | **24** | counted (19 + 34) and published 53 / 24 |
| and, andi (and or, xor, sub) | `VmAirWrapper<Rv32BaseAluAdapterAir, BaseAluCoreAir<4, 8>>` (same chip as add) | **36** | **20** | counted and published 36 / 20 |

- `extensions/rv32im/circuit/src/shift/core.rs` L29-51 `ShiftCoreCols<T, 4, 8>`: a 4 + b 4 + c 4 + 3 opcode flags +
  bit_multiplier_left 1 + bit_multiplier_right 1 + b_sign 1 + bit_shift_marker [T; LIMB_BITS] 8 + limb_shift_marker 4 +
  bit_shift_carry 4 = 34. With `Rv32BaseAluAdapterCols` 19 -> 53.
- Published (fibonacci-05f3b73e): "| 16 | VmAirWrapper<Rv32BaseAluAdapterAir, ShiftCoreAir<4, 8> |  | 24 | 76 | 3 |" (interactions 24,
  constraints 76, degree 3) and "| app_proof | 16 | VmAirWrapper<Rv32BaseAluAdapterAir, ShiftCoreAir<4, 8> | prover | 0 | 4 | 53 | 212 |".
- Published widths for mul and signed byte load, from
  https://github.com/openvm-org/openvm/blob/benchmark-results/benchmarks/regex-05f3b73e7294fbb6d38155abafc98f1fe2bcfb73.md :
  "| app_proof | 17 | VmAirWrapper<Rv32LoadStoreAdapterAir, LoadSignExtendCoreAir<4, 8> | prover | 0 | 1,024 | 36 | 36,864 |"
  "| app_proof | 18 | VmAirWrapper<Rv32LoadStoreAdapterAir, LoadStoreCoreAir<4> | prover | 0 | 2,097,152 | 41 | 85,983,232 |"
  "| app_proof | 6 | VmAirWrapper<Rv32MultAdapterAir, MultiplicationCoreAir<4, 8> | prover | 0 | 65,536 | 31 | 2,031,616 |"
  "| app_proof | 5 | VmAirWrapper<Rv32MultAdapterAir, MulHCoreAir<4, 8> | prover | 0 | 256 | 39 | 9,984 |"
  "| app_proof | 4 | VmAirWrapper<Rv32MultAdapterAir, DivRemCoreAir<4, 8> | prover | 0 | 256 | 59 | 15,104 |"
- Other published widths (fibonacci-05f3b73e): LessThan (slt/sltu) 37 cols / 18 interactions; BranchLessThan (blt/bge/..) 32 / 13;
  JAL/LUI 18 / 10; JALR 28 / 16; AUIPC 20 / 12; HintStore 32 / 18; Phantom 6 / 3.
- Lookup / system tables per segment (published, fibonacci-05f3b73e): `BitwiseOperationLookupAir<8>` 65,536 rows x 18 cols
  (fixed); `VariableRangeCheckerAir` 262,144 rows x 4 cols (fixed, = 2^(decomp+1) with decomp = 17);
  `RangeTupleCheckerAir<2>` 524,288 rows x 3 cols (fixed); `ProgramAir` (rows = program length padded) x 12 cols;
  `VmConnectorAir` 2 rows x 6 cols.
- 256-bit integer extension widths (published, kitchen_sink-05f3b73e):
  "| app_proof | 48 | VmAirWrapper<Rv32VecHeapAdapterAir<2, 8, 8, 4, 4>, 2, 8, 8, 4, 32, 32>, BaseAluCoreAir<32, 8> | prover | 0 | 2,048 | 231 | 473,088 |"
  "| app_proof | 44 | VmAirWrapper<Rv32VecHeapAdapterAir<2, 8, 8, 4, 4>, 2, 8, 8, 4, 32, 32>, MultiplicationCoreAir<32, 8> | prover | 0 | 256 | 227 | 58,112 |"

### C4. Published "cells" for a named benchmark (fibonacci, v2.1.0 tag commit, 1 GPU)

Source: https://github.com/openvm-org/openvm/blob/benchmark-results/benchmarks/fibonacci-05f3b73e7294fbb6d38155abafc98f1fe2bcfb73.md
and https://github.com/openvm-org/openvm/blob/benchmark-results/index.md (both on branch head `3f95dcbf`, 2026-11-04).

- index.md, verbatim:
  ```
  | group | app.proof_time_ms | app.cycles | leaf.proof_time_ms |
  | fibonacci | 1,662 |  12,000,265 |  366 |
  | keccak | 9,667 |  18,655,329 |  1,552 |
  | sha2_bench | 5,326 |  14,793,960 |  588 |
  | regex | 691 |  4,137,067 |  217 |
  | ecrecover | 424 |  123,583 |  189 |
  | pairing | 593 |  1,745,757 |  196 |
  | kitchen_sink | 2,312 |  2,579,903 |  497 |
  Note: cells_used metrics omitted because CUDA tracegen does not expose unpadded trace heights.
  Commit: https://github.com/openvm-org/openvm/commit/05f3b73e7294fbb6d38155abafc98f1fe2bcfb73
  [Benchmark Workflow](https://github.com/openvm-org/openvm/actions/runs/41874373258)
  ```
- fibonacci summary table, verbatim: "| Total |  2.48 |  1.34 |  1.34 |", "| app_proof |  1.70 |  0.56 |  0.56 |",
  "| leaf |  0.37 |  0.37 |  0.37 |", "| internal_for_leaf |  0.19 |  0.19 |  0.19 |", "| internal_recursive.0 |  0.12 |  0.12 |  0.12 |",
  "| internal_recursive.1 |  0.11 |  0.11 |  0.11 |" (columns: Proof Time (s) | Parallel Proof Time (s) | Parallel Proof Time (32 provers) (s)).
- app_proof metrics, verbatim: "`total_proof_time_ms ` |  415.50 |  1,662 |  521 |  302" (avg | sum | max | min over 4 segments);
  "`execute_metered_insns` |  12,000,265"; "`execute_preflight_insns` |  3,000,066.25 |  12,000,265 |  3,495,000 |  1,515,265";
  "`execute_preflight_time_ms` |  87.75 |  351 |  114 |  46"; "`trace_gen_time_ms   ` |  39.50 |  158 |  72 |  20";
  "`stark_prove_excluding_trace_time_ms` |  232.75 |  931 |  264 |  153"; "`prover.rap_constraints.logup_gkr_time_ms` |  94.75 |  379 |  107 |  59";
  "`prover.openings.whir_time_ms` |  34 |  136 |  38 |  25"; "`prover.main_trace_commit_time_ms` |  39 |  156 |  44 |  24".
- GPU memory, verbatim: "| generate mem proving ctxs | 4.61 | app_proof.3 |" (max GB).
- Proof size, verbatim: "| transport_pk_to_device_time_ms | proof_size_bytes.total | proof_size_bytes.compressed | ... | 43 | 267,287 | 229,228 | 19 |".
- Segmentation, verbatim: "| app_proof | 18 | VmAirWrapper<Rv32BaseAluAdapterAir, BaseAluCoreAir<4, 8> | height | 0 | 1 |" (reason = height).
- Hardware: `ci/benchmark-config.json` (main `df4e8c5c`): every benchmark has `"instance_type": "g7.4xlarge"`;
  `.github/workflows/benchmark-call.yml` L128-132 adds the `cuda` feature when the instance type starts with "g".
  AWS page https://aws.amazon.com/ec2/instance-types/g7/ (fetched 20 Nov 2026, "(c) 2026, Amazon Web Services"): G7 is
  "powered by NVIDIA RTX PRO 4500 Blackwell Server Edition GPUs"; g7.4xlarge = 1 GPU, 32 GB GPU memory, 16 vCPUs, 64 GiB RAM.
- Harness setting: `benchmarks/prove/src/lib.rs` L20 `pub const DEFAULT_LOG_STACKED_HEIGHT: usize = 21;` and L178-179
  `default_bench_app_params() -> app_params_with_100_bits_security(DEFAULT_LOG_STACKED_HEIGHT)`: the CI benchmarks cap each
  AIR at 2^21 rows (SDK default is 2^24), which is why fibonacci splits into 4 segments of <= 3,495,000 instructions.
- Guest: `benchmarks/prove/src/bin/fibonacci.rs` L16 `let n = 800_000u64;`.

derived (my sums over the published per-AIR table "rows | main_cols | cells", 4 segments):
  padded main cells = 136,634,694 + 136,587,228 + 136,587,228 + 70,311,644 = 480,120,794;
  padded rows = 17,205,095; metered unpadded main cells = 420,506,309; metered unpadded interaction slots = 216,515,232.
  cells per instruction = 480,120,794 / 12,000,265 = 40.0 padded (35.0 unpadded); interactions per instruction = 18.0.
  app-layer rate = 12,000,265 / 1.662 s = 7.22 M instructions/s and 480,120,794 / 1.662 s = 2.89e8 padded main cells/s
  on one RTX PRO 4500 Blackwell (time includes preflight execution, trace generation and STARK proving of the 4 segments run
  one after another, excludes aggregation). With aggregation to one STARK proof: 12,000,265 / 2.48 s = 4.84 M instructions/s.

---

## D (part 2). Memory boundary cost, from code (`df4e8c5c`)

- Leaf size: `crates/vm/src/system/memory/controller/mod.rs` L38 `pub const CHUNK: usize = 8;` (one Merkle leaf = 8 cells =
  two 4-byte blocks). `crates/vm/src/arch/config.rs` L125 `pub const DEFAULT_BLOCK_SIZE: usize = 4;`.
- Tree height: `crates/vm/src/system/memory/controller/dimensions.rs` L50-55 `address_height: self.pointer_max_bits -
  log2_strict_usize(CHUNK)` and L21-23 `overall_height = addr_space_height + address_height`.
  derived: 29 - 3 = 26; 3 + 26 = 29 levels.
- Boundary chip: `crates/vm/src/system/memory/persistent.rs` L40-53 `PersistentBoundaryCols<T, 8>`: expand_direction 1 +
  address_space 1 + leaf_label 1 + values 8 + hash 8 + timestamps [T; BLOCKS_PER_CHUNK] 2 = 21 cols (published 21).
  4 interactions (L109-138: merkle bus 1, compression bus 1, memory bus 2; published 4).
  Rows: L279 `let mut height = (2 * touched_labels.len()).next_power_of_two();` (one initial + one final row per touched
  8-cell leaf, L293-310). Hashes: L245-246 `hasher.hash(&init_values)` and `hasher.hash(&final_values)` (2 per touched leaf).
- Merkle chip: `crates/vm/src/system/memory/merkle/columns.rs` L6-30 `MemoryMerkleCols<T, 8>`: expand_direction 1 +
  height_section 1 + parent_height 1 + parent_height_inv 1 + is_root 1 + parent_as_label 1 + parent_address_label 1 +
  parent_hash 8 + left_child_hash 8 + right_child_hash 8 + left_direction_different 1 + right_direction_different 1 = 33 cols
  (published 33; 4 interactions published). `merkle/tree.rs` L145-185: for every touched internal node two rows
  (`expand_direction: F::ONE` with old hashes, `expand_direction: F::NEG_ONE` with new) and two compressions
  (`compress(left, right)` and `compress(old_left, old_right)`).
- Poseidon2 chip: `Poseidon2PeripheryAir<BabyBearParameters>, 1>` 300 main cols, 1 interaction, 282 constraints (published).
  Identical preimages share a row: `merkle/trace.rs` L99 `let count = self.records.entry(state).or_insert(AtomicU32::new(0));`.
- The project's own per-page accounting, `crates/vm/src/arch/execution_mode/metered/memory_ctx.rs` L252-273, verbatim:
  ```
  /// Overestimates trace heights from page faults.
  /// Memory leaves (CHUNK-sized) form a sparse merkle tree of height `h`. Each segment
  /// maintains an initial and final tree, so all counts are doubled.
  /// On each page fault, we conservatively assume all `2^PAGE_BITS` leaves in the page
  /// are touched and no merkle nodes are shared across pages:
  /// Per page fault:
  /// - BOUNDARY_AIR: `2 * 2^PAGE_BITS` rows (one init + one final row per leaf)
  /// - MERKLE_AIR:   `2 * nodes_per_page` rows
  /// - Poseidon2:    `2 * 2^PAGE_BITS` (leaf compression) + `2 * nodes_per_page` (tree hashes)
  ```
  with L284 `let nodes_per_page = (((1 << PAGE_BITS) - 1) + (merkle_height - PAGE_BITS)) as u32;` and
  `crates/vm/src/arch/execution_mode/metered/ctx.rs` L18 `pub const DEFAULT_PAGE_BITS: usize = 6;` (a "page" = 64 leaves =
  512 bytes). The metered count resets per segment: L205 `self.page_indices.clear();` in `initialize_segment`.
- A read counts as a touch: reads go through the same memory bus receive/send with a new timestamp (memory.mdx L34-36), so the
  boundary chip must close them; read-only data that is read in a segment pays the full boundary cost in that segment, and
  pays it again in every later segment that reads it. Untouched memory costs nothing in the circuit (memory.mdx L82: "for
  every touched memory chunk").
- Host side: `merkle/trace.rs` L33 `let mut tree = MerkleTree::from_memory(initial_memory, memory_dimensions, hasher);` is
  called in `finalize`, i.e. the full initial-memory Merkle tree is rebuilt on the host (not in the circuit).

- Hash rows are deduplicated on CPU and GPU: `crates/vm/src/system/poseidon2/chip.rs` L19 `pub records:
  DashMap<[F; PERIPHERY_POSEIDON2_WIDTH], AtomicU32, FxBuildHasher>` and L69 `self.records.entry(input).or_insert(...)`, with a
  `mult` column (`poseidon2/trace.rs` L57 `cols.mult = Val::<SC>::from_u32(mult);`); `crates/vm/src/system/cuda/poseidon2.rs`
  L128 `poseidon2::deduplicate_records(`. For data that is read but not changed, the initial and final leaf preimages are
  equal, and so are the old and new node preimages, so each pair shares one Poseidon2 row. (Seen in the published regex run:
  PersistentBoundaryAir 131,072 rows, MemoryMerkleAir 131,072 rows, Poseidon2PeripheryAir 16,384 rows in segment 0.)

derived, per 8 bytes of memory first touched in a segment (dense sequential scan, so internal nodes are shared; about one
  new internal node per leaf):
  boundary 2 rows x 21 = 42 cells; Merkle 2 rows x 33 = 66 cells;
  Poseidon2, data unchanged (read-only): 1 leaf hash + 1 node hash = 2 rows x 300 = 600 cells -> total 708 cells per 8 bytes
  = about 89 main cells per byte;
  Poseidon2, data changed: 2 + 2 = 4 rows x 300 = 1,200 cells -> total 1,308 cells per 8 bytes = about 163 cells per byte.
  Compare 36 (lb) or 41 (lbu) cells for the load instruction that reads one byte, and 201 cells for one whole matmul iteration.
  Reading all 2^29 bytes once = 2^26 leaves -> 2^27 boundary rows and about 2^27 Merkle rows, which exceeds one segment's
  2^24-row cap by 8x, so it cannot happen in one segment anyway.
  This is arithmetic on counted widths, not a measurement.

No statement found about large read-only memory regions or a cheaper read-only address space. Program code is separate
(Harvard): the program ROM is a cached trace (`ProgramAir`, 12 cols, height = program length) looked up on the program bus;
data (including constants / weights) lives in address space 2 and goes through the memory argument above.

---

## E. Published prover throughput on GPU

### E1. Project CI, one GPU, v2.1.0 tag (vendor's own CI output; grade: asserted, but with full public logs)

(a) openvm repo benchmarks at tag commit `05f3b73e` (see C4). Hardware g7.4xlarge = 1 x NVIDIA RTX PRO 4500 Blackwell Server
Edition (32 GB), 16 vCPU, 64 GiB. CI job metadata (`gh api repos/openvm-org/openvm/actions/runs/41874373258/jobs`):
`"name":"fibonacci | g7.4xlarge | jemalloc / Run benchmark"`, label `family=g7.4xlarge/image=ubuntu24-gpu-x64`, started
2026-11-04T17:08:19Z. Times cover app proving and aggregation up to internal_recursive (one STARK proof); no root, no SNARK.

| benchmark | instructions (app.cycles) | app proof time (sum) | derived instr/s (app only) |
|---|---|---|---|
| fibonacci | 12,000,265 | 1,662 ms | 7.22 M/s |
| keccak | 18,655,329 | 9,667 ms | 1.93 M/s |
| sha2_bench | 14,793,960 | 5,326 ms | 2.78 M/s |
| regex | 4,137,067 | 691 ms | 5.99 M/s |
| kitchen_sink | 2,579,903 | 2,312 ms | 1.12 M/s |
| pairing | 1,745,757 | 593 ms | 2.94 M/s |
| ecrecover | 123,583 | 424 ms | 0.29 M/s |
(derived = instructions / app proof time; small programs are dominated by fixed tables, and keccak / sha2 / ecc "instructions"
are precompile calls with many rows each, so only fibonacci and regex are close to plain RV32 code.)

(b) Ethereum blocks, axiom-crypto/openvm-eth, branch `release-v2.1.0`, commit `96f689d2ed6e14033e0940ff38dcd7c2f388d019`
("chore: bump to v2.1.0 tag", 2026-11-04T17:20:50Z; Cargo.toml L118 `openvm = { git = "https://github.com/openvm-org/openvm.git",
tag = "v2.1.0", ...}`). Results on the repo's `gh-pages` branch (head `c28a5a92ef484e1461835c75ce61d2f4e613220b`, 2026-11-04),
directory `benchmarks-dispatch/refs/heads/release-v2.1.0/`:
https://github.com/axiom-crypto/openvm-eth/tree/gh-pages/benchmarks-dispatch/refs/heads/release-v2.1.0

Hardware: the page prints "Instance Type: g7.*+g7e.*+g6.*+g6e.*/cpu=4+192/ram=128+2048" (a selector, not a model). The public
job logs for these runs print the instance actually used: "Runner details (g7.8xlarge, on-demand, v3.5.0)" / "InstanceType |
g7.8xlarge" (runs 41876887148, 41876876540, 41876897014, 41876870328; `gh api repos/axiom-crypto/openvm-eth/actions/jobs/<id>/logs`).
g7.8xlarge = 1 x NVIDIA RTX PRO 4500 Blackwell Server Edition, 32 GB GPU memory, 32 vCPU, 128 GiB (AWS G7 page).
Guest config (`bin/stateless-guest/openvm.toml` at `96f689d2`): rv32i, rv32m, io, keccak, sha2, bigint, modular, fp2, ecc, pairing.

File `reth-96f689d2...-f8db8863...-41876887148.md` (mode prove_evm, block 24,001,988), verbatim:
```
| Summary | Proof Time (s) | Parallel Proof Time (s) | Parallel Proof Time (16 provers) (s) |
| Total |  194.59 |  12.34 |  23.05 |
| reth.prove_evm.block_24001988 |  171.47 |  4.51 |  14.79 |
| leaf |  12.05 |  0.45 |  0.88 |
| internal_for_leaf |  3.09 |  0.33 |  0.33 |
| internal_recursive.0 |  0.94 |  0.24 |  0.24 |
| internal_recursive.1 |  0.45 |  0.23 |  0.23 |
| internal_recursive.2 |  0.16 |  0.16 |  0.16 |
| internal_recursive.3 |  0.12 |  0.12 |  0.12 |
| root |  1.43 |  1.43 |  1.43 |
| halo2_outer |  3.36 |  3.36 |  3.36 |
| halo2_wrapper |  1.51 |  1.51 |  1.51 |
| `total_proof_time_ms ` |  1,522.47 |  168,994 |  2,036 |  664 |          (app: avg | sum | max | min)
| `execute_metered_insns` |  1,069,994,821 |
| `execute_preflight_insns` |  9,639,592.98 |  1,069,994,821 |  14,815,000 |  8,000 |
| `execute_preflight_time_ms` |  267.41 |  29,683 |  412 |  30 |
| `trace_gen_time_ms   ` |  79.02 |  8,771 |  314 |  34 |
| `stark_prove_excluding_trace_time_ms` |  1,136.77 |  126,182 |  1,524 |  497 |
| `prover.rap_constraints.logup_gkr_time_ms` |  295.32 |  32,780 |  513 |  43 |
| `prover.openings.whir_time_ms` |  201.48 |  22,364 |  253 |  121 |
| leaf `total_proof_time_ms ` |  430.50 |  12,054 |  448 |  404 |
| prover.batch_constraints.before_round0 | 14.89 | reth.prove_evm.block_24001988.prover.34 |   (max GPU GB)
```
File `...-eb83403a...-41876876540.md` (prove_evm, block 21,000,000), verbatim: "| Total |  37.14 |  10.23 |  10.50 |",
"| reth.prove_evm.block_21000000 |  27.74 |  2.96 |  3.23 |", "| leaf |  2.07 |  0.47 |  0.47 |", "| internal_for_leaf |  0.62 |
0.32 |  0.32 |", "| internal_recursive.0 |  0.29 |  0.17 |  0.17 |", "| internal_recursive.1 |  0.22 |  0.12 |  0.12 |",
"| root |  1.41 |  1.41 |  1.41 |", "| halo2_outer |  3.29 |  3.29 |  3.29 |", "| halo2_wrapper |  1.50 |  1.50 |  1.50 |",
"`execute_metered_insns` |  130,658,473", "`total_proof_time_ms ` |  1,510.50 |  27,189 |  2,402 |  974".
File `...-b129551f...-41876897014.md` (prove_evm, block 25,475,209), verbatim: "| Total |  148.67 |  14.06 |  22.04 |",
"| reth.prove_evm.block_25475209 |  131.10 |  6.37 |  13.86 |", "| leaf |  8.21 |  0.49 |  0.97 |", "| internal_for_leaf |  2.02 |
0.34 |  0.34 |", "| internal_recursive.0 |  0.63 | ...", "| internal_recursive.1 |  0.28 | ...", "| internal_recursive.2 |  0.13 | ...",
"| root |  1.43 |", "| halo2_outer |  3.34 |", "| halo2_wrapper |  1.55 |", "`execute_metered_insns` |  766,302,609",
"`total_proof_time_ms ` |  1,845.52 |  127,341 |  2,606 |  746".

derived (one RTX PRO 4500 Blackwell, proofs run one after another; "Proof Time (s)" column):
| block | instructions | segments (sum/avg) | app s | app instr/s | STARK total s (app+leaf+internal) | instr/s to one STARK | EVM total s |
|---|---|---|---|---|---|---|---|
| 21,000,000 | 130,658,473 | 27,189/1,510.50 = 18 | 27.74 | 4.71 M/s | 27.74+2.07+0.62+0.29+0.22 = 30.94 | 4.22 M/s | 37.14 |
| 24,001,988 | 1,069,994,821 | 168,994/1,522.47 = 111 | 171.47 | 6.24 M/s | 171.47+12.05+3.09+0.94+0.45+0.16+0.12 = 188.28 | 5.68 M/s | 194.59 |
| 25,475,209 | 766,302,609 | 127,341/1,845.52 = 69 | 131.10 | 5.85 M/s | 131.10+8.21+2.02+0.63+0.28+0.13 = 142.37 | 5.38 M/s | 148.67 |
Average segment = 1,069,994,821 / 111 = 9.64 M instructions (max 14,815,000), default SDK limits (2^24 rows, 15 GiB);
peak GPU memory 14.89 GB.

### E2. Vendor blog figures (grade: asserted; Axiom / OpenVM team; RTX 5090, "bare metal")

- blog.openvm.dev/2.0 (Jan 29, 2026, OpenVM 2.0 alpha): "On an adaptation of CoreMark to RV32IM, OpenVM 2.0 sustains proving
  speeds of 11.4 MHz on a single 5090 GPU and 139 MHz on a cluster of 16 5090 GPUs." / "On a recent stretch of 1000 mainnet
  blocks, OpenVM 2.0 achieves real-time proving on 16 GPUs with p99 proving time of 11.8s and average proving time of 6.7s" /
  "we generated STARK proofs for Ethereum mainnet blocks and measured end-to-end proving time. All benchmarks were run on a bare
  metal cluster of 16 5090 GPUs with security parameters ensuring 100 bits of provable security and proof sizes under 300 kB." /
  "a new ahead of time (AOT) single-pass compiler for execution at 3.8 GHz".
- blog.openvm.dev/2.0-beta and axiom.xyz/blog/openvm-2-beta (Apr 15, 2026, v2.0.0-beta.2): "On an adaptation of the
  industry-standard CoreMark benchmark for embedded CPUs to RV32IM, OpenVM 2.0 Beta proves at 19.4 MHz on a single 5090 GPU and
  now scales up to 964 MHz on a cluster of 64 GPUs" / "On a recent stretch of 7200 Ethereum mainnet blocks starting from block
  24,000,000, OpenVM 2.0 Beta achieves a p99 proving time of 7.9s, an average of 4.7s, and a max of 10.3s on 16 5090 GPUs" /
  "we measured end-to-end proving time of STARK proofs" / "OpenVM 2.0 Beta is also able to prove SHA2 hashes at 42MB/s on a
  cluster of 16 5090 GPUs" / table (axiom post): 8 GPUs avg 6.5s p99 12.5s; 10 GPUs avg 5.5s p99 10.0s; 16 GPUs avg 4.7s p99 7.9s /
  "Block 24001988 [10.3s proving time]: Four batch mints for the XEN token take 51.9M gas" / a sentence that gives an average cost per block in dollars "on
  our cluster of 16 5090 GPUs" (the figure was taken out here on 27 Nov 2026: `plan/DECISIONS.md`, D-014) / "a Halo2-based wrapper which can be verified on-chain for 316K gas".
- blog.openvm.dev/2.0-production and axiom.xyz/blog/openvm-2-production (Jul 10, 2026, v2.0.0): "On a stretch of 7200 Ethereum
  mainnet blocks starting from block 24,000,000, OpenVM 2.0 achieves a p99 proving time of 6.3s, an average of 3.9s, and a max of
  7.4s on 16 5090 GPUs" / "On a smaller cluster of only 8 5090 GPUs ... an average proving time of 5.4s and a p99 time of 9.8s" /
  "we measured end-to-end proving time of STARK proofs on Ethereum mainnet blocks. Benchmarks were run on bare-metal clusters of
  5090 GPUs with 100 bits of provable security and proof sizes under 300kB." / "SNARK wrapping of OpenVM proofs in 8.1s on a
  single 5090 GPU" / "For mainnet block 21,000,000 ... reducing proving time to 2.8s" (16 GPUs).
- blog.openvm.dev/2.1 and axiom.xyz/blog/2-1 (Jul 29, 2026, tag v2.1.0-preview, NOT production): "proves Ethereum mainnet blocks
  in real time ... on 4 5090 GPUs, with a p99 proving time of 9.7s, an average of 5.0s, and a max of 12.1s over 7,200 blocks
  starting from block 24,000,000" / "On 16 GPUs, OpenVM 2.1 Preview delivers a p99 time of 3.7s and an average of 2.4s" /
  "For mainnet block 21,000,000 ... reducing proving time to 1.8s" / "It has not gone through our production security pipeline
  including audits or formal verification, and we continue to recommend OpenVM 2.0 for production use." /
  "a Reth-based OpenVM guest program ... on Ethereum block 24,000,000 using only pure 64-bit RISC-V and no other OpenVM
  extensions ... The native recompiler executes 1.65B host instructions, which is fewer than the 2.17B guest instructions of
  this workload."
- CHANGELOG.md (main `df4e8c5c`), "## v2.0.2 (2026-08-07)": "Improved the Halo2 GPU prover to achieve sub-5-second SNARK proving."

"MHz" in these posts = million guest instructions proved per second (RISC-V cycles). The posts do not give per-block
instruction counts for the 7,200-block run; the only per-block instruction counts found are the three CI blocks in E1(b).

derived cross-check (mixing sources, so indicative only): block 21,000,000 = 130,658,473 instructions (CI, v2.1.0); vendor says
2.8 s on 16 RTX 5090 with v2.0.0 -> 130.66 M / 2.8 s / 16 = 2.9 M instructions/s per GPU end to end (parallel wall-clock,
includes execution, aggregation and scheduling). Block 24,001,988 = 1,069,994,821 instructions; vendor says 10.3 s on 16 RTX
5090 with v2.0.0-beta.2 -> 6.5 M instructions/s per GPU. Different versions and guest builds: treat as order of magnitude.

---

## F. Recursion / aggregation overhead

- Layers and fan-in: `crates/sdk/src/config.rs` L19-20 (main `df4e8c5c`): `pub const MAX_NUM_CHILDREN_LEAF: usize = 4;`
  `pub const MAX_NUM_CHILDREN_INTERNAL: usize = 3;` (openvm-eth README: "`--num-children-leaf` ... (default: 4)",
  "`--num-children-internal` ... (default: 3)").
- Measured by the project's CI on one RTX PRO 4500 Blackwell at v2.1.0 (E1):
  - fibonacci_e2e (https://github.com/openvm-org/openvm/blob/benchmark-results/benchmarks-pr/3191/fibonacci_e2e-05f3b73e7294fbb6d38155abafc98f1fe2bcfb73.md),
    verbatim: "| Total |  9.27 |  8.14 |  8.14 |", "| app_proof |  1.75 |  0.62 |  0.62 |", "| leaf |  0.36 |", "| internal_for_leaf |
    0.19 |", "| internal_recursive.0 |  0.12 |", "| internal_recursive.1 |  0.11 |", "| root |  1.48 |", "| halo2_outer |  3.75 |",
    "| halo2_wrapper |  1.52 |", "`halo2_wrapper_k     ` |  22".
  - reth block 24,001,988: app 171.47 s; leaf 12.05 s (28 proofs, avg 430.5 ms); internal_for_leaf 3.09 s (10 proofs);
    internal_recursive 0.94 + 0.45 + 0.16 + 0.12 s; root 1.43 s; halo2_outer 3.36 s (k = 23); halo2_wrapper 1.51 s (k = 22).
  derived: STARK aggregation (leaf + all internal) = 16.81 s = 9.8% of app proving time for the 1.07 B-instruction block
  (block 25,475,209: 11.27 / 131.10 = 8.6%; block 21,000,000: 3.20 / 27.74 = 11.5%). Per app segment: 16.81 s / 111 = 0.15 s.
  Root + SNARK wrap is a fixed 1.43 + 3.36 + 1.51 = 6.30 s per final proof, independent of program length.
- Vendor statements: "SNARK wrapping of OpenVM proofs in 8.1s on a single 5090 GPU" (v2.0.0, Jul 2026); "sub-5-second SNARK
  proving" (v2.0.2 changelog); "verified on-chain for 316K gas"; proof sizes "under 300 kB" (fibonacci CI: 267,287 bytes).
- Parameters per layer: see B (leaf log_blowup 2, internal 3, root 4; root is wrapped by halo2/KZG on BN254).

---

## B (part 2). Field extension, hash, and the older FRI system

- `stark-backend/crates/stark-sdk/src/config/baby_bear_poseidon2.rs` (main `a6b4761a`) L21-39: `const RATE: usize = 8;`
  `const WIDTH: usize = 16; // rate + capacity`, `pub const DIGEST_SIZE: usize = CHUNK;`, `type Perm = Poseidon2BabyBear<WIDTH>;`,
  `type Hash<P> = PaddingFreeSponge<P, WIDTH, RATE, DIGEST_SIZE>;`, `type Compress<P> = TruncatedPermutation<P, 2, CHUNK, WIDTH>;`,
  `pub type F = BabyBear;`, `pub type EF = BinomialExtensionField<BabyBear, 4>;`, `pub const D_EF: usize = 4;`;
  L322-323 `let rounds_f = 8; let rounds_p = 13;`.
  `config/mod.rs` L11-17: "STARK config where the base field is BabyBear, extension field is BabyBear^4, and the hasher is
  `Poseidon2<BabyBear>`" (production) and a second config with hasher `Poseidon2<Bn254>` (used for the root layer:
  `crates/sdk/src/keygen/dummy.rs` L36 `BabyBearBn254Poseidon2CpuEngine`, type `RootSC`).
  L26-27: "These configurations target 100-bits of proven round-by-round (RBR) security with BabyBear as the base field and
  BabyBear^4 as the extension field."
- Older system, for contrast. Tag v1.7.0 (`425913bdc743ef44236daf472ec53c2c05b75fa1`, 2026-06-26),
  `docs/vocs/docs/pages/specs/security/security-model.mdx` L9-22: "OpenVM targets 100 bits of provable security, achieved via a
  FRI-based backend for STARK" / "The STARKs for OpenVM use FRI over the BabyBear field as implemented in Plonky3" / "We analyze
  STARK soundness using theorems on batched FRI and DEEP-ALI with correlated agreement in the unique decoding regime (UDR)."
  L50: "| `app` | STARK | 100 | 1 | 193 | 20 | 20 | `15 * 2^27 + 1` | 7 | 18 | 5 |" (log_blowup 1, 193 queries).
  v1.7.0 `crates/vm/src/system/memory/` had `adapter/` and `volatile/` directories (access adapters, `VolatileBoundaryChip`);
  main has neither (v2.0.0 changelog: "Remove memory access adapters from the VM memory system").
- So the move from FRI/univariate to WHIR/multilinear-sumcheck already happened in production (v2.0.0, 10 Jul 2026).

---

## G. Extension (precompile) mechanism

- `docs/vocs/docs/pages/book/advanced-usage/creating-a-new-extension.mdx` L12-16 (main `df4e8c5c`): "a new extension consists
  of three parts: **Guest**: High-level Rust code that defines and uses the new operations. **Transpiler**: Logic that
  converts custom RISC-V instructions into corresponding OpenVM instructions. **Circuit**: The special chips that enforce
  correctness of instruction execution through polynomial constraints." L20: "use the helper macros `custom_insn_r!` and
  `custom_insn_i!` from `openvm_platform`". L27: `fn process_custom(&self, instruction_stream: &[u32]) ->
  Option<TranspilerOutput<F>>;` (trait `TranspilerExtension`).
- `docs/crates/vm-extensions.md` L8-12: "A full VM extension consists of three components: VmExecutionExtension ...
  VmCircuitExtension for extending the zkVM circuit with additional AIRs. VmProverExtension extending how trace generation for
  the additional AIRs ... for different prover backends." APIs: `inventory.add_executor(executor, opcodes)`,
  `inventory.add_air(air)`.
- `docs/vocs/docs/pages/specs/reference/riscv-custom-code.mdx` L20: "Intrinsics use _custom-0_ opcode[6:0] prefix **0001011**
  and _custom-1_ opcode[6:0] prefix **0101011**."
- README.md: "**Modular no-CPU Architecture** ... allows for seamless integration of custom chips, **without forking or modifying
  the core architecture**."
- A custom chip must respect: circuit-architecture.mdx L103-105 "the amount that the timestamp is constrained to increase during
  execution of a single instruction is at most `num_interactions * num_rows_per_execution`"; and the app-layer assumptions for
  100-bit security (B / A3): <= 5,000 constraints per AIR, <= 1,000 interactions per AIR, <= 100 AIRs, <= 30,000 columns in total,
  constraint degree <= 3.
- Existing extensions (isa.mdx L6-18; book `acceleration-using-extensions/overview.mdx` L5-11): RV32IM; Keccak-256 (XORIN,
  KECCAKF); SHA-2 (SHA256_UPDATE, SHA512_UPDATE); BigInt ("256-bit signed and unsigned integer arithmetic, including
  multiplication": ADD256/SUB256/XOR256/OR256/AND256/SLL256/SRL256/SRA256/SLT256/SLTU256, BEQ256.., MUL256); Algebra
  ("modular arithmetic over arbitrary fields and their complex field extensions": ADDMOD/SUBMOD/MULMOD/DIVMOD/ISEQMOD,
  Fp2 ADD/SUB/MUL/DIV, moduli fixed in the VM config); Elliptic curve (EC_ADD_NE, EC_DOUBLE, short Weierstrass); Pairing
  (BN254, BLS12-381 hints); Deferral (CALL, OUTPUT).
- Generic big-integer: yes, fixed at 256 bits (BigInt). Modular arithmetic: yes, generic over configured moduli (Algebra).
  Vector / matrix / SIMD / dot-product operation: none found (no opcode in isa.mdx; grep for rvv/simd/"vector extension" over
  docs, extensions and toolchain returned nothing).
- Width of the existing wide-memory chips (published, kitchen_sink-05f3b73e): 256-bit add 231 cols, 256-bit mul 227 cols.
- Multi-row precompile example (memory.mdx L164-176): "Each KECCAKF instruction uses `1` trace row in the `KeccakfOpAir` and `24`
  rows in the separate `KeccakfPermAir`" ... "at least `310` interactions per row".
- Deferral (a second route: prove a non-VM circuit and verify it during aggregation).
  `docs/vocs/docs/pages/specs/architecture/deferral.mdx` L9: "Suppose we have a collection of standalone circuits `C_0, C_1, ..`
  each handling diverse computations that may **not** be a VM architecture. We would like to be able to call these circuits
  from the main VM." isa.mdx L115: "The deferral extension enables guest programs to defer expensive computations to the proof
  aggregation phase." Vendor blog (blog.openvm.dev/2.0-production, Jul 10, 2026): "Verified AI inference: Deferrals also open up
  future applications such as verified AI inference, enabling model inference to be proven in a custom circuit for efficiency,
  and then composed with general OpenVM programs ..." / "their latency overhead starts at 1s for a single proof and drops to
  as low as 300ms for 32 proofs."

### G2. powdr autoprecompiles (APC) on OpenVM (measured by powdr labs, the APC authors; independent of the OpenVM team)

- https://www.powdr.org/blog/accelerating-ethereum-with-autoprecompiles (Sep 22, 2025). Setup, verbatim: "the newest version
  (based on OpenVM 1.3)" / "we report single-CPU proving time (using an Intel Xeon Gold 5412U), including recursion unless
  otherwise noted" / "All experiments are run on an Intel Xeon Gold 5412U with 256GB of RAM. Note that the reported times
  exclude witness generation". This is the old FRI-based v1 on CPU, not v2 / SWIRL / GPU.
  - "Autoprecompiles achieve a close to 4x reduction on average; the exact number depends on the basic block." (trace cells of a
    basic block)
  - U256 matrix multiplication ("we perform a matrix multiplication using 256-bit integers"): "Software | 34 | 636.84 | 1.00 |
    1.72", "Manual precompile | 22 | 369.45 | 1.72 | 1.00", "Autoprecompiles | 2 | 83.33 | 7.64 | 0.23" (columns: segments |
    proof time (s) | times faster than software | times slower than manual precompile).
  - Keccak, 25,000 hashes: software 866.00 s (49 segments); manual precompile 86.15 s; autoprecompiles 76.88 s.
  - Reth block 21882667 with OpenVM's precompiles kept: "0 | 6 | 341.19 | 1.00" ... "100 | 3 | 248.43 | 1.37" (with recursion);
    app proof only: "0 | 6 | 232.26 | 1.00" ... "1000 | 1 | 126.35 | 1.84", "2000 | 1 | 128.18 | 1.81".
    "beyond 100, the verifier becomes too large for OpenVM's recursion prover."
    "At this point, only 5% of the trace cells are still in RISC-V instruction chips; 62% are in one of OpenVM's precompiles, and
    33% are in autoprecompiles."
  - Reth with no manual precompiles: "Software | 103 | 4139.00 | 1.00 | 12.13", "Manual precompile | 6 | 341.19 | 12.13 | 1.00",
    "Autoprecompiles | 17 | 1577.35 | 2.62 | 4.62".
- https://www.powdr.org/blog/formally-verified-autoprecompiles (Jul 9, 2026): "Variable effectiveness | 4.092x | 4.082x",
  "Bus effectiveness | 3.480x | 2.922x", "Constraint effectiveness | 5.853x | 8.801x" (Rust | Lean implementation); "These
  numbers show the effectiveness averaged over the 100 hottest RISC-V basic blocks in runs of openvm-eth ... Variable
  effectiveness correlates most closely with end-to-end proving time."
- https://www.powdr.org/blog/powdr-openvm-autoprecompiles (May 21, 2025): Keccak: "Software | 49 | 1,380.65", "Manual precompile |
  4 | 112.95", "Autoprecompiles - June 5th | 3 | 106.5 | 12.96 | 0.94"; "run on CPU using a machine with Intel Xeon Gold 5412U".
- No APC measurement on OpenVM v2 (SWIRL, GPU) was found.

---

## H. Newer line that is not production: "OpenVM 2.1 Preview" / branch `develop-v2.x.0` (RV64)

Naming trap: the blog's "OpenVM 2.1 Preview" (29 Jul 2026, tag `v2.1.0-preview` = `538c5488130da56c8442d33445efe3c1fe5ea8b8`,
later tags `v2.x.0-preview.1` 2026-08-28 and `v2.x.0-preview.2` 2026-09-03) is a separate development line. The stable
`v2.1.0` release on `main` (4 Nov 2026) is still RV32IM and does not contain it. Evidence on main `df4e8c5c`: the ISA spec
and README name RV32IM only; `crates/toolchain/build/src/lib.rs` L23 `pub const RUSTC_TARGET: &str = "riscv32im-risc0-zkvm-elf";`;
a case-insensitive search for "rv64|riscv64" over *.rs, *.md, *.mdx, *.toml hits one file, a transpiler test comment about
the `riscv64-unknown-elf-gcc -march=rv32im` assembler. Not checked: whether the v2.1.0 prover on main shares any of the
preview line's prover-side speedups.

- Branch `develop-v2.x.0`, head `1af7cee7aceb695593ca4674e32582094395d0b6` (2026-10-16). README: "RISC-V support via RV64IM".
  `docs/vocs/docs/pages/specs/openvm/isa.mdx` on that branch: L37 "`pointer_max_bits` | The maximum number of bits in a cell
  pointer. | Configurable up to 32; fixed to 31 by the default RV64 configuration."; "The default RV64 register and user-memory
  address spaces use u16 cells. User memory contains `2^31` cells, or `2^32` guest bytes."; "Memory-bus blocks contain
  `BLOCK_FE_WIDTH = 4` cells ... one block contains 8 guest bytes"; "All load/store instructions always do block accesses of
  block size `8`, even for LOADB_RV64 and STOREB_RV64."; opcodes LOADD_RV64 / STORED_RV64 exist. Same proof system (SWIRL,
  BabyBear). (The same branch's rust-frontend.mdx L33 still says "OpenVM supports 512MB of guest memory": the two pages
  disagree.)
- blog.openvm.dev/2.1 (Jul 29, 2026): "This release adds 64-bit RISC-V support ... RV64IM_Zicclsm target" / "a new execution
  approach based on portable native recompilation" / "We also found that moving to a 64-bit word size reduced proving cost for
  the Ethereum workload".
- One-GPU CI result on that line: openvm-eth gh-pages
  `benchmarks-dispatch/refs/heads/develop-v2.x.0/reth-cb8120d612fcf5358287c2a9794d68f45b08502f-da16a45f...-34627058282.md`
  (commit `cb8120d6`, 2026-09-11; job log: "Runner details (g7e.2xlarge, on-demand, v2.12.6)"; page: "Instance Type:
  g7e.2xlarge", "**Peak GPU Memory (nvidia-smi):** 23.06 GB"). g7e.2xlarge = 1 x NVIDIA RTX PRO 6000 Blackwell Server Edition,
  96 GB (https://aws.amazon.com/ec2/instance-types/g7e/). Block 24,001,988, mode prove-evm, verbatim: "| Total |  53.30 |  6.87 |
  8.90 |", "| app_proof |  43.36 |  2.08 |  4.12 |", "| leaf |  4.15 |", "| internal_for_leaf |  1.14 |", "| internal_recursive.0 |
  0.40 |", "| internal_recursive.1 |  0.21 |", "| internal_recursive.2 |  0.09 |", "| root |  0.73 |", "| halo2_outer |  2.11 |",
  "| halo2_wrapper |  1.11 |", "`execute_preflight_insns` |  8,874,352.94 |  585,707,294 |  13,074,695 |  1", opcode counts
  "| app_proof | LOADD | 120,628,956 |", "| app_proof | ADDI | 102,433,040 |", "| app_proof | STORED | 98,403,369 |".
  derived: 585,707,294 RV64 instructions / 43.36 s = 13.5 M instructions/s app-only on one RTX PRO 6000 Blackwell; against
  v2.1.0 stable on the same block (1,069,994,821 RV32 instructions, 171.47 s, RTX PRO 4500 Blackwell) = about 4x less app time,
  with a different GPU, so not a like-for-like comparison.
- EthProofs listing (https://ethproofs.org/clusters/5fa7e737-534f-4dae-b8ce-aa47dc1ad968, fetched 20 Nov 2026; dashboard "by
  the Ethereum Foundation", times are submitted by the prover operator): "Axiom 16x5090 OpenVM 2.1 Preview by Axiom | 1:1
  multi-gpu cloud | revm | prover | reproducible | 3.2s" (avg time; the listing gives an average cost per proof beside it, which ethproofs computes from a rental price index and which was taken out here on 27 Nov 2026, `plan/DECISIONS.md`, D-014).

---

## Other statements worth keeping

- Execution is serial: distributed-proving.mdx "All modes of execution are inherently serial and performed on a CPU." CI rates
  at v2.1.0: metered execution 327.70 M instr/s (fibonacci) and 432.60 M instr/s (reth block 24,001,988); preflight execution
  61.68 and 38.11 M instr/s. For 10^12 instructions the metered pass alone is 10^12 / 4.3e8 = about 2,300 s (derived).
- docs/crates/metrics.md L23: "`main_cells_used` (counter): The total number of main trace cells used by all chips in the
  segment. This does not include cells needed to pad rows to power-of-two matrix heights."
- Formal verification: README "As of February 2026, the OpenVM RV32IM extension has been formally verified in Lean by
  Nethermind Research."

## Items not found

- RVV / any SIMD support: no statement either way; only RV32IM (production) and RV64IM_Zicclsm (preview) are named. Searched
  docs/, extensions/, crates/toolchain/ and README.
- Any statement about large read-only memory, read-only address spaces, or cheaper handling of constant data. Searched
  memory.mdx, isa.mdx, continuations.mdx, rust-frontend.mdx, config.rs.
- A "cycles per second" figure on H100 / H200 or any datacentre GPU other than the AWS RTX PRO 4500 / 6000 Blackwell CI
  runners; vendor posts use RTX 5090 only.
- An independent (non-vendor) GPU benchmark of OpenVM v2. EthProofs numbers are operator-submitted. powdr's numbers are for
  v1.3 on CPU.
- Per-block instruction counts for the 7,200-block real-time runs (only three single blocks in CI output).
- What exactly the single-GPU "19.4 MHz" CoreMark figure includes (app only, or aggregation too) beyond "end-to-end proving
  time of STARK proofs"; openvm-coremark README gives no result table.
- Unpadded total cells as an official metric at v2.1.0 ("cells_used metrics omitted because CUDA tracegen does not expose
  unpadded trace heights"); the totals in C4 are my sums of the published per-AIR tables.
- SWIRL whitepaper (openvm.dev/swirl.pdf) and whitepaper.pdf were not read; all proof-system facts are from repo docs and code.

---

## Addendum: derived figures used in the final report (all labelled derived; none is a measurement of the target workload)

1. Loop cost. One iteration "lb, lb, mul, add, addi, bne" = 36 + 36 + 31 + 36 + 36 + 26 = 201 main cells and
   18 + 18 + 19 + 20 + 20 + 11 = 106 bus interactions (C2). 10^12 iterations = 6 x 10^12 instructions = 2.01 x 10^14 main cells
   and 1.06 x 10^14 interactions, before padding, lookup tables and memory boundary rows.
2. Touched memory per segment. The boundary AIR has 2 rows per touched 8-byte leaf and every AIR is capped at 2^24 rows
   (default and maximum), so a segment can touch at most 2^23 leaves = 2^26 bytes = 64 MiB (8 MiB at the CI setting of 2^21).
   The metering over-counts by whole 512-byte pages (memory_ctx.rs), so the practical bound is lower for scattered access.
3. Single-GPU app-layer rates published by the project's CI at v2.1.0 on one NVIDIA RTX PRO 4500 Blackwell (E1):
   fibonacci 7.22 M instr/s (40.0 padded cells and 18.0 interactions per instruction); reth blocks 4.71, 5.85 and 6.24 M
   instr/s. The matmul loop has 33.5 cells and 17.7 interactions per instruction, close to fibonacci's mix.
   If the loop proved at fibonacci's rate: 6 x 10^12 / 7.22 x 10^6 = 8.3 x 10^5 s = 9.6 days of app proving on that one GPU;
   at the slowest reth rate 6 x 10^12 / 4.71 x 10^6 = 1.27 x 10^6 s = 14.7 days. Add roughly 9 to 12% for STARK aggregation (F)
   and the memory boundary rows (D), which the benchmarks above barely exercise. This assumes the workload could run at all,
   which it cannot as specified: 8 GB of weights do not fit in the 512 MB guest (A2).
4. Vendor single-GPU figure for comparison: 19.4 M instr/s CoreMark on one RTX 5090 (v2.0.0-beta.2, Apr 2026):
   6 x 10^12 / 1.94 x 10^7 = 3.1 x 10^5 s = 3.6 days. Different GPU, version and workload from item 3.
