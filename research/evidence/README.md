# Evidence files

Quotes and code references from primary sources, collected on 20 Nov 2026 unless a file says otherwise.
Each file names the commit or the date it read. The quotes are verbatim; the "derived" lines in these files
are the collector's arithmetic and are labelled as such.

| File | Covers | State |
|---|---|---|
| `sp1-findings.md` | SP1 6.10.0 at `0cd151a`: instruction set, limits, proof system, cost table, memory checking, throughput, recursion, precompiles. Section H: what was read at the installed release, `d83ed91`, for milestones M0 (licence, installer, executor, input) and M2 (cycle tracker, guest build) | complete |
| `benchmark-readiness-build-b.md` | read on 9 Dec 2026: whether the inference-proofs benchmark could run build B; its runner and its adapter of the first design at its commit `bf33f043`, its records of the sessions of 4 Dec 2026, and build B's prover: the mapped store, peak memory, what runs from temporary folders, what a new adapter would change | a reading: nothing was built or run |
| `openvm-findings.md` | OpenVM 2.1.0 at `df4e8c5c`: the same items, plus the unreleased 64-bit line | complete |
| `risc0-findings.md` | RISC Zero 3.1.0 at `5e1be36`: instruction set, limits, proof system, trace width, paging | partial: no throughput, recursion or accelerator sections |
| `zisk-findings.md` | ZisK 1.4.0-alpha at `8fb64a9`: instruction set, limits, proof system, cost table, memory checking, precompile mechanism | partial: no throughput or recursion sections |
| `jolt-findings.md` | Jolt at `fe1cc67`: instruction set, memory, trace length | partial: stops before proof system and throughput |
| `airbender-notes.md` | ZKsync Airbender at `0decdcd`: design, circuit widths, limits, published rates | notes extracted by hand |
| `crosscut-findings.md` | ethproofs data and the Ethereum Foundation's zkEVM benchmark runs | partial: the sections on machine learning inside zkVMs and on overhead statements were not written |
| `stage4-b-readings.md` | read on 7 Dec 2026 for roadmap item 9 (build B of Stage 4): how eight provers, seven of them of model inference, choose their field, commitment, lookups and kernels, each with its commit and licence; the papers the design rests on; NVIDIA's datasheets of the L40S and the H200 as printed; the benchmark's serving time of GPT-2 124M on an H200. No speed of any proof system is given | written by hand from two automated readings; it says per source what was read and what was not |
| `benchmark-fidelity-gate.md` | read on 9 Dec 2026 for roadmap item 4: the fidelity check of the inference-proofs benchmark (its RFC-0018, FI-1 to FI-16, and the petal's FM-1 to FM-7) at commit `bf33f043`, and what its GPT-2 rung's data are | written by hand; it names the sections read and the one place of the benchmark's code read |
| `model-coverage-2026-12-11.md` | the 300 most-downloaded text-generation models of the Hugging Face Hub on 10 Dec 2026 and what each one's `config.json` says of each operation (stage 1, 11 Dec 2026); written by `model/coverage.py --record`, read by `model/coverage.py` for `docs/08-model-coverage.md` | complete for the list of that date; architectures whose code was not read are marked |
| `integer-schemes.md` | published integer-only schemes for transformers, looked at on 21 Nov 2026 for decision D-008 (milestone M1) | a short look, written by hand: abstract pages, and the text of two papers; it says per source what was read |

How they were made: automated readers worked from public sources only, with instructions to quote exactly,
to give a link and a commit or date for every item, to write "not found" rather than estimate, and to
separate vendor statements from third-party measurements. The figures that the results depend on were then
re-checked by hand; `docs/06-sources.md` lists which were and which were not.

`<scratch>` in these files stands for a local working folder that is not part of this repository.

`scripts/` holds the small programs used for the cross-checks:

| Script | What it does |
|---|---|
| `ethproofs_rates.py` | per-GPU cycles per second for each cluster, from saved responses of the public ethproofs blocks endpoint |
| `ethproofs_blocks_stats.py`, `ethproofs_blocks_fit.py` | the longer statistics and straight-line fits quoted in `crosscut-findings.md` |
| `ef_benchmark_rates.py` | joins proving times and cycle counts in a snapshot of `eth-act/zkevm-benchmark-runs` |
| `airbender_widths.py` | reads the column counts out of Airbender's generated circuit layouts |
| `htmltext.py`, `pdftext.py` | turn a saved page or PDF into plain text for searching |
| `coverage_fetch.py` | fetches the Hub's list of its most-downloaded text-generation models and each one's `config.json` (never weights), for `model-coverage-2026-12-11.md`; a token, where the machine keeps one, is sent for gated configs only and never printed |

They take a path to locally saved data as their argument. The data itself is not tracked
(`attachments/README.md`).
