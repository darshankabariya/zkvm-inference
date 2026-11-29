# Build plan: a first prover for GPT-2 124M (design 2)

Written 21 Nov 2026; status updated the same day after milestone M0, on 22 Nov 2026 after milestones M1, M2, M3 and M4 and part A of M5, and on 23 Nov 2026 after part B of M5 and after milestone M6. Milestones M7 and M8 were added on 24 Nov 2026 (section "Milestones M7 and M8"), M9 on 25 Nov 2026 (section "Milestone M9"); status updated after M9 the same day. Milestones M10 (a second architecture) and M11 (going public) were added on 26 Nov 2026 (sections "Milestone M10" and "Milestone M11"), M12 (Stage 2 complete) on 28 Nov 2026, and M13 (the costing of Stage 3's precompile) on 29 Nov 2026. Architecture: `plan/ARCHITECTURE.md`.
Time and cost figures are estimates. The times are guesses for one person working with an AI coding
assistant; M1 is the least predictable.

## Milestones

Each milestone ends with a short report in `research/log.md` and a pull request. Do not start the next one
until its exit test passes. If a stop rule fires, stop and report.

| # | Milestone | Exit test | Time (guess) | Money |
|---|---|---|---|---|
| M0 | Toolchain spike | SP1 is shown to install and run on the development machine; a trivial SP1 guest executes locally with a cycle count; SP1's GPU prover licence is read and summarised; hint passing and reading 100 MB of input are shown to work | half a day | $0 |
| M1 | Integer GPT-2 | `SPEC-0003` written; NumPy and native Rust forward passes agree bit for bit on 20 prompts; fidelity report produced | 2 to 4 days | $0 |
| M2 | Plain guest (design 1) | Guest output equals native output bit for bit on a 16 + 16 request; cycle count recorded; instructions per multiply-add compared with the 4.9 to 7 in `docs/01` | 1 to 2 days | $0 |
| M3 | Checked guest (design 2) | Same request passes in checked mode; cycle count recorded; measured instructions per field multiply and per other value replace the guesses in `model/designs.py` | 2 to 3 days | $0 |
| M4 | Tamper tests | In the executor, a changed weight, prompt token, reply token and hint each make the guest fail | 1 day | $0 |
| M5 | First real proof | One proof of a short request generated and verified by `crates/verifier`; time and peak memory recorded | 1 to 2 days | up to $10, after a go-ahead |
| M6 | Full request and write-up | 512 + 512 proved and verified; `docs/01` and `docs/02` updated with measured figures; README states what was measured | 1 to 2 days | up to $20, after a go-ahead |
| M7 | Cheaper guest, in the executor | The logits digest and the hints hashed more cheaply (D-011), the code outside the products tuned; 16 + 16 and 512 + 512 give the recorded replies with the checks passing; cycles and gas before and after each change recorded; tamper cases and the CPU proof pass with the new program | 2 to 4 days | $0 |
| M8 | The cheaper guest on a GPU, and why the GPU waits | 16 + 16 and then 512 + 512 proved with the M7 program and verified on the laptop; proving times and the new multiples recorded; GPU and CPU utilisation and SP1's stage log recorded while proving, and what the proving waited for stated as far as they show it | 1 day | the credit left in the current rental account and no more, after a go-ahead |
| M9 | Feed the GPU: a better machine and SP1's settings | SP1's GPU server read in its source and its settings listed; 16 + 16 proved with the M7 program under each configuration of the plan (machine, CPU count, settings), each verified on the laptop; proving time, GPU utilisation and CPU use recorded for each; the best configuration proves 512 + 512 once; what the GPU waits for stated as far as the source and the logs show it | 1 night | at most US$10 of rental, after a go-ahead |
| M10 | A second architecture | Gemma 3 270M (Google), of another family than GPT-2, proved with the same SP1, the same check (`crates/check`) and the same verifier code as GPT-2 124M: SPEC-0004 written; NumPy and native Rust agree bit for bit; fidelity report; 16 + 16 and 512 + 512 in mode checked in the executor; tamper cases of each kind refused; both requests proved on a GPU and verified on the laptop; its serving time measured, so its multiple can be stated; what the new architecture touched, file by file, with nothing under SP1, `crates/check` or the verifier's code; GPT-2's program and key unchanged | 2 to 4 days | at most US$10 of rental, after a go-ahead |
| M11 | Going public | Every box of `PUBLIC-RELEASE-CHECKLIST.md` ticked in one pull request, among them the owner's requirements of 26 Nov 2026: the README presents the idea and four stages with their results, with animated figures; two architectures; a roadmap; guides for integrators, builders and model authors; licence files; no provider named and no dollar figure from a provider's prices | 1 to 2 days | $0 |
| M12 | Stage 2 complete | Four items on both architectures, each done and measured or stopped by a stop rule: the GPU server takes the card's permit only when a shard's traces are ready (H15); several requests in one proof; the check's pass over a weight matrix in an order that reuses memory (H16); the programs of M9 and M10 proved again on M12's machine as a control. New programs and keys for both models, their full requests proved and verified, the release `v0.1.0` prepared with M12's proofs (D-017) | 1.5 to 2 days | at most US$10 |
| M13 | Cost the inner-product precompile | SP1's precompile path read and recorded with file and line (H17); the check's sums through SP1's existing 256-bit multiply-add measured in the executor on both models and both requests, as a variant that is never the recorded program, with every sum the same; a script under `model/` that projects a dedicated inner-product table's cost per term and both full requests' prover gas and proving time; what a fork of SP1 must change, listed; the README's Stage 3 states the estimate or why there is none; both programs of M12 and their keys unchanged (D-019) | 1 to 2 days | $0 |

Total for M0 to M6: about 9 to 15 working days and at most US$30 of GPU rental. M0 to M4 need no GPU and no money;
neither does M7.

## Status

| # | State | Record |
|---|---|---|
| M0 | passed, 21 Nov 2026; the stop rule did not fire | `research/runs/M0-exit-test.md`; `research/log.md`, entry of 21 Nov 2026; decision D-007 |
| M1 | passed, 22 Nov 2026; the stop rule did not fire: the first attempt measured 79.91 %, the second 98.13 % | `research/runs/M1-exit-test.md`; `research/log.md`, entry of 22 Nov 2026; decision D-008; `specs/SPEC-0003-integer-gpt2.md` |
| M2 | passed, 22 Nov 2026; no stop rule applies to it. The guest's logits on the request of 16 + 16 tokens have the SHA-256 of the native ones; 24,147,804,228 cycles; 7.010 cycles per multiply-add in the products with an int8 matrix, against the 4.875 to 7.000 of `docs/01-baseline.md` | `research/runs/M2-exit-test.md`; `research/log.md`, entry of 22 Nov 2026 on milestone M2; `docs/01-baseline.md`, section 5 |
| M3 | passed, 22 Nov 2026; the stop rule did not fire. The request of 16 + 16 tokens passes in mode checked with the logits of mode plain and of the native code: 3,260,186,740 cycles against 24,147,804,228 for the plain guest of M2, and 24,116,716,849 for the guest of M3 in mode plain: 7.40 times fewer, like with like (derived). The request of 512 + 512 tokens was also run: 22,108,731,834 cycles, against a stop rule of 2.6 x 10^11. `model/designs.py` reads the cycles per multiply-accumulate of the check (18.02 to 19.86, with both challenges), per hinted value (15.13) and per other value (19.08), each derived from the measured cycles of the run, in place of its guesses. No security claim is made for the check. The record was made again: a check of the first one found that the reported prover gas depended, in its last digit, on the folder of the checkout, and the build of the guest was corrected so that the program is the same file in every folder | `research/runs/M3-exit-test.md`; `research/log.md`, entries of 22 Nov 2026 on milestone M3 and on its correction; `specs/SPEC-0002-checked-matmul.md` (Draft); `plan/DECISIONS.md`, the figures beside P-8 |
| M4 | passed, 22 Nov 2026; no stop rule applies to it. In SP1's executor, on GPT-2 124M with the request of 16 + 16 tokens, the guest in mode checked stops for the expected reason in each of 27 cases: a changed weight (3 cases; the commitment), a changed prompt token (3), a changed reply token (6) and a changed hint (15), each with exit code 1, no public values and a panic that names the requirement, with product, block, head and position for a failed check. Two cases must be accepted and are: the control, which executes the 3,260,186,740 cycles of the record of M3, and a claim about another model with its own commitment, which the guest cannot refuse and the verifier of M5 and M6 must. The guest program did not change. No security claim: a case that passes shows that this change was refused, nothing about changes that were not tried | `research/runs/M4-exit-test.md`; `research/log.md`, entry of 22 Nov 2026 on milestone M4; `crates/README.md`, "Tamper tests"; `research/evidence/sp1-findings.md`, section H11; `plan/DECISIONS.md`, P-9, settled since by D-010 |
| M5 | passed, 23 Nov 2026; the stop rule did not fire. **Part B**, recorded on 23 Nov 2026: on a rented GPU machine with one NVIDIA L40S, on 22 Nov 2026, SP1's CUDA prover made a compressed proof of the checked guest on GPT-2 124M for the request of 16 + 16 tokens, in 1048.124 s of proving (19.284 s to set up the key), with at most 27,535 MiB of GPU memory in use over 205 samples and a peak resident memory of 24,663,805,952 bytes for SP1's GPU server and 453,980,160 for the proving process; the proof has 1,272,787 bytes (measured). `crates/verifier` accepts it on the laptop against the recorded commitment, in 0.03 s, and refuses each of 10 changed cases for the expected reason (measured). That is 3,110,497 cycles per second (derived); 512 + 512 tokens project to 7,108 s at that rate, 7,206 s by prover gas. Beside what the exit test asks for, a second run the same day made a proof of the request of 64 + 64 tokens, in 1441.584 s of proving, 1,273,171 bytes, accepted and tried in the same 10 changed cases here (measured; section B9): 0.988 times what the first projects (derived). It is one proof of each of two requests, and no security claim is made. No cost and no price is recorded here. **Part A**, 22 Nov 2026, at no cost and without a GPU: the commands that make a proof and verify it exist; a compressed proof of the checked guest on the synthetic model `synth-c` (597,503 cycles), made with SP1's CPU prover in 37.281 s with a peak memory footprint of 13.70 GB, 1,272,695 bytes, is accepted by `crates/verifier` (measured; the GB derived); at the command line the verifier refuses each of 14 changed cases for the expected reason, among them changed claims, public values and proofs, a proof of another program and a proof of a run that stopped, and the changes of the wider sweeps were refused too (measured); the scripts for the GPU machine exist and were tried here as far as possible. Part A says nothing about GPT-2 and predicts no GPU. The stop rule: the check of the card and the reading of the provider's terms were recorded before a machine was rented, and it did not fire; that was not an approval to rent | `research/runs/M5-exit-test.md`, Parts A and B; `research/log.md`, entry of 22 Nov 2026 on part A and of 23 Nov 2026 on part B of milestone M5; `crates/README.md`, "Proving and verifying"; `research/evidence/sp1-findings.md`, sections H12 and H13 |
| M6 | passed, 23 Nov 2026; no stop rule fired. The machine was rented by the session that directs the build, on the owner's go-ahead ("go M6") in that session. On a rented GPU machine with one NVIDIA L40S, on 23 Nov 2026, SP1's CUDA prover made a compressed proof of the checked guest of M3, unchanged, on GPT-2 124M for the full request of 512 + 512 tokens (`tests/requests/gpt2-512x512.txt`), in 6358.076 s of proving (17.022 s to set up the key), with at most 27,249 MiB of GPU memory in use over 1241 samples and a peak resident memory of 32,282,886,144 bytes for SP1's GPU server and 2,487,296,000 for the proving process; the proof has 1,276,755 bytes (measured). `crates/verifier` accepts it on the laptop against the recorded commitment and the tracked request, and refuses each of the same 10 changed cases for the expected reason (measured). That is 3,477,268 cycles per second, and 0.882 to 0.905 times what the proofs of 16 + 16 and 64 + 64 tokens projected (derived). `docs/01-baseline.md` (section 6) and `docs/02-designs.md` ("Design 2, proved on a GPU") have the measured figures and say what was not measured, among them the time to serve GPT-2 124M, so no cost-versus-serving multiple of it is stated; the README says what was measured: one compressed proof of one request, made once on one machine. No security claim is made. No cost and no price is recorded here | `research/runs/M6-exit-test.md`; `research/log.md`, entry of 23 Nov 2026 on milestone M6; `plan/DECISIONS.md`, D-009 and D-010 |
| M7 | passed, 24 Nov 2026; no stop rule fired. In SP1's executor, on GPT-2 124M, three changes to the guest, each its own program and each measured on the requests of 16 + 16 and 512 + 512 tokens: the digest of the hints by SP1's Poseidon2 precompile, 23.54 % less gas on the full request than SHA-256 over the same hints (derived; D-011's condition was 10 %), with Keccak-256 measured beside it at 1.59 % less; the guest's digest of the logits by the same sponge; and the code outside the products tuned in five steps without changing an integer, stopped by the plan's rule. The program of M7, 202,456 bytes, takes 18,836,985,890 cycles and 21,618,071,690 PGU on the full request, 14.80 % and 31.00 % less than the program of M3 (measured; shares derived), and 4.61 % less gas on 16 + 16. The replies and the logits are those of the records. In a fresh clone the exit test passed: the two requests in mode checked and mode plain, the 29 tamper cases of M4, the CPU proof of `synth-c` with the new key, and `scripts/test-all.sh` (2484.95 s). New key in `crates/verifier/program.txt`; the proofs of M5 and M6 are refused by it. Nothing was proved on a GPU and no security claim is made | `research/runs/M7-exit-test.md`; `research/log.md`, entry of 24 Nov 2026 on milestone M7; `plan/DECISIONS.md`, D-011 |
| M8 | passed, 24 Nov 2026; no stop rule fired. The session that built M7 rented the machine on the owner's go-ahead given in advance; the rule on funds allowed both proofs. On a rented GPU machine with one NVIDIA L40S and the same hardware as at M5 and M6, SP1's CUDA prover made one compressed proof each of the checked guest of M7 on GPT-2 124M: 16 + 16 tokens in 893.255 s of proving and the full request of 512 + 512 tokens in 4673.533 s (measured), 0.852 and 0.735 times the proofs of the program of M3; the program of M7 has 0.954 and 0.690 times the gas of the program of M3 on these requests, and 0.978 and 0.852 times its cycles (derived). Both verified on the laptop against the key of M7, with 10 changed cases refused for each. The multiples of serving cost became 2.14 x 10^6 and 1.51 x 10^5 (derived). In the full request the GPU was at 0 % in 24.3 % of the samples, before which SP1's GPU server had been working on the CPUs, and over the readings of its counters during the proof the container reached its CPU quota in 11.2 % of its periods (derived); what the GPU waited for is not established. After M8, on the owner's go-ahead the same day, the request of 64 + 64 tokens was proved with the program of M7 too, on a machine of the same kind: 1204.220 s of proving (measured), 0.835 times the proof of the program of M3 at M5, with 0.935 times its cycles and 0.863 times its gas (derived) | `research/runs/M8-exit-test.md`; `research/runs/M8-64x64.md`; `research/log.md`, entries of 24 Nov 2026 on M8 and on the proof of 64 + 64 tokens |
| M9 | passed, 25 Nov 2026; no stop rule fired. SP1's GPU server was read in its source at `d83ed91` (`research/evidence/sp1-findings.md`, section H15). On a rented machine with one L40S and a container of 40.96 CPUs (machine 1), 16 + 16 tokens with SP1's defaults in 510.109 s, with 20 and 10 CPUs in 544.724 s and 680.151 s, with `SP1_WORKER_VERIFY_INTERMEDIATES=false` and `SP1_WORKER_USE_FIXED_PK=true` in 498.207 s, and with those and `SP1_WORKER_NUM_CORE_WORKERS=8` in 426.886 s; on the kind of machine of M8 (machine 2) with the defaults in 960.820 s (measured, one proof each). The full request with the configuration of the fastest, as the rule picks it: 2484.701 s (measured), 0.532 times M8's 4673.533 s, and a multiple of serving cost of 8.02 x 10^4 (derived). Every proof was verified on the laptop against the key of M7, with the ten changed cases refused for each proof of GPT-2 124M. With SP1's defaults the GPU was idle mostly while the server's one permit was free, every core worker being on a step on the CPU; eight core workers kept the permit held 98.8 % of the proving of 16 + 16 tokens and 99.5 % of the full request (derived from the server's lines at level debug). The machines differ in more than their CPUs; which difference made machine 1 faster is not established. No security claim | `research/runs/M9-exit-test.md`; `research/log.md`, entry of 25 Nov 2026 on M9; `research/evidence/sp1-findings.md`, section H15 |
| M10 | passed, 26 Nov 2026; no stop rule fired. Gemma 3 270M as an integer model (`specs/SPEC-0004-integer-gemma3.md`), NumPy and Rust bit for bit; fidelity 1,015 of 1,059 positions, 95.85 %; the second guest in SP1's executor: 6,886,962,470 cycles for 16 + 16 tokens and 30,433,454,400 for 512 + 512, 2.160 and 1.616 times GPT-2's program of M7; 29 of 29 tamper cases as expected; a CPU proof of a synthetic model accepted by the second build of the verifier; GPT-2's program unchanged. On one rented L40S with the settings of M9's run R5, one proof each: 16 + 16 tokens in 1,387.265 s and the full request in 5,254.337 s of proving (measured), 3.250 and 2.115 times GPT-2's at M9 on another machine; both verified on the laptop, the ten changed cases refused. Served with vLLM on the same machine at 4.3907 x 10^-2 GPU-seconds a reply: 1.20 x 10^5 times serving cost, beside GPT-2's 8.02 x 10^4 (derived). Against the claim under test: `crates/check` gained two functions that take the sizes of the products from the model, and no line it had changed; nothing in SP1, the claim or the verifier's code changed. Found beside: prover gas did not predict the proving time across the two programs (`research/evidence/sp1-findings.md`, section H16) | `research/runs/M10-exit-test.md`; `research/log.md`, entry of 26 Nov 2026 on milestone M10; `research/evidence/gemma3-findings.md` |
| M11 | done on 27 Nov 2026, up to what only the owner can do. Nothing rented, nothing proved. The README by stages with four figures, three guides, the licence files, the rental provider's name and the rental index taken out of every tracked file, `plan/ROADMAP.md` by stage; the two proofs of the full request prepared as assets of the release `v0.1.0` and verified in a fresh clone in 42.50 s, 0.55 s and 0.38 s of it the verifications (measured, one run); the whole suite passed in that clone, every exit test with it; two verifiers in three rounds of fixes, no wrong number found; every box of the checklist gone through, four left to the owner. By the owner's word at the end of the session, the release and the switch to public wait until the open items of stage 2 are done. Found: the two set-up scripts did not commute (corrected). Left to the owner: the merge, the release, the switch to public, the description and topics, the decision on the history, which still holds the provider's name | `research/runs/M11-exit-test.md`; `PUBLIC-RELEASE-CHECKLIST.md`; `research/log.md`, entry of 27 Nov 2026 |
| M12 | **done, 28 Nov 2026: parts A and B.** Part A, on the laptop: the check's pass over a weight matrix block after block of 1,024 rows (item 3), every value the same as in the old order on every weight matrix of both models; several requests in one proof (item 2), with a versioned claim, one seed for the batch and the weight passes made once; both programs new files with new keys; in SP1's executor one request costs 0.84 to 5.72 % less than with the programs of M7 and M10 in cycles and prover gas, so the stop rule did not fire, and a batch of eight requests of 16 + 16 tokens costs 5.13 and 5.11 times less prover gas per request (derived from measured runs); the tamper cases of one request and of a batch, CPU proofs of a batch on a synthetic model of each architecture, accepted by the two verifier builds; the proofs of M9 and M10 verify with the code of commit `69d6616` in a fresh clone; the patch to SP1's GPU server written and shown to apply (item 1 made ready); the scripts of part B and the cost statement, 6.3 machine-hours and 8.2 with the margin. Part B, on one rented machine with one NVIDIA L40S, after the owner's go-ahead in the session (the session's first command to rent had been refused by the permission layer of the tool it runs in): the control (item 4), the programs before M12 on 16 + 16 tokens in 567.112 s and 1,652.159 s, 1.328 and 1.191 times their times at M9 and M10; the programs of M12 on the same request in 0.953 and 0.705 times the control's time, with 559 and 1,230 shards against 594 and 1,873 (items 2 and 3 together; no program with item 3 alone was proved); the patched GPU server at 0.996 times the released one's time over both models, no gain that one run of each can show (item 1); eight requests in one proof 4.883 and 4.708 times cheaper per request than one alone (item 2); the full request in 3,185.269 s (GPT-2 124M) and 5,627.036 s (Gemma 3 270M), 9.93 x 10^4 and 1.27 x 10^5 times the serving cost measured on the same machine, higher than at M9 and M10 because the machine proved more slowly; every proof of a real model verified on the laptop (12 of the 13 that were made), 114 changed cases refused; the release's files prepared with these two proofs, which were made with the patched GPU server. No stop rule was applied; the record says where one could be read as met (a sentence of the benchmark's documents that reads two ways) and what the session did; the machine's quota of 30.72 CPUs was under the 32 this plan asks for. **After the exit test, on the owner's go-ahead in the session:** both full requests proved again with SP1's released GPU server on a faster machine, the third rented for M12 where this plan allowed two (a second was given back after its control): 2,466.357 s and 4,340.115 s, 9.32 x 10^4 and 1.11 x 10^5 times the serving cost of that machine; the release's files are these two proofs, and the README leads with the lowest multiple of each model, 8.02 x 10^4 (M9: the program before M12, its serving run made on another machine than its proof; the newest proof of GPT-2 124M is at 9.32 x 10^4) and 1.11 x 10^5 (D-018) | `research/runs/M12-exit-test.md`; `research/runs/M12-full-requests.md`; `research/log.md`, entries of 28 Nov 2026 on M12 |
| M13 | **done, 29 Nov 2026, on the laptop; nothing rented, nothing proved, no fork built.** SP1 6.10.0 read for an inner-product table (`research/evidence/sp1-findings.md`, H17), with three points of this plan's reading corrected: the 256-bit call's events stay in their shard and pay no extra rows when an instruction next touches its words; `sp1-verifier`'s verifier of compressed proofs reads its root from `vk-artifacts/verifier_vks.bin`; not every table has a user twin, which only SP1's mode `mprotect` needs. Beside the plan: SP1 counts a fixed number of rows for each call of a table. The release's map holds 185,862 keys, as read. The check's sums through SP1's 256-bit multiply-add (`crates/check/src/wide.rs`, never a recorded program), measured in SP1's executor: 0.723, 0.856, 0.721 and 0.847 times the cycles and 1.059, 1.110, 1.059 and 1.087 times the prover gas of the programs of M12 on GPT-2 124M's and Gemma 3 270M's 16 + 16 and 512 + 512 tokens; a self-test build showed every sum equal to the loop's on all four. `model/m13_precompile.py` projects a dedicated table at 1.17 to 1.46 and 1.15 to 1.38 times less prover gas on the two full requests (ceiling 1.62 and 1.51), 1,689 to 2,103 s and 3,148 to 3,785 s at the rate of M12's third machine; the planning session's ceiling of about 2 was in cycles, and its 1.3 to 1.7 gave no unit; if a table paid the gas the method leaves unexplained in the variant, the lower bound would be 1.35 and 1.28. A fork: about 6.5 to 10.5 days and 3 to 4 GPU-hours (estimates). Both programs and keys unchanged; the release's proofs verify. Not built for now, by the owner's decision (DECISIONS.md, D-020, which settled P-11) | `research/runs/M13-exit-test.md`; `research/log.md`, entry of 29 Nov 2026 on M13 |

`scripts/test-all.sh` runs every test in the repository; each milestone adds its tests to it.

## Stop rules

- M1: top-token agreement with the float model below 80 % on the prompt set after two attempts. Report; do
  not start M2. The 80 % is a working threshold chosen here. For reference, the benchmark reports 86 % and
  92 % for the two systems it lists, and 96 % to 98 % for plain 8-bit copies of their models (measured by the
  benchmark, on other models).
- M3: checked mode measured at more than 10 times the estimate (above 2.6 x 10^11 cycles for the full
  request). Report before going on. Did not fire: 22,108,731,834 cycles (measured, 22 Nov 2026).
- Any step that would spend money, or run longer than two hours locally, needs a stated cost and a go-ahead.
- M0: the GPU prover's licence does not allow this use. Report with the OpenVM and ZisK alternatives.
- M5: no GPU is rented before the choice of card has been checked against section 2.8 of NVIDIA's driver
  licence and the rental provider's terms have been read (`ARCHITECTURE.md`, risk 5). The money figures
  above assume rented RTX 5090 cards. If the check rules that card out, report with the price of the
  alternative before going on. Added on 21 Nov 2026, when an audit of the licence reading of M0 found
  that section (`docs/05-open-questions.md`, Q18).
  **The check was made on 22 Nov 2026** (`research/evidence/sp1-findings.md`, section H13): for an NVIDIA
  L40S, a data-centre card and not a GeForce or Titan one, section 2.8 is read as not reaching it, with
  what was not established beside it; and the terms of the rental provider were read in full, from a
  copy made outside the build session. They restrict automated access to the provider's data and the
  publication of its prices, and one clause on benchmarks is ambiguous for publishing a proving time
  measured on a rented machine. The check is a reading of texts and not legal advice, and it is not an
  approval: whether to rent, what card and at what cost is the owner's decision. The money figures above
  still assume RTX 5090 cards; no rental price of another card is recorded in this repository, because the
  provider's terms restrict what may be published of its prices. The estimates used a rental index of the RTX 5090
  that ethproofs makes from the offers of a rental marketplace; whether a dollar figure made from rental prices
  may stay was for the owner to decide, and it was taken out (`DECISIONS.md`, D-014).

## Working rules for the build session

- Follow `CLAUDE.md`. One dated branch and one pull request per milestone, opened when the exit test passes;
  never commit or push to `main`; never merge.
- Every figure written into `docs/` is measured, with the command that produced it, or stays labelled an
  estimate.
- Tests first for anything bit-exact. The guest, the native Rust and the NumPy reference must agree.
- No security claim. `SPEC-0002` stays "Draft" until a person has reviewed it.
- Small agents, at most two at a time.
- Questions of direction go back to the research session; they are not decided in the build.
- A run of hours on a rented machine does not depend on the laptop: the machine does every step by itself, the
  laptop only starts it and collects the results, and the machine is given back by a step that checks it is gone.
  A machine is never left to stop itself while it holds the only copy of the results. The route to a machine is
  tried with a small file before anything depends on it. (Added on 27 Nov 2026, after M10, where about four
  fifths of the money went on machines that waited for a laptop that had slept or lost its network:
  `research/log.md`, M10, "Incidents and lessons".)

## What is deliberately out of scope

Zero knowledge, sampling, models larger than GPT-2, a precompile (design 3), a second zkVM, the benchmark
adapter, and any public post. Each can follow now that M6 is done; which comes next is phase 4 of
`ROADMAP.md`, a decision for the owner and the research session. On 24 Nov 2026 the owner chose to cut the
cost of design 2 first, without a precompile: milestones M7 and M8 below. Design 3 is set aside for now. On 29 Nov 2026, after M12, the owner made Stage 3
next, starting with the costing of its precompile: milestone M13 (D-019). On 26 Nov 2026 the owner
brought one more model into scope, Gemma 3 270M, before the repository goes public (milestone M10,
D-015, model chosen by the owner the same day); larger models stay out of scope.

## Milestones M7 and M8 (planned 24 Nov 2026)

Planned by the session that directs the build, on the owner's decisions of 24 Nov 2026 in that session: cut
the cost of design 2 before anything else, set design 3 aside, bind the hints with Poseidon2 (D-011), and,
for lack of funds, prove only 16 + 16 and 512 + 512 tokens on the GPU (no 64 + 64). Every figure below is
graded; an estimate of this planning session is marked as one and must be replaced by a measurement.

### What is known before starting (with sources)

- **Where the cycles and the gas of the full request go**, the checked guest of M3 on 512 + 512 tokens
  (measured regions, shares derived; `docs/02-designs.md`, "Design 2, measured"; `python3 -I model/m3_checked.py`):
  checks of the products 42.03 %, everything that is not a product 38.08 % (19.08 cycles per nonlinear value),
  SHA-256 of the hints 12.06 %, SHA-256 of the weights file and loading it 2.05 %, SHA-256 of the logits
  3.94 %, copying the hints 1.33 %, deriving the challenges 0.51 %. In prover gas, the two hashes of the hints
  and the weights are 36.87 % of the 31,330,818,140 PGU the run reported (projected from the M0 rate of
  12.685 PGU per byte; `plan/DECISIONS.md`, the P-8 table). The SHA-256 of the logits hashes 102,926,336 bytes;
  at the M0 rate of 12.685 PGU per byte that is about 4 % of the gas the run reported, and more if the loop
  that turns the logits into bytes is counted, which takes 8.47 cycles per byte in that region against 3.406
  for SHA-256 (estimate of this planning session from the M3 record; not in any `model/` script).
- **The logits digest** is a 32-byte SHA-256 of the logits at the reply positions that the guest commits after
  the claim: `crates/guest/src/main.rs` (region `logits-digest`, `io::commit_slice`), split off by
  `crates/claim/src/lib.rs`. It is how the repository's tests check that the guest computes the native
  integers bit for bit: the native reference computes it in `crates/host/src/lib.rs` (`sha256_i32`), and
  `crates/sp1/src/main.rs` (about line 265) and `crates/sp1/src/tamper.rs` (about line 149) compare it.
  The verifier requires 32 bytes after the claim and does not check their value (`research/runs/M6-exit-test.md`,
  section 5).
- **The hash precompiles of SP1 6.10.0**, read in its source on 24 Nov 2026 (cargo registry,
  `~/.cargo/registry/src/index.crates.io-*/`; read, not run):
  - `sp1-zkvm-6.10.0/src/syscalls/` has `sha_extend.rs`, `sha_compress.rs`, `keccak_permute.rs` and
    `poseidon2.rs` (`syscall_poseidon2`, one permutation of a state of 16 words, in place).
  - `sp1-lib-6.10.0/src/poseidon2.rs`: `WIDTH = 16`, `RATE = 8`, `BYTE_BLOCK_SIZE = 24` (three bytes per field
    element); `Poseidon2State::absorb_field_block_unchecked`, whose comment says every element must be below the
    field's modulus or the proof will not verify; `absorb_byte_block`; `Poseidon2ByteHash::hash`, a sponge that
    absorbs the length first.
  - `sp1-primitives-6.10.0/src/lib.rs`: `SP1Field = KoalaBear` (line 28) and `poseidon2_init()` (line 1133),
    the permutation with SP1's constants. The prime is 2^31 - 2^24 + 1 (`p3-koala-bear-0.4.3-succinct/src/koala_bear.rs`).
  - `sp1-core-executor-6.10.0/src/minimal/precompiles/poseidon2.rs`: the executor computes the permutation
    natively with `sp1_hypercube::inner_perm()`, which calls `sp1_primitives::poseidon2_init()`.
  - `sp1-core-executor-6.10.0/src/air.rs`, `rows_per_event`: 80 rows per SHA-256 compression, 48 per
    extension, 24 per Keccak permutation, 1 per Poseidon2 permutation; `src/artifacts/rv64im_costs.json`: a
    cost per row of 206 (ShaCompress), 128 (ShaExtend), 2,640 (KeccakPermute), 348 (Poseidon2).
    `src/utils.rs`, `cost_and_height_per_syscall`, adds to each call the memory it touches
    (`syscall_code.rs`, `touched_addresses`: 72 and 64 words for the two SHA-256 calls, 25 for Keccak, 8 for
    Poseidon2), at MemoryLocal 20 plus twice Global 241 per word. With that term, a call costs about 1,429
    units per byte hashed for SHA-256, 565 for Keccak-256 and 192 for Poseidon2: Poseidon2 about 7 times and
    Keccak about 2.5 times below SHA-256 (estimate of this planning session: arithmetic on read values). Not in
    it: the guest code that packs the bytes and makes each call, which will be most of Poseidon2's cost, and
    the rest of SP1's gas formula. At M0, SHA-256 measured 12.685 PGU per byte in all. Only M7's measurement
    says what Poseidon2 costs here; a guess is 2.5 to 4 times less than SHA-256 per byte, so 20 % to 25 % less
    gas for the full request (estimate).

### M7: a cheaper guest, measured in the executor ($0)

Three changes to the guest, in this order, each in its own commit with its own measurement in SP1's executor
(cycles and gas on 16 + 16 and on 512 + 512, and the `PROGRAM` line), so that what each one saves is known.
The integer model of `SPEC-0003` does not change: the replies and the logits stay bit for bit what they are.

1. **The digest of the hints by Poseidon2** (D-011). Only the bytes hashed into "the digest of the hints" of
   `SPEC-0002`, section 6, change hash. The seed, the challenge vectors and the model commitment stay
   SHA-256: the challenges are 0.51 % of the cycles, the weights file with its loading 2.05 %, and the
   commitment must stay checkable with `sha256sum`. The
   domain string becomes `intgpt2-check-v2`. The encoding of the hints into field elements must be
   injective and keep every element below the modulus. The native side needs the same digest, and the top-level
   workspace (`crates/check`, `crates/host`) must keep needing nothing of SP1 (`CLAUDE.md`; `crates/README.md`):
   `crates/check` gets SHA-256 in the guest only through the guest's patch of `sha2`, and there is no such patch
   for Poseidon2. The way this plan proposes: `crates/check` takes the digest of the hints through a trait, as
   the products go through `Products`; the guest implements it with `sp1_lib::poseidon2` (the syscall); a native
   implementation lives in the SP1 workspace (`crates/sp1`) and calls `sp1_primitives::poseidon2_init()`, so no
   constant is copied into the repository; the native commands and tests that need the real digest run there,
   and the top-level workspace tests the check logic through the trait. The Python oracle
   (`convert/intgpt2/checkref.py`) takes the digest from a vector file that the SP1 workspace writes, instead of
   computing Poseidon2. Every native digest is tested against vectors the precompile produces in the executor.
   If this cannot be done without changing a rule of `CLAUDE.md`, stop and ask the owner.
   Beside Poseidon2, measure Keccak-256 over the same hints as a second candidate; if it measures better,
   report that to the owner before going on.
2. **The logits digest made cheap.** Default: hash the logits with the same Poseidon2 sponge, which keeps
   every test that compares guest and native as it is. Removing the digest from the proved program is allowed
   only if the session shows another check that the program that is proved computes the native logits bit for
   bit, on the synthetic models and on GPT-2 124M; a test-only build of another program does not count.
3. **The code outside the products tuned**, without changing a single integer: the regions of the cycle tracker
   (`crates/guest/src/main.rs`; `model/m3_checked.py` prints them) from the largest down. Time-boxed to one
   working day; stop earlier when the next region would save under 1 % of the cycles of the full request.

Consequences the milestone must carry: a new guest program, a new verifying key in
`crates/verifier/program.txt`, and every check pinned to the program of M3 pointed at the record of M7. Known
ones: `scripts/m4-exit-test.sh` (lines 92 to 96, the program against the M3 record; line 166, the control
against M3's cycles), `model/m4_tamper.py` (about lines 145 to 153, the same control), `scripts/m5-exit-test.sh`
(about lines 117 to 121: it stops unless the program is in the M3 record). Find the rest with
`git grep -n -e 8b2b9942 -e 0x0071c455 -e M3-exit-test.md -- scripts model tests crates`. Not to be repointed:
`tests/m5/test_m5_proof.py` pins M3's cycles for the proofs of M5 and M6, which stay history; the proofs of the
M7 program need their own counts. The records of M3 to M6 stay as history. `SPEC-0002` (sections 6, 8, 9 and 14) and `SPEC-0003` (section 6) say what was built;
`SPEC-0002` stays Draft and no security claim is made. The bundle for the GPU machine is M8's job.

**Exit test.** In SP1's executor with the M7 program: the requests `tests/requests/gpt2-16x16.txt` and
`tests/requests/gpt2-512x512.txt` give the recorded replies in mode checked with every check passing, and mode
plain still agrees with native on 16 + 16; a table of cycles and gas for M3 and after each of the three changes;
the tamper cases of M4 on 16 + 16 each refused for their reason, with the control and the other-model case
accepted; the CPU proof of `synth-c` (M5, part A) made and accepted by the verifier with the new key, and its
changed cases refused; `scripts/test-all.sh` passes. Recorded in `research/runs/M7-exit-test.md`, derived
figures in a script under `model/`.

**Stop rules.** D-011's condition: if Poseidon2 does not lower the gas of the full request by at least 10 %
against SHA-256 over the same hints, go back to SHA-256 for the hints and record why. A change that
breaks bit-exactness and is not fixed in two attempts is dropped. If the gas of the full request is not below
the 31,330,818,140 PGU of M3 after all three, stop and report. No local run over two hours without asking
(the full request ran in the executor in 222.6 s at M3).

### M8: the M7 program on a GPU, and why the GPU waits (the remaining rental credit, after a go-ahead)

**The owner's go-ahead, given in advance on 24 Nov 2026** in the session that directs the build ("make sure both
M7 and M8 [run] continuously if M7 work[s] fine"; and earlier, "just use whatever credit we have"): M8 starts in
the same session right after M7, without waiting for a merge or a further yes, if and only if M7 passed: its exit
test passed, both verifiers passed within three rounds of fixes, and its pull request is open. The rental may
spend the credit left in the rental account and nothing more, under every rule of this section. If M7 did not
pass, M8 does not start. M8's branch then starts from M7's branch, and its bundle is made from the head commit
of M7's pull request (or from `main`, if the owner has merged it by then).

**Before renting, on the laptop ($0).**
- Add to `scripts/m5-gpu-run.sh` a sample of CPU use while proving: of the whole machine from `/proc/stat` and of
  SP1's GPU server and the proving command from `ps`, beside the GPU samples it takes now, with tests on made-up
  input like `tests/m5/test_scripts.py`. Run the proofs with `--log`, so that SP1's own progress lines, with
  their times, are in the log.
- Let `model/serving.py` take the proofs of a given record, so that the multiples of the M7 program can be
  derived from the serving times of `research/runs/serving-time.md` (same model of card).
- A cost statement for the owner: the offer's card (one NVIDIA L40S, as before), its hourly price, the hours
  and the total. Past runs as a guide (session reports and records): about 40 minutes from rental to the start
  of the first proof; the 16 + 16 proof took 1048.124 s and the 512 + 512 proof 6358.076 s with the M3 program
  (measured); about 10 minutes to copy the files off. With the M3 program that is close to three hours of
  machine time (estimate); the M7 program should be faster, by how much only M8 will show. M8 spends only the
  credit left in the current rental account, which the owner will not top up: on 24 Nov 2026 the owner decided
  to use it up on M8 and to rent later GPUs from another provider. So: if the estimate for both proofs plus a
  margin of 30 % fits that credit, prove both; if only 512 + 512 does, prove it alone (the smallest synthetic
  proof, which the script makes first, still tests the machine); if neither does, rent nothing and report. The
  timer on the machine is set so that the rental stops before the credit runs out. The first rental from the
  next provider needs its terms read first, as section H13 of `research/evidence/sp1-findings.md` did for this
  one, and a new go-ahead.

**On the machine.** First the bundle of the M7 program (`scripts/m5-bundle.sh`), from M7's commit as above. Set-up as at M5 and M6
(`scripts/m5-gpu-setup.sh`), then `scripts/m5-gpu-run.sh 16x16 --log`
and, if it passed, `scripts/m5-gpu-run.sh 512x512 --log`; no 64 + 64. Copy the files off and check their SHA-256
here before the machine is given back.

**Rental safety**, from what went wrong before (`research/log.md`): a timer on the machine that stops it at the
cap whatever the session does; a watcher that ends on the last line the script prints (the session's watcher missed the end of two runs,
the proof of M6 and the serving run, and each time a machine stood idle for about half an hour; a check for a
process by its name can match the checking command itself); the machine given back as soon
as the files are copied off and checked; no GitHub token and no copy of the repository's history on the
machine; nothing of the rental (provider, host, address, price, account) in a tracked file.

**Exit test.** Each proof made (both, or 512 + 512 alone if the rule on funds above applied) verified on the
laptop with `scripts/m5-gpu-verify.sh` against the M7 key, and the changed cases refused; proving times, memory and the new multiples recorded; the share of samples with the GPU
at 0 % and the CPU use at those times, and SP1's stage times, reported, with what the proving waited for stated
as far as they show it and marked as not established where they do not. Recorded in
`research/runs/M8-exit-test.md`.

**Stop rules.** If a 16 + 16 proof is made and it fails twice, or takes more than 1.2 times the 1048.124 s of
M5, stop before the full request and report: it would cost money to learn nothing new. No second rental without a new
go-ahead. Fixing what makes the GPU wait is not part of M8.

## Milestone M9: feed the GPU (planned 25 Nov 2026)

Planned by the session that directs the build, on the owner's decisions of 24 and 25 Nov 2026 in that session:
the three things to try, in this order, are a better machine, the GPU's fully idle time, and its average
utilisation. M9 tries the first with rented machines and the other two with SP1's own settings. It changes no
program: the guest of M7, its key in `crates/verifier/program.txt` and every recorded figure stay as they are.
GPU work stays with the provider of M5 to M8; its terms were read for
M5 (`research/evidence/sp1-findings.md`, section H13), so no new reading is needed.

### What is known before starting (with sources)

- **How long the GPU waits.** In the full request of M8 the GPU was at 0 % in 222 of 915 samples, 24.3 %, and at
  46.4 % utilisation on average (measured samples, derived shares; `python3 -I model/m5_proof.py --m8`). On
  16 + 16 tokens it was at 0 % in 32.6 % of samples, and on 64 + 64 in 38.4 % (`research/runs/M8-64x64.md`).
  Removing only the samples at 0 % would make the full request at most 1.32 times faster; a GPU busy all the
  time, at most 2.16 times (derived from those shares; a bound, not a prediction). A guess for what settings and
  a better machine give: 1.2 to 1.6 times (estimate of this planning session).
- **The machine of M8.** Two Intel Xeon Platinum 8558 with 192 logical CPUs visible, in a container with a quota
  of 23.04 CPUs, of which SP1's GPU server used about 12 on average; the container was throttled in 11.2 % of
  its periods (`research/runs/M8-exit-test.md`, sections 2 and 5).
- **SP1's GPU server has its source in SP1's repository.** `CLAUDE.md` says the server's source is not in
  cargo's registry; it is in the SP1 repository under `sp1-gpu/`. A reading made for the planning session at
  release commit `d83ed91`, which M9 must check for itself and cite with file and line before it is relied on:
  core traces are built on the CPU, and only the chip `Global` has GPU trace generation
  (`sp1-gpu/crates/tracegen/src/riscv/mod.rs`); the server holds one GPU permit for core, compress, shrink and
  wrap (`sp1-gpu/crates/prover_components/src/builder.rs`); a shard's trace step starts the host's trace
  generation, takes the permit and then waits for those traces (`sp1-gpu/crates/jagged_tracegen/src/lib.rs`).
  That would let the card sit reserved and idle while the CPU works. It fits M8's samples (idle samples spread
  through the whole run) and is not proven. Settings named in that reading, none of them tried:
  `SP1_WORKER_NUM_CORE_WORKERS` (default 4), the splicing and recursion worker counts, `TRACE_CHUNK_SLOTS`
  (default 5), `RAYON_NUM_THREADS`. Not known: whether the server reads the client's environment.

### Part A, on the laptop ($0)

1. **Read the server.** Clone SP1 at the tag of release 6.10.0 (commit `d83ed91`) into the ignored
   `attachments/raw/`. Read only: nothing there is built or run. Establish, each with file and line: how the
   server is started and with what environment; which settings it reads (environment variables, options) and
   what each controls; where core trace generation runs; how the GPU permit is taken and released; which log
   lines and targets would give the times of the stages if the log level were raised. Write it as a new section of
   `research/evidence/sp1-findings.md`. Say also that whether the prebuilt server that `scripts/m5-gpu-setup.sh`
   fetches (checked by SHA-256) was built from this source is not established.
2. **Correct `CLAUDE.md`** where it says the server's source is not in cargo's registry: in its own commit, named
   in the pull request for the owner's approval.
3. **The scripts.** `scripts/m5-gpu-run.sh` gets a way to run a proof with settings: environment variables passed
   to the command that proves and, if part A shows how, to the GPU server; and a limit on the CPUs both may use
   (for example `taskset`), with every setting printed in the log and in the `RESULT prove` line's run. It also
   reads the container's CPU quota and throttling counters at each sample, which M8 read by hand. Tests on made-up
   input in `tests/m5/test_scripts.py`, like those of M8. `model/m5_proof.py` gets a table of every proof of a
   record with its settings, proving time, average utilisation, share of samples at 0 % and CPU use, and the
   ratio of each to the first proof of the same machine.
4. **Bundles.** For the short runs, a bundle with the request of 16 + 16 tokens only (`scripts/m5-bundle.sh
   16x16`): about a sixth of the size of M8's, so the copy to the machine takes minutes. For the full request,
   either a second bundle with 512 + 512, or the hints made on the machine with the native witness command and
   held to the SHA-256 of the record of M7 before any proof is made.
5. **A cost statement**, as at M8: the offer, its hourly price, the hours, the total and the margin. The cap is
   **US$10 for all of M9**, every machine together.

### Part B, on rented machines (at most US$10)

Machine 1, the main one: one NVIDIA L40S (the card of M5 to M8), at least 32 effective CPU cores, at least 64 GB
of memory, verified and reliable as at M8, CUDA 12.8 or newer. Its CPU should differ from M8's if such an offer
exists, so that the machine itself is tried. On it, each a proof of 16 + 16 tokens with `--log`, in this order:

| Run | Configuration | What it tells |
|---|---|---|
| R1 | defaults, every CPU of the container | the machine against M8's 893.255 s |
| R2 | defaults, half the CPUs | how much the CPU count matters |
| R3 | defaults, a quarter of the CPUs, at least 8 | the same, further down |
| R4 | every CPU, the settings part A shows to matter for the CPU side | whether SP1's settings feed the GPU |
| R5 | the best of R1 to R4 changed once more, if part A gives a reason | optional |

Then the request of 512 + 512 tokens once, with the best configuration of R1 to R5, or with R1's if none is at
least 5 % faster than R1.

Machine 2, only if the cap and the night allow: the kind of machine of M8 (Intel Xeon Platinum 8558, about 24
effective cores), R1 only. It ties the numbers of machine 1 to those of M5 to M8.

**Rental safety:** all of "Rental safety" under M8 above applies, and: register the laptop's existing SSH public
key with the new account before the first rental; at most three rentals in all; each machine given back as soon
as its files are copied off and checked; before each rental, the estimate with a margin of 30 % must fit what is
left of the cap, and the timer on the machine is set so the rental stops before the cap is reached; confirm at
the end that no instance is left running. Nothing of the rental (provider, account, host, address, price, credit)
in a tracked file.

**Exit test.** Every proof made under M9 verified on the laptop with `scripts/m5-gpu-verify.sh` against the key
of M7, with the 10 changed cases refused; for each configuration, the proving time, the average GPU utilisation,
the share of samples at 0 %, the CPU use and the throttling, in a table derived by `model/m5_proof.py`; the proof
of 512 + 512 tokens set beside M8's 4673.533 s with its new multiple of serving cost (`model/serving.py
--proofs`); what the GPU waited for, as far as part A's reading and the logs show it, and marked as not
established where they do not; for each of the three things the owner asked for, what M9 found. Recorded in
`research/runs/M9-exit-test.md`.

**Stop rules.** A proof that fails twice on a machine: give that machine back and try at most one other offer. No
change to SP1 itself, no build of it from source and no change of the program: a patch that part A suggests is
written down for a later milestone, not made. A setting under which a proof is refused by the verifier is dropped
and recorded. If what part A finds makes the runs above pointless, or the cap cannot hold machine 1 with R1 to R4
and the full request, rent nothing and report.

## Milestone M10: a second architecture (planned 26 Nov 2026)

Planned by the session that directs the build, on the owner's decision of 26 Nov 2026 in that session (D-015):
before the repository goes public, prove a second model of another architecture family, so that "a new model is
a new program, not a new prover" is shown on two architectures and not only stated. What is under test is the
claim itself: a new architecture should need new model code and nothing in the prover.

### The model

**Gemma 3 270M** (`google/gemma-3-270m`, the pretrained model, not the instruction-tuned `-it` one), the owner's
choice of 26 Nov 2026 in the session that directs the build, for visibility: a model family that readers know, from
another maker and of another design than GPT-2. The planning session had first proposed SmolLM2-135M; the owner chose
Gemma 3 270M over it, and over Qwen2.5-0.5B and Llama 3.2 1B (closed pull request #19).

Its design differs from GPT-2's in more places than a Llama model's would, which makes it a harder test of the
claim. Asserted from memory by the planning session and not checked; part A reads each from the model's own files at
a pinned revision before anything relies on it:

| | GPT-2 124M | Gemma 3 270M (asserted) |
|---|---|---|
| Layers, width | 12, 768 | 18, 640 |
| Attention | 12 heads of 64, every layer over all earlier positions | 4 query heads and 1 key-value head of 256; in five layers of every six only the last 512 positions (a sliding window), in the sixth all of them |
| Positions | a learned table | rotary embeddings, base 10,000 in the local layers and 1,000,000 in the global ones; queries scaled by 256^-0.5 |
| Norms | LayerNorm, twice per layer | RMSNorm computing x * (1 + w), four times per layer (before and after attention, before and after the MLP), plus RMSNorm on every head's queries and keys |
| MLP | GELU, two matrices of width 3,072 | GeGLU (the tanh form of GELU on a gate), three matrices of width 2,048 |
| Vocabulary, head | 50,257; head tied to the embedding | 262,144; head tied to the embedding; the embedding scaled by sqrt(640) on the way in |
| Other | | a beginning-of-sequence token first; no soft-capping of logits in Gemma 3 (Gemma 2 had it) |

**Licence and access.** The Gemma Terms of Use; the model is gated on Hugging Face. The owner accepts the terms there
and logs in on the laptop (`convert/.venv/bin/hf auth login`, a read token) before the session starts. The session
checks access first and stops at once if it is refused. The token is never printed, never written into a tracked
file and never copied to a rented machine: the model files a rented machine needs (for serving) are copied to it from
the laptop. Part A records what the terms ask of this repository (for example the notice that must go with a
distribution of the model or of a derivative, and the prohibited use policy), with short quotes, so that milestone
M11 can meet it. Nothing of the model is redistributed: no weights and no integer weights file are tracked.

**Size and memory**, estimates of the planning session (rough), to be derived by a script at part A. The checked
guest's work grows with the weights and the activations, not with every multiply-add. The weights are about 2.2 times
GPT-2's, most of them in the embedding (about 168 million of about 270 million); the hints about 1.5 times GPT-2's;
each reply position has 262,144 logits to check and scan against 50,257 for GPT-2, about 5 times; the softmax is
smaller (4 heads, most layers over 512 positions). So the full request should take about 1.5 to 3 times the cycles
of GPT-2's program of M7, and its proof about 1 to 2 hours at M9's rate. GPT-2's full request peaked at
5,979,013,120 bytes resident in SP1's executor on the laptop (`research/runs/M3-exit-test.md`, measured); the laptop
has about 26 GB, so the full request should run in its executor. Part A measures the shorter requests first and
projects the full one before running it.

**No other model without the owner.** If Gemma 3 270M is ruled out (access, the terms, a stop rule), stop and report:
the owner chose this model for its name, so a switch to another is the owner's decision.

### What must not change

- SP1 (still 6.10.0 at `d83ed91`), `crates/check` (field, challenges, the three checks, `Checked`), the claim of
  SPEC-0001, `crates/verifier`'s code, and the scripts that prove and verify, except for arguments that name a
  model. If one of them must change, that is a finding against the claim under test: write it down, with the
  reason, before changing anything.
- GPT-2's program: the file of the guest that `crates/verifier/program.txt` names, its key and every record of
  GPT-2. The preferred way is a second program for the new architecture (for example one guest built per
  architecture), with its own program file beside `program.txt`; that matches "a new model is a new program". If
  the GPT-2 program cannot stay the same file (`crates/sp1/tests/program.rs` will show it), stop that part and
  report: one program for both architectures, with GPT-2's runs recorded again, is the owner's decision.
- The weights file of GPT-2 and SPEC-0003's integers. The new architecture gets its own specification and its own
  semantics identifier.

### Part A, on the laptop ($0)

1. **Access, then the model's files.** First check that the laptop can download `google/gemma-3-270m` (its
   `config.json` only); if refused, stop at once. Then download the configuration, tokenizer and weights at a pinned revision into the ignored
   `attachments/raw/`. Record the revision, the SHA-256 of each file and the licence as the model's own files state
   it, in a new section of `research/evidence/` (a short quote, attributed). Nothing of the model is tracked
   except the token ids of this repository's own prompts and requests, as for GPT-2 (`BUILDING.md`, "Set up").
2. **`specs/SPEC-0004`**, the integer Gemma 3 text model, written first: RMSNorm as x * (1 + w) in all four places
   of a layer and on the queries and keys of every head; the rotary embeddings with their two bases (the tables
   computed by the converter and stored in the weights file, so the commitment binds them); the query scaling; the
   sliding window of the local layers, with exactly which positions are inside it, held to the float reference on
   a request longer than the window; one key-value head shared by the query heads; the GeGLU MLP (the tanh form of
   GELU by a table, or by the method GELU uses in SPEC-0003); the embedding scaled on the way in and tied to the
   head; the beginning-of-sequence token; soft-capping only if the configuration has it; and the weights file's
   header with a field that names the architecture. Reuse SPEC-0003's quantisation where it fits, and say where it
   does not.
3. **Three implementations that agree**, as at M1: the converter and the NumPy reference in `convert/`, a
   plain-Python reference for small synthetic models, and the forward pass in `crates/model`, every matrix product
   through the trait `Products`. Bit for bit on the tracked prompts. Vectors and fixtures for the new
   architecture beside GPT-2's.
4. **Fidelity**, as at M1: top-token agreement with the float model on the 20 prompts of `tests/prompts/`,
   tokenised with the model's own tokenizer, with the beginning-of-sequence token as the float reference uses it.
   Stop rule: below 80 % after two attempts, report and rent nothing.
5. **The guest in mode checked** on the requests of 16 + 16 and 512 + 512 tokens in SP1's executor: replies,
   cycles, prover gas and `REGION` lines, with a `PROGRAM` line for the new program; a script under `model/`
   derives the rest and the multiply-adds per token. Mode plain only on synthetic models, for the tests. The
   sliding window acts only past 512 positions: the full request (1,024) reaches it, and the tests reach it with a
   synthetic model whose window is small. Stop rule: if the full request takes more than four times the cycles of
   GPT-2's program of M7 (18,836,985,890), report before renting.
6. **Tamper cases** of each kind (a weight, a prompt token, a reply token, a hint) for the new architecture in the
   executor, with the order of its hints written from SPEC-0004 and not from the forward pass, as `Layout` is for
   GPT-2. No security claim.
7. **A CPU proof** of a synthetic model of the new architecture, verified by `crates/verifier`, as at part A of M5.
8. **What the new architecture touched**: a table of the files and lines added and changed, by area (spec,
   converter, model, guest, tests, scripts, prover, check, verifier, SP1), derived by a script from `git diff
   --numstat` against `main` at the start of M10. This table is the evidence for the claim; it is quoted as it
   comes out.
9. **A cost statement**, as at M9, against a cap of **US$10 for all of M10**.

### Part B, on a rented machine (at most US$10)

One machine of the kind of M9's machine 1 (one NVIDIA L40S, at least 32 effective CPU cores, at least 64 GB of
memory, CUDA 12.8 or newer), with M9's configuration R5 (`SP1_WORKER_VERIFY_INTERMEDIATES=false`,
`SP1_WORKER_USE_FIXED_PK=true`, `SP1_WORKER_NUM_CORE_WORKERS=8`). On it: a proof of 16 + 16 tokens, then of the
full request of 512 + 512, with `--log`; and the time to serve the same request with vLLM on the same machine, by
the method of `research/runs/serving-time.md`, so the multiple of serving cost can be derived (`model/serving.py`).
The model's files for serving are copied to the machine from the laptop, never fetched there with the owner's token.
vLLM stays at the version of that record (0.11.0) if it serves Gemma 3; if it does not, a newer pinned version,
named in the record with its reason.
Every proof verified on the laptop with the new program's key and the 10 changed cases refused.

Rental safety: all of M8's and M9's rules; at most two rentals; nothing of the rental in a tracked file; confirm
at the end that no instance is left running.

**Exit test.** Two architectures, each proved on its full request by the same SP1, the same `crates/check` and the
same verifier code, each verified on the laptop; for the new one, the fidelity, the cycles and gas, the proving
times, the serving time and the multiple, set beside GPT-2's; the tamper cases; the table of what it touched; GPT-2's
program and key unchanged (`scripts/test-all.sh --quick` passes in a fresh clone). Recorded in
`research/runs/M10-exit-test.md`.

**Stop rules.** The two above (fidelity, cycles). No change to SP1 and no build of it from source. A proof that fails
twice on a machine: give it back and try at most one other offer. If something needs the owner's decision, stop that
part, give back any rented machine, and write the question down.

## Milestone M11: going public (planned 26 Nov 2026)

Planned by the session that directs the build, on the owner's requirements of 26 Nov 2026 in that session (D-012 to
D-015). It starts after M10's pull request is merged, in a new session that did not build M10, so that the review is
made by a reader who has not seen the work being made. It rents nothing and makes no proof. Switching the repository
to public, and its description and topics on GitHub, stay the owner's actions.

### The owner's requirements

1. **Review the entire repository again**: every box of `PUBLIC-RELEASE-CHECKLIST.md`, tracked files and history.
2. **The README shows the idea and four stages, with their results**, and leaves the rest to linked files. The
   internal milestone numbers (M0 to M11) stay in planning and records (`plan/`, `research/`, `RESULTS.md`) and do
   not appear in the README. The stages:

   | Stage | Idea | Built as | State |
   |---|---|---|---|
   | Stage 1 | the whole model as ordinary code in the zkVM | design 1, M2 | measured on 16 + 16 tokens; the full request projected |
   | Stage 2 | check the matrix products instead of computing them (Freivalds' check), and feed the GPU | design 2, M3 to M10 | measured: GPT-2 124M and the M10 model, full request |
   | Stage 3 | an inner-product precompile in the zkVM, and better compatibility with different models | design 3; a third architecture | planned |
   | Stage 4 | a tensor unit: matrix multiplication over weights in committed memory outside the VM, and more | design 4 | research |

   Each stage gets its result with its grade. A result of Stage 3 or 4 is an estimate from a script under `model/`,
   re-based on M9's measured rate, or the row says "not estimated yet"; no figure from outside the repository's
   scripts.
3. **Better figures, animated.** At most four animated SVG figures in the README, for example: how a request is
   proved (host, hints, the guest's check, the proof, the verifier on a laptop); the check of one matrix product by
   a random projection; the stages and their multiples on one scale; one prover under two architectures. Animation by
   CSS inside the SVG, no script, no external font; readable in GitHub's light and dark themes; still and meaningful
   under `prefers-reduced-motion` and as a first frame. Every number in a figure is one the README states, with its
   grade. Mermaid only where a figure need not move.
4. **General purpose, shown**: two architectures proved by one prover (M10), the table of what the second one touched,
   and what a third would need. Not "any model works today": the README says which models are built and what adding
   one takes.
5. **A proper roadmap**: a short one in the README by stage (more speed in Stage 2: batching several requests per
   proof, the model's weights hashed with Poseidon2, the patch of SP1's GPU server that H15 describes; then Stage 3;
   Stage 4; more architectures and larger models; a listing on the inference-proofs benchmark; a review of the check
   by someone else), and `plan/ROADMAP.md` reworked to match.
6. **Guides**: `INTEGRATION.md` for an operator who would run it (what is proved and what is not, the inputs, the
   commands that prove and verify, publishing the model commitment, the time and GPU-hours per request today, what is
   not built: queueing, batching, serving the integer model at speed, zero knowledge); `BUILDING.md` for a builder
   who reproduces the figures (kept, brought up to date); `ADDING-A-MODEL.md` for a model author, written from what
   M10 had to do, step by step.
7. **The model's terms**: what the Gemma Terms of Use ask of this repository, as recorded at M10, is met where it
   applies (a notice where the model or a derivative is named or used; nothing of the model redistributed), and the
   README names the model factually, without Google's logos or any suggestion of endorsement.
8. **The decisions applied**: D-012 (name `zkvm-inference`), D-013 (MIT OR Apache-2.0: `LICENSE-MIT`,
   `LICENSE-APACHE`, the `license` fields of the Cargo manifests, a licence section in the README), D-014 (no rental
   provider named in any tracked file, the reading of its terms kept outside the repository and summarised as "the
   rental provider's terms"; no dollar figure computed from a provider's prices: the RTX 5090 rental index and what
   was computed from it replaced by GPU-hours, or by the benchmark's own reference price per H200-hour where a dollar
   figure is needed, with its source).
9. **History**: count the commits whose content or message names the rental provider or holds anything the checklist
   rules out, list them in the pull request, and rewrite nothing. Whether to rewrite history is the owner's decision:
   a rewrite changes every commit hash that the records cite.
10. A note on how to report an error in the numbers.

### What M10 changed for M11 (27 Nov 2026)

Added by the session that directs the build, after reading M10's report and its record
(`research/runs/M10-exit-test.md`, merged in pull request #21). Each point sharpens one of the requirements above.

- **The claim, with its finding (requirement 4).** The README states "a new model is a new program, not a new
  prover" only together with what M10 found: SP1, `crates/claim`, the verifier's code and GPT-2's program were not
  touched, while `crates/check`, which sized its hints and checks from GPT-2's configuration, gained two generic
  functions (`hint_len_of`, `checked_with_shape`; 154 lines added, none changed or removed), and `crates/model`
  gained `Shape`. The table of what the second architecture touched comes from `model/m10_touched.py`.
- **Stage 2's results (requirement 2).** Both architectures, each over its own serving time on the full request:
  GPT-2 124M 8.02 x 10^4 and Gemma 3 270M 1.20 x 10^5 (derived). They were proved on different machines, one proof
  each, with different programs: never shown as a comparison of one thing changed. The figure "one prover under
  two architectures" uses these two rows.
- **The model's terms (requirement 7)**, as M10 recorded them (`research/evidence/gemma3-findings.md`, G6): the
  README and the guides name Gemma 3 270M as Google's model under the Gemma Terms of Use and the Gemma Prohibited Use
  Policy, with links; say that `scripts/m10-setup.sh` downloads it and that the terms bind whoever runs it; use no
  logo and suggest no endorsement. No file of the model, its integer weights, hints or proofs is tracked; if the
  integer weights file were ever distributed, the conditions of section 3.1 of the terms apply.
- **Where a stranger gets the model.** `scripts/m10-setup.sh` takes the files from `google/gemma-3-270m` when the
  person running it has accepted Google's form on Hugging Face, and from the copy that M10 used
  (`unsloth/gemma-3-270m`) only as the fallback that M10 needed, holding both to the same pinned hashes. Its
  downloads are then run once more in an empty clone, from the fallback if this laptop's access is still pending.
  BUILDING.md says which source was used for the records.
- **Windows (requirement 6).** `crates/guest-gemma3` and `crates/verifier-gemma3` hold symbolic links. BUILDING.md
  says that a Windows checkout needs symbolic links enabled in git (`core.symlinks`, with Developer Mode) or WSL, and
  that the build is tested on macOS and Linux only.
- **ADDING-A-MODEL.md (requirement 6)** is written from what M10 did, step by step: the integer specification, the
  converter, `Shape` and the two functions of `crates/check`, the second guest and the second verifier package, the
  tests against the float model, and the finding on cost (H16 in `research/evidence/sp1-findings.md`): a large
  vocabulary's head matrix cost more proving time than its prover gas predicted.
- **The roadmap (requirement 5)** gains two items from M10's record: reworking the check's pass over the head matrix
  (H16; it changes both programs and their keys; its gain is not measured; for the owner, not before going public),
  and one proof of GPT-2 on the machine of Gemma's proofs, to separate the machine from the model.

### The README's look and voice (the owner's request of 27 Nov 2026)

The owner asked for a design that shows the prover is general purpose, with a diagram (not tied to one model, not
tied to a GPU), warmer wording, and something new, chosen after studying other projects' READMEs. The session that
directs the build had the READMEs of fifteen projects read (SP1, RISC Zero, Jolt, OpenVM, EZKL, DeepProve, Plonky3,
nanoGPT, llm.c, llama.cpp, tinygrad, uv, ripgrep, Tokio, Zed) and chose what follows. M11 reads at least DeepProve's,
tinygrad's, ripgrep's, uv's and nanoGPT's itself before writing, and keeps to this unless a record contradicts it.

- **The first screen**, in this order: the name and one plain sentence; one status line ("Research code: two models
  proved end to end; no security claim yet"); the hero figure; one table of headline results. Each row of the
  table gives the model, the request, the proving time, the hardware, the proof size, where the proof was verified,
  the multiple of serving cost, its grade in words and the record it comes from (DeepProve's table; ripgrep's command
  beside each timing).
- **The hero figure, "one prover, swappable ends"**, the first of the four animated SVGs:
  - **Drawn solid, the fixed spine:** the request, then the guest program in SP1's RISC-V zkVM, the check of every
    matrix product, one proof, and the verifier on a laptop with no GPU.
  - **Drawn dashed, the cards that change:**
    - Models on the left: GPT-2 124M, Gemma 3 270M, and an empty "your model" card that points to
      ADDING-A-MODEL.md.
    - The proving hardware under the spine: the CPU (small models proved) and an NVIDIA GPU (both models' full
      requests, on one L40S).
  - **The animation** swaps the model card and the hardware card in turn while the verifier's tick stays the same.
    Still, the figure shows both cards of each kind.
  - **A legend** names fixed and swapped. There are no numbers in this figure.
  - **Two lines under it bound the claim:** the check gained two generic functions for Gemma; GPU proving is
    NVIDIA-only (SP1's CUDA prover) and was measured on one card. The full requests were not proved on a CPU.
- **"Works with"**, a table in the manner of tinygrad's list of accelerators and Plonky3's checkboxes: rows for
  models, proving hardware, verifying hardware and zkVM. Each entry is marked done, shown on small models only, or
  not yet (a second zkVM: not yet). Under the table, one sentence says what a new model must supply: an integer
  specification, a converter, and a guest that hands every matrix product to the check.
- **The four stages as a checklist**, Plonky3's way: Stages 1 and 2 ticked, Stage 3 (planned) and Stage 4
  (research) not, each with what it proves, its result and its grade. The fourth figure draws them on one
  logarithmic scale of the multiple.
- **"Run it", by the reader's situation** (nanoGPT, llm.c):
  - "I only have a laptop": verify a real proof, run the executor, prove a small model on the CPU.
  - "I have an NVIDIA GPU": prove a full request.
  - "I want to add a model".
- **New here: check a real proof yourself** (`DECISIONS.md`, D-016). Two proofs of the full request are published:
  GPT-2 124M's from M9 (SHA-256 `bbc4fb70...9b35`, in `research/runs/M9-exit-test.md`) and Gemma 3 270M's from M10
  (`47e5e4e0...54c8`, in `research/runs/M10-exit-test.md`). They are about 1.3 MB each.
  - **Where they go.** They are assets of a GitHub release, `v0.1.0`, at the commit where M11 is merged, never
    tracked in git. A proof verifies only against the program that made it, and the roadmap's next steps change
    both programs; a release keeps "these proofs verify with the code at `v0.1.0`" true.
  - **Where the files are now.** Only in the ignored `out/m9/` and `out/m10/` of the owner's laptop. M11 copies
    them into an ignored folder for the release, with their SHA-256, and checks that nothing in them, or in the
    release notes, is ruled out by the checklist.
  - **The README's commands.** The README gives the commands that a stranger runs on a laptop with no GPU: download
    both files from the release, check their SHA-256, then verify each with its own verifier (`intgpt2-verify` for
    GPT-2, the Gemma build for Gemma), and `git checkout v0.1.0` first if `main` has moved on. It also gives the time
    those commands took on this laptop, measured by M11 in a fresh clone.
  - **What M11 writes.** The release notes, with the Gemma notice beside the Gemma proof, as section 3.1 of the
    Gemma terms words it, and the commands that create the release. The owner creates it.
  - **Nothing else of Gemma is published:** no weights, integer weights file, hints or tokenizer.
- **"Why you might not want this yet"**, in the manner of ripgrep's "Why shouldn't I use ripgrep?":
  - no security claim, and the specifications are drafts;
  - no zero knowledge;
  - slow: proving costs about 10^5 times serving;
  - GPU proving on NVIDIA only;
  - two models so far.
- **Voice.**
  - Plain words, the reader's situation named, and a number with its grade next to every claim.
  - No superlatives, no "first", no emoji in headings, no wall of badges (at most the licence and the tests), and
    grades written as words.
  - One short paragraph, "Why this exists", is drafted in the owner's first person, for the owner to rewrite in
    their own words. The pull request says so.
- **Related work**, by name and without ranking, saying what each does differently: DeepProve, which its README
  says has proved GPT-2 and Gemma 3 with a purpose-built prover (M11 checks this in that README), EZKL, and the zkVMs.
  This repository's difference, a general-purpose zkVM, is stated as a design choice with its cost, not as better.
- **Length and figures.** The README stays at about 300 lines at most, with the rest in linked files. None of the
  fifteen uses Mermaid; here it is only for a figure that need not move. The owner checks each figure on GitHub in
  both themes.

Three opening lines, for M11 to choose from or improve, with no claim beyond the records:
1. "A laptop can check that a language model's answer was computed as claimed: this repository proves the inference
   inside a general-purpose zkVM, and the same prover has done it for two different models."
2. "Proofs of LLM inference, made in a general-purpose zkVM by spot-checking every matrix product instead of redoing
   it, and verified on a laptop with no GPU."
3. "When a service says it ran a model on your prompt, you take its word for it. This is research toward a receipt
   you can check."

### The roadmap by stage, made to be updated (the owner's request of 27 Nov 2026)

This sharpens requirement 5 and the Stage 3 and Stage 4 rows of requirement 2. `plan/ROADMAP.md` is rewritten by
stage. The README carries a short copy of it with a link and the date of the last review. Internal milestone numbers
appear only inside `plan/` and the records.

**What each stage holds.** Each item gets its state and the record or reason behind it.

- **Stage 1: the original idea, the whole model as ordinary code in the zkVM.** Done, and kept as the baseline.
  Measured on 16 + 16 tokens; the full request is projected.
- **Stage 2: check the matrix products, keep the GPU busy, and more.**
  - Done: the Freivalds check of every product; the hints hashed with Poseidon2; the GPU fed (SP1's settings, eight
    core workers); two architectures.
  - Next:
    - the patch of SP1's GPU server (H15);
    - several requests per proof;
    - the weights hashed with Poseidon2;
    - the pass over the head matrix (H16, the owner decides);
    - a GPT-2 proof on the machine of Gemma's proofs.
- **Stage 3: an inner-product precompile, and better compatibility with different models.**
  - The precompile: its paper costing first, then building it.
  - Compatibility: a third architecture of another family; fewer steps and less code to add a model (a model
    described once, from which the integer specification's sizes, the converter and the guest's shapes follow);
    `ADDING-A-MODEL.md` kept current with each model added.
- **Stage 4: a tensor unit, with matrix multiplication over weights kept in committed memory outside the VM, and
  more.**
  - The design note on where tensors live (Q20).
  - Larger models, such as Llama 3.1 8B one layer per proof.
  - Further items as research finds them.
- **Across the stages:**
  - the soundness argument for the in-guest challenge, read by someone else (Q8, Q9);
  - the fidelity measure (Q22);
  - a listing on the inference-proofs benchmark, through its public inclusion issue;
  - a second zkVM, to show the guest library is portable.

**How it stays updatable and adaptable.** The rules are written at the top of `plan/ROADMAP.md`:

- One source. `plan/ROADMAP.md` is the roadmap. The README's copy is a summary of it with a link, and the two are
  changed in the same pull request.
- Each stage has the same parts: one line of goal; a state (done, in progress, planned or research); its items as
  checkboxes. Each item says, in one line each, what it is, why (the measured result or the question behind it), and
  what would move it up or down. Each item is marked now, next or later, so re-ordering is a one-word edit.
- It is reviewed after every measured result. Each milestone's pull request updates the roadmap, and the date at the
  top says when it was last reviewed.
- Items move. A result may move an item to another stage, or turn a planned item into research; the item keeps its
  line, and the move is noted.
- Nothing is deleted. Finished items stay ticked in their stage. Dropped items go to a closing section, "Dropped, and
  why", with the date.
- Once the repository is public, anyone can propose an item through an issue labelled `roadmap`. The owner decides
  whether it enters. The issue is linked from the item.
- An estimate on the roadmap has a script under `model/` behind it, or it says "not estimated yet".

**Exit test.** Every box of the checklist ticked in one pull request, each with how it was checked; the suite passes
in a fresh clone; every number in the README, `RESULTS.md`, `INTEGRATION.md` and the figures matches the output of
its script; two verifier agents that did not write the changes read the repository as strangers would, each in a
fresh clone, and find nothing the checklist rules out (at most three rounds of fixes). The pull request ends with what
only the owner can do: merge, create the release `v0.1.0` with the two proofs (D-016), switch to public, set the
description and topics, enable issues, and the decision on
history.

## Milestone M12: Stage 2 complete (planned 28 Nov 2026)

Planned by the session that directs the build, on the owner's decision of 28 Nov 2026 in that session
(`DECISIONS.md`, D-017): Stage 2 is finished before the release `v0.1.0` and before the repository goes public.
M12 starts after M11's pull request and this plan's pull request are merged, in a new session. It works on both
architectures. Items 2 and 3 change the guest programs, so both models get new programs, new keys and new proofs;
the proofs of M9 and M10 stay records of the programs that made them.

**The finish line.** Stage 2 is complete when the four items below are done and measured, or stopped by a stop rule
with the reason recorded. Anything new that M12 finds goes to the roadmap, not into M12.

| Item | What | Changes the programs | Helps |
|---|---|---|---|
| 1 | SP1's GPU server takes the card's permit only when a shard's traces are ready (H15) | no: the proving side only | every model |
| 2 | Several requests in one proof, with the passes over the weights shared | yes: the claim and the guests | every model; short requests most |
| 3 | The check's pass over a weight matrix in an order that reuses memory within a shard (H16) | yes: the check | every model; large vocabularies most |
| 4 | A control on the machine of the proofs: the programs of M9 and M10 proved again there | no: a measurement | the comparisons |

### What is known before starting (with sources)

The baselines, one NVIDIA L40S, M9's configuration R5 (measured; multiples derived):

| | GPT-2 124M, 16 + 16 | GPT-2 124M, 512 + 512 | Gemma 3 270M, 16 + 16 | Gemma 3 270M, 512 + 512 |
|---|---|---|---|---|
| Cycles | 3,188,878,237 | 18,836,985,890 | 6,886,962,470 | 30,433,454,400 |
| Prover gas (PGU) | 4,347,023,801 | 21,618,071,690 | 9,429,216,220 | 38,556,036,711 |
| Proving | 426.886 s (M9) | 2,484.701 s (M9) | 1,387.265 s (M10) | 5,254.337 s (M10) |
| Serving, GPU-seconds per reply | 4.1684 x 10^-4 | 3.0962 x 10^-2 | 8.2777 x 10^-4 | 4.3907 x 10^-2 |
| Multiple of serving cost | 1.02 x 10^6 | 8.02 x 10^4 | 1.68 x 10^6 | 1.20 x 10^5 |

Sources: `research/runs/M7-exit-test.md` and `M9-exit-test.md` for GPT-2, `M10-exit-test.md` for Gemma,
`serving-time.md`. The two models' proofs were made on different machines.

- **Item 1** (`research/evidence/sp1-findings.md`, H15). The GPU server holds one permit, a semaphore of one; a core
  shard takes it and then waits, holding it, for its host traces, so the card idles and no other shard can use it.
  The patch written down at M9: wait for the host traces before awaiting the permit in `full_tracegen` and
  `main_tracegen`, and make the number of pinned buffers a setting. With R5 the GPU was busy 75.7 % of the time on
  average on the full request (M9), so the gain is at most about a quarter and may be much less; it is not established.
- **Item 2.** Every proof pays some costs once, however many tokens it covers: the hash of the weights file, the
  passes of the check over every weight matrix, setup, and the recursion into one proof. A straight line through the
  measured cycles of 16 + 16 and 512 + 512 gives a part that does not grow with the tokens of at least 2.68 x 10^9
  cycles for GPT-2 and 6.13 x 10^9 for Gemma: at least 14 % and 20 % of a full request, 84 % and 89 % of a short one
  (derived by the planning session; a lower bound, because attention grows faster than the tokens; M12 derives it by a
  script).
- **The model commitment stays SHA-256** (D-011, D-017). SHA-256 costs 3.72 PGU a cycle in SP1, against 1.07 for a
  plain summing loop (derived at M0), and Gemma's guest ends the hash of its weights file after 930,323,555 cycles,
  13.51 % of the request of 16 + 16 (M10's tamper case of a changed weight, measured and derived). Item 2 pays that
  hash once per batch, so its share of a request shrinks with the batch; Poseidon2 for the commitment stays on the
  roadmap for later, if M12's figures show the hash still matters.
- **Item 3** (H16). A shard pays 502 trace elements for each word of memory it touches the first time. The check's
  pass over a weight matrix (`crates/check`, `Linear::new`, by `dot_column`) goes column by column, so for Gemma's head
  matrix of 262,144 rows every step meets three words new to the shard. Gemma's full request was cut into 1.933 times
  GPT-2's shards for 1.784 times its prover gas, and its proofs took 1.498 times (16 + 16) and 1.186 times (512 + 512)
  GPT-2's time scaled by the gas ratio (derived).
- **Item 4.** M10's machine had another CPU than M9's (AMD EPYC 7713 with a quota of 30.60 CPUs, against Intel Xeon
  Gold 6438M with 40.96), so the 2.115 between the two full requests mixes the model and the machine.

**What the planning session expects, as estimates and not results.** On the full request about 1.1 to 1.5 times
faster for GPT-2 and 1.2 to 1.8 times for Gemma, with all four items; per request on short requests in batches of
eight, about 3 to 5 times cheaper. Stage 2 does not change the order of magnitude: the multiple stays near 10^4 to
10^5 on the full request. Each figure M12 measures replaces these.

### What must not change

- SP1's zkVM, proof system and verifier: SP1 6.10.0 at `d83ed91`, with its dependencies pinned to `=6.10.0`. The only
  SP1 code that may change is the GPU server's (item 1): built from the source of tag `v6.10.0` with a patch that this
  repository tracks, on the rented machine only. A proof it makes must verify with the verifier code built from the
  same SP1 crates as every other proof here.
- The mathematics of the check (`specs/SPEC-0002-checked-matmul.md`): the field, the derivation of the challenges and
  the three checks. Item 3 changes only the order in which a pass reads memory; every value the check computes, and
  whether it accepts, stays the same, which a test shows on synthetic models and on the tracked requests.
- The integer models (`SPEC-0003`, `SPEC-0004`), their weights files and their commitments (SHA-256 of the file), so
  fidelity does not change and a commitment is still checked with `sha256sum`.
- One verifier source for both models. It changes only for the claim's new encoding (item 2).
- The records of M9 and M10. Their proofs keep verifying with the code of the last commit of `main` before M12, which
  M12 names in its record and checks in a fresh clone.

### Part A, on the laptop ($0)

In this order. Each step ends with `scripts/test-all.sh --quick` passing and a commit, so M12 can stop after any step
with what is done.

1. **Baseline.** The quick suite on the unchanged tree, kept. The commit of `main` that M12 starts from is the one
   whose code verifies the proofs of M9 and M10.
2. **Item 3, the order of the pass over a weight matrix.** Read the weights in the order they are stored (row by row,
   or in blocks of rows), so that a shard meets each word once. A test runs the old order and the new one on synthetic
   models and on the tracked requests of both architectures and compares every value the check computes; every tamper
   case keeps its result. Measured in the executor: cycles and prover gas of both models, 16 + 16 and 512 + 512.
3. **Item 2, several requests in one proof.**
   - First read the inference-proofs benchmark's adapter documents (its public RFCs) for whether a session's
     requests may be proved together or must have one proof each, and record the answer with a short quote. Build so
     that both work: one request is a batch of one.
   - SPEC-0001 gains the batched claim: one proof states, for N requests, one model commitment, the semantics
     identifier, and each request's prompt and reply. `crates/claim` encodes it with a version field; the verifier
     prints every request it accepts.
   - The guest hashes the weights once. The check's passes over a weight matrix are shared by all requests (their
     rows stacked into one product per matrix); the attention checks stay per request. SPEC-0002 gives the order of
     the hints of a batch.
   - Tamper cases of a batch, beside those of one request: a token of one request changed, two requests swapped, a
     request repeated or dropped, and N changed in the encoding.
   - N is at most 8 for the measurements. Measured in the executor: both models, one request against a batch of 8 of
     16 + 16 and a batch of 2 of 512 + 512, per request.
4. **Gemma's own code, a measurement only ($0).** From the `REGION` lines: the share of each model's cycles outside
   the matrix products. GPT-2's was tuned at M7 and Gemma's was not. Recorded for the roadmap, nothing changed.
5. **New programs for both models**, each with its program file and key. CPU proofs of synthetic models of both
   architectures, verified by the new verifier builds; the tamper cases of both in the executor; the proofs of M9 and
   M10 verified with the code of the baseline commit, in a fresh clone.
6. **Item 1 made ready.** The patch to SP1's GPU server as a tracked file (SP1's licence noted), and a script that
   builds the server on the rented machine from the source of tag `v6.10.0` (checked against commit `d83ed91`) with
   that patch. It cannot be built on the laptop, which has no CUDA.
7. **A script under `model/`** that derives, from the executor's figures, the part of each proof that does not grow
   with the tokens, the cost per request of a batch, and the expected proving times.
8. **A cost statement** against a cap of **US$10 for all of M12**, with a 30 % margin.

### Part B, one rented machine (at most US$10)

One machine of the kind of M9's machine 1 (one NVIDIA L40S, at least 32 effective CPU cores counted by the container's
quota, at least 64 GB of memory, CUDA 12.8 or newer), with R5's settings. All runs on the same machine, so that every
comparison in M12 is of one thing changed.

**The machine does every step by itself** (the working rule added after M10):
- the route is tried with a small file before anything depends on it;
- one script on the machine runs the whole list and writes one archive of the results;
- the laptop only starts it and collects the archive;
- the machine is given back by a step that checks it is gone;
- it is never left to stop itself while it holds the only copy of the results.

The runs, cheapest information first:

1. The patched GPU server built (item 1). If it does not build within 45 minutes, record why and skip its runs.
2. **The control (item 4):** the programs of M9 and M10 on 16 + 16 tokens, with the prebuilt server. This relates the
   machine to M9's and M10's.
3. The new programs on 16 + 16 tokens, both models, with the prebuilt server. Then the same with the patched one (the
   A/B of item 1).
4. A batch of 8 requests of 16 + 16 tokens, both models, with the better server.
5. The full request of 512 + 512 tokens, both models, new programs, the better server.
6. Serving both models with vLLM 0.11.0 on the same machine, by the method of `research/runs/serving-time.md`, so the
   multiples of M12 have their own serving times.

The planning session's estimate (rough, to be redone at step 8 of part A): about 5 to 6 hours on the machine, within
the cap. Every proof is verified on the laptop with its program's key, the 10 changed cases are refused, and the batch
tamper cases are refused.

Rental safety: all the rules of M8, M9 and M10, plus the working rule above. At most two rentals. Nothing of the rental
in a tracked file. Confirm at the end that no instance is left running.

### Exit test

- Each of the four items done and measured, or stopped by a stop rule with its reason.
- For both models, on new programs:
  - the full request proved, and verified on the laptop with the new keys;
  - the proving times and multiples set beside M9's and M10's;
  - the cost per request of a batch of 8 short requests;
  - the A/B of the GPU server;
  - the control on the same machine.
- If a figure that the README or `RESULTS.md` publishes was made with the patched GPU server (item 1), the README's
  "changes nothing in it" about SP1 says which figures and what the patch changes, and that the zkVM, its proof
  system and its verifier are SP1's own.
- The test that the new order of item 3 computes every value the old one did. The tamper cases of both models,
  batches included.
- The proofs of M9 and M10 still verify with the code of the baseline commit (a fresh clone).
- A table of what M12 touched, by area, from `git diff --numstat` (as `model/m10_touched.py` does for M10).
- The new results carried into `RESULTS.md`, the README's results, stages and figures, and `plan/ROADMAP.md`'s
  Stage 2 items, with their grades. The release notes of `v0.1.0` and the files for it prepared in an ignored folder,
  with M12's proofs (D-016 as D-017 amends it). The owner creates the release.
- `PUBLIC-RELEASE-CHECKLIST.md` re-checked on everything M12 added, since the repository goes public after it.
- `scripts/test-all.sh --quick` passes in a fresh clone.
- Two verifier agents that did not build it read it, each in a fresh clone (at most three rounds of fixes).
- Recorded in `research/runs/M12-exit-test.md`; the full requests proved again after it, in
  `research/runs/M12-full-requests.md`.

**Stop rules.**
- Item 3 changes any value the check computes: stop that item.
- A new program costs more cycles or prover gas than the old one on any request: stop and report before renting.
- Item 2 needs the owner's decision (for example a claim that changes what a verifier checks, or a benchmark rule
  read two ways): stop that item and write the question. Items 1, 3 and 4 go on.
- The patched server does not build within 45 minutes, or its proofs do not verify: drop item 1's runs and record why.
- No change to SP1 other than the GPU server's patch.
- A proof that fails twice on a machine: give it back and try at most one other offer.
- If something needs the owner's decision, stop that part, give back any rented machine, and write the question down.

## Milestone M13: cost the inner-product precompile (planned 29 Nov 2026)

Planned by the session that directs the build, on the owner's decision of 29 Nov 2026 in that session
(`DECISIONS.md`, D-019): after M12, Stage 3 comes next, and it starts by costing its precompile. M13 starts after
this plan's pull request is merged (M12's, #25, was merged on 28 Nov 2026), in a new session. It needs no GPU and no
money, and it changes neither guest program, so the release `v0.1.0`, which carries M12's proofs, stays valid
whether it is made before, during or after M13 (`DECISIONS.md`, P-10).

**The question.** Would one inner-product operation added to SP1 make a full request cheaper to prove, by how much,
and what would adding it take? M13 answers with a measured figure where SP1 as released allows one, a projection
from a script where it does not, and a list of what a fork must change. Building the precompile is not planned: the
owner decides on M13's result.

### What is known before starting (with sources)

Where the cycles of a full request go with M12's programs (measured regions; shares derived by
`python3 -I model/m12_stage2.py`, "where the cycles of one request go"):

| Part of one request of 512 + 512 tokens | GPT-2 124M | Gemma 3 270M | Replaced by an inner-product operation? |
|---|---|---|---|
| the sums of the checks | 37.24 % | 31.74 % | yes |
| the one pass over every weight matrix | 11.64 % | 15.70 % | yes |
| everything between the products, the models' own code | 36.95 % | 31.72 % | no |
| the digest of the hints (Poseidon2) | 7.00 % | 7.08 % | no |
| the other rows of the same table | the rest | the rest | no |

- If the replaced parts cost nothing, about half the cycles remain: about 1.96 and 1.90 times fewer cycles (the
  planning session's arithmetic on these shares; M13's script derives it). Proving time follows prover gas, not
  cycles, and gas did not predict time across programs at M10 (`research/evidence/sp1-findings.md`, H16).
- One multiply-accumulate of the check (one term, both challenges) takes 18.0 to 19.9 cycles in the loops of the
  full request (M3; `docs/05-open-questions.md`, Q2), and one row of an RV64IM instruction 0.55 to 1.61 PGU
  (`sp1-findings.md`, C6).
- **SP1's precompiles** (`sp1-findings.md`, G): a system call plus a table compiled into the machine, so a new one
  changes the verifying keys and the recursion circuits. SP1 ships none for vectors or inner products. Its 256-bit
  operations include `syscall_uint256_mul_with_carry`, a x b + c with the high half returned
  (`sp1-zkvm-6.10.0/src/syscalls/uint256_ops.rs`, line 52), whose events stay in the shard that issued them
  (`retained_events_presets`); deferred precompile events pay a global row per call and two per address they touch.
- **Memory** (`sp1-findings.md`, D2, D3 and H14): every access carries 9 columns, 2 memory interactions and 2 byte
  lookups; each distinct word a shard touches adds 502 trace cells (one local memory row and two global rows), and a
  word that a system call touched pays them again when an instruction next touches it in the shard.
- **The GPU prover needs no CUDA for a new table** (read by the planning session on 29 Nov 2026 in the clone of tag
  `v6.10.0` under the ignored `attachments/raw/sp1-src/`): a table without a GPU trace generator is built on the CPU
  and copied to the card (`sp1-gpu/crates/tracegen/src/lib.rs`, lines 60 to 110 and 163), and the constraints of
  every table are compiled to bytecode that generic kernels interpret (`sp1-gpu/crates/zerocheck/src/prover.rs`,
  lines 1 to 7).
- **Recursion fixes the set of tables** (read the same day). The map of allowed recursion keys is built from the core
  machine's shape (`sp1-prover-6.10.0/src/shapes.rs`, `build_vk_map`, lines 471 to 520). The release ships it as
  `src/vk_map.bin`, 7,434,488 bytes, which the planning session reads as 185,862 keys (8 bytes, then 40 per key: the
  rule by which the 400,008 bytes of `vk_map_dummy.bin` hold 10,000; M13 checks it). `sp1-verifier` hard-codes the
  map's root (`sp1-verifier-6.10.0/src/lib.rs`, lines 21 to 28), and its verifier of compressed proofs requires each
  proof's recursion key to be in it (`src/compressed/internal.rs`, lines 55 and 123 to 141). A new table therefore
  needs a new map, a fork of `sp1-verifier` with its root, and `crates/verifier` built against that fork. SP1's own
  test builds a smaller map from the shapes one proof used and proves with it (`shapes.rs`, `test_build_vk_map`,
  lines 1037 to 1130, behind the feature `experimental`).
- Every table of the core machine has a supervisor and a user variant (`crates/core/machine/src/riscv/mod.rs`, lines
  307 to 309 and 440 to 441, in the clone).
- Licence: SP1 and its GPU prover are under MIT or Apache-2.0 (`sp1-findings.md`, H1). SP1's security model asks
  users for "the official release's circuits, verification keys, and verifier configuration" (G).

**What the planning session expects, as estimates and not results.** The 256-bit operation gains little or nothing:
each call reads and writes operands of four words each, against about three loads per term in the loop. A dedicated
table: about 1.3 to 1.7 times less on the full request, against a ceiling of about 2. The largest part of building
one would be the recursion key map and the verifier's root, not the table. M13's figures replace each of these.

### What must not change

- Both guest programs of M12 and their keys (`crates/verifier/program.txt`, `crates/verifier-gemma3/program.txt`),
  held by `crates/sp1/tests/program.rs` and `crates/sp1/tests/gemma3.rs`. Any variant M13 builds is behind a feature, as M7's
  `hints-keccak` was, and is never the recorded program. The release's two proofs verify with `main`'s verifiers at
  the end as at the start.
- SP1: the pinned crates `=6.10.0`. M13 builds no fork of SP1 and builds or runs nothing from `attachments/raw/`
  (`CLAUDE.md`); the clone there is read only.
- The check's mathematics (`specs/SPEC-0002-checked-matmul.md`): a variant gives every sum of the check bit for bit,
  which a test shows.
- The README's measured results; only its Stage 3 lines and its roadmap may change.

### The work, on the laptop ($0)

In this order. Each step ends with `scripts/test-all.sh --quick` passing and a commit, so M13 can stop after any step
with what is done.

1. **Baseline.** The quick suite on `main` at the merge of this plan, kept; the programs' tests;
   `scripts/verify-release.sh` on the release's prepared files, if they are on the machine.
2. **Read and record** section H17 of `research/evidence/sp1-findings.md`, each fact with file and line at
   `d83ed91` (cargo's registry for the crates, the clone for `sp1-gpu/`): the table of the 256-bit operations
   (columns, rows per call, memory accesses, retained or deferred); how the gas model counts a system call and the
   words it touches (`sp1-core-executor-6.10.0/src/vm/gas.rs`; `get_chips_and_costs` in
   `sp1-core-machine-6.10.0/src/riscv/mod.rs`); what a new table must implement and where it is registered
   (the guide in `crates/core/machine/src/syscall/precompiles/README.md`, checked against v6); the recursion key
   map and the verifier's root, with how long building a map takes as far as the source tells (not run); the GPU
   prover's CPU fallback.
3. **Measure the path that needs no fork.** A variant of the check whose sums go through
   `syscall_uint256_mul_with_carry`, behind a guest feature. Signed values need an offset, and both challenges may
   share one call where the bounds of `model/m3_bounds.py` allow it; the variant must give the loop's sums. In SP1's
   executor: cycles and prover gas of both models on 16 + 16 and 512 + 512 tokens beside M12's, with the region
   lines. Stop this step if any value differs.
4. **Project a dedicated table**: `model/m13_precompile.py`, which imports M12's figures from `m12_stage2.py` and
   does not copy them. In SP1's cost terms (columns, constraints, memory accesses, global rows; the gas formula of
   C5): the prover gas per term of an inner-product table for a few call shapes (one dot of K terms per call; T dots
   against one vector that the call reads once), with the column count as a range from a lower bound (the arithmetic
   alone) to an upper one (limbs as in the 256-bit table); the loop's measured gas per term beside it; both full
   requests' projected prover gas and proving time, from the seconds per PGU of M12's third machine, with H16's
   caveat; the ceiling. Every assumption printed beside its figure. Tests on made-up input that says so, and on the
   records.
5. **What a fork takes**, in `docs/02-designs.md`, "From design 2 to design 3", with design 3's estimate re-based on
   the measured proofs: the parts of SP1 a fork changes (executor, core machine and its costs, the guest's system
   call, the prover's key map, the verifier's root); what this repository changes (`crates/check/src/field.rs`, the
   workspaces' SP1 dependency, both programs and keys, `crates/verifier`); what the GPU prover needs; what a
   reviewer must read (the table's constraints); an estimate in days for building it, with what it depends on.
6. **The results written in**: the README's Stage 3 with the script's estimate and its grade, through
   `model/public.py` (or "not estimated yet" with the reason); `plan/ROADMAP.md`'s Stage 3; `RESULTS.md` for the
   variant's measured runs; `docs/05-open-questions.md` where a question moves.
7. **The question for the owner**, written down and not decided: build the precompile or not, with the projection
   for both models. The planning session's suggested bar: at least 1.3 times less projected prover gas on the full
   request of one model.

### Exit test

- H17 written, each fact with file and line; where it disagrees with the reading above, the disagreement stated.
- The 256-bit variant measured on both models and both requests, or stopped with its reason; the test that it gives
  every sum of the loop.
- `model/m13_precompile.py` prints the projection for both models with its assumptions; its tests run in
  `scripts/test-all.sh --quick`.
- The README's Stage 3, `plan/ROADMAP.md`, `docs/02-designs.md` and `RESULTS.md` updated; `python3 -I
  model/public.py --check` and `python3 -I model/figures.py --check` pass.
- Both programs and their keys unchanged; the release's proofs verify with `main`'s verifiers.
- No fork built, nothing rented, SP1 unchanged.
- `scripts/test-all.sh --quick` passes in a fresh clone. Two verifier agents that did not build it read it, each in a
  fresh clone (at most three rounds of fixes).
- Recorded in `research/runs/M13-exit-test.md` and `research/log.md`; a pull request.

**Stop rules.**
- A variant changes a value the check computes: stop that step.
- A change reaches a recorded program or its key: undo it. M13 changes neither.
- The costing needs a figure that only a fork could measure: give a range with its assumption; do not build the fork.
- Anything that needs the owner (building the precompile, the timing of the release): write the question down.

### After M13, if the owner decides to build (not planned)

A next milestone would build the table in a fork of SP1 on the laptop: the system call and its cost entry first, so
that the executor measures the gain before any proof; then the table's constraints and its tests, CPU proofs of the
synthetic models, the recursion key map and the verifier's root. About 4 to 8 days, longer if the key map resists
(estimate). The one after would prove both models on one rented L40S, the fork's GPU server built there, in about 6
to 10 GPU-hours (estimate). Each needs its own plan, and the second a stated cost and a go-ahead.
