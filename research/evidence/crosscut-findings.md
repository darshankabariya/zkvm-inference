# Cross-cutting zkVM evidence (collected 20 Nov 2026)

> Evidence file collected on 20 Nov 2026 by an automated reader working from public sources only.
> Quotes are verbatim from the cited source at the cited commit or date. `<scratch>` stands for a local
> working folder that is not part of this repository. Which figures were re-checked by hand is listed in
> `docs/06-sources.md`. This file is partial: items 3 and 4 (machine learning inside zkVMs, overhead statements) were not written.

All facts below were fetched in this session (20 Nov 2026, about 07:35-10:00 UTC). Nothing is filled from memory.
Grades: **asserted** = a vendor/team reporting on its own system; **3rd-party** = measured by an independent party with a public method (named); **derived** = computed here from quoted inputs (arithmetic shown).

Raw downloads are under `<scratch>/crosscut-data/`; helper scripts under `research/evidence/scripts/`.

---

## 1. ethproofs.org

### 1.0 What the site is, and who reports the numbers

- Source code: github.com/ethproofs/ethproofs, branch `dev`, commit `a8f602054b50a7497204e4ae686950034c37b79d` (2026-11-11T15:13:13Z, "feat: pico verifier v3.1").
- https://ethproofs.org/learn (fetched 2026-11-20): "Ethproofs is a block proof explorer for Ethereum. It aggregates data from various zkVM teams to provide a comprehensive overview of proven blocks, including key metrics such as cost, latency, and proving time."
- **Proving time and cycle count are self-reported by each prover team.** Teams POST them with an API key to `/api/v0/proofs/proved`. Field definitions, from the site's own OpenAPI document (https://ethproofs.org/api.html, fetched 2026-11-20) and `lib/zod/schemas/proof.ts` @ a8f6020:
  - `proving_time`: "Time in milliseconds taken to generate the proof including witness generation. It excludes time taken for data fetching and any latency to submit the proof."
  - `proving_cycles` (optional): "Number of cycles taken to generate the proof."
  - Ethproofs verifies the proofs themselves (verifier packages per zkVM) but there is no code path that measures time or cycles independently: `app/api/v0/proofs/proved/route.ts` @ a8f6020 stores `...restProofPayload` as sent.
- **Cost per proof is NOT what the operator paid.** It is computed by Ethproofs from the self-reported time, the cluster's declared GPU count, and a market price index:
  - Blog, "The Ethproofs Prover Personas & GPU Price Indices", Fara Woolf, December 16, 2025, https://ethproofs.org/blog/the-ethproofs-prover-personas-gpu-price-indices : "cost_per_proof = ( num_gpus × selected_gpu_index ) × ( proving_time_ms / 3,600,000 )". Index method: "Query Vast.ai / Filter to RTX 5090 / Filter to host reliability ≥ 99.9% / Include all regions / Collect hourly prices / Use the median". "These indices do not attempt to model: capex amortization / cooling and other facilities / opex costs / geographic electricity pricing / operator-specific margins".
  - Same formula in SQL, `supabase/migrations/0074_cluster-summary-mv.sql` @ a8f6020: `sum(c.num_gpus::double precision * gpi.hourly_price * (p.proving_time::numeric / (1000.0 * 60::numeric * 60::numeric))) / count(p.proof_id) AS avg_cost_per_proof, avg(p.proving_time) AS avg_proving_time`, joined to `proofs_excluding_downtime` with `proof_status = 'proved'`. There is **no time window**: the "avg time" and "avg cost" columns on https://ethproofs.org/clusters are averages over **every proved proof the cluster has ever submitted** (minus blocks inside declared downtime incidents), refreshed every 5 minutes.
  - Price index refresh (`supabase/migrations/0055_fix-gpu-price-index-cron.sql`): weekly cron `'0 0 * * 1'`, `gpu_model TEXT := 'RTX 5090'`, Vast.ai on-demand verified offers, `percentile_cont(0.5)` of `dph_total`.
  - Index value attached to every proof read today: `"gpu_price_index":{"id":45,"gpu_name":"RTX 5090","hourly_price":0.602074,"created_at":"2026-11-16T00:02:00.016926+00:00"}` i.e. **US$0.602074 per RTX 5090 GPU-hour** (week of 16 Nov 2026). Also https://ethproofs.org/api/metrics/gpu-price : `[{"week":"2026-11-16 00:00:00+00","avgGpuPrice":0.602074,"avgProofCost":0.00282949978032279}]`. (The Dec 2025 blog post said "Observed range to date: ~$0.37–$0.47 per GPU-hour".)
- Hardware descriptions (`hardware_description`, `num_gpus`) are free-text / integers entered by the team (`lib/api/clusters.ts` `updateClusterMetadata`), i.e. self-declared.

### 1.1 Cluster table as published (https://ethproofs.org/clusters, fetched 2026-11-20 07:35 UTC)

Exact values from the page's embedded data (`"avg_time"` in ms, `"avg_cost"` in US$; all-time averages as explained above). All 11 active clusters are listed; every one declares NVIDIA RTX 5090s.

