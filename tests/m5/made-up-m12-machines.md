MADE UP FOR A TEST. Written by hand in the form of research/runs/M12-full-requests.md for tests/m5/test_m12_proofs.py.
No number in it is a measurement, and none may be quoted. It holds two machines; the labels of their runs are the same.

## Machine 2: made up, stopped after the control

### The runs

```
== 2099-01-01T00:00:00Z run control-gpt2: gpt2 16x16, the released GPU server (sha256 aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa) --skip-smallest
CONTAINER proof=16x16 samples=10 mean_cpus=20.00 periods=100 throttled_periods=10 throttled_s=5.000
CPU proof=16x16 samples=10 mean_cpu_busy_percent=15.0 mean_gpu_server_cpu_percent=1500.0 mean_prove_cpu_percent=0.5
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=1 hints_bytes=1 cycles=not-counted gas=not-counted client_s=1.000 setup_s=15.000 prove_s=300.000 sp1_verify_s=0.100 peak_rss_bytes=1 gpu_server_peak_rss_bytes=2 proof_bytes=1000 public_values_bytes=100 vkey=0x00 requests=1
RUN proof=16x16 label=control-gpt2 cpus=all cpu_list=all cpus_allowed=112 cpu_quota=50.00 env=X=1
VERIFIED
DONE run control-gpt2
GATE: the control of GPT-2 124M took 300.000 s; the gate is 250 s
```

```
control-gpt2 gpt2 16x16 released work/zkvm-inference/out/m12/gpt2/gpu-16x16-20990102T000100Z.proof 1100 2222222222222222222222222222222222222222222222222222222222222222
```

```
M12 ALL STOPPED: the control of GPT-2 124M took 300.000 s, more than the 250 s of the gate: nothing more is made on this machine (2099-01-02T00:10:00Z, 600 s)
```

### The shards

```
  gpu-16x16-20990102T000100Z: GPT-2 124M, made up: 20 shards over 1,000,000 units of the clock, one after the other without a gap
```

### The permits

```
  gpu-16x16-20990102T000100Z: 300.000 s from `Proving with mode` to `Destroying key`; 20 permits released in it, held 270.0 s in all (90.0 %), free 30.0 s
```

### The serving run of GPT-2 124M on the same machine

Machine 2 proved no full request. Its serving run must not be read for the proof of machine 3.

```
VERSIONS python=3 vllm=0 torch=0 cuda=0
RESULT full-load n=512 max_num_seqs=256 run=1 requests=2048 reply_tokens=1048576 wall_s=81.920 reply_tokens_per_s=12800.0 gpu_s_per_reply=4.0000e-02
RESULT full-load n=512 max_num_seqs=256 run=2 requests=2048 reply_tokens=1048576 wall_s=81.920 reply_tokens_per_s=12800.0 gpu_s_per_reply=4.0000e-02
RESULT full-load n=512 max_num_seqs=256 run=3 requests=2048 reply_tokens=1048576 wall_s=81.920 reply_tokens_per_s=12800.0 gpu_s_per_reply=4.0000e-02
```

## Machine 3: made up, the control and the full request

### The runs

```
== 2099-01-01T00:00:00Z run control-gpt2: gpt2 16x16, the released GPU server (sha256 aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa) --skip-smallest
CONTAINER proof=16x16 samples=10 mean_cpus=20.00 periods=100 throttled_periods=10 throttled_s=5.000
CPU proof=16x16 samples=10 mean_cpu_busy_percent=15.0 mean_gpu_server_cpu_percent=1500.0 mean_prove_cpu_percent=0.5
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=1 hints_bytes=1 cycles=not-counted gas=not-counted client_s=1.000 setup_s=15.000 prove_s=150.000 sp1_verify_s=0.100 peak_rss_bytes=1 gpu_server_peak_rss_bytes=2 proof_bytes=1000 public_values_bytes=100 vkey=0x00 requests=1
RUN proof=16x16 label=control-gpt2 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=40.00 env=X=1
VERIFIED
DONE run control-gpt2
== 2099-01-01T00:00:00Z run full-gpt2: gpt2 512x512, the released GPU server (sha256 aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa) --skip-smallest
CONTAINER proof=512x512 samples=10 mean_cpus=20.00 periods=100 throttled_periods=10 throttled_s=5.000
CPU proof=512x512 samples=10 mean_cpu_busy_percent=15.0 mean_gpu_server_cpu_percent=1500.0 mean_prove_cpu_percent=0.5
RESULT prove prover=cuda kind=compressed mode=checked prompt=512 reply=512 weights_bytes=1 hints_bytes=1 cycles=not-counted gas=not-counted client_s=1.000 setup_s=15.000 prove_s=800.000 sp1_verify_s=0.100 peak_rss_bytes=1 gpu_server_peak_rss_bytes=2 proof_bytes=1000 public_values_bytes=100 vkey=0x00 requests=1
RUN proof=512x512 label=full-gpt2 cpus=all cpu_list=all cpus_allowed=128 cpu_quota=40.00 env=X=1
VERIFIED
DONE run full-gpt2
```

```
control-gpt2 gpt2 16x16 released work/zkvm-inference/out/m12/gpt2/gpu-16x16-20990103T000100Z.proof 1300 3333333333333333333333333333333333333333333333333333333333333333
full-gpt2 gpt2 512x512 released work/zkvm-inference/out/m12/gpt2/gpu-512x512-20990103T000300Z.proof 2000 4444444444444444444444444444444444444444444444444444444444444444
```

```
M12 ALL DONE: 3 runs ended with a verified proof (2099-01-03T01:00:00Z, 3600 s)
```

### The shards

```
  gpu-16x16-20990103T000100Z: GPT-2 124M, made up: 20 shards over 1,000,000 units of the clock, one after the other without a gap
  gpu-512x512-20990103T000300Z: GPT-2 124M, made up: 90 shards over 1,000,000 units of the clock, one after the other without a gap
```

### The permits

```
  gpu-16x16-20990103T000100Z: 150.000 s from `Proving with mode` to `Destroying key`; 20 permits released in it, held 135.0 s in all (90.0 %), free 15.0 s
  gpu-512x512-20990103T000300Z: 800.000 s from `Proving with mode` to `Destroying key`; 20 permits released in it, held 720.0 s in all (90.0 %), free 80.0 s
```

### The serving run of GPT-2 124M on the same machine

```
VERSIONS python=3 vllm=0 torch=0 cuda=0
RESULT full-load n=512 max_num_seqs=256 run=1 requests=2048 reply_tokens=1048576 wall_s=40.960 reply_tokens_per_s=25600.0 gpu_s_per_reply=2.0000e-02
RESULT full-load n=512 max_num_seqs=256 run=2 requests=2048 reply_tokens=1048576 wall_s=40.960 reply_tokens_per_s=25600.0 gpu_s_per_reply=2.0000e-02
RESULT full-load n=512 max_num_seqs=256 run=3 requests=2048 reply_tokens=1048576 wall_s=40.960 reply_tokens_per_s=25600.0 gpu_s_per_reply=2.0000e-02
```
