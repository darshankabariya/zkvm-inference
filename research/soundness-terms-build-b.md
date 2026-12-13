# Build B's soundness terms: every error term of the tensor proof, as it runs

Date: 13 Dec 2026. Read: commit `61a87bc` (`main`, the merge of M32). **Result: build B's tensor proof grinds nowhere,
and on each of the three models' requests of 512 + 512 tokens five of its terms are weaker than 2^-100: the queries
of each of the two openings, 2^-84.25; the lookups' fingerprint, 2^-91.65 (GPT-2 124M), 2^-91.38 (Gemma 3 270M) and
2^-90.07 (Llama 3.2 1B); and the combination of the columns in each opening, from 2^-99.37 down to 2^-97.63, which
the way the challenges are drawn (review F6) pushes under 100. The largest term is the queries' 2^-84.25, for every
model. Grinding before the queries, or 241 queries, mends the queries alone and leaves three terms under 100
(section 7).** Every term is computed by `model/soundness_b.py` from the census of section 10; every term is
conjectured as a bound of this protocol (section 5). SP1's own code states a target of 100 bits for its queries alone, with
16 bits of grinding, and no figure for its other rounds (asserted, section 8).

**No security claim.** This note lists the terms that a bound on build B's proof would have, on formulas taken from
lemmas and published results about the rounds they bound (the papers were not read here), and conjectured as
bounds of this protocol as composed. It does not say that the check, a
digest or a proof is sound or secure, and it gives no level of security for build B. `VERIFIED` means that SP1's
verifier accepts the proof for the recorded program and that the public values are the claim, `C` and the
description's SHA-256.

Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms); Llama 3.2
1B is Meta's model, released under Meta's Llama 3.2 Community License Agreement. Whoever runs `scripts/m10-setup.sh`
or `scripts/m30-setup.sh` is bound by them. Only the models' descriptions were read for this note.

## 1. What was read, and how the terms were made

- **The code**, at `61a87bc`: the whole request's verifier (`crates/tensor/model/src/verify.rs`) and what it calls
  in `crates/tensor/verify` (the transcript `src/sponge.rs`, the sumcheck `src/sumcheck.rs`, the opening
  `src/verifier.rs`, the draw of a challenge `src/field.rs`); the draws of the prover of a whole request
  (`crates/tensor/model-prove`) and of the card's passes (`crates/tensor-card/src/engine.rs`), to see that they are
  the verifier's.
- **The formulas**: the Ethereum Foundation's soundness calculator, soundcalc
  (https://github.com/ethereum/soundcalc, commit `aa654545cf8ce168d08a585a0e05876580e8bb21`, read 13 Dec 2026), in
  its unique-decoding regime: `soundcalc/proxgaps/unique_decoding.py` (the proximity errors, after BCHKS25, ePrint
  2025/2055), `math_companion/fri.tex` (the commit rounds and the queries, with grinding),
  `soundcalc/lookups/logup.py` and `math_companion/lookup.tex` (LogUp, after ePrint 2022/1530 and 2023/1284),
  `math_companion/hypercube.tex` (a zero-check's terms, after ePrint 2024/108). The benchmark's cut points of 100 and
  128 bits follow the Ethereum Foundation's milestones (section 9), and soundcalc is that foundation's calculator.
- **What a term is.** The proof is an interactive protocol made non-interactive by the transcript (Fiat-Shamir).
  Each term bounds the probability that one round, or one named set of rounds, turns a false statement into one the
  verifier accepts, as soundcalc counts its terms (its README calls them round-by-round errors). `mu` is the largest
  probability of any one value of a challenge. The step from these terms to a proof file is section 5's last row.
- **The adversary and the unit**: any prover; one proof of one request of 512 + 512 tokens of one model, at any
  piece and any number of exceptions the verifier accepts for it. The census counts at each number of exceptions a
  proof may name, 2^0 to 2^20 (`MAX_LOG_E`), and at every piece the verifier accepts for these requests (2^25 to 2^28
  for GPT-2 124M, 2^27 and 2^28 for Gemma 3 270M, 2^26 to 2^28 for Llama 3.2 1B), and each term is taken at its
  largest over them, which is at 2^20 for every term (the script's line on it); so the terms hold for any proof of
  these requests that the verifier accepts, not only for M32's.
- **Grades** (README): the census is measured (a program's output at `61a87bc`); the terms are derived from it by
  `model/soundness_b.py`; the formulas are conjectured for this protocol (section 5); SP1's figures are asserted.

## 2. Grinding: none

Build B's verifier asks the proof for no proof of work anywhere. It reads the proof's header, absorbs the claim
(`start`), and draws the lookups' challenges `gamma`, `delta` and `eps` at once (`crates/tensor/model/src/verify.rs`,
lines 291 to 293); in each opening it absorbs the last folded constant and draws the query positions at once
(`crates/tensor/verify/src/verifier.rs`, line 251, `t.indices(QUERIES, h)`). No word of the proof is a nonce, and
nothing in `crates/tensor`, `crates/tensor-host`, `crates/tensor-card` or the guest checks one. The prover and the
card's passes draw the same challenges at the same places (`crates/tensor/model-prove/src/prover.rs`, lines 569 to
571 and 625; `src/commit.rs`, lines 231, 328 and 454).

The 203 queries (`crates/tensor/verify/src/layout.rs`, line 70) are SP1's count for rate 1/2: SP1 6.10.0 computes
its queries as `ceil((100 - 16) / -log2(1/2 + rate/2))`, which assumes 16 bits of grinding before them
(`sp1-primitives` 6.10.0, `src/fri_params.rs`, lines 44 to 58). Rate 1/2 gives 203 by that formula (the script's
third line). Without the 16 bits, 203 queries give 2^-84.25 (the script's first table).

## 3. The rounds of the proof and what each draws

In the order of the transcript (`verify_circuit`, `crates/tensor/model/src/verify.rs`):

| Stage | Challenge | What it does | Where |
|---|---|---|---|
| 1, the claim | none | the identifier, sizes, piece, tokens, description's SHA-256, `R` and `C` absorbed | `start` |
| 2, lookups | `gamma`, `delta`, `eps` | the lookups' fingerprint: a lookup's tuple compressed by powers of `delta`, its table tagged by `eps`, `gamma` minus that the denominator | lines 291 to 293 |
| 2, lookups | per argument, per layer: `lambda`, the rounds, `beta` | LogUp-GKR: each tree checked from its root down; the roots summed to zero | `gkr_arg`, lines 127 to 138 |
| 3, zero-checks | `mu`; the rounds | each domain's relations and lookup leaves, combined by powers of `mu`, checked at its argument's point by a sumcheck of the domain's degree (at most 7) | lines 342 and 375 |
| 4, products | the rounds | Thaler's sumcheck a product, degree 2 or 3 (the norms' sums of squares are products of degree 3) | line 414 |
| 5, batching | `lambda`; the rounds | each commitment's claims combined by powers of `lambda`, then a sumcheck of degree 2 over its `n` variables | `batch`, lines 240 and 247 |
| 6, 7, openings | the rounds (folds); the query positions | the columns combined by the equality polynomial of the point's last `n - h` coordinates; `h` = 24 folds, each with the sumcheck's challenge; 203 queries | `open`, `crates/tensor/verify/src/verifier.rs` |

Each challenge is `Gl2::from_p2` of four KoalaBear words (`crates/tensor/verify/src/field.rs`, line 283): two
words packed into each coordinate as `w0 2^32 + w1`. The words are uniform if the permutation is a random one, so a
challenge is uniform on q^4 of the p^2 values of the extension: mu = q^-4 = 2^-123.95, where a uniform draw would
give 2^-128.00 (section 6).

## 4. The terms

### The terms, as this script gives them

`python3 -I model/soundness_b.py` (from the census of section 10; `--check` holds this copy to its output):

```
Parameters read from the code: 203 queries, at most 2^20 exceptions, pieces up to 2^28, small table 15 wide.
Today's draw: mu = q^-4 = 2^-123.95. Three words a coordinate: mu = 2^-128.00, 4.05 bits apart.
SP1's count at rate 1/2: ceil((100 - 16) / log2(4/3)) = 203 queries; with no grinding, ceil(100 / log2(4/3)) = 241.
A digest of the trees and the transcript's capacity: eight KoalaBear words, 247.9 bits.
The positions' bias (1 + 1/(3q))^t costs the queries' term 4.6e-08 bit.
Each term is taken at its largest over the exceptions a proof may name, 2^0 to 2^20 (a census line at each): at 2^20 for every term, model and way.

Each term as t in 2^-t, as recorded (no grinding, 203 queries, today's draw):

| Term | Formula | GPT-2 124M | Gemma 3 270M | Llama 3.2 1B |
|---|---|---:|---:|---:|
| lookups: the fingerprint | D mu 2^-g, D = leaves + 13 x small-table leaves | 91.65 | 91.38 | 90.07 |
| lookups: GKR | sum over arguments and layers k of (3k + 2) mu, worst piece | 106.57 | 108.04 | 105.90 |
| zero-checks | sum over domains of n (d + 1) mu + (terms - 1) mu, + cuts x (largest n (d + 1) + most terms) mu, worst piece | 108.19 | 108.14 | 107.59 |
| products | sum over products of rounds x d x mu | 112.63 | 112.01 | 112.00 |
| request: batching | (claims - 1) mu + 2 n mu | 110.09 | 109.55 | 110.09 |
| request: columns' combination | (n - h) (2^(h+1) / 4 + 1) mu | 97.95 | 97.78 | 97.63 |
| request: fold 0, the largest fold | (2^(h+1) / 4 + 1) mu + 2 mu | 100.95 | 100.95 | 100.95 |
| request: queries | (3/4 + 1/(4q))^t 2^-g | 84.25 | 84.25 | 84.25 |
| R: batching | (claims - 1) mu + 2 n mu | 114.11 | 113.88 | 114.65 |
| R: columns' combination | (n - h) (2^(h+1) / 4 + 1) mu | 99.37 | 98.63 | 98.15 |
| R: fold 0, the largest fold | (2^(h+1) / 4 + 1) mu + 2 mu | 100.95 | 100.95 | 100.95 |
| R: queries | (3/4 + 1/(4q))^t 2^-g | 84.25 | 84.25 | 84.25 |

GPT-2 124M: the largest is request: queries, 2^-84.25; 5 term(s) under 100: lookups: the fingerprint; request: columns' combination; request: queries; R: columns' combination; R: queries.
Gemma 3 270M: the largest is request: queries, 2^-84.25; 5 term(s) under 100: lookups: the fingerprint; request: columns' combination; request: queries; R: columns' combination; R: queries.
Llama 3.2 1B: the largest is request: queries, 2^-84.25; 5 term(s) under 100: lookups: the fingerprint; request: columns' combination; request: queries; R: columns' combination; R: queries.

The largest term under each way of mending it, as t in 2^-t:

| Way | GPT-2 124M | Gemma 3 270M | Llama 3.2 1B | Terms under 100 |
|---|---:|---:|---:|---|
| as recorded: no grinding, 203 queries, today's draw | 84.25 | 84.25 | 84.25 | lookups: the fingerprint; request: columns' combination; request: queries; R: columns' combination; R: queries |
| 16 bits of grinding before each opening's queries | 91.65 | 91.38 | 90.07 | lookups: the fingerprint; request: columns' combination; R: columns' combination |
| 241 queries | 91.65 | 91.38 | 90.07 | lookups: the fingerprint; request: columns' combination; R: columns' combination |
| 16 bits before the queries and 16 before the lookups' challenges | 97.95 | 97.78 | 97.63 | request: columns' combination; R: columns' combination |
| the same, and each coordinate of a challenge from 3 words | 100.25 | 100.25 | 100.25 | none |
| 241 queries, 16 bits before the lookups, 3 words a coordinate | 100.02 | 100.02 | 100.02 | none |

Each term with the three changes together (16 bits before each opening's queries, 16 before the lookups'
challenges, three words a coordinate):

| Term | GPT-2 124M | Gemma 3 270M | Llama 3.2 1B |
|---|---:|---:|---:|
| lookups: the fingerprint | 111.70 | 111.42 | 110.12 |
| lookups: GKR | 110.62 | 112.09 | 109.94 |
| zero-checks | 112.24 | 112.18 | 111.63 |
| products | 116.67 | 116.06 | 116.05 |
| request: batching | 114.14 | 113.59 | 114.14 |
| request: columns' combination | 102.00 | 101.83 | 101.68 |
| request: fold 0, the largest fold | 105.00 | 105.00 | 105.00 |
| request: queries | 100.25 | 100.25 | 100.25 |
| R: batching | 118.15 | 117.92 | 118.69 |
| R: columns' combination | 103.42 | 102.68 | 102.19 |
| R: fold 0, the largest fold | 105.00 | 105.00 | 105.00 |
| R: queries | 100.25 | 100.25 | 100.25 |

GPT-2 124M: the largest is request: queries, 2^-100.25; besides the queries, request: columns' combination, 2^-102.00.
Gemma 3 270M: the largest is request: queries, 2^-100.25; besides the queries, request: columns' combination, 2^-101.83.
Llama 3.2 1B: the largest is request: queries, 2^-100.25; besides the queries, request: columns' combination, 2^-101.68.

Counts behind the terms, at 2^20 exceptions:

| Count | GPT-2 124M | Gemma 3 270M | Llama 3.2 1B |
|---|---:|---:|---:|
| lookups' leaves and tables' rows | 5,296,655,681 | 6,412,895,523 | 15,822,964,993 |
| of them the small table's | 149,825 | 481,571 | 199,937 |
| pieces the verifier accepts | 2^25, 2^26, 2^27, 2^28 | 2^27, 2^28 | 2^26, 2^27, 2^28 |
| request: n, h, columns | 32, 24, 211 | 33, 24, 336 | 34, 24, 848 |
| R: n, h, columns | 27, 24, 8 | 29, 24, 17 | 31, 24, 74 |
| claims on the request, most at any piece | 14,817 | 21,692 | 14,830 |
| claims on R, most at any piece | 867 | 1,025 | 572 |

SP1 6.10.0's own part, as its code states it (asserted):

- target bits of security, used only to set the number of queries: 100 (sp1-primitives 6.10.0, src/fri_params.rs:44, SP1_TARGET_BITS_OF_SECURITY, used at :57)
- grinding before the queries: 16 bits (src/fri_params.rs:45, SP1_PROOF_OF_WORK_BITS)
- queries of the core and recursion proofs: 124 at rate 1/4 (src/fri_params.rs:5-6 and 47-58: ceil((100 - 16) / -log2(1/2 + rate/2)))
- grinding before the lookups' challenges: 12 bits (sp1-hypercube 6.10.0, src/verifier/shard.rs:41, GKR_GRINDING_BITS; checked in src/logup_gkr/verifier.rs:131-135)
- grinding before the batching's point: 5 bits (slop-basefold 6.10.0, src/verifier.rs:16 and 142-145)
```

## 5. Each term's basis

| Term | Rests on | Its basis |
|---|---|---|
| Sumcheck rounds: GKR's, the zero-checks', the products', the batchings', the openings' | Schwartz-Zippel (a round polynomial of degree d agrees with a wrong one at d points at most) | a lemma for each round, given challenges whose values have probability mu at most; as a term of build B's protocol, conjectured |
| Combinations by powers (`lambda`, `mu`) and the zero-checks' points | Schwartz-Zippel in one variable; the equality polynomial's extension in each variable | likewise |
| The lookups' fingerprint | the lookup identity, its denominators cleared, is a polynomial in `gamma`, `delta` and `eps` of total degree at most D, nonzero when a lookup is not in its table (LogUp, ePrint 2022/1530); Schwartz-Zippel. Needs fewer leaves than p, so that no count wraps: at most 1.6 x 10^10 here | likewise |
| The columns' combination and the folds | the proximity gaps of Reed-Solomon codes in the unique-decoding regime (BCHKS25, ePrint 2025/2055, as soundcalc applies them) | the gaps are a published theorem for Reed-Solomon codes (BCHKS25's Corollary 1.4, which points to its Theorem 1.3, and its section 4.1 for the combination by the equality polynomial, as soundcalc's code cites them; not read here); that build B's opening, which folds with the sumcheck's challenges, has these terms and no others is conjectured: no proof of it has been written |
| The queries | a word that is 1/4 or more from the code passes a query with probability 3/4 at most (unique decoding at rate 1/2) | likewise: published for FRI in this regime (not read here), conjectured for build B's opening |
| The composed protocol | that its error is the largest of these terms, round by round | conjectured: no proof of build B's protocol has been written |
| From the rounds to a proof file (Fiat-Shamir) | SHA-256 modelled as a random oracle, and the permutation of Poseidon2, as SP1 computes it, as a random permutation, which a prover may call forwards and backwards; then a classical prover that makes q calls is accepted on a false statement with probability about q times the largest error of one round plus the chance of a collision, about q^2 2^-247 (a digest and the transcript's capacity are eight KoalaBear words, 247.9 bits: the script's fourth line). soundcalc's README links round-by-round soundness to ePrint 2019/1261, the transform to ePrint 2016/116 (BCS) and the step from the rounds to the transform to ePrint 2025/1993; it says the step holds for classical adversaries and differs for quantum ones (ePrint 2025/2166). None of these was read here | conjectured: modelling a real hash function as ideal is a heuristic, and no argument for these trees and this transcript was written |

No term rests on a trusted setup: the proof's commitments are Merkle trees of SHA-256 and SP1's Poseidon2, and SP1's
proof is checked as a compressed proof, never wrapped in PLONK or Groth16 (`crates/tensor-model-verifier/src/lib.rs`,
lines 487 and 525).

What the terms do not cover: that the statement's relations and lookups hold only for the integer model's computation
(the statement as an arithmetization). That is the statement's design, held by the tests and the tamper cases; each
refused tamper case shows that its change was refused, and nothing about changes that were not tried.

## 6. The three notes of the review's F6

The review of 9 Dec 2026 (`research/review-2026-12-09-verifier.md`, F6) left three notes for this count.

| Note | What it does to the terms |
|---|---|
| No length or domain separation in the transcript | No term. The review found every message's length fixed by values absorbed before it (the token counts, the sizes, the piece; since M28 the description's SHA-256), so the transcript reads one way. The Fiat-Shamir row of section 5 assumes this; it was checked by reading, not proved. |
| Challenges not uniform over the extension | mu = q^-4 = 2^-123.95 in place of p^-2 = 2^-128.00: every term with mu loses 4.05 bits (the script's second line). It is what puts the columns' combination under 100 (2^-97.63 to 2^-99.37); drawn from three words a coordinate, with the other changes of section 7, it would be 2^-101.68 at the least. |
| Query positions slightly biased | A position is the low `h` bits of a KoalaBear word. Since q = 127 x 2^24 + 1, position 0 has probability (c + 1)/q and every other c/q, c = 127 x 2^(24 - h); a query falls in a set of 3/4 of the positions with probability at most 3/4 + 1/(4q). The queries' term carries that factor, which costs it 4.6e-08 bit (the script's fifth line). |

## 7. What would mend it

The script's second table gives the largest term under each way. Grinding before the queries, or 241 queries,
mends the queries only: the lookups' fingerprint stays at 2^-90.07 to 2^-91.65 and the columns' combination at
2^-97.63 to 2^-99.37. Of the ways in the table, every term reaches 2^-100 only when three things change together:

1. a proof of work of 16 bits before each opening's query positions (or 241 queries), as SP1 does before its own;
2. a proof of work before the lookups' challenges `gamma`, `delta` and `eps`, as SP1 does before its own (12 bits;
   16 here gives the same parameter everywhere);
