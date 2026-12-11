# 01. Baseline: the forward pass as ordinary RISC-V code (design 1)

Computed 20 Nov 2026. Every derived number in sections 1 to 4 is printed by `python3 -I model/model.py`.
Grades are defined in the README. No zkVM was run for those sections. Section 5, added on 22 Nov 2026,
sets one of their inputs, the instructions per multiply-accumulate, beside a run in SP1's executor.
Section 6, added on 23 Nov 2026 after milestone M6, sets the proving rates measured on a GPU for this
project's design 2 guest beside the published rates of section 3.4, and says what they do not measure; on
24 Nov 2026 it got the time to serve GPT-2 124M on the same model of card, and with it that model's
multiple.

## Short answer

On the inference-proofs yardstick a general-purpose RISC-V zkVM would sit between about **2 x 10^7 and 10^9
times serving cost** for Llama 3.1 8B (derived). Four of the five zkVMs with a GPU prover land between about
2 x 10^7 and 2 x 10^8, depending on the kernel and on which published rate is used; RISC Zero lands near 10^9;
Jolt cannot be placed because it has no CUDA prover. The lowest figure rests on a self-reported rate
(Airbender, 2.5 x 10^7). The lowest figure that rests on a third party's measurement is 8 x 10^7 (ZisK, a
late-2025 version, with a hand-packed kernel).

These are estimates for a workload none of these systems was built for. They say what a naive use of a zkVM
would cost, not how good any zkVM is at its own job.

The widely quoted "million-fold" overhead has another baseline. Succinct's post of 25 Jun 2026 quotes Justin
Thaler: proving "can cost ten thousand to a million times more than simply performing it", that is, more than
running the same program natively. Against batched GPU serving there is a second factor: running the forward
pass as a scalar instruction stream is about 2 x 10^5 times dearer than serving it, before any proof
(section 4.3).

## 1. Yardstick

Defined in `00-question.md`. For Llama 3.1 8B: b = 512 / 11,876 = 0.04311 GPU-seconds per served reply
(derived from the benchmark's measured serving rate). So

    multiple = (GPU-seconds to prove the whole 1,024-position request) / 0.04311

Llama 3.1 8B is Meta's model, released under Meta's Llama 3.1 Community License Agreement; `scripts/m30-setup.sh`
downloads it from Meta's repository, and whoever runs that script is bound by it.

## 2. Operation and cycle model

### 2.1 Operations

Shape from the public config (`unsloth/Meta-Llama-3.1-8B-Instruct`, revision `a2856192`): hidden 4096, MLP
14,336, 32 heads, 8 key-value heads, head dimension 128, 32 layers, vocabulary 128,256, untied output head.
The model is taken in int8: int8 weights times int8 activations with exact int32 accumulation. All counts are
derived.

| Quantity | Count |
|---|---|
| Weight MACs per token and layer (q 16.8M, k 4.2M, v 4.2M, o 16.8M, gate, up, down 58.7M each) | 218,103,808 |
| Check: 32 x 218,103,808 + 2 x 128,256 x 4096 + 65 x 4096 | 8,030,261,248, the published parameter count |
| Weight MACs, one layer, 1,024 tokens | 2.233 x 10^11 |
| Attention MACs, one layer (scores and value sum over 524,800 causal pairs, 32 heads, 128 dims) | 4.30 x 10^9 (1.89 %) |
| **MACs, one layer, 1,024 tokens** | **2.276 x 10^11** |
| Values that are not a matmul inner loop, one layer (norms, requantise, rotary, exp, SiLU, residual adds) | 1.70 x 10^8, one per 1,340 MACs |
| Weight bytes read per token and layer | 218,103,808 |
| **MACs, whole request** (32 layers, output head at the 512 checked positions) | **7.553 x 10^12** |
| Serving rate implied by b | 1.75 x 10^14 MACs/s per H200, 5.7 x 10^-15 s per MAC |

Loads and stores: the inner loop reads one weight byte and one activation byte per MAC and stores once per
output element. The proof is made after the reply is known, so all 1,024 positions can be processed as one
batch with a causal mask, and the loop order over tokens and weights is the guest author's choice (it matters
in section 3.3).

### 2.2 Instructions per MAC

Measured as a static count of the hot loop in rustc 1.99.0 output, opt-level 3, for
`riscv32im-unknown-none-elf` and `riscv64imac-unknown-none-elf`. Source and assembly are in `model/kernels/`.
This is not an executed trace.

