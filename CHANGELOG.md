# Changelog

What each release holds. Every figure is from a record of this repository, with its grade; `RESULTS.md` has them
all, milestone by milestone.

## v0.3.0, 21 Dec 2026 (Llama 3.1 8B, 16 to 21 Dec 2026)

- **The benchmark's fidelity check of Llama 3.1 8B Instruct, and the adapter's rehearsal** (milestone M44, sections 5
  and 8, 21 Dec 2026; `research/runs/M44-instruct-8b.md`). The rehearsal of the inference-proofs benchmark's adapter on
  one rented H200 proved a session of five requests of the Instruct model and verified each proof through the adapter:
  259.5 s a reply with the session's set-up held in, 6,020 times the benchmark's serving time (derived by the
  benchmark's formulas; one session, on a machine with 16 CPUs); `R` took 643.1 s there (measured). The benchmark's own
  reference image gave the top tokens of fifteen replies, the session's five and ten written on the laptop with the
  same file: 97.323 % of fresh positions, above the bar (Q3_K_S, 74.187 %) and the threshold T_upper (92.730 %), not
  above T_green (99.186 %): "Mostly met" as this repository reads the standard's section 8.4 (derived,
  `model/m44_instruct.py`, whose row's lines `SCORE` are now `source=run`). README's table gains Llama 3.1 8B's row,
  milestone M43's (250.0 s a reply, 5,798x), and `model/public.py` checks it. The benchmark's own runs decide the
  figures it states. Llama 3.1 8B Instruct is Meta's model, released under Meta's Llama 3.1 Community License
  Agreement; whoever runs `scripts/m30-setup.sh` is bound by it.
- **Llama 3.1 8B Instruct, the model of the inference-proofs benchmark's 8B rung** (milestone M44, 21 Dec 2026;
  `research/runs/M44-instruct-8b.md`). `scripts/m30-setup.sh 8b-instruct` downloads, without a token, the copy that
  the benchmark pins (`unsloth/Llama-3.1-8B-Instruct` at `4699cc75`), holds each of its ten files to the size and
  SHA-256 of the benchmark's workload `l1-l31-8b-p512-o512`, and converts it: its four weight files and their index are
  Meta's bytes. The integer weights file is 8,038,383,436 bytes, SHA-256 `160e55c9...a5d5`, and its `R`
  `611d9569...0541`, made in 627.3 s on the laptop (measured); on the benchmark's machine 669 to 728 s (projected,
  `model/m44_instruct.py`). A new description, `descriptions/llama-3.1-8b-instruct.txt`, has Llama 3.1 8B's fields
  but the model's name; the witness of a request of 16 + 16 tokens holds. The conjectured bound of D-026 for Llama
  3.1 8B and its Instruct model and the program recorded since M37: Q x 2^-100.25 + Q^2 x 2^-247.9 + e_SP1, no term
  under 100 bits (derived, `model/m44_bound.py`; `SECURITY.md`). `INTEGRATION.md` gives the commands from the
  download to a proof. The benchmark's top-token fidelity check of the Instruct model is left to the adapter's
  rehearsal on a rented machine. Llama 3.1 8B Instruct is Meta's model, released under Meta's Llama 3.1 Community
  License Agreement; whoever runs `scripts/m30-setup.sh` is bound by it. The guest program is M37's, unchanged.
