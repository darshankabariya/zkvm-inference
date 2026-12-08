# Record of milestone M23: the CPUs' work onto the card

**State, 8 Dec 2026: done, on one rented L40S; the goal of 10,000 times serving is met on it.** Milestone M23 is
roadmap item 17 ([`../../plan/ROADMAP.md`](../../plan/ROADMAP.md); the plan is section 13 of
[`../../docs/07-stage4-build-b.md`](../../docs/07-stage4-build-b.md)). Milestone M20 proved GPT-2 124M's full request
`tests/requests/gpt2-512x512.txt`, 512 + 512 tokens, with build B on one L40S, with 66 % of the request's time on the
machine's CPUs. This milestone moves the largest of that work onto the card, with the proof the CPU prover's word
for word: the inputs of every domain are read on the card from the cells it holds, the uses of the tables' rows are
counted there, the commitment's columns are made there from the cells, and the boxes' values are computed there. Its
exit test is M20's exit test again on one L40S, with the multiple beside M20's and the control.

**The run is the one of [`M22-card.md`](M22-card.md)**: one machine with one L40S, on which the request was proved the
card's way (the exit test) and then M20's way (the run `host`), so that the two stand on one machine. That record
holds every line of it, the machine and its GPU-hours; this one holds what item 17 reads in it. The figures are
`model/m23_card.py`'s, from that record.

No security claim is made for anything in this record. VERIFIED means that SP1's verifier accepts the proof for the
program it names and that the public values are the claim, C and the model's sizes. Nothing here says that the tensor
proof, a digest or a check is sound or secure. The card's times are set beside serving on a card of the same model
only, and beside no other system. Only GPT-2 124M. No rental provider is named and no price is given (D-014).

Every number below is graded: **measured** (the lines of `M22-card.md`), or **derived** by `model/m23_card.py` from
them, with the serving time of M12's third machine (measured, another machine with an L40S) and SP1's smallest proof
there (measured).

## What was found

**The exit test passed on the L40S**, as M20's exit test reads (items 1, 2, 3, 5 and 7): the card's check before any
time was taken; the reply the request file's and the witness's outputs `crates/model`'s; the claim's bytes those of
`SPEC-0001`, section 10; the proof accepted natively and by the guest in SP1's executor on the laptop at each of its
eight stops; SP1's compressed proof of the guest's run made on the card and VERIFIED there and on the laptop; the
control beside it. **The proof is M20's, byte for byte** (its SHA-256, `ee299cfa…6859`): what moved is who does the
work, not what is proved. The guest program is the lighter one of milestone M24 (its record gives its exit test and
its tamper cases).

| | M20, another machine with an L40S | This run | Grade |
|---|---|---|---|
| The witness | 130.007 s | 30.836 s | measured |
| The proof | 265.368 s | 46.820 s | measured |
| The request: the witness and the proof | 395.376 s | 77.656 s | measured |
| SP1's compressed proof of the guest's run (M19's guest there, M24's here) | 43.179 s | 29.369 s | measured |
| The request with SP1's part | 438.555 s | 107.025 s | derived |
| The serving time of a reply on an L40S, M12's third machine | 0.026460 GPU-seconds | 0.026460 GPU-seconds | measured |
| The control: SP1's smallest proof over that of M12's third machine | 0.999 | 1.024 | derived |
| **The request over the serving time** | **16,575 times** | **4,045 times** | derived |
| The proof | 6,295,904 bytes | the same bytes | measured |
| The card's peak memory | 32,883 MB of 47,676 MB | 33,417 MB of 47,676 MB | measured |

- **The multiple is of one request proved alone, on 512 + 512 tokens**, over the serving time measured on M12's
  third machine, which has an L40S. It is within the goal of 10,000 times and under B's line of 20,000 times; B's
  stop rule (D-025) is not met. The two runs are of two machines: the control took 1.024 times M12's third machine's
  here and 0.999 times there, and a multiple is not changed by it.
- **On one machine, the two ways** (measured; the last column derived). The run `host` is M20's way on this
  machine: 394.475 s, where M20's own machine took 395.376 s.

| Part | M20's way (the run `host`) | The card's way (the exit test) | The second over the first |
|---|---|---|---|
| Witness: the forward pass of `crates/model` | 4.858 s | 4.846 s | 0.998 |
| Witness: the cells and the products' outputs | 22.948 s | 23.263 s | 1.014 |
| Witness: the uses of the tables' rows | 101.314 s | 2.706 s | 0.027 |
| Proof: commitment of the request | 29.563 s | 13.597 s | 0.460 |
| Proof: the trees' leaves | 92.191 s | 0.733 s | 0.008 |
| Proof: lookup arguments | 5.598 s | 5.709 s | 1.020 |
| Proof: zero-checks | 115.598 s | 4.344 s | 0.038 |
| Proof: products | 4.576 s | 4.615 s | 1.009 |
| Proof: batching | 3.405 s | 3.422 s | 1.005 |
| Proof: opening of the request | 7.901 s | 7.900 s | 1.000 |
| Proof: opening of R | 6.431 s | 6.436 s | 1.001 |
| **The witness and the proof** | **394.475 s** | **77.656 s** | **0.197** |

- **Four parts lost 316.819 s together** (derived): the zero-checks 111.254 s, the uses of the tables' rows
  98.608 s, the trees' leaves 91.458 s, the commitment 15.966 s. The first three were three passes of the CPUs over the same inputs
  (`M22-card.md`); the commitment lost the CPUs' making of its columns. No domain had to be counted again on the
  CPUs (`recounted=0`).