| Kernel | Instructions per MAC | Mix per MAC | Works on |
|---|---|---|---|
| Plain loop, as compiled | 7.000 | 2 `lb`, 1 `mul`, 1 `add`, 2 `addi`, 1 `bne` | 32 and 64 bit |
| Hand-unrolled by 8 | 4.875 | 2 `lb`, 1 `mul`, 1 `add`, 0.625 `addi`, 0.25 branch | 32 and 64 bit |
| Packed, three offset bytes per 64-bit word | 1.625 | 0.67 `ld`, 0.33 `mul`, 0.33 `add`, 0.29 other | 64 bit only |

The packed kernel puts three bytes at bit offsets 0, 21 and 42 and the activation word in reverse, so one
64-bit `mul` yields three products; it adds 8 words, then shifts and masks. It is tested against the plain
loop on the host, including the all-127 worst case. It stores weights at 8/3 bytes each. A 32-bit word has no
equivalent: two offset bytes overflow the middle field by one bit.

None of the six zkVMs documents or decodes the RISC-V vector extension (section 3.1), so there is no "with
vector instructions" column.

### 2.3 Cycles (derived)

| Kernel | One layer, 1,024 tokens | Whole request | Share that is not matmul |
|---|---|---|---|
| Plain | 1.600 x 10^12 | 5.309 x 10^13 | 0.4 % |
| Unrolled | 1.117 x 10^12 | 3.704 x 10^13 | 0.6 % |
| Packed | 3.767 x 10^11 | 1.249 x 10^13 | 1.8 % |

The non-matmul share assumes 40 instructions per value. That is an assumption, not a count. At 10 or 100 the
totals move by under 3 %.

## 3. Per-zkVM cost table

Versions read: SP1 6.10.0 at `0cd151a` (19 Nov 2026); OpenVM 2.1.0 at `df4e8c5c` (13 Nov 2026); RISC Zero
3.1.0 at `5e1be36` (12 Nov 2026); ZisK 1.4.0-alpha at `8fb64a9` (11 Nov 2026); ZKsync Airbender at `0decdcd`
(4 Nov 2026); Jolt at `fe1cc67` (19 Nov 2026). Quotes and file references: `research/evidence/`.

### 3.1 Design facts (read from source, or asserted by the project's documents where marked)

| | ISA; vector extension | Guest memory | Unit of proof | Field; proof system; hash | Security statement (asserted) |
|---|---|---|---|---|---|
| SP1 | RV64IM; none | 48-bit addresses, default heap 2^37 bytes; the executor stops at 24 GiB of host RAM by default | shard cut at 402,653,184 trace cells or 2^22 rows in one table | KoalaBear, degree-4 extension; multilinear tables, sumcheck, LogUp-GKR, jagged commitment over BaseFold; Poseidon2; rate 1/4 | 100-bit target, "does not rely on proximity gap conjectures" |
| OpenVM | RV32IM; none found | "512MB of guest memory" | segment ends at 2^24 rows in any table or 15 GiB of prover memory | BabyBear, degree-4 extension; multi-table AIR, LogUp through GKR, sumcheck, WHIR; Poseidon2; rate 1/2 | "100 bits of provable security" |
| RISC Zero | RV32IM; the decoder traps on anything else | about 3 GB of user memory | segment 2^20 rows by default, 2^24 at most | BabyBear, degree-4 extension; one AIR table, DEEP-ALI and FRI, 50 queries; Poseidon2; rate 1/4 | 96 to 97 bits, conjectured |
| ZisK | RV64IMA; none | RAM 512 MB, input under 2 GB, ROM 128 MB | 2^24 steps per Main segment; at most 2^36 steps per execution | Goldilocks, cubic extension; multi-table STARK, FRI; BLAKE3 by default; blowup 2 | 128-bit target, Johnson-bound regime |
| Airbender | RV32I+M; none | 32-bit addresses; program data only in ROM | about 2^22 cycles per chunk; "up to 2^30 CPU cycles in a single proving run" | Mersenne31, degree-4 extension. Repository: degree-2 AIR, DEEP-FRI, Blake2s, rate 1/2. The post of 13 Oct 2026 describes "GKR sumcheck, WHIR polynomial commitments and BLAKE2s hashing" | repository line: 64 to 67 proven bits in the soundness-calculator entry of 24 Feb 2026 |
| Jolt | RV64IMAC; none | 64-bit addresses; RAM checked per 8-byte cell | one proof, no continuations; the shipped configuration covers 2^31 cycles | sumcheck with Twist and Shout lookups; Dory (curve) or Akita (lattice) commitments | "in alpha and is not suitable for production use" |