- **R's copy once a session, and SP1 beside the next tensor proof** (milestone M43, 20 Dec 2026, the laptop's part;
  `research/runs/M43-h200.md`). With the cells held by form (`CARD_MEMORY=all` or N), `tensor card-session` makes `R`'s
  copy on the card and its side table once, at the first request's first use of `R`, and hands them from each request's
  engine to the next: in milestone M42's session of Llama 3.1 8B on one H200 the copy took 45.1 to 46.1 s of each
  request's 196 to 197 s tensor proof (measured). The copy is also made a new way, packed to a byte an entry on the
  host's threads and sent as bytes, where M38's way sent 8 bytes an entry and packed them on the card: on the laptop,
  Llama 3.2 1B's copy took 1.354 s against 3.892 s, the same bytes (measured). A session has a third order,
  `CARD_SP1=overlap`: SP1's proof of request k is made while the card makes request k + 1's tensor proof. On the
  laptop's host build of the card's table, every tensor proof and claim of a session is `card-prove`'s in every order and
  at every memory setting, and SP1's public values are the same (with SP1's prover `mock`, which makes no proof). With
  SP1's server beside it, Llama 3.1 8B's engine fits the card's line of 132.1 GB with 21 of its 32 blocks held (derived).
  SP1's guest on M42's proof of 512 + 512 tokens counts 455,022,508 cycles and 572,931,955 gas, a quarter of it the
  opening of the request (measured on the laptop). On one rented H200, 20 Dec 2026, sessions of five requests of
  512 + 512 tokens with both: Llama 3.1 8B's `R` copy was made once in 12.469 s, where M42's session spent 45.707 s a
  request (measured, another H200); a reply of a session of five took 250.0 s with the set-up marked, 5,798 times the
  benchmark's serving time (asserted) per request of the session, against the 176.5 to 213.0 s projected; GPT-2
  124M's 39.2 s. The order `overlap` saved GPT-2 124M 9.4 % a reply and cost Llama 3.1 8B 0.7 %: side by side, its two
  proofs took 1.009 of their time one after the other (derived, `model/m43_h200.py`). One request proved alone gains
  nothing from it. Every tensor proof and claim was M42's, byte for byte, and the ten SP1 proofs verify on the laptop.
  The guest program and every proof's bytes are as they were.
  Llama 3.2 1B and Llama 3.1 8B are Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community License
  Agreements; whoever runs `scripts/m30-setup.sh` is bound by them. New: `crates/tensor-card/tests/rcopy.rs`,
  `model/m43_plan.py`, `model/m43_h200.py`, `scripts/m43-gpu.sh`, `scripts/m43-session.sh`, `scripts/m43-bundle.sh`.

- **The batching's claims' tables a column at a time** (milestone M41, 19 Dec 2026; `research/runs/M41-laptop.md`).
  With the cells held by form (`CARD_MEMORY=all` or N), the batching's first pass, the claims' tables, called the
  card's table three times a claim and added each claim's partial sums in one thread a sum, up to 16,384 values one
  after another for GPT-2 124M's request of 512 + 512 tokens: on one H200 that step took about 11.9 s of each request,
  where the whole batching took 3.1 s with the setting off (M38, measured). It now calls the table once a claimed
  column, each unit's sums cut into tiles of at most 2^16 entries (more at large J), a block of threads a tile. The
  sums are of the same field elements, so every proof is the same bytes: the CPU prover's, word for word, on the
  laptop's host build of the card's passes, at off, every block held, 2 blocks and 1, on the synthetic models and on
  GPT-2 124M's request of 16 + 16 tokens. On the laptop the step took 1.8 to 3.7 times less time on four requests
  (measured; a new bench, `tensor card-batching`). On an H200 the step is projected at 0.19 to 0.20 s of GPT-2 124M's
  request of 512 + 512 tokens, so its whole batching at 0.49 to 0.50 s with every block held and 1.11 to 1.12 s with 2
  blocks, against 3.10 s with the setting off (projected, `model/m41_batching.py`); at Llama 3.2 1B's and Llama 3.1
  8B's, whose larger J made the old step's serial sums shorter, 3.7 to 3.8 s before and 0.8 to 1.0 s after, and 4.7 to
  5.1 s before and 2.6 to 3.1 s after (projected). No card has run it: `scripts/m41-card.sh` holds the card's check for
  a rental, 0.140 GPU-hours on one H200 (projected). The guest program, `R` and every proof's bytes are as they were.
  Llama 3.2 1B and Llama 3.1 8B are Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community License
  Agreements; whoever runs `scripts/m30-setup.sh` is bound by them. New: `tensor card-batching`, `scripts/m41-card.sh`,
  `model/m41_batching.py`.

- **The session's order** (milestone M40, 19 Dec 2026; `research/runs/M40-session.md`). `tensor card-session` can
  make all of a session's tensor proofs before it starts SP1's GPU server (`CARD_SP1=after`), and give the card back
  between them: the pool of the engine's buffers trimmed to nothing and the table's own buffers freed. `beside`, the
  default, keeps M35's order. On the laptop, with SP1's CPU prover on a synthetic model, both orders gave the same
  tensor proofs and claims, byte for byte, and SP1 proofs with the same public values, each verified. A session now
  hashes the weights file once, not once a request. In the census, Llama 3.1 8B's request of 512 + 512 tokens then
  holds at most 119.6 GB of one card, under the line of 132.1 GB, where SP1's server beside the engine would bring it
  to 148.2 GB (derived). No card has run the order yet: two sessions of GPT-2 124M on one H200 are projected at 0.180
  GPU-hours. The guest program is as it was, and the session's tensor proofs are still `tensor card-prove`'s. New:
  `scripts/m40-session.sh` and `scripts/m40-peaks.py` for a rented card, `scripts/m40-census.sh`,
  `model/m40_session.py`.

