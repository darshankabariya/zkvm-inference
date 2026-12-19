# Record of milestone M39 on the laptop: the witness of Llama 3's form made by the card's table

**State, 19 Dec 2026: done on the laptop, with the host's build of the card's passes. Nothing was run on a card.**
Milestone M39 lets the card's table (`crates/tensor-card`) make the witness of Llama 3's form of the rotated template, a
block at a time, as milestone M36's makes GPT-2's, with its products by int8 products of operands cut into pieces of 7
bits (cuBLAS's on a card, a loop on the host). With it the memory of M38 holds Llama's blocks as it holds GPT-2's: every
block (`CARD_MEMORY=all`), or N of them and each other block made again by the card where a pass reads it
(`CARD_MEMORY=N`). Gemma 3's form keeps the CPUs' witness. The guest program is M37's, unchanged, and so are `R` and
every proof's bytes ([`../../docs/07-stage4-build-b.md`](../../docs/07-stage4-build-b.md), section 21).

This record is of `scripts/m39-laptop.sh`, run once on the laptop on 19 Dec 2026: the bound of the int8 products' sums
(`model/m39_int8.py`), `crates/tensor-card`'s tests of the new code on the host's table, each test file timed, with
Llama 3.2 1B's request of 16 + 16 tokens among them, and the census of the card's memory by form for Llama 3's form
with the card's witness (`tensor model-memory-form`). It was run at commit `e25fc1d` with this milestone's changes,
before they were moved onto `main`'s commit `e06bc31`, whose one change since `e25fc1d` (`2f70955`, M38's record on an
H200) touches no file the run reads. Other runs shared the laptop for parts of it: its times are not the laptop's
alone, and no other figure of it depends on time. `model/m39_census.py` and `model/m39_plan.py` read it.

0 GPU-hours. Llama 3.2 1B and Llama 3.1 8B are Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community
License Agreements, each with Meta's acceptable use policy; `scripts/m30-setup.sh` downloads them from Meta's
repositories, and whoever runs that script is bound by them. Llama 3.2 1B's integer weights file is the one
`scripts/m30-setup.sh` made on this laptop (its SHA-256 is in the transcript); of Llama 3.1 8B only the description was
read.

No security claim is made for anything in this record. Nothing here says that the tensor proof, a digest or a check
is sound or secure. Equal bytes mean that the host's build of the card's passes gave the CPU prover's proof of these
requests in each way, and nothing about other requests, other models or a card.

Every number below is graded:
- **measured**: each test file's wall time (`LAPTOP`, from the shell's clock) and what the tests print (the segments
  and outputs compared, the comparison's time, each block's makings, the engine's own count of its buffers,
  `BUFS_PEAK`), on the laptop;
- **derived**: the bound of `model/m39_int8.py`; the census's lines, by `tensor model-memory-form` from the statement
  and a model's description; every sum and ratio of `model/m39_census.py` and of this record;
- **projected**: a card's peak beside an H200's memory, which no card has run; the GPU-hours of the run on a rented
  card (`model/m39_plan.py`).

Words used below. **The host's table** is the card's passes built for the laptop's CPUs (`ffi/host.cpp`), which
`tests/engine.rs` and `tests/witness.rs` hold to the CPU prover and to the CPUs' witness; **the card's table** is their
build for a card, which only a card runs. **A way** is how the engine is run (who lays out the inputs, who counts, who
makes the trees and the witness, and the memory of M38); `tests/engine.rs` names them. **The setting N** holds N blocks
at once, each other block made again from its weights and the stream before it, which the engine keeps on the card.
**A making** is one making of a block, its first included.

## What was found

- **The bound** (derived, `model/m39_int8.py`; section 1). No sum of the card's int8 products reaches 2^31 at any size
  the statement takes. Of Llama 3.2 1B's and Llama 3.1 8B's products, a pair of pieces' sum reaches at most 0.1085 of
  2^31 (Llama 3.1 8B's MLP projection, 14,336 terms), and a whole sum at most 0.9999 of it (Llama 3.2 1B's first
  product: 2,048 terms of at most 8,191 by 128, 2,147,221,504, at the bound that the statement's width of the
  activations sets). At the statement's largest sizes, a pair's sum at most 0.1240 (an MLP of 16,384) and a whole sum
  at most 0.9998.
- **The products** (`tests/gemm.rs`, 3 passed): the pieces' products are the plain integer products on every product
  shape of Llama 3.2 1B and Llama 3.1 8B, the operands at their extremes and at random, and with more columns than a
  card takes at once; a value its pieces do not hold is refused, in either operand.
- **The witness, cell for cell** (`tests/witness.rs`, 8 passed; the two requests of 512 + 512 tokens are for a card,
  `--ignored`). The table's witness of Llama 3.2 1B's request of 16 + 16 tokens is the CPUs': 8,191 segments and 181
  products' outputs, by value and by form, 2.1 s and 2.3 s with the comparison (measured). So is every part of the
  three synthetic models of Llama 3's form, five requests by value and by form, each block made again; GPT-2's stays
  as M36 and M38 held it (8,303 segments and 102 outputs). Gemma 3's witness is not asked of the table, and a wrong
  reply of Llama 3 is refused by the table and then by the CPUs, with the CPUs' own error.
- **The proofs, word for word** (`tests/engine.rs`). The synthetic models of Llama 3's form give the CPU prover's proof
  in every way of the engine (the host's layout; the card's layout; its count; its trees; its witness at `off`, at
  `all`, with 2 blocks held and with 1), each request at two pieces, with the batching streamed for one round and for
  most of its rounds (4 passed, with the setting N's three refusals).
  Llama 3.2 1B's request of 16 + 16 tokens at a piece of 2^22 gives the CPU prover's proof in four ways: the card's
  layout and count; with the card's trees and witness at `off`, at `all` and with 2 blocks held (1 passed: five
  proofs in 2,385 s).
- **Each block's makings** (measured), with 2 of Llama 3.2 1B's 16 blocks held on that request: the first block was
  made once, the second 8 times, the thirteen between 9 times each and the last 7 times, 117 makings again in all:
  15 each where the commitment, the trees' leaves, the zero-checks and the products read the blocks, 29 for the
  batching and 28 for the openings.
- **The engine's own count of its buffers** (measured on the host's build: what the engine holds, not a card's memory)
  on that request: 15,719,448,768 B at its highest with the card's witness and the memory of M38 off (in the
  batching), 5,303,801,008 B with every block held (in the commitment), 5,702,023,872 B with 2 blocks held (in the
  commitment); the exceptions' log was 5. At 16 + 16 tokens 2 blocks held take more than every block: a block's cells
  are small beside its weights, which each block that goes keeps on the card to be made again.
- **The census against that count** (derived beside measured; `model/m39_census.py`, section 1 of its figures): 1.00002
  of it with every block held and 1.01640 with 2, within the 5 % that the script takes from M38's census.