What this means for the workload:

- The 8 GB model fits in one guest only in SP1 and Jolt, and there only by address space. Everywhere else the
  proof must be cut at least per layer (218 MB of weights), with the activations hashed across the cut.
- One layer is 3.8 x 10^11 to 1.1 x 10^12 cycles. That is 6 to 17 ZisK executions (2^36 steps each), about
  1,000 Airbender runs (2^30), and 176 or more Jolt proofs (2^31) with nothing to join them (all three counts
  derived from each system's own limit; estimates for a workload none of them was built for).
- SP1's prover network caps a request at 10^12 prover gas (its FAQ, fetched 20 Nov 2026;
  `../research/evidence/sp1-findings.md`, E1); the request is 1.1 x 10^13 to 3.5 x 10^13 (derived).

### 3.2 Trace cells per cycle for this instruction mix

| | Cells per row (source) | Cells per MAC, unrolled kernel (derived) | Per-row cost against the project's own benchmark rows |
|---|---|---|---|
| SP1 | byte load 47, 64-bit load 39, mul 82, add 33, addi 30, branch 45 main columns; lookups add no committed columns (`rv64im_costs.json`, measured) | 239.4 (49.1 per row); packed 76.8 | 0.88 to 0.95 prover gas per row; the docs calibrate gas to "a similar magnitude to RISC-V cycle count" |
| OpenVM | byte load 36, mul 31, add and addi 36, branch 26 main columns, 17 to 20 bus interactions per row, no committed lookup columns (counted from the column structs; see the evidence file) | 168.0 (34.5 per row) | the project's fibonacci run is 40.0 padded cells per instruction |
| RISC Zero | 315 on every row: 1 code, 211 data, 103 accumulator (`defs.rs.inc`, measured); one row per instruction | 1,536 | identical by construction |
| ZisK | cost units over all committed stages: Main 62 per step, plus mul 97, add 21, compare 55, shift or sign-extend 55, aligned read 11, byte read 25 more (`ziskemu-op-costs.md`, asserted) | 647 units (133 per step); packed 171 (105 per step) | not known |
| Airbender | one circuit per opcode family, witness + memory + stage-2 columns: add 129, branch 153, byte load 168, word load 141, mul 182 (generated layouts at `0decdcd`, measured) | 766 (157 per row) | an add-and-branch loop is 129 to 153 per row |
| Jolt | no trace columns; cost per cycle not collected | | |

The units differ (main columns only for SP1 and OpenVM, all stages for ZisK and Airbender), so cells are
comparable down a column, not across rows.

Where the 239 cells go in SP1, the one prover whose column structs were read field by field (derived; the
totals match the project's cost file): register access 98.6 (41 %), the 64-by-64-bit byte-limb multiplier
that proves an 8-by-8-bit product 54.0 (23 %), data-memory access and byte selection 44.0 (18 %), clock and
program counter 29.2 (12 %), results and comparisons 13.5 (6 %).

### 3.3 Memory checking

| | Scheme | Cost inside each row | Cost per shard or segment for memory first touched there |
|---|---|---|---|
| SP1 | timestamps on a LogUp bus inside a shard; elliptic-curve multiset hash across shards | 9 columns per memory access, 6 per register access | 502 cells per distinct 8-byte word (62.75 per weight byte) |
| OpenVM | timestamps on a LogUp bus; Merkle boundary at segment ends | 3 columns and 4 interactions per access | 708 cells per touched 8-byte leaf (88.5 per byte; derived in the evidence file) |
| RISC Zero | LogUp-style argument inside a segment; Merkle paging across segments | inside the 315 columns | 322 rows per 1 KiB page plus 13 per new tree node: 0.327 rows per byte |
| ZisK | one table sorted by address and step, permutation bus; byte reads go through an alignment table | 11 units per aligned read, 36 per byte read | none per row (continuation values only) |
| Airbender | read-set and write-set permutation with timestamps; registers live in RAM; global across chunks | 26 to 30 memory columns per row | init and teardown rows in their own circuit (153 columns per row), once per touched address per run; rows per address not checked |
| Jolt | Twist, per 8-byte cell | not collected | none (one proof) |

Effect on the kernel (derived). If the loop sweeps the weights once per token, every shard sees fresh weights
and pays the boundary cost on each: +26 % for SP1's unrolled kernel, +218 % for its packed kernel (three
weights per word), +53 % for OpenVM, +6.7 % for RISC Zero. A loop blocked over tokens and weight rows, so that
a shard reuses what it touched, should bring this to roughly 3 to 12 % for SP1 (an estimate from the shard
size, not verified). The multiples in section 4 assume the blocked order and do not add this term.

