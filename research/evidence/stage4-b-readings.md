# What was read for build B of Stage 4

Read on 7 Dec 2026 for roadmap item 9, before the design of
[`docs/07-stage4-build-b.md`](../../docs/07-stage4-build-b.md) was chosen. Three things were read: how existing provers
of model inference choose their field, commitment and kernels; the papers the design rests on; and NVIDIA's datasheets
of the two cards. Section 3 gained, the same day, NVIDIA's table of instruction throughput and the multiprocessors and
clocks of the two cards, which give the integer lanes' rates (branch `card-rates-2026-12-08`). Section 4 was read
again on 12 Dec 2026, after the benchmark had replaced its serving time of GPT-2 124M on an H200.

**How to read this file.**

- Every statement about a system is what its own paper, documents or source say. None was reproduced.
- Nothing here says that a system is sound or secure. Where a system prints a figure of its own for that, it is
  left out.
- **No time, speed, proof size or throughput of any proof system is given, and no system is ranked against
  another.** The sources print such figures; they were left out on purpose.
- Nothing was cloned, built or run. Pages and single files were fetched over HTTPS. The raw copies are in
  `attachments/raw/2026-12-07-survey/`, `attachments/raw/2026-12-07-papers/` and
  `attachments/raw/2026-12-07-cuda-guide/`, and for section 4's reading of 12 Dec 2026
  `attachments/raw/2026-12-12-benchmark/`, which git ignores.
- No code and no text was copied into this repository beyond the short quotations below, which are marked.

Grades of reading: **source** (source files read), **docs** (the repository's documents), **paper** (the parts
named), **abstract**, **licence only**.

## 1. Provers of model inference

| System | Read | At | Licence, as its file says | Reading |
|---|---|---|---|---|
| FlashProve | https://github.com/anthropics/FlashProve | commit `9e2bdd8f` (pushed 30 Oct 2026) | Apache License 2.0; its README: "A research artifact: not maintained, not accepting contributions." | source, docs, paper (in parts) |
| SASH zk-inference-prover | https://github.com/sg-ai-safety-hub/zk-inference-prover | `main` at `eb95bfa8` (19 Oct 2026) | Apache License 2.0 | source, docs |
| DeepProve | https://github.com/Lagrange-Labs/deep-prove ; ePrint 2026/1112 | `master` at `cc1e8e5a` (2 Dec 2026); the paper from the Internet Archive's capture of 21 Aug 2026 | a licence of its own, for "testing and evaluating" only, which forbids derivative works | source, docs, paper (in parts) |
| zkLLM | https://github.com/jvhs0706/zkllm-ccs2024 ; arXiv 2404.16109 | `993311ea` (archived repository) | MIT | source, paper |
| zkGPT | ePrint 2025/1184; https://github.com/security-Anonymous/zkGPT | the paper from the Internet Archive's capture of 2 Sep 2025; repository at `8fcde848` | MIT | paper; licence only |
| VerInf | https://github.com/JamesPetrie/VerInf | `main` at `91ff5acb` | MIT; its README: "Research prototype; no security audit of the full construction" | source, docs, its draft paper |
| Sable | arXiv 2611.14083 (10 Nov 2026); https://github.com/moonmath-ai/Sable | the paper, sections 1, 5.1, 6, 7.5 to 7.7, 9, 10.1 and 12; repository at `ef9dd207` | MIT | paper; licence only |
| TensorZKP | Lu et al., USENIX Security 2026, https://www.usenix.org/system/files/usenixsecurity26-lu-tao.pdf | the paper | not read (the artifact was not opened) | paper |

The list of systems came from the inference-proofs benchmark's data (section 4) and from searches. Also looked at,
README and licence only: Jolt Atlas, EZKL, JSTprove, LuminAIR, Remainder, ZKML, ZKTorch; abstract only: zkPyTorch
(ePrint 2025/535), NanoZK (arXiv 2603.18046). Nothing is taken from them.

**Because of DeepProve's licence, only ideas described in its paper are used, and they are credited; no line of its
code was read with a view to reuse.**

### What each says, for the choices of build B