- **What is left on the CPUs**: 57.250 s of the 79.454 s of the profiled run in the card's way (derived). The
  witness's cells and the products' outputs (23.263 s in the exit test) and the forward pass (4.846 s); the Merkle
  trees of the commitment and of the openings (22.923 s); the products' sumchecks (4.615 s): 55.647 s of the
  request's 77.656 s between them (derived). SP1's step is 27.4 % of
  the 107.025 s, the witness 28.8 %, the proof 43.7 %.
- **Not moved in this milestone**: the trees and the rest of the witness, which item 17 names after the inputs and
  the rows' uses. The target was met without them; they are open, and the next step is the maintainer's to set.
- **No security claim**, as above.

## What was not measured, and what is left open

- **One run of each way** on this machine; no spread of the times is known.
- **Another machine's serving time**, as for M20: no serving run was made on this machine. Milestone M25 measures
  serving and proving on one machine, an H200.
- **The trees and the witness's cells stay on the CPUs.** How much of their time a card would take was not measured.
- **The tamper cases** are those of milestone M24's record: they say nothing about changes that were not tried, and
  none was tried on this card's proof.
- **Gemma 3 270M** was not proved on a card.
- **No security claim**, as above.

## What was built

The code is in the commit of milestone M22, `c5bb1eb`, since one run measures both milestones: the two ways the
card's engine lays a domain's inputs out, the card's passes `gather_in` and `collect`, and the prover's hooks
(`M22-card.md`, "What was built"). The card's check holds each way to the CPU prover's proof, word for word, on the
synthetic models at pieces that cut domains and on GPT-2's request of 16 + 16 tokens, and holds the witness the card
counted to the CPUs' (every cell, every product's output, the exceptions and the rows used).

This milestone's own files: `model/m23_card.py` and `tests/stage4/test_m23_card.py`.

Neither recorded program changed. Nothing under `crates/claim` or `crates/tensor/verify` changed.

## The figures

`python3 -I model/m23_card.py`, on `M22-card.md`:

```
== item 17's exit test (research/runs/M22-card.md, one L40S, 15 CPUs): the witness 30.836 s and the proof 46.820 s, 77.656 s; SP1's compressed proof 29.369 s; in all 107.025 s (measured), over 0.026460 GPU-seconds of serving (measured, M12's third machine, another machine with an L40S): 4,045 times serving (derived), within the goal of 10,000
   M20's run, on another machine with an L40S: 395.376 s and 43.179 s, 438.555 s, 16,575 times; the controls, SP1's smallest proof over that of M12's third machine: 1.024 here and 0.999 there (derived); the proof is M20's byte for byte (its SHA-256); 0 domains were counted again on the CPUs
== on the one machine, M20's way (the run host) and the card's way (the exit test), the same proof byte for byte (measured; the last column derived):
   | Part | M20's way | The card's way | The card's way over M20's |
   |---|---|---|---|
   | witness: the forward pass of crates/model | 4.858 s | 4.846 s | 0.998 |
   | witness: the cells and the products' outputs | 22.948 s | 23.263 s | 1.014 |
   | witness: the uses of the tables' rows | 101.314 s | 2.706 s | 0.027 |
   | witness: the table of exceptions | 0.004 s | 0.005 s | 1.250 |
   | proof: commitment of the request | 29.563 s | 13.597 s | 0.460 |
   | proof: the trees' leaves | 92.191 s | 0.733 s | 0.008 |
   | proof: lookup arguments | 5.598 s | 5.709 s | 1.020 |
   | proof: zero-checks | 115.598 s | 4.344 s | 0.038 |
   | proof: products | 4.576 s | 4.615 s | 1.009 |
   | proof: batching | 3.405 s | 3.422 s | 1.005 |
   | proof: opening of the request | 7.901 s | 7.900 s | 1.000 |
   | proof: opening of R | 6.431 s | 6.436 s | 1.001 |
   | the witness and the proof | 394.475 s | 77.656 s | 0.197 |
   the four parts that lost most: proof: zero-checks 111.254 s less; witness: the uses of the tables' rows 98.608 s less; proof: the trees' leaves 91.458 s less; proof: commitment of the request 15.966 s less; in all 316.819 s less (derived)
== what is left on the CPUs in the card's way (the run card-profile, 79.454 s with every function of the card's table waited to its end; derived): 57.250 s outside the table, 72.1 % of that run: witness 28.110 s; openings 12.179 s; commitment 11.394 s; batching 0.595 s; zero-checks 0.264 s; lookup arguments 0.060 s; trees' leaves 0.050 s; products 4.598 s
   the host's parts the passes time apart, in the exit test (measured): trees 22.923 s; witness: cells to the card 1.619 s; columns to the card 0.609 s; witness: inputs to the card 0.243 s; zero-checks: inputs to the card 0.168 s; zero-checks: inputs laid out 0.142 s
   the largest parts that are the CPUs' alone in the exit test (measured; the sum derived): the Merkle trees 22.923 s; witness: the forward pass of crates/model 4.846 s; witness: the cells and the products' outputs 23.263 s; proof: products 4.615 s; in all 55.647 s of the request's 77.656 s
== SP1's step is 27.4 % of the exit test's 107.025 s, the witness 28.8 % and the proof 43.7 % (derived)
== B's stop rule (D-025), GPT-2 124M over 20,000 times serving on every card timed: not met on this L40S (4,045 times)
```