| Cluster name (as published) | Team | zkVM + version | ISA | `num_gpus` | `hardware_description` (exact) | Prover type label | Guest | `avg_time` ms (all-time) | `avg_cost` US$ (all-time) | Cluster `created_at` (start of the all-time range) |
|---|---|---|---|---|---|---|---|---|---|---|
| Airbender v3 4x5090 | MatterLabs | ZKsync Airbender v3 0.1.0 | rv32im | 4 | "4x5090" | 1:1 Multi-GPU Cloud | ZKsync OS | 2573.8695866358544 | 0.00175766132244376 | 2026-10-04 |
| Axiom 16x5090 | Axiom | OpenVM 2.1 Preview 2.1.0-preview | rv64im_zicclsm | 16 | "16x NVIDIA 5090s" | 1:1 Multi-GPU Cloud | revm | 3230.162336020341 | 0.00970930375382335 | 2026-04-07 |
| Zilkworm Airbender v3 2x5090 on-prem | MatterLabs | ZKsync Airbender v3 0.1.0 | rv32im | 2 | "2x NVIDIA RTX 5090, AMD Ryzen Threadripper 9960X 24-core, 128GB RAM, on-prem single node" | 1:1 Multi-GPU On-Prem | zilkworm | 3425.753573149189 | 0.00122163279833486 | 2026-10-14 |
| zkDTVM 4x5090 | AntChain OpenLabs | zkDTVM 0.8.0 | rv32im | 4 | "5090" | 1:1 Multi-GPU Cloud | evmone | 4708.366411234655 | 0.00321382694689551 | 2026-08-13 |
| ZisK 2x5090 | ZisK | ZisK 1.4.0-alpha | rv64ima | 2 | "2x NVIDIA 5090 32GB GPUs, AMD Ryzen Threadripper PRO 9965WX 24-Cores" | 1:10 Multi-GPU On-Prem | ziskethone | 5434.767047255783 | 0.00187184676332516 | 2026-07-22 |
| Pico 3.1 4x5090 | Brevis | Pico 3.1.2 | rv64im | 4 | "4x NVIDIA GeForce RTX 5090 32GB GPUs, AMD EPYC 9575F" | 1:1 Multi-GPU Cloud | revm | 5869.483136708049 | 0.00413182993807208 | 2026-10-20 |
| **Airbender v3 1x5090** | MatterLabs | ZKsync Airbender v3 0.1.0 | rv32im | **1** | "1x5090" | 1:1 Multi-GPU Cloud (label; it is one GPU) | ZKsync OS | 6045.515760242804 | 0.0010475230470575 | 2026-10-12 |
| Zisk 4x5090 | ZisK | ZisK 1.4.0-alpha | rv64ima | 4 | null | 1:1 Multi-GPU Cloud | ziskethone | 7220.429375442703 | 0.00627402629151877 | 2025-11-17 |
| Pico 3.1 2x5090 | Brevis | Pico 3.1.2 | rv64im | 2 | "2x NVIDIA GeForce RTX 5090 32GB GPUs" | 1:1 Multi-GPU On-Prem (label) | revm | 8636.325654450262 | 0.00296013868783418 | 2026-11-12 |
| Ziren 4X5090 | ZKM | Ziren 2.0.0 | MIPS | 4 | "Ziren V2 Preview by ZKM" | 1:1 Multi-GPU On-Prem | (none) | 8724.171091287039 | 0.00631130236433739 | 2026-10-18 |
| Succinct Twin Peaks 2x5090 | Succinct | SP1 6.3.1 | rv64im | 2 | "2 x NVIDIA GeForce RTX 5090" | 1:10 Multi-GPU On-Prem | revm | 29066.253194275858 | 0.00949247099435436 | 2026-08-03 |

Grade for every cell: **asserted** (time/cycles/hardware self-reported by each team; cost = Ethproofs formula applied to the self-reported time).
Caveat on "all-time": the Zisk 4x5090 and Axiom rows span many zkVM versions (cluster created Nov 2025 / Apr 2026), so their all-time averages are well above their current figures (see 1.2).

**RISC Zero / Boundless: not found as a live prover.** https://ethproofs.org/teams/risc-zero (fetched 2026-11-20) shows "multi-GPU performance proofs - avg cost - avg time -", "single-GPU performance proofs - ...", "active clusters ... no results". https://ethproofs.org/zkvms lists "R0VM RISC Zero 0 / 12 provers ... 3.0.3 rv32im" under "zkVMs, inactive"; embedded data: `"name":"R0VM" ... "versions":[{"id":16,"zkvm_id":6,"version":"3.0.3","created_at":"2025-09-03T12:54:13.273389+00:00"} ... "activeClusters":0`. No proving time or cost is published for RISC Zero today.
**Jolt: not found.** No zkVM, team or cluster named Jolt on /zkvms, /teams or /clusters (teams listed: antchain-openlabs, axiom, brevis, cysic, lambdaclass, matter-labs, risc-zero, scroll, succinct, zilkworm, zisk, zkm). Jolt appears only as a link title on /learn ("lasso + jolt playlist").
Other inactive zkVM entries: Ceno (Scroll) 0.1, OpenVM 1.4.1, SP1 Turbo 5.2.1, venus (Cysic) 0.1.6, ZKsync Airbender 0.7.0, ZKsync Airbender 100bit 0.7.0.

### 1.2 My own read of the per-proof data (mean, median, cycles, gas) for a fixed window