- **The witness of Llama 3's form on the card** (milestone M39, 19 Dec 2026; `research/runs/M39-laptop.md`,
  `docs/07-stage4-build-b.md`, section 21). The card's table makes the witness of Llama 3's form of the rotated template
  a block at a time, as it makes GPT-2's since M36, its products by int8 products (cuBLAS's on a card) of operands cut
  into pieces of 7 bits, with 32-bit sums that reach at most 0.9999 of 2^31 at any size the statement takes (derived,
  `model/m39_int8.py`); with it `CARD_MEMORY=all` and `CARD_MEMORY=N` hold Llama's blocks too. On the laptop's host
  build of the card's passes the witness is the CPUs', cell for cell, on the synthetic models of Llama 3's form and on
  Llama 3.2 1B's request of 16 + 16 tokens, and every proof the CPU prover's, word for word, with every block held and
  with 2; no card has run it. Gemma 3's form keeps the CPUs' witness. Its census (`model/m39_census.py`, derived) is
  within 2 % of the engine's own count on that request, and puts Llama 3.1 8B with SP1's server beside under a line a
  tenth below an H200's 140,000 MiB (assumed) with 18 of its 32 blocks held, a card's peak projected. The guest program,
  `R` and every proof's bytes are as they were. New: `scripts/m39-gpu.sh` and `scripts/m39-bundle.sh` for a rented card,
  0.93 GPU-hours projected (0.70 to 1.50; `model/m39_plan.py`); `scripts/m39-laptop.sh`, `model/m39_census.py`. Llama
  3.2 1B and Llama 3.1 8B are Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community License Agreements;
  whoever runs `scripts/m30-setup.sh` is bound by them.

- **M38 on one H200** (milestone M38, 18 Dec 2026 (UTC); `research/runs/M38-h200.md`, `docs/07-stage4-build-b.md`,
  section 20). The card ran the memory of M38 on GPT-2 124M: M35's five requests of 512 + 512 tokens took 58.676 s a
  reply with `CARD_MEMORY=all` and 61.753 s with `CARD_MEMORY=2`, where the same machine took 53.712 s with M36's
  switches alone, for an engine's peak on the card of 26,368 MB and 19,795 MB where it was 36,884 MB (measured; one
  session each way). Every tensor proof was the first session's, byte for byte, and request 0's SP1 proof VERIFIED on
  the laptop. 1.188 GPU-hours on two machines: the first stopped after the card's check had passed, on the run
  script's reading of a test's line, which `scripts/m38-gpu.sh` now reads as cargo prints it (`tests/m20/test_m38.py`).
  New: `model/m38_h200.py`.

- **N blocks held, and the switch** (milestone M38, second part, 18 Dec 2026; `research/runs/M38-census.md`,
  `docs/07-stage4-build-b.md`, section 20). The card's engine can hold N of GPT-2's blocks at once and make each other
  block again where a pass reads it, with the same proof word for word on the laptop's host build of the card's
  passes, at 2 blocks and at 1; `CARD_MEMORY=all` or `CARD_MEMORY=N` switches the memory of M38 on for `tensor
  card-prove` and `tensor card-session`, off by default; one H200 ran it (above). The census counts the setting as
  built: on GPT-2 124M's request of 16 + 16 tokens with 2 blocks held it is 1.0071 of the engine's own count; at
  512 + 512 tokens the engine's peak with 2 of GPT-2 124M's blocks held is 21.4 GB, against 26.4 GB with every block
  (derived), and Llama 3.1 8B with SP1's server beside would come under a line of 132.1 GB with 25 of its 32 blocks
  held, 130.2 GB (projected: the card makes GPT-2's blocks again only). The guest program, `R` and every proof's bytes
  are as they were. New: `scripts/m38-gpu.sh` and `scripts/m38-bundle.sh` for a rented card, `model/m38_plan.py`.
- **The card's memory by form, first part** (milestone M38, 18 Dec 2026; `research/runs/M38-census.md`,
  `docs/07-stage4-build-b.md`, section 19). The card's engine can hold every cell of a request at its class by form, a
  byte, two, four or a whole word (`crates/tensor/model-prove/src/widths.rs`), `R` as the weights file's int8 entries
  and a side table, and make the request's columns again where they are read, with the same proof word for word on
  the laptop's host build of the card's passes; the second part's switch turns it on, and one H200 ran it (above).
  `tensor model-memory-form` counts its buffers from a description: on GPT-2 124M's request of 16 + 16 tokens
  1.00002 of the engine's own count, which is 0.592 of M36's way; at 512 + 512 tokens the engine's peak is 26.4 GB for
  GPT-2 124M, 29.4 GB for Gemma 3 270M, 47.6 GB for Llama 3.2 1B and 110.6 GB for Llama 3.1 8B (derived). The guest
  program, `R` and every proof's bytes are as they were. New: `scripts/m38-census.sh`, `model/m38_census.py`.
