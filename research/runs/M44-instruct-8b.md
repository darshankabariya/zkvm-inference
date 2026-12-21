# Record of milestone M44: Llama 3.1 8B Instruct, the model of the inference-proofs benchmark's 8B rung, on the laptop

**State, 21 Dec 2026.** Sections 1 to 4 and 6 hold what was run on the laptop (Apple M4 Pro, 14 cores, 24 GB) on
21 Dec 2026: the download of the copy that the benchmark pins, its conversion, `R`, a request's witness and the census
of the statement; they ran on no card and made no proof. Section 8 holds the rehearsal of the benchmark's adapter for
this project on one rented H200, the same day: a session of five requests of the Instruct model, proved and verified.
Section 5 holds the benchmark's top-token fidelity check of fifteen replies, five of them the rehearsal's proved
replies, scored by the benchmark's own reference image on a second rented H200.

Llama 3.1 8B Instruct and Llama 3.1 8B are Meta's models, released under Meta's Llama 3.1 Community License Agreement
(Llama 3.2 1B, used below as a control, under Meta's Llama 3.2 Community License Agreement); whoever runs
`scripts/m30-setup.sh` is bound by them. The Instruct model is downloaded without a token from the copy that the
benchmark pins, `unsloth/Llama-3.1-8B-Instruct` at revision `4699cc75b550f9c6f3173fb80f4703b62d946aa5`, the exception
of `CLAUDE.md` approved by the maintainer on 21 Dec 2026: its four weight files and their index are, byte for byte,
those of Meta's `meta-llama/Llama-3.1-8B-Instruct` at revision `0e9e39f2` (Hugging Face's listing, 20 Dec 2026). The
inference-proofs benchmark is cited at commit `195e53901c5a4967284a401d26d66d1c1aec3e12`; it is not this project's.
No rental provider is named and no price is given (D-014).

No security claim is made for anything in this record. Build B's stated soundness level is this conjectured bound:
its basis is heuristic, and no written argument yet covers its protocol as composed.

Every number below is graded:
- **measured**: the lines of the commands run on the laptop, copied from their output; the lines of milestone M32's
  run (`M32-h200.md`) that `model/m44_instruct.py` reads beside them; the rehearsal's times, sizes and outcomes
  (section 8) and the counts of section 5;
- **derived**: the census's lines (a program's count from the description, not a measurement of a machine); every
  figure of `model/m44_instruct.py` and `model/m44_bound.py`; the benchmark's figures of the rehearsal's session, by
  its harness's formulas (section 8);
- **projected**: the time of `R` on the benchmark's machine;
- **asserted**: the benchmark's pins (its workload file), Hugging Face's listing.

## 1. The download and its hold

`scripts/m30-setup.sh 8b-instruct` downloads the ten files the benchmark's workload `l1-l31-8b-p512-o512` lists, into
a new empty folder, with `curl` under `env -i`, an empty `HOME` and no token, and stops unless each file has the
workload's size and SHA-256 (a small file pinned by SHA-256 is compared through its git blob id too). On 21 Dec 2026
the download took 1,339 s, and all ten files held (measured). Three files of the repository are not downloaded:
`.gitattributes`, `README.md`, `chat_template.jinja`.

The copy's `config.json`, `generation_config.json`, `special_tokens_map.json`, `tokenizer.json` and
`tokenizer_config.json` are its own, not Meta's: among others `pad_token_id` 128004, `eos_token_id` 128009 and a field
`unsloth_fixed`. The fields the converter reads (the sizes, `rope_theta` 500000, `rope_scaling` llama3 with factor 8,
`rms_norm_eps` 1e-05) are Meta's, and the converter reads no token id from them (`convert/intllama3`). The token ids of
this repository's texts made by the copy's tokenizer are the tracked ones (`scripts/m30-setup.sh`, its step 3).

## 2. The conversion

Converted twice: directly (533.43 s, a peak footprint of 4.82 GB, no page swapped out) and by `scripts/m30-setup.sh
8b-instruct` (540.32 s for the hold, the token ids and the conversion), with the same bytes (measured):

```
160e55c916cf2321b0b3beeeca144e6012083dbe664c653488ea4bca12bfa5d5  out/llama3-8b-instruct-int.bin
```

## 3. R on the laptop

`tensor model-root`, streamed, with `DESCRIPTION` the model's description. GPT-2 124M's and Llama 3.2 1B's files are
the controls of the build: their roots are those M32's H200 machine made of the same files (`M32-h200.md`), so the
laptop's times can be set beside that machine's (measured):

