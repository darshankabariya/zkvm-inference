MADE UP FOR A TEST. Written by hand in the form of research/runs/M12-exit-test.md for tests/m5/test_m12_proofs.py.
No number in it is a measurement, and none may be quoted.

## Mode checked, gpt2-one-16x16: made up
```
RESULT execute mode=checked prompt=16 reply=16 weights_bytes=1 hints_bytes=1 cycles=1000 gas=2000 wall_s=1.000 checks_passed=5 requests=1
```

## Mode checked, gpt2-batch8-16x16: made up
```
RESULT execute mode=checked prompt=128 reply=128 weights_bytes=1 hints_bytes=1 cycles=4000 gas=8000 wall_s=1.000 checks_passed=5 requests=8
```

## Mode checked, gpt2-one-512x512: made up
```
RESULT execute mode=checked prompt=512 reply=512 weights_bytes=1 hints_bytes=1 cycles=10000 gas=20000 wall_s=1.000 checks_passed=5 requests=1
```

### The runs

```
== 2099-01-01T00:00:00Z run control-gpt2: gpt2 16x16, the released GPU server (sha256 aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa) --skip-smallest
CONTAINER proof=16x16 samples=10 mean_cpus=20.00 periods=100 throttled_periods=10 throttled_s=5.000
CPU proof=16x16 samples=10 mean_cpu_busy_percent=15.0 mean_gpu_server_cpu_percent=1500.0 mean_prove_cpu_percent=0.5
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=1 hints_bytes=1 cycles=not-counted gas=not-counted client_s=1.000 setup_s=15.000 prove_s=200.000 sp1_verify_s=0.100 peak_rss_bytes=1 gpu_server_peak_rss_bytes=2 proof_bytes=1000 public_values_bytes=100 vkey=0x00 requests=1
RUN proof=16x16 label=control-gpt2 cpus=all cpu_list=all cpus_allowed=64 cpu_quota=32.00 env=X=1
VERIFIED
DONE run control-gpt2
== 2099-01-01T00:00:00Z run new-gpt2: gpt2 16x16, the released GPU server (sha256 aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa) --skip-smallest
CONTAINER proof=16x16 samples=10 mean_cpus=20.00 periods=100 throttled_periods=10 throttled_s=5.000
CPU proof=16x16 samples=10 mean_cpu_busy_percent=15.0 mean_gpu_server_cpu_percent=1500.0 mean_prove_cpu_percent=0.5
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=1 hints_bytes=1 cycles=not-counted gas=not-counted client_s=1.000 setup_s=15.000 prove_s=100.000 sp1_verify_s=0.100 peak_rss_bytes=1 gpu_server_peak_rss_bytes=2 proof_bytes=1000 public_values_bytes=100 vkey=0x00 requests=1
RUN proof=16x16 label=new-gpt2 cpus=all cpu_list=all cpus_allowed=64 cpu_quota=32.00 env=X=1
VERIFIED
DONE run new-gpt2
== 2099-01-01T00:00:00Z run new-gemma3: gemma3 16x16, the released GPU server (sha256 aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa) --skip-smallest
CONTAINER proof=16x16 samples=10 mean_cpus=20.00 periods=100 throttled_periods=10 throttled_s=5.000
CPU proof=16x16 samples=10 mean_cpu_busy_percent=15.0 mean_gpu_server_cpu_percent=1500.0 mean_prove_cpu_percent=0.5
RUN proof=16x16 label=new-gemma3 cpus=all cpu_list=all cpus_allowed=64 cpu_quota=32.00 env=X=1
FAILED run new-gemma3
== 2099-01-01T00:00:00Z run patched-gpt2: gpt2 16x16, the patched GPU server (sha256 bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb) --skip-smallest
CONTAINER proof=16x16 samples=10 mean_cpus=20.00 periods=100 throttled_periods=10 throttled_s=5.000
CPU proof=16x16 samples=10 mean_cpu_busy_percent=15.0 mean_gpu_server_cpu_percent=1500.0 mean_prove_cpu_percent=0.5
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=1 hints_bytes=1 cycles=not-counted gas=not-counted client_s=1.000 setup_s=15.000 prove_s=90.000 sp1_verify_s=0.100 peak_rss_bytes=1 gpu_server_peak_rss_bytes=2 proof_bytes=1000 public_values_bytes=100 vkey=0x00 requests=1
RUN proof=16x16 label=patched-gpt2 cpus=all cpu_list=all cpus_allowed=64 cpu_quota=32.00 env=X=1
VERIFIED
DONE run patched-gpt2
== 2099-01-01T00:00:00Z run patched-gemma3: gemma3 16x16, the patched GPU server (sha256 bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb) --skip-smallest
CONTAINER proof=16x16 samples=10 mean_cpus=20.00 periods=100 throttled_periods=10 throttled_s=5.000
CPU proof=16x16 samples=10 mean_cpu_busy_percent=15.0 mean_gpu_server_cpu_percent=1500.0 mean_prove_cpu_percent=0.5
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=1 hints_bytes=1 cycles=not-counted gas=not-counted client_s=1.000 setup_s=15.000 prove_s=77.000 sp1_verify_s=0.100 peak_rss_bytes=1 gpu_server_peak_rss_bytes=2 proof_bytes=1000 public_values_bytes=100 vkey=0x00 requests=1
RUN proof=16x16 label=patched-gemma3 cpus=all cpu_list=all cpus_allowed=64 cpu_quota=32.00 env=X=1
STOPPED run patched-gemma3: the proof was made and not verified
== 2099-01-01T00:00:00Z run patched-8-gpt2: gpt2 16x16, the patched GPU server (sha256 bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb) --skip-smallest --env SP1_GPU_CORE_PINNED_BUFFERS=8
CONTAINER proof=16x16 samples=10 mean_cpus=20.00 periods=100 throttled_periods=10 throttled_s=5.000
CPU proof=16x16 samples=10 mean_cpu_busy_percent=15.0 mean_gpu_server_cpu_percent=1500.0 mean_prove_cpu_percent=0.5
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=1 hints_bytes=1 cycles=not-counted gas=not-counted client_s=1.000 setup_s=15.000 prove_s=95.000 sp1_verify_s=0.100 peak_rss_bytes=1 gpu_server_peak_rss_bytes=2 proof_bytes=1000 public_values_bytes=100 vkey=0x00 requests=1
RUN proof=16x16 label=patched-8-gpt2 cpus=all cpu_list=all cpus_allowed=64 cpu_quota=32.00 env=X=1
VERIFIED
DONE run patched-8-gpt2
== 2099-01-01T00:00:00Z run batch8-gpt2: gpt2 8x16x16, the patched GPU server (sha256 bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb) --skip-smallest
CONTAINER proof=8x16x16 samples=10 mean_cpus=20.00 periods=100 throttled_periods=10 throttled_s=5.000
CPU proof=8x16x16 samples=10 mean_cpu_busy_percent=15.0 mean_gpu_server_cpu_percent=1500.0 mean_prove_cpu_percent=0.5
RESULT prove prover=cuda kind=compressed mode=checked prompt=128 reply=128 weights_bytes=1 hints_bytes=1 cycles=not-counted gas=not-counted client_s=1.000 setup_s=15.000 prove_s=160.000 sp1_verify_s=0.100 peak_rss_bytes=1 gpu_server_peak_rss_bytes=2 proof_bytes=1000 public_values_bytes=100 vkey=0x00 requests=8
RUN proof=8x16x16 label=batch8-gpt2 cpus=all cpu_list=all cpus_allowed=64 cpu_quota=32.00 env=X=1
VERIFIED
DONE run batch8-gpt2
== 2099-01-01T00:00:00Z run full-gpt2: gpt2 512x512, the patched GPU server (sha256 bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb) --skip-smallest
CONTAINER proof=512x512 samples=10 mean_cpus=20.00 periods=100 throttled_periods=10 throttled_s=5.000
CPU proof=512x512 samples=10 mean_cpu_busy_percent=15.0 mean_gpu_server_cpu_percent=1500.0 mean_prove_cpu_percent=0.5
RUN proof=512x512 label=full-gpt2 cpus=all cpu_list=all cpus_allowed=64 cpu_quota=32.00 env=X=1
FAILED run full-gpt2
== 2099-01-01T00:00:00Z run full-gpt2-again: gpt2 512x512, the patched GPU server (sha256 bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb) --skip-smallest
CONTAINER proof=512x512 samples=10 mean_cpus=20.00 periods=100 throttled_periods=10 throttled_s=5.000
CPU proof=512x512 samples=10 mean_cpu_busy_percent=15.0 mean_gpu_server_cpu_percent=1500.0 mean_prove_cpu_percent=0.5
RESULT prove prover=cuda kind=compressed mode=checked prompt=512 reply=512 weights_bytes=1 hints_bytes=1 cycles=not-counted gas=not-counted client_s=1.000 setup_s=15.000 prove_s=1000.000 sp1_verify_s=0.100 peak_rss_bytes=1 gpu_server_peak_rss_bytes=2 proof_bytes=1000 public_values_bytes=100 vkey=0x00 requests=1
RUN proof=512x512 label=full-gpt2-again cpus=all cpu_list=all cpus_allowed=64 cpu_quota=32.00 env=X=1
VERIFIED
DONE run full-gpt2-again
```

