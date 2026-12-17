# Record of milestone M36 on one L40S: the card's checks of the trees and the witness

**State, 16 Dec 2026: done, on one rented L40S, with one check cut short.** Milestone M36 moves the Merkle trees
(`CARD_TREES=card`) and GPT-2 124M's witness (`CARD_WITNESS=card`) of build B's prover from the machine's CPUs to the
card, the tensor proof and the guest program unchanged. This run was the first time the new code met a real card: the
compiler, the checks, then one request of 512 + 512 tokens proved both ways. The timing that counts is the H200's,
in [`M36-h200.md`](M36-h200.md).

GPU-hours: 1.387 of the cap of 3 set before the rentals (derived by `model/m36_h200.py` from the MACHINE lines). Two
machines were rented. The first was given back after 4 minutes with no work done, because the upload to it was too
slow. No rental provider is named here and no price is given (D-014).

No security claim is made for anything in this record. Times and bytes are **measured**; what is **derived** comes
from `model/m36_h200.py`. No multiple of serving cost is given for this card: nothing was served on it.

## What was found

| GPT-2 124M, request 0 of M35's session, 512 + 512 tokens, one L40S, one machine | Switches on | Switches off |
|---|---|---|
| The witness | 2.996 s | 9.646 s |
| The tensor proof | 22.983 s | 30.849 s |
| Of it, the trees | 0.723 s | 8.428 s |
| The witness and the tensor proof | 25.979 s | 40.495 s |

- **One proof**: both ways give the tensor proof of M35's request 0, byte for byte (SHA-256 `bd7bb068...d1d3`). One
  proof each way: no spread is known. SP1's step was not run here.
- **The compiler**: nvcc 12.9 built `cuda/card.cu` for both cards' architectures.
- **SP1's permutation on the card** equals SP1's own on 16,777,216 states and on the 8,388,607 node states of a tree of
  2^24 leaves.
- **The witness at 512 + 512 tokens**: 8,303 segments of cells and 102 outputs of products, each the CPUs'.
- **Whole proofs on the card: 4 of 5 tests finished.** GPT-2 124M at 16 + 16 tokens, and the synthetic models of
  GPT-2's, Gemma 3's and Llama 3's shapes, gave the CPU prover's proof in every way of the engine. The fifth, the
  proofs with `R`'s values read from the mapped weights file, was still running when the run was cut off at 23:56
  (UTC) to leave time for the timing. It did not fail, and it did not finish: it has passed on the laptop's build only.
  The first run of this check was stopped by hand after 1,446 s, with two of its tests passed, because its trees were
  cut into pieces so small that the calls took most of the time; the pieces of that test are larger on a card since.

## How it was run

- **The code** is commit `cc176ff` with the changes of milestone M36, not committed yet (the line CODE). It differs
  from the H200's in `scripts/m36-gpu.sh` only.
- **The run**: `bash m36-gpu.sh check`. After the cut, `tensor card-trees 24 24` and the two proofs were run by hand
  with the script's own commands, on the idle card and 15 CPUs.

## The machines

```text
MACHINE card="NVIDIA L40S" created=2026-12-16T22:35:01Z released=2026-12-16T22:38:49Z run=given-back-no-work
MACHINE card="NVIDIA L40S" created=2026-12-16T22:40:07Z released=2026-12-16T23:59:33Z run=l40s
GPU name="NVIDIA L40S" memory="49140 MiB" driver="620.70.06"
CPUS n=15 list=0,1,2,3,4,5,6,7,8,9,10,11,12,13,14 nproc=255 model="AMD EPYC 7713 64-Core Processor" memory_kib=1056579580
Cuda compilation tools, release 12.9, V12.9.86
NVCC card.cu sm_89 built in 105 s
NVCC card.cu sm_90 built in 110 s
CODE commit=cc176ff8f9d024508f1849c0fd0a8cddcad2a100 paths_changed_since=24 files=193 files_sha256=6ace8eb30f034793b4d932aa532bd6130e2ab4d0749b65d455a95193b05135df
```

## The card's checks

The lines `CHECK name=engine` with exit code 101 are the two runs that were cut short.

