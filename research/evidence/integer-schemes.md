# Published integer schemes for transformers: what was looked at for decision P-7

Collected on 21 Nov 2026 for milestone M1 (`plan/DECISIONS.md`, D-008), in about half an hour; that is an
estimate of the time spent, it was not measured. The question was narrow: is there a published integer-only
scheme that could be taken as it is for GPT-2 124M, under the constraints of this build? This is a short look,
not a survey. For each source it says what was read; a statement about a paper rests on that reading and on
nothing else.

## What the build needs from a scheme

1. Integers only in the forward pass, LayerNorm, softmax and the activation included.
2. No training or fine-tuning: the published weights are converted, on a laptop.
3. Every matrix product an exact integer product of small operands whose result fits int32, with
   everything else outside the product (`specs/SPEC-0002-checked-matmul.md`).
4. A definition exact enough for independent implementations to agree bit for bit.
5. A causal language model of GPT-2's shape.

## What was read

| Source | Read | What it says, in our words | Fits? |
|---|---|---|---|
| Jacob et al., "Quantization and Training of Neural Networks for Efficient Integer-Arithmetic-Only Inference", arXiv:1712.05877 (submitted 15 Dec 2017), https://arxiv.org/abs/1712.05877 | the abstract page | Inference with integer arithmetic only, with a training procedure designed alongside it. That a real rescaling factor is applied as an integer multiplication and a shift is how the technique is generally described; the abstract page does not spell it out and the paper itself was not opened | a building block, not a scheme for a transformer |
| Kim et al., "I-BERT: Integer-only BERT Quantization", arXiv:2101.01321 (v1 5 Jan 2021, v3 8 Jun 2021), https://arxiv.org/abs/2101.01321 | the abstract page, and the text through https://ar5iv.labs.arxiv.org/html/2101.01321 | Integer-only inference for BERT-style encoders, evaluated on RoBERTa-Base and RoBERTa-Large. GELU and the exponential of softmax are approximated by second-order polynomials; the square root in LayerNorm is an integer iteration (its section 3.6). Matrix products use int8 operands with int32 accumulation. The model is fine-tuned after quantisation: "We then quantize the model and perform quantization-aware fine-tuning to recover the accuracy degradation caused by quantization" (its appendix C.2). A public implementation is named | no: needs fine-tuning (2), is for encoders (5), and the 8-bit activations were not what this model needed (see below) |
| Lin et al., "FQ-ViT: Post-Training Quantization for Fully Quantized Vision Transformer", arXiv:2111.13824 (v1 27 Nov 2021, v4 17 Feb 2023), https://arxiv.org/abs/2111.13824 | the abstract page | Post-training quantisation of vision transformers, with a power-of-two factor per channel for the inputs of LayerNorm and a logarithmic quantisation of attention weights | no: vision models (5); not read further |
| Hu et al., "I-LLM: Efficient Integer-Only Inference for Fully-Quantized Low-Bit Large Language Models", arXiv:2405.17849 (v1 28 May 2024, v2 5 Jun 2024), https://arxiv.org/abs/2405.17849 | the abstract page and the HTML text of v2, https://arxiv.org/html/2405.17849v2 | Post-training, integer-only inference for large language models, evaluated on OPT and LLaMA models. It names the variation of activations across channels and across tokens as the obstacle, and answers the second with quantisation that adapts at run time, in a matrix product it calls DI-MatMul; softmax, the exponential and the normalisation have integer versions. Before that it runs a step it calls Fully-Smooth Block-Reconstruction, which smooths the variation across channels: smoothing coefficients are fitted with a learning rate over 128 samples. The code link in the paper is to an anonymous hosting site | closest in spirit, but no: the reconstruction step fits coefficients by optimisation, which is more than a conversion (2); GPT-2 is not among the models (5); and no exact definition or permanent code was found (4) |
| Sun et al., "zkLLM: Zero Knowledge Proofs for Large Language Models", arXiv:2404.16109 (24 Apr 2024), https://arxiv.org/abs/2404.16109 | the abstract page | A purpose-built proof system for language-model inference, with a lookup argument for non-arithmetic tensor operations and a dedicated argument for attention | not looked at as a scheme: its number format belongs to its proof system, and the abstract page does not describe it |
| Qu et al., "zkGPT: An Efficient Non-interactive Zero-knowledge Proof Framework for LLM Inference", IACR ePrint 2025/1184 (received 24 Jun 2025; USENIX Security 2025), https://eprint.iacr.org/2025/1184 | the ePrint page | A purpose-built proof system; its abstract reports proving GPT-2 inference (an assertion of its authors, not checked here) | as above: the page does not describe the number format, and the paper was not opened |
| inference-proofs benchmark, https://inferenceproofs.ai/checks | the page, for its fidelity measures | Its fidelity figure, which it calls top-token agreement, is the share of reply positions at which a system's top token is the original's reply token, the system being fed the prompt and then that reply token by token. No quantisation scheme of a listed system was found on the page | not a scheme; it is where the name of the fidelity measure comes from |

Not looked at: the integer schemes inside the two systems listed on the benchmark, TensorFlow Lite's integer
kernels, ONNX Runtime's quantised operators, and anything published after the papers above. A longer search
might find a scheme that fits.

## What was concluded

None of the schemes read could be taken whole: each either needs training, targets another kind of model, or
is not defined exactly enough to be implemented twice with the same integers. So the scheme of
`specs/SPEC-0003-integer-gpt2.md` was defined here. It is assembled from the same parts, none of them new:

| Part of SPEC-0003 | Seen in |
|---|---|
| a real factor applied as multiply by an integer, then shift | the integer-only inference literature that follows Jacob et al. |
| LayerNorm with an integer square root | I-BERT |
| one scale per token for activations, set at run time | I-LLM |
| lookup tables for the exponential and the activation | common practice; also what lookup arguments in proof systems are built for |
| removing a common row and equalising the columns of a weight matrix, with the factors moved into the neighbouring layer | weight equalisation is a known post-training technique; no source was read for it, and the form used here (the tied embedding and head of GPT-2, with the last LayerNorm absorbing the column factors) was arrived at by experiment (`research/runs/M1-exit-test.md`, section 7) |

No code and no text was copied from any of these sources. The one quotation above is from the I-BERT paper.

## Where this model differed from the 8-bit picture

Two findings of milestone M1 that bear on a later choice of scheme, both measured on GPT-2 124M only:

- Activations wider than 8 bits were used from the start (up to 14 bits where the product still fits
  int32), because a position of GPT-2 can have one residual entry far larger than the rest. How an 8-bit
  version would do was not measured.
- The embedding matrix, which is also the output head, lost far more than the other matrices when stored
  as int8 with one scale per row, until its columns were equalised (same transcript, sections 5 to 7).