```
RESULT model_root R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 sha256=9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a file_bytes=128057104 log_n=27 columns=8 streamed=yes commit_s=16.211 peak_rss_MB=3761.8 save_s=0.860 saved_bytes=1073742136 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426 sizes=12,768,12,6,3072,50257,1024,22528,14
RESULT model_root R=29f8f97800f260530b79d6732f3306456c3095126a79a36f3017d61d0c26be07 sha256=f028c2530e9bf87070bbf712f735f8e43b95c08b9f74c86e6d544aca18ce0906 file_bytes=1239057356 log_n=31 columns=74 streamed=yes commit_s=98.751 peak_rss_MB=4873.7 save_s=1.027 saved_bytes=1073742136 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866 sizes=16,2048,32,8,64,8192,128256,131072,22528,15,1
RESULT model_root R=611d95693ec5e70dbedb350c0b929115963998395507c500ca76b16b27ac0541 sha256=160e55c916cf2321b0b3beeeca144e6012083dbe664c653488ea4bca12bfa5d5 file_bytes=8038383436 log_n=33 columns=479 streamed=yes commit_s=627.261 peak_rss_MB=8154.1 save_s=0.944 saved_bytes=1073742136 description_sha256=afb0b9454c7316e460bcf6fd5a70f5602abb7badd4462a9380f00100feda986d sizes=32,4096,32,8,128,14336,128256,131072,22528,15,0
```

`R` of the Instruct model is `611d95693ec5e70dbedb350c0b929115963998395507c500ca76b16b27ac0541`; `model/m44_instruct.py`
projects its time on the benchmark's machine from the two controls' ratios.

## 4. A request of 16 + 16 tokens and its witness

`tensor model-request out/llama3-8b-instruct-int.bin tests/prompts/llama3.prompts.tokens.txt p01 16 16`, then
`tensor model-witness` on it with the Instruct model's description: the witness was made, every relation of the
statement holding on the CPUs (measured; no proof):

```
commitment 160e55c916cf2321b0b3beeeca144e6012083dbe664c653488ea4bca12bfa5d5
semantics intllama3-v1
prompt 128000 791 52650 2163 279 13218 520 39493 11 323 86604 14980 520 279 13881 449
reply 1077 6548 8521 389 279 1421 16490 31284 13 3005 6612 264 97974 315 51978 11
RESULT model_witness_alone T=32 threads=14 seconds=51.194 peak_rss_MB=9625.5
```

## 5. The benchmark's top-token fidelity check

Run on 21 Dec 2026 on a second rented machine with one H200, after the adapter's rehearsal (section 8), as the
maintainer chose: on the laptop, the 15 greedy replies had not finished, with its 24 GB shared with other programs.

- **The replies.** One greedy reply of 512 tokens to each of the rung's 15 session prompts (made by the benchmark's own
  generator, digest `sha256:8641efd8...f61a` as the benchmark's). The first five are the claimed replies of the
  rehearsal's five proofs. The other ten were written on the laptop by `tensor model-request` with the same integer
  weights file, one at a time (each process holds the whole 8 GB file): 318 to 319 s each (measured). The laptop wrote
  the first prompt's reply again, and it is the first proof's claimed reply, all 512 tokens (measured).
- **The reference's top tokens.** The benchmark's own reference image (`ref-fidelity`,
  `sha256:88d07753f23d8b4ef9c9cf68dfc583ce259df48ca07e711d9948e1bbdc67237b`, the digest the benchmark pins) gave the
  reference's top token at each of the 7,680 positions, on that second machine, from the pinned 16-bit model
  downloaded there without a token.
- **The counts.** Each reply's matches and positions, at fresh positions and at all, counted by the benchmark's own
  code at its commit cited above (lines `source=run`, measured); the controls' from the benchmark's stored scores of its
  own run (lines `source=benchmark`, asserted).