```text
test an_engine_refuses_another_permutation - should panic ... ok
test a_changed_constant_is_found ... ok
test the_tables_permutation_is_the_one_its_constants_give ... ok
test the_tables_trees_are_the_provers ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.48s
test every_part_is_the_cpus_on_gpt2_at_512_and_512 ... ignored, maps a file of 31 GB under out/ for the CPU's witness of a full request
test a_wrong_reply_is_the_cpus_to_refuse ... ok
the card's table: 16 + 16 tokens, 8303 segments and 102 outputs the CPU's, 0.5 s with the comparison
test every_part_is_the_cpus_on_gpt2_at_16_and_16 ... ok
the card's table: synth-a.bin, 4 + 4 tokens
the card's table: synth-a.bin, 3 + 1 tokens
the card's table: synth-b.bin, 8 + 8 tokens
the card's table: synth-b.bin, 1 + 1 tokens
the card's table: synth-b.bin, 12 + 4 tokens
test every_part_is_the_cpus_on_the_synthetic_models ... ok
test the_host_holds_what_it_reads_and_no_zeros_for_the_rest ... ok
test result: ok. 4 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 8.06s
the card's table: 512 + 512 tokens, 8303 segments and 102 outputs the CPU's, 15.2 s with the comparison
test every_part_is_the_cpus_on_gpt2_at_512_and_512 ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 4 filtered out; finished in 235.15s
test every_kind_of_gpt2_and_of_the_synthetic_models_gives_the_rusts_terms ... ok
test every_kind_of_gemma3_and_of_its_synthetic_models_gives_the_rusts_terms ... ok
test every_kind_of_llama3_and_of_its_synthetic_models_gives_the_rusts_terms ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test the_tables_passes_give_the_cpus_proof_on_the_synthetic_gemma3_models ... ok
test the_tables_passes_give_the_cpus_proof_on_gpt2_at_16_and_16 ... ok
test the_tables_passes_give_the_cpus_proof_on_gpt2_at_16_and_16 ... ok
test the_tables_passes_give_the_cpus_proof_on_the_synthetic_llama3_models ... ok
test the_tables_passes_give_the_cpus_proof_on_the_synthetic_gemma3_models ... ok
test the_tables_passes_give_the_cpus_proof_on_the_synthetic_models ... ok
CHECK name=trees exit=0 wall_s=125 passed=4
CHECK name=witness exit=0 wall_s=10 passed=4
CHECK name=witness-512 exit=0 wall_s=236 passed=1
CHECK name=relations exit=0 wall_s=0 passed=3
CHECK name=engine exit=101 wall_s=1446 passed=2
CHECK name=engine exit=101 wall_s=1606 passed=4
RESULT card_perm table=card states=16777216 equal=yes
RESULT card_tree table=card leaves=16777216 piece=22 equal=yes cpu_s=1.608 table_s=0.374 states_a_call=8 node_states=8388607 node_states_equal=yes
```

## Request 0 with the switches on