Data: `GET https://ethproofs.org/api/blocks?page_index=0..11&page_size=100` fetched 2026-11-20 07:39-07:41 UTC (public, unauthenticated endpoint used by the site's own block table). 1,197 blocks returned, 1,196 with `gas_used`: **blocks 26453679..26454875, block timestamps 2026-11-20 03:41:11 UTC .. 07:40:35 UTC (about 4 hours)**. Each block row carries `gas_used`, `transaction_count` and every team's proof with `proving_time` and `proving_cycles`. Script: `crosscut-scripts/blocks_stats.py`, `blocks_fit.py`.

**Gas per block in this window (site-stated `gas_used`):** mean 30,355,017; median 28,826,917; p10 12,610,274; p90 50,706,121; max 59,999,724; min 0. Transactions per block: mean 244.2, median 236. (Sample block row: `{"block_number":26454870,"timestamp":"2026-11-20 07:39:47+00","gas_used":39386121,"transaction_count":290,...}`.)

Per cluster, same window (all **derived** from self-reported per-proof values; "Mcyc/s" = sum of `proving_cycles` / sum of `proving_time`; per-GPU = that / `num_gpus`; cost = `num_gpus × 0.602074 × ms / 3,600,000`):

| Cluster | GPUs (RTX 5090) | n proofs | mean ms | median ms | p90 ms | max ms | mean cycles/block | median cycles/block | cluster Mcyc/s | per-GPU Mcyc/s | cycles per gas | Mgas/s (cluster) | mean cost $ | median cost $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Axiom 16x5090 (OpenVM 2.1.0-preview) | 16 | 1196 | 2375 | 2228 | 3110 | 4199 | 203.8M | 194.6M | 85.82 | 5.36 | 6.71 | 12.78 | 0.006355 | 0.005962 |
| Airbender v3 4x5090 | 4 | 1196 | 2787 | 2765 | 3726 | 5209 | 209.0M | 200.5M | 75.00 | 18.75 | 6.89 | 10.89 | 0.001865 | 0.001850 |
| Zisk 4x5090 (ZisK 1.4.0-alpha) | 4 | 1196 | 3204 | 3112 | 4104 | 5740 | 62.28M | 59.17M | 19.44 | 4.86 | 2.05 | 9.47 | 0.002144 | 0.002082 |
| Zilkworm Airbender v3 2x5090 | 2 | 1196 | 3368 | 3354 | 4447 | 8100 | 151.7M | 143.2M | 45.04 | 22.52 | 5.00 | 9.01 | 0.001127 | 0.001122 |
| ZisK 2x5090 (ZisK 1.4.0-alpha) | 2 | 1195 | 4608 | 4461 | 5893 | 8260 | 62.28M | 59.11M | 13.52 | 6.76 | 2.05 | 6.59 | 0.001541 | 0.001492 |
| zkDTVM 4x5090 | 4 | 1196 | 4751 | 4628 | 6880 | 13054 | 251.7M | 241.0M | 52.99 | 13.25 | 8.29 | 6.39 | 0.003178 | 0.003096 |
| Pico 3.1 4x5090 (Pico 3.1.2) | 4 | 1196 | 5113 | 4917 | 7085 | 13009 | 160.7M | 154.5M | 31.43 | 7.86 | 5.29 | 5.94 | 0.003420 | 0.003289 |
| **Airbender v3 1x5090** | **1** | 1196 | 5960 | 5828 | 8167 | 11913 | 209.0M | 200.5M | 35.08 | **35.08** | 6.89 | 5.09 | 0.000997 | 0.000975 |
| Ziren 4X5090 (MIPS) | 4 | 1192 | 7105 | 6816 | 9810 | 18588 | 223.4M | 211.6M | 31.44 | 7.86 | 7.36 | 4.27 | 0.004753 | 0.004560 |
| Pico 3.1 2x5090 | 2 | 120 (blocks ≡ 0 mod 10 only) | 8295 | 7978 | 12136 | 20461 | 159.6M | 150.8M | 19.24 | 9.62 | 5.34 | 3.60 | 0.002774 | 0.002669 |
| Succinct Twin Peaks 2x5090 (SP1 6.3.1) | 2 | 120 (blocks ≡ 0 mod 10 only) | 29295 | 27060 | 44394 | 112061 | 472.1M | 400.5M | 16.12 | 8.06 | 15.80 | 1.02 | 0.009799 | 0.009051 |

Arithmetic example (Airbender v3 1x5090): sum of cycles / sum of seconds over 1,196 proofs = 35.08 M cycles/s; equivalently mean 209.0M cycles / mean 5.960 s = 35.07 M/s. Cost: 1 × 0.602074 × 5960 / 3,600,000 = US$0.000997.
Sample raw row (Airbender 1x5090): `{"proof_id":31583493,"block_number":26454866,"proof_status":"proved","proving_cycles":282421537,"proving_time":7171,"size_bytes":992764,...}` → 282.4M cycles in 7.171 s = 39.4 M cycles/s on one RTX 5090.
Sample raw row (SP1 6.3.1, 2x5090): `{"proof_id":31583314,"block_number":26454860,"proving_cycles":107959452,"proving_time":9752,"size_bytes":1272546,...}` → 11.07 M cycles/s on two 5090s.

Least-squares fit `t = a + b·cycles` over the same window (derived; shows the fixed per-proof overhead — aggregation/recursion/setup — versus the marginal rate, which is the relevant number for a very long program):

| Cluster | GPUs | fixed term a (s) | marginal rate 1/b (M cycles/s, cluster) | marginal per GPU (M cycles/s) | R² | Largest block in window: cycles, time, rate |
|---|---|---|---|---|---|---|
| Airbender v3 1x5090 | 1 | 2.054 | 53.5 | 53.5 | 0.975 | 494,527,607 cyc, 10.897 s → 45.4 M/s |
| Airbender v3 4x5090 | 4 | 1.188 | 130.7 | 32.7 | 0.947 | 494,527,607 cyc, 4.590 s → 107.7 M/s |
| Zilkworm Airbender v3 2x5090 | 2 | 1.359 | 75.5 | 37.8 | 0.955 | 544,868,213 cyc, 8.100 s → 67.3 M/s |
| Axiom 16x5090 (OpenVM 2.1 preview) | 16 | 1.354 | 199.7 | 12.5 | 0.898 | 644,940,365 cyc, 3.700 s → 174.3 M/s |
| Zisk 4x5090 | 4 | 1.878 | 46.9 | 11.7 | 0.920 | 217,368,697 cyc, 5.142 s → 42.3 M/s |
| ZisK 2x5090 | 2 | 2.637 | 31.6 | 15.8 | 0.926 | 217,351,981 cyc, 7.451 s → 29.2 M/s |
| Pico 3.1 4x5090 | 4 | 1.846 | 49.2 | 12.3 | 0.927 | 408,958,939 cyc, 13.009 s → 31.4 M/s |
| Pico 3.1 2x5090 | 2 | 1.088 | 22.1 | 11.1 | 0.961 | 384,249,058 cyc, 20.461 s → 18.8 M/s |
| Succinct Twin Peaks 2x5090 (SP1 6.3.1) | 2 | 6.924 | 21.1 | 10.6 | 0.985 | 2,288,248,901 cyc, 112.061 s → 20.4 M/s |
| zkDTVM 4x5090 | 4 | 1.163 | 70.2 | 17.5 | 0.946 | 727,891,151 cyc, 9.429 s → 77.2 M/s |
| Ziren 4X5090 | 4 | 2.789 | 51.8 | 12.9 | 0.934 | 704,672,918 cyc, 13.302 s → 53.0 M/s |

Second, independent read (per-cluster endpoint `GET /api/clusters/{id}/proofs?page_index=0&page_size=200`, last 200 proved proofs each, fetched 07:39 UTC; block timestamps 06:58:59..07:38:59 UTC for the every-block clusters, 00:58:35..07:37:47 UTC for the two 1-in-10 clusters): mean / median ms — Airbender 4x 2826 / 2804.5; Axiom 16x 2397 / 2242; Zilkworm 2x 3443 / 3404; Zisk 4x 3272 / 3180; ZisK 2x 4718 / 4519; zkDTVM 4843.7 / 4763.5; Pico 4x 5237 / 5085; Airbender 1x 6106 / 5945.5; Ziren 7308 / 7129.5; Pico 2x 8646 / 8132.5; Succinct 2x 30821 / 27614.5. Consistent with the 4-hour read.

### 1.3 Site-wide aggregates (all provers pooled)

- https://ethproofs.org/api/stats/proofs/daily?days=90 (fetched 2026-11-20): 91 daily rows, 2026-08-22 .. 2026-11-20, 3,343,295 proofs. First row `{"date":"2026-08-22 00:00:00+00","avg_cost":0.00539262717938938,"median_cost":0.00487103096888889,"avg_latency":8992,"median_latency":3554,"total_proofs":17632}`; 19 Nov 2026 row `{"date":"2026-11-19 00:00:00+00","avg_cost":0.00291200209725154,"median_cost":0.00216495775833333,"avg_latency":4723,"median_latency":4073,"total_proofs":64024}`. Derived: last 7 full days (13-19 Nov) proof-weighted mean latency 4,637 ms, median of daily medians 3,852 ms, proof-weighted mean cost US$0.00292; last 30 full days 4,963 ms / $0.00338; 90 days 5,620 ms / $0.00379.
- https://ethproofs.org/api/metrics/summary: `"multiGpu":{"avgLatency":4797.683744245214,"avgCost":0.00296587314826299,...},"singleGpu":{"avgLatency":0,"avgCost":0,...},"multiGpuProverCount":11,"singleGpuProverCount":0` — the site has **no prover registered under its "single-GPU (1:100)" persona**; the one-GPU Airbender cluster is filed under the multi-GPU 1:1 persona.
- Weekly average proving time per zkVM (embedded in https://ethproofs.org/zkvms, "performance trajectory"), ms: OpenVM 2.1 Preview 2,497 (wk of 2026-07-27) → 2,426 (wk of 2026-11-16), 17 weeks; SP1 28,926 (2026-08-03) → 30,019 (2026-11-16), 15 weeks, range 27,832-30,551; ZKsync Airbender v3 2,351 (2026-09-28) → 4,170 (2026-11-16) (the rise coincides with the 1x5090 and 2x5090 clusters joining on 12-14 Oct; this series pools clusters); ZisK 3,913 (2026-10-26) → 4,009; Pico 5,487 (2026-11-09) → 5,541; zkDTVM 5,375 (2026-08-31) → 4,856; Ziren 9,173 (2026-11-02) → 7,427.
- Ethproofs blog, "Ethproofs 2025 Review & 2026 Roadmap", Fara Woolf and Will Corcoran, December 16, 2025, https://ethproofs.org/blog/ethproofs-2025-review-2026-roadmap : "Site-wide metrics (Jan 28 → Dec 17, 2025): Average latency: 16m 44s → ~60s / Average cost: $1.69 → $0.0376"; "Single-GPU proving crossed the one-minute mark / Down from ~16 minutes at launch"; north-star targets "≤10s P99 latency, ≤10kW power, ≤$100k CAPEX, ≤300KiB proofs, and fully open stacks"; "With L1 gas limits expected to rise ~3× in 2026".

### 1.4 Caveats specific to ethproofs

1. Time, cycles and hardware are self-reported; Ethproofs verifies proof validity, not time. `proving_time` "excludes time taken for data fetching".
2. "Cycles" is not one unit across zkVMs: the same blocks are 62M cycles in ZisK (rv64ima, guest "ziskethone"), ~152M in Zilkworm on Airbender, ~160M in Pico (revm), ~204M in OpenVM 2.1 (revm), ~209M in Airbender (ZKsync OS), ~252M in zkDTVM (evmone) and ~472M in SP1 6.3.1 (revm). Precompiles (keccak, secp256k1, bn254, BLS12-381, sha256, modexp) absorb a large and vendor-specific share of the work outside the cycle count, so "cycles/s" on an Ethereum block overstates or understates the rate for plain integer code such as int8 matmul by an unknown factor.
3. The per-GPU rate is not constant in GPU count: Airbender reports 35.1 M cycles/s on 1 GPU but 18.8 M/s per GPU on 4 GPUs (fixed overhead and imperfect scaling at ~200M-cycle jobs).
4. Prover-type labels disagree with behaviour: "ZisK 2x5090" is labelled 1:10 but proved 1,195 of 1,196 blocks; "Pico 3.1 2x5090" is labelled 1:1 but proved only blocks ≡ 0 mod 10 in this window; "Airbender v3 1x5090" is labelled "1:1 Multi-GPU Cloud".
5. All clusters use RTX 5090 (32 GB). No H100/A100/L4/4090 cluster is live on the site today.

---

## 2. Independent / multi-vendor zkVM benchmarks (single-GPU throughput)

### 2.1 Ethereum Foundation zkEVM team (eth-act): `zkevm-benchmark-runs` — the only third-party single-GPU proving data found

- Repos: https://github.com/eth-act/zkevm-benchmark-runs (results; website rendering https://eth-act.github.io/zkevm-benchmark-runs/), https://github.com/eth-act/zkevm-benchmark-workload (harness, `ere-hosts` CLI; README @ a933977179204293dff0025561af0879c78a9e43, 2026-10-30: "This repository benchmarks Ethereum stateless-validator guests across multiple zkVMs"), https://github.com/eth-act/ere ("Unified zkVM Interface & Toolkit").
- Who ran it: the EF zkEVM team (not the zkVM vendors). Method public: Docker images per zkVM via Ere; each result is one JSON file per block/fixture with `proving_time_ms`, `proof_size`, `block_used_gas`, and (execution runs, 2025 data) `total_num_cycles`. README @ 18a98f1: "**Proving**: Measures the time and resources required to generate zero-knowledge proofs for blocks / **Execution**: Measures the time and cycles required to execute blocks within the zkVM (without proof generation)".
- Hardware files (exact): `1xL40s` = `{"cpu_model": "AMD EPYC-Milan Processor", "total_ram_gib": 125, "gpus": [{"model": "NVIDIA L40S"}]}`; `1x4090` = `{"cpu_model": "AMD EPYC 7B13 64-Core Processor", "total_ram_gib": 125, "gpus": [{"model": "NVIDIA GeForce RTX 4090"}]}`; `8x5090` = `{"cpu_model": "AMD EPYC 7B13 64-Core Processor", "total_ram_gib": 503, "gpus": [8 × {"model": "NVIDIA GeForce RTX 5090"}]}`.
- **The single-GPU proving results are no longer at HEAD** (HEAD 18a98f1fbc4e15f3024ba4119156bc9618d26639, 2026-11-02, keeps only `data/proving/8x5090` for zisk-v0.16.1 and `data/executions/1xL40s`). They are in git history. Snapshots read (tarballs of the exact commits, parsed without extraction; script `crosscut-scripts/ethact_load.py`, `ethact_join.py`):
  - `1788b3d4200c04f9d6cb711747c0e9e376edf756` (2025-10-27, "add airbender proving in l40 for mainnet blocks")
  - `335aafc39b39d311d7c737606c1d520c0acc2c50` (2025-12-04, "eest-10M: update sp1 reth")
  - `7c1256a7293c39310863912834a4a6ffae75920e` (2025-12-30, "8x5090: refreshed run 500 mainnet zisk v0.14.0 reth")
- What "proof" means here: the final proof returned by each SDK through Ere (proof sizes: SP1 1.41 MiB, RISC Zero 218 KiB, ZisK 244 KiB, Airbender 1.06 MiB, OpenVM ~0.8 MiB), i.e. **recursion/aggregation to one succinct STARK-type proof is included; no Groth16/PLONK wrap** (sizes are far above a SNARK wrap). The repo does not state the proof kind in words; this is inferred from the published proof sizes.

#### 2.1.a Mainnet blocks on ONE NVIDIA L40S (blocks 23326233-23326262, 30 blocks, mean gas used 21.56M; commit 7c1256a, file `data/proving/1xL40s/mainnet-23326233-23326262/README.md` + per-block JSON)

Exact quotes from the README table (reth guest; columns airbender-v0.1.0 | openvm-v1.4.1 | risc0-v3.0.3 | sp1-v5.2.2 | zisk-v0.13.0):
`| rpc_block_23326261 | 14m 17.45s | 53m 37.88s | 24m 6.73s | 6m 56.96s | 4m 5.74s | 20m 36.95s |` (slowest block) ... `| rpc_block_23326253 | 3m 43.37s | 10m 59.86s | 5m 21.61s | 1m 48.87s | 1m 1.33s | 4m 35.01s |` (fastest block).
ethrex guest (risc0-v3.0.3 | sp1-v5.2.2): `| rpc_block_23326261 | 1h 35m 34.24s | 10m 53.37s | 53m 13.80s |`.
Raw JSON example: `{"name": "rpc_block_23326233", "timestamp_completed": "2025-11-12T20:26:34.818151409Z", "metadata": {"block_used_gas": 11228935}, "proving": {"success": {"proof_size": 1477226, "proving_time_ms": 143874}}}` (sp1-v5.2.2, reth).

| zkVM + version | Guest | n ok / 30 | Run date | Mean prove time | Median | Min .. max | Gas throughput (sum gas / sum time) | Grade |
|---|---|---|---|---|---|---|---|---|
| ZisK v0.13.0 | reth | 30 | 2025-11-12 | 162.6 s | 161.3 s | 61.3 .. 264.6 s | 0.13263 Mgas/s | 3rd-party (EF) |
| SP1 v5.2.2 | reth | 30 | 2025-11-12 | 275.9 s | 264.6 s | 108.9 .. 514.4 s | 0.07815 Mgas/s | 3rd-party (EF) |
| SP1 v5.2.2 | ethrex | 30 | 2025-11-13 | 435.5 s | 416.7 s | 165.7 .. 788.6 s | 0.04951 Mgas/s | 3rd-party (EF) |
| Airbender v0.1.0 | reth | 30 | 2025-10-27 | 503.4 s | 487.9 s | 223.4 .. 857.5 s | 0.04283 Mgas/s | 3rd-party (EF) |
| RISC Zero v3.0.3 | reth | 29 (1 SDK crash) | 2025-11-14 | 932.3 s | 899.4 s | 321.6 .. 1834.9 s | 0.02325 Mgas/s | 3rd-party (EF) |
| OpenVM v1.4.1 | reth | 30 | 2025-11-13/14 | 1641.7 s | 1585.9 s | 659.9 .. 3217.9 s | 0.01313 Mgas/s | 3rd-party (EF) |
| RISC Zero v3.0.3 | ethrex | 24 (6 SDK crashes) | 2025-11-13/15 | 3643.3 s | 3455.4 s | 1832.4 .. 5734.2 s | 0.00608 Mgas/s | 3rd-party (EF) |

Cycle counts were NOT recorded for these 30 blocks. The same repo has execute-only cycle counts for 500 other mainnet blocks (23533500-23533999, mean gas 22.43M; `data/executions/1xL40s/mainnet-23533500-23533999`, run 2025-10-08): cycles per gas (sum cycles / sum gas) = SP1 v5.2.1 reth 19.34 (mean 433.8M cycles/block); ZisK v0.12.0 reth 21.45 (481.2M); RISC Zero v3.0.3 reth 29.18 (654.5M); SP1 v5.2.1 ethrex 58.58 (1.314B); RISC Zero v3.0.3 ethrex 155.17 (3.48B); OpenVM v1.4.0 reports `"total_num_cycles": 0` (not available). Raw example: `{"name": "rpc_block_23533500", ... "metadata": {"block_used_gas": 31234343}, "execution": {"success": {"total_num_cycles": 562259187, "region_cycles": {... "block_execution": 297587714, ...}, "execution_duration": {"secs": 59, "nanos": 924426300}}}}` (sp1-v5.2.1 reth).
**Derived (approximate — cycles/gas taken from a different block range and a neighbouring patch version):** one-L40S throughput on mainnet blocks = Mgas/s × cycles/gas: SP1 v5.2.2 reth 0.07815 × 19.34 = 1.51 M cycles/s; SP1 v5.2.2 ethrex 0.04951 × 58.58 = 2.90 M cycles/s; ZisK v0.13.0 reth 0.13263 × 21.45 = 2.84 M cycles/s; RISC Zero v3.0.3 reth 0.02325 × 29.18 = 0.68 M cycles/s; RISC Zero v3.0.3 ethrex 0.00608 × 155.17 = 0.94 M cycles/s. Airbender, OpenVM: cycles not available → not derivable.

#### 2.1.b EEST worst-case blocks (10M gas each, ~530 fixtures) on ONE L40S — proving time joined to cycle count for the *same fixture and same zkVM version* (commit 7c1256a; `data/proving/1xL40s/10M-gas-limit/<el>/<zkvm>` × `data/executions/1xL40s/10M-gas-limit/<el>/<zkvm>`)

Raw example: `{"name": "test_account_query.py::test_codecopy[fork_Prague-benchmark-gas-value_10M-blockchain_test-fixed_src_dst_False-0 bytes]", "timestamp_completed": "2025-12-19T07:55:08.224173589Z", "metadata": {"block_used_gas": 10000000}, "proving": {"success": {"proof_size": 1477226, "proving_time_ms": 164772}}}` (sp1-v5.2.3 reth, L40S).

| zkVM + version | Guest | GPU | Fixtures joined (crashed) | Run dates | Cycles: median / max | Prove time: median / max | **Sum cycles / sum prove time** | Per-fixture rate: p10 / median / p90 | Linear fit t = a + cycles/r | Grade |
|---|---|---|---|---|---|---|---|---|---|---|
| SP1 v5.2.3 | reth | 1× L40S | 516 (11) | 2025-12-15..22 | 262.1M / 16.57B | 124.4 s / 6905.7 s | **2.369 M cycles/s** | 0.190 / 2.076 / 2.547 | a = 45.0 s, r = 2.557 M/s (R² 0.987) | derived from 3rd-party (EF) |
| SP1 v5.2.3 | ethrex | 1× L40S | 533 (0) | 2025-12-23..26 | 289.3M / 15.01B | 142.9 s / 6288.6 s | **2.299 M cycles/s** | 0.240 / 2.133 / 2.522 | a = 43.7 s, r = 2.476 M/s (R² 0.963) | derived from 3rd-party (EF) |
| ZisK v0.14.0 | reth | 1× L40S | 445 (88) | 2025-12-14..15 | 147.4M / 2.138B | 41.5 s / 593.4 s | **3.600 M cycles/s** | 0.298 / 3.645 / 4.107 | a = 8.2 s, r = 4.023 M/s (R² 0.960) | derived from 3rd-party (EF) |
| ZisK v0.14.0 | ethrex | 1× L40S | 465 (68) | 2025-12-22..23 | 188.3M / 2.141B | 50.5 s / 573.4 s | **3.810 M cycles/s** | 0.408 / 3.689 / 4.151 | a = 6.1 s, r = 4.076 M/s (R² 0.988) | derived from 3rd-party (EF) |
| ZisK v0.14.0 | reth | 8× RTX 5090 | 447 (86) | 2025-12-15 | 148.2M / 2.138B | 11.6 s / 152.8 s | 12.434 M cycles/s (1.55 per GPU) | 0.489 / 12.157 / 17.085 | a = 5.6 s, r = 16.42 M/s (R² 0.770) | derived from 3rd-party (EF) |
| ZisK v0.14.0 | ethrex | 8× RTX 5090 | 465 (68) | 2025-12-15 | 188.3M / 2.141B | 15.1 s / 143.3 s | 14.385 M cycles/s (1.80 per GPU) | 0.670 / 12.447 / 17.244 | a = 4.5 s, r = 17.56 M/s (R² 0.960) | derived from 3rd-party (EF) |
| RISC Zero v3.0.4 | reth | 8× RTX 5090 | 477 (55) | 2025-12-17..18 | 226.2M / 30.18B | 34.1 s / 3204.8 s | 9.211 M cycles/s (1.15 per GPU) | 0.572 / 6.661 / 9.059 | a = 13.5 s, r = 10.26 M/s (R² 0.892) | derived from 3rd-party (EF) |
| RISC Zero v3.0.4 | ethrex | 8× RTX 5090 | 473 (55) | 2025-12-15..17 | 285.4M / 35.55B | 40.9 s / 3715.4 s | 8.579 M cycles/s (1.07 per GPU) | 1.146 / 7.004 / 8.919 | a = 11.2 s, r = 9.314 M/s (R² 0.999) | derived from 3rd-party (EF) |
| ZisK v0.14.0 | reth, 30M gas | 8× RTX 5090 | 393 (140) | 2025-12-12..13 | 405.7M / 2.141B | 23.2 s / 153.4 s | 16.429 M cycles/s | 1.563 / 16.491 / 20.115 | a = 3.3 s, r = 18.34 M/s (R² 0.912) | derived from 3rd-party (EF) |
| ZisK v0.14.0 | reth, 60M gas | 8× RTX 5090 | 321 (215) | 2025-12-10..15 | 600.5M / 2.051B | 36.8 s / 327.7 s | 16.083 M cycles/s | 2.072 / 14.181 / 20.926 | a = 4.1 s, r = 18.01 M/s (R² 0.745) | derived from 3rd-party (EF) |

Older single-GPU runs (commit 1788b3d; proving version and execution-cycle version differ by a patch release, so the join assumes equal cycle counts):

| zkVM + version | GPU | Workload | Fixtures joined (crashed) | Run dates | Sum cycles / sum prove time | Per-fixture median | Linear fit | Grade |
|---|---|---|---|---|---|---|---|---|
| SP1 v5.1.0 (cycles from sp1-v5.2.1) | 1× L40S | EEST 10M, reth | 464 (0) | 2025-08-04..09-16 | **2.273 M cycles/s** | 2.134 | a = 50.8 s, r = 2.612 M/s (R² 0.951) | derived from 3rd-party (EF) |
| SP1 v5.1.0 (cycles from sp1-v5.2.1) | 1× RTX 4090 | EEST 45M, reth | 417 (19) | 2025-08-04..13 | **1.923 M cycles/s** | 1.913 | a = 104.7 s, r = 2.274 M/s (R² 0.737) | derived from 3rd-party (EF) |
| RISC Zero v3.0.1 (cycles from risc0-v3.0.3) | 1× L40S | EEST 10M, reth | 451 (51) | 2025-08-28..09-11 | **0.903 M cycles/s** | 0.793 | a = 256.5 s, r = 1.127 M/s (R² 0.730) | derived from 3rd-party (EF) |

Largest single proofs observed on one L40S: SP1 v5.2.3 reth, 16.57e9 cycles in 6,905.7 s (1.9 h); RISC Zero v3.0.1, max prove time 41,154.6 s (11.4 h) for one 10M-gas fixture.
Execute-only (emulator) speed in the same harness, for scale: SP1 24-26 M cycles/s, ZisK 16-17.5 M cycles/s, RISC Zero 37.7-40.9 M cycles/s (sum cycles / sum `execution_duration`), i.e. on one L40S the SP1 v5.2.3 prover ran at roughly 1/10 of its own emulator speed.

#### 2.1.c Same prover on two GPU set-ups (for GPU-type conversion) — from the same EF repo

| Prover (same version) | Set-up A | Set-up B | Evidence | Ratio | Caveat |
|---|---|---|---|---|---|
| ZisK v0.14.0, EEST 10M, reth, 445 identical fixtures | 1× L40S: sum 34,885 s | 8× RTX 5090: sum 10,139 s | commit 7c1256a | 3.44× faster on 8×5090 (per-fixture median 3.25×; fixtures >60 s: 3.50×) | GPU count and CPU/RAM also differ (EPYC-Milan/125 GiB vs EPYC 7B13/503 GiB); this is far below 8×, so the harness is not GPU-bound or does not scale across the 8 GPUs |
| ZisK v0.14.0, EEST 10M, ethrex, 465 identical fixtures | 1× L40S: sum 43,230 s | 8× RTX 5090: sum 11,449 s | commit 7c1256a | 3.78× (median 3.32×; >60 s: 3.94×) | same |
| SP1 v5.1.0, reth | 1× L40S, EEST 10M: 2.273 M cycles/s (fit 2.612) | 1× RTX 4090, EEST 45M: 1.923 M cycles/s (fit 2.274) | commit 1788b3d | L40S ≈ 1.15-1.18× the RTX 4090 | different fixture sets (10M vs 45M gas) and different host CPUs; 4090 fit is noisy (R² 0.737) |
| Airbender v0.1.0, reth, mainnet | 1× L40S, blocks 23326233-62: 0.04283 Mgas/s (mean 503.4 s at 21.56M gas) | "8x5090", blocks 23533500-999: 0.09009 Mgas/s (mean 248.9 s at 22.43M gas, n=500, run 2025-12-20/21) | commit 7c1256a | 2.10× | different block ranges; the 8-GPU box gives only 2.1×, so this Airbender build very likely used one GPU (not stated in the repo) → would imply RTX 5090 ≈ 2.1× L40S for Airbender v0.1.0 **if** single-GPU; unverified |
| RISC Zero v3.0.3 → v3.0.4, reth, mainnet | 1× L40S: 0.02325 Mgas/s | 8× RTX 5090: 0.22447 Mgas/s (mean 98.7 s, n=471) | commit 7c1256a | 9.65× | patch version differs; different block ranges |
| ZisK v0.13.0 → v0.14.0, reth, mainnet | 1× L40S: 0.13263 Mgas/s | 8× RTX 5090: 0.62425 Mgas/s (mean 35.9 s, n=500) | commit 7c1256a | 4.71× | minor version differs; different block ranges |

#### 2.1.d 8× RTX 5090, mainnet blocks 23533500-23533999 (500 blocks, mean gas 22.43M), EF-run

| zkVM + version | Guest | n ok | Run date | Mean / median prove time | Mgas/s | Cycles (from execution run of neighbouring version, same blocks) | Derived M cycles/s (8 GPUs) |
|---|---|---|---|---|---|---|---|
| ZisK v0.16.1 (HEAD 18a98f1, `data/proving/8x5090/mainnet-23533500-23533999/README.md`) | reth-v1.11.0 | 499 | 2026-03-27 | 16.15 s / 16.11 s (min 4.80, max 34.43) | — | not recorded for this version | not derivable |
| ZisK v0.16.1 (HEAD) | ethrex-33695e2 | 500 | 2026-04-08 (block 23533500 file) | 17.07 s / 17.02 s | — | not recorded | not derivable |
| ZisK v0.14.0 (7c1256a) | reth | 500 | 2025-12-30 | 35.9 s / 36.1 s | 0.62425 | zisk-v0.12.0: mean 481.2M | 13.39 (fit: a = 2.5 s, r = 14.41 M/s, R² 0.968) |
| ZisK v0.14.0 (7c1256a) | ethrex | 500 | 2025-12-20 | 39.8 s / 39.9 s | 0.56375 | none | — |
| RISC Zero v3.0.4 (7c1256a) | reth | 471 (29 crashed) | 2025-12-21/22 | 98.7 s / 97.5 s | 0.22447 | risc0-v3.0.3: mean 643.9M | 6.53 (fit: a = 16.7 s, r = 7.86 M/s, R² 0.980) |
| RISC Zero v3.0.4 (7c1256a) | ethrex | 414 (86 crashed) | 2025-12-22/23 | 240.6 s / 241.5 s | 0.09088 | risc0-v3.0.3: mean 3.412B | 14.18 (fit: a = 11.3 s, r = 14.88 M/s, R² 0.983) |
| Airbender v0.1.0 (7c1256a) | reth | 500 | 2025-12-20/21 | 248.9 s / 246.8 s | 0.09009 | none | — |

HEAD raw example: `{"name": "rpc_block_23533500", "timestamp_completed": "2026-03-27T00:29:04.324441900Z", "metadata": {"block_used_gas": 31234343}, "proving": {"success": {"proof_size": 343580, "proving_time_ms": 20720, "verification_time_ms": 10}}}` (zisk-v0.16.1, reth-v1.11.0, 8x5090).

**Contradiction to record:** EF-run ZisK on 8× RTX 5090 took 16.15 s mean per ~22M-gas mainnet block (v0.16.1, March 2026), while the ZisK team's own Ethproofs cluster reports 3.2 s mean on 4× RTX 5090 for ~30M-gas blocks (v1.4.0-alpha, 20 Nov 2026) and 62M cycles/block versus 481M cycles/block in the EF execution run (ZisK v0.12.0, reth guest). The versions, guest programs (ziskethone vs reth) and deployment (vendor cluster vs EF single-box Docker harness) all differ; the two sources cannot be reconciled from public data. Similarly EF-run Airbender v0.1.0 took 248.9 s on the 8×5090 box (Dec 2025) versus 6.0 s self-reported on one RTX 5090 on Ethproofs for "Airbender v3 0.1.0" (Nov 2026).