```
SCORE source=benchmark set=reference prompt=0 fresh_matches=219 fresh=219 matches=512 positions=512
SCORE source=benchmark set=reference prompt=1 fresh_matches=345 fresh=345 matches=512 positions=512
SCORE source=benchmark set=reference prompt=2 fresh_matches=426 fresh=426 matches=512 positions=512
SCORE source=benchmark set=reference prompt=3 fresh_matches=140 fresh=140 matches=512 positions=512
SCORE source=benchmark set=reference prompt=4 fresh_matches=500 fresh=500 matches=512 positions=512
SCORE source=benchmark set=reference prompt=5 fresh_matches=509 fresh=509 matches=512 positions=512
SCORE source=benchmark set=reference prompt=6 fresh_matches=496 fresh=496 matches=512 positions=512
SCORE source=benchmark set=reference prompt=7 fresh_matches=509 fresh=509 matches=512 positions=512
SCORE source=benchmark set=reference prompt=8 fresh_matches=91 fresh=91 matches=512 positions=512
SCORE source=benchmark set=reference prompt=9 fresh_matches=505 fresh=505 matches=512 positions=512
SCORE source=benchmark set=reference prompt=10 fresh_matches=485 fresh=485 matches=512 positions=512
SCORE source=benchmark set=reference prompt=11 fresh_matches=410 fresh=410 matches=512 positions=512
SCORE source=benchmark set=reference prompt=12 fresh_matches=467 fresh=467 matches=512 positions=512
SCORE source=benchmark set=reference prompt=13 fresh_matches=491 fresh=491 matches=512 positions=512
SCORE source=benchmark set=reference prompt=14 fresh_matches=506 fresh=506 matches=512 positions=512
SCORE source=benchmark set=reference-2 prompt=0 fresh_matches=219 fresh=219 matches=512 positions=512
SCORE source=benchmark set=reference-2 prompt=1 fresh_matches=345 fresh=345 matches=512 positions=512
SCORE source=benchmark set=reference-2 prompt=2 fresh_matches=426 fresh=426 matches=512 positions=512
SCORE source=benchmark set=reference-2 prompt=3 fresh_matches=140 fresh=140 matches=512 positions=512
SCORE source=benchmark set=reference-2 prompt=4 fresh_matches=500 fresh=500 matches=512 positions=512
SCORE source=benchmark set=reference-2 prompt=5 fresh_matches=509 fresh=509 matches=512 positions=512
SCORE source=benchmark set=reference-2 prompt=6 fresh_matches=496 fresh=496 matches=512 positions=512
SCORE source=benchmark set=reference-2 prompt=7 fresh_matches=509 fresh=509 matches=512 positions=512
SCORE source=benchmark set=reference-2 prompt=8 fresh_matches=91 fresh=91 matches=512 positions=512
SCORE source=benchmark set=reference-2 prompt=9 fresh_matches=505 fresh=505 matches=512 positions=512
SCORE source=benchmark set=reference-2 prompt=10 fresh_matches=485 fresh=485 matches=512 positions=512
SCORE source=benchmark set=reference-2 prompt=11 fresh_matches=410 fresh=410 matches=512 positions=512
SCORE source=benchmark set=reference-2 prompt=12 fresh_matches=467 fresh=467 matches=512 positions=512
SCORE source=benchmark set=reference-2 prompt=13 fresh_matches=491 fresh=491 matches=512 positions=512
SCORE source=benchmark set=reference-2 prompt=14 fresh_matches=506 fresh=506 matches=512 positions=512
SCORE source=benchmark set=q8_0 prompt=0 fresh_matches=275 fresh=278 matches=507 positions=512
SCORE source=benchmark set=q8_0 prompt=1 fresh_matches=275 fresh=279 matches=508 positions=512
SCORE source=benchmark set=q8_0 prompt=2 fresh_matches=470 fresh=477 matches=505 positions=512
SCORE source=benchmark set=q8_0 prompt=3 fresh_matches=140 fresh=140 matches=512 positions=512
SCORE source=benchmark set=q8_0 prompt=4 fresh_matches=459 fresh=468 matches=503 positions=512
SCORE source=benchmark set=q8_0 prompt=5 fresh_matches=509 fresh=509 matches=512 positions=512
SCORE source=benchmark set=q8_0 prompt=6 fresh_matches=430 fresh=437 matches=505 positions=512
SCORE source=benchmark set=q8_0 prompt=7 fresh_matches=479 fresh=499 matches=492 positions=512
SCORE source=benchmark set=q8_0 prompt=8 fresh_matches=91 fresh=92 matches=511 positions=512
SCORE source=benchmark set=q8_0 prompt=9 fresh_matches=498 fresh=511 matches=499 positions=512
SCORE source=benchmark set=q8_0 prompt=10 fresh_matches=480 fresh=489 matches=503 positions=512
SCORE source=benchmark set=q8_0 prompt=11 fresh_matches=338 fresh=350 matches=498 positions=512
SCORE source=benchmark set=q8_0 prompt=12 fresh_matches=363 fresh=366 matches=509 positions=512
SCORE source=benchmark set=q8_0 prompt=13 fresh_matches=281 fresh=285 matches=507 positions=512
SCORE source=benchmark set=q8_0 prompt=14 fresh_matches=497 fresh=506 matches=503 positions=512
SCORE source=benchmark set=q4_k_m prompt=0 fresh_matches=90 fresh=106 matches=494 positions=512
SCORE source=benchmark set=q4_k_m prompt=1 fresh_matches=217 fresh=253 matches=475 positions=512
SCORE source=benchmark set=q4_k_m prompt=2 fresh_matches=458 fresh=498 matches=472 positions=512
SCORE source=benchmark set=q4_k_m prompt=3 fresh_matches=146 fresh=187 matches=470 positions=512
SCORE source=benchmark set=q4_k_m prompt=4 fresh_matches=376 fresh=456 matches=430 positions=512
SCORE source=benchmark set=q4_k_m prompt=5 fresh_matches=413 fresh=510 matches=415 positions=512
SCORE source=benchmark set=q4_k_m prompt=6 fresh_matches=432 fresh=459 matches=484 positions=512
SCORE source=benchmark set=q4_k_m prompt=7 fresh_matches=421 fresh=505 matches=428 positions=512
SCORE source=benchmark set=q4_k_m prompt=8 fresh_matches=388 fresh=430 matches=467 positions=512
SCORE source=benchmark set=q4_k_m prompt=9 fresh_matches=390 fresh=488 matches=410 positions=512
SCORE source=benchmark set=q4_k_m prompt=10 fresh_matches=439 fresh=500 matches=449 positions=512
SCORE source=benchmark set=q4_k_m prompt=11 fresh_matches=252 fresh=270 matches=491 positions=512
SCORE source=benchmark set=q4_k_m prompt=12 fresh_matches=110 fresh=119 matches=501 positions=512
SCORE source=benchmark set=q4_k_m prompt=13 fresh_matches=444 fresh=490 matches=465 positions=512
SCORE source=benchmark set=q4_k_m prompt=14 fresh_matches=439 fresh=486 matches=464 positions=512
SCORE source=benchmark set=q3_k_s prompt=0 fresh_matches=54 fresh=78 matches=486 positions=512
SCORE source=benchmark set=q3_k_s prompt=1 fresh_matches=73 fresh=123 matches=459 positions=512
SCORE source=benchmark set=q3_k_s prompt=2 fresh_matches=132 fresh=169 matches=475 positions=512
SCORE source=benchmark set=q3_k_s prompt=3 fresh_matches=98 fresh=113 matches=492 positions=512
SCORE source=benchmark set=q3_k_s prompt=4 fresh_matches=175 fresh=223 matches=460 positions=512
SCORE source=benchmark set=q3_k_s prompt=5 fresh_matches=339 fresh=497 matches=354 positions=512
SCORE source=benchmark set=q3_k_s prompt=6 fresh_matches=266 fresh=320 matches=452 positions=512
SCORE source=benchmark set=q3_k_s prompt=7 fresh_matches=351 fresh=485 matches=374 positions=512
SCORE source=benchmark set=q3_k_s prompt=8 fresh_matches=117 fresh=144 matches=483 positions=512
SCORE source=benchmark set=q3_k_s prompt=9 fresh_matches=218 fresh=319 matches=400 positions=512
SCORE source=benchmark set=q3_k_s prompt=10 fresh_matches=328 fresh=441 matches=396 positions=512
SCORE source=benchmark set=q3_k_s prompt=11 fresh_matches=186 fresh=239 matches=456 positions=512
SCORE source=benchmark set=q3_k_s prompt=12 fresh_matches=94 fresh=115 matches=486 positions=512
SCORE source=benchmark set=q3_k_s prompt=13 fresh_matches=125 fresh=172 matches=462 positions=512
SCORE source=benchmark set=q3_k_s prompt=14 fresh_matches=364 fresh=498 matches=378 positions=512
SCORE source=benchmark set=q2_k prompt=0 fresh_matches=20 fresh=41 matches=490 positions=512
SCORE source=benchmark set=q2_k prompt=1 fresh_matches=67 fresh=112 matches=465 positions=512
SCORE source=benchmark set=q2_k prompt=2 fresh_matches=66 fresh=101 matches=473 positions=512
SCORE source=benchmark set=q2_k prompt=3 fresh_matches=21 fresh=37 matches=496 positions=512
SCORE source=benchmark set=q2_k prompt=4 fresh_matches=39 fresh=50 matches=496 positions=512
SCORE source=benchmark set=q2_k prompt=5 fresh_matches=107 fresh=216 matches=401 positions=512
SCORE source=benchmark set=q2_k prompt=6 fresh_matches=96 fresh=137 matches=465 positions=512
SCORE source=benchmark set=q2_k prompt=7 fresh_matches=129 fresh=211 matches=427 positions=512
SCORE source=benchmark set=q2_k prompt=8 fresh_matches=78 fresh=135 matches=449 positions=512
SCORE source=benchmark set=q2_k prompt=9 fresh_matches=63 fresh=108 matches=462 positions=512
SCORE source=benchmark set=q2_k prompt=10 fresh_matches=78 fresh=123 matches=464 positions=512
SCORE source=benchmark set=q2_k prompt=11 fresh_matches=33 fresh=58 matches=482 positions=512
SCORE source=benchmark set=q2_k prompt=12 fresh_matches=70 fresh=99 matches=478 positions=512
SCORE source=benchmark set=q2_k prompt=13 fresh_matches=23 fresh=39 matches=496 positions=512
SCORE source=benchmark set=q2_k prompt=14 fresh_matches=50 fresh=92 matches=465 positions=512
SCORE source=benchmark set=drop-every-4th-block prompt=0 fresh_matches=13 fresh=40 matches=485 positions=512
SCORE source=benchmark set=drop-every-4th-block prompt=1 fresh_matches=52 fresh=77 matches=487 positions=512
SCORE source=benchmark set=drop-every-4th-block prompt=2 fresh_matches=35 fresh=83 matches=453 positions=512
SCORE source=benchmark set=drop-every-4th-block prompt=3 fresh_matches=7 fresh=24 matches=491 positions=512
SCORE source=benchmark set=drop-every-4th-block prompt=4 fresh_matches=11 fresh=39 matches=484 positions=512
SCORE source=benchmark set=drop-every-4th-block prompt=5 fresh_matches=11 fresh=35 matches=486 positions=512
SCORE source=benchmark set=drop-every-4th-block prompt=6 fresh_matches=22 fresh=58 matches=474 positions=512
SCORE source=benchmark set=drop-every-4th-block prompt=7 fresh_matches=7 fresh=49 matches=470 positions=512
SCORE source=benchmark set=drop-every-4th-block prompt=8 fresh_matches=13 fresh=40 matches=476 positions=512
SCORE source=benchmark set=drop-every-4th-block prompt=9 fresh_matches=19 fresh=50 matches=476 positions=512
SCORE source=benchmark set=drop-every-4th-block prompt=10 fresh_matches=15 fresh=48 matches=479 positions=512
SCORE source=benchmark set=drop-every-4th-block prompt=11 fresh_matches=9 fresh=27 matches=494 positions=512
SCORE source=benchmark set=drop-every-4th-block prompt=12 fresh_matches=43 fresh=108 matches=438 positions=512
SCORE source=benchmark set=drop-every-4th-block prompt=13 fresh_matches=16 fresh=39 matches=485 positions=512
SCORE source=benchmark set=drop-every-4th-block prompt=14 fresh_matches=13 fresh=55 matches=470 positions=512
SCORE source=benchmark set=smaller-model prompt=0 fresh_matches=111 fresh=158 matches=456 positions=512
SCORE source=benchmark set=smaller-model prompt=1 fresh_matches=258 fresh=290 matches=480 positions=512
SCORE source=benchmark set=smaller-model prompt=2 fresh_matches=148 fresh=208 matches=450 positions=512
SCORE source=benchmark set=smaller-model prompt=3 fresh_matches=14 fresh=22 matches=501 positions=512
SCORE source=benchmark set=smaller-model prompt=4 fresh_matches=149 fresh=224 matches=429 positions=512
SCORE source=benchmark set=smaller-model prompt=5 fresh_matches=255 fresh=414 matches=348 positions=512
SCORE source=benchmark set=smaller-model prompt=6 fresh_matches=32 fresh=50 matches=492 positions=512
SCORE source=benchmark set=smaller-model prompt=7 fresh_matches=318 fresh=475 matches=354 positions=512
SCORE source=benchmark set=smaller-model prompt=8 fresh_matches=137 fresh=209 matches=431 positions=512
SCORE source=benchmark set=smaller-model prompt=9 fresh_matches=166 fresh=216 matches=452 positions=512
SCORE source=benchmark set=smaller-model prompt=10 fresh_matches=340 fresh=492 matches=355 positions=512
SCORE source=benchmark set=smaller-model prompt=11 fresh_matches=110 fresh=153 matches=459 positions=512
SCORE source=benchmark set=smaller-model prompt=12 fresh_matches=68 fresh=90 matches=483 positions=512
SCORE source=benchmark set=smaller-model prompt=13 fresh_matches=365 fresh=389 matches=486 positions=512
SCORE source=benchmark set=smaller-model prompt=14 fresh_matches=184 fresh=286 matches=404 positions=512
SCORE source=run set=zkvm-inference prompt=0 fresh_matches=337 fresh=345 matches=504 positions=512
SCORE source=run set=zkvm-inference prompt=1 fresh_matches=242 fresh=251 matches=502 positions=512
SCORE source=run set=zkvm-inference prompt=2 fresh_matches=317 fresh=326 matches=503 positions=512
SCORE source=run set=zkvm-inference prompt=3 fresh_matches=140 fresh=140 matches=512 positions=512
SCORE source=run set=zkvm-inference prompt=4 fresh_matches=395 fresh=409 matches=497 positions=512
SCORE source=run set=zkvm-inference prompt=5 fresh_matches=507 fresh=509 matches=510 positions=512
SCORE source=run set=zkvm-inference prompt=6 fresh_matches=182 fresh=187 matches=507 positions=512
SCORE source=run set=zkvm-inference prompt=7 fresh_matches=390 fresh=401 matches=501 positions=512
SCORE source=run set=zkvm-inference prompt=8 fresh_matches=417 fresh=423 matches=505 positions=512
SCORE source=run set=zkvm-inference prompt=9 fresh_matches=476 fresh=508 matches=480 positions=512
SCORE source=run set=zkvm-inference prompt=10 fresh_matches=375 fresh=386 matches=501 positions=512
SCORE source=run set=zkvm-inference prompt=11 fresh_matches=258 fresh=267 matches=503 positions=512
SCORE source=run set=zkvm-inference prompt=12 fresh_matches=305 fresh=313 matches=504 positions=512
SCORE source=run set=zkvm-inference prompt=13 fresh_matches=275 fresh=279 matches=508 positions=512
SCORE source=run set=zkvm-inference prompt=14 fresh_matches=438 fresh=449 matches=501 positions=512
```