```text
RESULT card_witness T=1024 piece=28 part="the cells and the products' outputs, by the engine" seconds=1.600
RESULT card_witness T=1024 piece=28 part="the uses of the tables' rows" seconds=1.381
RESULT card_witness T=1024 piece=28 part="the table of exceptions" seconds=0.009
RESULT card_witness_by T=1024 piece=28 made_by=table refused=no
RESULT card_witness_part T=1024 piece=28 part="the embedding" seconds=0.002
RESULT card_witness_part T=1024 piece=28 part="block 0" seconds=0.100
RESULT card_witness_part T=1024 piece=28 part="block 1" seconds=0.098
RESULT card_witness_part T=1024 piece=28 part="block 2" seconds=0.095
RESULT card_witness_part T=1024 piece=28 part="block 3" seconds=0.104
RESULT card_witness_part T=1024 piece=28 part="block 4" seconds=0.098
RESULT card_witness_part T=1024 piece=28 part="block 5" seconds=0.099
RESULT card_witness_part T=1024 piece=28 part="block 6" seconds=0.099
RESULT card_witness_part T=1024 piece=28 part="block 7" seconds=0.099
RESULT card_witness_part T=1024 piece=28 part="block 8" seconds=0.099
RESULT card_witness_part T=1024 piece=28 part="block 9" seconds=0.097
RESULT card_witness_part T=1024 piece=28 part="block 10" seconds=0.097
RESULT card_witness_part T=1024 piece=28 part="block 11" seconds=0.108
RESULT card_witness_part T=1024 piece=28 part="the head" seconds=0.398
RESULT card_trees T=1024 piece=28 states_a_call=8 made_by=table leaves_a_piece=4194304
RESULT card_phase T=1024 piece=28 phase="commitment of the request" seconds=2.258
RESULT card_phase T=1024 piece=28 phase="the trees' leaves" seconds=0.693
RESULT card_phase T=1024 piece=28 phase="lookup arguments" seconds=5.048
RESULT card_phase T=1024 piece=28 phase="zero-checks" seconds=5.079
RESULT card_phase T=1024 piece=28 phase="products" seconds=4.763
RESULT card_phase T=1024 piece=28 phase="batching" seconds=3.460
RESULT card_phase T=1024 piece=28 phase="opening of the request" seconds=1.486
RESULT card_phase T=1024 piece=28 phase="opening of R" seconds=0.114
RESULT card_host T=1024 piece=28 part="witness: cells to the host" seconds=0.934
RESULT card_host T=1024 piece=28 part="witness: inputs to the card" seconds=0.455
RESULT card_host T=1024 piece=28 part="witness: inputs laid out" seconds=0.159
RESULT card_host T=1024 piece=28 part="witness: counts merged" seconds=0.051
RESULT card_host T=1024 piece=28 part="witness: cells to the card" seconds=0.000
RESULT card_host T=1024 piece=28 part="trees" seconds=0.723
RESULT card_host T=1024 piece=28 part="inputs laid out" seconds=0.054
RESULT card_host T=1024 piece=28 part="inputs to the card" seconds=0.017
RESULT card_host T=1024 piece=28 part="the sides" seconds=0.002
RESULT card_host T=1024 piece=28 part="zero-checks: inputs laid out" seconds=0.165
RESULT card_host T=1024 piece=28 part="zero-checks: inputs to the card" seconds=0.037
RESULT card_host T=1024 piece=28 part="columns to the card" seconds=0.924
RESULT card_host T=1024 piece=28 part="trees: the queries' paths" seconds=0.005
RESULT card_prove T=1024 P=512 R=512 piece=28 table=card lay=card profile=no recounted=0 card="NVIDIA L40S" card_memory_MB=50921 card_peak_MB=35273 threads=15 arguments=27 cut_sumchecks=1 R_values_s=1.008 witness_s=2.996 commit_R_s=17.698 proof_s=22.983 request_s=25.979 verify_native_s=0.207 proof_bytes=6295928 proof_sha256=bd7bb06823b95bab1538e05926d80c453602daec56ab2e8467a88313abccd1d3 peak_rss_MB=8396.3 R_from=made description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426 R_values=memory bufs_peak_MB=35273
RESULT card_claim T=1024 piece=28 accepted=yes reply_equal_request=yes reply_tokens=512 outputs_equal_crates_model=not_compared R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=7875463430adc3668399d2109dc5f119302d8f2896808d6842863a71cd6f1776 claim_bytes=4162 claim_sha256=c6dcf1076b5d701b544f47d1859c55841eca5ee8a817e3eb23d1de83bea90d1f
```

## Request 0 with the switches off

