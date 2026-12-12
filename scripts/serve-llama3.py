#!/usr/bin/env python3
"""Serving time of Llama 3.2 1B on one GPU with vLLM, for the yardstick of docs/00-question.md.

Llama 3.2 1B is Meta's model, released under Meta's Llama 3.2 Community License Agreement with Meta's
acceptable use policy; whoever runs this on its files is bound by them.

The method and the code of scripts/serve-gemma3.py, which measured Gemma 3 270M by the method of
scripts/serve-gpt2.py (research/runs/serving-time.md): the vocabulary size and the beginning-of-sequence
token are read from the model's config.json, and every prompt starts with that token, as the requests
that were proved do (SPEC-0005). What differs: the model, in bfloat16 as its release is, and the sizes,
which default to 512, the request that milestone M32 proves.

Requests of N prompt tokens and N reply tokens, greedy, every reply exactly N tokens (ignore_eos), served
at full load: many more requests than the engine runs at once. A prompt is the beginning-of-sequence
token and N - 1 random token ids (seeded), so that no two requests share more than that first token;
prefix caching is off. For each N: one warm-up, then RUNS timed runs over the same requests. GPU-seconds
per reply at full load = wall time / requests (one GPU). Also the time of one request alone (batch of
one), five times.

Run: python serve-llama3.py --model-dir DIR --max-num-seqs 256 --runs 3
"""
import argparse, json, os, platform, random, statistics, sys, time


def main():
  ap = argparse.ArgumentParser()
  ap.add_argument("--max-num-seqs", type=int, default=256)
  ap.add_argument("--sizes", default="512")
  ap.add_argument("--runs", type=int, default=3)
  ap.add_argument("--single", type=int, default=5)
  ap.add_argument("--model-dir", required=True)
  args = ap.parse_args()

  import torch, vllm
  from vllm import LLM, SamplingParams

  print(f"VERSIONS python={platform.python_version()} vllm={vllm.__version__} torch={torch.__version__} "
        f"cuda={torch.version.cuda}", flush=True)
  print(f"MODEL {args.model_dir}", flush=True)

  llm = LLM(model=args.model_dir, dtype="bfloat16", max_model_len=1024, max_num_seqs=args.max_num_seqs,
            enable_prefix_caching=False, gpu_memory_utilization=0.90, seed=0)

  with open(os.path.join(args.model_dir, "config.json"), encoding="utf-8") as f:
      config = json.load(f)
  VOCAB, BOS = config["vocab_size"], config["bos_token_id"]
  print(f"CONFIG vocab_size={VOCAB} bos_token_id={BOS} model_type={config['model_type']}", flush=True)
  for n in [int(x) for x in args.sizes.split(",")]:
      # At least 2^20 reply tokens and at least 8 times the engine's concurrency per timed run.
      nreq = max(8 * args.max_num_seqs, (1 << 20) // n)
      rng = random.Random(1000 + n)
      prompts = [{"prompt_token_ids": [BOS] + [rng.randrange(VOCAB) for _ in range(n - 1)]} for _ in range(nreq)]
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