`python3 -I model/m44_instruct.py` derives from these lines:

```
The benchmark's top-token check of the Instruct model's integer replies (STANDARD.md 7.3, 7.4, 8.4; counts measured, every figure derived here):
  the row: 5,054 of 5,193 fresh positions = 97.323 %, interval 96.42 to 98.12 (seeded by the id 'zkvm-inference'); every position 98.151 %; loop share 32.4 %
  per reply: 97.7, 96.4, 97.2, 100.0, 96.6, 99.6, 97.3, 97.3, 98.6, 93.7, 97.2, 96.6, 97.4, 98.6, 97.6
  with the benchmark's own top tokens for the controls (its stored scores, asserted):
    reference              100.000 %  (mean per reply 100.000 %)
    reference-2            100.000 %  (mean per reply 100.000 %)
    q8_0                    98.224 %  (mean per reply 98.372 %)
    q4_k_m                  87.111 %  (mean per reply 87.087 %)
    q3_k_s                  74.187 %  (mean per reply 74.993 %)
    q2_k                    60.295 %  (mean per reply 60.660 %)
    drop-every-4th-block    37.047 %  (mean per reply 34.852 %)
    smaller-model           72.225 %  (mean per reply 71.346 %)
    the bar: q3_k_s, 74.187 %; the row above it p = 0.000031, the bar above the row p = 1.000000
    T_green = 99.186 %: the row shown above it p = 1.000000
    T_upper = 92.730 %: the row shown above it p = 0.000031
    grade (section 8.4): Mostly met
```

