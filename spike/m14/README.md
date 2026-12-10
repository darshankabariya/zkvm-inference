# spike/m14: the pieces of a proof verifier in SP1's guest, for milestone M14

Written 7 Dec 2026. Throwaway code for item 11 of `plan/ROADMAP.md` (decision D-024): what SP1's guest spends
in prover gas on the pieces of a verifier of a tensor-style proof made beside the zkVM. It measures them in
SP1's local executor with gas estimation on; `model/m14_verifier.py` derives from them the gas of verifying a
whole request. Nothing is proved and no GPU is used. Later milestones do not depend on this directory.

Nothing here is a proof system, a tensor prover, or a sound Fiat-Shamir transform. The transcripts and the
Merkle paths are the simplest forms that compute the same thing in the guest and natively; no security claim
is made for any of them.

Results and their commands: `research/runs/M14-exit-test.md`. Summary: `research/log.md`, entry of 7 Dec 2026.

## What is here

| Path | What |
|---|---|
| `verify/` | `no_std` library, the same code in the guest and on the host: three fields (2^61 - 1, KoalaBear with its extension of degree 4, Goldilocks with its extension of degree 2), a sumcheck round, the table of the equality polynomial, two transcripts (a sponge over Poseidon2, a chain of SHA-256), Merkle paths of Poseidon2 and of SHA-256. Its unit tests compare the fields with 128-bit remainders and the schoolbook product. |
| `guest/` | The SP1 program `m14-guest`, four modes: Merkle paths, sumcheck rounds, an inner product with its table of challenges, reading a proof. A separate Cargo workspace with its own lockfile, because it patches `sha2` to reach SP1's SHA-256 precompile. `guest/verify` is a symbolic link to `../verify`, so that the guest's build sees no path outside its folder (`research/evidence/sp1-findings.md`, H10). |
| `host/` | The `m14` command and its tests. Builds the guest through `sp1-build`, makes each input from a fixed seed, runs the guest with `sp1-sdk`'s executor, and checks what the guest commits against the same computation made natively, with SP1's Poseidon2 from `sp1-primitives`. |

Versions: SP1 crates 6.10.0 from crates.io, pinned with `=6.10.0`; `cargo prove` reports commit `d83ed91`.
The SP1 API used here was read in the source at that version (`research/evidence/sp1-findings.md`, H20).

## Run

Prerequisites are in `BUILDING.md`, "Set up". From the repository root:

```
scripts/m14-exit-test.sh                      # the build, the tests, the 44 measurements and the costing
(cd spike/m14 && cargo test --release)        # the same checks at small sizes
```

Single measurements, after `(cd spike/m14 && cargo build --release)`:

```
spike/m14/target/release/m14 plan                       # the 44 commands of `m14 all`
spike/m14/target/release/m14 merkle poseidon2 20 100    # 100 paths of depth 20
spike/m14/target/release/m14 sumcheck kb4 3 poseidon2 1000
spike/m14/target/release/m14 inner gl2 product 20       # 2^20 values against 20 challenges
spike/m14/target/release/m14 proof sha256 16000000      # a proof of 16 MB, hashed with SHA-256
```

Each command runs the guest twice, without the measured thing and with it, and prints one line starting with
`RESULT`: both runs' cycles, prover gas and calls of SP1's precompiles, then the difference over the units.
A difference from the native computation prints `MISMATCH` and exits with code 1.