The list of the proofs:

```
control-gpt2 gpt2 16x16 released work/zkvm-inference/out/m12/gpt2/gpu-16x16-20990101T000100Z.proof 1000 cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc
new-gpt2 gpt2 16x16 released work/zkvm-inference/out/m12/gpt2/gpu-16x16-20990101T000200Z.proof 1000 cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc
patched-gpt2 gpt2 16x16 patched work/zkvm-inference/out/m12/gpt2/gpu-16x16-20990101T000400Z.proof 1000 cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc
patched-gemma3 gemma3 16x16 patched work/zkvm-inference/out/m12/gemma3/gpu-16x16-20990101T000450Z.proof 1000 cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc
patched-8-gpt2 gpt2 16x16 patched work/zkvm-inference/out/m12/gpt2/gpu-16x16-20990101T000500Z.proof 1000 cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc
batch8-gpt2 gpt2 8x16x16 patched work/zkvm-inference/out/m12/gpt2/gpu-8x16x16-20990101T000600Z.proof 1000 cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc
full-gpt2-again gpt2 512x512 patched work/zkvm-inference/out/m12/gpt2/gpu-512x512-20990101T000800Z.proof 1000 cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc
```

### The shards

```
  gpu-16x16-20990101T000100Z: GPT-2 124M, made up: 20 shards over 1,000,000 units of the clock, one after the other without a gap
  gpu-16x16-20990101T000200Z: GPT-2 124M, made up: 10 shards over 1,000,000 units of the clock, one after the other without a gap
  gpu-16x16-20990101T000400Z: GPT-2 124M, made up: 10 shards over 1,000,000 units of the clock, one after the other without a gap
  gpu-16x16-20990101T000500Z: GPT-2 124M, made up: 10 shards over 1,000,000 units of the clock, one after the other without a gap
  gpu-8x16x16-20990101T000600Z: GPT-2 124M, made up: 16 shards over 1,000,000 units of the clock, one after the other without a gap
  gpu-512x512-20990101T000800Z: GPT-2 124M, made up: 100 shards over 1,000,000 units of the clock, one after the other without a gap
```