### 3.4 Published prover throughput on one GPU

| zkVM | Rate (cycles/s per GPU) | GPU and workload | Includes recursion | Date | Grade |
|---|---|---|---|---|---|
| Airbender | 35.1 M (marginal 53.5 M from a straight-line fit) | 1 RTX 5090, Ethereum blocks, listed as "v3 0.1.0" | yes, and witness | 20 Nov 2026 | asserted (self-reported to ethproofs; recomputed here from two samples of proofs) |
| Airbender | 21.8 M base layer, 8.5 M end to end | 1 H100, fibonacci | both given | 24 Jun 2025 | asserted |
| OpenVM | 19.4 M | 1 RTX 5090, CoreMark, 2.0 beta | not stated | 15 Apr 2026 | asserted |
| OpenVM | 7.22 M (fibonacci, app proof), 5.68 M (Ethereum block 24,001,988 to one STARK) | 1 RTX PRO 4500 Blackwell, v2.1.0 | second figure yes; aggregation adds 9.8 % | 4 Nov 2026 | asserted, with public CI logs |
| SP1 | 7.83 M (marginal 10.6 M) | 2 RTX 5090, Ethereum blocks, 6.3.1 | yes | 20 Nov 2026 | asserted (ethproofs) |
| SP1 | 6.73 M | 1 RTX 4090, Ethereum block, core proof only | no | Jul 2026 | asserted (maintainer's pull request 2871) |
| SP1 | "~2 million PGU/s ... per GPU node" for RTX 4090 and 5090 | cluster, compressed proofs; version not stated | yes | page undated, example log Sep 2025 | asserted |
| SP1 5.2.3 (previous generation) | 2.37 M | 1 L40S, 516 worst-case Ethereum blocks | yes | Dec 2025 | measured (Ethereum Foundation run; recomputed here) |
| ZisK | 6.72 M (marginal 15.8 M) | 2 RTX 5090, Ethereum blocks, 1.4.0-alpha | yes | 20 Nov 2026 | asserted (ethproofs) |
| ZisK 0.14.0 | 3.60 M | 1 L40S, 445 worst-case blocks | yes | Dec 2025 | measured (Ethereum Foundation run; recomputed here) |
| RISC Zero 3.0.4 | 1.15 M | per GPU in an 8 x RTX 5090 host, 477 worst-case blocks | yes | Dec 2025 | measured (Ethereum Foundation run; recomputed here) |
| RISC Zero 3.0.1 | 0.90 M | 1 L40S | yes | Aug to Sep 2025 | measured (Ethereum Foundation run) |
| Jolt | no GPU figure. CPU: "500 kHz ... on a MacBook M4 Max, and 1.5 MHz ... on an AMD Threadripper Pro 7975"; 640,000,770 rows in 242.5 s on 24 cores of an EPYC 9354P | no CUDA code in the tree | one proof | Nov 2026 | asserted |

Recursion overhead where it is published: OpenVM 9.8 % (CI log); Airbender 21.8 against 8.5, a factor of
2.6 (2025 post); SP1 about 44 to 63 % more trace cells per core shard (arithmetic on its constants, not a
timing); RISC Zero and ZisK not found.

Precompile mechanism, one line each: SP1, a syscall plus a dedicated table, compiled into the machine, so it
changes the verifying key; OpenVM, an extension is a guest macro, a transpiler rule and a chip, with no fork;
RISC Zero, ecall accelerators (SHA, Poseidon, big integers); ZisK, a CSR write to a dedicated state machine;
Airbender, "delegation" circuits reached through a CSR write (Blake2s, big integers); Jolt, "inlines". None
has a vector or matrix operation today (checked for SP1 and OpenVM; not checked for the others).

## 4. The multiple and where it goes

### 4.1 Multiples (all derived: cycles from section 2.3 over the rate in section 3.4, over b)

| zkVM | Kernel | Rate used | GPU-hours, one layer | GPU-days, request | Multiple | Range over the other published rates |
|---|---|---|---|---|---|---|
| Airbender | unrolled | 35.1 M, 1 RTX 5090 (asserted) | 8.8 | 12.2 | **2.5 x 10^7** | 1.6 x 10^7 to 1.0 x 10^8 |
| SP1 6.x | packed | 7.83 M per RTX 5090 (asserted) | 13.4 | 18.5 | **3.7 x 10^7** | 2.7 x 10^7 to 4.3 x 10^7; unrolled 8 x 10^7 to 1.3 x 10^8 |
| ZisK | packed | 6.72 M per RTX 5090 (asserted) | 15.6 | 21.5 | **4.3 x 10^7** | 1.8 x 10^7 to 8.0 x 10^7; unrolled 5 x 10^7 to 2.4 x 10^8 |
| OpenVM 2.x | unrolled | 19.4 M, 1 RTX 5090 (asserted) | 16.0 | 22.1 | **4.4 x 10^7** | to 1.5 x 10^8 on the logged CI rate (smaller GPU) |
| RISC Zero 3.x | unrolled | 1.15 M per RTX 5090 (measured, third party) | 269 | 372 | **7.5 x 10^8** | to 9.5 x 10^8 |
| Jolt | | none | | | not expressible | no CUDA prover; one proof holds 2^31 rows |

Worked example, Airbender: 3.704 x 10^13 cycles / 35.1 x 10^6 per second = 1.055 x 10^6 GPU-seconds;
1.055 x 10^6 / 0.04311 = 2.45 x 10^7.

Read these as order of magnitude. The rates were measured on Ethereum blocks, CoreMark or fibonacci, not on
int8 matmul. For SP1, OpenVM and RISC Zero the kernel's rows cost about what the benchmark's rows cost
(section 3.2), so the carry-over is good to tens of per cent. For Airbender and ZisK that is not shown.

### 4.2 The multiple as three factors (SP1, unrolled kernel, 1.10 x 10^8)

| Factor | Value | Share of the log | Hypothesis |
|---|---|---|---|
| Instructions per MAC | 4.875 | 8.6 % | (a) |
| Trace cells per instruction | 49.1 | 21.0 % | (b) and (d), split below |
| GPU time to commit and prove one cell, over the time to serve one MAC: 2.6 x 10^-9 s / 5.7 x 10^-15 s | 4.6 x 10^5 | 70.4 % | (c), with (e) inside it |

Product 4.875 x 49.1 x 4.6 x 10^5 = 1.09 x 10^8. The seconds per cell are derived as 1 / (7.83 x 10^6 cycles/s
x 49.1 cells per cycle).

Verdict on each hypothesis of `00-question.md`:

- **(a) Instruction overhead: confirmed in size, small in effect.** 7 instructions per MAC as compiled, 4.9
  unrolled, 1.6 packed: 0.2 to 0.85 of about 7.4 to 9 decades.
- **(b) Memory checking: the largest class of cells, but under half a decade.** Register and data-memory
  access are 59 % of SP1's cells for this loop. The per-shard boundary adds 3 to 12 % with a blocked loop and
  26 to 218 % without.
- **(c) Commitment cost per cell: where the decades are.** About 2.6 ns of GPU time per committed cell end to
  end, against 5.7 fs to serve a MAC.
- **(d) Width mismatch: real, about a tenth of a decade.** 23 % of SP1's cells are a 128-bit byte-limb
  multiplier proving an 8-by-8-bit product. RISC Zero shows none (every row is 315 wide whatever it does).
- **(e) Recursion: 1.1 to 2.6 times.**
- **(f) No reuse across tokens: not a factor against serving,** which also pays per MAC. It is the gap to the
  hand-built provers: a zkVM pays for 218 million MACs per token and layer, they pay for about 10^5 values
  (1,340 MACs per value on this document's count). The stele project's RFC-0001 names this factor as its
  reason for choosing a sumcheck core over a trace or a zkVM: "per-byte cost, no intermediate commitments".
  The numbers here agree with that argument for design 1.

### 4.3 The same multiple as two factors (OpenVM's own figures, both asserted)

- Executing the guest without proving: 3.704 x 10^13 instructions at the stated 3.8 x 10^9 per second is 9,748
  CPU-seconds, **2.3 x 10^5 times the served reply**.
- Proving over executing: 3.8 x 10^9 / 19.4 x 10^6 = **196**.
- Product: 4.4 x 10^7, the OpenVM row above. The first factor is CPU time and the second GPU time, so this is
  a way to read the number, not a second derivation.

Most of the gap is therefore not proof overhead. A zkVM proves a scalar instruction stream, and a scalar
instruction stream is five decades dearer than tensor-core serving before the first hash. Design 2
(`02-designs.md`) attacks exactly this: it removes most of the instructions rather than making each cheaper.

## 5. Cross-check of the instructions per MAC against a run (milestone M2)

Added 22 Nov 2026. Section 2.2 counts the instructions of three int8 kernels in compiler output. Milestone
M2 of the build ran a real forward pass as ordinary code inside SP1's executor: the integer GPT-2 124M of
`../specs/SPEC-0003-integer-gpt2.md`, on a request of 16 prompt and 16 reply tokens, with SP1 6.10.0 on a
laptop. Nothing was proved. Commands and output: `../research/runs/M2-exit-test.md`; every figure below is
printed by `python3 -I model/m2_guest.py`. This is a measurement of this project's guest program, not a
benchmark of SP1.

| | Instructions per MAC | What it is |
|---|---|---|
| Plain loop of section 2.2 | 7.000 | static count of the inner loop; int8 x int8 |
| Hand-unrolled by 8, section 2.2 | 4.875 | static count; int8 x int8 |
| Packed, section 2.2 | 1.625 | static count; int8 x int8, 64-bit words |
| The guest, products of an int8 matrix with activations | 7.010 | executed cycles of every such product call over its multiply-adds (derived from measured cycles and derived counts) |
| The guest, all seven kinds of matrix product | 7.021 | the same over all products; the two attention products take 10.209 and 10.950 |
| The guest, the whole run | 7.219 | every executed instruction over the multiply-adds: with the hash of the weights, loading them, and everything that is not a product |

The run had 24,147,804,228 cycles (measured) for 3,345,199,104 multiply-adds (derived from the dimensions),
of which 23,485,833,589 cycles, 97.26 %, were inside the matrix products (measured with SP1's cycle
tracker; the share is derived).

The 7.010 agrees with the plain loop's 7.000 because it is the same loop. The compiler did not unroll it,
and the executed opcodes per multiply-add of the whole run are 0.997 `lb`, 1.008 `lw`, 1.002 `mul`,
1.014 `add`, 2.025 `addi` and 1.002 `bne` (derived from the measured opcode counts). The loop itself can
be read in the guest's disassembly: `python3 -I model/guest_loops.py` prints it as 7 instructions,
`lb, lw, mul, add, addi, addi, bne` (a static count; recorded for the guest of milestone M3, whose mode
plain is this loop, in `../research/runs/M3-exit-test.md`, section 4. At milestone M2 the loop was read
in the disassembly without a recorded command). The 0.010 on top is the work
per row of a matrix and per call. The two figures still do not measure the same thing:

- **Operands.** Section 2.2 multiplies two int8 values, read with two `lb`. In the integer GPT-2 the
  weight is an int8 and the activation has up to 14 bits (12 for one of the five matrices) and is held in
  a 32-bit word, read with `lw`. In SP1's cost table that does not make the loop dearer: a 32-bit load
  is 44 columns and a byte load 47, and the guest's loop comes to 311 main-trace cells per multiply-add
  against 317 for the plain int8 loop (derived from SP1's table at commit `d83ed91`). Other provers were
  not looked at for this.
- **What is counted.** Section 2.2 counts the inner loop of a kernel compiled on its own. The run counts
  every executed instruction of the product calls.
- **Compiler and target.** Section 2.2 is rustc 1.99.0 for `riscv64imac-unknown-none-elf`; the guest is
  built by the Succinct toolchain, rustc 1.96.0-dev, for `riscv64im-succinct-zkvm-elf`.

So the cross-check covers the top of the range in section 2.2 and nothing below it:

- The **unrolled** kernel, 4.875, was not built into the guest. Nothing measured says whether a
  hand-unrolled loop with these operands reaches it.
- The **packed** kernel, 1.625, does not carry over as written. It keeps sums of offset products in
  21-bit fields, and one offset product of an int8 weight and a 14-bit activation can reach 8,355,330,
  above the 2,097,152 a field holds (derived). Whether another packed layout exists for these operands was
  not looked into (`05-open-questions.md`, Q6).

For the multiples of section 4 this changes nothing: they are for Llama 3.1 8B in int8, and stay
estimates. What it changes is the first-build sizing of GPT-2 in `02-designs.md`, which took the unrolled
kernel: the run projects to 1.52 times that estimate.

## 6. Proving times measured on a GPU (milestones M5 and M6)

Added 23 Nov 2026. Sections 1 to 4 price design 1 for Llama 3.1 8B from published rates; nothing of design 1
was proved. What the build measured on a GPU is the proving time of design 2, the checked guest of
`02-designs.md`, for the integer GPT-2 124M, with SP1 6.10.0's CUDA prover on one rented NVIDIA L40S: two short
requests at part B of milestone M5 (22 Nov 2026) and the full request of 512 + 512 tokens at milestone M6
(23 Nov 2026), one compressed proof each. Commands and logs: `../research/runs/M5-exit-test.md`, part B, and
`../research/runs/M6-exit-test.md`. Every figure of the table below and the ratios after it are printed by
`python3 -I model/m5_proof.py --m6`, the first two rows also by `python3 -I model/m5_proof.py`; the published
rates in the list are those of section 3.4. These are measurements of this project's programs, not
a benchmark of SP1 or of the card, and no security claim is made.

| Request | Cycles in SP1's executor (milestone M3) | Proving | Rate, recursion to one compressed proof included |
|---|---|---|---|
| 16 + 16 tokens | 3,260,186,740 | 1048.124 s | 3,110,497 cycles per second |
| 64 + 64 tokens | 4,536,845,609 | 1441.584 s | 3,147,125 cycles per second |
| 512 + 512 tokens | 22,108,731,834 | 6358.076 s | 3,477,268 cycles per second |

Grades: cycles and proving times measured, one run each; rates derived. The full request took 0.895 and 0.905
times what the rates of the two short proofs project for it by cycles (derived).

What this does and does not change here:

- **The rows of section 3.4 and the multiples of section 4 stay as they are.** The rates above are of
  another program than any row there, and none of the SP1 rows is for this release on this card: 7.83 M per
  RTX 5090 is SP1 6.3.1 on Ethereum blocks (asserted), and 2.37 M on one L40S is SP1 5.2.3 on worst-case
  Ethereum blocks (measured by a third party). Putting the rates above in their place would compare unlike
  workloads.
- **Hypothesis (e), recursion.** The times include recursion to one constant-size proof. The stages inside
  proving were not timed separately, so the factor of 1.1 to 2.6 of section 4.2 is not checked by them.
- **Hypothesis (c), the cost per committed cell.** The GPU was not busy all the time: in the proof of the
  full request `nvidia-smi` gave 0 % utilisation in 317 of 1241 samples and 45.4 % on average (samples
  measured, average derived). So the rate is one of the machine, GPU and host together, and what limited it
  was not measured; it is not a figure of the card's cost per cell.
- **The yardstick.** For GPT-2 124M the proving side of the multiple of section 1 is measured once:
  6358.076 s of one L40S for the request of 512 + 512 tokens. The serving side was measured afterwards, on
  23 Nov 2026, on the same model of card (below).

**The multiple for GPT-2 124M** (added 24 Nov 2026). The float GPT-2 124M of OpenAI's release, in bfloat16,
was served with vLLM 0.11.0 on a rented machine with one NVIDIA L40S: random prompts, greedy replies of a fixed
length, every request handed to the engine at once, three timed runs at each of two levels of concurrency
(`../research/runs/serving-time.md`). Every figure of the table is printed by `python3 -I model/serving.py`.

| Request | GPU-seconds per served reply, at full load (b) | Reply tokens served per second | Proving, above | Multiple, proving over b |
|---|---|---|---|---|
| 16 + 16 tokens | 4.1684 x 10^-4 | 38,384 | 1048.124 s | 2.51 x 10^6 |
| 64 + 64 tokens | 1.4106 x 10^-3 | 45,369 | 1441.584 s | 1.02 x 10^6 |
| 512 + 512 tokens | 3.0962 x 10^-2 | 16,536 | 6358.076 s | **2.05 x 10^5** |

Grades: serving wall times measured, three runs at the faster of the two levels; b, tokens per second and
multiples derived; proving measured, one proof each. Over all six serving runs of both levels the multiples
are 2.51 x 10^6, 9.69 x 10^5 and 2.04 x 10^5 (derived).

**With the program of milestone M7** (added 24 Nov 2026). Milestone M8 proved the cheaper program of M7 on a
machine with the same hardware, once on 16 + 16 and once on 512 + 512 tokens
(`../research/runs/M8-exit-test.md`): 893.255 s and 4673.533 s of proving (measured), 0.852 and 0.735 times the
proofs above (derived, `python3 -I model/m5_proof.py --m8`), and multiples of 2.14 x 10^6 and **1.51 x 10^5**
against the same serving times (derived, `python3 -I model/serving.py --proofs research/runs/M8-exit-test.md`).
The GPU was at 0 % in 222 of 915 samples of the full request, against 317 of 1241 above, and SP1's own lines,
which M8 logged, do not divide the proving into stages at their level (info): hypotheses (c) and (e) stay as
they were. Milestone M9 proved the same program on another rented machine with one L40S and SP1's settings changed:
the full request in 2484.701 s of proving and a multiple of 8.02 x 10^4 (measured and derived, one proof;
`../research/runs/M9-exit-test.md`, which also says what the GPU waited for as far as SP1's lines at level debug show
it).

What this multiple is:

- **One L40S over one L40S.** Section 1's b is of Llama 3.1 8B on an H200, which serves 11,876 reply tokens
  per second (measured by the benchmark); GPT-2 124M was served here at 16,536 on an L40S. No conversion
  between the cards is applied, so 2.05 x 10^5 is not the figure the benchmark would give.
- **Another arithmetic on each side**: the float model was served, the integer model of
  `../specs/SPEC-0003-integer-gpt2.md` was proved. Same architecture and size.
- **The proving time is SP1's prover alone**; the yardstick's m counts generation in, which here was done
  before the proof.
- **Serving was not tuned**: vLLM's defaults apart from the settings of the record, and the GPU at 90 %
  utilisation or more in 4 of 1,335 samples taken while a model was loaded (samples measured, count derived). A busier card would
  lower b and raise the multiple.
- **Against section 4**: this is design 2, not design 1, on another model, so it is no check of the bold
  figures there. For scale only, the bold design 1 multiples of section 4.1 for Llama 3.1 8B are
  2.5 x 10^7 to 7.5 x 10^8.

## Not verified, and limits

- No zkVM was run to produce the figures of sections 1 to 4. Every rate is someone else's, and the
  Airbender, OpenVM, SP1 and ZisK rates behind the bold multiples are the projects' own. (SP1's executor
  was first run here on 21 Nov 2026, for a toolchain spike that proved nothing, and on 22 Nov 2026 for
  the cross-check of section 5: `05-open-questions.md`.) Section 6 reports
  this project's own proofs, of design 2 on GPT-2 124M; nothing of design 1 was proved.
- No rate exists on an H200 or, except Airbender's 2025 fibonacci figure, on an H100. No conversion between
  GPU types was applied.
- Airbender: the repository head is labelled "Airbender V2", ethproofs lists "Airbender v3 0.1.0" and the
  13 Oct 2026 post describes a GKR and WHIR system. Which code produces the 35 M cycles/s was not
  established; the column counts are from the repository head. An Ethereum Foundation run of Airbender v0.1.0
  (Dec 2025) took 249 s per block on an 8 x RTX 5090 host against 6 s self-reported on one RTX 5090 now; the
  versions differ and the two could not be reconciled from public data.
- OpenVM's 19.4 MHz is for 2.0 beta and the post does not say what it includes. SP1's ethproofs cluster runs
  6.3.1, not 6.10.0. RISC Zero has no published figure for 3.1.0.
- Instruction counts are static counts of compiler output. One of them, the plain loop's, has an executed
  counterpart in section 5, with wider operands. The packed kernel's offset bookkeeping and its 8/3
  storage are not costed.
- Not collected: Jolt's cost per cycle; published measurements by others of machine learning inside a
  zkVM to cross-check the instructions per MAC (section 5 is this project's own run); ZisK's and RISC
  Zero's recursion overhead.
- What was re-checked by hand against the sources, and what was not, is listed in `06-sources.md`.