| | Field | How an identity is kept exact over the integers | Commitment | Matrix products | Lookups | Kernels on the card |
|---|---|---|---|---|---|---|
| FlashProve | Goldilocks, with its cubic extension for challenges | every committed cell is a signed byte; values are byte digits; the verifier checks "no-overflow conditions" on the public parameters; values wider than the field are computed by limb products with range-checked carries | interleaved Reed-Solomon rows, columns as Merkle leaves (BLAKE2b), one proximity test for all claims; the weights committed once and opened with a merged claim | Thaler's sumcheck on committed weights; attention scores by a degree-3 sumcheck over tiles | a product-form lookup proved by GKR trees; keys are virtual | "cuts every number into signed bytes, has the tensor cores sum all products of bytes exactly in 32 bits" (`prover/engine/products.cuh`); a bound of 65,536 terms keeps the sums exact; encoders, hashing and field arithmetic also on the card |
| SASH | Mersenne-31, degree-4 extension | accumulators are read as integers below 2^30 and decomposed in cells; its source notes that a prover "who decomposes `acc + p` has no valid" decomposition | FRI over Merkle trees (Blake2s), in a Circle STARK | Freivalds' check inside the AIR | LogUp; LogUp-GKR by a flag | CUDA for transforms, FRI, hashing and generated constraint kernels; no INT8 kernel was found in the files read |
| DeepProve | Goldilocks with BaseFold (its paper); the BN254 scalar field with HyperKZG (its repository on 2 Dec 2026) | 12-bit quantisation; requantisation by a multiplier and a shift with range lookups on chunks; a statement that every relation is free of wrap-around was not found | one commitment a weight tensor; claims on one polynomial reduced to one by a sumcheck | sumcheck; embedding as a one-hot matrix times the table | LogUp-GKR | inference and the commitment |
| zkLLM | the scalar field of BLS12-381 | values are kept "sufficiently small so as not to cause wraparounds" | Hyrax, not hash-based | Thaler-style sumcheck | its own lookup argument over tensors; softmax with a shift from the prover and exp tables on digits | all in CUDA |
| zkGPT | the scalar field of BN254 | the prover gives the result of a division or root as advice and a range relation pins it; a range `l <= x <= r` is two lookups | Hyrax | Thaler's protocol inside GKR | Lasso | none |
| VerInf | Goldilocks, no extension | "This forces a 64-bit field": derived from the bound of a dot product; a rescale is two range lookups; its paper says a split certifies "the committed field element, not the integer computation behind it" unless the source is bounded upstream; a range check by words is guarded against the field's representative of a negative number | Ligero's interleaved rows, BLAKE3; the weights a block committed once | "Double Freivalds" | LogUp | Python and CUDA; the prover streams and regenerates the witness; its documents call the transforms "memory-bandwidth bound" |
| Sable | KoalaBear; extensions of degree 4 and 8 | "every constraint, read as an identity over Z on values that satisfy the gadget's lookups, has both sides below p in absolute value"; a rounding shift is two lookups, and "without it, c + 2^-k p would satisfy the first relation in F_p" | one multilinear commitment for all tensors: Reed-Solomon at rate 1/2, codewords of at most 2^24 symbols, BLAKE3 trees, a BaseFold opening; the weights committed once per model | product sumcheck on committed weights; attention scores virtual, over tiles on or below the diagonal | LogUp-GKR into one tagged table, in which "A range check u in [0, 2^k) is the single lookup (k, u)"; arg-max by one range lookup of `z_y - z_j - [j < y]` | generated CUDA kernels; "codewords are hashed as they are encoded"; the witness is recomputed, not stored |
| TensorZKP (general proofs, not inference) | BabyBear, degree 8 | not about integers | Brakedown | none | none | field elements cut into four UINT8 limbs so that a sumcheck round and an encoding become matrix products on the tensor cores, exact for chunks below 33,025 elements |

Two remarks of the sources that the design follows:

- Sable, on what sets a verifier's hashing: "Every query of the evaluation proof opens every column, so the number
  of columns, more than the number of committed elements, sets the proof size and the verifier's hashing."
- Sable reports that a missing bound on a left shift let a search construct values that passed, and that a bound
  and a regression test were added. Build B's first slice has tamper cases of this kind for that reason.

## 2. Papers

ePrint's server refused automated fetches of its PDFs, so each was read from an Internet Archive capture of the same
address; the record pages (dates, revisions) were read directly. Which revision a capture holds was not always
verified.