### The permits

```
  gpu-16x16-20990101T000100Z: 200.000 s from `Proving with mode` to `Destroying key`; 20 permits released in it, held 180.0 s in all (90.0 %), free 20.0 s
  gpu-16x16-20990101T000200Z: 100.000 s from `Proving with mode` to `Destroying key`; 20 permits released in it, held 95.0 s in all (95.0 %), free 5.0 s
  gpu-16x16-20990101T000400Z: 90.000 s from `Proving with mode` to `Destroying key`; 20 permits released in it, held 86.4 s in all (96.0 %), free 3.6 s
  gpu-16x16-20990101T000500Z: 95.000 s from `Proving with mode` to `Destroying key`; 20 permits released in it, held 91.2 s in all (96.0 %), free 3.8 s
  gpu-8x16x16-20990101T000600Z: 160.000 s from `Proving with mode` to `Destroying key`; 20 permits released in it, held 155.2 s in all (97.0 %), free 4.8 s
  gpu-512x512-20990101T000800Z: 1,000.000 s from `Proving with mode` to `Destroying key`; 20 permits released in it, held 980.0 s in all (98.0 %), free 20.0 s
```

### The serving run of GPT-2 124M on the same machine

```
VERSIONS python=3 vllm=0 torch=0 cuda=0
RESULT full-load n=512 max_num_seqs=256 run=1 requests=2048 reply_tokens=1048576 wall_s=20.480 reply_tokens_per_s=51200.0 gpu_s_per_reply=1.0000e-02
RESULT full-load n=512 max_num_seqs=256 run=2 requests=2048 reply_tokens=1048576 wall_s=20.480 reply_tokens_per_s=51200.0 gpu_s_per_reply=1.0000e-02
RESULT full-load n=512 max_num_seqs=256 run=3 requests=2048 reply_tokens=1048576 wall_s=20.480 reply_tokens_per_s=51200.0 gpu_s_per_reply=1.0000e-02
RESULT full-load n=512 max_num_seqs=1024 run=1 requests=2048 reply_tokens=1048576 wall_s=40.960 reply_tokens_per_s=25600.0 gpu_s_per_reply=2.0000e-02
RESULT full-load n=512 max_num_seqs=1024 run=2 requests=2048 reply_tokens=1048576 wall_s=40.960 reply_tokens_per_s=25600.0 gpu_s_per_reply=2.0000e-02
RESULT full-load n=512 max_num_seqs=1024 run=3 requests=2048 reply_tokens=1048576 wall_s=40.960 reply_tokens_per_s=25600.0 gpu_s_per_reply=2.0000e-02
```

### The serving run of Gemma 3 270M on the same machine

```
VERSIONS python=3 vllm=0 torch=0 cuda=0
RESULT full-load n=512 max_num_seqs=256 run=1 requests=2048 reply_tokens=1048576 wall_s=81.920 reply_tokens_per_s=12800.0 gpu_s_per_reply=4.0000e-02
RESULT full-load n=512 max_num_seqs=256 run=2 requests=2048 reply_tokens=1048576 wall_s=81.920 reply_tokens_per_s=12800.0 gpu_s_per_reply=4.0000e-02
RESULT full-load n=512 max_num_seqs=256 run=3 requests=2048 reply_tokens=1048576 wall_s=81.920 reply_tokens_per_s=12800.0 gpu_s_per_reply=4.0000e-02
```

### After the serving run

```
RESULT full-load n=512 max_num_seqs=256 run=1 requests=2048 reply_tokens=1048576 wall_s=2.048 reply_tokens_per_s=512000.0 gpu_s_per_reply=1.0000e-03
```
