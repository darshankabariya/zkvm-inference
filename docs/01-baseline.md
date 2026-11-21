# 01. Baseline: the forward pass as ordinary RISC-V code (design 1)

Computed 20 Nov 2026. Every derived number below is printed by `python3 -I model/model.py`. Grades are
defined in the README. No zkVM was run for this document.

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
  1,000 Airbender runs (2^30), and 176 or more Jolt proofs (2^31) with nothing to join them.
- SP1's prover network caps a request at 10^12 prover gas; the request is 1.1 x 10^13 to 3.5 x 10^13 (derived).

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

## Not verified, and limits

- No zkVM was run to produce these figures. Every rate is someone else's, and the Airbender, OpenVM, SP1 and
  ZisK rates behind the bold multiples are the projects' own. (SP1's executor was first run here on
  21 Nov 2026, for a toolchain spike that proved nothing: `05-open-questions.md`.)
- No rate exists on an H200 or, except Airbender's 2025 fibonacci figure, on an H100. No conversion between
  GPU types was applied.
- Airbender: the repository head is labelled "Airbender V2", ethproofs lists "Airbender v3 0.1.0" and the
  13 Oct 2026 post describes a GKR and WHIR system. Which code produces the 35 M cycles/s was not
  established; the column counts are from the repository head. An Ethereum Foundation run of Airbender v0.1.0
  (Dec 2025) took 249 s per block on an 8 x RTX 5090 host against 6 s self-reported on one RTX 5090 now; the
  versions differ and the two could not be reconciled from public data.
- OpenVM's 19.4 MHz is for 2.0 beta and the post does not say what it includes. SP1's ethproofs cluster runs
  6.3.1, not 6.10.0. RISC Zero has no published figure for 3.1.0.
- Instruction counts are static counts of compiler output. The packed kernel's offset bookkeeping and its
  8/3 storage are not costed.
- Not collected: Jolt's cost per cycle; published measurements of machine learning inside a zkVM to
  cross-check the instructions per MAC; ZisK's and RISC Zero's recursion overhead.
- What was re-checked by hand against the sources, and what was not, is listed in `06-sources.md`.