- **The request laid out block by block; the program recorded again** (milestone M37, 18 Dec 2026;
  `research/runs/M37-general.md`, `research/runs/M37-layout.md`, `docs/07-stage4-build-b.md`, section 18). The
  request's columns are laid out a part at a time: the embedding's, one part a block of the model, the head's, and
  last the exceptions and the counts of the tables' rows, each part from a column boundary
  (`crates/tensor/model/src/layout.rs`). A block's columns are then its own: a prover can commit them before the
  later blocks exist, so it may hold some blocks on the card and make the others again, with the same proof; today's
  prover still holds them all. At 512 + 512 tokens the request takes 222 columns of 2^24 cells for GPT-2 124M (211
  before), 353 for Gemma 3 270M (335), 860 for Llama 3.2 1B (847) and 2,446 for Llama 3.1 8B (2,440), n unchanged
  (derived). On GPT-2 124M's full request the guest's gas rose by 783,798 PGU, 0.33 %, where 588,518 were projected
  (measured in SP1's executor, not a proving time), and the CPU prover took 2,087.8 s where M33's run took 2,037.4 s
  (one run each, days apart); on its request of 16 + 16 tokens, whose 15 parts take 15 columns where its cells took
  4, the gas rose by 0.98 %, and the CPU prover took 75.718 s where M33's build took 49.187 s (medians of three).
  `R`, every relation and the transcript's steps are as they were; GPT-2 124M's statement is the one before, digest
  for digest, but the request's layout. A tamper case of each template, a column of the wrong part: 54 cases of
  GPT-2's template, 60 of Gemma 3's form and 58 of Llama 3's, refused natively and in the guest; a refused case
  shows that this change was refused, and nothing about changes that were not tried. The program is recorded again
  with RMSNorm's change below (1,622,640 bytes, SHA-256 `c3bb3e47…2325`): the verifier of `main` refuses M34's
  proof, the asset of `v0.2.0`, as another program's, and the proof verifies at the tag with the tag's script. New:
  `scripts/m37-layout.sh`, `model/m37_layout.py`.
- **RMSNorm's quotient held by form** (18 Dec 2026; `model/norm_ranges.py`, `docs/07-stage4-build-b.md`, section
  1). In RMSNorm's row of the rotated template, `n q2 + rem2 = ss` is a relation in the field, with the quotient
  held below 2^52 and the remainder from 0 to `n - 1`; it is the relation of the integers only where `n 2^52 <= p`,
  up to a width of 4,095 (derived, `model/norm_ranges.py`). Llama 3's form took a width of 4,096, Llama 3.1 8B's:
  at that width a row whose sum of squares is at most 2^32 - 2 had a second quotient, `(ss + p) div n`, that met
  every check of the row (measured, `crates/tensor/model-prove/tests/second_quotient.rs`, on the code before the
  change). The quotient is now held below 2^48 in Llama 3's form, its residual's bound squared, exact to a width of
  65,535; Gemma 3's form keeps 52 bits. GPT-2's template, whose LayerNorm quotient of 51 bits is exact to a width of
  8,191, now takes a width below 2^13 (it took 2^16). GPT-2 124M (768), Gemma 3 270M (640) and Llama 3.2 1B
  (2,048) are within the conditions before and after, and GPT-2 124M's statement is the one before, digest for
  digest. A tamper case of each form, "RMSNorm's second quotient", is refused natively and in the guest (with
  milestone M37's case, 60 cases of Gemma 3's form and 58 of Llama 3's); a refused case shows that this change was
  refused, and nothing about changes that were not tried. The change is in the guest's code: the program is
  recorded again with M37's layout (above). The program `v0.2.0` marks is of the code before it.
- **The trees and the witness on the card** (milestone M36, 17 Dec 2026; `research/runs/M36-h200.md`,
  `research/runs/M36-card.md`, `docs/07-stage4-build-b.md`, section 17). Two switches of the commands that prove on a
  card, off unless they are set: `CARD_TREES=card` makes the Merkle trees with SP1's permutation on the card, for
  every model, and `CARD_WITNESS=card` makes GPT-2 124M's witness there, a block at a time. The tensor proofs are the
  same bytes and the guest program is the one `v0.2.0` marks. On one rented H200 a session of five requests of
  512 + 512 tokens took 52.373 s a reply with both on and 72.969 s with both off (derived from measured sessions; one
  each way): 3,794 times the benchmark's serving time, which is asserted, and 3,869 times serving measured on the same
  machine in 32-bit floats. Not run through the benchmark's harness. New command: `tensor card-trees`, which compares
  the card's permutation and a tree with SP1's.
- **Llama 3.1 8B through the library** (milestone M31, 16 and 17 Dec 2026; `research/runs/M31-llama3-8b.md`,
  `docs/07-stage4-build-b.md`, section 15). On a rented machine's CPUs, no GPU, 0 GPU-hours, with the program that
  `v0.2.0` marks, unchanged: its integers give the float model's top token at 98.02 % of the positions; its request of
  16 + 16 tokens was proved, verified natively and in SP1's executor, and its 56 tamper cases were refused
  on the laptop (a refused case shows that this change was refused, and nothing about changes that were not tried);
  and its full request's memory was counted by the census against the benchmark's machine, 235,639 MB on the card at
  its peak against an H200's 141 GB (measured). New: `scripts/m31-llama3-8b.sh`, `scripts/m31-measure.py` and
  `model/m31_llama3_8b.py`.

## v0.2.0, 15 Dec 2026 (build B, 7 to 15 Dec 2026)

The second design, build B (`plan/DECISIONS.md`, D-024 and D-025; `docs/07-stage4-build-b.md`): this project's own
prover makes a proof of the tensor work of a model's forward pass beside the zkVM, a program in SP1 6.10.0, as
released, verifies that proof, and SP1 proves the program's run. The release (`release/v0.2.0/NOTES.md`) marks the
guest program recorded on 13 Dec 2026 and holds milestones M14 to M35; until that day the draft marked the program of
9 Dec 2026, and the entries from 11 Dec 2026 stood under "Not released".

- **A session of five requests through the benchmark's harness** (milestone M35, 15 Dec 2026;
  `research/runs/M35-h200.md`). GPT-2 124M's five requests of 512 + 512 tokens proved on one rented H200 with the
  same program, through the inference-proofs benchmark's harness and an adapter on a fork of its repository, which
  writes the replies at once and proves the five in one `tensor card-session`, built for x86-64-v4: 74.054 s of
  proving a reply, the prove call less the replies' writing over five, set-up included (derived). That is 5,364 times
  the benchmark's serving time, which is asserted, and 5,581 times serving measured on the same machine in 32-bit
  floats, 0.013269 GPU-seconds (both derived by `model/m35_h200.py`; one session, vLLM untuned, the ladder's top rung
  not run). The five proofs VERIFIED with no GPU and no network; the benchmark's controls were refused; the x86-64-v3
  and x86-64-v4 builds gave one tensor proof. 0.728 GPU-hours. The README's row of GPT-2 124M is this run's since; the
  release's asset stays M34's proof.
