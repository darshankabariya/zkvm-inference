# ZKsync Airbender: notes from primary sources (20 Nov 2026)

Extracted by hand. Repository `matter-labs/zksync-airbender`, default branch at
`0decdcdb515e3db01178bf20aac20c18ea6168e2` (4 Nov 2026, commit title "feat!: Airbender V2 (#587)").
File links: `https://github.com/matter-labs/zksync-airbender/blob/0decdcdb515e3db01178bf20aac20c18ea6168e2/<path>`.
Grades: asserted (the project's own statement), measured (read from source at the commit), derived.

## Design (`docs/philosophy_and_logic.md`, asserted)

- "Our RiscV 32I+M proving machine is composed of highly optimised DEEP STARK/FRI arguments,
  Lookup/RAM/Delegation arguments, AIR constraints for the RiscV cpu and precompiles (Blake2s/Blake3 and U256
  BigInt operations)".
- "All arithmetisation is performed over Mersenne31 field elements, except when security requires switching
  to the extension field".
- "All 32-bit registers are kept in RAM, relegating register access to the RAM argument".
- "RiscV bytecode to be executed is kept in a so called "ROM" which is physically accessed through a
  preprocessed Lookup table".
- "Maximum total RiscV cpu cycles executed in a single run of the proving machine are in the order of 2^30,
  chunked into batches of around 2^22 cycles".
- "All AIR constraints are kept at a maximum of degree 2 polynomials".
- Limits on programs: "No support of the bytecode in generic RAM"; "there is no support of mutable
  non-trivially (non-zero) initialized variables. So EFL `.data` section is expected to be empty."
- Calls to precompiles and to non-deterministic input "are performed exclusively through the CSRRW opcode,
  which is then converted to Delegation argument calls".

## Memory argument (`docs/subarguments_used.md`, asserted)

- "Memory argument is based on the permutation argument that uses read set and write set".
- Lazy initialisation and teardown: the prover lists the addresses it touches; "init timestamp and value are
  hardcoded to 0".
- "we model registers as a part of RAM argument"; "Timestamp is modeled as a pair of 19-bit integers ... that
  allows us to run up to 2^36 cycles without wrapping."
- The memory and delegation columns are committed first in a separate subtree so that all chunks can share
  the challenges: "This way we do ~5-10% redundant work for pre-commit, but keep excellect degree of
  parallelism".

## One circuit per opcode family (measured)

The repository has `circuit_defs/unrolled_circuits/<family>/`. Column counts from each family's
`verifier/src/generated/circuit_layout.rs`, in the order witness, memory, setup, stage 2, read with
`scripts/airbender_widths.py` and checked by eye for `mul_div_unsigned`:

| Family | Witness | Memory | Setup | Stage 2 | Trace length (log2) |
|---|---|---|---|---|---|
| `add_sub_lui_auipc_mop` | 31 | 26 | 12 | 72 | 24 |
| `jump_branch_slt` | 39 | 26 | 16 | 88 | 24 |
| `load_store_subword_only` | 50 | 30 | 16 | 88 | 24 |
| `load_store_word_only` | 31 | 30 | 16 | 80 | 24 |
| `mul_div` | 80 | 26 | 16 | 108 | 23 |
| `mul_div_unsigned` | 52 | 26 | 16 | 104 | 23 |
| `shift_binary_csr` | 51 | 28 | 16 | 84 | 24 |
| `inits_and_teardowns` | 25 | 36 | 1 | 92 | 24 |

Derived for the unrolled matmul kernel, counting witness + memory + stage 2 per row: byte load 168, mul 182
(unsigned family), add 129, branch 153; 766 cells per multiply-accumulate, 157 per row. Whether stage-2
widths are counted in base-field or extension-field elements was not checked.

## Security parameters of the FRI line

`ethereum/soundcalc`, `soundcalc/zkvms/airbender/airbender.toml` (generated from the Airbender repository,
"Created: 2026-02-24", commit `632d19b`) and `reports/airbender.md`: field M31^4, rate 0.5, trace length
2^24, 87 queries, 28 bits of query grinding; totals of 64 bits (unique-decoding regime) and 67 bits
(Johnson-bound regime) in the report's table. The configuration uses "worst-case" parameters across circuit
types, with `num_columns = 1224`.

## Published rates (asserted)

- Launch post "Introducing ZKsync Airbender", 24 Jun 2025 (read from a Wayback Machine snapshot of
  15 Jul 2025): "the fastest proofs on a single H100 (21.8 million cycles per second for base layer, 8.5
  million cycles per second end to end)"; benchmarks "using a standardized Fibonacci program"; "prove
  execution of an average Ethereum block in ~17 seconds using just a single H100 ... before recursion and ~35
  seconds end-to-end".
- Product page https://www.zksync.io/airbender (fetched 20 Nov 2026): "Airbender reaches 21.8 MHz on a single
  H100 GPU"; "Airbender proves 9,700,000 cycles/sec on a single RTX 4090"; minimum hardware "Any GPU with
  22GB RAM".
- "Introducing Airbender Prime", 13 Oct 2026, https://www.zksync.io/blog/introducing-airbender-prime :
  "hash-based STARKs combining GKR sumcheck, WHIR polynomial commitments and BLAKE2s hashing"; "one NVIDIA
  RTX PRO 6000 Blackwell proved 99% of 7,200 consecutive Ethereum mainnet blocks in under 10 seconds each,
  including witness preparation".
- ethproofs, cluster "Airbender v3 1x5090" (self-reported; recomputed in `crosscut-findings.md` and with
  `scripts/ethproofs_rates.py`): 35.1 M cycles per second over 1,196 blocks, marginal 53.5 M from a
  straight-line fit.

## Not established

- Which code line produces the ethproofs figures. The repository head is labelled V2, the leaderboard entry
  says "v3 0.1.0", and the October post describes a GKR and WHIR system rather than the DEEP-FRI design in the
  repository documents.
- Rows per touched address in `inits_and_teardowns`.
- Whether the cycle counts reported for Ethereum blocks include work done in delegation circuits.
