#!/usr/bin/env python3
"""Serving time of GPT-2 124M on one GPU with vLLM, in a dtype named, for milestone M32.

The method and the code of scripts/serve-gpt2.py, the file that measured GPT-2 124M
(research/runs/serving-time.md), but for two things: the dtype is an option (--dtype, float32 or
bfloat16; scripts/serve-gpt2.py serves in bfloat16 only) and printed on a line DTYPE before the
results, and the sizes default to 512, the request that milestone M32 proves. GPT-2 124M's release is
in float32. In vLLM 0.11.0 a float32 model's attention runs on FlexAttention, the backend chosen when
FlashAttention does not take the dtype (vllm/platforms/cuda.py at the tag v0.11.0); bfloat16's on
FlashAttention.

Requests of N prompt tokens and N reply tokens, greedy, every reply exactly N tokens (ignore_eos),
served at full load: many more requests than the engine runs at once. Prompts are random token ids
(seeded), so that no two requests share a prefix; prefix caching is off. For each N: one warm-up, then
RUNS timed runs over the same requests. GPU-seconds per reply at full load = wall time / requests (one
GPU). Also the time of one request alone (batch of one), five times.

Run: python serve-gpt2-dtype.py --model-dir DIR --dtype float32 --max-num-seqs 256 --runs 3
"""
import argparse, os, platform, random, statistics, sys, time


def main():
  ap = argparse.ArgumentParser()
  ap.add_argument("--max-num-seqs", type=int, default=256)
  ap.add_argument("--sizes", default="512")
  ap.add_argument("--dtype", required=True, choices=["float32", "bfloat16"])
  ap.add_argument("--runs", type=int, default=3)
  ap.add_argument("--single", type=int, default=5)
  ap.add_argument("--model-dir", required=True)
  args = ap.parse_args()

  import torch, vllm
  from vllm import LLM, SamplingParams

  print(f"VERSIONS python={platform.python_version()} vllm={vllm.__version__} torch={torch.__version__} "
        f"cuda={torch.version.cuda}", flush=True)
  print(f"MODEL {args.model_dir}", flush=True)
  print(f"DTYPE {args.dtype}", flush=True)

  llm = LLM(model=args.model_dir, dtype=args.dtype, max_model_len=1024, max_num_seqs=args.max_num_seqs,
            enable_prefix_caching=False, gpu_memory_utilization=0.90, seed=0)

  VOCAB = 50257
  for n in [int(x) for x in args.sizes.split(",")]:
      # At least 2^20 reply tokens and at least 8 times the engine's concurrency per timed run.
      nreq = max(8 * args.max_num_seqs, (1 << 20) // n)
      rng = random.Random(1000 + n)
      prompts = [{"prompt_token_ids": [rng.randrange(VOCAB) for _ in range(n)]} for _ in range(nreq)]
      sp = SamplingParams(temperature=0.0, max_tokens=n, min_tokens=n, ignore_eos=True, detokenize=False)
      llm.generate(prompts[: args.max_num_seqs], sp, use_tqdm=False)  # warm-up, not timed
      walls = []
      for r in range(args.runs):
          t0 = time.perf_counter()
          outs = llm.generate(prompts, sp, use_tqdm=False)
          t1 = time.perf_counter()
          lens = [len(o.outputs[0].token_ids) for o in outs]
          assert len(outs) == nreq and all(x == n for x in lens), (len(outs), min(lens), max(lens))
          w = t1 - t0
          walls.append(w)
          print(f"RESULT full-load n={n} max_num_seqs={args.max_num_seqs} run={r + 1} requests={nreq} "
                f"reply_tokens={sum(lens)} wall_s={w:.3f} reply_tokens_per_s={sum(lens) / w:.1f} "
                f"gpu_s_per_reply={w / nreq:.4e}", flush=True)
      m = statistics.mean(walls)
      print(f"SUMMARY full-load n={n} max_num_seqs={args.max_num_seqs} runs={len(walls)} requests={nreq} "
            f"mean_wall_s={m:.3f} min_wall_s={min(walls):.3f} max_wall_s={max(walls):.3f} "
            f"mean_gpu_s_per_reply={m / nreq:.4e}", flush=True)
      singles = []
      for r in range(args.single):
          t0 = time.perf_counter()
          o = llm.generate(prompts[r : r + 1], sp, use_tqdm=False)
          t1 = time.perf_counter()
          assert len(o[0].outputs[0].token_ids) == n
          singles.append(t1 - t0)
      print(f"SUMMARY single n={n} runs={len(singles)} mean_wall_s={statistics.mean(singles):.4f} "
            f"min_wall_s={min(singles):.4f} max_wall_s={max(singles):.4f}", flush=True)
  print("SERVE DONE", flush=True)


if __name__ == "__main__":
    main()
