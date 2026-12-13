#!/usr/bin/env python3
"""Serving time of one model at full load, the benchmark's way, for milestone M34: the method of section 4.5 of the
inference-proofs benchmark's STANDARD.md (its commit b1522422, read on 13 Dec 2026), run here with GPT-2 124M in
32-bit floats on one H200. The method of research/runs/serving-time.md is scripts/serve-gpt2-dtype.py's; this is
another, and nothing of the benchmark's code runs here.

The engine is vLLM's OpenAI-compatible server, started by the command given after `--` (the benchmark's pinned image
under docker, or the same release of vLLM in an environment of its own: scripts/m34-gpu.sh), with its defaults and the
benchmark's four options only, which this script adds in the benchmark's order: --max-num-seqs (below),
--tensor-parallel-size 1, --max-model-len 1024 and --dtype; and --host 127.0.0.1 --port P, by which it is reached.
The dtype the engine resolved must be the one asked for (the line `Initializing a V1 LLM engine ... with config:`).

The ladder. The engine starts with --max-num-seqs FIRST (1024 by default: the benchmark's first start for GPT-2 124M,
9 Dec 2026); its capacity in requests is read from its startup line `Maximum concurrency for 1,024 tokens per
request: Zx`, and the top is the first power of two at or above Z. A top other than the running --max-num-seqs starts
the engine again at the top, whose capacity must give the same top. Then, for c = 1, 2, 4, ... up to the top: one
warm-up batch and three timed batches, each of c distinct prompts sent whole as one completions request, greedy
(temperature 0), max_tokens N with ignore_eos, and a cache salt of its own, so that no batch reuses the prefix cache
of another; each batch is sent when the one before it has its reply, and every reply must be N tokens. The timed span
runs from the warm-up's reply to the third timed batch's, on this script's clock. Engine start-up and the warm-up are
not in it.

The prompts: COUNT prompts (4,096) of N random token ids (N = 512), seeded and distinct: this repository's, where the
benchmark's are windows of its corpus (its section 3.2). With ignore_eos every reply is N tokens whatever the prompt.

What it prints is measured: ENGINE lines (a start: its options, the seconds to ready, the resolved dtype, the line of
the capacity, the top), BATCH lines (c, the batch, warm-up or timed, its wall time, its replies and their tokens), SPAN
lines (c, the timed span, the timed replies), then LADDER DONE. The rate at each c, the full load and the serving time
of a reply are derived from these lines by model/m34_h200.py, not here.

Exit codes: 0 the ladder served; 3 the engine did not start, or was not ready in time (scripts/m34-gpu.sh may then try
the same release another way); 4 refused (another dtype resolved, a top above the prompts, a top that changed); 1 any
other failure, such as a batch without its replies.

Run: python3 -I serve-ladder.py --model-dir PATH --dtype float32 --log FILE [--stop CMD] -- ENGINE COMMAND...
PATH is the model's folder as the engine sees it; it is also the model's name in the requests.
"""
import argparse
import json
import math
import random
import re
import shlex
import socket
import subprocess
import sys
import time
import urllib.error
import urllib.request

KV_LINE = re.compile(r"Maximum concurrency for ([\d,]+) tokens per request: ([\d.,]+)x")
CONFIG_LINE = re.compile(r"Initializing a V1 LLM engine \(v[^)]*\) with config: (.*)$")
DTYPE = re.compile(r"(?:^|[ ,])dtype=(torch\.\w+)")
STARTED, REFUSED, FAILED = 3, 4, 1


class Stop(Exception):
    def __init__(self, code, message):
        super().__init__(message)
        self.code = code


def free_port():
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


