# Record of milestone M38's census: a card's memory with every cell at its class by form

**State, 18 Dec 2026: done on the laptop. Nothing was run on a card.** Milestone M38 is on the way to item 4d of
stage 4, larger models ([`../../plan/ROADMAP.md`](../../plan/ROADMAP.md)): the card's engine (`crates/tensor-card`)
holds what a request's proof needs in less memory, and gives the same proof, word for word. Its first part, of this
record, keeps every cell of the request at its class by form (a byte, two or four, or a whole word, by its kind and
column: `crates/tensor/model-prove/src/widths.rs`), `R` as a copy of its int8 entries and a side table, and every
block on the card; it makes each column of the request again where the batching and the openings read it, binds the
products' operands and takes `R`'s queried rows by int8 products on the card, and keeps the counts there through the
witness. Its second part holds N of GPT-2's blocks at once and makes each other block again where a pass reads it
(`Memory::Blocks`). The guest program is M37's, unchanged.

This record runs `tensor model-memory-form` (`crates/tensor-host/src/memory.rs`), which counts what the engine's
buffers hold at once, phase by phase, from a model's description and the request's size alone: no witness and no
weights. It holds the census to the engine's own count on GPT-2 124M's request of 16 + 16 tokens, every block held and
2 blocks, then counts the four models' requests of 512 + 512 tokens. It was run for the first part before its commit,
and again for the second before its commit: the transcript below is the second run's. The first run's figures of fewer
blocks held, which counted a block that goes at its whole size, are in [`../log.md`](../log.md) (18 Dec 2026, the
first part); the second part's entry there gives the change.