- **One proof**, published as the release's asset, and not tracked
  (`release/v0.2.0/SHA256SUMS`, `release/v0.2.0/NOTES.md`): GPT-2 124M's full request in 66.556 s on one rented
  NVIDIA H200 with 15 CPUs, with the program recorded on 13 Dec 2026 (measured, one proof;
  `research/runs/M34-h200.md`). That is 4,821 times the serving time that the inference-proofs benchmark gives for an
  H200, 0.013806 GPU-seconds, of its run of 9 Dec 2026 in 32-bit floats, which is asserted, and 4,895 times serving
  measured on the same machine in 32-bit floats, 0.013596 GPU-seconds, with a serving set-up that was untuned (both
  derived by `model/m34_h200.py`). Until 13 Dec 2026 the draft named M27's proof of 9 Dec 2026, of the program
  before (`research/runs/M27-h200.md`).
- **Its own verifier.** Build B's guest program is recorded (`programs/tensor-model-guest`,
  `crates/tensor-model-verifier/program.txt`), and `scripts/verify-release-b.sh` verifies the proof on a laptop
  with `crates/tensor-model-verifier`: no GPU, no weights, no SP1 toolchain. The SHA-256 of
  the model's description in the public values is the reader's to compare: nothing in the proof ties it to the
  weights (`SPEC-0001`, section 10).