| Paper | Read | What is used |
|---|---|---|
| J. Thaler, "Time-Optimal Interactive Proofs for Circuit Evaluation", arXiv 1304.3812, version 4 (8 Feb 2017); CRYPTO 2013 | in full | section 8.2.2, Lemma 5: a claim on a product at one random point becomes one sumcheck over the inner index, of degree 2 a round, ending in one evaluation of each factor; Remark 9: products chain without sending the matrices between |
| U. Haböck, "Multivariate lookups based on logarithmic derivatives", ePrint 2022/1530 | in full (capture of 15 Sep 2026) | the lookup as an equality of sums of fractions |
| S. Papini and U. Haböck, "Improving logarithmic derivative lookups using GKR", ePrint 2023/1284 | in full (capture of 10 May 2026) | section 3: a binary tree of fractions checked layer by layer; "the prover only needs to provide a single additional column, the one for the multiplicities"; each round of degree 3; the prover's arithmetic "about" 43 multiplications and 29 additions a term (its equation 5); the number of lookups must stay below the field's characteristic. The paper calls itself an "informal note", treats one table of one column, and defers its security analysis |
| G. Arnon, A. Chiesa, G. Fenzi and E. Yogev, "WHIR", ePrint 2024/1586 (revision of 21 Nov 2024); EUROCRYPT 2025 | the abstract, sections 1 to 1.2, 2.1, 3.2, 3.3, 4.1, 4.4, 5.2, 6.1 and 6.2, and the statements of its constructions and theorems; not the proofs, and not the tables of section 6.3 | that its implementation runs over Goldilocks with challenges from a quadratic or a cubic extension; it needs a domain that is a power-of-two subgroup |
| H. Zeilberger, B. Chen and B. Fisch, "BaseFold", ePrint 2023/1705 (revision of 10 Jul 2026); CRYPTO 2024 | sections 1 to 1.5, the definitions, Protocols 1 to 4, the statements of Theorems 2 and 3, parts of section 6; not the proofs | the opening of a multilinear polynomial by folding a codeword once a variable, with a sumcheck beside it |
| S. Bagad, Y. Domb and J. Thaler, "The Sum-Check Protocol over Fields of Small Characteristic", ePrint 2024/1046 | abstract and pages 1 to 7 | the first rounds of a sumcheck on small values need no multiplication of two large elements |
| S. Bagad, Q. Dao, Y. Domb and J. Thaler, "Speeding Up Sum-Check Proving", ePrint 2025/1117 | abstract and pages 1 to 7 | the same "even when those small values reside within large prime fields"; it names the extension of Goldilocks |