0 GPU-hours. Gemma 3 270M is Google's model, released under the Gemma Terms of Use
(https://ai.google.dev/gemma/terms); `scripts/m10-setup.sh` downloads it, and whoever runs that script is bound by
them. Llama 3.2 1B and Llama 3.1 8B are Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community License
Agreements, each with Meta's acceptable use policy; `scripts/m30-setup.sh` downloads them from Meta's repositories,
and whoever runs that script is bound by them. Their descriptions alone were read here, not their weights.

No security claim is made for anything in this record. Nothing here says that the tensor proof, a digest or a check
is sound or secure. The census is of memory: it says nothing of a proof's time on a card, and nothing here was run on
one.

Every number below is graded:
- **measured**: the engine's own count of its buffers (`BUFS_PEAK`, `BUFS_SCOPE`), on the host's build of the card's
  passes, with its command in the transcript below; the records' figures that `model/m38_census.py` reads (the
  samples of nvidia-smi and the engine's peaks of M32's and M36's runs on an H200);
- **derived**: the census's lines, by `tensor model-memory-form` from the statement, GPT-2 124M's with 2 blocks held
  among them; every sum, ratio and line of `model/m38_census.py`;
- **projected**: a census of Llama 3.1 8B with fewer blocks held (the card makes GPT-2's blocks again only), and the
  card's peak of a model with SP1's server beside, whose memory was measured at GPT-2 124M's guest only.

Words used below. **A class** is how the engine holds a cell: `I8` a byte, `U16` and `I16` two, `I32` four, `W64` a
whole word of 8 bytes. **A phase** is a part of the proof as the census counts it; the engine's count gives the high
mark under each of its scopes (`crates/tensor-card/src/profile.rs`, `SCOPES`), which `model/m38_census.py` sets beside
the phases. **M36's way** is the card's layout, its count, the trees and GPT-2's witness made by the card's table, as
milestone M36 ran them; **M38's way** is that with the memory of M38. **The process's own** is what the prover's
process holds on a card beyond the engine's buffers; **SP1's server** is the card memory of SP1's prover running
beside it. **The piece** is the largest number of lookups one argument holds. **The setting N** holds N blocks at once:
the blocks before the N-th for the whole proof, and one slot that each other block takes in turn, made again from its
weights and the stream before it, which the engine keeps on the card.

## What was found

- **The census holds to the engine's own count.** On GPT-2 124M's request of 16 + 16 tokens at a piece of 2^22, M38's
  way, the census's peak is 3,694,317,992 bytes and the count's 3,694,232,168: 1.00002 of it, inside the margin of
  5 % stated before the count was measured. Every phase but the witness is within 0.018 % of the count's scopes that
  hold it; the witness's is 0.953 of its scope, the census leaving out the buffers of the table's witness itself
  (GPT-2 124M's weights and activations as it makes the cells). At this size the witness is not the peak.
- **On that request M38's way holds 0.592 of M36's at once**: 3.69 GB against 6.24 GB (both measured on the laptop's
  host build of the card's passes; the ratio derived).
- **The census with 2 blocks held holds to the engine's own count of that way.** On the same request, 2 blocks held,
  the census's peak is 3,689,774,920 bytes and the count's 3,663,892,968: 1.00706 of it, inside the same margin of
  5 %, stated before this count was measured. At this size the commitment holds the peak, which the blocks held barely
  change: the count with 2 blocks held is 0.992 of every block held (derived). Of the request's 135.0 MB of cells the
  census holds 38.3 MB at once with 2 blocks; each of the 11 blocks that go keeps 7.24 MB on the card to be made
  again, its weights and the stream before it. The engine made those blocks again 87 times in all (the line MAKINGS,
  measured).
- **At 512 + 512 tokens and a piece of 2^28, every block held, the engine's peak** is 26.4 GB for GPT-2 124M, 29.4 GB
  for Gemma 3 270M, 47.6 GB for Llama 3.2 1B and 110.6 GB for Llama 3.1 8B (derived). The lookup arguments are the
  largest phase of three of them, the zero-checks of Gemma 3 270M's. A cell takes 2.069 bytes in GPT-2 124M's
  request, 2.119 in Gemma 3 270M's, 2.053 in Llama 3.2 1B's and 2.084 in Llama 3.1 8B's.
- **The card's other users, from the records** (derived from measured figures, each taken at the largest the records
  give): the process's own memory on the card beyond the engine's buffers, 9.1 GB (the most of M32's three requests:
  9.0, 9.1 and 7.1 GB); SP1's server beside the prover, 28.6 GB (M36's two sessions give 22.5 and 28.6 GB).
- **Against the card**, 140,000 MiB (146.8 GB) and a line a tenth below, 132.1 GB (both assumed): with the process's
  own, SP1's server not beside, the four models' peaks are 35.4, 38.5, 56.7 and 119.6 GB, all under the line. With
  SP1's server beside, GPT-2 124M's is 64.0 GB, Gemma 3 270M's 67.1 GB and Llama 3.2 1B's 85.3 GB, under the line, and
  Llama 3.1 8B's 148.2 GB, above both. Holding 25 of its 32 blocks would bring it under the line (130.2 GB), and 31
  under the limit (145.7 GB) (projected: the card makes GPT-2's blocks again only, and the census takes the rotated
  template's blocks made again from `R`'s int8 copy and the stream before each). GPT-2 124M with two blocks held: the
  engine's peak 21.4 GB, against 26.4 GB with every block held (derived).

## What was not measured, and what is left open

- Nothing ran on a card. The card's build of the new functions was checked by clang's syntax check only
  (`scripts/m20-local.sh`); the census's figures are of the engine's buffers as the host's build counts them.
- What the card's table makes itself (its encoder's scratch memory) is not in the census, as in M32's; the process's
  own memory on the card, which holds it, is taken from M32's samples.
- SP1's server was measured beside GPT-2 124M's guest only, and only with the engine's memory in the same samples:
  M36's record does not say at which moment each session's highest sample fell, and its two sessions differ by
  6.0 GB. Beside a larger model's guest it may hold more.
- The rotated models' exceptions at 512 + 512 tokens have no record: their census takes the most a proof may name,
  2^20, which holds more than their requests would.
- The setting N is built for GPT-2's template only. Llama 3.1 8B's figures with fewer blocks are projected: its blocks
  would be made again by a maker the card does not have, which the census takes to read the weights from `R`'s int8
  copy and to keep only the stream before each block.
- How often a block is made again at 512 + 512 tokens is not measured; on GPT-2 124M's request of 16 + 16 tokens with
  2 blocks held, 87 times for the 11 blocks that go.

## How it was run

On the laptop, an Apple M4 Pro with 14 cores and 24 GiB, on power, awake (`caffeinate -dimsu`), on the tree of M38's
second part before its commit (its parent `9cd9bd3`, the first part's commit):

```sh
(cd crates/tensor-host && cargo build --release --locked)
scripts/m38-census.sh crates/tensor-host/target/release/tensor   # 576 s, most of it the engine's count
python3 -I model/m38_census.py
```

## Transcript

The whole output of `scripts/m38-census.sh crates/tensor-host/target/release/tensor`, run again on the development
machine for the second part, in 576 s on 18 Dec 2026; it ended with exit code 0.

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
9cd9bd3

## 1. The census of GPT-2 124M's request of 16 + 16 tokens
$ DESCRIPTION=descriptions/gpt2-124m.txt CARD_TREES=card CARD_WITNESS=card LOG_E=8 crates/tensor-host/target/release/tensor model-memory-form 32 16 22 all
RESULT form_cells T=32 R=16 piece=22 class=I8 segments=732 elements=9092368 bytes=9092368
RESULT form_cells T=32 R=16 piece=22 class=U16 segments=3800 elements=48371088 bytes=96742176
RESULT form_cells T=32 R=16 piece=22 class=I16 segments=0 elements=0 bytes=0
RESULT form_cells T=32 R=16 piece=22 class=I32 segments=144 elements=1271808 bytes=5087232
RESULT form_cells T=32 R=16 piece=22 class=W64 segments=3636 elements=3011198 bytes=24089584
RESULT form_phase T=32 R=16 piece=22 setting=all phase=witness bytes=450944040 MB=451
RESULT form_phase T=32 R=16 piece=22 setting=all phase=commitment bytes=3694317992 MB=3694
RESULT form_phase T=32 R=16 piece=22 setting=all phase=arguments bytes=607310216 MB=607
RESULT form_phase T=32 R=16 piece=22 setting=all phase=zero_checks bytes=474142760 MB=474
RESULT form_phase T=32 R=16 piece=22 setting=all phase=products bytes=607310248 MB=607
RESULT form_phase T=32 R=16 piece=22 setting=all phase=batching_request bytes=3530674472 MB=3531
RESULT form_phase T=32 R=16 piece=22 setting=all phase=batching_R bytes=3530674472 MB=3531
RESULT form_phase T=32 R=16 piece=22 setting=all phase=opening_request bytes=2322716264 MB=2323
RESULT form_phase T=32 R=16 piece=22 setting=all phase=opening_R bytes=2053485960 MB=2053
RESULT form_census T=32 R=16 piece=22 setting=all witness=card trees=card tree_piece=22 log_e=8 log_e_from=record blocks=12 cells_segments=8312 cells_elements=61746462 cells_bytes=135011360 held_cells_bytes=135011360 again_bytes=0 going_blocks=0 kept_segments_bytes=0 slot_bytes=0 kept_for_again_bytes=0 bytes_a_cell=2.1865 ys_bytes=29425792 r_copy_bytes=134217728 r_side_elements=1131268 r_side_bytes=4525344 count_bytes=35405832 totals_bytes=1967104 request_log_n=28 request_h=24 request_columns=15 r_log_n=27 r_h=24 r_columns=8 claims_request=11936 claims_R=843 units_request=11913 units_R=817 arguments=27 tree_log=22 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT form_peak T=32 R=16 piece=22 setting=all bytes=3694317992 MB=3694 phase=commitment

## 2. The engine's own count on that request
$ (cd crates/tensor-card && cargo test --release --locked --test engine -- --ignored --exact the_memory_of_m38_on_gpt2_at_16_and_16 --nocapture)
test the_memory_of_m38_on_gpt2_at_16_and_16 has been running for over 60 seconds
R_COPY bytes 134217728 int8 123532032 side 1131268
MAKINGS the card's layout, count, trees and witness, the memory of M38 with 2 blocks held: blocks [1, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 8] by scope [("witness", 0), ("commitment", 11), ("trees' leaves", 11), ("lookup arguments", 0), ("zero-checks", 11), ("batching", 22), ("openings", 21), ("products", 11)]
R_COPY bytes 134217728 int8 123532032 side 1131268
BUFS_PEAK 6238386744 the card's layout, count, trees and witness
BUFS_SCOPE 922374624 witness: the card's layout, count, trees and witness
BUFS_SCOPE 5865358600 commitment: the card's layout, count, trees and witness
BUFS_SCOPE 2703179064 trees' leaves: the card's layout, count, trees and witness
BUFS_SCOPE 2778151576 lookup arguments: the card's layout, count, trees and witness
BUFS_SCOPE 2644984120 zero-checks: the card's layout, count, trees and witness
BUFS_SCOPE 6238386744 batching: the card's layout, count, trees and witness
BUFS_SCOPE 4896210808 openings: the card's layout, count, trees and witness
BUFS_SCOPE 0 products: the card's layout, count, trees and witness
BUFS_PEAK 3694232168 the card's layout, count, trees and witness, the memory of M38
BUFS_SCOPE 472977648 witness: the card's layout, count, trees and witness, the memory of M38
BUFS_SCOPE 3694232168 commitment: the card's layout, count, trees and witness, the memory of M38
BUFS_SCOPE 532251880 trees' leaves: the card's layout, count, trees and witness, the memory of M38
BUFS_SCOPE 607224392 lookup arguments: the card's layout, count, trees and witness, the memory of M38
BUFS_SCOPE 474056936 zero-checks: the card's layout, count, trees and witness, the memory of M38
BUFS_SCOPE 3530588648 batching: the card's layout, count, trees and witness, the memory of M38
BUFS_SCOPE 2322630440 openings: the card's layout, count, trees and witness, the memory of M38
BUFS_SCOPE 607224424 products: the card's layout, count, trees and witness, the memory of M38
BUFS_PEAK 3663892968 the card's layout, count, trees and witness, the memory of M38 with 2 blocks held
BUFS_SCOPE 420508816 witness: the card's layout, count, trees and witness, the memory of M38 with 2 blocks held
BUFS_SCOPE 3663892968 commitment: the card's layout, count, trees and witness, the memory of M38 with 2 blocks held
BUFS_SCOPE 501912680 trees' leaves: the card's layout, count, trees and witness, the memory of M38 with 2 blocks held
BUFS_SCOPE 576885192 lookup arguments: the card's layout, count, trees and witness, the memory of M38 with 2 blocks held
BUFS_SCOPE 443717736 zero-checks: the card's layout, count, trees and witness, the memory of M38 with 2 blocks held
BUFS_SCOPE 3514011368 batching: the card's layout, count, trees and witness, the memory of M38 with 2 blocks held
BUFS_SCOPE 2306053160 openings: the card's layout, count, trees and witness, the memory of M38 with 2 blocks held
BUFS_SCOPE 576885224 products: the card's layout, count, trees and witness, the memory of M38 with 2 blocks held
test the_memory_of_m38_on_gpt2_at_16_and_16 ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 7 filtered out; finished in 566.07s

## 3. The census of the four models' requests of 512 + 512 tokens

### GPT-2 124M, every block
$ DESCRIPTION=descriptions/gpt2-124m.txt CARD_TREES=card CARD_WITNESS=card LOG_E=12 crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 all
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=732 elements=565223936 bytes=565223936
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=3800 elements=2736370176 bytes=5472740352
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=0 elements=0 bytes=0
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=144 elements=132120576 bytes=528482304
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=3636 elements=90684014 bytes=725472112
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=witness bytes=12680852088 MB=12681
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=commitment bytes=12543565432 MB=12544
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=arguments bytes=26367991384 MB=26368
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=zero_checks bytes=13484191352 MB=13484
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=products bytes=9724993160 MB=9725
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=batching_request bytes=10687581816 MB=10688
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=batching_R bytes=10687581816 MB=10688
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=opening_request bytes=9479623608 MB=9480
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=opening_R bytes=2053485960 MB=2053
RESULT form_census T=1024 R=512 piece=28 setting=all witness=card trees=card tree_piece=22 log_e=12 log_e_from=record blocks=12 cells_segments=8312 cells_elements=3524398702 cells_bytes=7291918704 held_cells_bytes=7291918704 again_bytes=0 going_blocks=0 kept_segments_bytes=0 slot_bytes=0 kept_for_again_bytes=0 bytes_a_cell=2.0690 ys_bytes=1721765888 r_copy_bytes=134217728 r_side_elements=1131268 r_side_bytes=4525344 count_bytes=35405832 totals_bytes=1967104 request_log_n=32 request_h=24 request_columns=222 r_log_n=27 r_h=24 r_columns=8 claims_request=11890 claims_R=843 units_request=11252 units_R=817 arguments=27 tree_log=28 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT form_peak T=1024 R=512 piece=28 setting=all bytes=26367991384 MB=26368 phase=arguments

### GPT-2 124M, two blocks
$ DESCRIPTION=descriptions/gpt2-124m.txt CARD_TREES=card CARD_WITNESS=card LOG_E=12 crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 2
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=732 elements=565223936 bytes=565223936
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=3800 elements=2736370176 bytes=5472740352
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=0 elements=0 bytes=0
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=144 elements=132120576 bytes=528482304
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=3636 elements=90684014 bytes=725472112
RESULT form_phase T=1024 R=512 piece=28 setting=2 phase=witness bytes=7719721496 MB=7720
RESULT form_phase T=1024 R=512 piece=28 setting=2 phase=commitment bytes=7582434840 MB=7582
RESULT form_phase T=1024 R=512 piece=28 setting=2 phase=arguments bytes=21406860792 MB=21407
RESULT form_phase T=1024 R=512 piece=28 setting=2 phase=zero_checks bytes=8523060760 MB=8523
RESULT form_phase T=1024 R=512 piece=28 setting=2 phase=products bytes=4763862568 MB=4764
RESULT form_phase T=1024 R=512 piece=28 setting=2 phase=batching_request bytes=6816970264 MB=6817
RESULT form_phase T=1024 R=512 piece=28 setting=2 phase=batching_R bytes=6816970264 MB=6817
RESULT form_phase T=1024 R=512 piece=28 setting=2 phase=opening_request bytes=5609012056 MB=5609
RESULT form_phase T=1024 R=512 piece=28 setting=2 phase=opening_R bytes=2053485960 MB=2053
RESULT form_census T=1024 R=512 piece=28 setting=2 witness=card trees=card tree_piece=22 log_e=12 log_e_from=record blocks=12 cells_segments=8312 cells_elements=3524398702 cells_bytes=7291918704 held_cells_bytes=1684645104 again_bytes=1623457792 going_blocks=11 kept_segments_bytes=34603008 slot_bytes=560727360 kept_for_again_bytes=113204256 bytes_a_cell=2.0690 ys_bytes=631246848 r_copy_bytes=134217728 r_side_elements=1131268 r_side_bytes=4525344 count_bytes=35405832 totals_bytes=1967104 request_log_n=32 request_h=24 request_columns=222 r_log_n=27 r_h=24 r_columns=8 claims_request=11890 claims_R=843 units_request=11252 units_R=817 arguments=27 tree_log=28 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT form_peak T=1024 R=512 piece=28 setting=2 bytes=21406860792 MB=21407 phase=arguments

### Gemma 3 270M, every block
$ DESCRIPTION=descriptions/gemma-3-270m.txt CARD_TREES=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 all
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=788 elements=649854976 bytes=649854976
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=6062 elements=4673110016 bytes=9346220032
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=36 elements=23592960 bytes=47185920
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=108 elements=84934656 bytes=339738624
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=8546 elements=191398762 bytes=1531190096
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=witness bytes=26221524560 MB=26222
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=commitment bytes=15595856464 MB=15596
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=arguments bytes=29420282416 MB=29420
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=zero_checks bytes=29424530000 MB=29425
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=products bytes=14387896928 MB=14388
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=batching_request bytes=15461638736 MB=15462
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=batching_R bytes=15461638736 MB=15462
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=opening_request bytes=14253680528 MB=14254
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=opening_R bytes=2205271936 MB=2205
RESULT form_census T=1024 R=512 piece=28 setting=all witness=cpu trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=18 cells_segments=15540 cells_elements=5622891370 cells_bytes=11914189648 held_cells_bytes=11914189648 again_bytes=0 going_blocks=0 kept_segments_bytes=0 slot_bytes=0 kept_for_again_bytes=0 bytes_a_cell=2.1189 ys_bytes=0 r_copy_bytes=285212672 r_side_elements=1269571 r_side_bytes=5079224 count_bytes=35405832 totals_bytes=18220032 request_log_n=33 request_h=24 request_columns=353 r_log_n=29 r_h=24 r_columns=17 claims_request=21683 claims_R=1025 units_request=20217 units_R=789 arguments=27 tree_log=28 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
RESULT form_peak T=1024 R=512 piece=28 setting=all bytes=29424530000 MB=29425 phase=zero_checks

### Llama 3.2 1B, every block
$ DESCRIPTION=descriptions/llama-3.2-1b.txt CARD_TREES=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 all
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=539 elements=2108293120 bytes=2108293120
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=2945 elements=11271798784 bytes=22543597568
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=32 elements=41943040 bytes=83886080
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=96 elements=469762048 bytes=1879048192
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=4598 elements=320002446 bytes=2560019568
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=witness bytes=37455438320 MB=37455
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=commitment bytes=33811058160 MB=33811
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=arguments bytes=47635484112 MB=47635
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=zero_checks bytes=39047699952 MB=39048
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=products bytes=31529356800 MB=31529
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=batching_request bytes=33676840432 MB=33677
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=batching_R bytes=33676840432 MB=33677
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=opening_request bytes=32468882224 MB=32469
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=opening_R bytes=3159818752 MB=3160
RESULT form_census T=1024 R=512 piece=28 setting=all witness=cpu trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=16 cells_segments=8210 cells_elements=14211799438 cells_bytes=29174844528 held_cells_bytes=29174844528 again_bytes=0 going_blocks=0 kept_segments_bytes=0 slot_bytes=0 kept_for_again_bytes=0 bytes_a_cell=2.0529 ys_bytes=0 r_copy_bytes=1241513984 r_side_elements=827635 r_side_bytes=3311000 count_bytes=35667976 totals_bytes=18351104 request_log_n=34 request_h=24 request_columns=860 r_log_n=31 r_h=24 r_columns=74 claims_request=13597 claims_R=572 units_request=12275 units_R=433 arguments=84 tree_log=28 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
RESULT form_peak T=1024 R=512 piece=28 setting=all bytes=47635484112 MB=47635 phase=arguments

### Llama 3.1 8B, every block
$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 all
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=1387 elements=5878972416 bytes=5878972416
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=7649 elements=32572571648 bytes=65145143296
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=64 elements=167772160 bytes=335544320
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=256 elements=1140850688 bytes=4563402752
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=9158 elements=1171396750 bytes=9371174000
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=witness bytes=100375039216 MB=100375
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=commitment bytes=96730659056 MB=96731
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=arguments bytes=110555085008 MB=110555
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=zero_checks bytes=101967300848 MB=101967
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=products bytes=94448957696 MB=94449
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=batching_request bytes=96596441328 MB=96596
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=batching_R bytes=96596441328 MB=96596
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=opening_request bytes=95388483120 MB=95388
RESULT form_phase T=1024 R=512 piece=28 setting=all phase=opening_R bytes=9960027392 MB=9960
RESULT form_census T=1024 R=512 piece=28 setting=all witness=cpu trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=32 cells_segments=18514 cells_elements=40931563662 cells_bytes=85294236784 held_cells_bytes=85294236784 again_bytes=0 going_blocks=0 kept_segments_bytes=0 slot_bytes=0 kept_for_again_bytes=0 bytes_a_cell=2.0838 ys_bytes=0 r_copy_bytes=8036286464 r_side_elements=2097107 r_side_bytes=8389272 count_bytes=35667976 totals_bytes=18351104 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479 claims_request=31789 claims_R=1530 units_request=28993 units_R=1171 arguments=196 tree_log=28 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT form_peak T=1024 R=512 piece=28 setting=all bytes=110555085008 MB=110555 phase=arguments

### Llama 3.1 8B, 31 blocks
$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 31
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=1387 elements=5878972416 bytes=5878972416
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=7649 elements=32572571648 bytes=65145143296
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=64 elements=167772160 bytes=335544320
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=256 elements=1140850688 bytes=4563402752
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=9158 elements=1171396750 bytes=9371174000
RESULT form_phase T=1024 R=512 piece=28 setting=31 phase=witness bytes=97889938800 MB=97890
RESULT form_phase T=1024 R=512 piece=28 setting=31 phase=commitment bytes=94245558640 MB=94246
RESULT form_phase T=1024 R=512 piece=28 setting=31 phase=arguments bytes=108069984592 MB=108070
RESULT form_phase T=1024 R=512 piece=28 setting=31 phase=zero_checks bytes=99482200432 MB=99482
RESULT form_phase T=1024 R=512 piece=28 setting=31 phase=products bytes=91963857280 MB=91964
RESULT form_phase T=1024 R=512 piece=28 setting=31 phase=batching_request bytes=94111340912 MB=94111
RESULT form_phase T=1024 R=512 piece=28 setting=31 phase=batching_R bytes=94111340912 MB=94111
RESULT form_phase T=1024 R=512 piece=28 setting=31 phase=opening_request bytes=92903382704 MB=92903
RESULT form_phase T=1024 R=512 piece=28 setting=31 phase=opening_R bytes=9960027392 MB=9960
RESULT form_census T=1024 R=512 piece=28 setting=31 witness=cpu trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=32 cells_segments=18514 cells_elements=40931563662 cells_bytes=85294236784 held_cells_bytes=82691695856 again_bytes=83886080 going_blocks=2 kept_segments_bytes=33554432 slot_bytes=2602540928 kept_for_again_bytes=33554432 bytes_a_cell=2.0838 ys_bytes=0 r_copy_bytes=8036286464 r_side_elements=2097107 r_side_bytes=8389272 count_bytes=35667976 totals_bytes=18351104 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479 claims_request=31789 claims_R=1530 units_request=28993 units_R=1171 arguments=196 tree_log=28 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT form_peak T=1024 R=512 piece=28 setting=31 bytes=108069984592 MB=108070 phase=arguments

### Llama 3.1 8B, 30 blocks
$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 30
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=1387 elements=5878972416 bytes=5878972416
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=7649 elements=32572571648 bytes=65145143296
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=64 elements=167772160 bytes=335544320
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=256 elements=1140850688 bytes=4563402752
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=9158 elements=1171396750 bytes=9371174000
RESULT form_phase T=1024 R=512 piece=28 setting=30 phase=witness bytes=95304175088 MB=95304
RESULT form_phase T=1024 R=512 piece=28 setting=30 phase=commitment bytes=91659794928 MB=91660
RESULT form_phase T=1024 R=512 piece=28 setting=30 phase=arguments bytes=105484220880 MB=105484
RESULT form_phase T=1024 R=512 piece=28 setting=30 phase=zero_checks bytes=96896436720 MB=96896
RESULT form_phase T=1024 R=512 piece=28 setting=30 phase=products bytes=89378093568 MB=89378
RESULT form_phase T=1024 R=512 piece=28 setting=30 phase=batching_request bytes=91525577200 MB=91526
RESULT form_phase T=1024 R=512 piece=28 setting=30 phase=batching_R bytes=91525577200 MB=91526
RESULT form_phase T=1024 R=512 piece=28 setting=30 phase=opening_request bytes=90317618992 MB=90318
RESULT form_phase T=1024 R=512 piece=28 setting=30 phase=opening_R bytes=9960027392 MB=9960
RESULT form_census T=1024 R=512 piece=28 setting=30 witness=cpu trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=32 cells_segments=18514 cells_elements=40931563662 cells_bytes=85294236784 held_cells_bytes=80089154928 again_bytes=83886080 going_blocks=3 kept_segments_bytes=50331648 slot_bytes=2602540928 kept_for_again_bytes=50331648 bytes_a_cell=2.0838 ys_bytes=0 r_copy_bytes=8036286464 r_side_elements=2097107 r_side_bytes=8389272 count_bytes=35667976 totals_bytes=18351104 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479 claims_request=31789 claims_R=1530 units_request=28993 units_R=1171 arguments=196 tree_log=28 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT form_peak T=1024 R=512 piece=28 setting=30 bytes=105484220880 MB=105484 phase=arguments

### Llama 3.1 8B, 29 blocks
$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 29
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=1387 elements=5878972416 bytes=5878972416
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=7649 elements=32572571648 bytes=65145143296
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=64 elements=167772160 bytes=335544320
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=256 elements=1140850688 bytes=4563402752
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=9158 elements=1171396750 bytes=9371174000
RESULT form_phase T=1024 R=512 piece=28 setting=29 phase=witness bytes=92718411376 MB=92718
RESULT form_phase T=1024 R=512 piece=28 setting=29 phase=commitment bytes=89074031216 MB=89074
RESULT form_phase T=1024 R=512 piece=28 setting=29 phase=arguments bytes=102898457168 MB=102898
RESULT form_phase T=1024 R=512 piece=28 setting=29 phase=zero_checks bytes=94310673008 MB=94311
RESULT form_phase T=1024 R=512 piece=28 setting=29 phase=products bytes=86792329856 MB=86792
RESULT form_phase T=1024 R=512 piece=28 setting=29 phase=batching_request bytes=88939813488 MB=88940
RESULT form_phase T=1024 R=512 piece=28 setting=29 phase=batching_R bytes=88939813488 MB=88940
RESULT form_phase T=1024 R=512 piece=28 setting=29 phase=opening_request bytes=87731855280 MB=87732
RESULT form_phase T=1024 R=512 piece=28 setting=29 phase=opening_R bytes=9960027392 MB=9960
RESULT form_census T=1024 R=512 piece=28 setting=29 witness=cpu trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=32 cells_segments=18514 cells_elements=40931563662 cells_bytes=85294236784 held_cells_bytes=77486614000 again_bytes=83886080 going_blocks=4 kept_segments_bytes=67108864 slot_bytes=2602540928 kept_for_again_bytes=67108864 bytes_a_cell=2.0838 ys_bytes=0 r_copy_bytes=8036286464 r_side_elements=2097107 r_side_bytes=8389272 count_bytes=35667976 totals_bytes=18351104 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479 claims_request=31789 claims_R=1530 units_request=28993 units_R=1171 arguments=196 tree_log=28 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT form_peak T=1024 R=512 piece=28 setting=29 bytes=102898457168 MB=102898 phase=arguments

### Llama 3.1 8B, 28 blocks
$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 28
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=1387 elements=5878972416 bytes=5878972416
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=7649 elements=32572571648 bytes=65145143296
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=64 elements=167772160 bytes=335544320
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=256 elements=1140850688 bytes=4563402752
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=9158 elements=1171396750 bytes=9371174000
RESULT form_phase T=1024 R=512 piece=28 setting=28 phase=witness bytes=90132647664 MB=90133
RESULT form_phase T=1024 R=512 piece=28 setting=28 phase=commitment bytes=86488267504 MB=86488
RESULT form_phase T=1024 R=512 piece=28 setting=28 phase=arguments bytes=100312693456 MB=100313
RESULT form_phase T=1024 R=512 piece=28 setting=28 phase=zero_checks bytes=91724909296 MB=91725
RESULT form_phase T=1024 R=512 piece=28 setting=28 phase=products bytes=84206566144 MB=84207
RESULT form_phase T=1024 R=512 piece=28 setting=28 phase=batching_request bytes=86354049776 MB=86354
RESULT form_phase T=1024 R=512 piece=28 setting=28 phase=batching_R bytes=86354049776 MB=86354
RESULT form_phase T=1024 R=512 piece=28 setting=28 phase=opening_request bytes=85146091568 MB=85146
RESULT form_phase T=1024 R=512 piece=28 setting=28 phase=opening_R bytes=9960027392 MB=9960
RESULT form_census T=1024 R=512 piece=28 setting=28 witness=cpu trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=32 cells_segments=18514 cells_elements=40931563662 cells_bytes=85294236784 held_cells_bytes=74884073072 again_bytes=83886080 going_blocks=5 kept_segments_bytes=83886080 slot_bytes=2602540928 kept_for_again_bytes=83886080 bytes_a_cell=2.0838 ys_bytes=0 r_copy_bytes=8036286464 r_side_elements=2097107 r_side_bytes=8389272 count_bytes=35667976 totals_bytes=18351104 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479 claims_request=31789 claims_R=1530 units_request=28993 units_R=1171 arguments=196 tree_log=28 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT form_peak T=1024 R=512 piece=28 setting=28 bytes=100312693456 MB=100313 phase=arguments

### Llama 3.1 8B, 27 blocks
$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 27
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=1387 elements=5878972416 bytes=5878972416
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=7649 elements=32572571648 bytes=65145143296
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=64 elements=167772160 bytes=335544320
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=256 elements=1140850688 bytes=4563402752
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=9158 elements=1171396750 bytes=9371174000
RESULT form_phase T=1024 R=512 piece=28 setting=27 phase=witness bytes=87546883952 MB=87547
RESULT form_phase T=1024 R=512 piece=28 setting=27 phase=commitment bytes=83902503792 MB=83903
RESULT form_phase T=1024 R=512 piece=28 setting=27 phase=arguments bytes=97726929744 MB=97727
RESULT form_phase T=1024 R=512 piece=28 setting=27 phase=zero_checks bytes=89139145584 MB=89139
RESULT form_phase T=1024 R=512 piece=28 setting=27 phase=products bytes=81620802432 MB=81621
RESULT form_phase T=1024 R=512 piece=28 setting=27 phase=batching_request bytes=83768286064 MB=83768
RESULT form_phase T=1024 R=512 piece=28 setting=27 phase=batching_R bytes=83768286064 MB=83768
RESULT form_phase T=1024 R=512 piece=28 setting=27 phase=opening_request bytes=82560327856 MB=82560
RESULT form_phase T=1024 R=512 piece=28 setting=27 phase=opening_R bytes=9960027392 MB=9960
RESULT form_census T=1024 R=512 piece=28 setting=27 witness=cpu trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=32 cells_segments=18514 cells_elements=40931563662 cells_bytes=85294236784 held_cells_bytes=72281532144 again_bytes=83886080 going_blocks=6 kept_segments_bytes=100663296 slot_bytes=2602540928 kept_for_again_bytes=100663296 bytes_a_cell=2.0838 ys_bytes=0 r_copy_bytes=8036286464 r_side_elements=2097107 r_side_bytes=8389272 count_bytes=35667976 totals_bytes=18351104 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479 claims_request=31789 claims_R=1530 units_request=28993 units_R=1171 arguments=196 tree_log=28 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT form_peak T=1024 R=512 piece=28 setting=27 bytes=97726929744 MB=97727 phase=arguments

### Llama 3.1 8B, 26 blocks
$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 26
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=1387 elements=5878972416 bytes=5878972416
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=7649 elements=32572571648 bytes=65145143296
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=64 elements=167772160 bytes=335544320
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=256 elements=1140850688 bytes=4563402752
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=9158 elements=1171396750 bytes=9371174000
RESULT form_phase T=1024 R=512 piece=28 setting=26 phase=witness bytes=84961120240 MB=84961
RESULT form_phase T=1024 R=512 piece=28 setting=26 phase=commitment bytes=81316740080 MB=81317
RESULT form_phase T=1024 R=512 piece=28 setting=26 phase=arguments bytes=95141166032 MB=95141
RESULT form_phase T=1024 R=512 piece=28 setting=26 phase=zero_checks bytes=86553381872 MB=86553
RESULT form_phase T=1024 R=512 piece=28 setting=26 phase=products bytes=79035038720 MB=79035
RESULT form_phase T=1024 R=512 piece=28 setting=26 phase=batching_request bytes=81182522352 MB=81183
RESULT form_phase T=1024 R=512 piece=28 setting=26 phase=batching_R bytes=81182522352 MB=81183
RESULT form_phase T=1024 R=512 piece=28 setting=26 phase=opening_request bytes=79974564144 MB=79975
RESULT form_phase T=1024 R=512 piece=28 setting=26 phase=opening_R bytes=9960027392 MB=9960
RESULT form_census T=1024 R=512 piece=28 setting=26 witness=cpu trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=32 cells_segments=18514 cells_elements=40931563662 cells_bytes=85294236784 held_cells_bytes=69678991216 again_bytes=83886080 going_blocks=7 kept_segments_bytes=117440512 slot_bytes=2602540928 kept_for_again_bytes=117440512 bytes_a_cell=2.0838 ys_bytes=0 r_copy_bytes=8036286464 r_side_elements=2097107 r_side_bytes=8389272 count_bytes=35667976 totals_bytes=18351104 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479 claims_request=31789 claims_R=1530 units_request=28993 units_R=1171 arguments=196 tree_log=28 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT form_peak T=1024 R=512 piece=28 setting=26 bytes=95141166032 MB=95141 phase=arguments

### Llama 3.1 8B, 25 blocks
$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 25
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=1387 elements=5878972416 bytes=5878972416
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=7649 elements=32572571648 bytes=65145143296
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=64 elements=167772160 bytes=335544320
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=256 elements=1140850688 bytes=4563402752
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=9158 elements=1171396750 bytes=9371174000
RESULT form_phase T=1024 R=512 piece=28 setting=25 phase=witness bytes=82375356528 MB=82375
RESULT form_phase T=1024 R=512 piece=28 setting=25 phase=commitment bytes=78730976368 MB=78731
RESULT form_phase T=1024 R=512 piece=28 setting=25 phase=arguments bytes=92555402320 MB=92555
RESULT form_phase T=1024 R=512 piece=28 setting=25 phase=zero_checks bytes=83967618160 MB=83968
RESULT form_phase T=1024 R=512 piece=28 setting=25 phase=products bytes=76449275008 MB=76449
RESULT form_phase T=1024 R=512 piece=28 setting=25 phase=batching_request bytes=78596758640 MB=78597
RESULT form_phase T=1024 R=512 piece=28 setting=25 phase=batching_R bytes=78596758640 MB=78597
RESULT form_phase T=1024 R=512 piece=28 setting=25 phase=opening_request bytes=77388800432 MB=77389
RESULT form_phase T=1024 R=512 piece=28 setting=25 phase=opening_R bytes=9960027392 MB=9960
RESULT form_census T=1024 R=512 piece=28 setting=25 witness=cpu trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=32 cells_segments=18514 cells_elements=40931563662 cells_bytes=85294236784 held_cells_bytes=67076450288 again_bytes=83886080 going_blocks=8 kept_segments_bytes=134217728 slot_bytes=2602540928 kept_for_again_bytes=134217728 bytes_a_cell=2.0838 ys_bytes=0 r_copy_bytes=8036286464 r_side_elements=2097107 r_side_bytes=8389272 count_bytes=35667976 totals_bytes=18351104 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479 claims_request=31789 claims_R=1530 units_request=28993 units_R=1171 arguments=196 tree_log=28 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT form_peak T=1024 R=512 piece=28 setting=25 bytes=92555402320 MB=92555 phase=arguments

### Llama 3.1 8B, 24 blocks
$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 24
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=1387 elements=5878972416 bytes=5878972416
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=7649 elements=32572571648 bytes=65145143296
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=64 elements=167772160 bytes=335544320
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=256 elements=1140850688 bytes=4563402752
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=9158 elements=1171396750 bytes=9371174000
RESULT form_phase T=1024 R=512 piece=28 setting=24 phase=witness bytes=79789592816 MB=79790
RESULT form_phase T=1024 R=512 piece=28 setting=24 phase=commitment bytes=76145212656 MB=76145
RESULT form_phase T=1024 R=512 piece=28 setting=24 phase=arguments bytes=89969638608 MB=89970
RESULT form_phase T=1024 R=512 piece=28 setting=24 phase=zero_checks bytes=81381854448 MB=81382
RESULT form_phase T=1024 R=512 piece=28 setting=24 phase=products bytes=73863511296 MB=73864
RESULT form_phase T=1024 R=512 piece=28 setting=24 phase=batching_request bytes=76010994928 MB=76011
RESULT form_phase T=1024 R=512 piece=28 setting=24 phase=batching_R bytes=76010994928 MB=76011
RESULT form_phase T=1024 R=512 piece=28 setting=24 phase=opening_request bytes=74803036720 MB=74803
RESULT form_phase T=1024 R=512 piece=28 setting=24 phase=opening_R bytes=9960027392 MB=9960
RESULT form_census T=1024 R=512 piece=28 setting=24 witness=cpu trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=32 cells_segments=18514 cells_elements=40931563662 cells_bytes=85294236784 held_cells_bytes=64473909360 again_bytes=83886080 going_blocks=9 kept_segments_bytes=150994944 slot_bytes=2602540928 kept_for_again_bytes=150994944 bytes_a_cell=2.0838 ys_bytes=0 r_copy_bytes=8036286464 r_side_elements=2097107 r_side_bytes=8389272 count_bytes=35667976 totals_bytes=18351104 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479 claims_request=31789 claims_R=1530 units_request=28993 units_R=1171 arguments=196 tree_log=28 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT form_peak T=1024 R=512 piece=28 setting=24 bytes=89969638608 MB=89970 phase=arguments

### Llama 3.1 8B, 22 blocks
$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 22
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=1387 elements=5878972416 bytes=5878972416
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=7649 elements=32572571648 bytes=65145143296
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=64 elements=167772160 bytes=335544320
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=256 elements=1140850688 bytes=4563402752
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=9158 elements=1171396750 bytes=9371174000
RESULT form_phase T=1024 R=512 piece=28 setting=22 phase=witness bytes=74618065392 MB=74618
RESULT form_phase T=1024 R=512 piece=28 setting=22 phase=commitment bytes=70973685232 MB=70974
RESULT form_phase T=1024 R=512 piece=28 setting=22 phase=arguments bytes=84798111184 MB=84798
RESULT form_phase T=1024 R=512 piece=28 setting=22 phase=zero_checks bytes=76210327024 MB=76210
RESULT form_phase T=1024 R=512 piece=28 setting=22 phase=products bytes=68691983872 MB=68692
RESULT form_phase T=1024 R=512 piece=28 setting=22 phase=batching_request bytes=70839467504 MB=70839
RESULT form_phase T=1024 R=512 piece=28 setting=22 phase=batching_R bytes=70839467504 MB=70839
RESULT form_phase T=1024 R=512 piece=28 setting=22 phase=opening_request bytes=69631509296 MB=69632
RESULT form_phase T=1024 R=512 piece=28 setting=22 phase=opening_R bytes=9960027392 MB=9960
RESULT form_census T=1024 R=512 piece=28 setting=22 witness=cpu trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=32 cells_segments=18514 cells_elements=40931563662 cells_bytes=85294236784 held_cells_bytes=59268827504 again_bytes=83886080 going_blocks=11 kept_segments_bytes=184549376 slot_bytes=2602540928 kept_for_again_bytes=184549376 bytes_a_cell=2.0838 ys_bytes=0 r_copy_bytes=8036286464 r_side_elements=2097107 r_side_bytes=8389272 count_bytes=35667976 totals_bytes=18351104 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479 claims_request=31789 claims_R=1530 units_request=28993 units_R=1171 arguments=196 tree_log=28 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT form_peak T=1024 R=512 piece=28 setting=22 bytes=84798111184 MB=84798 phase=arguments

### Llama 3.1 8B, 20 blocks
$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 20
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=1387 elements=5878972416 bytes=5878972416
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=7649 elements=32572571648 bytes=65145143296
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=64 elements=167772160 bytes=335544320
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=256 elements=1140850688 bytes=4563402752
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=9158 elements=1171396750 bytes=9371174000
RESULT form_phase T=1024 R=512 piece=28 setting=20 phase=witness bytes=69446537968 MB=69447
RESULT form_phase T=1024 R=512 piece=28 setting=20 phase=commitment bytes=65802157808 MB=65802
RESULT form_phase T=1024 R=512 piece=28 setting=20 phase=arguments bytes=79626583760 MB=79627
RESULT form_phase T=1024 R=512 piece=28 setting=20 phase=zero_checks bytes=71038799600 MB=71039
RESULT form_phase T=1024 R=512 piece=28 setting=20 phase=products bytes=63520456448 MB=63520
RESULT form_phase T=1024 R=512 piece=28 setting=20 phase=batching_request bytes=65667940080 MB=65668
RESULT form_phase T=1024 R=512 piece=28 setting=20 phase=batching_R bytes=65667940080 MB=65668
RESULT form_phase T=1024 R=512 piece=28 setting=20 phase=opening_request bytes=64459981872 MB=64460
RESULT form_phase T=1024 R=512 piece=28 setting=20 phase=opening_R bytes=9960027392 MB=9960
RESULT form_census T=1024 R=512 piece=28 setting=20 witness=cpu trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=32 cells_segments=18514 cells_elements=40931563662 cells_bytes=85294236784 held_cells_bytes=54063745648 again_bytes=83886080 going_blocks=13 kept_segments_bytes=218103808 slot_bytes=2602540928 kept_for_again_bytes=218103808 bytes_a_cell=2.0838 ys_bytes=0 r_copy_bytes=8036286464 r_side_elements=2097107 r_side_bytes=8389272 count_bytes=35667976 totals_bytes=18351104 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479 claims_request=31789 claims_R=1530 units_request=28993 units_R=1171 arguments=196 tree_log=28 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT form_peak T=1024 R=512 piece=28 setting=20 bytes=79626583760 MB=79627 phase=arguments

### Llama 3.1 8B, 16 blocks
$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 16
RESULT form_cells T=1024 R=512 piece=28 class=I8 segments=1387 elements=5878972416 bytes=5878972416
RESULT form_cells T=1024 R=512 piece=28 class=U16 segments=7649 elements=32572571648 bytes=65145143296
RESULT form_cells T=1024 R=512 piece=28 class=I16 segments=64 elements=167772160 bytes=335544320
RESULT form_cells T=1024 R=512 piece=28 class=I32 segments=256 elements=1140850688 bytes=4563402752
RESULT form_cells T=1024 R=512 piece=28 class=W64 segments=9158 elements=1171396750 bytes=9371174000
RESULT form_phase T=1024 R=512 piece=28 setting=16 phase=witness bytes=59103483120 MB=59103
RESULT form_phase T=1024 R=512 piece=28 setting=16 phase=commitment bytes=55459102960 MB=55459
RESULT form_phase T=1024 R=512 piece=28 setting=16 phase=arguments bytes=69283528912 MB=69284
RESULT form_phase T=1024 R=512 piece=28 setting=16 phase=zero_checks bytes=60695744752 MB=60696
RESULT form_phase T=1024 R=512 piece=28 setting=16 phase=products bytes=53177401600 MB=53177
RESULT form_phase T=1024 R=512 piece=28 setting=16 phase=batching_request bytes=55324885232 MB=55325
RESULT form_phase T=1024 R=512 piece=28 setting=16 phase=batching_R bytes=55324885232 MB=55325
RESULT form_phase T=1024 R=512 piece=28 setting=16 phase=opening_request bytes=54116927024 MB=54117
RESULT form_phase T=1024 R=512 piece=28 setting=16 phase=opening_R bytes=9960027392 MB=9960
RESULT form_census T=1024 R=512 piece=28 setting=16 witness=cpu trees=card tree_piece=22 log_e=20 log_e_from=cap blocks=32 cells_segments=18514 cells_elements=40931563662 cells_bytes=85294236784 held_cells_bytes=43653581936 again_bytes=83886080 going_blocks=17 kept_segments_bytes=285212672 slot_bytes=2602540928 kept_for_again_bytes=285212672 bytes_a_cell=2.0838 ys_bytes=0 r_copy_bytes=8036286464 r_side_elements=2097107 r_side_bytes=8389272 count_bytes=35667976 totals_bytes=18351104 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479 claims_request=31789 claims_R=1530 units_request=28993 units_R=1171 arguments=196 tree_log=28 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT form_peak T=1024 R=512 piece=28 setting=16 bytes=69283528912 MB=69284 phase=arguments

## 4. The census of GPT-2 124M's request of 16 + 16 tokens, 2 blocks held
$ DESCRIPTION=descriptions/gpt2-124m.txt CARD_TREES=card CARD_WITNESS=card LOG_E=8 crates/tensor-host/target/release/tensor model-memory-form 32 16 22 2
RESULT form_cells T=32 R=16 piece=22 class=I8 segments=732 elements=9092368 bytes=9092368
RESULT form_cells T=32 R=16 piece=22 class=U16 segments=3800 elements=48371088 bytes=96742176
RESULT form_cells T=32 R=16 piece=22 class=I16 segments=0 elements=0 bytes=0
RESULT form_cells T=32 R=16 piece=22 class=I32 segments=144 elements=1271808 bytes=5087232
RESULT form_cells T=32 R=16 piece=22 class=W64 segments=3636 elements=3011198 bytes=24089584
RESULT form_phase T=32 R=16 piece=22 setting=2 phase=witness bytes=446400968 MB=446
RESULT form_phase T=32 R=16 piece=22 setting=2 phase=commitment bytes=3689774920 MB=3690
RESULT form_phase T=32 R=16 piece=22 setting=2 phase=arguments bytes=602767144 MB=603
RESULT form_phase T=32 R=16 piece=22 setting=2 phase=zero_checks bytes=469599688 MB=470
RESULT form_phase T=32 R=16 piece=22 setting=2 phase=products bytes=602767176 MB=603
RESULT form_phase T=32 R=16 piece=22 setting=2 phase=batching_request bytes=3539893960 MB=3540
RESULT form_phase T=32 R=16 piece=22 setting=2 phase=batching_R bytes=3539893960 MB=3540
RESULT form_phase T=32 R=16 piece=22 setting=2 phase=opening_request bytes=2331935752 MB=2332
RESULT form_phase T=32 R=16 piece=22 setting=2 phase=opening_R bytes=2053485960 MB=2053
RESULT form_census T=32 R=16 piece=22 setting=2 witness=card trees=card tree_piece=22 log_e=8 log_e_from=record blocks=12 cells_segments=8312 cells_elements=61746462 cells_bytes=135011360 held_cells_bytes=38337440 again_bytes=26210816 going_blocks=11 kept_segments_bytes=1081344 slot_bytes=9667392 kept_for_again_bytes=79682592 bytes_a_cell=2.1865 ys_bytes=15663232 r_copy_bytes=134217728 r_side_elements=1131268 r_side_bytes=4525344 count_bytes=35405832 totals_bytes=1967104 request_log_n=28 request_h=24 request_columns=15 r_log_n=27 r_h=24 r_columns=8 claims_request=11936 claims_R=843 units_request=11913 units_R=817 arguments=27 tree_log=22 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT form_peak T=32 R=16 piece=22 setting=2 bytes=3689774920 MB=3690 phase=commitment
M38 CENSUS DONE
```

## The figures

`python3 -I model/m38_census.py`, which reads this record and the records of M32 and M36:

```text
== 1. The census held to the engine's own count: GPT-2 124M, 16 + 16 tokens, a piece of 2^22, every block, the trees and the witness the table's (the census derived; the count measured on the laptop's host build)
  the engine's peak: census 3,694,317,992 B (commitment), count 3,694,232,168 B: 1.00002 (within 5%: yes)
  witness: census 450,944,040 B; the count's witness 472,977,648 B; 0.95342
  commitment: census 3,694,317,992 B; the count's commitment 3,694,232,168 B; 1.00002
  arguments: census 607,310,216 B; the count's trees' leaves and lookup arguments 607,224,392 B; 1.00014
  zero_checks: census 474,142,760 B; the count's zero-checks 474,056,936 B; 1.00018
  products: census 607,310,248 B; the count's products 607,224,424 B; 1.00014
  batching_request and batching_R: census 3,530,674,472 B; the count's batching 3,530,588,648 B; 1.00002
  opening_request and opening_R: census 2,322,716,264 B; the count's openings 2,322,630,440 B; 1.00004
  every phase but the witness within 0.018% of the count's scopes; the witness: the census leaves out the buffers of the table's witness itself (GPT-2 124M's weights and activations as it makes the cells)
  M36's way on the same request: 6,238,386,744 B (measured); M38's holds 0.592 of it (derived)
  the cells: 135,011,360 B, 2.1865 B a cell
  2 blocks held (M38's second part): census 3,689,774,920 B (commitment), count 3,663,892,968 B: 1.00706 (within 5%: yes); the census's cells held 38,337,440 B of 135,011,360 B; 11 blocks go, each keeping 7,243,872 B to be made again

== 2. The four models' requests of 512 + 512 tokens at a piece of 2^28, every block held (derived)
  the process's own beyond the engine's buffers (M32, the highest sample less the engine's peak): GPT-2 124M 9.0 GB, Gemma 3 270M 9.1 GB, Llama 3.2 1B 7.1 GB; taken: 9.1 GB, Gemma 3 270M's
  SP1's server (M36, the highest sample less the engine's peak and GPT-2 124M's own): switches on 66.8 GB - 35.3 GB - 9.0 GB = 22.5 GB, switches off 71.1 GB - 33.6 GB - 9.0 GB = 28.6 GB; taken: 28.6 GB, switches off's
  the lines: 146,800,640,000 B (146.8 GB) and a tenth below, 132,120,576,000 B (132.1 GB) (assumed)
  GPT-2 124M: cells 3,524,398,702 elements, 7.3 GB, 2.0690 B a cell; R's copy 0.1 GB (8 columns), its side table 4.5 MB; the exceptions' log 12 (record)
    the engine's peak 26.4 GB (arguments); the card's, SP1's server not beside, 35.4 GB: 0.241 of the limit, under the line; with SP1's server beside 64.0 GB: 0.436 of the limit, under the line
  Gemma 3 270M: cells 5,622,891,370 elements, 11.9 GB, 2.1189 B a cell; R's copy 0.3 GB (17 columns), its side table 5.1 MB; the exceptions' log 20 (cap)
    the engine's peak 29.4 GB (zero_checks); the card's, SP1's server not beside, 38.5 GB: 0.262 of the limit, under the line; with SP1's server beside 67.1 GB: 0.457 of the limit, under the line
  Llama 3.2 1B: cells 14,211,799,438 elements, 29.2 GB, 2.0529 B a cell; R's copy 1.2 GB (74 columns), its side table 3.3 MB; the exceptions' log 20 (cap)
    the engine's peak 47.6 GB (arguments); the card's, SP1's server not beside, 56.7 GB: 0.386 of the limit, under the line; with SP1's server beside 85.3 GB: 0.581 of the limit, under the line
  Llama 3.1 8B: cells 40,931,563,662 elements, 85.3 GB, 2.0838 B a cell; R's copy 8.0 GB (479 columns), its side table 8.4 MB; the exceptions' log 20 (cap)
    the engine's peak 110.6 GB (arguments); the card's, SP1's server not beside, 119.6 GB: 0.815 of the limit, under the line; with SP1's server beside 148.2 GB: 1.010 of the limit, ABOVE both lines
  GPT-2 124M, two blocks held (derived, the engine's setting N): the engine's peak 21.4 GB (arguments); the card's, SP1's server not beside, 30.5 GB; with it beside 59.1 GB
  the classes, bytes: GPT-2 124M: I8 0.57 GB, U16 5.47 GB, I16 0.00 GB, I32 0.53 GB, W64 0.73 GB; Gemma 3 270M: I8 0.65 GB, U16 9.35 GB, I16 0.05 GB, I32 0.34 GB, W64 1.53 GB; Llama 3.2 1B: I8 2.11 GB, U16 22.54 GB, I16 0.08 GB, I32 1.88 GB, W64 2.56 GB; Llama 3.1 8B: I8 5.88 GB, U16 65.15 GB, I16 0.34 GB, I32 4.56 GB, W64 9.37 GB

== 3. Llama 3.1 8B with fewer blocks held (projected)
  SP1's server not beside: every block held 119.6 GB, under the line of 132.1 GB
  SP1's server not beside: every block held 119.6 GB, under the limit of 146.8 GB
  SP1's server not beside, each setting: 32 119.6 GB, 31 117.1 GB, 30 114.6 GB, 29 112.0 GB, 28 109.4 GB, 27 106.8 GB, 26 104.2 GB, 25 101.6 GB, 24 99.0 GB, 22 93.9 GB, 20 88.7 GB, 16 78.4 GB
  SP1's server beside: every block held 148.2 GB, above the line of 132.1 GB; the most blocks held under it: 25 of 32, 130.2 GB
  SP1's server beside: every block held 148.2 GB, above the limit of 146.8 GB; the most blocks held under it: 31 of 32, 145.7 GB
  SP1's server beside, each setting: 32 148.2 GB, 31 145.7 GB, 30 143.1 GB, 29 140.6 GB, 28 138.0 GB, 27 135.4 GB, 26 132.8 GB, 25 130.2 GB, 24 127.6 GB, 22 122.5 GB, 20 117.3 GB, 16 106.9 GB
```