- **The served model and the proved one.** The float GPT-2 124M was served; its integer version (`SPEC-0003`) was
  proved. On the benchmark's own fidelity check, as this repository reads it, the integer replies pass and are rated
  "Mostly met", not the top rating (`research/runs/fidelity-gate.md`).
- **Which program the tag marks** (13 Dec 2026). The release marks the program milestone M33 recorded, and names
  M34's proof of it. Until 13 Dec 2026 it marked M27's program, at commit `a7ec9be`, where M27's proof still verifies
  with that commit's `scripts/verify-release-b.sh`. The tag is the maintainer's.
- **The stated level.** Build B's checks are this repository's own design, and nobody outside the project has
  audited them or the code; the project's own review of the verifier is `research/review-2026-12-09-verifier.md`.
  Since 14 Dec 2026 build B states one conjectured bound (`plan/DECISIONS.md`, D-026), and since 15 Dec 2026 its
  documents say it in one sentence (D-029): Build B's stated soundness level is this conjectured bound: its basis is
  heuristic, and no written argument yet covers its protocol as composed (`SECURITY.md`).
- **The stages numbered anew** (14 Dec 2026; `plan/DECISIONS.md`, D-027). Build B, "stage 4, option B" until that
  day, is stage 3, done with milestones M33 and M34. The inner-product precompile, stage 3 until then, is dropped:
  costed at milestone M13, never built. Stage 4 is the next goal (`plan/ROADMAP.md`, "Now"): 1,000x for GPT-2 124M's
  full request; about 100 models through the general prover, Llama 3.1 8B first; a test environment in one
  container image, a proposal; and larger models.
- **A session of requests in one process** (15 Dec 2026; `INTEGRATION.md`). `tensor card-session` loads the
  weights file and `R` once, starts SP1's prover and sets up its key once, then makes each request's tensor proof and
  SP1's proof and writes each file as soon as it is made. Its tensor proofs are those of `card-prove`, byte for byte;
  `card-prove` and `card-sp1-prove` stay. `INTEGRATION.md` also says how we write a session's replies: one
  `tensor model-request` process for each reply, at the same time, up to the host's cores.
- **A cleaner `main`** (14 Dec 2026). What only the first design's finished milestones used, its spikes, M12's patch
  to SP1's GPU server and 27 scripts, was moved off `main`, never lost: every file is at commit `cc8f146`
  (`research/log.md`, 14 Dec 2026). The first design's two proofs of `v0.1.0` verify with
  `scripts/verify-release.sh` at the tag.
- **A shorter README** (14 Dec 2026; `plan/DECISIONS.md`, D-028). It gives the current design, build B, with the
  three models' figures and records, what a proof states and does not, one command that checks the published proof,
  and the roadmap in five lines. What it held besides moved to `RESULTS.md`, `BUILDING.md`, `plan/ROADMAP.md` and
  `docs/02-designs.md`, where `model/public.py --check` holds it. `INTEGRATION.md` and `ADDING-A-MODEL.md` lead with
  build B.

The milestones, newest first:

- **GPT-2 124M on one H200 with M33's program** (milestone M34, 13 Dec 2026; `RESULTS.md`, milestone M34;
  `docs/07-stage4-build-b.md`, section 16). GPT-2 124M's full request of 512 + 512 tokens proved on one rented H200
  with the program M33 recorded, in 66.556 s with SP1's part, the first proof of that program on a GPU; then GPT-2
  124M served on the same machine in 32-bit floats, the way of the inference-proofs benchmark: 4,895 times that
  serving, and 4,821 times the benchmark's serving time, which is asserted (derived; one proof, vLLM untuned; the
  ladder's top rung, 2,048 requests at once, did not run, since vLLM's server takes at most 1,024 prompts a request).
  0.984 times M32's run on another H200 through the controls' ratio (derived). The proof is the release's asset ("One
  proof" above); `scripts/verify-release-b.sh` compares GPT-2 124M's description and refuses nine changed cases, each
  for its reason, among them the proof read against another model's description. `model/m34_h200.py` derives the
  run's figures (`research/runs/M34-h200.md`). No guest program changed; no tamper case was tried on this proof.
