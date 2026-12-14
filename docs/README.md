# Research map

Start here to understand the research. This page says what was found, in what order to read the rest, and
what is still a guess. It contains no build planning; that lives in `../plan/`.

## The research in ten lines

1. A zkVM proves any program, so a model could be "just a program" and a new model would need no new prover.
   (Tried on a second architecture at milestone M10, 26 Nov 2026: `../research/runs/M10-exit-test.md`.)
2. The yardstick is GPU time to prove one reply over GPU time to serve it (`00-question.md`).
3. Run as ordinary code, Llama 3.1 8B would cost 2 x 10^7 to 10^9 times serving (`01-baseline.md`). It is Meta's
   model, released under Meta's Llama 3.1 Community License Agreement; `scripts/m30-setup.sh` downloads it from
   Meta's repository, and whoever runs that script is bound by it.
4. The usual "million-fold" figure compares proving with running the same program natively. Running the
   forward pass as scalar instructions is itself about 2 x 10^5 times dearer than GPU serving.
5. So most of the gap is the instruction stream, not the proof: 7.5 trillion multiply-adds, 5 to 7
   instructions each.
6. At a 10,000 target the prover may spend 57 ps per multiply-add; one committed number costs about 135 ps in
   a measured GPU prover. Ordinary code can never get there (`02-designs.md`).
7. The way out is to stop proving multiply-adds one by one. There are three paths (below).
8. None of the ideas is new. What was not found is a built and measured version on a general zkVM for a real
   language model (`03-prior-art.md`).
9. Design 1's figures are derived from measured inputs. The figures for the three paths are rough
   estimates, except that path A was built and run for one small model, GPT-2 124M: there its cycles are
   measured, and its figure for Llama 3.1 8B uses the measured cost of the check as a projection.