The field's facts were read in two libraries' source, not built: Plonky3 at `0d803737` (26 Oct 2026),
`goldilocks/src/goldilocks.rs` and `goldilocks/src/extension.rs` (the quadratic extension X^2 - 7, a cubic one);
Plonky2 at `5d9da5a6`, `field/src/goldilocks_field.rs` ("Its order is 2^64 - 2^32 + 1", two-adicity 32). The
implementation of WHIR (https://github.com/WizardOfMenlo/whir, README at `72fc4abf`, 26 Nov 2026) lists Goldilocks
with extensions of degree 1, 2 and 3.

**2^61 - 1.** Two searches found no instance of WHIR or BaseFold over this field. That is absence in two searches,
not proof of absence. The largest power of two dividing p - 1 is 2 for this prime and 2^32 for Goldilocks (derived,
`python3 -I model/stage4_b.py`).

## 3. NVIDIA's datasheets

All figures are NVIDIA's own (asserted; none was measured here). No third-party page was used.

| Document | Identifier | Where |
|---|---|---|
| "NVIDIA L40S" datasheet, 3 pages | footer "3110647. FEB24" | NVIDIA's link https://resources.nvidia.com/en-us-l40s/l40s-datasheet-28413 no longer served it on 7 Dec 2026; read from the Internet Archive's capture of 26 Sep 2025 of NVIDIA's asset `l40s-datasheet-2841316` (SHA-256 of the file read `b9c93a7b...bcdf4`). The live product page, https://www.nvidia.com/en-us/data-center/l40s/ , gives the same memory figures |
| "NVIDIA H200 Tensor Core GPU" datasheet, 4 pages | footer "3512650. NOV24" | https://dam-cdn.nvd.orangelogic.com/AssetLink/5o2qgy5d2835ve2pm11i62kv8mphqta8.pdf , linked from https://www.nvidia.com/en-us/data-center/h200/ (SHA-256 `ccfeaf25...0ac6f`) |
| "NVIDIA H100 Tensor Core GPU Architecture", 71 pages | V1.04 | https://dam-cdn.nvd.orangelogic.com/AssetLink/705n6ur546g0uk43w0117r17n8042d73.pdf , Table 1 (page 20) |

As printed:

| | L40S | H200 (SXM) |
|---|---|---|
| Memory | "48GB GDDR6 with ECC" | "141GB" |
| Memory bandwidth | "864GB/s" | "4.8TB/s" |
| FP32 | "FP32 TFLOPS 91.6" | "67 TFLOPS" |
| BFLOAT16 on the tensor cores | 362.05, and 733 "With sparsity" | "1,979 TFLOPS", "With sparsity" |
| INT8 on the tensor cores | "Peak INT8 Tensor TOPS" 733, and 1,466 "With sparsity" | "3,958 TFLOPS", "With sparsity" |
| Footnote | | "Preliminary specifications. May be subject to change." |

**The H200's datasheet prints its tensor-core rates with sparsity only.** An exact integer product uses no sparsity
feature. The H100 whitepaper prints both for the H100: "Peak INT8 Tensor Core" 1978.9 TOPS and 3957.8 with
sparsity, "Peak BF16 Tensor Core" 989.4 TFLOPS and 1978.9 with sparsity, and the H200's printed figures equal the
H100's figures with sparsity. `model/stage4_b.py` therefore takes half of the H200's printed tensor-core figures.
That is an inference: NVIDIA does not print it for the H200.

No datasheet gives a rate for integer arithmetic outside the tensor cores. Until 7 Dec 2026 the script took one
integer instruction as one of the two operations of a single-precision multiply-add, an assumption of this
repository. It now takes the integer lanes' rates from NVIDIA's table of instruction throughput, below.

### The integer lanes: NVIDIA's table of instruction throughput (read 7 Dec 2026)

| Document | Identifier | Where |
|---|---|---|
| "CUDA C++ Best Practices Guide", section 12.1.1, "Throughput of Native Arithmetic Instructions", Table 5 | release 13.5, "Last updated on Nov 02, 2026" | https://docs.nvidia.com/cuda/cuda-c-best-practices-guide/index.html (SHA-256 of the page read `fcacb0b6...41f68`) |
| "CUDA GPU Compute Capability" | the page as served on 7 Dec 2026 | https://developer.nvidia.com/cuda/gpus (SHA-256 `adba6753...04956`) |
| "NVIDIA Ada GPU Architecture" whitepaper, 41 pages | V2.02 | https://images.nvidia.com/aem-dam/Solutions/geforce/ada/nvidia-ada-gpu-architecture.pdf (SHA-256 `7cbe859b...05ed1`), Appendix C, Table 4 (pages 36 and 37) |
| "NVIDIA H100 Tensor Core GPU Architecture" | V1.04 | as above, Table 3 (pages 39 and 40) |

**Table 5**, "Number of Results per Clock Cycle per Multiprocessor", the rows the script uses, as printed. The
compute-capability page lists the L40S under 8.9 and the H200 under 9.0. In the table, 8.9 shares its column with
8.6, and every row below has the same figure in both columns:

| Row | 8.6 / 8.9 | 9.0 | In the script |
|---|---|---|---|
| "32-bit floating-point add, multiply, multiply-add" | 128 | 128 | checks the multiprocessors and clock against the datasheets |
| "32-bit integer add, subtract" | 128 | 128 | `add` |
| "32-bit integer extended-precision add, extended-precision subtract, 3-operand addition" | 64 | 64 | `add_x` |
| "32-bit integer multiply, multiply-add, extended-precision multiply-add" | 64, footnote 6: "32 for extended-precision" | the same | `mad`, and `mad_x` at 32 |
| "32-bit integer shift" | 64 | 64 | `shift`, also taken for a rotation |
| "32-bit bitwise AND, OR, XOR" | 64 | 64 | `logic` |

The guide says that the table "reflects the max theoretical throughput", that "in some cases, these throughputs
may only be achieved via specific sequences of instructions", and that the figures "must be multiplied by the
number of multiprocessors in the device". A rotation (a funnel shift) has no row of its own; the script takes it at
the shift's rate, an assumption.

**Multiprocessors and clocks.**

- *L40S.* The datasheet prints 18,176 CUDA cores, 568 tensor cores and 142 RT cores, and no clock. The Ada
  whitepaper does not list the L40S; it lists the L40 with the same 18,176 CUDA cores, 568 tensor cores and 142 RT
  cores, as "SMs 142" and "CUDA Cores / SM 128". The script takes 142 multiprocessors, an inference. It derives the
  clock from the datasheet's single-precision rate, two operations a core a cycle: 91.6 x 10^12 / (2 x 18,176) =
  2,520 MHz. NVIDIA's product page notes that its peak rates are "based on GPU boost clock".
- *H200.* The datasheet prints neither. The H100 whitepaper, Table 3, prints for the H100 SXM5 "SMs 132", "FP32
  Cores / SM 128" and a "GPU Boost Clock" of 1980 MHz "for FP64 Tensor Core Ops, FP32 and FP64 non-Tensor Core Ops"
  (its footnote 2: "GPU Peak Clock and GPU Boost Clock are synonymous for NVIDIA Data Center GPUs"). The script
  takes these for the H200, an assumption: with the table's 128 single-precision results a cycle a multiprocessor
  they give 66.9 x 10^12 operations a second, the whitepaper's own figure for the H100 SXM5, against the H200
  datasheet's 67. The script stops if a card's multiprocessors and clock miss its datasheet's single-precision rate
  by more than 0.5 %.

What follows, as `model/stage4_b.py` prints it (asserted, each a row's figure times the multiprocessors and the
clock): on the L40S 45.8 x 10^12 integer additions a second, 22.9 x 10^12 of each kind at 64, 11.4 x 10^12
extended-precision multiply-adds; on the H200 33.5, 16.7 and 8.4 x 10^12. The same whitepaper prints "Peak INT32
TOPS" 33.5 for the H100 SXM5: 8,448 INT32 cores at 1,980 MHz, two operations each, which is the script's 16.7 x
10^12 multiply-adds a second.

## 4. The serving time on an H200

The benchmark's own serving run of GPT-2 124M on one H200, the denominator of its level-1 rung for that model: since
9 Dec 2026, 0.013805526826822916 GPU-seconds a reply; until then, 0.010218473472005208, which this repository divided
by until 12 Dec 2026 (both asserted by the benchmark; not reproduced here).

- Where, now: https://github.com/ai-verification-observatory/inference-proofs at commit `df031f53` (read 12 Dec
  2026), the file `web/app/data/view.json`, the field `/rungs/2/baseline/seconds_per_reply`, in `gpu_s/request` at
  full load. The value changed in that file at commit `65ee6e41` (9 Dec 2026), where the run below first stands.