- **Every challenge from three words, and proofs of work of 16 bits** (milestone M33, 13 Dec 2026; `RESULTS.md`,
  milestone M33; `docs/07-stage4-build-b.md`, section 16). After `research/soundness-terms-build-b.md` listed the
  tensor proof's error terms, on formulas that are conjectured for this protocol, each coordinate of a challenge of
  the whole request is drawn from three words of the transcript, where it was two, and a proof of work of 16 bits
  stands before the lookups' challenges and before each opening's queries, in the verifier, the CPU prover and the
  card's passes. The proof's version is 7, with three tamper cases more for each model (53, 58 and 56). The guest
  program is recorded again: the verifier of `main` refuses the proofs of M30's program, M32's among them, which
  verify at commit `61a87bc`. On the laptop's CPU, GPT-2 124M's request of 16 + 16 tokens took 0.9999 times the build
  before's time and its guest 1.0034 times the gas, where 241 queries in place of the proofs of work took 1.1509 times
  the proof's size and 1.0452 times the gas (derived); the exit test of the whole request passed. Its first proof on
  a card is M34's, above; no security claim.
- **What a proof of build B rests on** (13 Dec 2026; `SECURITY.md`). A section that says it: two hash functions taken
  as ideal, SHA-256 as a random oracle and SP1's Poseidon2 permutation as a random permutation; the proximity of
  Reed-Solomon codes in the unique-decoding regime; no trusted setup, since no Groth16 or PLONK wrap is used. Anyone
  with a proof file and the verifier can check a proof. What a reader still trusts: the verifiers' code (this
  repository's is unaudited; SP1's audits were not examined); the weights file's validity (review F5); and the
  reader's own comparisons of `R`, the request and the description (review F1). No security claim; `README.md` and
  `INTEGRATION.md` point to it.
- **Three models on one H200** (milestone M32, 12 Dec 2026, run before M31; `RESULTS.md`, milestone M32). One full
  request of 512 + 512 tokens of GPT-2 124M, Gemma 3 270M and Llama 3.2 1B proved on one rented H200 with the program
  M30 recorded, in 66.088 s, 121.051 s and 204.320 s with SP1's part, and each model served on the same machine in
  bfloat16: 4,900, 6,195 and 12,665 times that serving (derived; one proof each, vLLM untuned); GPT-2 124M's 4,787
  times the benchmark's serving time (asserted). `tensor card-prove`, `card-sp1-prove` and `card-sp1-verify` take any
  model a description names, `tensor model-memory` counts the card's memory before a run (`model/m32_plan.py`), and
  `model/m32_h200.py` derives the run's figures (`research/runs/M32-h200.md`). GPT-2 124M could not be served in
  32-bit floats there. No guest program changed. Gemma 3 270M is Google's model, released under the Gemma Terms of Use
  (https://ai.google.dev/gemma/terms); Llama 3.2 1B is Meta's, released under Meta's Llama 3.2 Community License
  Agreement; whoever runs `scripts/m10-setup.sh` or `scripts/m30-setup.sh` is bound by them.
- **The benchmark's serving time for an H200** (12 Dec 2026; `RESULTS.md`, the status of 12 Dec 2026). The
  multiples over it divide by its run of 9 Dec 2026, which serves GPT-2 124M in 32-bit floats, 0.013806
  GPU-seconds a reply, where they divided by its run of 4 Dec 2026, in bfloat16, 0.010218 (both asserted): each
  is 1.351 times lower for that reason alone, M27's proof's 4,812 times where it was 6,501 (derived).
  Nothing was proved again.
- **Llama 3.2 1B through the library** (milestone M30, 11 Dec 2026; `docs/07-stage4-build-b.md`, section 15). The
  integer Llama 3, `SPEC-0005` (a draft), with its converter and forward passes; the integer Llama 3.2 1B's top token
  is the float model's at 96.88 % of the prompts' positions (counts measured; `research/runs/M30-llama3.md`). The
  rotated template of M29 takes Llama 3's form, chosen by the description's semantics, and a request reads `R`'s
  values from the mapped weights file, the proof the same bytes as with `R` laid out. One guest program reads every
  model's description; it is recorded again (M29's is at commit `65cc899`; no SP1 proof was made of either). On the
  laptop's CPU Llama 3.2 1B's request of 16 + 16 tokens took 208.236 s and its guest 157,719,700 PGU (measured), its
  53 tamper cases refused; GPT-2 124M took 1.0031 times the build before's time, its proofs the same bytes (derived),
  and the exit test of the whole request passed again with the program (`research/runs/M30-general.md`). Llama's full
  request, like Gemma's, is for a rented card, after the short request on the laptop. Llama 3.2 1B and Llama 3.1 8B
  are Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community License Agreements;
  `scripts/m30-setup.sh` downloads them, and whoever runs that script is bound by them.
