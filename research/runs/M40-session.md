# M40: the session's order, on the laptop (19 Dec 2026)

Milestone M40 lets `tensor card-session` make all of a session's tensor proofs before it starts SP1's GPU server, and
give the card back between them (`CARD_SP1=after`, `crates/tensor-host/src/card.rs`); `beside`, the default, keeps
milestone M35's order, SP1's client and key first, then each request's tensor proof and SP1 proof in turn. This record
is of its laptop part: the census of the card's memory in each order, the tests of the two orders on a synthetic model
with SP1's CPU prover, and the rehearsal of the card's step (`scripts/m40-session.sh`, `scripts/m40-peaks.py`). No card
has run the order yet; what only a card can show is listed below, with the GPU-hours it would take (projected).

Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms);
`scripts/m10-setup.sh` downloads it, and whoever runs that script is bound by them. Llama 3.2 1B and Llama 3.1 8B are
Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community License Agreements; `scripts/m30-setup.sh`
downloads them from Meta's repositories, and whoever runs that script is bound by them. Only their descriptions are
read here, not their weights.

## What was found

- **The census by order** (derived, by `tensor model-memory-form`, section 1). In each order the engine's census of
  each of the four models' requests of 512 + 512 tokens at a piece of 2^28, every block held, is the same, line for
  line, and the same as milestone M38's (`research/runs/M38-census.md`): the engine's peak is 26.4 GB for GPT-2 124M,
  29.4 GB for Gemma 3 270M, 47.6 GB for Llama 3.2 1B and 110.6 GB for Llama 3.1 8B. The new line `form_order` gives
  what the engine holds while SP1's server runs: its peak at `beside`, where the pool keeps it, and nothing at
  `after`. An order the command does not know is refused (section 2).
- **The card's peak by order** (derived, `model/m40_session.py`, with the process's own memory, 9.1 GB, and SP1's
  server, 28.6 GB, from M38's census). Llama 3.1 8B holds 119.6 GB at `after`, 0.815 of the limit of 146.8 GB
  (140,000 MiB) and under the line a tenth below it, 132.1 GB (both assumed, as in M38's census), whatever the process
  keeps once it has given the card back; at `beside` 148.2 GB, above both. These are M38's census's figures without
  and with SP1's server beside the engine: `after` is the order that keeps it from being beside. For the three
  smaller models `after` holds 35.4 to 37.7 GB (GPT-2 124M), 38.5 GB and 56.7 GB, and `beside` 64.0, 67.1 and
  85.3 GB. GPT-2 124M's engine holds less than SP1's server, so its peak at `after` may be the SP1 phase's, by what
  the process keeps: the range.
- **What M38's run on one H200 measured that bears on it** (`research/runs/M38-h200.md`, `model/m38_h200.py`; M35's
  order): SP1's server's own memory, read per process, 26,236 to 26,780 MiB; and while SP1's server proved, the tensor
  process held 38,512 to 38,960 MiB with M36's switches, 26,976 to 27,136 MiB with every value at its class by form
  and 22,080 to 22,176 MiB with 2 blocks held: under `after` that memory is given back before SP1's server starts.
- **The weights in a session.** Read or mapped once a session, already. Hashed for `R`'s saved tree, where there is
  one, and again for each request's commitment: since M40 once, in the set-up (`hash_s` on the line
  `card_session_setup`). Nothing is page-locked anywhere in the tree. `R`'s int8 copy on the card is made once an
  engine, so once a request, from values held on the host; M40 does not change it.
- **The tests** (sections 3 and 4): both orders gave the same tensor proofs and claims, byte for byte and the same as
  `tensor card-prove`'s, and SP1 proofs with the same public values, each VERIFIED by `tensor card-sp1-verify`, on two
  requests of a synthetic model with SP1's CPU prover; the lines came in each order's order; an unknown order or prover
  was refused before anything was read or written. The card's step, rehearsed with stand-ins whose lines are rendered
  from `card.rs`'s format strings, ran to its last line and stopped for each of six reasons. VERIFIED means that SP1's
  verifier accepted the proof for the recorded program and that the public values are the claim, `C` and the
  description's SHA-256. No security claim: equal bytes mean that the two orders gave the same tensor proofs, claims
  and SP1 public values of these requests, and nothing about others.

## What only a card can show

- The card given back: the pool's reserved memory before and after its trim, the table's own buffers freed, and the
  card's memory just before SP1's client starts (the line `card_session_before_sp1`, in both orders), beside the
  samples' figures of the tensor process then (`scripts/m40-peaks.py`, the line `BEFORE`). NVIDIA's documentation says
  that a pool's trim "cannot release OS allocations that back outstanding asynchronous allocations", and that
  allocations freed asynchronously but not yet observed by the host "can count as outstanding" (CUDA Runtime API 13.5,
  `cudaMemPoolTrimTo`, https://docs.nvidia.com/cuda/cuda-runtime-api/group__CUDART__MEMORY__POOLS.html , read 19 Dec
  2026): the session drops every engine and synchronizes before the trim, and the card's figures will show what it
  released.