- **The requests of 512 + 512 tokens at a piece of 2^28** (derived; a card's peaks projected), with the process's own
  memory on the card, 9.1 GB, and SP1's server beside the prover, 28.6 GB, as M38's census takes them:

| Model | Blocks held | The engine's peak | Of it, the products' outputs | The card's, SP1's server not beside | With it beside |
|---|---|---:|---:|---:|---:|
| Llama 3.2 1B | all 16 | 52.6 GB | 5.0 GB | 61.7 GB | 90.3 GB |
| Llama 3.2 1B | 8 | 42.4 GB | 2.9 GB | 51.5 GB | 80.1 GB |
| Llama 3.2 1B | 2 | 30.9 GB | 1.3 GB | 40.0 GB | 68.6 GB |
| Llama 3.1 8B | all 32 | 123.8 GB | 13.2 GB | 132.8 GB | 161.4 GB |
| Llama 3.1 8B | 31 | 128.7 GB | 12.8 GB | 137.8 GB | 166.4 GB |
| Llama 3.1 8B | 28 | 120.5 GB | 11.7 GB | 129.6 GB | 158.1 GB |
| Llama 3.1 8B | 25 | 112.2 GB | 10.5 GB | 121.3 GB | 149.9 GB |
| Llama 3.1 8B | 22 | 104.0 GB | 9.3 GB | 113.0 GB | 141.6 GB |
| Llama 3.1 8B | 18 | 92.9 GB | 7.8 GB | 102.0 GB | 130.6 GB |
| Llama 3.1 8B | 16 | 87.4 GB | 7.0 GB | 96.5 GB | 125.1 GB |
| Llama 3.1 8B | 8 | 65.4 GB | 3.9 GB | 74.5 GB | 103.1 GB |
| Llama 3.1 8B | 2 | 48.9 GB | 1.6 GB | 58.0 GB | 86.6 GB |

  Against an H200's 140,000 MiB (146.8 GB) and a line a tenth below, 132.1 GB (both assumed), Llama 3.1 8B with SP1's
  server beside comes under the line with 18 of its 32 blocks held and under the limit with 22; without it, under the
  line with 28 and under the limit with every block. With every block held its engine takes 123.8 GB, where M38's
  census, whose witness was the CPUs', took 110.6 GB: 13.2 GB more, the products' outputs that the card's witness keeps
  on the card until the first batching. With 31 blocks held the peak is above every block's: a block made again takes
  a slot, 2.6 GB, and 7.5 GB more while it is made. M38's run on an H200 found its census of GPT-2 124M with the
  process and SP1's server beside above the card's highest samples, so these figures may be high; that is not shown
  for Llama.
- **The times** (measured, the shell's clock; the lines `LAPTOP`): `tests/gemm.rs` 0 s, `tests/witness.rs` 18 s,
  `tests/engine.rs`'s tests of Llama 3's form 234 s, Llama 3.2 1B's proofs 2,385 s, its count 1,825 s; the whole run
  4,465 s. Other runs shared the laptop for parts of it: these times are not the laptop's alone.

## What was not measured, and what only a card can show

The host's build gives the card's integers, its products being a loop of 32-bit sums where a card's are cuBLAS's int8
products; it says nothing about a card's time or memory. What only a card can show, and what the run on a rented card
(`scripts/m39-gpu.sh`) checks before it takes any time:

- that NVIDIA's compiler builds `crates/tensor-card/cuda/card.cu` with cuBLAS, and that `cublasGemmEx`, int8 in and
  32-bit sums out, takes the products' shapes (every size padded to 16) on compute capabilities 8.9 and 9.0; here only
  clang's syntax check of `card.cu` ran (`scripts/m20-local.sh`), with a stub of cuBLAS's header;
- that the card's int8 products are the plain integer products on every product shape of Llama 3.2 1B and Llama 3.1 8B
  (`tests/gemm.rs` on the card's table), with the products of a group of heads that share their keys and the columns
  cut into pieces of 65,536;
- that every pass of `lwitness.cuh` gives on a card the CPUs' witness (`tests/witness.rs`), and the engine the CPU
  prover's proof (`tests/engine.rs`), on the card's table;
- Llama 3.2 1B's request of 512 + 512 tokens cell for cell: as M30 kept it, a full request is run on a rented card, not
  on the laptop, where the CPUs' witness of it would write 106 GiB of cells' files and hold up to 37.7 GiB resident
  (derived, `research/runs/M30-llama3.md`) on a machine of 24 GiB;
- the witness's time on a card, the card's memory with cuBLAS's own workspace (the table's, not the engine's, so the
  census leaves it out), and a session at `all` beside SP1's server.

Not measured here either: Llama 3.1 8B's witness (its integer weights file was not read; its product shapes and its
census were), and how often a block is made again at 512 + 512 tokens.

## How it was run

On the laptop (Apple M4 Pro, 14 CPUs, 24 GiB), when no other long run was going on it:

```sh
(cd crates/tensor-host && cargo build --release --locked --features card-host)
scripts/m39-laptop.sh crates/tensor-host/target/release/tensor
```

The census is not behind the feature `card-host`: a build without it gives the same lines. Two earlier starts of the
script were stopped before they ended, one to widen the census and one to run the two tests of Llama 3.2 1B one at a
time (in the host's build they would run at once); the transcript is of the run that ended. The figures:
`python3 -I model/m39_int8.py`, `python3 -I model/m39_census.py`, `python3 -I model/m39_plan.py`.

## Transcript

The log of `scripts/m39-laptop.sh` (`out/m39/laptop.log`), as it wrote it.

```text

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
$ git rev-parse --short HEAD
e25fc1d
$ shasum -a 256 out/llama3-1b-int.bin descriptions/llama-3.2-1b.txt descriptions/llama-3.1-8b.txt tests/requests/llama3-1b-16x16.txt
f028c2530e9bf87070bbf712f735f8e43b95c08b9f74c86e6d544aca18ce0906  out/llama3-1b-int.bin
4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866  descriptions/llama-3.2-1b.txt
236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d  descriptions/llama-3.1-8b.txt
7ff614b72348cce2e2e9db9e9f08885ab6ebc71c94726d4a8331d98b42f04d26  tests/requests/llama3-1b-16x16.txt

## 1. The bound of the card's int8 products' sums
$ python3 -I model/m39_int8.py
== M39: the card's int8 products of Llama 3's form, their sums against 2^31 (derived)
PIECES of 7 bits; ACT_BITS_MAX 14, QK_BITS_MAX 12, P_BITS 16, V_MAX 16383, positions at most 2^10 (block.rs)
-- Llama 3.2 1B: width 2048, heads 32 of 64, key heads 8, MLP 8192
BOUND Llama 3.2 1B | product 1, queries, keys, values | 2,048 terms | A in [-8,191, 8,191] in 2 | B in [-128, 127] in 1 | a pair's sum within 33,292,288 (0.0155 of 2^31) | the whole within 2,147,221,504 (0.9999)
BOUND Llama 3.2 1B | product 4, projection | 2,048 terms | A in [-8,191, 8,191] in 2 | B in [-128, 127] in 1 | a pair's sum within 33,292,288 (0.0155 of 2^31) | the whole within 2,147,221,504 (0.9999)
BOUND Llama 3.2 1B | product 5, gate and up | 2,048 terms | A in [-8,191, 8,191] in 2 | B in [-128, 127] in 1 | a pair's sum within 33,292,288 (0.0155 of 2^31) | the whole within 2,147,221,504 (0.9999)
BOUND Llama 3.2 1B | product 6, MLP's projection | 8,192 terms | A in [-2,047, 2,047] in 2 | B in [-128, 127] in 1 | a pair's sum within 133,169,152 (0.0620 of 2^31) | the whole within 2,146,435,072 (0.9995)
BOUND Llama 3.2 1B | product the head | 2,048 terms | A in [-8,191, 8,191] in 2 | B in [-128, 127] in 1 | a pair's sum within 33,292,288 (0.0155 of 2^31) | the whole within 2,147,221,504 (0.9999)
BOUND Llama 3.2 1B | product 2, scores | 64 terms | A in [-4,095, 4,095] in 2 | B in [-4,095, 4,095] in 2 | a pair's sum within 1,032,256 (0.0005 of 2^31) | the whole within 1,073,217,600 (0.4998)
BOUND Llama 3.2 1B | product 3, mix | 1,024 terms | A in [0, 65,536] in 3 | B in [-16,383, 16,383] in 2 | a pair's sum within 16,646,144 (0.0078 of 2^31) | the whole within 1,073,676,288 (0.5000)
-- Llama 3.1 8B: width 4096, heads 32 of 128, key heads 8, MLP 14336
BOUND Llama 3.1 8B | product 1, queries, keys, values | 4,096 terms | A in [-4,095, 4,095] in 2 | B in [-128, 127] in 1 | a pair's sum within 66,584,576 (0.0310 of 2^31) | the whole within 2,146,959,360 (0.9998)
BOUND Llama 3.1 8B | product 4, projection | 4,096 terms | A in [-4,095, 4,095] in 2 | B in [-128, 127] in 1 | a pair's sum within 66,584,576 (0.0310 of 2^31) | the whole within 2,146,959,360 (0.9998)
BOUND Llama 3.1 8B | product 5, gate and up | 4,096 terms | A in [-4,095, 4,095] in 2 | B in [-128, 127] in 1 | a pair's sum within 66,584,576 (0.0310 of 2^31) | the whole within 2,146,959,360 (0.9998)
BOUND Llama 3.1 8B | product 6, MLP's projection | 14,336 terms | A in [-1,023, 1,023] in 2 | B in [-128, 127] in 1 | a pair's sum within 233,046,016 (0.1085 of 2^31) | the whole within 1,877,213,184 (0.8741)
BOUND Llama 3.1 8B | product the head | 4,096 terms | A in [-4,095, 4,095] in 2 | B in [-128, 127] in 1 | a pair's sum within 66,584,576 (0.0310 of 2^31) | the whole within 2,146,959,360 (0.9998)
BOUND Llama 3.1 8B | product 2, scores | 128 terms | A in [-4,095, 4,095] in 2 | B in [-4,095, 4,095] in 2 | a pair's sum within 2,064,512 (0.0010 of 2^31) | the whole within 2,146,435,200 (0.9995)
BOUND Llama 3.1 8B | product 3, mix | 1,024 terms | A in [0, 65,536] in 3 | B in [-16,383, 16,383] in 2 | a pair's sum within 16,646,144 (0.0078 of 2^31) | the whole within 1,073,676,288 (0.5000)
-- the statement's largest, heads of 64: width 4096, heads 64 of 64, key heads 1, MLP 16384
BOUND the statement's largest, heads of 64 | product 1, queries, keys, values | 4,096 terms | A in [-4,095, 4,095] in 2 | B in [-128, 127] in 1 | a pair's sum within 66,584,576 (0.0310 of 2^31) | the whole within 2,146,959,360 (0.9998)
BOUND the statement's largest, heads of 64 | product 4, projection | 4,096 terms | A in [-4,095, 4,095] in 2 | B in [-128, 127] in 1 | a pair's sum within 66,584,576 (0.0310 of 2^31) | the whole within 2,146,959,360 (0.9998)
BOUND the statement's largest, heads of 64 | product 5, gate and up | 4,096 terms | A in [-4,095, 4,095] in 2 | B in [-128, 127] in 1 | a pair's sum within 66,584,576 (0.0310 of 2^31) | the whole within 2,146,959,360 (0.9998)
BOUND the statement's largest, heads of 64 | product 6, MLP's projection | 16,384 terms | A in [-1,023, 1,023] in 2 | B in [-128, 127] in 1 | a pair's sum within 266,338,304 (0.1240 of 2^31) | the whole within 2,145,386,496 (0.9990)
BOUND the statement's largest, heads of 64 | product the head | 4,096 terms | A in [-4,095, 4,095] in 2 | B in [-128, 127] in 1 | a pair's sum within 66,584,576 (0.0310 of 2^31) | the whole within 2,146,959,360 (0.9998)
BOUND the statement's largest, heads of 64 | product 2, scores | 64 terms | A in [-4,095, 4,095] in 2 | B in [-4,095, 4,095] in 2 | a pair's sum within 1,032,256 (0.0005 of 2^31) | the whole within 1,073,217,600 (0.4998)
BOUND the statement's largest, heads of 64 | product 3, mix | 1,024 terms | A in [0, 65,536] in 3 | B in [-16,383, 16,383] in 2 | a pair's sum within 16,646,144 (0.0078 of 2^31) | the whole within 1,073,676,288 (0.5000)
-- the statement's largest, heads of 2048: width 4096, heads 2 of 2048, key heads 1, MLP 16384
BOUND the statement's largest, heads of 2048 | product 1, queries, keys, values | 4,096 terms | A in [-4,095, 4,095] in 2 | B in [-128, 127] in 1 | a pair's sum within 66,584,576 (0.0310 of 2^31) | the whole within 2,146,959,360 (0.9998)
BOUND the statement's largest, heads of 2048 | product 4, projection | 4,096 terms | A in [-4,095, 4,095] in 2 | B in [-128, 127] in 1 | a pair's sum within 66,584,576 (0.0310 of 2^31) | the whole within 2,146,959,360 (0.9998)
BOUND the statement's largest, heads of 2048 | product 5, gate and up | 4,096 terms | A in [-4,095, 4,095] in 2 | B in [-128, 127] in 1 | a pair's sum within 66,584,576 (0.0310 of 2^31) | the whole within 2,146,959,360 (0.9998)
BOUND the statement's largest, heads of 2048 | product 6, MLP's projection | 16,384 terms | A in [-1,023, 1,023] in 2 | B in [-128, 127] in 1 | a pair's sum within 266,338,304 (0.1240 of 2^31) | the whole within 2,145,386,496 (0.9990)
BOUND the statement's largest, heads of 2048 | product the head | 4,096 terms | A in [-4,095, 4,095] in 2 | B in [-128, 127] in 1 | a pair's sum within 66,584,576 (0.0310 of 2^31) | the whole within 2,146,959,360 (0.9998)
BOUND the statement's largest, heads of 2048 | product 2, scores | 2,048 terms | A in [-1,023, 1,023] in 2 | B in [-1,023, 1,023] in 2 | a pair's sum within 33,032,192 (0.0154 of 2^31) | the whole within 2,143,291,392 (0.9980)
BOUND the statement's largest, heads of 2048 | product 3, mix | 1,024 terms | A in [0, 65,536] in 3 | B in [-16,383, 16,383] in 2 | a pair's sum within 16,646,144 (0.0078 of 2^31) | the whole within 1,073,676,288 (0.5000)
WORST 0.9999 of 2^31: Llama 3.2 1B, product 1, queries, keys, values, the whole sum
Every sum of every pair of pieces and every whole sum is below 2^31 (derived).

## 2. crates/tensor-card's tests on the host's table
$ (cd crates/tensor-card && cargo test --release --locked --test gemm)
running 3 tests
test a_value_its_pieces_do_not_hold_is_refused ... ok
test the_pieces_products_are_the_plain_products_on_every_shape_of_llama3_1b_and_8b ... ok
test the_pieces_products_are_the_plain_products_with_more_columns_than_a_card_takes_at_once ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.18s
LAPTOP name=gemm exit=0 wall_s=0 passed=3 failed=0
$ (cd crates/tensor-card && cargo test --release --locked --test witness -- --nocapture)
running 10 tests
test every_part_is_the_cpus_on_gpt2_at_512_and_512 ... ignored, maps a file of 31 GB under out/ for the CPU's witness of a full request
test every_part_is_the_cpus_on_llama3_1b_at_512_and_512 ... ignored, maps large files under out/ for the CPU's witness of a full request of Llama 3.2 1B
test a_wrong_reply_is_the_cpus_to_refuse ... ok
test a_wrong_reply_of_llama3_is_the_cpus_to_refuse ... ok
the host's table: 16 + 16 tokens, by form false, 8303 segments and 102 outputs the CPU's, 0.5 s with the comparison
the host's table: 16 + 16 tokens, by form true, 8303 segments and 102 outputs the CPU's, 0.5 s with the comparison
test every_part_is_the_cpus_on_gpt2_at_16_and_16 ... ok
the host's table: llama3-synth-a.bin, 4 + 4 tokens, by form false
the host's table: llama3-synth-a.bin, 4 + 4 tokens, by form true
the host's table: llama3-synth-a.bin, 3 + 1 tokens, by form false
the host's table: llama3-synth-a.bin, 3 + 1 tokens, by form true
the host's table: llama3-synth-b.bin, 8 + 8 tokens, by form false
the host's table: llama3-synth-b.bin, 8 + 8 tokens, by form true
the host's table: llama3-synth-b.bin, 1 + 1 tokens, by form false
the host's table: llama3-synth-b.bin, 1 + 1 tokens, by form true
the host's table: llama3-synth-c.bin, 12 + 4 tokens, by form false
the host's table: llama3-synth-c.bin, 12 + 4 tokens, by form true
test every_part_is_the_cpus_on_the_synthetic_llama3_models ... ok
the host's table: 16 + 16 tokens, by form false, 8191 segments and 181 outputs the CPU's, 2.1 s with the comparison
the host's table: 16 + 16 tokens, by form true, 8191 segments and 181 outputs the CPU's, 2.3 s with the comparison
test every_part_is_the_cpus_on_llama3_1b_at_16_and_16 ... ok
the host's table: synth-a.bin, 4 + 4 tokens, by form false
the host's table: synth-a.bin, 4 + 4 tokens, by form true
the host's table: synth-a.bin, 3 + 1 tokens, by form false
the host's table: synth-a.bin, 3 + 1 tokens, by form true
the host's table: synth-b.bin, 8 + 8 tokens, by form false
the host's table: synth-b.bin, 8 + 8 tokens, by form true
the host's table: synth-b.bin, 1 + 1 tokens, by form false
the host's table: synth-b.bin, 1 + 1 tokens, by form true
the host's table: synth-b.bin, 12 + 4 tokens, by form false
the host's table: synth-b.bin, 12 + 4 tokens, by form true
test every_part_is_the_cpus_on_the_synthetic_models ... ok
test gemma3s_witness_stays_the_cpus ... ok
test the_host_holds_what_it_reads_and_no_zeros_for_the_rest ... ok
test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 17.95s
LAPTOP name=witness exit=0 wall_s=18 passed=8 failed=0
$ (cd crates/tensor-card && cargo test --release --locked --test engine -- --nocapture llama3 the_setting_n)
running 6 tests
test the_memory_of_m39_on_llama3_1b_at_16_and_16 ... ignored
test the_tables_passes_give_the_cpus_proof_on_llama3_1b_at_16_and_16 ... ignored, five proofs of Llama 3.2 1B's request of 16 + 16 tokens
test the_setting_n_refuses_a_witness_of_llama3_the_table_did_not_make - should panic ... ok
test the_setting_n_refuses_a_witness_the_table_did_not_make - should panic ... ok
test the_setting_n_refuses_the_rotated_template - should panic ... ok
the host's table, the host's layout: 4 + 4 tokens, piece 8, hold None
the host's table, the card's layout: 4 + 4 tokens, piece 8, hold None
the host's table, the card's layout and count: 4 + 4 tokens, piece 8, hold None
the host's table, the card's layout, count and trees: 4 + 4 tokens, piece 8, hold None
the host's table, the card's layout, count, trees and witness: 4 + 4 tokens, piece 8, hold None
the host's table, the card's layout, count, trees and witness, the memory of M38: 4 + 4 tokens, piece 8, hold None
the host's table, the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: 4 + 4 tokens, piece 8, hold None
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: blocks [1, 8, 7] by scope [("witness", 0), ("commitment", 2), ("trees' leaves", 2), ("lookup arguments", 0), ("zero-checks", 2), ("batching", 3), ("openings", 2), ("products", 2)]
the host's table, the card's layout, count, trees and witness, the memory of M38 with 1 block held: 4 + 4 tokens, piece 8, hold None
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 1 block held: blocks [8, 9, 7] by scope [("witness", 0), ("commitment", 3), ("trees' leaves", 3), ("lookup arguments", 0), ("zero-checks", 3), ("batching", 5), ("openings", 4), ("products", 3)]
the host's table, the host's layout: 4 + 4 tokens, piece 8, hold Some(2)
the host's table, the card's layout: 4 + 4 tokens, piece 8, hold Some(2)
the host's table, the card's layout and count: 4 + 4 tokens, piece 8, hold Some(2)
the host's table, the card's layout, count and trees: 4 + 4 tokens, piece 8, hold Some(2)
the host's table, the card's layout, count, trees and witness: 4 + 4 tokens, piece 8, hold Some(2)
the host's table, the card's layout, count, trees and witness, the memory of M38: 4 + 4 tokens, piece 8, hold Some(2)
the host's table, the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: 4 + 4 tokens, piece 8, hold Some(2)
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: blocks [1, 8, 7] by scope [("witness", 0), ("commitment", 2), ("trees' leaves", 2), ("lookup arguments", 0), ("zero-checks", 2), ("batching", 3), ("openings", 2), ("products", 2)]
the host's table, the card's layout, count, trees and witness, the memory of M38 with 1 block held: 4 + 4 tokens, piece 8, hold Some(2)
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 1 block held: blocks [8, 9, 7] by scope [("witness", 0), ("commitment", 3), ("trees' leaves", 3), ("lookup arguments", 0), ("zero-checks", 3), ("batching", 5), ("openings", 4), ("products", 3)]
the host's table, the host's layout: 4 + 4 tokens, piece 18, hold None
the host's table, the card's layout: 4 + 4 tokens, piece 18, hold None
the host's table, the card's layout and count: 4 + 4 tokens, piece 18, hold None
the host's table, the card's layout, count and trees: 4 + 4 tokens, piece 18, hold None
the host's table, the card's layout, count, trees and witness: 4 + 4 tokens, piece 18, hold None
the host's table, the card's layout, count, trees and witness, the memory of M38: 4 + 4 tokens, piece 18, hold None
the host's table, the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: 4 + 4 tokens, piece 18, hold None
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: blocks [1, 8, 7] by scope [("witness", 0), ("commitment", 2), ("trees' leaves", 2), ("lookup arguments", 0), ("zero-checks", 2), ("batching", 3), ("openings", 2), ("products", 2)]
the host's table, the card's layout, count, trees and witness, the memory of M38 with 1 block held: 4 + 4 tokens, piece 18, hold None
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 1 block held: blocks [8, 9, 7] by scope [("witness", 0), ("commitment", 3), ("trees' leaves", 3), ("lookup arguments", 0), ("zero-checks", 3), ("batching", 5), ("openings", 4), ("products", 3)]
the host's table, the host's layout: 4 + 4 tokens, piece 18, hold Some(2)
the host's table, the card's layout: 4 + 4 tokens, piece 18, hold Some(2)
the host's table, the card's layout and count: 4 + 4 tokens, piece 18, hold Some(2)
the host's table, the card's layout, count and trees: 4 + 4 tokens, piece 18, hold Some(2)
the host's table, the card's layout, count, trees and witness: 4 + 4 tokens, piece 18, hold Some(2)
test the_tables_passes_give_the_cpus_proof_on_the_synthetic_llama3_models has been running for over 60 seconds
the host's table, the card's layout, count, trees and witness, the memory of M38: 4 + 4 tokens, piece 18, hold Some(2)
the host's table, the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: 4 + 4 tokens, piece 18, hold Some(2)
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: blocks [1, 8, 7] by scope [("witness", 0), ("commitment", 2), ("trees' leaves", 2), ("lookup arguments", 0), ("zero-checks", 2), ("batching", 3), ("openings", 2), ("products", 2)]
the host's table, the card's layout, count, trees and witness, the memory of M38 with 1 block held: 4 + 4 tokens, piece 18, hold Some(2)
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 1 block held: blocks [8, 9, 7] by scope [("witness", 0), ("commitment", 3), ("trees' leaves", 3), ("lookup arguments", 0), ("zero-checks", 3), ("batching", 5), ("openings", 4), ("products", 3)]
the host's table, the host's layout: 8 + 8 tokens, piece 12, hold None
the host's table, the card's layout: 8 + 8 tokens, piece 12, hold None
the host's table, the card's layout and count: 8 + 8 tokens, piece 12, hold None
the host's table, the card's layout, count and trees: 8 + 8 tokens, piece 12, hold None
the host's table, the card's layout, count, trees and witness: 8 + 8 tokens, piece 12, hold None
the host's table, the card's layout, count, trees and witness, the memory of M38: 8 + 8 tokens, piece 12, hold None
the host's table, the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: 8 + 8 tokens, piece 12, hold None
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: blocks [1, 8, 7] by scope [("witness", 0), ("commitment", 2), ("trees' leaves", 2), ("lookup arguments", 0), ("zero-checks", 2), ("batching", 3), ("openings", 2), ("products", 2)]
the host's table, the card's layout, count, trees and witness, the memory of M38 with 1 block held: 8 + 8 tokens, piece 12, hold None
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 1 block held: blocks [8, 9, 7] by scope [("witness", 0), ("commitment", 3), ("trees' leaves", 3), ("lookup arguments", 0), ("zero-checks", 3), ("batching", 5), ("openings", 4), ("products", 3)]
the host's table, the host's layout: 8 + 8 tokens, piece 12, hold Some(2)
the host's table, the card's layout: 8 + 8 tokens, piece 12, hold Some(2)
the host's table, the card's layout and count: 8 + 8 tokens, piece 12, hold Some(2)
the host's table, the card's layout, count and trees: 8 + 8 tokens, piece 12, hold Some(2)
the host's table, the card's layout, count, trees and witness: 8 + 8 tokens, piece 12, hold Some(2)
the host's table, the card's layout, count, trees and witness, the memory of M38: 8 + 8 tokens, piece 12, hold Some(2)
the host's table, the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: 8 + 8 tokens, piece 12, hold Some(2)
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: blocks [1, 8, 7] by scope [("witness", 0), ("commitment", 2), ("trees' leaves", 2), ("lookup arguments", 0), ("zero-checks", 2), ("batching", 3), ("openings", 2), ("products", 2)]
the host's table, the card's layout, count, trees and witness, the memory of M38 with 1 block held: 8 + 8 tokens, piece 12, hold Some(2)
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 1 block held: blocks [8, 9, 7] by scope [("witness", 0), ("commitment", 3), ("trees' leaves", 3), ("lookup arguments", 0), ("zero-checks", 3), ("batching", 5), ("openings", 4), ("products", 3)]
the host's table, the host's layout: 8 + 8 tokens, piece 18, hold None
the host's table, the card's layout: 8 + 8 tokens, piece 18, hold None
the host's table, the card's layout and count: 8 + 8 tokens, piece 18, hold None
the host's table, the card's layout, count and trees: 8 + 8 tokens, piece 18, hold None
the host's table, the card's layout, count, trees and witness: 8 + 8 tokens, piece 18, hold None
the host's table, the card's layout, count, trees and witness, the memory of M38: 8 + 8 tokens, piece 18, hold None
the host's table, the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: 8 + 8 tokens, piece 18, hold None
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: blocks [1, 8, 7] by scope [("witness", 0), ("commitment", 2), ("trees' leaves", 2), ("lookup arguments", 0), ("zero-checks", 2), ("batching", 3), ("openings", 2), ("products", 2)]
the host's table, the card's layout, count, trees and witness, the memory of M38 with 1 block held: 8 + 8 tokens, piece 18, hold None
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 1 block held: blocks [8, 9, 7] by scope [("witness", 0), ("commitment", 3), ("trees' leaves", 3), ("lookup arguments", 0), ("zero-checks", 3), ("batching", 5), ("openings", 4), ("products", 3)]
the host's table, the host's layout: 8 + 8 tokens, piece 18, hold Some(2)
the host's table, the card's layout: 8 + 8 tokens, piece 18, hold Some(2)
the host's table, the card's layout and count: 8 + 8 tokens, piece 18, hold Some(2)
the host's table, the card's layout, count and trees: 8 + 8 tokens, piece 18, hold Some(2)
the host's table, the card's layout, count, trees and witness: 8 + 8 tokens, piece 18, hold Some(2)
the host's table, the card's layout, count, trees and witness, the memory of M38: 8 + 8 tokens, piece 18, hold Some(2)
the host's table, the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: 8 + 8 tokens, piece 18, hold Some(2)
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: blocks [1, 8, 7] by scope [("witness", 0), ("commitment", 2), ("trees' leaves", 2), ("lookup arguments", 0), ("zero-checks", 2), ("batching", 3), ("openings", 2), ("products", 2)]
the host's table, the card's layout, count, trees and witness, the memory of M38 with 1 block held: 8 + 8 tokens, piece 18, hold Some(2)
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 1 block held: blocks [8, 9, 7] by scope [("witness", 0), ("commitment", 3), ("trees' leaves", 3), ("lookup arguments", 0), ("zero-checks", 3), ("batching", 5), ("openings", 4), ("products", 3)]
the host's table, the host's layout: 1 + 1 tokens, piece 10, hold None
the host's table, the card's layout: 1 + 1 tokens, piece 10, hold None
the host's table, the card's layout and count: 1 + 1 tokens, piece 10, hold None
the host's table, the card's layout, count and trees: 1 + 1 tokens, piece 10, hold None
the host's table, the card's layout, count, trees and witness: 1 + 1 tokens, piece 10, hold None
the host's table, the card's layout, count, trees and witness, the memory of M38: 1 + 1 tokens, piece 10, hold None
the host's table, the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: 1 + 1 tokens, piece 10, hold None
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: blocks [1, 8, 7] by scope [("witness", 0), ("commitment", 2), ("trees' leaves", 2), ("lookup arguments", 0), ("zero-checks", 2), ("batching", 3), ("openings", 2), ("products", 2)]
the host's table, the card's layout, count, trees and witness, the memory of M38 with 1 block held: 1 + 1 tokens, piece 10, hold None
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 1 block held: blocks [8, 9, 7] by scope [("witness", 0), ("commitment", 3), ("trees' leaves", 3), ("lookup arguments", 0), ("zero-checks", 3), ("batching", 5), ("openings", 4), ("products", 3)]
the host's table, the host's layout: 1 + 1 tokens, piece 10, hold Some(2)
the host's table, the card's layout: 1 + 1 tokens, piece 10, hold Some(2)
the host's table, the card's layout and count: 1 + 1 tokens, piece 10, hold Some(2)
the host's table, the card's layout, count and trees: 1 + 1 tokens, piece 10, hold Some(2)
the host's table, the card's layout, count, trees and witness: 1 + 1 tokens, piece 10, hold Some(2)
the host's table, the card's layout, count, trees and witness, the memory of M38: 1 + 1 tokens, piece 10, hold Some(2)
the host's table, the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: 1 + 1 tokens, piece 10, hold Some(2)
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: blocks [1, 9, 8] by scope [("witness", 0), ("commitment", 2), ("trees' leaves", 2), ("lookup arguments", 0), ("zero-checks", 2), ("batching", 4), ("openings", 3), ("products", 2)]
the host's table, the card's layout, count, trees and witness, the memory of M38 with 1 block held: 1 + 1 tokens, piece 10, hold Some(2)
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 1 block held: blocks [9, 9, 8] by scope [("witness", 0), ("commitment", 3), ("trees' leaves", 3), ("lookup arguments", 0), ("zero-checks", 3), ("batching", 6), ("openings", 5), ("products", 3)]
the host's table, the host's layout: 1 + 1 tokens, piece 18, hold None
the host's table, the card's layout: 1 + 1 tokens, piece 18, hold None
the host's table, the card's layout and count: 1 + 1 tokens, piece 18, hold None
the host's table, the card's layout, count and trees: 1 + 1 tokens, piece 18, hold None
the host's table, the card's layout, count, trees and witness: 1 + 1 tokens, piece 18, hold None
the host's table, the card's layout, count, trees and witness, the memory of M38: 1 + 1 tokens, piece 18, hold None
the host's table, the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: 1 + 1 tokens, piece 18, hold None
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: blocks [1, 8, 7] by scope [("witness", 0), ("commitment", 2), ("trees' leaves", 2), ("lookup arguments", 0), ("zero-checks", 2), ("batching", 3), ("openings", 2), ("products", 2)]
the host's table, the card's layout, count, trees and witness, the memory of M38 with 1 block held: 1 + 1 tokens, piece 18, hold None
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 1 block held: blocks [8, 9, 7] by scope [("witness", 0), ("commitment", 3), ("trees' leaves", 3), ("lookup arguments", 0), ("zero-checks", 3), ("batching", 5), ("openings", 4), ("products", 3)]
the host's table, the host's layout: 1 + 1 tokens, piece 18, hold Some(2)
the host's table, the card's layout: 1 + 1 tokens, piece 18, hold Some(2)
the host's table, the card's layout and count: 1 + 1 tokens, piece 18, hold Some(2)
the host's table, the card's layout, count and trees: 1 + 1 tokens, piece 18, hold Some(2)
the host's table, the card's layout, count, trees and witness: 1 + 1 tokens, piece 18, hold Some(2)
the host's table, the card's layout, count, trees and witness, the memory of M38: 1 + 1 tokens, piece 18, hold Some(2)
the host's table, the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: 1 + 1 tokens, piece 18, hold Some(2)
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: blocks [1, 9, 8] by scope [("witness", 0), ("commitment", 2), ("trees' leaves", 2), ("lookup arguments", 0), ("zero-checks", 2), ("batching", 4), ("openings", 3), ("products", 2)]
the host's table, the card's layout, count, trees and witness, the memory of M38 with 1 block held: 1 + 1 tokens, piece 18, hold Some(2)
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 1 block held: blocks [9, 9, 8] by scope [("witness", 0), ("commitment", 3), ("trees' leaves", 3), ("lookup arguments", 0), ("zero-checks", 3), ("batching", 6), ("openings", 5), ("products", 3)]
the host's table, the host's layout: 12 + 4 tokens, piece 10, hold None
the host's table, the card's layout: 12 + 4 tokens, piece 10, hold None
the host's table, the card's layout and count: 12 + 4 tokens, piece 10, hold None
the host's table, the card's layout, count and trees: 12 + 4 tokens, piece 10, hold None
the host's table, the card's layout, count, trees and witness: 12 + 4 tokens, piece 10, hold None
the host's table, the card's layout, count, trees and witness, the memory of M38: 12 + 4 tokens, piece 10, hold None
the host's table, the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: 12 + 4 tokens, piece 10, hold None
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: blocks [] by scope [("witness", 0), ("commitment", 0), ("trees' leaves", 0), ("lookup arguments", 0), ("zero-checks", 0), ("batching", 0), ("openings", 0), ("products", 0)]
the host's table, the card's layout, count, trees and witness, the memory of M38 with 1 block held: 12 + 4 tokens, piece 10, hold None
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 1 block held: blocks [8, 7] by scope [("witness", 0), ("commitment", 2), ("trees' leaves", 2), ("lookup arguments", 0), ("zero-checks", 2), ("batching", 3), ("openings", 2), ("products", 2)]
the host's table, the host's layout: 12 + 4 tokens, piece 10, hold Some(2)
the host's table, the card's layout: 12 + 4 tokens, piece 10, hold Some(2)
the host's table, the card's layout and count: 12 + 4 tokens, piece 10, hold Some(2)
the host's table, the card's layout, count and trees: 12 + 4 tokens, piece 10, hold Some(2)
the host's table, the card's layout, count, trees and witness: 12 + 4 tokens, piece 10, hold Some(2)
the host's table, the card's layout, count, trees and witness, the memory of M38: 12 + 4 tokens, piece 10, hold Some(2)
the host's table, the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: 12 + 4 tokens, piece 10, hold Some(2)
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: blocks [] by scope [("witness", 0), ("commitment", 0), ("trees' leaves", 0), ("lookup arguments", 0), ("zero-checks", 0), ("batching", 0), ("openings", 0), ("products", 0)]
the host's table, the card's layout, count, trees and witness, the memory of M38 with 1 block held: 12 + 4 tokens, piece 10, hold Some(2)
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 1 block held: blocks [9, 8] by scope [("witness", 0), ("commitment", 2), ("trees' leaves", 2), ("lookup arguments", 0), ("zero-checks", 2), ("batching", 4), ("openings", 3), ("products", 2)]
the host's table, the host's layout: 12 + 4 tokens, piece 18, hold None
the host's table, the card's layout: 12 + 4 tokens, piece 18, hold None
the host's table, the card's layout and count: 12 + 4 tokens, piece 18, hold None
the host's table, the card's layout, count and trees: 12 + 4 tokens, piece 18, hold None
the host's table, the card's layout, count, trees and witness: 12 + 4 tokens, piece 18, hold None
the host's table, the card's layout, count, trees and witness, the memory of M38: 12 + 4 tokens, piece 18, hold None
the host's table, the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: 12 + 4 tokens, piece 18, hold None
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: blocks [] by scope [("witness", 0), ("commitment", 0), ("trees' leaves", 0), ("lookup arguments", 0), ("zero-checks", 0), ("batching", 0), ("openings", 0), ("products", 0)]
the host's table, the card's layout, count, trees and witness, the memory of M38 with 1 block held: 12 + 4 tokens, piece 18, hold None
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 1 block held: blocks [8, 7] by scope [("witness", 0), ("commitment", 2), ("trees' leaves", 2), ("lookup arguments", 0), ("zero-checks", 2), ("batching", 3), ("openings", 2), ("products", 2)]
the host's table, the host's layout: 12 + 4 tokens, piece 18, hold Some(2)
the host's table, the card's layout: 12 + 4 tokens, piece 18, hold Some(2)
the host's table, the card's layout and count: 12 + 4 tokens, piece 18, hold Some(2)
the host's table, the card's layout, count and trees: 12 + 4 tokens, piece 18, hold Some(2)
the host's table, the card's layout, count, trees and witness: 12 + 4 tokens, piece 18, hold Some(2)
the host's table, the card's layout, count, trees and witness, the memory of M38: 12 + 4 tokens, piece 18, hold Some(2)
the host's table, the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: 12 + 4 tokens, piece 18, hold Some(2)
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: blocks [] by scope [("witness", 0), ("commitment", 0), ("trees' leaves", 0), ("lookup arguments", 0), ("zero-checks", 0), ("batching", 0), ("openings", 0), ("products", 0)]
the host's table, the card's layout, count, trees and witness, the memory of M38 with 1 block held: 12 + 4 tokens, piece 18, hold Some(2)
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 1 block held: blocks [9, 8] by scope [("witness", 0), ("commitment", 2), ("trees' leaves", 2), ("lookup arguments", 0), ("zero-checks", 2), ("batching", 4), ("openings", 3), ("products", 2)]
test the_tables_passes_give_the_cpus_proof_on_the_synthetic_llama3_models ... ok
test result: ok. 4 passed; 0 failed; 2 ignored; 0 measured; 5 filtered out; finished in 233.46s
LAPTOP name=engine-llama3 exit=0 wall_s=234 passed=4 failed=0
$ (cd crates/tensor-card && cargo test --release --locked --test engine -- --ignored --exact the_tables_passes_give_the_cpus_proof_on_llama3_1b_at_16_and_16 --nocapture)
running 1 test
test the_tables_passes_give_the_cpus_proof_on_llama3_1b_at_16_and_16 has been running for over 60 seconds
the host's table, the card's layout and count: 16 + 16 tokens, piece 22, hold None
the host's table, the card's layout, count, trees and witness: 16 + 16 tokens, piece 22, hold None
the host's table, the card's layout, count, trees and witness, the memory of M38: 16 + 16 tokens, piece 22, hold None
the host's table, the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: 16 + 16 tokens, piece 22, hold None
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: blocks [1, 8, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 7] by scope [("witness", 0), ("commitment", 15), ("trees' leaves", 15), ("lookup arguments", 0), ("zero-checks", 15), ("batching", 29), ("openings", 28), ("products", 15)]
test the_tables_passes_give_the_cpus_proof_on_llama3_1b_at_16_and_16 ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 10 filtered out; finished in 2384.65s
LAPTOP name=engine-1b exit=0 wall_s=2385 passed=1 failed=0
$ (cd crates/tensor-card && cargo test --release --locked --test engine -- --ignored --exact the_memory_of_m39_on_llama3_1b_at_16_and_16 --nocapture)
running 1 test
LOG_E 5
test the_memory_of_m39_on_llama3_1b_at_16_and_16 has been running for over 60 seconds
the host's table, the card's layout, count, trees and witness: 16 + 16 tokens, piece 22, hold None
the host's table, the card's layout, count, trees and witness, the memory of M38: 16 + 16 tokens, piece 22, hold None
the host's table, the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: 16 + 16 tokens, piece 22, hold None
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: blocks [1, 8, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 7] by scope [("witness", 0), ("commitment", 15), ("trees' leaves", 15), ("lookup arguments", 0), ("zero-checks", 15), ("batching", 29), ("openings", 28), ("products", 15)]
BUFS_PEAK 15719448768 the card's layout, count, trees and witness
BUFS_PEAK 5303801008 the card's layout, count, trees and witness, the memory of M38
BUFS_PEAK 5702023872 the card's layout, count, trees and witness, the memory of M38 with 2 blocks held
test the_memory_of_m39_on_llama3_1b_at_16_and_16 ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 10 filtered out; finished in 1825.53s
LAPTOP name=memory-1b exit=0 wall_s=1825 passed=1 failed=0

## 3. The census of the card's memory by form, Llama 3's form with the card's witness
$ DESCRIPTION=descriptions/llama-3.2-1b.txt CARD_TREES=card CARD_WITNESS=card LOG_E=5 crates/tensor-host/target/release/tensor model-memory-form 32 16 22 all
RESULT form_cells T=32 R=16 piece=22 class=I8 segments=538 elements=35409920 bytes=35409920
RESULT form_cells T=32 R=16 piece=22 class=U16 segments=2936 elements=220188672 bytes=440377344
RESULT form_cells T=32 R=16 piece=22 class=I16 segments=32 elements=1310720 bytes=2621440
RESULT form_cells T=32 R=16 piece=22 class=I32 segments=96 elements=4521984 bytes=18087936
RESULT form_cells T=32 R=16 piece=22 class=W64 segments=4598 elements=10042622 bytes=80340976
RESULT form_phase T=32 R=16 piece=22 setting=all phase=witness bytes=2170741424 MB=2171
RESULT form_phase T=32 R=16 piece=22 setting=all phase=commitment bytes=5303883824 MB=5304
RESULT form_phase T=32 R=16 piece=22 setting=all phase=arguments bytes=2216876048 MB=2217
RESULT form_phase T=32 R=16 piece=22 setting=all phase=zero_checks bytes=2218974896 MB=2219
RESULT form_phase T=32 R=16 piece=22 setting=all phase=products bytes=2216876080 MB=2217
RESULT form_phase T=32 R=16 piece=22 setting=all phase=batching_request bytes=5078833200 MB=5079
RESULT form_phase T=32 R=16 piece=22 setting=all phase=batching_R bytes=5078833200 MB=5079
RESULT form_phase T=32 R=16 piece=22 setting=all phase=opening_request bytes=3870874992 MB=3871
RESULT form_phase T=32 R=16 piece=22 setting=all phase=opening_R bytes=3159818432 MB=3160
RESULT form_census T=32 R=16 piece=22 setting=all witness=card trees=card tree_piece=22 log_e=5 log_e_from=record blocks=16 cells_segments=8200 cells_elements=271473918 cells_bytes=576837616 held_cells_bytes=576837616 again_bytes=0 going_blocks=0 kept_segments_bytes=0 slot_bytes=0 kept_for_again_bytes=0 bytes_a_cell=2.1248 ys_bytes=90832896 r_copy_bytes=1241513984 r_side_elements=827635 r_side_bytes=3311000 count_bytes=35667976 totals_bytes=2098176 request_log_n=29 request_h=24 request_columns=20 r_log_n=31 r_h=24 r_columns=74 claims_request=13037 claims_R=572 units_request=13012 units_R=433 arguments=71 tree_log=22 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
RESULT form_peak T=32 R=16 piece=22 setting=all bytes=5303883824 MB=5304 phase=commitment
$ DESCRIPTION=descriptions/llama-3.2-1b.txt CARD_TREES=card CARD_WITNESS=card LOG_E=5 crates/tensor-host/target/release/tensor model-memory-form 32 16 22 2
RESULT form_cells T=32 R=16 piece=22 class=I8 segments=538 elements=35409920 bytes=35409920
RESULT form_cells T=32 R=16 piece=22 class=U16 segments=2936 elements=220188672 bytes=440377344
RESULT form_cells T=32 R=16 piece=22 class=I16 segments=32 elements=1310720 bytes=2621440
RESULT form_cells T=32 R=16 piece=22 class=I32 segments=96 elements=4521984 bytes=18087936
RESULT form_cells T=32 R=16 piece=22 class=W64 segments=4598 elements=10042622 bytes=80340976
RESULT form_phase T=32 R=16 piece=22 setting=2 phase=witness bytes=2662423056 MB=2662
RESULT form_phase T=32 R=16 piece=22 setting=2 phase=commitment bytes=5795565456 MB=5796
RESULT form_phase T=32 R=16 piece=22 setting=2 phase=arguments bytes=2708557680 MB=2709
RESULT form_phase T=32 R=16 piece=22 setting=2 phase=zero_checks bytes=2710656528 MB=2711
RESULT form_phase T=32 R=16 piece=22 setting=2 phase=products bytes=2708557712 MB=2709
RESULT form_phase T=32 R=16 piece=22 setting=2 phase=batching_request bytes=5627400080 MB=5627
RESULT form_phase T=32 R=16 piece=22 setting=2 phase=batching_R bytes=5627400080 MB=5627
RESULT form_phase T=32 R=16 piece=22 setting=2 phase=opening_request bytes=4419441872 MB=4419
RESULT form_phase T=32 R=16 piece=22 setting=2 phase=opening_R bytes=3159818432 MB=3160
RESULT form_census T=32 R=16 piece=22 setting=2 witness=card trees=card tree_piece=22 log_e=5 log_e_from=record blocks=16 cells_segments=8200 cells_elements=271473918 cells_bytes=576837616 held_cells_bytes=113800944 again_bytes=93745152 going_blocks=15 kept_segments_bytes=3932160 slot_bytes=33074048 kept_for_again_bytes=917858400 bytes_a_cell=2.1248 ys_bytes=33947648 r_copy_bytes=1241513984 r_side_elements=827635 r_side_bytes=3311000 count_bytes=35667976 totals_bytes=2098176 request_log_n=29 request_h=24 request_columns=20 r_log_n=31 r_h=24 r_columns=74 claims_request=13037 claims_R=572 units_request=13012 units_R=433 arguments=71 tree_log=22 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
RESULT form_peak T=32 R=16 piece=22 setting=2 bytes=5795565456 MB=5796 phase=commitment
$ DESCRIPTION=descriptions/llama-3.2-1b.txt CARD_TREES=card CARD_WITNESS=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 all
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=539 elements=2108293120 bytes=2108293120
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=2945 elements=11271798784 bytes=22543597568
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=32 elements=41943040 bytes=83886080
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=96 elements=469762048 bytes=1879048192
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=4598 elements=320002446 bytes=2560019568
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=witness bytes=42442465776 MB=42442
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=commitment bytes=38798085616 MB=38798
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=arguments bytes=52622511568 MB=52623
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=zero_checks bytes=44034727408 MB=44035
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=products bytes=36516384256 MB=36516
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=batching_request bytes=33676840432 MB=33677
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=batching_R bytes=33676840432 MB=33677
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=opening_request bytes=32468882224 MB=32469
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=opening_R bytes=3159818752 MB=3160
RESULT form_census T=1024 R=512 piece=28 setting=all witness=card trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=16 cells_segments=8210 cells_elements=14211799438 cells_bytes=29174844528 held_cells_bytes=29174844528 again_bytes=0 going_blocks=0 kept_segments_bytes=0 slot_bytes=0 kept_for_again_bytes=0 bytes_a_cell=2.0529 ys_bytes=4987027456 r_copy_bytes=1241513984 r_side_elements=827635 r_side_bytes=3311000 count_bytes=35667976 totals_bytes=18351104 request_log_n=34 request_h=24 request_columns=860 r_log_n=31 r_h=24 r_columns=74 claims_request=13597 claims_R=572 units_request=12275 units_R=433 arguments=84 tree_log=28 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
RESULT form_peak T=1024 R=512 piece=28 setting=all bytes=52622511568 MB=52623 phase=arguments
$ DESCRIPTION=descriptions/llama-3.2-1b.txt CARD_TREES=card CARD_WITNESS=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 8
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=539 elements=2108293120 bytes=2108293120
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=2945 elements=11271798784 bytes=22543597568
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=32 elements=41943040 bytes=83886080
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=96 elements=469762048 bytes=1879048192
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=4598 elements=320002446 bytes=2560019568
RESULT form_phase T=1024 R=512 piece=28 setting=8 phase=witness bytes=32249930896 MB=32250
RESULT form_phase T=1024 R=512 piece=28 setting=8 phase=commitment bytes=28605550736 MB=28606
RESULT form_phase T=1024 R=512 piece=28 setting=8 phase=arguments bytes=42429976688 MB=42430
RESULT form_phase T=1024 R=512 piece=28 setting=8 phase=zero_checks bytes=33842192528 MB=33842
RESULT form_phase T=1024 R=512 piece=28 setting=8 phase=products bytes=26323849376 MB=26324
RESULT form_phase T=1024 R=512 piece=28 setting=8 phase=batching_request bytes=25564680336 MB=25565
RESULT form_phase T=1024 R=512 piece=28 setting=8 phase=batching_R bytes=25564680336 MB=25565
RESULT form_phase T=1024 R=512 piece=28 setting=8 phase=opening_request bytes=24356722128 MB=24357
RESULT form_phase T=1024 R=512 piece=28 setting=8 phase=opening_R bytes=3159818752 MB=3160
RESULT form_census T=1024 R=512 piece=28 setting=8 witness=card trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=16 cells_segments=8210 cells_elements=14211799438 cells_bytes=29174844528 held_cells_bytes=15346421872 again_bytes=5092409344 going_blocks=9 kept_segments_bytes=75497472 slot_bytes=1728552832 kept_for_again_bytes=623853216 bytes_a_cell=2.0529 ys_bytes=2906652672 r_copy_bytes=1241513984 r_side_elements=827635 r_side_bytes=3311000 count_bytes=35667976 totals_bytes=18351104 request_log_n=34 request_h=24 request_columns=860 r_log_n=31 r_h=24 r_columns=74 claims_request=13597 claims_R=572 units_request=12275 units_R=433 arguments=84 tree_log=28 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
RESULT form_peak T=1024 R=512 piece=28 setting=8 bytes=42429976688 MB=42430 phase=arguments
$ DESCRIPTION=descriptions/llama-3.2-1b.txt CARD_TREES=card CARD_WITNESS=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 2
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=539 elements=2108293120 bytes=2108293120
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=2945 elements=11271798784 bytes=22543597568
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=32 elements=41943040 bytes=83886080
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=96 elements=469762048 bytes=1879048192
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=4598 elements=320002446 bytes=2560019568
RESULT form_phase T=1024 R=512 piece=28 setting=2 phase=witness bytes=20734234960 MB=20734
RESULT form_phase T=1024 R=512 piece=28 setting=2 phase=commitment bytes=17089854800 MB=17090
RESULT form_phase T=1024 R=512 piece=28 setting=2 phase=arguments bytes=30914280752 MB=30914
RESULT form_phase T=1024 R=512 piece=28 setting=2 phase=zero_checks bytes=22326496592 MB=22326
RESULT form_phase T=1024 R=512 piece=28 setting=2 phase=products bytes=14808153440 MB=14808
RESULT form_phase T=1024 R=512 piece=28 setting=2 phase=batching_request bytes=15609265488 MB=15609
RESULT form_phase T=1024 R=512 piece=28 setting=2 phase=batching_R bytes=15609265488 MB=15609
RESULT form_phase T=1024 R=512 piece=28 setting=2 phase=opening_request bytes=14401307280 MB=14401
RESULT form_phase T=1024 R=512 piece=28 setting=2 phase=opening_R bytes=3159818752 MB=3160
RESULT form_census T=1024 R=512 piece=28 setting=2 witness=card trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=16 cells_segments=8210 cells_elements=14211799438 cells_bytes=29174844528 held_cells_bytes=4975104880 again_bytes=5092409344 going_blocks=15 kept_segments_bytes=125829120 slot_bytes=1728552832 kept_for_again_bytes=1039755360 bytes_a_cell=2.0529 ys_bytes=1346371584 r_copy_bytes=1241513984 r_side_elements=827635 r_side_bytes=3311000 count_bytes=35667976 totals_bytes=18351104 request_log_n=34 request_h=24 request_columns=860 r_log_n=31 r_h=24 r_columns=74 claims_request=13597 claims_R=572 units_request=12275 units_R=433 arguments=84 tree_log=28 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
RESULT form_peak T=1024 R=512 piece=28 setting=2 bytes=30914280752 MB=30914 phase=arguments
$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card CARD_WITNESS=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 all
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=1387 elements=5878972416 bytes=5878972416
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=7649 elements=32572571648 bytes=65145143296
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=64 elements=167772160 bytes=335544320
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=256 elements=1140850688 bytes=4563402752
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=9158 elements=1171396750 bytes=9371174000
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=witness bytes=113570319600 MB=113570
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=commitment bytes=109925939440 MB=109926
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=arguments bytes=123750365392 MB=123750
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=zero_checks bytes=115162581232 MB=115163
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=products bytes=107644238080 MB=107644
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=batching_request bytes=96596441328 MB=96596
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=batching_R bytes=96596441328 MB=96596
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=opening_request bytes=95388483120 MB=95388
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=opening_R bytes=9960027392 MB=9960
RESULT form_census T=1024 R=512 piece=28 setting=all witness=card trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=32 cells_segments=18514 cells_elements=40931563662 cells_bytes=85294236784 held_cells_bytes=85294236784 again_bytes=0 going_blocks=0 kept_segments_bytes=0 slot_bytes=0 kept_for_again_bytes=0 bytes_a_cell=2.0838 ys_bytes=13195280384 r_copy_bytes=8036286464 r_side_elements=2097107 r_side_bytes=8389272 count_bytes=35667976 totals_bytes=18351104 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479 claims_request=31789 claims_R=1530 units_request=28993 units_R=1171 arguments=196 tree_log=28 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT form_peak T=1024 R=512 piece=28 setting=all bytes=123750365392 MB=123750 phase=arguments
$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card CARD_WITNESS=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 31
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=1387 elements=5878972416 bytes=5878972416
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=7649 elements=32572571648 bytes=65145143296
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=64 elements=167772160 bytes=335544320
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=256 elements=1140850688 bytes=4563402752
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=9158 elements=1171396750 bytes=9371174000
RESULT form_phase T=1024 R=512 piece=28 setting=31 phase=witness bytes=118563025072 MB=118563
RESULT form_phase T=1024 R=512 piece=28 setting=31 phase=commitment bytes=114918644912 MB=114919
RESULT form_phase T=1024 R=512 piece=28 setting=31 phase=arguments bytes=128743070864 MB=128743
RESULT form_phase T=1024 R=512 piece=28 setting=31 phase=zero_checks bytes=120155286704 MB=120155
RESULT form_phase T=1024 R=512 piece=28 setting=31 phase=products bytes=112636943552 MB=112637
RESULT form_phase T=1024 R=512 piece=28 setting=31 phase=batching_request bytes=101975022768 MB=101975
RESULT form_phase T=1024 R=512 piece=28 setting=31 phase=batching_R bytes=101975022768 MB=101975
RESULT form_phase T=1024 R=512 piece=28 setting=31 phase=opening_request bytes=100767064560 MB=100767
RESULT form_phase T=1024 R=512 piece=28 setting=31 phase=opening_R bytes=9960027392 MB=9960
RESULT form_census T=1024 R=512 piece=28 setting=31 witness=card trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=32 cells_segments=18514 cells_elements=40931563662 cells_bytes=85294236784 held_cells_bytes=82691695856 again_bytes=7510949888 going_blocks=2 kept_segments_bytes=33554432 slot_bytes=2602540928 kept_for_again_bytes=470172480 bytes_a_cell=2.0838 ys_bytes=12809404416 r_copy_bytes=8036286464 r_side_elements=2097107 r_side_bytes=8389272 count_bytes=35667976 totals_bytes=18351104 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479 claims_request=31789 claims_R=1530 units_request=28993 units_R=1171 arguments=196 tree_log=28 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT form_peak T=1024 R=512 piece=28 setting=31 bytes=128743070864 MB=128743 phase=arguments
$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card CARD_WITNESS=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 28
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=1387 elements=5878972416 bytes=5878972416
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=7649 elements=32572571648 bytes=65145143296
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=64 elements=167772160 bytes=335544320
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=256 elements=1140850688 bytes=4563402752
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=9158 elements=1171396750 bytes=9371174000
RESULT form_phase T=1024 R=512 piece=28 setting=28 phase=witness bytes=110303033104 MB=110303
RESULT form_phase T=1024 R=512 piece=28 setting=28 phase=commitment bytes=106658652944 MB=106659
RESULT form_phase T=1024 R=512 piece=28 setting=28 phase=arguments bytes=120483078896 MB=120483
RESULT form_phase T=1024 R=512 piece=28 setting=28 phase=zero_checks bytes=111895294736 MB=111895
RESULT form_phase T=1024 R=512 piece=28 setting=28 phase=products bytes=104376951584 MB=104377
RESULT form_phase T=1024 R=512 piece=28 setting=28 phase=batching_request bytes=94872658704 MB=94873
RESULT form_phase T=1024 R=512 piece=28 setting=28 phase=batching_R bytes=94872658704 MB=94873
RESULT form_phase T=1024 R=512 piece=28 setting=28 phase=opening_request bytes=93664700496 MB=93665
RESULT form_phase T=1024 R=512 piece=28 setting=28 phase=opening_R bytes=9960027392 MB=9960
RESULT form_census T=1024 R=512 piece=28 setting=28 witness=card trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=32 cells_segments=18514 cells_elements=40931563662 cells_bytes=85294236784 held_cells_bytes=74884073072 again_bytes=7510949888 going_blocks=5 kept_segments_bytes=83886080 slot_bytes=2602540928 kept_for_again_bytes=1175431200 bytes_a_cell=2.0838 ys_bytes=11651776512 r_copy_bytes=8036286464 r_side_elements=2097107 r_side_bytes=8389272 count_bytes=35667976 totals_bytes=18351104 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479 claims_request=31789 claims_R=1530 units_request=28993 units_R=1171 arguments=196 tree_log=28 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT form_peak T=1024 R=512 piece=28 setting=28 bytes=120483078896 MB=120483 phase=arguments
$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card CARD_WITNESS=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 25
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=1387 elements=5878972416 bytes=5878972416
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=7649 elements=32572571648 bytes=65145143296
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=64 elements=167772160 bytes=335544320
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=256 elements=1140850688 bytes=4563402752
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=9158 elements=1171396750 bytes=9371174000
RESULT form_phase T=1024 R=512 piece=28 setting=25 phase=witness bytes=102043041136 MB=102043
RESULT form_phase T=1024 R=512 piece=28 setting=25 phase=commitment bytes=98398660976 MB=98399
RESULT form_phase T=1024 R=512 piece=28 setting=25 phase=arguments bytes=112223086928 MB=112223
RESULT form_phase T=1024 R=512 piece=28 setting=25 phase=zero_checks bytes=103635302768 MB=103635
RESULT form_phase T=1024 R=512 piece=28 setting=25 phase=products bytes=96116959616 MB=96117
RESULT form_phase T=1024 R=512 piece=28 setting=25 phase=batching_request bytes=87770294640 MB=87770
RESULT form_phase T=1024 R=512 piece=28 setting=25 phase=batching_R bytes=87770294640 MB=87770
RESULT form_phase T=1024 R=512 piece=28 setting=25 phase=opening_request bytes=86562336432 MB=86562
RESULT form_phase T=1024 R=512 piece=28 setting=25 phase=opening_R bytes=9960027392 MB=9960
RESULT form_census T=1024 R=512 piece=28 setting=25 witness=card trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=32 cells_segments=18514 cells_elements=40931563662 cells_bytes=85294236784 held_cells_bytes=67076450288 again_bytes=7510949888 going_blocks=8 kept_segments_bytes=134217728 slot_bytes=2602540928 kept_for_again_bytes=1880689920 bytes_a_cell=2.0838 ys_bytes=10494148608 r_copy_bytes=8036286464 r_side_elements=2097107 r_side_bytes=8389272 count_bytes=35667976 totals_bytes=18351104 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479 claims_request=31789 claims_R=1530 units_request=28993 units_R=1171 arguments=196 tree_log=28 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT form_peak T=1024 R=512 piece=28 setting=25 bytes=112223086928 MB=112223 phase=arguments
$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card CARD_WITNESS=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 22
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=1387 elements=5878972416 bytes=5878972416
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=7649 elements=32572571648 bytes=65145143296
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=64 elements=167772160 bytes=335544320
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=256 elements=1140850688 bytes=4563402752
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=9158 elements=1171396750 bytes=9371174000
RESULT form_phase T=1024 R=512 piece=28 setting=22 phase=witness bytes=93783049168 MB=93783
RESULT form_phase T=1024 R=512 piece=28 setting=22 phase=commitment bytes=90138669008 MB=90139
RESULT form_phase T=1024 R=512 piece=28 setting=22 phase=arguments bytes=103963094960 MB=103963
RESULT form_phase T=1024 R=512 piece=28 setting=22 phase=zero_checks bytes=95375310800 MB=95375
RESULT form_phase T=1024 R=512 piece=28 setting=22 phase=products bytes=87856967648 MB=87857
RESULT form_phase T=1024 R=512 piece=28 setting=22 phase=batching_request bytes=80667930576 MB=80668
RESULT form_phase T=1024 R=512 piece=28 setting=22 phase=batching_R bytes=80667930576 MB=80668
RESULT form_phase T=1024 R=512 piece=28 setting=22 phase=opening_request bytes=79459972368 MB=79460
RESULT form_phase T=1024 R=512 piece=28 setting=22 phase=opening_R bytes=9960027392 MB=9960
RESULT form_census T=1024 R=512 piece=28 setting=22 witness=card trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=32 cells_segments=18514 cells_elements=40931563662 cells_bytes=85294236784 held_cells_bytes=59268827504 again_bytes=7510949888 going_blocks=11 kept_segments_bytes=184549376 slot_bytes=2602540928 kept_for_again_bytes=2585948640 bytes_a_cell=2.0838 ys_bytes=9336520704 r_copy_bytes=8036286464 r_side_elements=2097107 r_side_bytes=8389272 count_bytes=35667976 totals_bytes=18351104 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479 claims_request=31789 claims_R=1530 units_request=28993 units_R=1171 arguments=196 tree_log=28 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT form_peak T=1024 R=512 piece=28 setting=22 bytes=103963094960 MB=103963 phase=arguments
$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card CARD_WITNESS=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 20
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=1387 elements=5878972416 bytes=5878972416
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=7649 elements=32572571648 bytes=65145143296
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=64 elements=167772160 bytes=335544320
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=256 elements=1140850688 bytes=4563402752
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=9158 elements=1171396750 bytes=9371174000
RESULT form_phase T=1024 R=512 piece=28 setting=20 phase=witness bytes=88276387856 MB=88276
RESULT form_phase T=1024 R=512 piece=28 setting=20 phase=commitment bytes=84632007696 MB=84632
RESULT form_phase T=1024 R=512 piece=28 setting=20 phase=arguments bytes=98456433648 MB=98456
RESULT form_phase T=1024 R=512 piece=28 setting=20 phase=zero_checks bytes=89868649488 MB=89869
RESULT form_phase T=1024 R=512 piece=28 setting=20 phase=products bytes=82350306336 MB=82350
RESULT form_phase T=1024 R=512 piece=28 setting=20 phase=batching_request bytes=75933021200 MB=75933
RESULT form_phase T=1024 R=512 piece=28 setting=20 phase=batching_R bytes=75933021200 MB=75933
RESULT form_phase T=1024 R=512 piece=28 setting=20 phase=opening_request bytes=74725062992 MB=74725
RESULT form_phase T=1024 R=512 piece=28 setting=20 phase=opening_R bytes=9960027392 MB=9960
RESULT form_census T=1024 R=512 piece=28 setting=20 witness=card trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=32 cells_segments=18514 cells_elements=40931563662 cells_bytes=85294236784 held_cells_bytes=54063745648 again_bytes=7510949888 going_blocks=13 kept_segments_bytes=218103808 slot_bytes=2602540928 kept_for_again_bytes=3056121120 bytes_a_cell=2.0838 ys_bytes=8564768768 r_copy_bytes=8036286464 r_side_elements=2097107 r_side_bytes=8389272 count_bytes=35667976 totals_bytes=18351104 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479 claims_request=31789 claims_R=1530 units_request=28993 units_R=1171 arguments=196 tree_log=28 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT form_peak T=1024 R=512 piece=28 setting=20 bytes=98456433648 MB=98456 phase=arguments
$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card CARD_WITNESS=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 19
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=1387 elements=5878972416 bytes=5878972416
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=7649 elements=32572571648 bytes=65145143296
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=64 elements=167772160 bytes=335544320
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=256 elements=1140850688 bytes=4563402752
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=9158 elements=1171396750 bytes=9371174000
RESULT form_phase T=1024 R=512 piece=28 setting=19 phase=witness bytes=85523057200 MB=85523
RESULT form_phase T=1024 R=512 piece=28 setting=19 phase=commitment bytes=81878677040 MB=81879
RESULT form_phase T=1024 R=512 piece=28 setting=19 phase=arguments bytes=95703102992 MB=95703
RESULT form_phase T=1024 R=512 piece=28 setting=19 phase=zero_checks bytes=87115318832 MB=87115
RESULT form_phase T=1024 R=512 piece=28 setting=19 phase=products bytes=79596975680 MB=79597
RESULT form_phase T=1024 R=512 piece=28 setting=19 phase=batching_request bytes=73565566512 MB=73566
RESULT form_phase T=1024 R=512 piece=28 setting=19 phase=batching_R bytes=73565566512 MB=73566
RESULT form_phase T=1024 R=512 piece=28 setting=19 phase=opening_request bytes=72357608304 MB=72358
RESULT form_phase T=1024 R=512 piece=28 setting=19 phase=opening_R bytes=9960027392 MB=9960
RESULT form_census T=1024 R=512 piece=28 setting=19 witness=card trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=32 cells_segments=18514 cells_elements=40931563662 cells_bytes=85294236784 held_cells_bytes=51461204720 again_bytes=7510949888 going_blocks=14 kept_segments_bytes=234881024 slot_bytes=2602540928 kept_for_again_bytes=3291207360 bytes_a_cell=2.0838 ys_bytes=8178892800 r_copy_bytes=8036286464 r_side_elements=2097107 r_side_bytes=8389272 count_bytes=35667976 totals_bytes=18351104 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479 claims_request=31789 claims_R=1530 units_request=28993 units_R=1171 arguments=196 tree_log=28 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT form_peak T=1024 R=512 piece=28 setting=19 bytes=95703102992 MB=95703 phase=arguments
$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card CARD_WITNESS=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 18
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=1387 elements=5878972416 bytes=5878972416
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=7649 elements=32572571648 bytes=65145143296
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=64 elements=167772160 bytes=335544320
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=256 elements=1140850688 bytes=4563402752
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=9158 elements=1171396750 bytes=9371174000
RESULT form_phase T=1024 R=512 piece=28 setting=18 phase=witness bytes=82769726544 MB=82770
RESULT form_phase T=1024 R=512 piece=28 setting=18 phase=commitment bytes=79125346384 MB=79125
RESULT form_phase T=1024 R=512 piece=28 setting=18 phase=arguments bytes=92949772336 MB=92950
RESULT form_phase T=1024 R=512 piece=28 setting=18 phase=zero_checks bytes=84361988176 MB=84362
RESULT form_phase T=1024 R=512 piece=28 setting=18 phase=products bytes=76843645024 MB=76844
RESULT form_phase T=1024 R=512 piece=28 setting=18 phase=batching_request bytes=71198111824 MB=71198
RESULT form_phase T=1024 R=512 piece=28 setting=18 phase=batching_R bytes=71198111824 MB=71198
RESULT form_phase T=1024 R=512 piece=28 setting=18 phase=opening_request bytes=69990153616 MB=69990
RESULT form_phase T=1024 R=512 piece=28 setting=18 phase=opening_R bytes=9960027392 MB=9960
RESULT form_census T=1024 R=512 piece=28 setting=18 witness=card trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=32 cells_segments=18514 cells_elements=40931563662 cells_bytes=85294236784 held_cells_bytes=48858663792 again_bytes=7510949888 going_blocks=15 kept_segments_bytes=251658240 slot_bytes=2602540928 kept_for_again_bytes=3526293600 bytes_a_cell=2.0838 ys_bytes=7793016832 r_copy_bytes=8036286464 r_side_elements=2097107 r_side_bytes=8389272 count_bytes=35667976 totals_bytes=18351104 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479 claims_request=31789 claims_R=1530 units_request=28993 units_R=1171 arguments=196 tree_log=28 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT form_peak T=1024 R=512 piece=28 setting=18 bytes=92949772336 MB=92950 phase=arguments
$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card CARD_WITNESS=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 17
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=1387 elements=5878972416 bytes=5878972416
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=7649 elements=32572571648 bytes=65145143296
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=64 elements=167772160 bytes=335544320
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=256 elements=1140850688 bytes=4563402752
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=9158 elements=1171396750 bytes=9371174000
RESULT form_phase T=1024 R=512 piece=28 setting=17 phase=witness bytes=80016395888 MB=80016
RESULT form_phase T=1024 R=512 piece=28 setting=17 phase=commitment bytes=76372015728 MB=76372
RESULT form_phase T=1024 R=512 piece=28 setting=17 phase=arguments bytes=90196441680 MB=90196
RESULT form_phase T=1024 R=512 piece=28 setting=17 phase=zero_checks bytes=81608657520 MB=81609
RESULT form_phase T=1024 R=512 piece=28 setting=17 phase=products bytes=74090314368 MB=74090
RESULT form_phase T=1024 R=512 piece=28 setting=17 phase=batching_request bytes=68830657136 MB=68831
RESULT form_phase T=1024 R=512 piece=28 setting=17 phase=batching_R bytes=68830657136 MB=68831
RESULT form_phase T=1024 R=512 piece=28 setting=17 phase=opening_request bytes=67622698928 MB=67623
RESULT form_phase T=1024 R=512 piece=28 setting=17 phase=opening_R bytes=9960027392 MB=9960
RESULT form_census T=1024 R=512 piece=28 setting=17 witness=card trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=32 cells_segments=18514 cells_elements=40931563662 cells_bytes=85294236784 held_cells_bytes=46256122864 again_bytes=7510949888 going_blocks=16 kept_segments_bytes=268435456 slot_bytes=2602540928 kept_for_again_bytes=3761379840 bytes_a_cell=2.0838 ys_bytes=7407140864 r_copy_bytes=8036286464 r_side_elements=2097107 r_side_bytes=8389272 count_bytes=35667976 totals_bytes=18351104 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479 claims_request=31789 claims_R=1530 units_request=28993 units_R=1171 arguments=196 tree_log=28 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT form_peak T=1024 R=512 piece=28 setting=17 bytes=90196441680 MB=90196 phase=arguments
$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card CARD_WITNESS=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 16
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=1387 elements=5878972416 bytes=5878972416
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=7649 elements=32572571648 bytes=65145143296
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=64 elements=167772160 bytes=335544320
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=256 elements=1140850688 bytes=4563402752
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=9158 elements=1171396750 bytes=9371174000
RESULT form_phase T=1024 R=512 piece=28 setting=16 phase=witness bytes=77263065232 MB=77263
RESULT form_phase T=1024 R=512 piece=28 setting=16 phase=commitment bytes=73618685072 MB=73619
RESULT form_phase T=1024 R=512 piece=28 setting=16 phase=arguments bytes=87443111024 MB=87443
RESULT form_phase T=1024 R=512 piece=28 setting=16 phase=zero_checks bytes=78855326864 MB=78855
RESULT form_phase T=1024 R=512 piece=28 setting=16 phase=products bytes=71336983712 MB=71337
RESULT form_phase T=1024 R=512 piece=28 setting=16 phase=batching_request bytes=66463202448 MB=66463
RESULT form_phase T=1024 R=512 piece=28 setting=16 phase=batching_R bytes=66463202448 MB=66463
RESULT form_phase T=1024 R=512 piece=28 setting=16 phase=opening_request bytes=65255244240 MB=65255
RESULT form_phase T=1024 R=512 piece=28 setting=16 phase=opening_R bytes=9960027392 MB=9960
RESULT form_census T=1024 R=512 piece=28 setting=16 witness=card trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=32 cells_segments=18514 cells_elements=40931563662 cells_bytes=85294236784 held_cells_bytes=43653581936 again_bytes=7510949888 going_blocks=17 kept_segments_bytes=285212672 slot_bytes=2602540928 kept_for_again_bytes=3996466080 bytes_a_cell=2.0838 ys_bytes=7021264896 r_copy_bytes=8036286464 r_side_elements=2097107 r_side_bytes=8389272 count_bytes=35667976 totals_bytes=18351104 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479 claims_request=31789 claims_R=1530 units_request=28993 units_R=1171 arguments=196 tree_log=28 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT form_peak T=1024 R=512 piece=28 setting=16 bytes=87443111024 MB=87443 phase=arguments
$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card CARD_WITNESS=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 12
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=1387 elements=5878972416 bytes=5878972416
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=7649 elements=32572571648 bytes=65145143296
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=64 elements=167772160 bytes=335544320
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=256 elements=1140850688 bytes=4563402752
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=9158 elements=1171396750 bytes=9371174000
RESULT form_phase T=1024 R=512 piece=28 setting=12 phase=witness bytes=66249742608 MB=66250
RESULT form_phase T=1024 R=512 piece=28 setting=12 phase=commitment bytes=62605362448 MB=62605
RESULT form_phase T=1024 R=512 piece=28 setting=12 phase=arguments bytes=76429788400 MB=76430
RESULT form_phase T=1024 R=512 piece=28 setting=12 phase=zero_checks bytes=67842004240 MB=67842
RESULT form_phase T=1024 R=512 piece=28 setting=12 phase=products bytes=60323661088 MB=60324
RESULT form_phase T=1024 R=512 piece=28 setting=12 phase=batching_request bytes=56993383696 MB=56993
RESULT form_phase T=1024 R=512 piece=28 setting=12 phase=batching_R bytes=56993383696 MB=56993
RESULT form_phase T=1024 R=512 piece=28 setting=12 phase=opening_request bytes=55785425488 MB=55785
RESULT form_phase T=1024 R=512 piece=28 setting=12 phase=opening_R bytes=9960027392 MB=9960
RESULT form_census T=1024 R=512 piece=28 setting=12 witness=card trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=32 cells_segments=18514 cells_elements=40931563662 cells_bytes=85294236784 held_cells_bytes=33243418224 again_bytes=7510949888 going_blocks=21 kept_segments_bytes=352321536 slot_bytes=2602540928 kept_for_again_bytes=4936811040 bytes_a_cell=2.0838 ys_bytes=5477761024 r_copy_bytes=8036286464 r_side_elements=2097107 r_side_bytes=8389272 count_bytes=35667976 totals_bytes=18351104 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479 claims_request=31789 claims_R=1530 units_request=28993 units_R=1171 arguments=196 tree_log=28 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT form_peak T=1024 R=512 piece=28 setting=12 bytes=76429788400 MB=76430 phase=arguments
$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card CARD_WITNESS=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 8
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=1387 elements=5878972416 bytes=5878972416
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=7649 elements=32572571648 bytes=65145143296
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=64 elements=167772160 bytes=335544320
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=256 elements=1140850688 bytes=4563402752
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=9158 elements=1171396750 bytes=9371174000
RESULT form_phase T=1024 R=512 piece=28 setting=8 phase=witness bytes=55236419984 MB=55236
RESULT form_phase T=1024 R=512 piece=28 setting=8 phase=commitment bytes=51592039824 MB=51592
RESULT form_phase T=1024 R=512 piece=28 setting=8 phase=arguments bytes=65416465776 MB=65416
RESULT form_phase T=1024 R=512 piece=28 setting=8 phase=zero_checks bytes=56828681616 MB=56829
RESULT form_phase T=1024 R=512 piece=28 setting=8 phase=products bytes=49310338464 MB=49310
RESULT form_phase T=1024 R=512 piece=28 setting=8 phase=batching_request bytes=47523564944 MB=47524
RESULT form_phase T=1024 R=512 piece=28 setting=8 phase=batching_R bytes=47523564944 MB=47524
RESULT form_phase T=1024 R=512 piece=28 setting=8 phase=opening_request bytes=46315606736 MB=46316
RESULT form_phase T=1024 R=512 piece=28 setting=8 phase=opening_R bytes=9960027392 MB=9960
RESULT form_census T=1024 R=512 piece=28 setting=8 witness=card trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=32 cells_segments=18514 cells_elements=40931563662 cells_bytes=85294236784 held_cells_bytes=22833254512 again_bytes=7510949888 going_blocks=25 kept_segments_bytes=419430400 slot_bytes=2602540928 kept_for_again_bytes=5877156000 bytes_a_cell=2.0838 ys_bytes=3934257152 r_copy_bytes=8036286464 r_side_elements=2097107 r_side_bytes=8389272 count_bytes=35667976 totals_bytes=18351104 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479 claims_request=31789 claims_R=1530 units_request=28993 units_R=1171 arguments=196 tree_log=28 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT form_peak T=1024 R=512 piece=28 setting=8 bytes=65416465776 MB=65416 phase=arguments
$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card CARD_WITNESS=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 2
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=1387 elements=5878972416 bytes=5878972416
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=7649 elements=32572571648 bytes=65145143296
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=64 elements=167772160 bytes=335544320
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=256 elements=1140850688 bytes=4563402752
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=9158 elements=1171396750 bytes=9371174000
RESULT form_phase T=1024 R=512 piece=28 setting=2 phase=witness bytes=38716436048 MB=38716
RESULT form_phase T=1024 R=512 piece=28 setting=2 phase=commitment bytes=35072055888 MB=35072
RESULT form_phase T=1024 R=512 piece=28 setting=2 phase=arguments bytes=48896481840 MB=48896
RESULT form_phase T=1024 R=512 piece=28 setting=2 phase=zero_checks bytes=40308697680 MB=40309
RESULT form_phase T=1024 R=512 piece=28 setting=2 phase=products bytes=32790354528 MB=32790
RESULT form_phase T=1024 R=512 piece=28 setting=2 phase=batching_request bytes=33318836816 MB=33319
RESULT form_phase T=1024 R=512 piece=28 setting=2 phase=batching_R bytes=33318836816 MB=33319
RESULT form_phase T=1024 R=512 piece=28 setting=2 phase=opening_request bytes=32110878608 MB=32111
RESULT form_phase T=1024 R=512 piece=28 setting=2 phase=opening_R bytes=9960027392 MB=9960
RESULT form_census T=1024 R=512 piece=28 setting=2 witness=card trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=32 cells_segments=18514 cells_elements=40931563662 cells_bytes=85294236784 held_cells_bytes=7218008944 again_bytes=7510949888 going_blocks=31 kept_segments_bytes=520093696 slot_bytes=2602540928 kept_for_again_bytes=7287673440 bytes_a_cell=2.0838 ys_bytes=1619001344 r_copy_bytes=8036286464 r_side_elements=2097107 r_side_bytes=8389272 count_bytes=35667976 totals_bytes=18351104 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479 claims_request=31789 claims_R=1530 units_request=28993 units_R=1171 arguments=196 tree_log=28 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT form_peak T=1024 R=512 piece=28 setting=2 bytes=48896481840 MB=48896 phase=arguments
M39 LAPTOP DONE
```

## The figures

`python3 -I model/m39_census.py` (derived; the card's peaks projected):

```text
== 1. The census held to the engine's own count: Llama 3.2 1B, 16 + 16 tokens, a piece of 2^22, the trees and the witness the table's, the exceptions' log 5 (the census derived; the count measured on the laptop's host build)
  every block held: census 5,303,883,824 B (commitment), count 5,303,801,008 B: 1.00002 of it, within 5%
  2 blocks held: census 5,795,565,456 B (commitment), count 5,702,023,872 B: 1.01640 of it, within 5%
== 2. The requests of 512 + 512 tokens at a piece of 2^28 on an H200 (derived; the card's peaks projected): the engine's peak, with the process's own 9.1 GB (Gemma 3 270M's), and with SP1's server beside, 28.6 GB (M38's census, from M32's and M36's records); the line 132.1 GB and the limit 146.8 GB (assumed)
  Llama 3.1 8B, 32 blocks held (every block): the engine 123.8 GB (arguments; the products' outputs on the card 13.2 GB); the card 132.8 GB (0.905 of the limit, above the line, under the limit); with SP1's server beside 161.4 GB (1.099 of the limit, ABOVE both lines)
  Llama 3.1 8B, 31 blocks held: the engine 128.7 GB (arguments; the products' outputs on the card 12.8 GB); the card 137.8 GB (0.939 of the limit, above the line, under the limit); with SP1's server beside 166.4 GB (1.134 of the limit, ABOVE both lines)
  Llama 3.1 8B, 28 blocks held: the engine 120.5 GB (arguments; the products' outputs on the card 11.7 GB); the card 129.6 GB (0.883 of the limit, under the line); with SP1's server beside 158.1 GB (1.077 of the limit, ABOVE both lines)
  Llama 3.1 8B, 25 blocks held: the engine 112.2 GB (arguments; the products' outputs on the card 10.5 GB); the card 121.3 GB (0.826 of the limit, under the line); with SP1's server beside 149.9 GB (1.021 of the limit, ABOVE both lines)
  Llama 3.1 8B, 22 blocks held: the engine 104.0 GB (arguments; the products' outputs on the card 9.3 GB); the card 113.0 GB (0.770 of the limit, under the line); with SP1's server beside 141.6 GB (0.965 of the limit, above the line, under the limit)
  Llama 3.1 8B, 20 blocks held: the engine 98.5 GB (arguments; the products' outputs on the card 8.6 GB); the card 107.5 GB (0.733 of the limit, under the line); with SP1's server beside 136.1 GB (0.927 of the limit, above the line, under the limit)
  Llama 3.1 8B, 19 blocks held: the engine 95.7 GB (arguments; the products' outputs on the card 8.2 GB); the card 104.8 GB (0.714 of the limit, under the line); with SP1's server beside 133.4 GB (0.908 of the limit, above the line, under the limit)
  Llama 3.1 8B, 18 blocks held: the engine 92.9 GB (arguments; the products' outputs on the card 7.8 GB); the card 102.0 GB (0.695 of the limit, under the line); with SP1's server beside 130.6 GB (0.890 of the limit, under the line)
  Llama 3.1 8B, 17 blocks held: the engine 90.2 GB (arguments; the products' outputs on the card 7.4 GB); the card 99.3 GB (0.676 of the limit, under the line); with SP1's server beside 127.9 GB (0.871 of the limit, under the line)
  Llama 3.1 8B, 16 blocks held: the engine 87.4 GB (arguments; the products' outputs on the card 7.0 GB); the card 96.5 GB (0.657 of the limit, under the line); with SP1's server beside 125.1 GB (0.852 of the limit, under the line)
  Llama 3.1 8B, 12 blocks held: the engine 76.4 GB (arguments; the products' outputs on the card 5.5 GB); the card 85.5 GB (0.582 of the limit, under the line); with SP1's server beside 114.1 GB (0.777 of the limit, under the line)
  Llama 3.1 8B, 8 blocks held: the engine 65.4 GB (arguments; the products' outputs on the card 3.9 GB); the card 74.5 GB (0.507 of the limit, under the line); with SP1's server beside 103.1 GB (0.702 of the limit, under the line)
  Llama 3.1 8B, 2 blocks held: the engine 48.9 GB (arguments; the products' outputs on the card 1.6 GB); the card 58.0 GB (0.395 of the limit, under the line); with SP1's server beside 86.6 GB (0.590 of the limit, under the line)
  Llama 3.2 1B, 16 blocks held (every block): the engine 52.6 GB (arguments; the products' outputs on the card 5.0 GB); the card 61.7 GB (0.420 of the limit, under the line); with SP1's server beside 90.3 GB (0.615 of the limit, under the line)
  Llama 3.2 1B, 8 blocks held: the engine 42.4 GB (arguments; the products' outputs on the card 2.9 GB); the card 51.5 GB (0.351 of the limit, under the line); with SP1's server beside 80.1 GB (0.546 of the limit, under the line)
  Llama 3.2 1B, 2 blocks held: the engine 30.9 GB (arguments; the products' outputs on the card 1.3 GB); the card 40.0 GB (0.272 of the limit, under the line); with SP1's server beside 68.6 GB (0.467 of the limit, under the line)
  Llama 3.1 8B, SP1's server not beside: the most blocks held under the line 28, under the limit 32 (of the settings counted)
  Llama 3.1 8B, SP1's server beside: the most blocks held under the line 18, under the limit 22 (of the settings counted)
== 3. Llama 3.1 8B with every block held: 123.8 GB with the card's witness against 110.6 GB with the CPUs' (M38's census): 13.2 GB more, the products' outputs held on the card, 13.2 GB (derived)
```

`python3 -I model/m39_plan.py` (projected):

```text
== The GPU-hours of milestone M39's run on one H200 (scripts/m39-gpu.sh), projected
   6.8 min (5.2 to 14.8)  set-up: the machine, the upload, Rust, SP1's server, the build  (M36's 4.75 min, measured, + ASSUMED upload of the weights)
  31.6 min (21.3 to 48.6)  the card's check, Llama 3's form  (M36's trees 222 s and witness 9 s (measured); the laptop's witness 18 s and engine 234 s (measured on the laptop) x ASSUMED machine + card_table; 2 x the CPU prover's R 92.665 s and proof 208.236 s (M30, laptop) x ASSUMED machine; 7 x M32's 44.879 s x ASSUMED program + ASSUMED start; M32's CPUs' witness 75.432 s x ASSUMED witness_512)
   1.8 min (1.8 to 1.8)  Llama 3.2 1B's R committed  (M32's 106.07 s, measured)
   3.7 min (3.2 to 5.2)  its request of 16 + 16 tokens, four ways  (4 x M32's 44.879 s on the H200 x ASSUMED program + ASSUMED start)
   7.1 min (6.1 to 12.9)  its request of 512 + 512 tokens, three ways  (M32's 171.12 s with the CPUs' witness x ASSUMED program; less its witness 75.432 s plus ASSUMED card_witness_s; the same x ASSUMED blocks_n)
   3.3 min (2.8 to 5.5)  a session of it at all  (the card's way, M32's SP1 step 55.66 s (measured) and ASSUMED load)
   1.4 min (1.4 to 1.4)  the results copied off, the machine deleted  (M36's 86 s, measured)
TOTAL 0.93 GPU-hours (0.70 to 1.50), projected: 56 min (42 to 90)
A STOP at the card's check: 0.66 GPU-hours (0.47 to 1.08), projected
ASSUMED: upload_s 120 (30 to 600); machine 1 (0.6 to 1.5); card_table 0.5 (0.2 to 1); program 1 (0.95 to 1.3); start_s 10 (5 to 20); witness_512 4 (2 to 8); card_witness_s 15 (5 to 60); blocks_n 1.3 (1.1 to 2); session_load_s 30 (15 to 90)
```