- **Gemma 3 270M through the library** (milestone M29, 11 Dec 2026; `docs/07-stage4-build-b.md`, section 15). A second
  template of build B's library, for the decoders whose queries and keys are rotated, proves Gemma 3 270M with
  `SPEC-0004`'s integers: RMSNorm with its gain plus one, the rotation with two bases, the sliding window, the gated
  MLP with GELU's tanh form, and the forms of GPT-2's operations that only GPT-2's were built in, each a module. One
  guest program reads either model's description; it is recorded again, so the proofs of M28's program verify at
  commit `72f5df1`. On the laptop's CPU its request of 16 + 16 tokens took 95.575 s and its guest 197,613,735 PGU
  (measured; `research/runs/M29-gemma3.md`); GPT-2 124M took 0.973 times the build before's time, its proofs the same
  bytes (derived), and the exit test of the whole request passed again with the program, its full request in
  2,004.4 s (measured; `research/runs/M29-general.md`). Gemma's full request was not run: its derived peak memory
  does not fit beside the laptop's other programs. Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms);
  `scripts/m10-setup.sh` downloads it, and whoever runs that script is bound by them.
- **One prover for many models** (milestone M28, 11 Dec 2026; `docs/07-stage4-build-b.md`, section 15). Build B's
  prover goes through a library of operations, one module each, and reads the model's description
  (`descriptions/`), made from its `config.json`; its guest is one program for every model a description names, and
  commits the description's SHA-256 where it committed the nine sizes. `R` is made by streaming from the weights file
  and saved once per model. GPT-2 124M is the only model it proves; the descriptions of Gemma 3 270M, Llama 3.2 1B
  and Llama 3.1 8B are written, and their operations are next. On the laptop GPT-2 124M took 0.996 times the build
  before's CPU time on both requests and 1.001 to 1.002 times its guest's gas (derived; `research/runs/M28-compare.md`).
  Which models the library is to cover: `docs/08-model-coverage.md`. The program is new, so M27's proof, which the
  draft of `v0.2.0` named until 13 Dec 2026, verifies at commit `a7ec9be`.
- **Built in steps**, each with its record under `research/runs/` (`RESULTS.md`, milestones M14 to M27): the pieces
  of a proof verifier measured in SP1's guest (M14); one matrix product and one lookup (M15); one block (M17); a whole
  request of 16 + 16 tokens (M18); the full request of 512 + 512 tokens on a laptop's CPU (M19), then on one NVIDIA
  L40S and one NVIDIA H200, and faster there (M20 to M27).

Pull-request numbers #1 to #32 in the commit messages and in the entries of `research/log.md` dated 7 to 10 Dec 2026
refer to the private development copy where this work was done, not to this repository.

## v0.1.0 (30 Nov 2026)

The first public state of the repository: a prover of LLM inference built as programs for an unmodified zkVM,
SP1 6.10.0 (commit `d83ed91`), with no change to the zkVM, its proof system or its verifier.

- **Two models.** Integer versions of GPT-2 124M (`specs/SPEC-0003-integer-gpt2.md`) and Gemma 3 270M
  (`specs/SPEC-0004-integer-gemma3.md`, Draft), each with implementations that agree bit for bit. Top-token agreement
  with the float models: 98.13 % and 95.85 % of the positions of 20 short prompts (derived from measured counts).
  Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms);
  whoever runs `scripts/m10-setup.sh` is bound by them.
- **The checked guest.** Each guest program takes every matrix product as a hint and checks it by a random
  projection (`specs/SPEC-0002-checked-matmul.md`, Draft); several requests can share one proof.
- **Two verifiers** (`crates/verifier`, `crates/verifier-gemma3`) that need no GPU, no weights, no hints and no
  prover.
- **Two proofs** of the full request of 512 + 512 tokens, one per model, published as assets of the release, not
  tracked (`release/v0.1.0/SHA256SUMS`, `release/v0.1.0/NOTES.md`): 2,466.357 s and 4,340.115 s of proving on one
  rented NVIDIA L40S (measured, one proof each; `research/runs/M12-full-requests.md`).
  `scripts/verify-release.sh` verifies both on a laptop.
- **What a proof costs.** The lowest multiple of serving cost on the full request is 8.02 x 10^4 for GPT-2 124M
  (an earlier program, served on another machine) and 1.11 x 10^5 for Gemma 3 270M (derived; `README.md`,
  `RESULTS.md`).
- **No security claim.** The specification of the check is a draft that nobody else has reviewed, and the code is
  unaudited (`SECURITY.md`).
