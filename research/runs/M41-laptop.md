# M41: the batching's claims' tables a column at a time, on the laptop (19 Dec 2026)

**State, 19 Dec 2026: done on the laptop, with the host's build of the card's passes. Nothing was run on a card.**

Milestone M38 lets the card's engine hold a request's cells by form (`CARD_MEMORY=all`), or N blocks of them at once
(`CARD_MEMORY=N`). Its batching then makes the claims' tables in a first pass over the claimed columns, each column
made again where it is read. On one H200 that step took 8.116 s of GPT-2 124M's request of 16 + 16 tokens and about
11.9 s of each of its requests of 512 + 512 tokens, where the whole batching took 1.403 s and 3.105 s a request with
the setting off (`research/runs/M38-h200.md`, measured). Milestone M41 finds why, and changes the step: the card's
table is called once a claimed column (`claim_tables`, `crates/tensor-card/include/card/batching.cuh`) in place of
three times a claim. The sums are of the same field elements, in another order: every proof is the same bytes. The
guest program, `R`, the verifiers and the claim are as they were.

This record is of its laptop part, run by hand on 19 Dec 2026 with the commands of "How it was run": a new bench,
`tensor card-batching` (`crates/tensor-host/src/batching.rs`), before the fix and after it, on four requests;
`tensor model-memory-form` on Llama 3.1 8B's request before and after; `crates/tensor-card`'s tests; and the card's
check for a rental (`scripts/m41-card.sh`), rehearsed by `tests/m20/test_m41.py`. `model/m41_batching.py` reads it,
with M38's record and M16's (`research/runs/M16-cards.md`), and projects the step on an H200. Other sessions shared
the laptop at times; no figure here depends on the laptop's time but the bench's, which is not set beside the H200's.
0 GPU-hours.

Llama 3.2 1B and Llama 3.1 8B are Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community License
Agreements; `scripts/m30-setup.sh` downloads them from Meta's repositories, and whoever runs that script is bound by
them. Only their descriptions (`descriptions/`) were read here, not their weights.

No security claim is made for anything in this record. Equal words mean that the host's build of the card's passes
gave the CPU prover's batching and proofs on these inputs, and nothing about other inputs, other models or a card.

Every number below is graded:
- **measured**: the bench's times and the engine's own count of its buffers (`bufs_peak_MB`), the tests' results, on
  the laptop; M38's times on one H200 and M16's unit time, from their records;
- **derived**: the counts of claims, units, entries and columns (the bench counts them from the statement and the
  layout, whatever the values), the census (`tensor model-memory-form`, from a description), and every sum, ratio and
  fitted constant of `model/m41_batching.py`;
- **projected**: the step and the batching on an H200, and the card's check's GPU-hours;
- **assumed**: named where used.

Words used below. **The step** is the batching's first pass under the memory of M38 (`CardEngine::claim_tables`,
`crates/tensor-card/src/engine.rs`): the claims' tables, and nothing else; its time is the host's lap
"batching: the claims' tables". **J** is the number of the batching's streamed rounds, n - 26 between 1 and the height
of a column, 24 (`HOLD`), for a commitment of 2^n entries. **A unit** is a claim on a segment of at least 2^J entries,
or a block of 2^J entries of a column that holds the claims on shorter segments; its table is 2^J sums. **The host's
table** is the card's passes built for the laptop's CPUs (`ffi/host.cpp`); **the card's table** their build for a
card (`cuda/card.cu`), which only a card runs.

## What was found

- **The cause** (`crates/tensor-card/cuda/card.cu` before M41; the counts derived). The step called the card's table
  three times a claim: the table of the equality polynomial over the claim's high coordinates (`eq_table`), its sums
  (`fold_high`) and its weights (`add_eq`). `fold_high` summed the claim's segment in about 2^20 threads, then added
  each of the 2^J sums' partial sums in one thread (`k_sum_runs`): min(2^(20 - J), 2^(log - J)) values one after
  another for a segment of 2^log entries, one for a block of shorter segments. At GPT-2 124M's request of 512 + 512
  tokens J is 6, and 1 at `R`: 64 threads of up to 16,384 values each, and 2 of up to 524,288; the card is nearly
  idle while they add. Over the claims those values (S) are 109.86 million at 512 + 512 tokens and 75.92 million at
  16 + 16 tokens; M38's measured step over S is 108.3 ns and 106.9 ns, within 1.3 % of each other, while the columns
  made again are 230 and 23 (section "The figures", 3): on the card the step was those serial sums. The host's table
  makes the same sums on the laptop's CPUs, where the step took 6.267 s and 0.375 s of the request's part (measured).
  J grows with the request (n - 26): 8 and 5 at Llama 3.2 1B's request of 512 + 512 tokens and its `R`, 10 and 7 at
  Llama 3.1 8B's, so S is 27.11 million and 21.02 million: on the card the old step did not grow with the columns
  (934 and 2,925 claimed), and was largest at GPT-2 124M.
- **The fix.** One call of the table a claimed column. Each unit gets two tables of eq over its high coordinates, of
  2^(k/2) and 2^(k - k/2) entries (k = log - J), made on the card, an entry of eq the product of one of each; its sums
  are cut into tiles of at most 2^max(16, J + 8) entries, a block of 256 threads a tile on the card, the tile's values
  of eq in shared memory, its lanes added there; then a thread a sum adds the unit's tiles, and a thread a sum makes the
  weights from the claims' points and powers. The engine writes a column's units, claims, coordinates and tiles as words
  into one buffer (`ColumnUnits`); the column is made again once, as before. Every sum is of the same field elements
  as `commit::batch`'s, in another order, and the field's addition is exact.
- **The same bytes** (measured, section "The tests"). `crates/tensor-card`'s tests pass with the host's build of the
  card's passes: 35 passed, one of them new, and the 5 that `main` ignores ignored, in 1,156 s. `tests/engine.rs`
  holds every proof of the engine to the CPU prover's, word for word: on the synthetic models of GPT-2's template in
  each of its ways, with the setting off and with the memory of M38, every block held (`all`) and 2 and 1 blocks held
  (N = 2 and N = 1), each request at the smallest piece and at the sides', with the batching streamed for one round
  and for all but two; and on GPT-2 124M's request of 16 + 16 tokens at a piece of 2^22, at off, all, N = 2 and N = 1
  (1,139 s for the file). Its synthetic models of the rotated template, in its two forms, pass too.
  `tests/batching.rs` holds the engine's batching under `all` to `commit::batch`'s, point, value and words: on random
  columns of the synthetic models' layouts, as before, and, new, on three columns of 2^18 entries whose 16 segments
  hold 2^0 to 2^18 entries, two or three claims on each, at J of 1, 2, 6, 9, 10 and 18: 30 units of several tiles, 3
  batchings whose tables are longer than 256 entries, and the count of units the step's buffers are made for equal to
  the units made, at each.