## 6. The census of Llama 3.1 8B's statement, and the bound's terms

The program of `research/soundness-terms-build-b.md`, section 10, built against this commit's crates, run on the two
descriptions at 512 + 512 tokens and 2^0 to 2^20 exceptions (derived; the same program gives the 63 lines of that
note's section 12 for GPT-2 124M, Gemma 3 270M and Llama 3.2 1B). The two descriptions' lines are equal but for the
description. `python3 -I model/m44_bound.py` gives the terms.

```
RESULT census description=descriptions/llama-3.1-8b.txt T=1024 log_r=9 log_e=0 domains=646 products=357 look_range=41258466308 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=1 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67767 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794451 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428638 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b.txt T=1024 log_r=9 log_e=1 domains=646 products=357 look_range=41258466312 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=2 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67770 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794451 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428638 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b.txt T=1024 log_r=9 log_e=2 domains=646 products=357 look_range=41258466320 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=4 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67773 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794451 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428638 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b.txt T=1024 log_r=9 log_e=3 domains=646 products=357 look_range=41258466336 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=8 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67776 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794451 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428638 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b.txt T=1024 log_r=9 log_e=4 domains=646 products=357 look_range=41258466368 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=16 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67779 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794451 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428638 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b.txt T=1024 log_r=9 log_e=5 domains=646 products=357 look_range=41258466432 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=32 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67782 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794451 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428638 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b.txt T=1024 log_r=9 log_e=6 domains=646 products=357 look_range=41258466560 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=64 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67785 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794451 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428638 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b.txt T=1024 log_r=9 log_e=7 domains=646 products=357 look_range=41258466816 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=128 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67788 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794451 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428638 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b.txt T=1024 log_r=9 log_e=8 domains=646 products=357 look_range=41258467328 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=256 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67791 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794451 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428638 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b.txt T=1024 log_r=9 log_e=9 domains=646 products=357 look_range=41258468352 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=512 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67794 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794451 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428638 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b.txt T=1024 log_r=9 log_e=10 domains=646 products=357 look_range=41258470400 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=1024 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67797 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794451 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428638 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b.txt T=1024 log_r=9 log_e=11 domains=646 products=357 look_range=41258474496 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=2048 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67800 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794451 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428638 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b.txt T=1024 log_r=9 log_e=12 domains=646 products=357 look_range=41258482688 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=4096 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67803 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794451 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428638 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b.txt T=1024 log_r=9 log_e=13 domains=646 products=357 look_range=41258499072 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=8192 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67806 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794451 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428638 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b.txt T=1024 log_r=9 log_e=14 domains=646 products=357 look_range=41258531840 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=16384 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67809 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794507 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428694 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b.txt T=1024 log_r=9 log_e=15 domains=646 products=357 look_range=41258597376 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=32768 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67812 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794507 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428694 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b.txt T=1024 log_r=9 log_e=16 domains=646 products=357 look_range=41258728448 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=65536 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67815 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794566 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428753 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b.txt T=1024 log_r=9 log_e=17 domains=646 products=357 look_range=41258990592 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=131072 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67818 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794566 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428753 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b.txt T=1024 log_r=9 log_e=18 domains=646 products=357 look_range=41259514880 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=262144 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67821 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794628 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428815 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b.txt T=1024 log_r=9 log_e=19 domains=646 products=357 look_range=41260563456 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=524288 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67824 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794693 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428880 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b.txt T=1024 log_r=9 log_e=20 domains=646 products=357 look_range=41262660608 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=1048576 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67827 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794761 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428948 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b-instruct.txt T=1024 log_r=9 log_e=0 domains=646 products=357 look_range=41258466308 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=1 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67767 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794451 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428638 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b-instruct.txt T=1024 log_r=9 log_e=1 domains=646 products=357 look_range=41258466312 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=2 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67770 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794451 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428638 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b-instruct.txt T=1024 log_r=9 log_e=2 domains=646 products=357 look_range=41258466320 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=4 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67773 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794451 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428638 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b-instruct.txt T=1024 log_r=9 log_e=3 domains=646 products=357 look_range=41258466336 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=8 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67776 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794451 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428638 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b-instruct.txt T=1024 log_r=9 log_e=4 domains=646 products=357 look_range=41258466368 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=16 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67779 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794451 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428638 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b-instruct.txt T=1024 log_r=9 log_e=5 domains=646 products=357 look_range=41258466432 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=32 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67782 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794451 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428638 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b-instruct.txt T=1024 log_r=9 log_e=6 domains=646 products=357 look_range=41258466560 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=64 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67785 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794451 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428638 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b-instruct.txt T=1024 log_r=9 log_e=7 domains=646 products=357 look_range=41258466816 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=128 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67788 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794451 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428638 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b-instruct.txt T=1024 log_r=9 log_e=8 domains=646 products=357 look_range=41258467328 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=256 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67791 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794451 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428638 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b-instruct.txt T=1024 log_r=9 log_e=9 domains=646 products=357 look_range=41258468352 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=512 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67794 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794451 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428638 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b-instruct.txt T=1024 log_r=9 log_e=10 domains=646 products=357 look_range=41258470400 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=1024 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67797 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794451 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428638 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b-instruct.txt T=1024 log_r=9 log_e=11 domains=646 products=357 look_range=41258474496 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=2048 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67800 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794451 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428638 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b-instruct.txt T=1024 log_r=9 log_e=12 domains=646 products=357 look_range=41258482688 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=4096 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67803 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794451 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428638 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b-instruct.txt T=1024 log_r=9 log_e=13 domains=646 products=357 look_range=41258499072 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=8192 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67806 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794451 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428638 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b-instruct.txt T=1024 log_r=9 log_e=14 domains=646 products=357 look_range=41258531840 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=16384 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67809 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794507 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428694 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b-instruct.txt T=1024 log_r=9 log_e=15 domains=646 products=357 look_range=41258597376 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=32768 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67812 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794507 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428694 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b-instruct.txt T=1024 log_r=9 log_e=16 domains=646 products=357 look_range=41258728448 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=65536 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67815 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794566 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428753 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b-instruct.txt T=1024 log_r=9 log_e=17 domains=646 products=357 look_range=41258990592 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=131072 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67818 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794566 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428753 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b-instruct.txt T=1024 log_r=9 log_e=18 domains=646 products=357 look_range=41259514880 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=262144 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67821 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794628 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428815 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b-instruct.txt T=1024 log_r=9 log_e=19 domains=646 products=357 look_range=41260563456 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=524288 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67824 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794693 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428880 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
RESULT census description=descriptions/llama-3.1-8b-instruct.txt T=1024 log_r=9 log_e=20 domains=646 products=357 look_range=41262660608 side_range=131072 look_gelu=536870912 side_gelu=32768 look_exc=3261071360 side_exc=1048576 look_small=397569 side_small=128 look_exp=1073741824 side_exp=32768 max_domain_degree=6 max_domain_vars=26 max_mu_terms=86 max_product_degree=3 max_product_rounds=26 zc_rounds_sum=67827 mu_terms_sum=19380 max_cut_rounds=168 prod_rounds_sum=8286 zero_values=27287 args_26=781 max_tree_log_26=26 gkr_sum_26=794761 cuts_26=521 claims_c_26=35886 claims_r_26=1530 args_27=390 max_tree_log_27=27 gkr_sum_27=428948 cuts_27=228 claims_c_27=33989 claims_r_27=1530 args_28=196 max_tree_log_28=28 gkr_sum_28=230501 cuts_28=98 claims_c_28=31789 claims_r_28=1530 request_log_n=36 request_h=24 request_columns=2446 r_log_n=33 r_h=24 r_columns=479
```

## 7. What this record does not show

- The ten replies of section 5 written on the laptop were not proved; the Instruct model's proofs are the
  rehearsal's five (section 8). Llama 3.1 8B's sessions on one H200 with the base model's weights are milestone M43's
  (`M43-h200.md`); the two models have one statement and differ in their weights, which `R` names.
- The time of `R` on the benchmark's machine is projected; the rehearsal measured it on a rented machine with 16 CPUs
  (section 8), fewer than the benchmark's 23.
- The rehearsal's figures are one session's; the benchmark's own runs decide the figures it states.

## 8. The adapter's rehearsal on one H200

On 21 Dec 2026 the inference-proofs benchmark's adapter for this project (`systems/zkvm-inference-8b`, in a fork of the
benchmark at commit `77c9a12659a50ee753a876d48c0f3d21f2069b97`, pinned to this repository's commit `7f02672`) ran once
the way the benchmark's hosted run starts it, on a rented machine: one NVIDIA H200, 16 CPUs, Ubuntu 24.04
with CUDA 13.0. The benchmark's standard asks 23 CPUs and 200 GiB of memory, so its harness marked the run
non-conforming on those two counts. Measured, from the run's own lines:

| Step | Result |
|---|---|
| The image | built by the benchmark's `images.yml` command in 19 min; runs as user 10001; names the adapter's commit and this repository's pin |
| The model | the benchmark's pinned copy, 15 GB, downloaded without a token in 96 s |
| The integer weights file | converted on the machine in 908 s: `160e55c9...a5d5`, the laptop's (section 2), byte for byte |
| `commit` | 1,228.2 s: the conversion 585.1 s and `R` 643.1 s; `R` `611d9569...0541`, the laptop's (section 3) |
| The perturbed weights | their commitment made in 1,260 s, outside every figure of the benchmark |
| The session of five | the benchmark's job ended with exit 0 in 5,025 s; the prove call 2,396.0 s, of which the five replies' writing on the CPUs 1,098.0 s; the proofs released 1,554.7, 1,805.1, 2,054.9, 2,304.6 and 2,395.7 s after the call's start |
| The proofs | 1,276,797 bytes each; the card's memory at most 120,393 MiB, its use 47 % on average |
| Verification through the adapter | 5 of 5 verified, 0.054 s each, on the machine's CPUs |
| Three changed cases | each refused: a reply's token at position 200 changed; a prompt's token at position 100 changed; the perturbed weights' root given for `R` |

The benchmark's figures of this one session, by its harness's formulas at its commit cited above (derived), over its
serving time of a reply on an H200, 512 / 11,876 = 0.043112 GPU-seconds (asserted):
- a reply's proving time, from the prove call's start to the last proof's release less the replies' writing, over
  five: 259.5 s, 6,020 times serving. It holds
  the session's set-up and the loading of the weights, which milestone M43's 250.0 s a reply of the base model marks
  apart;
- with the replies' writing, the same span over five: 479.1 s a reply, 11,114 times;
- the one-time part, from the commitment's start to the prove call's start: 1,254.7 s; the one-time mark, the replies
  after which it is at most a twentieth of the whole: 50.

These are the rehearsal's figures, on a machine with fewer CPUs than the benchmark's; the benchmark's own runs decide
the figures it states.