class Engine:
    """One start of the engine: its command, its log from `offset`, its port."""

    def __init__(self, a, seqs, start):
        self.a, self.seqs, self.start = a, seqs, start
        self.port = free_port()
        self.argv = a.engine + ["--host", "127.0.0.1", "--port", str(self.port), "--max-num-seqs", str(seqs),
                                "--tensor-parallel-size", "1", "--max-model-len", str(a.max_model_len),
                                "--dtype", a.dtype]
        self.log = open(a.log, "ab")
        self.offset = self.log.tell()
        print(f"ENGINE start={start} max_num_seqs={seqs} command=\"{shlex.join(self.argv)}\"", flush=True)
        self.began = time.perf_counter()
        self.proc = subprocess.Popen(self.argv, stdout=self.log, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL)

    def lines(self):
        with open(self.a.log, "rb") as f:
            f.seek(self.offset)
            return f.read().decode(errors="replace").splitlines()

    def url(self, path):
        return f"http://127.0.0.1:{self.port}{path}"

    def ready(self):
        deadline = time.monotonic() + self.a.start_timeout
        while time.monotonic() < deadline:
            if self.proc.poll() is not None:
                tail = self.lines()[-15:]
                raise Stop(STARTED, f"the engine stopped at its start (exit code {self.proc.returncode}); its last "
                                    "lines:\n  " + "\n  ".join(tail))
            try:
                with urllib.request.urlopen(self.url("/health"), timeout=5):
                    return time.perf_counter() - self.began
            except (urllib.error.URLError, OSError):
                time.sleep(self.a.poll)
        raise Stop(STARTED, f"the engine was not ready after {self.a.start_timeout:.0f} s")

    def stop(self):
        if self.a.stop:
            subprocess.run(shlex.split(self.a.stop), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        if self.proc.poll() is None:
            self.proc.terminate()
            try:
                self.proc.wait(timeout=120)
            except subprocess.TimeoutExpired:
                self.proc.kill()
                self.proc.wait()
        self.log.close()


def started(a, seqs, start, count):
    """The engine started at --max-num-seqs seqs, ready, its dtype the one asked for; (engine, top)."""
    e = Engine(a, seqs, start)
    try:
        took = e.ready()
        lines = e.lines()
        config = next((m.group(1) for ln in lines if (m := CONFIG_LINE.search(ln))), None)
        dtype = DTYPE.search(config).group(1) if config and DTYPE.search(config) else None
        kv = next((ln.strip() for ln in lines if KV_LINE.search(ln)), None)
        if kv is None:
            raise Stop(REFUSED, "the engine logged no line of its capacity: the ladder has no top")
        m = KV_LINE.search(kv)
        capacity = float(m.group(2).replace(",", ""))
        top = 1 << max(0, math.ceil(math.log2(capacity)))
        print(f"ENGINE start={start} max_num_seqs={seqs} ready_s={took:.1f} dtype={dtype} "
              f"tokens_per_request={m.group(1).replace(',', '')} capacity={capacity} top={top} kv=\"{kv}\"", flush=True)
        if dtype != f"torch.{a.dtype}":
            raise Stop(REFUSED, f"--dtype {a.dtype}, the engine resolved dtype {dtype}")
        if top > count:
            raise Stop(REFUSED, f"the top {top} is above the {count} prompts: a batch holds c distinct prompts")
        return e, top
    except BaseException:
        e.stop()
        raise


def batch(e, a, prompts, salt):
    """One completions request of the whole batch; its wall time, replies and reply tokens; every reply checked."""
    c = len(prompts)
    body = {"model": a.model_dir, "prompt": prompts, "max_tokens": a.n, "temperature": 0.0, "ignore_eos": True,
            "return_token_ids": True, "cache_salt": salt}
    request = urllib.request.Request(e.url("/v1/completions"), data=json.dumps(body).encode(),
                                     headers={"Content-Type": "application/json"})
    t0 = time.perf_counter()
    try:
        with urllib.request.urlopen(request, timeout=a.batch_timeout) as response:
            raw = response.read()
    except (urllib.error.URLError, OSError) as err:
        raise Stop(FAILED, f"a batch of {c} had no reply: {err}")
    t1 = time.perf_counter()
    doc = json.loads(raw)
    choices = doc.get("choices") or []
    if len(choices) != c:
        raise Stop(FAILED, f"a batch of {c} came back with {len(choices)} replies")
    for ch in choices:
        ids = ch.get("token_ids")
        if ids is not None and len(ids) != a.n:
            raise Stop(FAILED, f"a reply of {len(ids)} tokens where {a.n} were asked for")
        if ch.get("finish_reason") != "length":
            raise Stop(FAILED, f"a reply ended by {ch.get('finish_reason')!r}, not by its length")
    tokens = (doc.get("usage") or {}).get("completion_tokens")
    if tokens != c * a.n:
        raise Stop(FAILED, f"a batch of {c} replies came back with {tokens} reply tokens, not {c * a.n}")
    return t1, t1 - t0, tokens


def ladder(e, a, prompts, top):
    cursor, rungs = 0, []
    c = 1
    while c <= top:
        ends, replies, tokens = [], 0, 0
        for b in range(1 + a.timed):
            chosen = [prompts[(cursor + i) % len(prompts)] for i in range(c)]
            cursor = (cursor + c) % len(prompts)
            end, wall, got = batch(e, a, chosen, f"m34-c{c}-b{b}")
            kind = "warmup" if b == 0 else "timed"
            print(f"BATCH c={c} batch={b} kind={kind} wall_s={wall:.3f} replies={c} reply_tokens={got}", flush=True)
            ends.append(end)
            if b:
                replies, tokens = replies + c, tokens + got
        print(f"SPAN c={c} span_s={ends[-1] - ends[0]:.3f} replies={replies} reply_tokens={tokens}", flush=True)
        rungs.append(c)
        c *= 2
    return rungs


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--model-dir", required=True)
    ap.add_argument("--dtype", required=True, choices=["float32", "bfloat16", "float16"])
    ap.add_argument("--log", required=True, help="the engine's log, appended to")
    ap.add_argument("--stop", default="", help="a command that stops the engine, run before it is ended")
    ap.add_argument("--first", type=int, default=1024, help="--max-num-seqs of the first start")
    ap.add_argument("--n", type=int, default=512, help="prompt tokens and reply tokens of a request")
    ap.add_argument("--max-model-len", type=int, default=1024)
    ap.add_argument("--count", type=int, default=4096, help="the prompts")
    ap.add_argument("--vocab", type=int, default=50257, help="token ids drawn from 0 to VOCAB - 1 (GPT-2 124M's)")
    ap.add_argument("--seed", type=int, default=34)
    ap.add_argument("--timed", type=int, default=3)
    ap.add_argument("--start-timeout", type=float, default=3600)
    ap.add_argument("--batch-timeout", type=float, default=3600)
    ap.add_argument("--poll", type=float, default=2.0)
    if "--" not in argv:
        ap.error("the engine's command follows --")
    cut = argv.index("--")
    a = ap.parse_args(argv[:cut])
    a.engine = argv[cut + 1:]
    if not a.engine:
        ap.error("the engine's command follows --")

    rng = random.Random(a.seed)
    prompts = [[rng.randrange(a.vocab) for _ in range(a.n)] for _ in range(a.count)]
    if len({tuple(p) for p in prompts}) != a.count:
        print("LADDER STOPPED: the prompts are not distinct", flush=True)
        return FAILED
    print(f"PROMPTS count={a.count} tokens={a.n} vocab={a.vocab} seed={a.seed} distinct=yes", flush=True)
    e = None
    try:
        e, top = started(a, a.first, 1, a.count)
        if top != a.first:
            e.stop()
            e, again = started(a, top, 2, a.count)
            if again != top:
                raise Stop(REFUSED, f"the capacity at --max-num-seqs {a.first} gave the top {top}, at {top} the "
                                    f"top {again}")
        rungs = ladder(e, a, prompts, top)
    except Stop as s:
        print(f"LADDER STOPPED: {s}", flush=True)
        return s.code
    finally:
        if e is not None:
            e.stop()
    print(f"LADDER DONE top={top} rungs={len(rungs)} timed={a.timed}", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