- **The laptop's times** (measured, sections "The bench before the fix" and "The bench after the fix"; one run before,
  one or two after, the median of two being their mean): the step took 2.4 and 3.7 times less time at GPT-2 124M's
  request of 16 + 16 tokens (the request's part and `R`'s), 1.9 and 3.7 times at 512 + 512 tokens, 2.1 and 2.6 times
  at Llama 3.2 1B's, 2.3 and 1.8 times at Llama 3.1 8B's; the whole batching 1.06 to 1.23 times less, its second pass
  (every claimed column made again and folded at the batching's point) being most of it on the laptop. The engine's
  own count of its buffers in the batching is the same before and after at every request and part.
- **The census** (derived, section "The census of Llama 3.1 8B's request, before and after"): Llama 3.1 8B's request of
  512 + 512 tokens, every block held, SP1's server after (`CARD_SP1=after`), the trees and the witness the card's: the
  same lines before and after the fix; the engine's peak 123,750 MB in the lookup arguments; the batching 96,596 MB,
  its second pass's. `tensor model-memory-form` now counts the step's buffers as M41 makes them (`column_form`,
  `crates/tensor-host/src/memory.rs`): a column, its descriptions, its units' tables and its tiles' sums.
- **On an H200** (projected, `model/m41_batching.py`, section "The figures", 4 to 6). The model: the step is
  c S + m C + u E before the fix and m C + a C + u E after it, C the claimed columns, E the entries read, a = 60 us a
  column for the new call's launches and copy (assumed), no cost a claim (assumed); c and m fitted to M38's two
  measured steps with u = 4.74 ps, the time of an element combined in M16's bench on the H200 (measured), or c and u
  fitted with m = 0. GPT-2 124M's request of 512 + 512 tokens: the step 0.20 or 0.19 s, so the whole batching 0.50 or
  0.49 s with every block held and 1.12 or 1.11 s with 2 blocks, against 3.10 s with the setting off (M38, measured):
  the goal met, projected. Llama 3.2 1B: 3.66 or 3.79 s before, 0.82 or 0.95 s after; Llama 3.1 8B: 4.66 or 5.14 s
  before, 2.59 or 3.08 s after. What remains at 8B is the columns made again (case 1) or the entries read (case 2):
  M38's two points do not tell them apart, and only a card running Llama 3.1 8B will. The fix removes about 2.1 s of it
  either way.

## What was not measured, and what only a card can show

- No card has run `claim_tables`. clang's syntax check of `cuda/card.cu` for compute capabilities 8.9 and 9.0
  (`scripts/m20-local.sh`, part 2) finds what the language refuses, not what nvcc or a card would do. The card's check
  of `crates/tensor-card` on a rented card (`tests/batching.rs` and `tests/engine.rs` under the feature `cuda`) holds
  the card's table to the CPU prover before any time is taken, as for M38.
- The card's check for the next rental, `scripts/m41-card.sh` (function `m41_card_check`): GPT-2 124M's sessions of
  five requests of 512 + 512 tokens at off and at all, as M38's first two sessions, the batching a request at each
  (the lines `card_phase`, phase "batching"), the step a request at all (`card_host`), and the two sessions' tensor
  proofs the same bytes, request for request. 0.140 GPU-hours on one H200 (projected, "The figures", 6), beside the
  rental's own build. Every line it matches is rendered from `crates/tensor-host/src/card.rs`'s format strings by
  `tests/m20/test_m41.py`, which runs it with a stand-in for the command `tensor` (section "The card's check
  rehearsed").
- The step at Llama 3.2 1B's and Llama 3.1 8B's requests on a card, and with it which of the two cases holds.
- The laptop's bench is of synthetic values in the request's layout, not of a request's witness: the step's work
  depends on the claims' segments, which the layout fixes, and not on the values (each run's words are held to the
  first run's). Its times are of the host's table, set beside each other only.

## How it was run

`tensor-before` is `crates/tensor-host` of this change (the bench and the two functions it makes visible) built with
`crates/tensor-card` as on `main`'s commit `bd7c5cf`, before the fix; `tensor` is this change's, built after the fix
(the census after it with the census's change too, which the bench does not read). Both were built with
`(cd crates/tensor-host && cargo build --release --locked --features card-host)`.

```text
LOG_E=8  tensor card-batching 32 16 22 both all runs=K profile                      GPT-2 124M, 16 + 16 tokens
LOG_E=12 tensor card-batching 1024 512 28 both all runs=K profile                   GPT-2 124M, 512 + 512 tokens
DESCRIPTION=descriptions/llama-3.2-1b.txt tensor card-batching 1024 512 28 both all runs=K profile
DESCRIPTION=descriptions/llama-3.1-8b.txt tensor card-batching 1024 512 28 both all runs=K profile
DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card CARD_WITNESS=card CARD_SP1=after tensor model-memory-form 1024 512 28 all
(cd crates/tensor-card && cargo test --release --locked)                             scripts/m20-local.sh's part 1
(cd crates/tensor-card && cargo test --release --locked --test batching -- --nocapture)       the new test's counts
scripts/m20-local.sh --no-cargo                                                     its parts 2 to 4
python3 -I tests/m20/test_m41.py -v                                                 the card's check rehearsed
python3 -I tests/stage4/test_m41_batching.py                                        the script held to this record
python3 -I model/m41_batching.py
```

`LOG_E` is the exceptions' log of the bench's synthetic layout, as M38's census took it for GPT-2 124M (its default,
the cap of 20, for the two Llama models). `both` runs the request's part, then `R`'s; `all` the memory of M38, every
block held; `profile` times each function of the table (`card_batching_fn`, the first run's).

## Machine

```text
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
bd7c5cf
$ rustc --version
rustc 1.100.0 (0ef1bc386 2026-11-09)
$ c++ --version
Apple clang version 17.0.0 (clang-1700.6.3.2)
$ shasum -a 256 descriptions/gpt2-124m.txt descriptions/llama-3.2-1b.txt descriptions/llama-3.1-8b.txt
0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426  descriptions/gpt2-124m.txt
4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866  descriptions/llama-3.2-1b.txt
236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d  descriptions/llama-3.1-8b.txt
```

## The bench before the fix

`tensor-before`, the engine as on `main` (`bd7c5cf`), on the laptop's host build of the card's passes. Its lines, a part
at a time (the request's, then `R`'s): `card_batching_shape`, the counts of the part's layout and claims (n, h and J;
the columns and those claimed; the claims, those on segments of at least 2^J entries and the blocks of shorter ones;
the units; the entries of the long claims' segments); `card_batching_logs`, the claims by the log of their segment;
`card_batching`, each run: its time, the step's lap (`claims_tables_seconds`), the engine's own count of its buffers'
high mark (`bufs_peak_MB`), whether its words are the first run's, and every lap of the engine; `card_batching_fn`,
each function of the table that the first run called, its calls and time (`profile`).

```text
$ LOG_E=8 tensor-before card-batching 32 16 22 both all runs=1 profile
RESULT card_batching_shape T=32 R=16 piece=22 log_e=8 setting=all table=host part=request n=28 h=24 j=2 columns=15 claimed_columns=15 claims=11936 long_claims=11909 short_blocks=4 units=11913 long_entries=82973920 backing_segments=18
RESULT card_batching_logs T=32 R=16 piece=22 log_e=8 setting=all table=host part=request claims_by_log=0:27,2:324,3:324,4:147,5:4656,7:169,8:702,9:1008,10:777,11:252,12:24,13:1454,14:1452,15:289,16:288,17:1,18:21,19:21
RESULT card_batching T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 seconds=3.404 claims_tables_seconds=0.375 bufs_peak_MB=3225.4 same_as_first=first laps=batching__the_claims__tables=0.375
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 scope=batching fn=alloc calls=12045 seconds=0.0010
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 scope=batching fn=free calls=12045 seconds=0.1473
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 scope=batching fn=get calls=2 seconds=0.0000
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 scope=batching fn=copy calls=30 seconds=0.0927
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 scope=batching fn=fill2 calls=20 seconds=0.2023
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 scope=batching fn=widen calls=16624 seconds=0.0214
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 scope=batching fn=fold calls=71 seconds=1.0429
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 scope=batching fn=fold_base calls=15 seconds=0.3590
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 scope=batching fn=eq_table calls=11909 seconds=0.0833
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 scope=batching fn=add_eq calls=23845 seconds=0.1490
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 scope=batching fn=add_at calls=14 seconds=0.0000
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 scope=batching fn=product_round calls=28 seconds=0.9550
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 scope=batching fn=zero calls=30 seconds=0.1769
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 scope=batching fn=fold_high calls=11913 seconds=0.1665
RESULT card_batching_shape T=32 R=16 piece=22 log_e=8 setting=all table=host part=R n=27 h=24 j=1 columns=8 claimed_columns=8 claims=843 long_claims=791 short_blocks=26 units=817 long_entries=177453648 backing_segments=21
RESULT card_batching_logs T=32 R=16 piece=22 log_e=8 setting=all table=host part=R claims_by_log=0:52,2:24,3:24,4:27,6:2,8:125,9:173,10:74,11:25,12:3,13:2,14:6,15:4,16:24,17:72,18:99,19:75,20:24,22:2,23:4,24:2
RESULT card_batching T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 seconds=3.522 claims_tables_seconds=0.629 bufs_peak_MB=3347.1 same_as_first=first laps=batching__the_claims__tables=0.629
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 scope=batching fn=alloc calls=882 seconds=0.0005
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 scope=batching fn=free calls=882 seconds=0.0806
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 scope=batching fn=get calls=2 seconds=0.0000
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 scope=batching fn=copy calls=16 seconds=0.0910
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 scope=batching fn=fill2 calls=13 seconds=0.1575
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 scope=batching fn=widen calls=1422 seconds=0.0452
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 scope=batching fn=fold calls=54 seconds=0.6992
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 scope=batching fn=fold_base calls=8 seconds=0.1828
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 scope=batching fn=eq_table calls=791 seconds=0.3456
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 scope=batching fn=add_eq calls=1634 seconds=0.7025
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 scope=batching fn=add_at calls=52 seconds=0.0000
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 scope=batching fn=product_round calls=27 seconds=0.9282
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 scope=batching fn=zero calls=16 seconds=0.0846
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 scope=batching fn=fold_high calls=817 seconds=0.2032
```

```text
$ LOG_E=12 tensor-before card-batching 1024 512 28 both all runs=1 profile
RESULT card_batching_shape T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request n=32 h=24 j=6 columns=222 claimed_columns=222 claims=11890 long_claims=11215 short_blocks=37 units=11252 long_entries=4389167232 backing_segments=17
RESULT card_batching_logs T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request claims_by_log=0:27,2:324,3:324,7:1,9:136,10:4656,12:177,13:182,14:1,15:15,17:25,18:1958,19:2452,20:1044,21:540,23:14,24:14
RESULT card_batching T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 seconds=25.580 claims_tables_seconds=6.267 bufs_peak_MB=3338.4 same_as_first=first laps=batching__the_claims__tables=6.267
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 scope=batching fn=alloc calls=13282 seconds=0.0063
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 scope=batching fn=free calls=13282 seconds=0.9431
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 scope=batching fn=get calls=2 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 scope=batching fn=copy calls=444 seconds=0.0512
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 scope=batching fn=fill2 calls=227 seconds=0.1675
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 scope=batching fn=widen calls=16624 seconds=1.2241
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 scope=batching fn=fold calls=1174 seconds=9.9479
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 scope=batching fn=fold_base calls=222 seconds=5.1211
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 scope=batching fn=eq_table calls=11215 seconds=0.2456
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 scope=batching fn=add_eq calls=23105 seconds=0.5154
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 scope=batching fn=add_at calls=350 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 scope=batching fn=product_round calls=32 seconds=0.9835
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 scope=batching fn=zero calls=444 seconds=2.4607
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 scope=batching fn=fold_high calls=11252 seconds=3.9007
RESULT card_batching_shape T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R n=27 h=24 j=1 columns=8 claimed_columns=8 claims=843 long_claims=791 short_blocks=26 units=817 long_entries=177453648 backing_segments=21
RESULT card_batching_logs T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R claims_by_log=0:52,2:24,3:24,4:27,6:2,8:125,9:173,10:74,11:25,12:3,13:2,14:6,15:4,16:24,17:72,18:99,19:75,20:24,22:2,23:4,24:2
RESULT card_batching T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 seconds=3.558 claims_tables_seconds=0.636 bufs_peak_MB=3347.1 same_as_first=first laps=batching__the_claims__tables=0.636
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 scope=batching fn=alloc calls=882 seconds=0.0005
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 scope=batching fn=free calls=882 seconds=0.0799
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 scope=batching fn=get calls=2 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 scope=batching fn=copy calls=16 seconds=0.0907
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 scope=batching fn=fill2 calls=13 seconds=0.1559
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 scope=batching fn=widen calls=1422 seconds=0.0490
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 scope=batching fn=fold calls=54 seconds=0.7036
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 scope=batching fn=fold_base calls=8 seconds=0.1830
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 scope=batching fn=eq_table calls=791 seconds=0.3489
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 scope=batching fn=add_eq calls=1634 seconds=0.6932
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 scope=batching fn=add_at calls=52 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 scope=batching fn=product_round calls=27 seconds=0.9620
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 scope=batching fn=zero calls=16 seconds=0.0848
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 scope=batching fn=fold_high calls=817 seconds=0.2056
```

```text
$ DESCRIPTION=descriptions/llama-3.2-1b.txt tensor-before card-batching 1024 512 28 both all runs=1 profile
RESULT card_batching_shape T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request n=34 h=24 j=8 columns=860 claimed_columns=860 claims=13597 long_claims=12209 short_blocks=66 units=12275 long_entries=22198284800 backing_segments=14
RESULT card_batching_logs T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request claims_by_log=0:27,3:432,5:928,7:1,9:121,10:6208,15:242,17:22,19:421,20:33,21:2785,22:1045,23:1269,24:63
RESULT card_batching T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 seconds=101.638 claims_tables_seconds=29.069 bufs_peak_MB=3354.0 same_as_first=first laps=batching__the_claims__tables=29.069
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=alloc calls=21742 seconds=0.0248
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=free calls=21742 seconds=4.2099
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=get calls=2 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=copy calls=1720 seconds=0.0914
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=fill2 calls=865 seconds=0.2094
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=widen calls=16420 seconds=5.0137
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=fold calls=6088 seconds=39.6718
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=fold_base calls=860 seconds=20.4360
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=eq_table calls=12209 seconds=0.2956
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=add_eq calls=25806 seconds=0.7003
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=add_at calls=687 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=product_round calls=34 seconds=1.0507
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=zero calls=1720 seconds=9.9935
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=fold_high calls=12275 seconds=19.9209
RESULT card_batching_shape T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R n=31 h=24 j=5 columns=74 claimed_columns=74 claims=572 long_claims=425 short_blocks=8 units=433 long_entries=1501274112 backing_segments=19
RESULT card_batching_logs T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R claims_by_log=0:99,3:16,4:32,5:48,8:2,9:32,10:2,11:84,12:3,13:34,14:3,15:67,16:2,19:2,20:32,21:2,22:32,23:2,24:78
RESULT card_batching T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 seconds=10.548 claims_tables_seconds=2.543 bufs_peak_MB=3353.9 same_as_first=first laps=batching__the_claims__tables=2.543
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=alloc calls=1084 seconds=0.0026
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=free calls=1084 seconds=0.3511
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=get calls=2 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=copy calls=148 seconds=0.0323
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=fill2 calls=79 seconds=0.1465
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=widen calls=922 seconds=0.4923
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=fold calls=358 seconds=3.8342
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=fold_base calls=74 seconds=1.7296
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=eq_table calls=425 seconds=0.1908
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=add_eq calls=997 seconds=0.3715
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=add_at calls=116 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=product_round calls=31 seconds=0.9780
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=zero calls=148 seconds=0.8459
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=fold_high calls=433 seconds=1.5718
```

```text
$ DESCRIPTION=descriptions/llama-3.1-8b.txt tensor-before card-batching 1024 512 28 both all runs=1 profile
RESULT card_batching_shape T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request n=36 h=24 j=10 columns=2446 claimed_columns=2446 claims=31789 long_claims=28920 short_blocks=73 units=28993 long_entries=68861689856 backing_segments=14
RESULT card_batching_logs T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request claims_by_log=0:27,3:864,5:1856,7:1,9:121,10:12608,15:482,17:22,19:21,20:809,21:4173,22:7617,23:3125,24:63
RESULT card_batching T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 seconds=298.306 claims_tables_seconds=93.348 bufs_peak_MB=3354.0 same_as_first=first laps=batching__the_claims__tables=93.348
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=alloc calls=60795 seconds=0.0758
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=free calls=60795 seconds=13.2029
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=get calls=2 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=copy calls=4892 seconds=0.0754
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=fill2 calls=2451 seconds=0.1746
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=widen calls=37028 seconds=15.2770
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=fold calls=22086 seconds=111.9212
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=fold_base calls=2446 seconds=58.6398
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=eq_table calls=28920 seconds=0.2451
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=add_eq calls=60709 seconds=0.8315
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=add_at calls=1436 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=product_round calls=36 seconds=1.4487
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=zero calls=4892 seconds=30.0642
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=fold_high calls=28993 seconds=66.2963
RESULT card_batching_shape T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R n=33 h=24 j=7 columns=479 claimed_columns=479 claims=1530 long_claims=1143 short_blocks=28 units=1171 long_entries=8040346112 backing_segments=16
RESULT card_batching_logs T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R claims_by_log=0:195,3:32,4:64,5:96,8:2,10:66,11:65,12:230,13:66,14:3,15:3,16:130,20:2,22:66,23:96,24:414
RESULT card_batching T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 seconds=54.482 claims_tables_seconds=11.817 bufs_peak_MB=3343.4 same_as_first=first laps=batching__the_claims__tables=11.817
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=alloc calls=6004 seconds=0.0162
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=free calls=6004 seconds=2.5398
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=get calls=2 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=copy calls=958 seconds=0.1140
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=fill2 calls=484 seconds=0.1756
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=widen calls=2682 seconds=2.7118
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=fold calls=2940 seconds=22.5753
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=fold_base calls=479 seconds=11.6527
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=eq_table calls=1143 seconds=0.2658
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=add_eq calls=2673 seconds=0.5159
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=add_at calls=324 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=product_round calls=33 seconds=1.0191
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=zero calls=958 seconds=5.7526
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=fold_high calls=1171 seconds=7.1371
```

## The bench after the fix

`tensor`, this change's engine, on the same requests, the same lines; two runs of each part of GPT-2 124M's requests,
one of the Llama models'. The function `claim_tables` replaces `eq_table`, `fold_high` and `add_eq` in the step.

```text
$ LOG_E=8 tensor card-batching 32 16 22 both all runs=2 profile
RESULT card_batching_shape T=32 R=16 piece=22 log_e=8 setting=all table=host part=request n=28 h=24 j=2 columns=15 claimed_columns=15 claims=11936 long_claims=11909 short_blocks=4 units=11913 long_entries=82973920 backing_segments=18
RESULT card_batching_logs T=32 R=16 piece=22 log_e=8 setting=all table=host part=request claims_by_log=0:27,2:324,3:324,4:147,5:4656,7:169,8:702,9:1008,10:777,11:252,12:24,13:1454,14:1452,15:289,16:288,17:1,18:21,19:21
RESULT card_batching T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 seconds=3.209 claims_tables_seconds=0.158 bufs_peak_MB=3225.4 same_as_first=first laps=batching__the_claims__tables=0.158
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 scope=batching fn=alloc calls=180 seconds=0.0005
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 scope=batching fn=free calls=180 seconds=0.1027
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 scope=batching fn=put calls=15 seconds=0.0001
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 scope=batching fn=get calls=2 seconds=0.0000
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 scope=batching fn=copy calls=30 seconds=0.0699
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 scope=batching fn=fill2 calls=17 seconds=0.1791
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 scope=batching fn=widen calls=16624 seconds=0.0234
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 scope=batching fn=fold calls=71 seconds=1.0921
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 scope=batching fn=fold_base calls=15 seconds=0.3687
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 scope=batching fn=add_eq calls=11909 seconds=0.1591
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 scope=batching fn=add_at calls=14 seconds=0.0000
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 scope=batching fn=product_round calls=28 seconds=0.9872
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 scope=batching fn=zero calls=30 seconds=0.1808
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=1 scope=batching fn=claim_tables calls=15 seconds=0.0385
RESULT card_batching T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=2 seconds=3.219 claims_tables_seconds=0.156 bufs_peak_MB=3225.4 same_as_first=yes laps=batching__the_claims__tables=0.156
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=2 scope=batching fn=alloc calls=180 seconds=0.0004
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=2 scope=batching fn=free calls=180 seconds=0.1065
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=2 scope=batching fn=put calls=15 seconds=0.0001
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=2 scope=batching fn=get calls=2 seconds=0.0000
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=2 scope=batching fn=copy calls=30 seconds=0.0686
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=2 scope=batching fn=fill2 calls=17 seconds=0.1812
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=2 scope=batching fn=widen calls=16624 seconds=0.0229
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=2 scope=batching fn=fold calls=71 seconds=1.1010
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=2 scope=batching fn=fold_base calls=15 seconds=0.3661
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=2 scope=batching fn=add_eq calls=11909 seconds=0.1595
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=2 scope=batching fn=add_at calls=14 seconds=0.0000
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=2 scope=batching fn=product_round calls=28 seconds=0.9945
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=2 scope=batching fn=zero calls=30 seconds=0.1753
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=request run=2 scope=batching fn=claim_tables calls=15 seconds=0.0371
RESULT card_batching_shape T=32 R=16 piece=22 log_e=8 setting=all table=host part=R n=27 h=24 j=1 columns=8 claimed_columns=8 claims=843 long_claims=791 short_blocks=26 units=817 long_entries=177453648 backing_segments=21
RESULT card_batching_logs T=32 R=16 piece=22 log_e=8 setting=all table=host part=R claims_by_log=0:52,2:24,3:24,4:27,6:2,8:125,9:173,10:74,11:25,12:3,13:2,14:6,15:4,16:24,17:72,18:99,19:75,20:24,22:2,23:4,24:2
RESULT card_batching T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 seconds=3.298 claims_tables_seconds=0.170 bufs_peak_MB=3347.1 same_as_first=first laps=batching__the_claims__tables=0.170
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 scope=batching fn=alloc calls=114 seconds=0.0004
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 scope=batching fn=free calls=114 seconds=0.0886
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 scope=batching fn=put calls=8 seconds=0.0000
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 scope=batching fn=get calls=2 seconds=0.0000
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 scope=batching fn=copy calls=16 seconds=0.1114
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 scope=batching fn=fill2 calls=10 seconds=0.1722
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 scope=batching fn=widen calls=1422 seconds=0.0540
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 scope=batching fn=fold calls=54 seconds=0.7319
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 scope=batching fn=fold_base calls=8 seconds=0.1950
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 scope=batching fn=add_eq calls=791 seconds=0.7338
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 scope=batching fn=add_at calls=52 seconds=0.0000
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 scope=batching fn=product_round calls=27 seconds=1.0297
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 scope=batching fn=zero calls=16 seconds=0.0948
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=1 scope=batching fn=claim_tables calls=8 seconds=0.0852
RESULT card_batching T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=2 seconds=3.211 claims_tables_seconds=0.173 bufs_peak_MB=3347.1 same_as_first=yes laps=batching__the_claims__tables=0.173
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=2 scope=batching fn=alloc calls=114 seconds=0.0003
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=2 scope=batching fn=free calls=114 seconds=0.0757
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=2 scope=batching fn=put calls=8 seconds=0.0000
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=2 scope=batching fn=get calls=2 seconds=0.0000
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=2 scope=batching fn=copy calls=16 seconds=0.0929
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=2 scope=batching fn=fill2 calls=10 seconds=0.1726
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=2 scope=batching fn=widen calls=1422 seconds=0.0529
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=2 scope=batching fn=fold calls=54 seconds=0.7228
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=2 scope=batching fn=fold_base calls=8 seconds=0.1915
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=2 scope=batching fn=add_eq calls=791 seconds=0.7381
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=2 scope=batching fn=add_at calls=52 seconds=0.0000
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=2 scope=batching fn=product_round calls=27 seconds=0.9836
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=2 scope=batching fn=zero calls=16 seconds=0.0929
RESULT card_batching_fn T=32 R=16 piece=22 log_e=8 setting=all table=host part=R run=2 scope=batching fn=claim_tables calls=8 seconds=0.0868
```

```text
$ LOG_E=12 tensor card-batching 1024 512 28 both all runs=2 profile
RESULT card_batching_shape T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request n=32 h=24 j=6 columns=222 claimed_columns=222 claims=11890 long_claims=11215 short_blocks=37 units=11252 long_entries=4389167232 backing_segments=17
RESULT card_batching_logs T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request claims_by_log=0:27,2:324,3:324,7:1,9:136,10:4656,12:177,13:182,14:1,15:15,17:25,18:1958,19:2452,20:1044,21:540,23:14,24:14
RESULT card_batching T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 seconds=23.700 claims_tables_seconds=3.358 bufs_peak_MB=3338.4 same_as_first=first laps=batching__the_claims__tables=3.358
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 scope=batching fn=alloc calls=2732 seconds=0.0066
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 scope=batching fn=free calls=2732 seconds=0.9619
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 scope=batching fn=put calls=222 seconds=0.0001
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 scope=batching fn=get calls=2 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 scope=batching fn=copy calls=444 seconds=0.0601
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 scope=batching fn=fill2 calls=224 seconds=0.1702
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 scope=batching fn=widen calls=16624 seconds=1.4632
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 scope=batching fn=fold calls=1174 seconds=10.5082
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 scope=batching fn=fold_base calls=222 seconds=5.2922
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 scope=batching fn=add_eq calls=11215 seconds=0.5261
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 scope=batching fn=add_at calls=350 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 scope=batching fn=product_round calls=32 seconds=1.0358
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 scope=batching fn=zero calls=444 seconds=2.6299
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=1 scope=batching fn=claim_tables calls=222 seconds=1.0342
RESULT card_batching T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=2 seconds=23.900 claims_tables_seconds=3.386 bufs_peak_MB=3338.4 same_as_first=yes laps=batching__the_claims__tables=3.386
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=2 scope=batching fn=alloc calls=2732 seconds=0.0070
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=2 scope=batching fn=free calls=2732 seconds=1.0064
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=2 scope=batching fn=put calls=222 seconds=0.0001
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=2 scope=batching fn=get calls=2 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=2 scope=batching fn=copy calls=444 seconds=0.0604
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=2 scope=batching fn=fill2 calls=224 seconds=0.1720
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=2 scope=batching fn=widen calls=16624 seconds=1.4716
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=2 scope=batching fn=fold calls=1174 seconds=10.6458
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=2 scope=batching fn=fold_base calls=222 seconds=5.3100
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=2 scope=batching fn=add_eq calls=11215 seconds=0.5268
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=2 scope=batching fn=add_at calls=350 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=2 scope=batching fn=product_round calls=32 seconds=1.0281
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=2 scope=batching fn=zero calls=444 seconds=2.6473
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=request run=2 scope=batching fn=claim_tables calls=222 seconds=1.0142
RESULT card_batching_shape T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R n=27 h=24 j=1 columns=8 claimed_columns=8 claims=843 long_claims=791 short_blocks=26 units=817 long_entries=177453648 backing_segments=21
RESULT card_batching_logs T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R claims_by_log=0:52,2:24,3:24,4:27,6:2,8:125,9:173,10:74,11:25,12:3,13:2,14:6,15:4,16:24,17:72,18:99,19:75,20:24,22:2,23:4,24:2
RESULT card_batching T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 seconds=3.203 claims_tables_seconds=0.172 bufs_peak_MB=3347.1 same_as_first=first laps=batching__the_claims__tables=0.172
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 scope=batching fn=alloc calls=114 seconds=0.0004
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 scope=batching fn=free calls=114 seconds=0.0765
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 scope=batching fn=put calls=8 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 scope=batching fn=get calls=2 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 scope=batching fn=copy calls=16 seconds=0.1098
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 scope=batching fn=fill2 calls=10 seconds=0.1740
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 scope=batching fn=widen calls=1422 seconds=0.0545
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 scope=batching fn=fold calls=54 seconds=0.7217
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 scope=batching fn=fold_base calls=8 seconds=0.1880
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 scope=batching fn=add_eq calls=791 seconds=0.7200
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 scope=batching fn=add_at calls=52 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 scope=batching fn=product_round calls=27 seconds=0.9739
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 scope=batching fn=zero calls=16 seconds=0.0954
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=1 scope=batching fn=claim_tables calls=8 seconds=0.0880
RESULT card_batching T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=2 seconds=3.176 claims_tables_seconds=0.173 bufs_peak_MB=3347.1 same_as_first=yes laps=batching__the_claims__tables=0.173
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=2 scope=batching fn=alloc calls=114 seconds=0.0004
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=2 scope=batching fn=free calls=114 seconds=0.0727
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=2 scope=batching fn=put calls=8 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=2 scope=batching fn=get calls=2 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=2 scope=batching fn=copy calls=16 seconds=0.1018
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=2 scope=batching fn=fill2 calls=10 seconds=0.1721
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=2 scope=batching fn=widen calls=1422 seconds=0.0520
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=2 scope=batching fn=fold calls=54 seconds=0.7131
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=2 scope=batching fn=fold_base calls=8 seconds=0.1904
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=2 scope=batching fn=add_eq calls=791 seconds=0.7150
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=2 scope=batching fn=add_at calls=52 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=2 scope=batching fn=product_round calls=27 seconds=0.9756
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=2 scope=batching fn=zero calls=16 seconds=0.0950
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=12 setting=all table=host part=R run=2 scope=batching fn=claim_tables calls=8 seconds=0.0870
```

```text
$ DESCRIPTION=descriptions/llama-3.2-1b.txt tensor card-batching 1024 512 28 both all runs=1 profile
RESULT card_batching_shape T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request n=34 h=24 j=8 columns=860 claimed_columns=860 claims=13597 long_claims=12209 short_blocks=66 units=12275 long_entries=22198284800 backing_segments=14
RESULT card_batching_logs T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request claims_by_log=0:27,3:432,5:928,7:1,9:121,10:6208,15:242,17:22,19:421,20:33,21:2785,22:1045,23:1269,24:63
RESULT card_batching T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 seconds=86.876 claims_tables_seconds=13.950 bufs_peak_MB=3354.0 same_as_first=first laps=batching__the_claims__tables=13.950
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=alloc calls=12112 seconds=0.0257
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=free calls=12112 seconds=4.0579
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=put calls=860 seconds=0.0001
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=get calls=2 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=copy calls=1720 seconds=0.0626
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=fill2 calls=862 seconds=0.1565
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=widen calls=16420 seconds=5.3806
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=fold calls=6088 seconds=39.7750
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=fold_base calls=860 seconds=20.4834
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=add_eq calls=12209 seconds=0.6807
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=add_at calls=687 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=product_round calls=34 seconds=1.0114
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=zero calls=1720 seconds=10.1900
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=claim_tables calls=860 seconds=5.0309
RESULT card_batching_shape T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R n=31 h=24 j=5 columns=74 claimed_columns=74 claims=572 long_claims=425 short_blocks=8 units=433 long_entries=1501274112 backing_segments=19
RESULT card_batching_logs T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R claims_by_log=0:99,3:16,4:32,5:48,8:2,9:32,10:2,11:84,12:3,13:34,14:3,15:67,16:2,19:2,20:32,21:2,22:32,23:2,24:78
RESULT card_batching T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 seconds=9.112 claims_tables_seconds=0.996 bufs_peak_MB=3353.9 same_as_first=first laps=batching__the_claims__tables=0.996
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=alloc calls=880 seconds=0.0019
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=free calls=880 seconds=0.3277
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=put calls=74 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=get calls=2 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=copy calls=148 seconds=0.0286
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=fill2 calls=76 seconds=0.1521
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=widen calls=922 seconds=0.3793
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=fold calls=358 seconds=3.9337
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=fold_base calls=74 seconds=1.7570
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=add_eq calls=425 seconds=0.3831
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=add_at calls=116 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=product_round calls=31 seconds=0.9760
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=zero calls=148 seconds=0.8313
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=claim_tables calls=74 seconds=0.3403
```

```text
$ DESCRIPTION=descriptions/llama-3.1-8b.txt tensor card-batching 1024 512 28 both all runs=1 profile
RESULT card_batching_shape T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request n=36 h=24 j=10 columns=2446 claimed_columns=2446 claims=31789 long_claims=28920 short_blocks=73 units=28993 long_entries=68861689856 backing_segments=14
RESULT card_batching_logs T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request claims_by_log=0:27,3:864,5:1856,7:1,9:121,10:12608,15:482,17:22,19:21,20:809,21:4173,22:7617,23:3125,24:63
RESULT card_batching T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 seconds=243.250 claims_tables_seconds=41.389 bufs_peak_MB=3354.0 same_as_first=first laps=batching__the_claims__tables=41.389
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=alloc calls=39212 seconds=0.0753
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=free calls=39212 seconds=12.7857
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=put calls=2446 seconds=0.0004
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=get calls=2 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=copy calls=4892 seconds=0.0489
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=fill2 calls=2448 seconds=0.1375
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=widen calls=37028 seconds=14.9062
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=fold calls=22086 seconds=110.3824
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=fold_base calls=2446 seconds=57.9524
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=add_eq calls=28920 seconds=0.5184
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=add_at calls=1436 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=product_round calls=36 seconds=1.4501
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=zero calls=4892 seconds=29.3446
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=request run=1 scope=batching fn=claim_tables calls=2446 seconds=15.5975
RESULT card_batching_shape T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R n=33 h=24 j=7 columns=479 claimed_columns=479 claims=1530 long_claims=1143 short_blocks=28 units=1171 long_entries=8040346112 backing_segments=16
RESULT card_batching_logs T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R claims_by_log=0:195,3:32,4:64,5:96,8:2,10:66,11:65,12:230,13:66,14:3,15:3,16:130,20:2,22:66,23:96,24:414
RESULT card_batching T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 seconds=46.921 claims_tables_seconds=6.637 bufs_peak_MB=3343.4 same_as_first=first laps=batching__the_claims__tables=6.637
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=alloc calls=6297 seconds=0.0138
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=free calls=6297 seconds=2.1690
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=put calls=479 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=get calls=2 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=copy calls=958 seconds=0.0616
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=fill2 calls=481 seconds=0.1664
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=widen calls=2682 seconds=3.0824
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=fold calls=2940 seconds=21.6181
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=fold_base calls=479 seconds=11.1199
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=add_eq calls=1143 seconds=0.5020
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=add_at calls=324 seconds=0.0000
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=product_round calls=33 seconds=1.0068
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=zero calls=958 seconds=5.4015
RESULT card_batching_fn T=1024 R=512 piece=28 log_e=20 setting=all table=host part=R run=1 scope=batching fn=claim_tables calls=479 seconds=1.7733
```

## The census of Llama 3.1 8B's request, before and after

```text
$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card CARD_WITNESS=card CARD_SP1=after tensor-before model-memory-form 1024 512 28 all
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
RESULT form_order T=1024 R=512 piece=28 setting=all sp1=after engine_tensor_phase_bytes=123750365392 engine_beside_sp1_bytes=0 engine_beside_sp1_MB=0
```

```text
$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card CARD_WITNESS=card CARD_SP1=after tensor model-memory-form 1024 512 28 all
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
RESULT form_order T=1024 R=512 piece=28 setting=all sp1=after engine_tensor_phase_bytes=123750365392 engine_beside_sp1_bytes=0 engine_beside_sp1_MB=0
```


## The tests

`crates/tensor-card`'s tests with the host's build of the card's passes, as `scripts/m20-local.sh`'s part 1 runs them
(their lines `Running`, `running`, `test` and `test result`; the shell's clock and `time -p` around them):

```text
$ (cd crates/tensor-card && cargo test --release --locked)
START 08:57:21
     Running unittests src/lib.rs
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/batching.rs
running 2 tests
test the_claims_tables_cut_into_tiles_are_the_cpus ... ok
test the_batching_from_the_claims_tables_is_the_cpus_on_random_columns ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.26s
     Running tests/classes.rs
running 4 tests
test pack_writes_a_class_s_values_as_they_are_and_counts_the_others ... ok
test a_value_outside_its_class_is_a_problem_of_the_witness_not_a_value_cut_short ... ok
test r_s_copy_and_side_table_hold_the_weights_file ... ok
test the_operands_bound_on_the_table_are_the_cpus ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.52s
     Running tests/engine.rs
running 11 tests
test the_memory_of_m38_on_gpt2_at_16_and_16 ... ignored
test the_memory_of_m39_on_llama3_1b_at_16_and_16 ... ignored
test the_tables_passes_give_the_cpus_proof_on_llama3_1b_at_16_and_16 ... ignored, five proofs of Llama 3.2 1B's request of 16 + 16 tokens
test the_setting_n_refuses_a_witness_of_llama3_the_table_did_not_make - should panic ... ok
test the_setting_n_refuses_the_rotated_template - should panic ... ok
test the_setting_n_refuses_a_witness_the_table_did_not_make - should panic ... ok
test the_tables_passes_give_the_cpus_proof_on_gpt2_at_16_and_16 has been running for over 60 seconds
test the_tables_passes_give_the_cpus_proof_on_the_synthetic_gemma3_models has been running for over 60 seconds
test the_tables_passes_give_the_cpus_proof_on_the_synthetic_llama3_models has been running for over 60 seconds
test the_tables_passes_give_the_cpus_proof_on_the_synthetic_models has been running for over 60 seconds
test the_tables_passes_give_the_cpus_proof_with_r_from_the_mapped_file has been running for over 60 seconds
test the_tables_passes_give_the_cpus_proof_with_r_from_the_mapped_file ... ok
test the_tables_passes_give_the_cpus_proof_on_the_synthetic_models ... ok
test the_tables_passes_give_the_cpus_proof_on_the_synthetic_gemma3_models ... ok
test the_tables_passes_give_the_cpus_proof_on_the_synthetic_llama3_models ... ok
test the_tables_passes_give_the_cpus_proof_on_gpt2_at_16_and_16 ... ok
test result: ok. 8 passed; 0 failed; 3 ignored; 0 measured; 0 filtered out; finished in 1139.43s
     Running tests/gemm.rs
running 3 tests
test a_value_its_pieces_do_not_hold_is_refused ... ok
test the_pieces_products_are_the_plain_products_on_every_shape_of_llama3_1b_and_8b ... ok
test the_pieces_products_are_the_plain_products_with_more_columns_than_a_card_takes_at_once ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.19s
     Running tests/relations.rs
running 3 tests
test every_kind_of_gpt2_and_of_the_synthetic_models_gives_the_rusts_terms ... ok
test every_kind_of_gemma3_and_of_its_synthetic_models_gives_the_rusts_terms ... ok
test every_kind_of_llama3_and_of_its_synthetic_models_gives_the_rusts_terms ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
     Running tests/rows.rs
running 3 tests
test a_values_eight_digits_give_it_back ... ok
test r_s_rows_by_int8_products_are_the_encoded_columns_symbols ... ok
test r_s_combined_column_from_its_copy_is_axpy_bases ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
     Running tests/trees.rs
running 4 tests
test an_engine_refuses_another_permutation - should panic ... ok
test a_changed_constant_is_found ... ok
test the_tables_permutation_is_the_one_its_constants_give ... ok
test the_tables_trees_are_the_provers ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
     Running tests/witness.rs
running 10 tests
test every_part_is_the_cpus_on_gpt2_at_512_and_512 ... ignored, maps a file of 31 GB under out/ for the CPU's witness of a full request
test every_part_is_the_cpus_on_llama3_1b_at_512_and_512 ... ignored, maps large files under out/ for the CPU's witness of a full request of Llama 3.2 1B
test a_wrong_reply_of_llama3_is_the_cpus_to_refuse ... ok
test every_part_is_the_cpus_on_gpt2_at_16_and_16 ... ok
test a_wrong_reply_is_the_cpus_to_refuse ... ok
test every_part_is_the_cpus_on_llama3_1b_at_16_and_16 ... ok
test every_part_is_the_cpus_on_the_synthetic_llama3_models ... ok
test gemma3s_witness_stays_the_cpus ... ok
test every_part_is_the_cpus_on_the_synthetic_models ... ok
test the_host_holds_what_it_reads_and_no_zeros_for_the_rest ... ok
test result: ok. 8 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 2.92s
   Doc-tests tensor_card
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
real 1156.12
user 2981.24
sys 597.96
EXIT 0
END 09:16:37
```

`scripts/m20-local.sh --no-cargo`, its parts 2 to 4: clang's syntax check of `cuda/card.cu`, the figures' tests,
and the rental's scripts rehearsed with stand-ins and the bundle's files (`tests/m20/test_m41.py` among them). The
new files were added to a copy of git's index (`git add -N`), which `tests/m20/test_scripts.py` reads:

```text
$ scripts/m20-local.sh --no-cargo
START 09:16:55
== 2. the card's code, clang's syntax check
SYNTAX ok sm_89 --cuda-device-only
SYNTAX ok sm_89 --cuda-host-only
SYNTAX ok sm_90 --cuda-device-only
SYNTAX ok sm_90 --cuda-host-only
== 3. the figures' tests (tests/stage4/test_m20_card.py, test_m22_card.py, test_m23_card.py, test_m25_h200.py, test_m26_card.py, test_m27_card.py, test_m32_plan.py, test_m32_h200.py, test_m34_h200.py)
OK (skipped=1)
OK
OK
OK
OK
OK
OK
OK
OK
== 4. the rental's scripts, rehearsed with stand-ins, and the bundle's files (tests/m20/test_scripts.py, test_m32.py, test_m34.py, test_m36.py, test_m38.py, test_m39.py, test_m40.py, test_m41.py)
OK
OK
OK
OK
OK
OK
OK
OK
M20 LOCAL PARTS 2 TO 4 PASSED
EXIT 0
END 09:19:29
```

`scripts/test-all.sh --quick`, with the same copy of the index, then ended with its lines `wall time of this script:
2133 s` and `ALL TESTS PASSED` (19 Dec 2026, 09:24 to 09:59 IST); its step 3 ran `scripts/m20-local.sh` whole again,
`tests/engine.rs` passing in 1,121.08 s.

## The card's check rehearsed

`tests/m20/test_m41.py`, in `scripts/m20-local.sh`'s part 4, renders the lines of `tensor card-session` that
`scripts/m41-card.sh` reads from the format strings of `crates/tensor-host/src/card.rs`, the phase's name from
`crates/tensor/model-prove/src/prover.rs` (`PHASES`) and the step's from `crates/tensor-card/src/engine.rs` (its lap),
and checks that each of the script's six patterns matches a rendered line at off and at all. It then sources the script
into a shell with `set -euo pipefail` and runs `m41_card_check` with a stand-in for `tensor` that prints those lines,
M38's times put in: the four lines `M41CHECK` word for word, the switches left out of the caller's shell, a goal not
met said and still a pass, six ways to stop each with its own line `M41CHECK STOPPED`, and a call with too few
arguments refused. No card ran it.

```text
$ python3 -I tests/m20/test_m41.py -v
test_a_wrong_call_is_refused (__main__.CardCheck.test_a_wrong_call_is_refused) ... ok
test_every_pattern_it_matches_is_a_line_the_code_prints (__main__.CardCheck.test_every_pattern_it_matches_is_a_line_the_code_prints) ... ok
test_it_goes_on_and_says_the_goal_where_the_sessions_are_the_codes (__main__.CardCheck.test_it_goes_on_and_says_the_goal_where_the_sessions_are_the_codes) ... ok
test_it_parses (__main__.CardCheck.test_it_parses) ... ok
test_it_stops_for_its_reason (__main__.CardCheck.test_it_stops_for_its_reason) ... ok

----------------------------------------------------------------------
Ran 5 tests in 2.772s

OK
```

## The figures

The output of `model/m41_batching.py`, which reads this record, M38's (`research/runs/M38-h200.md`) and M16's
(`research/runs/M16-cards.md`, through `model/m16_cards.py`):

```text
$ python3 -I model/m41_batching.py
M41: the step of the batching that makes the claims' tables (CARD_MEMORY=all), before and after its fix

1. The laptop's times (measured; research/runs/M41-laptop.md): the bench on synthetic values in each
   request's layout, the host's build of the card's passes, the setting all; the median of the runs:
   request                          part      step before     after   ratio  batching before     after   ratio
   GPT-2 124M, 16 + 16 tokens       request       0.375 s   0.157 s   2.39x          3.404 s   3.214 s   1.06x
   GPT-2 124M, 16 + 16 tokens       R             0.629 s   0.171 s   3.67x          3.522 s   3.255 s   1.08x
   GPT-2 124M, 512 + 512 tokens     request       6.267 s   3.372 s   1.86x         25.580 s  23.800 s   1.07x
   GPT-2 124M, 512 + 512 tokens     R             0.636 s   0.172 s   3.69x          3.558 s   3.189 s   1.12x
   Llama 3.2 1B, 512 + 512 tokens   request      29.069 s  13.950 s   2.08x        101.638 s  86.876 s   1.17x
   Llama 3.2 1B, 512 + 512 tokens   R             2.543 s   0.996 s   2.55x         10.548 s   9.112 s   1.16x
   Llama 3.1 8B, 512 + 512 tokens   request      93.348 s  41.389 s   2.26x        298.306 s 243.250 s   1.23x
   Llama 3.1 8B, 512 + 512 tokens   R            11.817 s   6.637 s   1.78x         54.482 s  46.921 s   1.16x
   The engine's own count of its buffers in the batching, before and after: the same at every request and part (measured).
   The census of Llama 3.1 8B's request of 512 + 512 tokens, every block held, SP1's server after (derived,
   `tensor model-memory-form`): the same lines before and after; its peak 123,750 MB in the phase arguments, the batching 96,596 MB (its second pass's).

2. The counts of each request (derived from the record's claims; request and R together): the values the
   old step added one after another (S), the columns made again (C), the entries its sums read (E):
   GPT-2 124M, 16 + 16 tokens       J 2/1    S   75.92 M   C    23   E   0.26 G
   GPT-2 124M, 512 + 512 tokens     J 6/1    S  109.86 M   C   230   E   4.57 G
   Llama 3.2 1B, 512 + 512 tokens   J 8/5    S   27.11 M   C   934   E  23.70 G
   Llama 3.1 8B, 512 + 512 tokens   J 10/7   S   21.02 M   C 2,925   E  76.90 G

3. M38's step on one H200 (measured, research/runs/M38-h200.md) over S (derived):
   GPT-2 124M, 16 + 16 tokens:   8.116 s (median of three)    over S: 106.9 ns
   GPT-2 124M, 512 + 512 tokens: 11.903 s (mean of five)    over S: 108.3 ns
   Within 1.3% of each other (the check: within 2%), while C is 23 and 230: the old step on the card is the serial sums.

4. The step projected on an H200 (projected), a request; the model step = c S + m C + u E before the fix,
   m C + a C + u E after it, a = 60 us a column (assumed), no cost a claim (assumed):
   Case 1: u = 4.74 ps, an element combined of M16's bench on the H200 (measured); c, m fitted:
     c = 106.7 ns a serial value, m = 0.702 ms a column, u = 4.74 ps an entry (derived)
     request                             before     after   removed
     GPT-2 124M, 16 + 16 tokens         8.116 s   0.019 s   8.097 s
     GPT-2 124M, 512 + 512 tokens      11.903 s   0.197 s  11.706 s
     Llama 3.2 1B, 512 + 512 tokens     3.661 s   0.824 s   2.837 s
     Llama 3.1 8B, 512 + 512 tokens     4.661 s   2.593 s   2.067 s
   Case 2: m = 0; c and u fitted (the most of the old step that the entries can explain):
     c = 106.8 ns a serial value, m = 0.000 ms a column, u = 37.70 ps an entry (derived)
     request                             before     after   removed
     GPT-2 124M, 16 + 16 tokens         8.116 s   0.011 s   8.105 s
     GPT-2 124M, 512 + 512 tokens      11.903 s   0.186 s  11.717 s
     Llama 3.2 1B, 512 + 512 tokens     3.789 s   0.950 s   2.839 s
     Llama 3.1 8B, 512 + 512 tokens     5.144 s   3.075 s   2.069 s

5. GPT-2 124M's whole batching after the fix, projected: M38's batching less M38's step (measured), plus the
   step projected; beside the setting off's batching, measured by M38 on the same machine. The goal: no slower.
   M38's batching a request and its step (measured; medians of three at 16 + 16 tokens, means of five at 512 + 512):
     16 + 16 tokens, all       8.365 s, the step 8.116 s
     512 + 512 tokens, all    12.208 s, the step 11.903 s
     512 + 512 tokens, N = 2  12.827 s, the step 12.215 s
   Case 1:
     16 + 16 tokens, all        0.27 s a request, against off's 1.40 s: met
     512 + 512 tokens, all      0.50 s a request, against off's 3.10 s: met
     512 + 512 tokens, N = 2    1.12 s a request, against off's 3.10 s: met
   Case 2:
     16 + 16 tokens, all        0.26 s a request, against off's 1.40 s: met
     512 + 512 tokens, all      0.49 s a request, against off's 3.10 s: met
     512 + 512 tokens, N = 2    1.11 s a request, against off's 3.10 s: met

6. The card's check (scripts/m41-card.sh): GPT-2 124M's sessions of five requests of 512 + 512 tokens at off and
   all, as M38's first two (268.6 s and 293.4 s, measured), the second's batchings as projected:
   case 1: 0.140 GPU-hours (projected); case 2: 0.140 GPU-hours (projected), on one H200, without building the command tensor.

What only a card can show: the step's time with the new kernels, and the batching at off and all on the
same machine; scripts/m41-card.sh, the card's check for the next rental, measures GPT-2 124M's.
```