10. One zkVM, SP1, has been run, and the guest of path A proved on GPT-2 124M on one rented NVIDIA L40S (measured,
    one proof each; multiples derived over serving with vLLM on the same model of card):

    | Date | Program and request | Proving | Proof | Multiple of serving |
    |---|---|---|---|---|
    | 22 Nov 2026 | M5, 16 + 16 tokens | 1048.124 s | 1,272,787 bytes | |
    | 22 Nov 2026 | M5, 64 + 64 tokens | 1441.584 s | 1,273,171 bytes | |
    | 23 Nov 2026 | M6, the full request of 512 + 512 tokens | 6358.076 s | 1,276,755 bytes | 2.05 x 10^5 |
    | 24 Nov 2026 | the cheaper program of M7, full request (M8) | 4673.533 s | | 1.51 x 10^5 |
    | 24 Nov 2026 (UTC) | the same, a better machine and SP1's settings (M9) | 2484.701 s | | 8.02 x 10^4, the lowest |
    | 28 Nov 2026 | the program of M12, a patched GPU server | 3185.269 s | | 9.93 x 10^4 |
    | 28 Nov 2026 | the program of M12, SP1 as released, a faster machine | 2466.357 s | | 9.32 x 10^4 |

    Each proof was accepted by a verifier without weights that refused the changed proofs and claims that were
    tried. Before them, SP1's executor ran a toolchain spike (21 Nov 2026) and the whole integer forward pass, as
    ordinary code and then with every matrix product checked, up to a full request (22 Nov 2026); the checked guest
    stopped for the reason the change implies in each of 27 cases of a changed weight, prompt token, reply token or
    hint; and a small synthetic model was proved on a laptop's CPU. Machines differ: the first machine of M12 proved
    the program of M9 1.328 times as slowly as M9's machine had, the second 0.992 times, and the second also served
    faster. M9's multiple uses a serving run made on another machine than its proof; M12's use their own machine's.
    The patched server is not SP1's code and showed no gain; the zkVM, its proof system and its verifier are SP1's
    own. Sources: `05-open-questions.md` ("What milestone M0 measured", "What milestone M2 measured", "What
    milestone M3 measured", "What milestone M4 showed", "What part B of milestone M5 showed", "What milestone M6
    showed", "What milestone M8 showed"), `01-baseline.md`, section 6, and `../research/runs/M9-exit-test.md`,
    `../research/runs/M12-exit-test.md`, `../research/runs/M12-full-requests.md`. No security claim is made for the
    check: a changed input that was refused says nothing about the ones that were not tried.

## The three paths

| | Path A: design 2 | Path B: design 3 | Path C: design 4 |
|---|---|---|---|
| Idea | The guest receives each matmul result and checks it with a random projection | The same, plus one built-in operation for inner products | A handful of built-in tensor operations; ordinary code only as glue and fallback |
| Analogy | An auditor mixes the finished totals with secret random numbers and compares one number per row | The workshop buys one machine for the job that never stops | A kitchen of stations with a chef who can still do a step by hand |
| Change to the zkVM | none | one precompile, once | several precompiles, once |
| A new model needs | new guest code | new guest code | new guest code; uncovered operations run slower, not blocked |
| Estimated cost, × serving | 2 x 10^5 to 3 x 10^5 at the fastest published prover rate, which its vendor reports of its own system (asserted); 9 x 10^5 to 1.5 x 10^6 at SP1's published rate, also self-reported (projected from rates derived from cycles measured on GPT-2 124M; `python3 -I model/designs.py`) | 2 x 10^4 to 1.5 x 10^5 | 10^3 to 10^4 class |
| What it depends on | instructions per checked product and per other value | the precompile's own cost through the zkVM's memory | where tensors live; which operations to cover |
| Main doubt | the other 5.5 billion values dominate; the randomness needs a security argument | small gain over path A; needs the zkVM's maintainers | is it still a general-purpose zkVM |

The paths are steps, not rivals. Path B is path A with one routine replaced by a call. Path C generalises
path B from one operation to a small set.

## Reading order

| Read | To learn |
|---|---|
| `00-question.md` | the question, the yardstick, the terms |
| `01-baseline.md`, short answer and section 4 | what ordinary code costs and where the cost goes |
| `02-designs.md` | the three paths, the budget argument, every estimate and its assumptions |
| `../specs/SPEC-0002-checked-matmul.md` | how the check of path A works, step by step, as it was built for GPT-2 124M; a draft with no security claim |
| `../specs/SPEC-0003-integer-gpt2.md` | the integer version of GPT-2 that the first build is about, and the matrix products the check covers |
| `FAQ.md` | the questions already asked, with short answers |
| `03-prior-art.md` | who has done what |
| `04-zkvm-choice.md` | how the six zkVMs differ, why SP1 was chosen, and what milestones M0, M2, M3 and M4 and both parts of M5 confirmed or showed on SP1 |
| `05-open-questions.md` | what is assumed or unknown, what milestones M0, M1, M2 and M3 measured, and what the tamper tests of M4 and the first proofs of M5 showed |
| `01-baseline.md`, section 3 | the per-zkVM facts, when a detail is needed |
| `07-stage4-build-b.md` | how build B is made, stage 3 since 14 Dec 2026 ("stage 4, option B" until then, hence the file's name; D-027), decided on 7 Dec 2026 and built for GPT-2 124M by milestones M15 to M28, then for Gemma 3 270M and Llama 3.2 1B, and proved on one H200 to milestone M34: the field, the commitment, how each operation of both models is proved, the model commitment, a projected time on each card, and the first slice; since M28 (section 15) the operation library, the model's description, one guest program for every model and `R` made by streaming. Its figures are `python3 -I ../model/stage4_b.py` |
| `08-model-coverage.md` | which of the 200 most-downloaded text-generation models build B's operations could serve: the operations of library v1, what v2 adds, what is out of reach (stage 1, 11 Dec 2026). Its figures are `python3 -I ../model/coverage.py` |
| `06-sources.md`, `../research/evidence/` | where each figure comes from |

`../model/model.py` and `../model/designs.py` print every derived figure of the estimates; the scripts
`m0_sp1.py`, `m1_products.py`, `m1_runs.py`, `m2_guest.py`, `m3_checked.py`, `m4_tamper.py` and `m5_proof.py`
beside them print the figures derived from the runs of the milestones, and `m3_bounds.py` the bounds of the
sums inside the check. `explainer.html` is a single page with an analogy and an interactive
demo for each design; open it in a browser. It asks Google Fonts for its typefaces and works without them; it
loads nothing else. Its figures are estimates for Llama 3.1 8B, dated on the page.

## Solid, borrowed, guessed

- **Solid:** operation counts (they reproduce the published parameter count); the serving time (measured by
  the benchmark); instructions per multiply-add for ordinary code (counted in compiler output, and for
  the loop as compiled also in an executed run: 7.01 on the integer GPT-2, `01-baseline.md`, section 5);
  the facts about each zkVM read from its source.
- **Borrowed:** prover speeds, published by the zkVM teams on Ethereum workloads; tessera's unit costs,
  measured by that project on one H100.
- **Guessed:** 5 to 40 instructions per other value of Llama 3.1 8B; that a large batch can share one
  weight pass; that the check, as built, is enough for a security statement; everything about path C's
  cost. Until 22 Nov 2026 the cost of a product in the check (15 instructions) and of the hints were
  guesses too; they are measured now, on one small model (below).
- **First figures from a spike (21 Nov 2026, SP1's executor):** one int8 x field product in the field
  2^61 - 1 takes 11 cycles, and the two products of a two-challenge check take 19 (measured, as the
  difference between two runs); SHA-256 over input costs 3.41 cycles per byte but 12.7 units of SP1's
  prover gas per byte (derived from a measured run); SP1's gas report leaves out 542 trace cells per
  8-byte word of input (derived from SP1's column counts). These are spike figures on toy loops, not the
  cost of the real check.
- **Measured on the integer model (22 Nov 2026, no zkVM):** an integer GPT-2 124M whose two
  implementations give the same integers, and which has the float model's top token at 1,050 of 1,070
  positions of 20 short prompts (measured counts). Its matrix products are the ones the estimates assumed,
  195,674,624 values per request (derived). One model, one small text.
- **Measured in a zkVM's executor (22 Nov 2026, SP1, nothing proved):** that integer GPT-2 run as
  ordinary code inside a guest (design 1) on a request of 16 + 16 tokens gives the native integers bit
  for bit and takes 24,147,804,228 cycles (measured), 97.26 % of them in the matrix products (derived).
  What is not a matrix product, a hash or the loading of the weights takes 19.77 cycles per nonlinear
  value (derived): a first figure inside the guessed 5 to 40, from a short request and untuned code.
- **Measured for path A in a zkVM's executor (22 Nov 2026, SP1, nothing proved, no security claim):**
  the same model with every matrix product taken as a hint and checked by a random projection gives the
  same integers. A request of 16 + 16 tokens takes 3,260,186,740 cycles, 7.41 times fewer than the plain
  guest of milestone M2 took and 7.40 times fewer than the same program in its plain mode (derived); a
  full request of 512 + 512 tokens takes 22,108,731,834 (measured), where ordinary code projects to
  8.60 x 10^11. One product of the check with its two challenges costs 18 to 20 cycles, a hinted value
  15.13, every other value 19.08 (derived from the measured cycles). On the full request the other values
  are 38.08 % of the cycles and hashing the hints and the weights 14.03 %, or 36.87 % in SP1's prover gas
  (derived; the gas projected). One model, one zkVM, untuned code.
- **Measured on a GPU (22 and 23 Nov 2026, SP1's CUDA prover on a rented NVIDIA L40S, no security claim):** a proof
  of that checked guest on GPT-2 124M, request of 16 + 16 tokens: 1048.124 s of proving (measured),
  3,110,497 cycles per second (derived), and 512 + 512 tokens at that rate 7,108 s (projected). And one of
  64 + 64 tokens: 1441.584 s (measured), 3,147,125 cycles per second (derived), and 512 + 512 tokens at that
  rate 7,025 s (projected). And, at milestone M6 on 23 Nov 2026, one of the full request of 512 + 512 tokens:
  6358.076 s (measured), 3,477,268 cycles per second, 0.895 and 0.905 times the two projections by cycles
  (derived). One proof of each request; the GPU was not busy all the time, and what limited the rate was not
  measured. The time to serve GPT-2 124M was measured on 23 Nov 2026 with vLLM on the same model of card: 0.0310
  GPU-seconds per reply of 512 + 512 tokens at full load, so a multiple of 2.05 x 10^5 for the full request,
  1.02 x 10^6 and 2.51 x 10^6 for the two short ones (derived; `../research/runs/serving-time.md`). Serving was
  not tuned, and the float model was served, the integer one proved.

## Questions that would move the picture most

1. How many instructions do the check and the other values really take? (Q1, Q2) Measured on GPT-2 124M
   on 22 Nov 2026: 18 to 20 cycles per product of the check with both challenges, 19 per other value
   (derived from measured cycles). That puts path A at 2 x 10^5 to 3 x 10^5 for Llama 3.1 8B (projected)
   and leaves path B a smaller gain than was thought: on a full request of GPT-2 the sums that a
   precompile would replace are 10.63 %, 14.43 %, 9.15 % and 7.82 % of path A's cycles, and the other
   values alone are 38.08 % (derived). Open: the other values of another architecture, a 32-bit
   instruction set, and whether any of it is worth tuning.
2. Is the in-guest randomness sound as specified, and can a batch share it? (Q8, Q9)
3. Does a published prover speed carry over to this workload? (Q4) Three proofs on an L40S give 3,110,497,
   3,147,125 and, on the full request, 3,477,268 cycles per second for GPT-2 124M (derived, 22 and 23 Nov
   2026). SP1's published 7.83 M is for another
   card and Ethereum blocks (asserted); a measured 2.37 M on an L40S is for another generation of SP1 and
   Ethereum blocks (third party). Neither says whether the other carries over.
4. For path C: do tensors live in the zkVM's memory or outside it? (Q20) The two answers differ by 40 times.
5. Which integer version of a model, and how faithful is it? (Q22) For GPT-2 124M a scheme now exists and
   was measured on 22 Nov 2026: the float model's top token at 98.13 % of 1,070 positions of 20 short
   prompts (derived from measured counts). What level is enough, and on which measure, is the open half.