```text
RESULT card_witness T=1024 piece=28 part="the forward pass of crates/model" seconds=1.595
RESULT card_witness T=1024 piece=28 part="the cells and the products' outputs" seconds=4.462
RESULT card_witness T=1024 piece=28 part="the uses of the tables' rows" seconds=3.510
RESULT card_witness T=1024 piece=28 part="the table of exceptions" seconds=0.007
RESULT card_witness_by T=1024 piece=28 made_by=cpu refused=no
RESULT card_witness_part T=1024 piece=28 part="the embedding" seconds=0.089
RESULT card_witness_part T=1024 piece=28 part="block 0" seconds=3.788
RESULT card_witness_part T=1024 piece=28 part="block 1" seconds=3.802
RESULT card_witness_part T=1024 piece=28 part="block 2" seconds=3.799
RESULT card_witness_part T=1024 piece=28 part="block 3" seconds=3.745
RESULT card_witness_part T=1024 piece=28 part="block 4" seconds=3.786
RESULT card_witness_part T=1024 piece=28 part="block 5" seconds=3.793
RESULT card_witness_part T=1024 piece=28 part="block 6" seconds=3.795
RESULT card_witness_part T=1024 piece=28 part="block 7" seconds=3.797
RESULT card_witness_part T=1024 piece=28 part="block 8" seconds=3.791
RESULT card_witness_part T=1024 piece=28 part="block 9" seconds=3.801
RESULT card_witness_part T=1024 piece=28 part="block 10" seconds=3.784
RESULT card_witness_part T=1024 piece=28 part="block 11" seconds=3.804
RESULT card_witness_part T=1024 piece=28 part="the head" seconds=4.025
RESULT card_trees T=1024 piece=28 states_a_call=8 made_by=cpu leaves_a_piece=0
RESULT card_phase T=1024 piece=28 phase="commitment of the request" seconds=5.359
RESULT card_phase T=1024 piece=28 phase="the trees' leaves" seconds=0.659
RESULT card_phase T=1024 piece=28 phase="lookup arguments" seconds=5.051
RESULT card_phase T=1024 piece=28 phase="zero-checks" seconds=5.582
RESULT card_phase T=1024 piece=28 phase="products" seconds=4.439
RESULT card_phase T=1024 piece=28 phase="batching" seconds=3.311
RESULT card_phase T=1024 piece=28 phase="opening of the request" seconds=3.954
RESULT card_phase T=1024 piece=28 phase="opening of R" seconds=2.423
RESULT card_host T=1024 piece=28 part="witness: cells to the card" seconds=1.897
RESULT card_host T=1024 piece=28 part="witness: inputs to the card" seconds=0.707
RESULT card_host T=1024 piece=28 part="witness: inputs laid out" seconds=0.136
RESULT card_host T=1024 piece=28 part="witness: counts merged" seconds=0.056
RESULT card_host T=1024 piece=28 part="trees: what they are made of, to the host" seconds=2.100
RESULT card_host T=1024 piece=28 part="trees" seconds=6.328
RESULT card_host T=1024 piece=28 part="inputs laid out" seconds=0.042
RESULT card_host T=1024 piece=28 part="inputs to the card" seconds=0.016
RESULT card_host T=1024 piece=28 part="the sides" seconds=0.001
RESULT card_host T=1024 piece=28 part="zero-checks: inputs laid out" seconds=0.155
RESULT card_host T=1024 piece=28 part="zero-checks: inputs to the card" seconds=0.587
RESULT card_host T=1024 piece=28 part="columns to the card" seconds=0.755
RESULT card_prove T=1024 P=512 R=512 piece=28 table=card lay=card profile=no recounted=0 card="NVIDIA L40S" card_memory_MB=50921 card_peak_MB=33552 threads=15 arguments=27 cut_sumchecks=1 R_values_s=1.055 witness_s=9.646 commit_R_s=18.250 proof_s=30.849 request_s=40.495 verify_native_s=0.193 proof_bytes=6295928 proof_sha256=bd7bb06823b95bab1538e05926d80c453602daec56ab2e8467a88313abccd1d3 peak_rss_MB=38343.2 R_from=made description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426 R_values=memory bufs_peak_MB=33552
RESULT card_claim T=1024 piece=28 accepted=yes reply_equal_request=yes reply_tokens=512 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=7875463430adc3668399d2109dc5f119302d8f2896808d6842863a71cd6f1776 claim_bytes=4162 claim_sha256=c6dcf1076b5d701b544f47d1859c55841eca5ee8a817e3eb23d1de83bea90d1f
```

## The two proofs' files

```text
on rc=0 bd7bb06823b95bab1538e05926d80c453602daec56ab2e8467a88313abccd1d3
off rc=0 bd7bb06823b95bab1538e05926d80c453602daec56ab2e8467a88313abccd1d3
```