- SP1's server's own memory when it starts after the tensor proofs, and the card's peak in each order and phase, from
  the samples, against this record's derived figures.
- Both orders' tensor proofs, claims and SP1 public values the same bytes on the card, and whether SP1's proofs are
  too (the lines `PROOF` of `scripts/m40-session.sh`), and the orders' times.
- The weights hashed once (`hash_s`), on a card's machine.

Two sessions of M35's five requests of GPT-2 124M, one in each order, with M38's way `all`, and request 0's SP1 proof of
each verified again: 0.180 GPU-hours (0.160 to 0.254), projected from M38's session with the same switches
(`model/m40_session.py`), the rented run's own set-up, build and checks not counted.

## How it was run

On the laptop, an Apple M4 Pro with 14 cores and 24 GiB, on power, awake (`caffeinate -dimsu`), on the tree of M40
before its commit (its parent `2f70955`):

```sh
(cd crates/tensor-host && cargo build --release --locked)
scripts/m40-census.sh crates/tensor-host/target/release/tensor   # 1 s
(cd crates/tensor-host && cargo test --release --locked --test order --test program)
(cd crates/tensor-host && cargo test --release --locked --features card-host --test session)
(cd crates/tensor-host && SP1_WORKER_NUM_CORE_WORKERS=1 SP1_WORKER_NUM_RECURSION_PROVER_WORKERS=1 \
  SP1_WORKER_NUM_SPLICING_WORKERS=1 /usr/bin/time -l cargo test --release --locked --features card-host --test session \
  -- --ignored --exact the_sessions_two_orders_give_the_same_proofs --nocapture)   # 1,807 s
python3 -I tests/m20/test_m40.py -v
python3 -I model/m40_session.py
python3 -I tests/stage4/test_m40_session.py
```

The test of the two orders ran alone on the laptop. A session test of GPT-2 124M was not run: SP1's CPU prover would
prove twice its guest's run on M18's request of 16 + 16 tokens, 118,307,446 PGU as SP1 reports it at a piece of 2^22
(`research/runs/M37-general.md`, measured), where the synthetic model's four proofs took 1,807 s here; the order is the
same code for either model.

## Transcript

The whole output of `scripts/m40-census.sh crates/tensor-host/target/release/tensor`, run on 19 Dec 2026 in 1 s; it
ended with exit code 0.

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
2f70955

## 1. The census of the four models' requests of 512 + 512 tokens in each order

### GPT-2 124M, beside
$ DESCRIPTION=descriptions/gpt2-124m.txt CARD_TREES=card CARD_WITNESS=card LOG_E=12 CARD_SP1=beside crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 all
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
RESULT form_order T=1024 R=512 piece=28 setting=all sp1=beside engine_tensor_phase_bytes=26367991384 engine_beside_sp1_bytes=26367991384 engine_beside_sp1_MB=26368

### Gemma 3 270M, beside
$ DESCRIPTION=descriptions/gemma-3-270m.txt CARD_TREES=card CARD_SP1=beside crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 all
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
RESULT form_order T=1024 R=512 piece=28 setting=all sp1=beside engine_tensor_phase_bytes=29424530000 engine_beside_sp1_bytes=29424530000 engine_beside_sp1_MB=29425

### Llama 3.2 1B, beside
$ DESCRIPTION=descriptions/llama-3.2-1b.txt CARD_TREES=card CARD_SP1=beside crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 all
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
RESULT form_order T=1024 R=512 piece=28 setting=all sp1=beside engine_tensor_phase_bytes=47635484112 engine_beside_sp1_bytes=47635484112 engine_beside_sp1_MB=47635

### Llama 3.1 8B, beside
$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card CARD_SP1=beside crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 all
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
RESULT form_order T=1024 R=512 piece=28 setting=all sp1=beside engine_tensor_phase_bytes=110555085008 engine_beside_sp1_bytes=110555085008 engine_beside_sp1_MB=110555

### GPT-2 124M, after
$ DESCRIPTION=descriptions/gpt2-124m.txt CARD_TREES=card CARD_WITNESS=card LOG_E=12 CARD_SP1=after crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 all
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
RESULT form_order T=1024 R=512 piece=28 setting=all sp1=after engine_tensor_phase_bytes=26367991384 engine_beside_sp1_bytes=0 engine_beside_sp1_MB=0