3. each coordinate of a challenge drawn from three KoalaBear words, `w0 + q w1 + q^2 w2` reduced modulo p, so that
   no value of a challenge has probability above 2^-128.00 (the script's second line): F6's note mended.

With the three, the largest term is the queries' 2^-100.25 (2^-100.02 with 241 queries) for every model, and
besides the queries the largest is the columns' combination of each request, 2^-101.68 for Llama 3.2 1B's (the
script's third table). Each changes the proof's transcript, so the whole request's guest program, its `program.txt`
and its verifier, and the proofs of M32 would be refused by the verifier that follows. None is built here; the choice
and the build are the next pull request's.

## 8. SP1's part

SP1's compressed proof is meant to show that the recorded guest program ran the verifier above and accepted (SP1's
part). Its own parameters, as SP1 6.10.0's code states them (asserted, not reproduced), are the script's last list: a
target of 100 bits, which the code uses once, to set the number of its queries (`src/fri_params.rs`, line 57), 16
bits of grinding before its queries, 124 queries at rate 1/4, 12 bits of grinding before its lookups' challenges,
5 before its batching's point. The code states no figure for SP1's other rounds (its zero-check, its lookups' GKR, its batching,
its jagged reduction) or for its recursion. A bound on the whole proof adds SP1's error to the tensor proof's.
soundcalc's own report on SP1 (its `reports/sp1.md` at the commit above) gives 100 bits in total in unique decoding
for SP1 v6.1.0 at its own trace lengths: a third party's figure for another version, asserted, not checked for 6.10.0
or for this guest.

## 9. What the benchmark's rules make of it

The benchmark inferenceproofs.ai (https://github.com/ai-verification-observatory/inference-proofs), its `STANDARD.md`
at commit `b1522422b457dcc8a5db617505fab063f9ca1a3c` (SHA-256 of the file
`73aa21a59268d12a606fffb2567caf363840b054747e46779ae279369f65c60d`, read 13 Dec 2026), section 8.2, quoted:

> First match: Not met if no bound, adversary weaker, any term under 80, or conjectured or not said with a term under
> 100. Met: proved, covers the run, every term ≥ 128. Mostly met: proved, covers the run, every term ≥ 100. Otherwise
> Partly met, naming each failing condition. Cut points 128 and 100 follow the Ethereum Foundation's zkEVM
> milestones; 80 lies below NIST SP 800-57's floor of 112.

and its facts: "`stated`, verbatim `expression`, `terms` (every exponent `t` of `2^-t`), `basis` (proved,
conjectured, not said), `unit`, `adversary` (any prover, weaker, not said), `parameters` (the row's, other, not said),
`batch` (each member, together, not said), `program` (the verifier binary run is proved, stated, or not stated to
implement the bounded verifier), `conditions_shown`. The bound read is the one for the verifier the row runs." Read
on those rules:

| What is stated | Integrity |
|---|---|
| Nothing, as today (the benchmark's record of this repository reads no bound) | Not met |
| These terms as they stand: conjectured, the largest 2^-84.25 | Not met (conjectured with a term under 100) |
| The three changes of section 7, conjectured, every term at 2^-100 or smaller | Partly met, naming each failing condition (the basis is conjectured, not proved; and the bound read is the one for the verifier the row runs, so a row that runs a program without the changes reads the line above) |
| The same, with a written proof of each term, so a `basis` of "proved" | Mostly met, if the bound covers the run |

A stated bound changes the row's Integrity, not its place: section 9, quoted, "Rows that pass the six checks and are
complete (§4.1) are ranked inside their rung by the proving multiple" and "The stated security level (§4.2 #19, or
"not stated") and the five criteria print beside every row. They never move a position." Section 4.1: "A statement
field (§4.4) may read "not stated": that is the publisher's silence, printed as such." So the row is not unranked for
want of a bound.

## 10. The census

A program outside the repository, depending on this repository's crates `tensor-model`, `tensor-full` and
`tensor-verify` by path, built offline at `61a87bc` into its own folder and not tracked, as the review of 9 Dec 2026
made its own. It reads a description only (no weights, no witness, no proof) and lays the circuit out as the verifier
does (`tensor_model::gpt2::model` or `tensor_model::rotary::model`, then `Circuit::shapes`, `Circuit::args`,
`Circuit::tree_layout`, `others`, `Reads::needs`, `Circuit::input_boxes`, `Circuit::opd_boxes`). Its counts agree
with the records': at 16 + 16 tokens and each record's exceptions it counts the zero-checks' values (`zero_values`)
as 12,014 for GPT-2 124M (`research/runs/M30-general.md`), 21,947 for Gemma 3 270M (`research/runs/M29-gemma3.md`)
and 12,493 for Llama 3.2 1B (`research/runs/M30-llama3.md`); at 512 + 512 tokens and a piece of 2^25 it gives GPT-2
124M 180 arguments and 105 cut domains' sumchecks, as M30's full request on the laptop recorded.

Each line: per table, the leaves of the domains' lookups (`look_`, 2^n a lookup of a domain of n variables, padding
included) and the table's rows (`side_`); the largest degree and variables of a zero-check, the most terms `mu`
combines, the largest degree and rounds of a product; the sums the script uses (`zc_rounds_sum`, the sum over domains
of n (d + 1); `mu_terms_sum`, of the terms less one; `max_cut_rounds`; `prod_rounds_sum`); at each piece the verifier
accepts, the arguments, the largest tree, `gkr_sum` (the sum over arguments and layers k of 3k + 2), the cut domains'
sumchecks, and the claims each commitment's batching combines; the zero-checks' values (`zero_values`); the
commitments' layouts. The descriptions read, by SHA-256: `descriptions/gpt2-124m.txt`
`0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426`, `descriptions/gemma-3-270m.txt`
`fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7` and `descriptions/llama-3.2-1b.txt`
`4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866`.

```
$ census descriptions/<model>.txt 10 9 20      (2^10 positions, 2^9 of them the reply's, 2^20 exceptions)
```

```
RESULT census description=descriptions/gpt2-124m.txt T=1024 log_r=9 log_e=20 domains=198 products=102 look_range=4756833280 side_range=131072 look_gelu=50331648 side_gelu=16384 look_exc=286785536 side_exc=1048576 look_small=149697 side_small=128 look_exp=201326592 side_exp=32768 max_domain_degree=7 max_domain_vars=25 max_mu_terms=92 max_product_degree=3 max_product_rounds=25 zc_rounds_sum=20731 mu_terms_sum=6682 max_cut_rounds=176 prod_rounds_sum=2571 zero_values=12014 args_25=180 max_tree_log_25=25 gkr_sum_25=170781 cuts_25=105 claims_c_25=14817 claims_r_25=867 args_26=102 max_tree_log_26=26 gkr_sum_26=101947 cuts_26=52 claims_c_26=14162 claims_r_26=843 args_27=51 max_tree_log_27=27 gkr_sum_27=54650 cuts_27=14 claims_c_27=13376 claims_r_27=843 args_28=27 max_tree_log_28=28 gkr_sum_28=31801 cuts_28=1 claims_c_28=11890 claims_r_28=843 request_log_n=32 request_h=24 request_columns=211 r_log_n=27 r_h=24 r_columns=8
RESULT census description=descriptions/gemma-3-270m.txt T=1024 log_r=9 log_e=20 domains=438 products=203 look_range=5827128320 side_range=131072 look_gelu=37748736 side_gelu=16384 look_exc=470810624 side_exc=1048576 look_small=481443 side_small=128 look_exp=75497472 side_exp=32768 max_domain_degree=6 max_domain_vars=27 max_mu_terms=86 max_product_degree=3 max_product_rounds=27 zc_rounds_sum=37249 mu_terms_sum=18324 max_cut_rounds=162 prod_rounds_sum=3937 zero_values=22017 args_27=56 max_tree_log_27=27 gkr_sum_27=61690 cuts_27=9 claims_c_27=21692 claims_r_27=1025 args_28=27 max_tree_log_28=28 gkr_sum_28=31745 cuts_28=4 claims_c_28=21683 claims_r_28=1025 request_log_n=33 request_h=24 request_columns=336 r_log_n=29 r_h=24 r_columns=17
RESULT census description=descriptions/llama-3.2-1b.txt T=1024 log_r=9 log_e=20 domains=326 products=181 look_range=14283258880 side_range=131072 look_gelu=134217728 side_gelu=32768 look_exc=867172352 side_exc=1048576 look_small=199809 side_small=128 look_exp=536870912 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=32934 mu_terms_sum=9780 max_cut_rounds=161 prod_rounds_sum=3964 zero_values=12503 args_26=267 max_tree_log_26=26 gkr_sum_26=272832 cuts_26=169 claims_c_26=14830 claims_r_26=572 args_27=135 max_tree_log_27=27 gkr_sum_27=147783 cuts_27=84 claims_c_27=14341 claims_r_27=572 args_28=84 max_tree_log_28=28 gkr_sum_28=95861 cuts_28=34 claims_c_28=13597 claims_r_28=572 request_log_n=34 request_h=24 request_columns=848 r_log_n=31 r_h=24 r_columns=74
```

The same program at the same commit at each other number of exceptions a proof may name, 2^0 to 2^19, sixty lines,
the three models' in turn (`model/soundness_b.py` takes each term at its largest over the twenty-one):

```
$ census descriptions/<model>.txt 10 9 E      (E from 0 to 19)
```

<details><summary>The census at 2^0 to 2^19 exceptions (60 lines)</summary>

```
RESULT census description=descriptions/gpt2-124m.txt T=1024 log_r=9 log_e=0 domains=198 products=102 look_range=4752638980 side_range=131072 look_gelu=50331648 side_gelu=16384 look_exc=286785536 side_exc=1 look_small=149697 side_small=128 look_exp=201326592 side_exp=32768 max_domain_degree=7 max_domain_vars=25 max_mu_terms=92 max_product_degree=3 max_product_rounds=25 zc_rounds_sum=20671 mu_terms_sum=6682 max_cut_rounds=176 prod_rounds_sum=2571 zero_values=12014 args_25=180 max_tree_log_25=25 gkr_sum_25=170471 cuts_25=105 claims_c_25=14817 claims_r_25=867 args_26=102 max_tree_log_26=26 gkr_sum_26=101637 cuts_26=52 claims_c_26=14162 claims_r_26=843 args_27=51 max_tree_log_27=27 gkr_sum_27=54650 cuts_27=14 claims_c_27=13376 claims_r_27=843 args_28=27 max_tree_log_28=28 gkr_sum_28=31801 cuts_28=1 claims_c_28=11890 claims_r_28=843 request_log_n=32 request_h=24 request_columns=211 r_log_n=27 r_h=24 r_columns=8
RESULT census description=descriptions/gpt2-124m.txt T=1024 log_r=9 log_e=1 domains=198 products=102 look_range=4752638984 side_range=131072 look_gelu=50331648 side_gelu=16384 look_exc=286785536 side_exc=2 look_small=149697 side_small=128 look_exp=201326592 side_exp=32768 max_domain_degree=7 max_domain_vars=25 max_mu_terms=92 max_product_degree=3 max_product_rounds=25 zc_rounds_sum=20674 mu_terms_sum=6682 max_cut_rounds=176 prod_rounds_sum=2571 zero_values=12014 args_25=180 max_tree_log_25=25 gkr_sum_25=170471 cuts_25=105 claims_c_25=14817 claims_r_25=867 args_26=102 max_tree_log_26=26 gkr_sum_26=101637 cuts_26=52 claims_c_26=14162 claims_r_26=843 args_27=51 max_tree_log_27=27 gkr_sum_27=54650 cuts_27=14 claims_c_27=13376 claims_r_27=843 args_28=27 max_tree_log_28=28 gkr_sum_28=31801 cuts_28=1 claims_c_28=11890 claims_r_28=843 request_log_n=32 request_h=24 request_columns=211 r_log_n=27 r_h=24 r_columns=8
RESULT census description=descriptions/gpt2-124m.txt T=1024 log_r=9 log_e=2 domains=198 products=102 look_range=4752638992 side_range=131072 look_gelu=50331648 side_gelu=16384 look_exc=286785536 side_exc=4 look_small=149697 side_small=128 look_exp=201326592 side_exp=32768 max_domain_degree=7 max_domain_vars=25 max_mu_terms=92 max_product_degree=3 max_product_rounds=25 zc_rounds_sum=20677 mu_terms_sum=6682 max_cut_rounds=176 prod_rounds_sum=2571 zero_values=12014 args_25=180 max_tree_log_25=25 gkr_sum_25=170471 cuts_25=105 claims_c_25=14817 claims_r_25=867 args_26=102 max_tree_log_26=26 gkr_sum_26=101637 cuts_26=52 claims_c_26=14162 claims_r_26=843 args_27=51 max_tree_log_27=27 gkr_sum_27=54650 cuts_27=14 claims_c_27=13376 claims_r_27=843 args_28=27 max_tree_log_28=28 gkr_sum_28=31801 cuts_28=1 claims_c_28=11890 claims_r_28=843 request_log_n=32 request_h=24 request_columns=211 r_log_n=27 r_h=24 r_columns=8
RESULT census description=descriptions/gpt2-124m.txt T=1024 log_r=9 log_e=3 domains=198 products=102 look_range=4752639008 side_range=131072 look_gelu=50331648 side_gelu=16384 look_exc=286785536 side_exc=8 look_small=149697 side_small=128 look_exp=201326592 side_exp=32768 max_domain_degree=7 max_domain_vars=25 max_mu_terms=92 max_product_degree=3 max_product_rounds=25 zc_rounds_sum=20680 mu_terms_sum=6682 max_cut_rounds=176 prod_rounds_sum=2571 zero_values=12014 args_25=180 max_tree_log_25=25 gkr_sum_25=170471 cuts_25=105 claims_c_25=14817 claims_r_25=867 args_26=102 max_tree_log_26=26 gkr_sum_26=101637 cuts_26=52 claims_c_26=14162 claims_r_26=843 args_27=51 max_tree_log_27=27 gkr_sum_27=54650 cuts_27=14 claims_c_27=13376 claims_r_27=843 args_28=27 max_tree_log_28=28 gkr_sum_28=31801 cuts_28=1 claims_c_28=11890 claims_r_28=843 request_log_n=32 request_h=24 request_columns=211 r_log_n=27 r_h=24 r_columns=8
RESULT census description=descriptions/gpt2-124m.txt T=1024 log_r=9 log_e=4 domains=198 products=102 look_range=4752639040 side_range=131072 look_gelu=50331648 side_gelu=16384 look_exc=286785536 side_exc=16 look_small=149697 side_small=128 look_exp=201326592 side_exp=32768 max_domain_degree=7 max_domain_vars=25 max_mu_terms=92 max_product_degree=3 max_product_rounds=25 zc_rounds_sum=20683 mu_terms_sum=6682 max_cut_rounds=176 prod_rounds_sum=2571 zero_values=12014 args_25=180 max_tree_log_25=25 gkr_sum_25=170471 cuts_25=105 claims_c_25=14817 claims_r_25=867 args_26=102 max_tree_log_26=26 gkr_sum_26=101637 cuts_26=52 claims_c_26=14162 claims_r_26=843 args_27=51 max_tree_log_27=27 gkr_sum_27=54650 cuts_27=14 claims_c_27=13376 claims_r_27=843 args_28=27 max_tree_log_28=28 gkr_sum_28=31801 cuts_28=1 claims_c_28=11890 claims_r_28=843 request_log_n=32 request_h=24 request_columns=211 r_log_n=27 r_h=24 r_columns=8
RESULT census description=descriptions/gpt2-124m.txt T=1024 log_r=9 log_e=5 domains=198 products=102 look_range=4752639104 side_range=131072 look_gelu=50331648 side_gelu=16384 look_exc=286785536 side_exc=32 look_small=149697 side_small=128 look_exp=201326592 side_exp=32768 max_domain_degree=7 max_domain_vars=25 max_mu_terms=92 max_product_degree=3 max_product_rounds=25 zc_rounds_sum=20686 mu_terms_sum=6682 max_cut_rounds=176 prod_rounds_sum=2571 zero_values=12014 args_25=180 max_tree_log_25=25 gkr_sum_25=170471 cuts_25=105 claims_c_25=14817 claims_r_25=867 args_26=102 max_tree_log_26=26 gkr_sum_26=101637 cuts_26=52 claims_c_26=14162 claims_r_26=843 args_27=51 max_tree_log_27=27 gkr_sum_27=54650 cuts_27=14 claims_c_27=13376 claims_r_27=843 args_28=27 max_tree_log_28=28 gkr_sum_28=31801 cuts_28=1 claims_c_28=11890 claims_r_28=843 request_log_n=32 request_h=24 request_columns=211 r_log_n=27 r_h=24 r_columns=8
RESULT census description=descriptions/gpt2-124m.txt T=1024 log_r=9 log_e=6 domains=198 products=102 look_range=4752639232 side_range=131072 look_gelu=50331648 side_gelu=16384 look_exc=286785536 side_exc=64 look_small=149697 side_small=128 look_exp=201326592 side_exp=32768 max_domain_degree=7 max_domain_vars=25 max_mu_terms=92 max_product_degree=3 max_product_rounds=25 zc_rounds_sum=20689 mu_terms_sum=6682 max_cut_rounds=176 prod_rounds_sum=2571 zero_values=12014 args_25=180 max_tree_log_25=25 gkr_sum_25=170471 cuts_25=105 claims_c_25=14817 claims_r_25=867 args_26=102 max_tree_log_26=26 gkr_sum_26=101637 cuts_26=52 claims_c_26=14162 claims_r_26=843 args_27=51 max_tree_log_27=27 gkr_sum_27=54650 cuts_27=14 claims_c_27=13376 claims_r_27=843 args_28=27 max_tree_log_28=28 gkr_sum_28=31801 cuts_28=1 claims_c_28=11890 claims_r_28=843 request_log_n=32 request_h=24 request_columns=211 r_log_n=27 r_h=24 r_columns=8
RESULT census description=descriptions/gpt2-124m.txt T=1024 log_r=9 log_e=7 domains=198 products=102 look_range=4752639488 side_range=131072 look_gelu=50331648 side_gelu=16384 look_exc=286785536 side_exc=128 look_small=149697 side_small=128 look_exp=201326592 side_exp=32768 max_domain_degree=7 max_domain_vars=25 max_mu_terms=92 max_product_degree=3 max_product_rounds=25 zc_rounds_sum=20692 mu_terms_sum=6682 max_cut_rounds=176 prod_rounds_sum=2571 zero_values=12014 args_25=180 max_tree_log_25=25 gkr_sum_25=170471 cuts_25=105 claims_c_25=14817 claims_r_25=867 args_26=102 max_tree_log_26=26 gkr_sum_26=101637 cuts_26=52 claims_c_26=14162 claims_r_26=843 args_27=51 max_tree_log_27=27 gkr_sum_27=54650 cuts_27=14 claims_c_27=13376 claims_r_27=843 args_28=27 max_tree_log_28=28 gkr_sum_28=31801 cuts_28=1 claims_c_28=11890 claims_r_28=843 request_log_n=32 request_h=24 request_columns=211 r_log_n=27 r_h=24 r_columns=8
RESULT census description=descriptions/gpt2-124m.txt T=1024 log_r=9 log_e=8 domains=198 products=102 look_range=4752640000 side_range=131072 look_gelu=50331648 side_gelu=16384 look_exc=286785536 side_exc=256 look_small=149697 side_small=128 look_exp=201326592 side_exp=32768 max_domain_degree=7 max_domain_vars=25 max_mu_terms=92 max_product_degree=3 max_product_rounds=25 zc_rounds_sum=20695 mu_terms_sum=6682 max_cut_rounds=176 prod_rounds_sum=2571 zero_values=12014 args_25=180 max_tree_log_25=25 gkr_sum_25=170471 cuts_25=105 claims_c_25=14817 claims_r_25=867 args_26=102 max_tree_log_26=26 gkr_sum_26=101637 cuts_26=52 claims_c_26=14162 claims_r_26=843 args_27=51 max_tree_log_27=27 gkr_sum_27=54650 cuts_27=14 claims_c_27=13376 claims_r_27=843 args_28=27 max_tree_log_28=28 gkr_sum_28=31801 cuts_28=1 claims_c_28=11890 claims_r_28=843 request_log_n=32 request_h=24 request_columns=211 r_log_n=27 r_h=24 r_columns=8
RESULT census description=descriptions/gpt2-124m.txt T=1024 log_r=9 log_e=9 domains=198 products=102 look_range=4752641024 side_range=131072 look_gelu=50331648 side_gelu=16384 look_exc=286785536 side_exc=512 look_small=149697 side_small=128 look_exp=201326592 side_exp=32768 max_domain_degree=7 max_domain_vars=25 max_mu_terms=92 max_product_degree=3 max_product_rounds=25 zc_rounds_sum=20698 mu_terms_sum=6682 max_cut_rounds=176 prod_rounds_sum=2571 zero_values=12014 args_25=180 max_tree_log_25=25 gkr_sum_25=170471 cuts_25=105 claims_c_25=14817 claims_r_25=867 args_26=102 max_tree_log_26=26 gkr_sum_26=101637 cuts_26=52 claims_c_26=14162 claims_r_26=843 args_27=51 max_tree_log_27=27 gkr_sum_27=54650 cuts_27=14 claims_c_27=13376 claims_r_27=843 args_28=27 max_tree_log_28=28 gkr_sum_28=31801 cuts_28=1 claims_c_28=11890 claims_r_28=843 request_log_n=32 request_h=24 request_columns=211 r_log_n=27 r_h=24 r_columns=8
RESULT census description=descriptions/gpt2-124m.txt T=1024 log_r=9 log_e=10 domains=198 products=102 look_range=4752643072 side_range=131072 look_gelu=50331648 side_gelu=16384 look_exc=286785536 side_exc=1024 look_small=149697 side_small=128 look_exp=201326592 side_exp=32768 max_domain_degree=7 max_domain_vars=25 max_mu_terms=92 max_product_degree=3 max_product_rounds=25 zc_rounds_sum=20701 mu_terms_sum=6682 max_cut_rounds=176 prod_rounds_sum=2571 zero_values=12014 args_25=180 max_tree_log_25=25 gkr_sum_25=170471 cuts_25=105 claims_c_25=14817 claims_r_25=867 args_26=102 max_tree_log_26=26 gkr_sum_26=101637 cuts_26=52 claims_c_26=14162 claims_r_26=843 args_27=51 max_tree_log_27=27 gkr_sum_27=54650 cuts_27=14 claims_c_27=13376 claims_r_27=843 args_28=27 max_tree_log_28=28 gkr_sum_28=31801 cuts_28=1 claims_c_28=11890 claims_r_28=843 request_log_n=32 request_h=24 request_columns=211 r_log_n=27 r_h=24 r_columns=8
RESULT census description=descriptions/gpt2-124m.txt T=1024 log_r=9 log_e=11 domains=198 products=102 look_range=4752647168 side_range=131072 look_gelu=50331648 side_gelu=16384 look_exc=286785536 side_exc=2048 look_small=149697 side_small=128 look_exp=201326592 side_exp=32768 max_domain_degree=7 max_domain_vars=25 max_mu_terms=92 max_product_degree=3 max_product_rounds=25 zc_rounds_sum=20704 mu_terms_sum=6682 max_cut_rounds=176 prod_rounds_sum=2571 zero_values=12014 args_25=180 max_tree_log_25=25 gkr_sum_25=170471 cuts_25=105 claims_c_25=14817 claims_r_25=867 args_26=102 max_tree_log_26=26 gkr_sum_26=101637 cuts_26=52 claims_c_26=14162 claims_r_26=843 args_27=51 max_tree_log_27=27 gkr_sum_27=54650 cuts_27=14 claims_c_27=13376 claims_r_27=843 args_28=27 max_tree_log_28=28 gkr_sum_28=31801 cuts_28=1 claims_c_28=11890 claims_r_28=843 request_log_n=32 request_h=24 request_columns=211 r_log_n=27 r_h=24 r_columns=8
RESULT census description=descriptions/gpt2-124m.txt T=1024 log_r=9 log_e=12 domains=198 products=102 look_range=4752655360 side_range=131072 look_gelu=50331648 side_gelu=16384 look_exc=286785536 side_exc=4096 look_small=149697 side_small=128 look_exp=201326592 side_exp=32768 max_domain_degree=7 max_domain_vars=25 max_mu_terms=92 max_product_degree=3 max_product_rounds=25 zc_rounds_sum=20707 mu_terms_sum=6682 max_cut_rounds=176 prod_rounds_sum=2571 zero_values=12014 args_25=180 max_tree_log_25=25 gkr_sum_25=170471 cuts_25=105 claims_c_25=14817 claims_r_25=867 args_26=102 max_tree_log_26=26 gkr_sum_26=101637 cuts_26=52 claims_c_26=14162 claims_r_26=843 args_27=51 max_tree_log_27=27 gkr_sum_27=54650 cuts_27=14 claims_c_27=13376 claims_r_27=843 args_28=27 max_tree_log_28=28 gkr_sum_28=31801 cuts_28=1 claims_c_28=11890 claims_r_28=843 request_log_n=32 request_h=24 request_columns=211 r_log_n=27 r_h=24 r_columns=8
RESULT census description=descriptions/gpt2-124m.txt T=1024 log_r=9 log_e=13 domains=198 products=102 look_range=4752671744 side_range=131072 look_gelu=50331648 side_gelu=16384 look_exc=286785536 side_exc=8192 look_small=149697 side_small=128 look_exp=201326592 side_exp=32768 max_domain_degree=7 max_domain_vars=25 max_mu_terms=92 max_product_degree=3 max_product_rounds=25 zc_rounds_sum=20710 mu_terms_sum=6682 max_cut_rounds=176 prod_rounds_sum=2571 zero_values=12014 args_25=180 max_tree_log_25=25 gkr_sum_25=170471 cuts_25=105 claims_c_25=14817 claims_r_25=867 args_26=102 max_tree_log_26=26 gkr_sum_26=101637 cuts_26=52 claims_c_26=14162 claims_r_26=843 args_27=51 max_tree_log_27=27 gkr_sum_27=54650 cuts_27=14 claims_c_27=13376 claims_r_27=843 args_28=27 max_tree_log_28=28 gkr_sum_28=31801 cuts_28=1 claims_c_28=11890 claims_r_28=843 request_log_n=32 request_h=24 request_columns=211 r_log_n=27 r_h=24 r_columns=8
RESULT census description=descriptions/gpt2-124m.txt T=1024 log_r=9 log_e=14 domains=198 products=102 look_range=4752704512 side_range=131072 look_gelu=50331648 side_gelu=16384 look_exc=286785536 side_exc=16384 look_small=149697 side_small=128 look_exp=201326592 side_exp=32768 max_domain_degree=7 max_domain_vars=25 max_mu_terms=92 max_product_degree=3 max_product_rounds=25 zc_rounds_sum=20713 mu_terms_sum=6682 max_cut_rounds=176 prod_rounds_sum=2571 zero_values=12014 args_25=180 max_tree_log_25=25 gkr_sum_25=170527 cuts_25=105 claims_c_25=14817 claims_r_25=867 args_26=102 max_tree_log_26=26 gkr_sum_26=101693 cuts_26=52 claims_c_26=14162 claims_r_26=843 args_27=51 max_tree_log_27=27 gkr_sum_27=54650 cuts_27=14 claims_c_27=13376 claims_r_27=843 args_28=27 max_tree_log_28=28 gkr_sum_28=31801 cuts_28=1 claims_c_28=11890 claims_r_28=843 request_log_n=32 request_h=24 request_columns=211 r_log_n=27 r_h=24 r_columns=8
RESULT census description=descriptions/gpt2-124m.txt T=1024 log_r=9 log_e=15 domains=198 products=102 look_range=4752770048 side_range=131072 look_gelu=50331648 side_gelu=16384 look_exc=286785536 side_exc=32768 look_small=149697 side_small=128 look_exp=201326592 side_exp=32768 max_domain_degree=7 max_domain_vars=25 max_mu_terms=92 max_product_degree=3 max_product_rounds=25 zc_rounds_sum=20716 mu_terms_sum=6682 max_cut_rounds=176 prod_rounds_sum=2571 zero_values=12014 args_25=180 max_tree_log_25=25 gkr_sum_25=170527 cuts_25=105 claims_c_25=14817 claims_r_25=867 args_26=102 max_tree_log_26=26 gkr_sum_26=101693 cuts_26=52 claims_c_26=14162 claims_r_26=843 args_27=51 max_tree_log_27=27 gkr_sum_27=54650 cuts_27=14 claims_c_27=13376 claims_r_27=843 args_28=27 max_tree_log_28=28 gkr_sum_28=31801 cuts_28=1 claims_c_28=11890 claims_r_28=843 request_log_n=32 request_h=24 request_columns=211 r_log_n=27 r_h=24 r_columns=8
RESULT census description=descriptions/gpt2-124m.txt T=1024 log_r=9 log_e=16 domains=198 products=102 look_range=4752901120 side_range=131072 look_gelu=50331648 side_gelu=16384 look_exc=286785536 side_exc=65536 look_small=149697 side_small=128 look_exp=201326592 side_exp=32768 max_domain_degree=7 max_domain_vars=25 max_mu_terms=92 max_product_degree=3 max_product_rounds=25 zc_rounds_sum=20719 mu_terms_sum=6682 max_cut_rounds=176 prod_rounds_sum=2571 zero_values=12014 args_25=180 max_tree_log_25=25 gkr_sum_25=170527 cuts_25=105 claims_c_25=14817 claims_r_25=867 args_26=102 max_tree_log_26=26 gkr_sum_26=101693 cuts_26=52 claims_c_26=14162 claims_r_26=843 args_27=51 max_tree_log_27=27 gkr_sum_27=54650 cuts_27=14 claims_c_27=13376 claims_r_27=843 args_28=27 max_tree_log_28=28 gkr_sum_28=31801 cuts_28=1 claims_c_28=11890 claims_r_28=843 request_log_n=32 request_h=24 request_columns=211 r_log_n=27 r_h=24 r_columns=8
RESULT census description=descriptions/gpt2-124m.txt T=1024 log_r=9 log_e=17 domains=198 products=102 look_range=4753163264 side_range=131072 look_gelu=50331648 side_gelu=16384 look_exc=286785536 side_exc=131072 look_small=149697 side_small=128 look_exp=201326592 side_exp=32768 max_domain_degree=7 max_domain_vars=25 max_mu_terms=92 max_product_degree=3 max_product_rounds=25 zc_rounds_sum=20722 mu_terms_sum=6682 max_cut_rounds=176 prod_rounds_sum=2571 zero_values=12014 args_25=180 max_tree_log_25=25 gkr_sum_25=170586 cuts_25=105 claims_c_25=14817 claims_r_25=867 args_26=102 max_tree_log_26=26 gkr_sum_26=101752 cuts_26=52 claims_c_26=14162 claims_r_26=843 args_27=51 max_tree_log_27=27 gkr_sum_27=54650 cuts_27=14 claims_c_27=13376 claims_r_27=843 args_28=27 max_tree_log_28=28 gkr_sum_28=31801 cuts_28=1 claims_c_28=11890 claims_r_28=843 request_log_n=32 request_h=24 request_columns=211 r_log_n=27 r_h=24 r_columns=8
RESULT census description=descriptions/gpt2-124m.txt T=1024 log_r=9 log_e=18 domains=198 products=102 look_range=4753687552 side_range=131072 look_gelu=50331648 side_gelu=16384 look_exc=286785536 side_exc=262144 look_small=149697 side_small=128 look_exp=201326592 side_exp=32768 max_domain_degree=7 max_domain_vars=25 max_mu_terms=92 max_product_degree=3 max_product_rounds=25 zc_rounds_sum=20725 mu_terms_sum=6682 max_cut_rounds=176 prod_rounds_sum=2571 zero_values=12014 args_25=180 max_tree_log_25=25 gkr_sum_25=170648 cuts_25=105 claims_c_25=14817 claims_r_25=867 args_26=102 max_tree_log_26=26 gkr_sum_26=101814 cuts_26=52 claims_c_26=14162 claims_r_26=843 args_27=51 max_tree_log_27=27 gkr_sum_27=54650 cuts_27=14 claims_c_27=13376 claims_r_27=843 args_28=27 max_tree_log_28=28 gkr_sum_28=31801 cuts_28=1 claims_c_28=11890 claims_r_28=843 request_log_n=32 request_h=24 request_columns=211 r_log_n=27 r_h=24 r_columns=8
RESULT census description=descriptions/gpt2-124m.txt T=1024 log_r=9 log_e=19 domains=198 products=102 look_range=4754736128 side_range=131072 look_gelu=50331648 side_gelu=16384 look_exc=286785536 side_exc=524288 look_small=149697 side_small=128 look_exp=201326592 side_exp=32768 max_domain_degree=7 max_domain_vars=25 max_mu_terms=92 max_product_degree=3 max_product_rounds=25 zc_rounds_sum=20728 mu_terms_sum=6682 max_cut_rounds=176 prod_rounds_sum=2571 zero_values=12014 args_25=180 max_tree_log_25=25 gkr_sum_25=170713 cuts_25=105 claims_c_25=14817 claims_r_25=867 args_26=102 max_tree_log_26=26 gkr_sum_26=101879 cuts_26=52 claims_c_26=14162 claims_r_26=843 args_27=51 max_tree_log_27=27 gkr_sum_27=54650 cuts_27=14 claims_c_27=13376 claims_r_27=843 args_28=27 max_tree_log_28=28 gkr_sum_28=31801 cuts_28=1 claims_c_28=11890 claims_r_28=843 request_log_n=32 request_h=24 request_columns=211 r_log_n=27 r_h=24 r_columns=8
RESULT census description=descriptions/gemma-3-270m.txt T=1024 log_r=9 log_e=0 domains=438 products=203 look_range=5822934020 side_range=131072 look_gelu=37748736 side_gelu=16384 look_exc=470810624 side_exc=1 look_small=481443 side_small=128 look_exp=75497472 side_exp=32768 max_domain_degree=6 max_domain_vars=27 max_mu_terms=86 max_product_degree=3 max_product_rounds=27 zc_rounds_sum=37189 mu_terms_sum=18324 max_cut_rounds=162 prod_rounds_sum=3937 zero_values=22017 args_27=56 max_tree_log_27=27 gkr_sum_27=61380 cuts_27=9 claims_c_27=21692 claims_r_27=1025 args_28=27 max_tree_log_28=28 gkr_sum_28=31435 cuts_28=4 claims_c_28=21683 claims_r_28=1025 request_log_n=33 request_h=24 request_columns=335 r_log_n=29 r_h=24 r_columns=17
RESULT census description=descriptions/gemma-3-270m.txt T=1024 log_r=9 log_e=1 domains=438 products=203 look_range=5822934024 side_range=131072 look_gelu=37748736 side_gelu=16384 look_exc=470810624 side_exc=2 look_small=481443 side_small=128 look_exp=75497472 side_exp=32768 max_domain_degree=6 max_domain_vars=27 max_mu_terms=86 max_product_degree=3 max_product_rounds=27 zc_rounds_sum=37192 mu_terms_sum=18324 max_cut_rounds=162 prod_rounds_sum=3937 zero_values=22017 args_27=56 max_tree_log_27=27 gkr_sum_27=61380 cuts_27=9 claims_c_27=21692 claims_r_27=1025 args_28=27 max_tree_log_28=28 gkr_sum_28=31435 cuts_28=4 claims_c_28=21683 claims_r_28=1025 request_log_n=33 request_h=24 request_columns=335 r_log_n=29 r_h=24 r_columns=17
RESULT census description=descriptions/gemma-3-270m.txt T=1024 log_r=9 log_e=2 domains=438 products=203 look_range=5822934032 side_range=131072 look_gelu=37748736 side_gelu=16384 look_exc=470810624 side_exc=4 look_small=481443 side_small=128 look_exp=75497472 side_exp=32768 max_domain_degree=6 max_domain_vars=27 max_mu_terms=86 max_product_degree=3 max_product_rounds=27 zc_rounds_sum=37195 mu_terms_sum=18324 max_cut_rounds=162 prod_rounds_sum=3937 zero_values=22017 args_27=56 max_tree_log_27=27 gkr_sum_27=61380 cuts_27=9 claims_c_27=21692 claims_r_27=1025 args_28=27 max_tree_log_28=28 gkr_sum_28=31435 cuts_28=4 claims_c_28=21683 claims_r_28=1025 request_log_n=33 request_h=24 request_columns=335 r_log_n=29 r_h=24 r_columns=17
RESULT census description=descriptions/gemma-3-270m.txt T=1024 log_r=9 log_e=3 domains=438 products=203 look_range=5822934048 side_range=131072 look_gelu=37748736 side_gelu=16384 look_exc=470810624 side_exc=8 look_small=481443 side_small=128 look_exp=75497472 side_exp=32768 max_domain_degree=6 max_domain_vars=27 max_mu_terms=86 max_product_degree=3 max_product_rounds=27 zc_rounds_sum=37198 mu_terms_sum=18324 max_cut_rounds=162 prod_rounds_sum=3937 zero_values=22017 args_27=56 max_tree_log_27=27 gkr_sum_27=61380 cuts_27=9 claims_c_27=21692 claims_r_27=1025 args_28=27 max_tree_log_28=28 gkr_sum_28=31435 cuts_28=4 claims_c_28=21683 claims_r_28=1025 request_log_n=33 request_h=24 request_columns=335 r_log_n=29 r_h=24 r_columns=17
RESULT census description=descriptions/gemma-3-270m.txt T=1024 log_r=9 log_e=4 domains=438 products=203 look_range=5822934080 side_range=131072 look_gelu=37748736 side_gelu=16384 look_exc=470810624 side_exc=16 look_small=481443 side_small=128 look_exp=75497472 side_exp=32768 max_domain_degree=6 max_domain_vars=27 max_mu_terms=86 max_product_degree=3 max_product_rounds=27 zc_rounds_sum=37201 mu_terms_sum=18324 max_cut_rounds=162 prod_rounds_sum=3937 zero_values=22017 args_27=56 max_tree_log_27=27 gkr_sum_27=61380 cuts_27=9 claims_c_27=21692 claims_r_27=1025 args_28=27 max_tree_log_28=28 gkr_sum_28=31435 cuts_28=4 claims_c_28=21683 claims_r_28=1025 request_log_n=33 request_h=24 request_columns=335 r_log_n=29 r_h=24 r_columns=17
RESULT census description=descriptions/gemma-3-270m.txt T=1024 log_r=9 log_e=5 domains=438 products=203 look_range=5822934144 side_range=131072 look_gelu=37748736 side_gelu=16384 look_exc=470810624 side_exc=32 look_small=481443 side_small=128 look_exp=75497472 side_exp=32768 max_domain_degree=6 max_domain_vars=27 max_mu_terms=86 max_product_degree=3 max_product_rounds=27 zc_rounds_sum=37204 mu_terms_sum=18324 max_cut_rounds=162 prod_rounds_sum=3937 zero_values=22017 args_27=56 max_tree_log_27=27 gkr_sum_27=61380 cuts_27=9 claims_c_27=21692 claims_r_27=1025 args_28=27 max_tree_log_28=28 gkr_sum_28=31435 cuts_28=4 claims_c_28=21683 claims_r_28=1025 request_log_n=33 request_h=24 request_columns=335 r_log_n=29 r_h=24 r_columns=17
RESULT census description=descriptions/gemma-3-270m.txt T=1024 log_r=9 log_e=6 domains=438 products=203 look_range=5822934272 side_range=131072 look_gelu=37748736 side_gelu=16384 look_exc=470810624 side_exc=64 look_small=481443 side_small=128 look_exp=75497472 side_exp=32768 max_domain_degree=6 max_domain_vars=27 max_mu_terms=86 max_product_degree=3 max_product_rounds=27 zc_rounds_sum=37207 mu_terms_sum=18324 max_cut_rounds=162 prod_rounds_sum=3937 zero_values=22017 args_27=56 max_tree_log_27=27 gkr_sum_27=61380 cuts_27=9 claims_c_27=21692 claims_r_27=1025 args_28=27 max_tree_log_28=28 gkr_sum_28=31435 cuts_28=4 claims_c_28=21683 claims_r_28=1025 request_log_n=33 request_h=24 request_columns=335 r_log_n=29 r_h=24 r_columns=17
RESULT census description=descriptions/gemma-3-270m.txt T=1024 log_r=9 log_e=7 domains=438 products=203 look_range=5822934528 side_range=131072 look_gelu=37748736 side_gelu=16384 look_exc=470810624 side_exc=128 look_small=481443 side_small=128 look_exp=75497472 side_exp=32768 max_domain_degree=6 max_domain_vars=27 max_mu_terms=86 max_product_degree=3 max_product_rounds=27 zc_rounds_sum=37210 mu_terms_sum=18324 max_cut_rounds=162 prod_rounds_sum=3937 zero_values=22017 args_27=56 max_tree_log_27=27 gkr_sum_27=61380 cuts_27=9 claims_c_27=21692 claims_r_27=1025 args_28=27 max_tree_log_28=28 gkr_sum_28=31435 cuts_28=4 claims_c_28=21683 claims_r_28=1025 request_log_n=33 request_h=24 request_columns=335 r_log_n=29 r_h=24 r_columns=17
RESULT census description=descriptions/gemma-3-270m.txt T=1024 log_r=9 log_e=8 domains=438 products=203 look_range=5822935040 side_range=131072 look_gelu=37748736 side_gelu=16384 look_exc=470810624 side_exc=256 look_small=481443 side_small=128 look_exp=75497472 side_exp=32768 max_domain_degree=6 max_domain_vars=27 max_mu_terms=86 max_product_degree=3 max_product_rounds=27 zc_rounds_sum=37213 mu_terms_sum=18324 max_cut_rounds=162 prod_rounds_sum=3937 zero_values=22017 args_27=56 max_tree_log_27=27 gkr_sum_27=61380 cuts_27=9 claims_c_27=21692 claims_r_27=1025 args_28=27 max_tree_log_28=28 gkr_sum_28=31435 cuts_28=4 claims_c_28=21683 claims_r_28=1025 request_log_n=33 request_h=24 request_columns=335 r_log_n=29 r_h=24 r_columns=17
RESULT census description=descriptions/gemma-3-270m.txt T=1024 log_r=9 log_e=9 domains=438 products=203 look_range=5822936064 side_range=131072 look_gelu=37748736 side_gelu=16384 look_exc=470810624 side_exc=512 look_small=481443 side_small=128 look_exp=75497472 side_exp=32768 max_domain_degree=6 max_domain_vars=27 max_mu_terms=86 max_product_degree=3 max_product_rounds=27 zc_rounds_sum=37216 mu_terms_sum=18324 max_cut_rounds=162 prod_rounds_sum=3937 zero_values=22017 args_27=56 max_tree_log_27=27 gkr_sum_27=61380 cuts_27=9 claims_c_27=21692 claims_r_27=1025 args_28=27 max_tree_log_28=28 gkr_sum_28=31435 cuts_28=4 claims_c_28=21683 claims_r_28=1025 request_log_n=33 request_h=24 request_columns=335 r_log_n=29 r_h=24 r_columns=17
RESULT census description=descriptions/gemma-3-270m.txt T=1024 log_r=9 log_e=10 domains=438 products=203 look_range=5822938112 side_range=131072 look_gelu=37748736 side_gelu=16384 look_exc=470810624 side_exc=1024 look_small=481443 side_small=128 look_exp=75497472 side_exp=32768 max_domain_degree=6 max_domain_vars=27 max_mu_terms=86 max_product_degree=3 max_product_rounds=27 zc_rounds_sum=37219 mu_terms_sum=18324 max_cut_rounds=162 prod_rounds_sum=3937 zero_values=22017 args_27=56 max_tree_log_27=27 gkr_sum_27=61380 cuts_27=9 claims_c_27=21692 claims_r_27=1025 args_28=27 max_tree_log_28=28 gkr_sum_28=31435 cuts_28=4 claims_c_28=21683 claims_r_28=1025 request_log_n=33 request_h=24 request_columns=335 r_log_n=29 r_h=24 r_columns=17
RESULT census description=descriptions/gemma-3-270m.txt T=1024 log_r=9 log_e=11 domains=438 products=203 look_range=5822942208 side_range=131072 look_gelu=37748736 side_gelu=16384 look_exc=470810624 side_exc=2048 look_small=481443 side_small=128 look_exp=75497472 side_exp=32768 max_domain_degree=6 max_domain_vars=27 max_mu_terms=86 max_product_degree=3 max_product_rounds=27 zc_rounds_sum=37222 mu_terms_sum=18324 max_cut_rounds=162 prod_rounds_sum=3937 zero_values=22017 args_27=56 max_tree_log_27=27 gkr_sum_27=61380 cuts_27=9 claims_c_27=21692 claims_r_27=1025 args_28=27 max_tree_log_28=28 gkr_sum_28=31435 cuts_28=4 claims_c_28=21683 claims_r_28=1025 request_log_n=33 request_h=24 request_columns=335 r_log_n=29 r_h=24 r_columns=17
RESULT census description=descriptions/gemma-3-270m.txt T=1024 log_r=9 log_e=12 domains=438 products=203 look_range=5822950400 side_range=131072 look_gelu=37748736 side_gelu=16384 look_exc=470810624 side_exc=4096 look_small=481443 side_small=128 look_exp=75497472 side_exp=32768 max_domain_degree=6 max_domain_vars=27 max_mu_terms=86 max_product_degree=3 max_product_rounds=27 zc_rounds_sum=37225 mu_terms_sum=18324 max_cut_rounds=162 prod_rounds_sum=3937 zero_values=22017 args_27=56 max_tree_log_27=27 gkr_sum_27=61380 cuts_27=9 claims_c_27=21692 claims_r_27=1025 args_28=27 max_tree_log_28=28 gkr_sum_28=31435 cuts_28=4 claims_c_28=21683 claims_r_28=1025 request_log_n=33 request_h=24 request_columns=335 r_log_n=29 r_h=24 r_columns=17
RESULT census description=descriptions/gemma-3-270m.txt T=1024 log_r=9 log_e=13 domains=438 products=203 look_range=5822966784 side_range=131072 look_gelu=37748736 side_gelu=16384 look_exc=470810624 side_exc=8192 look_small=481443 side_small=128 look_exp=75497472 side_exp=32768 max_domain_degree=6 max_domain_vars=27 max_mu_terms=86 max_product_degree=3 max_product_rounds=27 zc_rounds_sum=37228 mu_terms_sum=18324 max_cut_rounds=162 prod_rounds_sum=3937 zero_values=22017 args_27=56 max_tree_log_27=27 gkr_sum_27=61380 cuts_27=9 claims_c_27=21692 claims_r_27=1025 args_28=27 max_tree_log_28=28 gkr_sum_28=31435 cuts_28=4 claims_c_28=21683 claims_r_28=1025 request_log_n=33 request_h=24 request_columns=335 r_log_n=29 r_h=24 r_columns=17
RESULT census description=descriptions/gemma-3-270m.txt T=1024 log_r=9 log_e=14 domains=438 products=203 look_range=5822999552 side_range=131072 look_gelu=37748736 side_gelu=16384 look_exc=470810624 side_exc=16384 look_small=481443 side_small=128 look_exp=75497472 side_exp=32768 max_domain_degree=6 max_domain_vars=27 max_mu_terms=86 max_product_degree=3 max_product_rounds=27 zc_rounds_sum=37231 mu_terms_sum=18324 max_cut_rounds=162 prod_rounds_sum=3937 zero_values=22017 args_27=56 max_tree_log_27=27 gkr_sum_27=61436 cuts_27=9 claims_c_27=21692 claims_r_27=1025 args_28=27 max_tree_log_28=28 gkr_sum_28=31491 cuts_28=4 claims_c_28=21683 claims_r_28=1025 request_log_n=33 request_h=24 request_columns=335 r_log_n=29 r_h=24 r_columns=17
RESULT census description=descriptions/gemma-3-270m.txt T=1024 log_r=9 log_e=15 domains=438 products=203 look_range=5823065088 side_range=131072 look_gelu=37748736 side_gelu=16384 look_exc=470810624 side_exc=32768 look_small=481443 side_small=128 look_exp=75497472 side_exp=32768 max_domain_degree=6 max_domain_vars=27 max_mu_terms=86 max_product_degree=3 max_product_rounds=27 zc_rounds_sum=37234 mu_terms_sum=18324 max_cut_rounds=162 prod_rounds_sum=3937 zero_values=22017 args_27=56 max_tree_log_27=27 gkr_sum_27=61436 cuts_27=9 claims_c_27=21692 claims_r_27=1025 args_28=27 max_tree_log_28=28 gkr_sum_28=31491 cuts_28=4 claims_c_28=21683 claims_r_28=1025 request_log_n=33 request_h=24 request_columns=335 r_log_n=29 r_h=24 r_columns=17
RESULT census description=descriptions/gemma-3-270m.txt T=1024 log_r=9 log_e=16 domains=438 products=203 look_range=5823196160 side_range=131072 look_gelu=37748736 side_gelu=16384 look_exc=470810624 side_exc=65536 look_small=481443 side_small=128 look_exp=75497472 side_exp=32768 max_domain_degree=6 max_domain_vars=27 max_mu_terms=86 max_product_degree=3 max_product_rounds=27 zc_rounds_sum=37237 mu_terms_sum=18324 max_cut_rounds=162 prod_rounds_sum=3937 zero_values=22017 args_27=56 max_tree_log_27=27 gkr_sum_27=61436 cuts_27=9 claims_c_27=21692 claims_r_27=1025 args_28=27 max_tree_log_28=28 gkr_sum_28=31491 cuts_28=4 claims_c_28=21683 claims_r_28=1025 request_log_n=33 request_h=24 request_columns=335 r_log_n=29 r_h=24 r_columns=17
RESULT census description=descriptions/gemma-3-270m.txt T=1024 log_r=9 log_e=17 domains=438 products=203 look_range=5823458304 side_range=131072 look_gelu=37748736 side_gelu=16384 look_exc=470810624 side_exc=131072 look_small=481443 side_small=128 look_exp=75497472 side_exp=32768 max_domain_degree=6 max_domain_vars=27 max_mu_terms=86 max_product_degree=3 max_product_rounds=27 zc_rounds_sum=37240 mu_terms_sum=18324 max_cut_rounds=162 prod_rounds_sum=3937 zero_values=22017 args_27=56 max_tree_log_27=27 gkr_sum_27=61495 cuts_27=9 claims_c_27=21692 claims_r_27=1025 args_28=27 max_tree_log_28=28 gkr_sum_28=31550 cuts_28=4 claims_c_28=21683 claims_r_28=1025 request_log_n=33 request_h=24 request_columns=335 r_log_n=29 r_h=24 r_columns=17
RESULT census description=descriptions/gemma-3-270m.txt T=1024 log_r=9 log_e=18 domains=438 products=203 look_range=5823982592 side_range=131072 look_gelu=37748736 side_gelu=16384 look_exc=470810624 side_exc=262144 look_small=481443 side_small=128 look_exp=75497472 side_exp=32768 max_domain_degree=6 max_domain_vars=27 max_mu_terms=86 max_product_degree=3 max_product_rounds=27 zc_rounds_sum=37243 mu_terms_sum=18324 max_cut_rounds=162 prod_rounds_sum=3937 zero_values=22017 args_27=56 max_tree_log_27=27 gkr_sum_27=61557 cuts_27=9 claims_c_27=21692 claims_r_27=1025 args_28=27 max_tree_log_28=28 gkr_sum_28=31612 cuts_28=4 claims_c_28=21683 claims_r_28=1025 request_log_n=33 request_h=24 request_columns=335 r_log_n=29 r_h=24 r_columns=17
RESULT census description=descriptions/gemma-3-270m.txt T=1024 log_r=9 log_e=19 domains=438 products=203 look_range=5825031168 side_range=131072 look_gelu=37748736 side_gelu=16384 look_exc=470810624 side_exc=524288 look_small=481443 side_small=128 look_exp=75497472 side_exp=32768 max_domain_degree=6 max_domain_vars=27 max_mu_terms=86 max_product_degree=3 max_product_rounds=27 zc_rounds_sum=37246 mu_terms_sum=18324 max_cut_rounds=162 prod_rounds_sum=3937 zero_values=22017 args_27=56 max_tree_log_27=27 gkr_sum_27=61622 cuts_27=9 claims_c_27=21692 claims_r_27=1025 args_28=27 max_tree_log_28=28 gkr_sum_28=31677 cuts_28=4 claims_c_28=21683 claims_r_28=1025 request_log_n=33 request_h=24 request_columns=335 r_log_n=29 r_h=24 r_columns=17
RESULT census description=descriptions/llama-3.2-1b.txt T=1024 log_r=9 log_e=0 domains=326 products=181 look_range=14279064580 side_range=131072 look_gelu=134217728 side_gelu=32768 look_exc=867172352 side_exc=1 look_small=199809 side_small=128 look_exp=536870912 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=32874 mu_terms_sum=9780 max_cut_rounds=161 prod_rounds_sum=3964 zero_values=12503 args_26=267 max_tree_log_26=26 gkr_sum_26=272522 cuts_26=169 claims_c_26=14830 claims_r_26=572 args_27=135 max_tree_log_27=27 gkr_sum_27=147473 cuts_27=84 claims_c_27=14341 claims_r_27=572 args_28=84 max_tree_log_28=28 gkr_sum_28=95861 cuts_28=34 claims_c_28=13597 claims_r_28=572 request_log_n=34 request_h=24 request_columns=847 r_log_n=31 r_h=24 r_columns=74
RESULT census description=descriptions/llama-3.2-1b.txt T=1024 log_r=9 log_e=1 domains=326 products=181 look_range=14279064584 side_range=131072 look_gelu=134217728 side_gelu=32768 look_exc=867172352 side_exc=2 look_small=199809 side_small=128 look_exp=536870912 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=32877 mu_terms_sum=9780 max_cut_rounds=161 prod_rounds_sum=3964 zero_values=12503 args_26=267 max_tree_log_26=26 gkr_sum_26=272522 cuts_26=169 claims_c_26=14830 claims_r_26=572 args_27=135 max_tree_log_27=27 gkr_sum_27=147473 cuts_27=84 claims_c_27=14341 claims_r_27=572 args_28=84 max_tree_log_28=28 gkr_sum_28=95861 cuts_28=34 claims_c_28=13597 claims_r_28=572 request_log_n=34 request_h=24 request_columns=847 r_log_n=31 r_h=24 r_columns=74
RESULT census description=descriptions/llama-3.2-1b.txt T=1024 log_r=9 log_e=2 domains=326 products=181 look_range=14279064592 side_range=131072 look_gelu=134217728 side_gelu=32768 look_exc=867172352 side_exc=4 look_small=199809 side_small=128 look_exp=536870912 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=32880 mu_terms_sum=9780 max_cut_rounds=161 prod_rounds_sum=3964 zero_values=12503 args_26=267 max_tree_log_26=26 gkr_sum_26=272522 cuts_26=169 claims_c_26=14830 claims_r_26=572 args_27=135 max_tree_log_27=27 gkr_sum_27=147473 cuts_27=84 claims_c_27=14341 claims_r_27=572 args_28=84 max_tree_log_28=28 gkr_sum_28=95861 cuts_28=34 claims_c_28=13597 claims_r_28=572 request_log_n=34 request_h=24 request_columns=847 r_log_n=31 r_h=24 r_columns=74
RESULT census description=descriptions/llama-3.2-1b.txt T=1024 log_r=9 log_e=3 domains=326 products=181 look_range=14279064608 side_range=131072 look_gelu=134217728 side_gelu=32768 look_exc=867172352 side_exc=8 look_small=199809 side_small=128 look_exp=536870912 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=32883 mu_terms_sum=9780 max_cut_rounds=161 prod_rounds_sum=3964 zero_values=12503 args_26=267 max_tree_log_26=26 gkr_sum_26=272522 cuts_26=169 claims_c_26=14830 claims_r_26=572 args_27=135 max_tree_log_27=27 gkr_sum_27=147473 cuts_27=84 claims_c_27=14341 claims_r_27=572 args_28=84 max_tree_log_28=28 gkr_sum_28=95861 cuts_28=34 claims_c_28=13597 claims_r_28=572 request_log_n=34 request_h=24 request_columns=847 r_log_n=31 r_h=24 r_columns=74
RESULT census description=descriptions/llama-3.2-1b.txt T=1024 log_r=9 log_e=4 domains=326 products=181 look_range=14279064640 side_range=131072 look_gelu=134217728 side_gelu=32768 look_exc=867172352 side_exc=16 look_small=199809 side_small=128 look_exp=536870912 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=32886 mu_terms_sum=9780 max_cut_rounds=161 prod_rounds_sum=3964 zero_values=12503 args_26=267 max_tree_log_26=26 gkr_sum_26=272522 cuts_26=169 claims_c_26=14830 claims_r_26=572 args_27=135 max_tree_log_27=27 gkr_sum_27=147473 cuts_27=84 claims_c_27=14341 claims_r_27=572 args_28=84 max_tree_log_28=28 gkr_sum_28=95861 cuts_28=34 claims_c_28=13597 claims_r_28=572 request_log_n=34 request_h=24 request_columns=847 r_log_n=31 r_h=24 r_columns=74
RESULT census description=descriptions/llama-3.2-1b.txt T=1024 log_r=9 log_e=5 domains=326 products=181 look_range=14279064704 side_range=131072 look_gelu=134217728 side_gelu=32768 look_exc=867172352 side_exc=32 look_small=199809 side_small=128 look_exp=536870912 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=32889 mu_terms_sum=9780 max_cut_rounds=161 prod_rounds_sum=3964 zero_values=12503 args_26=267 max_tree_log_26=26 gkr_sum_26=272522 cuts_26=169 claims_c_26=14830 claims_r_26=572 args_27=135 max_tree_log_27=27 gkr_sum_27=147473 cuts_27=84 claims_c_27=14341 claims_r_27=572 args_28=84 max_tree_log_28=28 gkr_sum_28=95861 cuts_28=34 claims_c_28=13597 claims_r_28=572 request_log_n=34 request_h=24 request_columns=847 r_log_n=31 r_h=24 r_columns=74
RESULT census description=descriptions/llama-3.2-1b.txt T=1024 log_r=9 log_e=6 domains=326 products=181 look_range=14279064832 side_range=131072 look_gelu=134217728 side_gelu=32768 look_exc=867172352 side_exc=64 look_small=199809 side_small=128 look_exp=536870912 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=32892 mu_terms_sum=9780 max_cut_rounds=161 prod_rounds_sum=3964 zero_values=12503 args_26=267 max_tree_log_26=26 gkr_sum_26=272522 cuts_26=169 claims_c_26=14830 claims_r_26=572 args_27=135 max_tree_log_27=27 gkr_sum_27=147473 cuts_27=84 claims_c_27=14341 claims_r_27=572 args_28=84 max_tree_log_28=28 gkr_sum_28=95861 cuts_28=34 claims_c_28=13597 claims_r_28=572 request_log_n=34 request_h=24 request_columns=847 r_log_n=31 r_h=24 r_columns=74
RESULT census description=descriptions/llama-3.2-1b.txt T=1024 log_r=9 log_e=7 domains=326 products=181 look_range=14279065088 side_range=131072 look_gelu=134217728 side_gelu=32768 look_exc=867172352 side_exc=128 look_small=199809 side_small=128 look_exp=536870912 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=32895 mu_terms_sum=9780 max_cut_rounds=161 prod_rounds_sum=3964 zero_values=12503 args_26=267 max_tree_log_26=26 gkr_sum_26=272522 cuts_26=169 claims_c_26=14830 claims_r_26=572 args_27=135 max_tree_log_27=27 gkr_sum_27=147473 cuts_27=84 claims_c_27=14341 claims_r_27=572 args_28=84 max_tree_log_28=28 gkr_sum_28=95861 cuts_28=34 claims_c_28=13597 claims_r_28=572 request_log_n=34 request_h=24 request_columns=847 r_log_n=31 r_h=24 r_columns=74
RESULT census description=descriptions/llama-3.2-1b.txt T=1024 log_r=9 log_e=8 domains=326 products=181 look_range=14279065600 side_range=131072 look_gelu=134217728 side_gelu=32768 look_exc=867172352 side_exc=256 look_small=199809 side_small=128 look_exp=536870912 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=32898 mu_terms_sum=9780 max_cut_rounds=161 prod_rounds_sum=3964 zero_values=12503 args_26=267 max_tree_log_26=26 gkr_sum_26=272522 cuts_26=169 claims_c_26=14830 claims_r_26=572 args_27=135 max_tree_log_27=27 gkr_sum_27=147473 cuts_27=84 claims_c_27=14341 claims_r_27=572 args_28=84 max_tree_log_28=28 gkr_sum_28=95861 cuts_28=34 claims_c_28=13597 claims_r_28=572 request_log_n=34 request_h=24 request_columns=847 r_log_n=31 r_h=24 r_columns=74
RESULT census description=descriptions/llama-3.2-1b.txt T=1024 log_r=9 log_e=9 domains=326 products=181 look_range=14279066624 side_range=131072 look_gelu=134217728 side_gelu=32768 look_exc=867172352 side_exc=512 look_small=199809 side_small=128 look_exp=536870912 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=32901 mu_terms_sum=9780 max_cut_rounds=161 prod_rounds_sum=3964 zero_values=12503 args_26=267 max_tree_log_26=26 gkr_sum_26=272522 cuts_26=169 claims_c_26=14830 claims_r_26=572 args_27=135 max_tree_log_27=27 gkr_sum_27=147473 cuts_27=84 claims_c_27=14341 claims_r_27=572 args_28=84 max_tree_log_28=28 gkr_sum_28=95861 cuts_28=34 claims_c_28=13597 claims_r_28=572 request_log_n=34 request_h=24 request_columns=847 r_log_n=31 r_h=24 r_columns=74
RESULT census description=descriptions/llama-3.2-1b.txt T=1024 log_r=9 log_e=10 domains=326 products=181 look_range=14279068672 side_range=131072 look_gelu=134217728 side_gelu=32768 look_exc=867172352 side_exc=1024 look_small=199809 side_small=128 look_exp=536870912 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=32904 mu_terms_sum=9780 max_cut_rounds=161 prod_rounds_sum=3964 zero_values=12503 args_26=267 max_tree_log_26=26 gkr_sum_26=272522 cuts_26=169 claims_c_26=14830 claims_r_26=572 args_27=135 max_tree_log_27=27 gkr_sum_27=147473 cuts_27=84 claims_c_27=14341 claims_r_27=572 args_28=84 max_tree_log_28=28 gkr_sum_28=95861 cuts_28=34 claims_c_28=13597 claims_r_28=572 request_log_n=34 request_h=24 request_columns=847 r_log_n=31 r_h=24 r_columns=74
RESULT census description=descriptions/llama-3.2-1b.txt T=1024 log_r=9 log_e=11 domains=326 products=181 look_range=14279072768 side_range=131072 look_gelu=134217728 side_gelu=32768 look_exc=867172352 side_exc=2048 look_small=199809 side_small=128 look_exp=536870912 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=32907 mu_terms_sum=9780 max_cut_rounds=161 prod_rounds_sum=3964 zero_values=12503 args_26=267 max_tree_log_26=26 gkr_sum_26=272522 cuts_26=169 claims_c_26=14830 claims_r_26=572 args_27=135 max_tree_log_27=27 gkr_sum_27=147473 cuts_27=84 claims_c_27=14341 claims_r_27=572 args_28=84 max_tree_log_28=28 gkr_sum_28=95861 cuts_28=34 claims_c_28=13597 claims_r_28=572 request_log_n=34 request_h=24 request_columns=847 r_log_n=31 r_h=24 r_columns=74
RESULT census description=descriptions/llama-3.2-1b.txt T=1024 log_r=9 log_e=12 domains=326 products=181 look_range=14279080960 side_range=131072 look_gelu=134217728 side_gelu=32768 look_exc=867172352 side_exc=4096 look_small=199809 side_small=128 look_exp=536870912 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=32910 mu_terms_sum=9780 max_cut_rounds=161 prod_rounds_sum=3964 zero_values=12503 args_26=267 max_tree_log_26=26 gkr_sum_26=272522 cuts_26=169 claims_c_26=14830 claims_r_26=572 args_27=135 max_tree_log_27=27 gkr_sum_27=147473 cuts_27=84 claims_c_27=14341 claims_r_27=572 args_28=84 max_tree_log_28=28 gkr_sum_28=95861 cuts_28=34 claims_c_28=13597 claims_r_28=572 request_log_n=34 request_h=24 request_columns=847 r_log_n=31 r_h=24 r_columns=74
RESULT census description=descriptions/llama-3.2-1b.txt T=1024 log_r=9 log_e=13 domains=326 products=181 look_range=14279097344 side_range=131072 look_gelu=134217728 side_gelu=32768 look_exc=867172352 side_exc=8192 look_small=199809 side_small=128 look_exp=536870912 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=32913 mu_terms_sum=9780 max_cut_rounds=161 prod_rounds_sum=3964 zero_values=12503 args_26=267 max_tree_log_26=26 gkr_sum_26=272522 cuts_26=169 claims_c_26=14830 claims_r_26=572 args_27=135 max_tree_log_27=27 gkr_sum_27=147473 cuts_27=84 claims_c_27=14341 claims_r_27=572 args_28=84 max_tree_log_28=28 gkr_sum_28=95861 cuts_28=34 claims_c_28=13597 claims_r_28=572 request_log_n=34 request_h=24 request_columns=847 r_log_n=31 r_h=24 r_columns=74
RESULT census description=descriptions/llama-3.2-1b.txt T=1024 log_r=9 log_e=14 domains=326 products=181 look_range=14279130112 side_range=131072 look_gelu=134217728 side_gelu=32768 look_exc=867172352 side_exc=16384 look_small=199809 side_small=128 look_exp=536870912 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=32916 mu_terms_sum=9780 max_cut_rounds=161 prod_rounds_sum=3964 zero_values=12503 args_26=267 max_tree_log_26=26 gkr_sum_26=272578 cuts_26=169 claims_c_26=14830 claims_r_26=572 args_27=135 max_tree_log_27=27 gkr_sum_27=147529 cuts_27=84 claims_c_27=14341 claims_r_27=572 args_28=84 max_tree_log_28=28 gkr_sum_28=95861 cuts_28=34 claims_c_28=13597 claims_r_28=572 request_log_n=34 request_h=24 request_columns=847 r_log_n=31 r_h=24 r_columns=74
RESULT census description=descriptions/llama-3.2-1b.txt T=1024 log_r=9 log_e=15 domains=326 products=181 look_range=14279195648 side_range=131072 look_gelu=134217728 side_gelu=32768 look_exc=867172352 side_exc=32768 look_small=199809 side_small=128 look_exp=536870912 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=32919 mu_terms_sum=9780 max_cut_rounds=161 prod_rounds_sum=3964 zero_values=12503 args_26=267 max_tree_log_26=26 gkr_sum_26=272578 cuts_26=169 claims_c_26=14830 claims_r_26=572 args_27=135 max_tree_log_27=27 gkr_sum_27=147529 cuts_27=84 claims_c_27=14341 claims_r_27=572 args_28=84 max_tree_log_28=28 gkr_sum_28=95861 cuts_28=34 claims_c_28=13597 claims_r_28=572 request_log_n=34 request_h=24 request_columns=847 r_log_n=31 r_h=24 r_columns=74
RESULT census description=descriptions/llama-3.2-1b.txt T=1024 log_r=9 log_e=16 domains=326 products=181 look_range=14279326720 side_range=131072 look_gelu=134217728 side_gelu=32768 look_exc=867172352 side_exc=65536 look_small=199809 side_small=128 look_exp=536870912 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=32922 mu_terms_sum=9780 max_cut_rounds=161 prod_rounds_sum=3964 zero_values=12503 args_26=267 max_tree_log_26=26 gkr_sum_26=272637 cuts_26=169 claims_c_26=14830 claims_r_26=572 args_27=135 max_tree_log_27=27 gkr_sum_27=147588 cuts_27=84 claims_c_27=14341 claims_r_27=572 args_28=84 max_tree_log_28=28 gkr_sum_28=95861 cuts_28=34 claims_c_28=13597 claims_r_28=572 request_log_n=34 request_h=24 request_columns=847 r_log_n=31 r_h=24 r_columns=74
RESULT census description=descriptions/llama-3.2-1b.txt T=1024 log_r=9 log_e=17 domains=326 products=181 look_range=14279588864 side_range=131072 look_gelu=134217728 side_gelu=32768 look_exc=867172352 side_exc=131072 look_small=199809 side_small=128 look_exp=536870912 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=32925 mu_terms_sum=9780 max_cut_rounds=161 prod_rounds_sum=3964 zero_values=12503 args_26=267 max_tree_log_26=26 gkr_sum_26=272637 cuts_26=169 claims_c_26=14830 claims_r_26=572 args_27=135 max_tree_log_27=27 gkr_sum_27=147588 cuts_27=84 claims_c_27=14341 claims_r_27=572 args_28=84 max_tree_log_28=28 gkr_sum_28=95861 cuts_28=34 claims_c_28=13597 claims_r_28=572 request_log_n=34 request_h=24 request_columns=847 r_log_n=31 r_h=24 r_columns=74
RESULT census description=descriptions/llama-3.2-1b.txt T=1024 log_r=9 log_e=18 domains=326 products=181 look_range=14280113152 side_range=131072 look_gelu=134217728 side_gelu=32768 look_exc=867172352 side_exc=262144 look_small=199809 side_small=128 look_exp=536870912 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=32928 mu_terms_sum=9780 max_cut_rounds=161 prod_rounds_sum=3964 zero_values=12503 args_26=267 max_tree_log_26=26 gkr_sum_26=272699 cuts_26=169 claims_c_26=14830 claims_r_26=572 args_27=135 max_tree_log_27=27 gkr_sum_27=147650 cuts_27=84 claims_c_27=14341 claims_r_27=572 args_28=84 max_tree_log_28=28 gkr_sum_28=95861 cuts_28=34 claims_c_28=13597 claims_r_28=572 request_log_n=34 request_h=24 request_columns=847 r_log_n=31 r_h=24 r_columns=74
RESULT census description=descriptions/llama-3.2-1b.txt T=1024 log_r=9 log_e=19 domains=326 products=181 look_range=14281161728 side_range=131072 look_gelu=134217728 side_gelu=32768 look_exc=867172352 side_exc=524288 look_small=199809 side_small=128 look_exp=536870912 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=32931 mu_terms_sum=9780 max_cut_rounds=161 prod_rounds_sum=3964 zero_values=12503 args_26=267 max_tree_log_26=26 gkr_sum_26=272764 cuts_26=169 claims_c_26=14830 claims_r_26=572 args_27=135 max_tree_log_27=27 gkr_sum_27=147715 cuts_27=84 claims_c_27=14341 claims_r_27=572 args_28=84 max_tree_log_28=28 gkr_sum_28=95861 cuts_28=34 claims_c_28=13597 claims_r_28=572 request_log_n=34 request_h=24 request_columns=847 r_log_n=31 r_h=24 r_columns=74
```

</details>

<details><summary>The program's source (<code>src/main.rs</code>; its <code>Cargo.toml</code> names the three crates by path and nothing else)</summary>

```rust
//! Census of build B's statement for its soundness terms (research/soundness-terms-build-b.md). Reads a model's
//! description only; no weights, no witness, no proof. For a request of 2^LOG_T positions, 2^LOG_R of them the
//! reply's, and 2^LOG_E exceptions:
//! - per table, the leaves of the domains' lookups (2^n a lookup of a domain of n variables, padding included)
//!   and the table's own rows;
//! - the zero-checks: the sum over domains of n (degree + 1) and of the terms that mu combines, less one;
//! - the products: the sum of their rounds times their degree;
//! - at each piece the verifier accepts: the arguments, the largest tree, the sum over the arguments' layers of
//!   their rounds' degrees, the cut domains' sumchecks, and the claims each commitment's batching combines,
//!   counted as `verify_circuit` makes them;
//! - the values the zero-checks give (the records' `zero_values`), to hold the census to a record;
//! - the commitments' layouts.
use tensor_full::circuit::TABLES;
use tensor_full::terms::{Relations, Shape};
use tensor_model::circuit::{held_home, others, Arg, Circuit, Opd, Reads, Ref, Src};
use tensor_model::desc::{Desc, Template};
use tensor_model::gpt2::Dims;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let num = |k: usize| a[k].parse::<u32>().expect("LOG_T LOG_R LOG_E");
    let dims = Dims { log_t: num(2), log_r: num(3), log_e: num(4) };
    let bytes = std::fs::read(&a[1]).expect("the description");
    match Desc::parse(&bytes).and_then(|d| d.template()).expect("a description this build proves") {
        Template::Gpt2(s) => report(&tensor_model::gpt2::model(s, dims).circuit, &a[1], dims),
        Template::Rotary(s) => report(&tensor_model::rotary::model(s, dims).circuit, &a[1], dims),
    }
}

fn report<K: Relations + Copy + PartialEq>(circ: &Circuit<K>, path: &str, d: Dims) {
    let shapes = circ.shapes();
    let names = ["range", "gelu", "exc", "small", "exp"];
    let mut line = format!("RESULT census description={path} T={} log_r={} log_e={} domains={} products={}", 1u32 << d.log_t, d.log_r, d.log_e, circ.domains.len(), circ.products.len());
    for (k, &t) in TABLES.iter().enumerate() {
        let looks: u64 = shapes.iter().enumerate().map(|(i, sh)| sh.tables.iter().filter(|&&x| x == t).count() as u64 * (1u64 << circ.domains[i].n)).sum();
        line += &format!(" look_{}={looks} side_{}={}", names[k], names[k], 1u64 << circ.table_log(t));
    }
    let zc: u64 = circ.domains.iter().map(|x| x.n as u64 * (x.degree as u64 + 1)).sum();
    let mu: u64 = shapes.iter().map(|s| s.terms as u64 - 1).sum();
    let cut_max: u64 = circ.domains.iter().map(|x| x.n as u64 * (x.degree as u64 + 1)).max().unwrap();
    let prod: u64 = circ.products.iter().map(|p| (p.k + p.nb()) as u64 * p.degree() as u64).sum();
    // The values the zero-checks give, as the records' `zero_values`: a box of each input, one a product's output.
    let zero_values: u64 = circ
        .domains
        .iter()
        .flat_map(|dom| dom.inputs.iter())
        .map(|s| match s {
            Src::C(..) | Src::W(..) => circ.input_boxes(s).len() as u64,
            Src::Y(_) => 1,
            Src::P(..) => 0,
        })
        .sum();
    line += &format!(
        " max_domain_degree={} max_domain_vars={} max_mu_terms={} max_product_degree={} max_product_rounds={} zc_rounds_sum={zc} mu_terms_sum={mu} max_cut_rounds={cut_max} prod_rounds_sum={prod} zero_values={zero_values}",
        circ.domains.iter().map(|x| x.degree).max().unwrap(),
        circ.domains.iter().map(|x| x.n).max().unwrap(),
        shapes.iter().map(|s| s.terms).max().unwrap(),
        circ.products.iter().map(|p| p.degree()).max().unwrap(),
        circ.products.iter().map(|p| p.k + p.nb()).max().unwrap(),
    );
    for piece in 20u32..=28 {
        if let Some(args) = circ.args(&shapes, piece) {
            let ns: Vec<u64> = args.iter().map(|x| circ.tree_layout(x, &shapes).n as u64).collect();
            let gkr: u64 = ns.iter().map(|&n| 3 * n * n.saturating_sub(1) / 2 + 2 * n).sum();
            let cuts: usize = others(&args, circ.domains.len()).iter().map(|o| o.len()).sum();
            let (cc, cr) = claims(circ, &shapes, &args);
            line += &format!(" args_{piece}={} max_tree_log_{piece}={} gkr_sum_{piece}={gkr} cuts_{piece}={cuts} claims_c_{piece}={cc} claims_r_{piece}={cr}", args.len(), ns.iter().max().unwrap());
        }
    }
    let (c, r) = (circ.request_layout(), circ.weights_layout());
    line += &format!(" request_log_n={} request_h={} request_columns={} r_log_n={} r_h={} r_columns={}", c.n, c.h, c.cols, r.n, r.h, r.cols);
    println!("{line}");
}

/// The claims each commitment's batching combines, as `verify_circuit` makes them: a claim a box of each input of
/// each zero-check, of the inputs a cut domain's further sumcheck reads, of each part of each product's operands,
/// and the tables' sides (five counts and four exceptions' columns on the request, GELU's and EXP's boxes on R).
fn claims<K: Relations + Copy + PartialEq>(circ: &Circuit<K>, shapes: &[Shape], args: &[Arg]) -> (u64, u64) {
    let (mut c, mut r) = (0u64, 0u64);
    let _ = held_home(args, shapes);
    let more = others(args, circ.domains.len());
    let mut reads: Reads<K> = Reads::new();
    let add = |s: &Src, c: &mut u64, r: &mut u64| match s {
        Src::C(..) => *c += circ.input_boxes(s).len() as u64,
        Src::W(..) => *r += circ.input_boxes(s).len() as u64,
        _ => {}
    };
    for (d, dom) in circ.domains.iter().enumerate() {
        for s in &dom.inputs {
            add(s, &mut c, &mut r);
        }
        for (_, ls) in &more[d] {
            let mut h = vec![false; shapes[d].tables.len()];
            for &l in ls {
                h[l] = true;
            }
            for (s, &n) in dom.inputs.iter().zip(&reads.needs(dom, &h)) {
                if n {
                    add(s, &mut c, &mut r);
                }
            }
        }
    }
    for prod in &circ.products {
        for o in [&prod.a, &prod.b] {
            if let Opd::Cols { parts, .. } = o {
                for (&(rf, _), boxes) in parts.iter().zip(circ.opd_boxes(o)) {
                    if matches!(rf, Ref::C(_)) {
                        c += boxes.len() as u64
                    } else {
                        r += boxes.len() as u64
                    }
                }
            }
        }
    }
    c += 5 + 4;
    r += (circ.wcols[circ.sides.gelu].boxes.len() + circ.wcols[circ.sides.exp].boxes.len()) as u64;
    (c, r)
}
```

</details>

## 11. What this does not show

- That build B's proof is sound: no proof of its protocol has been written, and the terms are conjectured for it
  (section 5).
- The list-decoding regime: soundcalc's other regime would give other figures; none is claimed.
- Llama 3.1 8B, or any request but 512 + 512 tokens.
- SP1's own figures, which are SP1's statement and were not reproduced.
- The statement's soundness as an arithmetization (section 5's last paragraph).