- The run: `2026-12-09-ref-serve-l1-gpt2-p512-o512-serving-h200x1-hosted-1`; the model served as "gpt2-fp32", the
  release's precision given as FP32, one H200, 512 requests at a time, prompts and replies of 512 tokens. Its log
  (`preview/ref-serve/` and the run's name, `logs/commands.jsonl`, at the same commit) starts vLLM with `--dtype
  float32`, and vLLM reports `dtype=torch.float32`. The benchmark's `STANDARD.md` at the same commit, section 4.5,
  serves a release "at its own precision", with "`--dtype` set to the release's dtype", and its table of rungs gives
  F32 for GPT-2.
- The run it replaced: `2026-12-04-ref-serve-l1-gpt2-p512-o512-serving-h200x1-hosted-1`, read at commit `5063f86d`,
  the field `/rungs/2/baseline/gpu_seconds_per_reply`, which names as its source `releases/v1.0/board.json`; release
  v1.0, data through 4 Dec 2026; the model served as "gpt2-fp32", one H200, 512 requests at a time, prompts and
  replies of 512 tokens. Its log, read at commit `df031f53`, reports `dtype=torch.bfloat16`.
- The new time is 1.351 times the old (`python3 -I model/m27_card.py`). Every multiple of this repository over the
  benchmark's serving time is that much lower since 12 Dec 2026, for that reason alone; the records and
  `research/log.md` keep the figures of their dates.
- No serving time of Gemma 3 270M on an H200 was found there, so build B's note gives no estimate for that pair.
  Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms);
  whoever runs `scripts/m10-setup.sh` is bound by them.

This repository's own serving runs are on an L40S (`research/runs/M12-full-requests.md`) and, since M25, on H200s
(`research/runs/M25-card.md`, `M26-h200.md`, `M27-h200.md`), and serve the model in bfloat16
(`scripts/serve-gpt2.py`).

## 5. Not read, not verified

- FlashProve: its CUDA sources beyond the headers named in its documents; its Lean development.
- SASH's prover at the commit the benchmark measured (`4f416672`, a pull request); `main` was read.
- DeepProve at the commit the benchmark pins (`9d1a53e2`); `master` of 2 Dec 2026 was read. Its paper and its
  repository name different fields and commitments; both are given above.
- zkGPT's and Sable's source files; TensorZKP's artifact and its licence.
- WHIR's and BaseFold's proofs, and WHIR's and BaseFold's own tables of measurements.
- Whether the captures of LogUp and LogUp-GKR are the revisions of 20 Feb 2025 that ePrint lists.
- Venues and page ranges come from Crossref's records, not from the proceedings.
- The H100's datasheet PDF (the server refused it); the H100's figures are from its whitepaper.
- A product brief of the H200 NVL that NVIDIA's product page links carries a confidentiality marking on its pages.
  Nothing is taken from it, and it is not cited.
- That a figure NVIDIA prints is reached by any program. A datasheet rate is a peak.