### Gemma 3 270M, after
$ DESCRIPTION=descriptions/gemma-3-270m.txt CARD_TREES=card CARD_SP1=after crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 all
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
RESULT form_order T=1024 R=512 piece=28 setting=all sp1=after engine_tensor_phase_bytes=29424530000 engine_beside_sp1_bytes=0 engine_beside_sp1_MB=0

### Llama 3.2 1B, after
$ DESCRIPTION=descriptions/llama-3.2-1b.txt CARD_TREES=card CARD_SP1=after crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 all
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
RESULT form_order T=1024 R=512 piece=28 setting=all sp1=after engine_tensor_phase_bytes=47635484112 engine_beside_sp1_bytes=0 engine_beside_sp1_MB=0

### Llama 3.1 8B, after
$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card CARD_SP1=after crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 all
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
RESULT form_order T=1024 R=512 piece=28 setting=all sp1=after engine_tensor_phase_bytes=110555085008 engine_beside_sp1_bytes=0 engine_beside_sp1_MB=0

## 2. An order the command does not know
$ DESCRIPTION=descriptions/gpt2-124m.txt CARD_SP1=first crates/tensor-host/target/release/tensor model-memory-form 1024 512 28 all
tensor: CARD_SP1=first: beside or after
exit=1
M40 CENSUS DONE
```

## 3. The session's two orders, the refusals and the census's order, on the laptop

The lines that cargo printed for the tests, from three runs on 19 Dec 2026, in the order they ran; each ended with
exit code 0. The first made four of SP1's compressed proofs on the laptop's CPU, two in each order, with SP1's workers
at one each, as `crates/tensor-host/tests/session.rs` says; `/usr/bin/time -l` gave its time and the largest resident
memory of its processes.

```text
$ (cd crates/tensor-host && SP1_WORKER_NUM_CORE_WORKERS=1 SP1_WORKER_NUM_RECURSION_PROVER_WORKERS=1 SP1_WORKER_NUM_SPLICING_WORKERS=1 /usr/bin/time -l cargo test --release --locked --features card-host --test session -- --ignored --exact the_sessions_two_orders_give_the_same_proofs --nocapture)
running 1 test
test the_sessions_two_orders_give_the_same_proofs has been running for over 60 seconds
test the_sessions_two_orders_give_the_same_proofs ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 1807.20s
     1807.41 real     11745.68 user      2956.51 sys
         16002187264  maximum resident set size

$ (cd crates/tensor-host && cargo test --release --locked --features card-host --test session)
running 4 tests
test the_session_holds_the_memory_of_m38 ... ignored, two of SP1's proofs on the CPU: run with --ignored
test the_session_makes_the_proofs_of_the_commands ... ignored, six of SP1's proofs on the CPU: run with --ignored
test the_sessions_two_orders_give_the_same_proofs ... ignored, four of SP1's proofs on the CPU: run with --ignored
test the_session_refuses_an_order_or_a_prover_it_does_not_know ... ok
test result: ok. 1 passed; 0 failed; 3 ignored; 0 measured; 0 filtered out; finished in 0.53s

$ (cd crates/tensor-host && cargo test --release --locked --test order --test program)
running 2 tests
test the_census_refuses_an_order_it_does_not_know ... ok
test the_census_counts_the_engine_beside_sp1s_server_by_the_order ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.32s
running 1 test
test the_model_guest_as_built_is_the_recorded_program ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.96s
```

## 4. The card's step rehearsed

The whole output of `python3 -I tests/m20/test_m40.py -v`, run on 19 Dec 2026; it ended with exit code 0.

```text
test_a_session_with_no_sample_is_refused (__main__.Peaks.test_a_session_with_no_sample_is_refused) ... ok
test_a_session_at_after_that_keeps_the_card (__main__.Step.test_a_session_at_after_that_keeps_the_card) ... ok
test_a_session_that_does_not_say_its_order (__main__.Step.test_a_session_that_does_not_say_its_order) ... ok
test_a_tensor_proof_that_differs (__main__.Step.test_a_tensor_proof_that_differs) ... ok
test_an_sp1_proof_before_the_last_tensor_proof (__main__.Step.test_an_sp1_proof_before_the_last_tensor_proof) ... ok
test_an_sp1_proof_not_verified (__main__.Step.test_an_sp1_proof_not_verified) ... ok
test_public_values_that_differ (__main__.Step.test_public_values_that_differ) ... ok
test_the_lines_it_renders_are_the_codes (__main__.Step.test_the_lines_it_renders_are_the_codes) ... ok
test_the_peaks_of_each_order (__main__.Step.test_the_peaks_of_each_order) ... ok
test_the_step_passes_on_the_lines_the_code_prints (__main__.Step.test_the_step_passes_on_the_lines_the_code_prints) ... ok
test_they_parse (__main__.Step.test_they_parse) ... ok

----------------------------------------------------------------------
Ran 11 tests in 13.706s

OK
```
