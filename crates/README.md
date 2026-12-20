# crates

The Rust code of the prover, as far as it exists. The plan for the whole is `plan/ARCHITECTURE.md`.

The exit tests and runs of the first design's finished milestones that this file names (M0, M2 to M5, M7, M9, M10,
M12 to M14), M18's exit test, `spike/`, `patches/`, `scripts/m5-gpu-verify.sh`, `scripts/m5-guard.sh` and
`tests/m5/change.py` were removed from `main` on 14 Dec 2026, and are at commit `cc8f146` (`research/log.md`, 14 Dec
2026). The crates they ran stay, with their tests; the records of the runs stay under `research/runs/`.

| Crate | What it is | Since |
|---|---|---|
| `model` (`intgpt2-model`) | the integer forward pass of `specs/SPEC-0003-integer-gpt2.md`: `no_std` with `alloc`, no floating point, no dependencies, generic over the model configuration read from the weights file. Every matrix product goes through the trait `Products` (`src/product.rs`) | milestone M1 |
| `claim` (`intgpt2-claim`) | what one run of the guest is about, as bytes: a version, the mode, the model commitment, the semantics identifier, and since milestone M12 one or more requests, each a prompt and a reply (`Batch`; `Claim` is a batch of one). `no_std`, no dependencies. The encoding is written out at the top of `src/lib.rs` | milestone M2; batches since M12 |
| `check` (`intgpt2-check`) | the check of the matrix products of `specs/SPEC-0002-checked-matmul.md` (Draft): arithmetic in the field 2^61 - 1, the seed and the challenges, the three checks, the implementation of `Products` that takes every result from the hints and checks it (`Checked`), the calls of the forward pass that fix the order of the hints, and the recorder that writes the hints; since M7 the digest of the hints, a sponge whose permutation, SP1's Poseidon2, comes in through the trait `Sponge`. `no_std` with `alloc`, no unsafe code; one dependency besides `model`, `sha2` | milestone M3 |
| `host` (`intgpt2-host`, command `intgpt2`) | native command: digests of logits, greedy replies, the model commitment; a threaded implementation of `Products`; since M2 also request files and the native reference for one request; since M3 the witness (the hints of a request) and a native run of the check; since M4 the tamper cases (`src/tamper.rs`): changed inputs, the reason the guest must give for refusing each, and a sweep over changed hints | milestone M1 |
| `guest` (`intgpt2-guest`) | the SP1 program, with `model` as its only model code. Mode plain (design 1): it computes every matrix product itself. Mode checked (design 2): it computes none; it takes each product from the hints and checks it with `check` | milestone M2; mode checked since M3 |
| `sp1` (`intgpt2-sp1`, command `intgpt2-sp1`) | the SP1 side of the host: compiles the guest, runs it in SP1's local executor in either mode and compares what it commits with the native reference; since M4 it also runs the tamper cases through the guest and reads the reason out of the guest's panic (`src/tamper.rs`); since M5 it proves the guest in mode checked (`src/prove.rs`); since M7 it computes the digest of the hints natively with SP1's Poseidon2 (`src/digest.rs`), and the native runs of the check that need it are its commands `check`, `tamper --native` and `sweep` | milestone M2 |
| `verifier` (`intgpt2-verifier`, command `intgpt2-verify`) | verifies one proof file against public inputs only: the request, the model commitment, the semantics identifier, the mode and the identity of the guest program (`program.txt`). No weights, no hints, no SP1 SDK | milestone M5, part A |
| `gemma3` (`intgemma3-model`) | the integer forward pass of a second architecture, `specs/SPEC-0004-integer-gemma3.md` (Gemma 3 text models): `no_std` with `alloc`, no floating point, one dependency, `model`, whose trait `Products`, rounding, tables and arg-max rule it uses. Every matrix product goes through that trait | milestone M10 |
| `guest-gemma3` (`intgemma3-guest`) | the second SP1 program: the guest's steps with `gemma3` as its model code. Its own file and its own verifying key | milestone M10 |
| `verifier-gemma3` (`intgemma3-verifier`, command `intgpt2-verify`) | the verifier a second time: the sources of `verifier`, by symbolic links, built with the second program's `program.txt` | milestone M10 |
| `llama3` (`intllama3-model`) | the integer forward pass of `specs/SPEC-0005-integer-llama3.md` (Draft, Llama 3 text models): `no_std` with `alloc`, no floating point, `model`'s trait `Products`, rounding and tables; no guest of build A of its own: build B proves it | milestone M30 |
| `tensor` (`tensor-verify`, `tensor-prove`) | build B's first slice (`docs/07-stage4-build-b.md`, section 8): the verifier of its tensor proof, `no_std` with `alloc`, and its prover on the CPU. No dependency on SP1 | milestone M15 |
| `tensor-guest` | an SP1 program of its own that runs `tensor-verify`, with its own key. Neither recorded program | milestone M15 |
| `tensor-host` (command `tensor`) | the slice's data from the integer model, `R` from the weights file, the CPU prover's runs, the guest in SP1's executor, its units and the tamper cases | milestone M15 |
| `tensor` (`tensor-full`, `tensor-full-prove`) | one block of GPT-2 124M with build B (`docs/07-stage4-build-b.md`, section 12): the verifier of its tensor proof, `no_std` with `alloc`, which reaches `tensor-verify` for the field, the transcript, the lookup argument's layers, the batching and the openings; and its prover on the CPU, with the tamper cases. No dependency on SP1 | milestone M17 |
| `tensor-full-guest` | an SP1 program of its own that runs `tensor-full`, with its own key. Neither recorded program, nor the slice's | milestone M17 |
| `tensor` (`tensor-model`, `tensor-model-prove`) | a whole request of GPT-2 124M with build B (`docs/07-stage4-build-b.md`, section 12): the verifier of its tensor proof and build B's claim (`SPEC-0001`, section 10), `no_std` with `alloc`, which reaches `tensor-full` for a block's relations and `tensor-verify` for the field, the transcript, the sumchecks, the batching and the openings; and its prover on the CPU, with the tamper cases; since M19 the full request, its cells in files mapped into memory; since M28 an operation library (`model/src/ops`, `model-prove/src/ops`), a model's description (`model/src/desc.rs`) and `R` made by streaming (`model-prove/src/rstream.rs`). No dependency on SP1 | milestones M18, M19, M28 |
| `tensor-model-guest` | an SP1 program of its own that runs `tensor-model`, with its own key. Not the slice's or the block's; recorded since 9 Dec 2026 (`programs/tensor-model-guest`, `tensor-model-verifier/program.txt`); since M28 one program for every model a description names | milestones M18, M19, M28 |
| `tensor-model-verifier` (`tensor-model-verifier`, command `tensor-model-verify`) | verifies one SP1 proof of `tensor-model-guest` against public inputs only: the request, the root `R` of the weights, the model's description (GPT-2 124M's by default; until M28 its nine sizes) and the identity of the guest program (`program.txt`). No weights, no tensor proof, no SP1 SDK | 9 Dec 2026, M28 |
| `tensor-gpu` (program `bench`) | build B's passes for an NVIDIA card, checked against the host's build of the same code, which its tests hold to `tensor-prove`, and timed (`tensor-gpu/README.md`). No SP1; run on one L40S and one H200 (milestone M16) | roadmap item 13 |
| `tensor-card` | the passes of the whole request's prover on an NVIDIA card (`cuda/card.cu`), taken by `tensor-model-prove` through its trait `Engine`, with a host build of the same code (`include/card/`, `ffi/host.cpp`) that its tests hold to the CPU prover, word for word. No SP1 | milestones M20, M21 |

Milestone M10 added the second architecture; "A second architecture" near the end of this file says what it
added and what it left alone. Everything between here and there describes the first program, the integer
GPT-2, and holds for the second unless that section says otherwise. Milestone M12 changed both programs:
the check passes over a weight matrix in another order, and one run may hold several requests. "Stage 2
complete" at the end of this file says what changed; the sections before it describe one request, which
is a batch of one, and name the few places where the texts of M12 differ.

What has been proved: at part A of milestone M5, the checked guest on a synthetic model with random
weights, with SP1's CPU prover; at part B the same guest on GPT-2 124M, a request of 16 + 16 tokens and
one of 64 + 64, with SP1's CUDA prover on a rented GPU; and at milestone M6 the full request of 512 + 512
tokens in the same way, once ("Proving and verifying" below). Milestone M6 changed nothing here but one doc
comment of `host`.
**No security claim is made for any of this.** In particular nothing is claimed for the check of mode
checked: `SPEC-0002` is a draft that nobody has reviewed, and whether a wrong hint can pass has not been
worked out. The tests show that honest hints pass and that the changed inputs they try are refused, each
for the reason it should be (milestone M4, "Tamper tests" below). They show nothing about changes that
were not tried.

## Four Cargo workspaces

| Workspace | Members | Why separate |
|---|---|---|
| the top-level `Cargo.toml` | `model`, `claim`, `check`, `host` | plain Rust, builds in seconds, needs nothing of SP1 |
| `guest/` | `guest`; and `model`, `claim` and `check` a second time, through links (see the next section) | compiled for `riscv64im-succinct-zkvm-elf` by the Succinct toolchain, and patches `sha2` so that SHA-256 goes through SP1's precompiles, in the guest's own code and in `check`. The patch must not reach the host, whose unpatched `sha2` computes the native values |
| `sp1/` | `sp1` | needs the SP1 SDK, a large build that needs `protoc`, and the Succinct toolchain: its build script compiles `guest/` with `sp1-build`, using the versions of `guest/Cargo.lock` (`--locked`) and writing the paths of this machine under fixed names (see the next section) |
| `verifier/` | `verifier` | needs SP1's crate `sp1-verifier` and the crates below it, which build with plain Rust: no SDK, no `protoc`, no Succinct toolchain. Kept out of the top-level workspace so that `cargo test` there stays free of SP1, and out of `sp1/` so that whoever verifies does not build a prover |

Since milestone M10 there are two more of the same kinds: `guest-gemma3/`, built like `guest/`, and
`verifier-gemma3/`, built like `verifier/` ("A second architecture" below). Since milestone M15 there are three
more, for build B's first slice, which no recorded program uses: `tensor/`, `tensor-guest/` and `tensor-host/`
("Build B's first slice" at the end); for roadmap item 13, `tensor-gpu/` ("The bench of item 13" at the end); and
since milestone M17 one more, `tensor-full-guest/` ("One block of GPT-2 with build B" at the end), beside two more
members of `tensor/`; and since milestone M18 one more, `tensor-model-guest/` ("A whole request of GPT-2 with build
B" at the end), beside two more members of `tensor/`; and since milestone M20 one more, `tensor-card/`
("The prover on a card" at the end); and since 9 Dec 2026 one more, `tensor-model-verifier/`, built like
`verifier/` ("Build B's recorded program and its verifier" at the end).

SP1 crates are pinned with `=6.10.0` (`sp1-zkvm` in the guest, `sp1-sdk` and `sp1-build` in `sp1/`,
`sp1-verifier`, `sp1-hypercube`, `sp1-primitives` and `sp1-recursion-executor` in `verifier/`), the
release installed with `sp1up --version v6.10.0` (commit `d83ed91`). The SP1 API used was read in the
source at that tag (`research/evidence/sp1-findings.md`, sections H8 to H12).

## The guest program and the folder of the checkout

Cycle counts and prover gas are figures of one program, and SP1's prover gas depends on the addresses
the code of that program lies at. So a clean checkout in any folder must build the program the records
were made with. Two things in the build see to that:

- `sp1/build.rs` passes two `--remap-path-prefix` flags to the compiler of the guest. In the file names
  that the compiler writes into the program for its panic messages, cargo's home, where the sources of
  the registry crates lie, becomes `cargo-home`, and the repository root would become `zkvm-inference`.
- `guest/` reaches `model`, `claim` and `check` through three symbolic links of those names in its own
  folder (`guest/model` is a link to `../model`, and so on), not by the paths `../model`. The three
  crates then lie inside the guest's workspace. Cargo gives their files to the compiler by relative
  paths, so the program names them `model/src/forward.rs` and the like, and the hash that cargo hands
  the compiler for each crate, which ends up in the names of the symbols, no longer depends on the
  folder. Cargo also counts the three as members of the guest's workspace, which is why
  `guest/Cargo.toml` repeats the `[workspace.package]` keys of the top-level `Cargo.toml`. They are
  still members of the top-level workspace by their real paths, and the top-level workspace still
  needs nothing of SP1.

Why it matters: built without the two, the program differed from folder to folder, and the same request
reported a gas figure one unit apart in two checkouts, with the same cycle count (the two figures
measured, their difference derived: `research/runs/M3-exit-test.md`, section 8; what was read in SP1's
source is in `research/evidence/sp1-findings.md`, section H10).

```
crates/sp1/target/release/intgpt2-sp1 program
```

prints one line about the guest program the command was built with: `bytes` and `sha256`, the size and
the SHA-256 of its ELF file. Compare the line with the one in the transcript: if it is the same, the
checkout runs the recorded program. The exit test of M3 and `scripts/m3-extra-runs.sh` print the line.

What is known and what is not:

- The line is the same in every folder of the transcript: its two clones, which lie in folders with
  paths of different lengths, and a third folder with a longer path still (measured;
  `research/runs/M3-exit-test.md`, sections 2, 5 and 8). So is the prover gas of each request that more
  than one of them ran.
- This is not SP1's reproducible build, which compiles in Docker, and nothing was tried on another
  machine, operating system or build of the toolchain. The program's verifying key, SP1's identity of a
  program, is computed since milestone M5: its hash is in `verifier/program.txt`, and
  `sp1/tests/program.rs` requires it to be what `intgpt2-sp1 vkey` prints.
- The links are symbolic links in the repository. A checkout on a system that does not make them, as
  git on Windows may not, does not build the guest; that was not tried either.

`sp1/tests/program.rs` holds the build to what one checkout can show: the program must not contain the
repository root, the home directory, cargo's home or rustup's home as a string; it must name the
sources of the three crates by their place in the guest's workspace and those of the registry crates
under `cargo-home`; the three links must be there; and the `[workspace.package]` keys of the two
workspaces must be equal.

Milestone M4 changed the host side only, and its exit test stopped unless the `PROGRAM` line was the one
of the record of milestone M3. Milestone M7 changed the program, in steps whose `PROGRAM` lines its record
has (`research/runs/M7-exit-test.md`); since then the exit tests of M4, M5 and M7 stop unless the line is
the one of `verifier/program.txt`. The line numbers of the guest's sources are part of the program, in the
messages of its panics, so a change to `guest/`, `model/`, `claim/` or `check/` that moves a line can
change the program even if it changes no instruction. A feature of the guest (`hints-keccak`, the variant
M7 measured) builds another program; `sp1/build.rs` turns one on only when `INTGPT2_GUEST_FEATURES` names
it.

## What the guest does

Input, from SP1's input stream: the claim as bytes, then the weights file, then, in mode checked only, the
hints. The guest stops with a panic, which SP1 reports as exit code 1, unless

1. the claim is well formed and names the semantics `intgpt2-v1`;
2. the SHA-256 of the weights file equals the model commitment in the claim, and the file is a valid
   weights file (SPEC-0003, section 5.3);
3. at every reply position the reply token is the top token of the logits at the position before, for the
   forward pass over the prompt followed by the reply (`specs/SPEC-0001-claim.md`, section 3);
4. in mode checked: the hints have exactly the number of values the request implies, every hinted product
   passes its check, and every hint is used (SPEC-0002, sections 4 and 8).

Then it commits, as public values, the claim byte for byte as it read it, followed by 32 bytes: a digest
of the logits it compared, position after position. Since milestone M7 that is the digest of
`SPEC-0002`, section 6, the sponge over SP1's Poseidon2 precompile that also gives the digest of the hints;
until then it was the SHA-256 of the logits as little-endian int32. **That digest is a test aid**: it lets a
test compare the guest's logits with the native ones bit for bit (`intgpt2-sp1` computes the same digest of
the native logits, and prints their SHA-256 beside it, by which the records name them). It is not part of
the claim of SPEC-0001 and would be dropped from a prover. In mode checked the guest also writes the digest
of its hints on its standard error, a line `hints digest` with 64 hexadecimal digits, once it has computed
it; the host compares it with its own (`intgpt2_sp1::digest::guest_hints_digest`). That line is a test aid
too and not part of the public values.

Why the guest stopped reaches the host in three ways, which the tamper tests of milestone M4 read
together (`sp1/src/tamper.rs`; what was read in SP1's source is in
`research/evidence/sp1-findings.md`, section H11):

| What | Where the host finds it |
|---|---|
| the exit code: 1 for a panic, which is how every requirement above fails; 3 if SP1 itself halts the guest for reading past its input, which happens when the claim says mode checked and there is no third input | SP1's report, **only when gas estimation is on**. Without it the report says 0 whatever the guest did, so `Run::exit_code` gives nothing for such a run |
| the message of the panic and the source file that raised it | the guest's standard error, of which SP1 hands over the last 2 KiB; `parse_panic` reads it |
| nothing committed | the public values of the run are empty: the guest commits as its last step |

| Requirement that fails | Message of the panic | Raised in |
|---|---|---|
| the first input is a claim | `the first input is not a claim: ` and why (`Short`, `Trailing`, `Mode`, ...) | `src/main.rs` |
| the claim names the semantics `intgpt2-v1` | `the claim names a semantics identifier this program does not implement` | `src/main.rs` |
| the SHA-256 of the weights file is the commitment | `the SHA-256 of the weights file is not the model commitment` | `src/main.rs` |
| the file is a valid weights file | `the weights file is not valid: ` and why | `src/main.rs` |
| the hints are a whole number of 32-bit values | `the hints are not a whole number of aligned 32-bit values` | `src/main.rs` |
| the hints have the number of values the request implies | `the hints do not have the length the request implies: Length { expected: Some(N), found: M }` | `src/main.rs` |
| every hinted product passes its check | `mode checked rejects: Check { request: N, kind: K, block: B, head: H, position: T }`: the first check that fails, with its request (0 for one request; the field is there since milestone M12), its product, block, head and position. The output head reports as block `n_layer` | `check/src/checked.rs` |
| token ids and the number of positions are ones the model accepts | `a token id or the number of positions is outside what the model accepts: ` and which | `src/main.rs` |
| every reply token is the top token of the logits before it | `a reply token is not the top token of the logits before it`. The message does not say which token; the native run does | `src/main.rs` |

Two more messages exist and no input reaches them in this guest: hints left over after the forward
pass, and a product asked for out of order. The number of hints is required first, and the forward
pass of a request takes exactly that many. `check/tests/synthetic.rs` reaches both natively by driving
the check directly.

Things to know about it:

- The forward pass runs over all `P + R` positions, in three calls of `Model::extend`: positions `0` to
  `P - 2` without the output head, positions `P - 1` to `P + R - 2` with it, and the last position without
  it (`intgpt2_check::calls`; two calls if the prompt has one token). The last reply token predicts
  nothing, so SPEC-0001 does not need the pass at its position; it is made all the same, so that a request
  has the positions that the yardstick and `model/designs.py` count.
- The mode is a field of the claim and so of the public values. It says how the guest computed, not what
  is claimed. In `src/main.rs` it chooses the implementation of `Products`, and with it what the guest
  reads; the forward pass is the same code in both modes and does not know which one runs.
- Mode checked, in the order of `plan/ARCHITECTURE.md`, "Data flow": the guest reads all hints as one
  buffer, looks at it as 32-bit values (`as_i32s`, which since milestone M7 comes before the digest) and
  hashes them into one digest; only then does it derive the seed of its challenges, from the
  model commitment, the semantics identifier, the prompt, the reply and that digest; then the forward
  pass runs with every product taken from the hints and checked. The pass over a weight matrix is made
  once, at the first product with that matrix, and the running sums of the attention checks go on from
  one call of the forward pass to the next (`check/src/checked.rs`).
- The hints are read where they lie: the guest looks at the input buffer as 32-bit integers, with one
  `unsafe` block (`as_i32s` in `src/main.rs`) that checks length and alignment first. SP1 reads an input
  buffer to an address that is a multiple of eight.
- The encoding of the claim is the one of this build (`claim/src/lib.rs`). SPEC-0001 leaves the encoding
  of the public inputs open. The encoding and the order of the hints are in SPEC-0002, section 8.

## Cycle tracking

The guest prints marker lines for SP1's cycle tracker, and `intgpt2-sp1` prints the totals as `REGION`
lines: cycles and number of entries per region. `sp1-sdk` needs its feature `profiling` for this, which
`sp1/Cargo.toml` turns on. Each marker is one `write` syscall of a constant string; a region with nothing
in it has 6 cycles (measured: the region `empty` of every run).

| Region | What it covers |
|---|---|
| `hash-weights` | SHA-256 of the weights file |
| `load-weights` | `Model::new`: the validity rules and decoding the int32 arrays |
| `hash-hints` | mode checked: the digest of all hints, by SP1's Poseidon2 since milestone M7 (SHA-256 before) |
| `derive-seed` | mode checked: the hash that gives the seed of the challenges |
| `forward` | the calls of the forward pass; the groups below lie inside it |
| `product-1-attn` to `product-7-head` | the seven kinds of matrix product of SPEC-0003, section 7: every call of `Products`. In mode plain a call computes the product. In mode checked it copies the result from the hints and checks it; the next three groups lie inside these regions, and what is left of a product region is the sums of the check |
| `take-1-attn` to `take-7-head` | mode checked: copying the hinted values of a product into its output |
| `challenges-1-attn` to `challenges-7-head` | mode checked: deriving the challenge vectors of a check, at the first product that needs them |
| `weight-pass-1-attn`, `-4-proj`, `-5-fc`, `-6-mlp-proj`, `-7-head` | mode checked: the one pass over a weight matrix, made at the first product with that matrix |
| `other-embedding` | from the start of a call of the forward pass to its first product: embedding, first LayerNorm, quantise |
| `other-after-1-attn` to `other-after-7-head` | from the end of a product of that kind to the start of the next product, or to the end of the call. After the scores of a head, for example, come requantisation, the exp table and the normalisation, until the mix of that head starts |
| `argmax` | the arg-max rule at the reply positions |
| `logits-digest` | the test aid, by SP1's Poseidon2 since milestone M7 (SHA-256 before) |
| `commit` | writing the public values |
| `empty` | nothing: two markers one after the other |

`model/m2_guest.py` turns these lines into the figures the documents quote for mode plain, and
`model/m3_checked.py` for mode checked. `model/guest_loops.py` prints the inner loops of the products
and of their checks as the compiler left them in the guest.

## Commands

From the repository root. The first block needs nothing of SP1; `out/gpt2-int.bin` needs
`scripts/m1-setup.sh` first.

```
cargo test                      # model, claim, check, host; with overflow checks
cargo test --release
cargo build --release
target/release/intgpt2 digests --weights out/gpt2-int.bin --tokens tests/prompts/prompts.tokens.txt --layers
target/release/intgpt2 greedy  --weights out/gpt2-int.bin --tokens tests/prompts/prompts.tokens.txt --new 16
target/release/intgpt2 commit  --weights out/gpt2-int.bin
target/release/intgpt2 make-request --weights out/gpt2-int.bin --tokens tests/prompts/prompts.tokens.txt --id p01 --prompt 16 --new 16
target/release/intgpt2 request --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt
target/release/intgpt2 witness --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --out out/m3/hints-16x16.bin
```

`make-request` prints a request file: the first 16 tokens of sequence `p01` as the prompt, and the greedy
reply of 16 tokens that the model writes to them. `request` prints the native reference for a request
file: the digest of the logits at the reply positions, and whether the reply is the greedy reply.
`witness` is the native run that produces the hints of mode checked: it makes the calls of the forward
pass that the guest makes, computes every matrix product on all cores, and writes the results in order
as little-endian int32 (the folder of `--out` must exist: `mkdir -p out/m3`). Its line `hints values N
bytes B sha256 S` names the hints by the SHA-256 of their file, which is not the digest of SPEC-0002.
The commands `check`, `tamper` and `sweep` of this program until milestone M7 need the digest of the
hints, SP1's Poseidon2 since then, and moved to `intgpt2-sp1` (next block); asked for them, `intgpt2` says
so.

The second block needs the SP1 toolchain and `protoc` (`BUILDING.md`, "Set up"):

```
(cd crates/sp1 && cargo test --release)     # the guest against native on the synthetic models, both modes; a few seconds once built
(cd crates/sp1 && cargo build --release)
(cd crates/verifier && cargo test --release)                # the verifier without a proof; needs nothing of this block's tools but Rust
crates/sp1/target/release/intgpt2-sp1 check  --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --hints out/m3/hints-16x16.bin
crates/sp1/target/release/intgpt2-sp1 tamper --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --native
crates/sp1/target/release/intgpt2-sp1 sweep  --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --per-kind 2
crates/sp1/target/release/intgpt2-sp1 digests > tests/vectors/digests.txt   # the digests the Python oracle and the top-level tests read
crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt
crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt --mode checked --hints out/m3/hints-16x16.bin
crates/sp1/target/release/intgpt2-sp1 tamper --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt   # the tamper cases in the guest; 670 s in the recorded run
crates/sp1/target/release/intgpt2-sp1 program   # which guest program this is: see the section above
python3 -I model/guest_loops.py             # the inner loops of the guest, from its disassembly
```

The exit tests of M2 to M5, which ran these commands on GPT-2 124M with their checks and derived figures, are at
commit `cc8f146`.

`check` runs natively, on one thread, what the guest does with a hints file in mode checked, with the
digest of the hints computed as the guest computes it, and prints that digest, the seed and how many
multiply-accumulates the checks took (the line `CHECKED`); it exits non-zero if a check fails. `tamper
--native` and `sweep` are the native side of the tamper tests ("Tamper tests" below): `tamper --native`
prints one line `NATIVE` per case, `sweep` changes hinted values one at a time (`--all`, `--sample N`, or
`--per-kind N` for N values of each of the seven kinds of product; `--seed S` for another sample) and
prints `SWEEP` lines. None of the three runs the guest. `digests` prints `tests/vectors/digests.txt`.

`execute` runs the guest on the request, computes the native reference and compares the committed claim,
the verdict on the reply and the digest of the logits; in mode checked also the digest of the hints that
the guest wrote on its standard error; any difference prints `MISMATCH` and exits non-zero. With `--mode checked` the guest gets the hints of `--hints`, or, without that option, hints
made by a native run inside the command; before the guest runs, the command runs the check natively on
the same hints. Add `--no-gas` for the bare executor, which needs far less memory and reports no cycle
count and no exit code: the command then says so, and what tells that the guest ran to its end is the
comparison of its public values. Run times and memory of the runs on GPT-2 124M, measured on the development machine, are in
`research/runs/M2-exit-test.md` (mode plain: sections 2 and 4) and `research/runs/M3-exit-test.md` (mode
checked: sections 2 and 4); `RESULTS.md` has the tables.

The tests of `model`, `claim`, `check` and `host` read the vectors and synthetic models under `tests/`;
they need no download. So do the tests of `sp1`, which run the guest on the three synthetic models. In
mode plain: every request accepted, with the digest of the logits equal to the native one, and the
claims the guest must refuse (a wrong reply token, another commitment, a changed weight byte, another
semantics identifier, a token id outside the vocabulary, too many positions, bytes that are not a
claim). In mode checked: every request accepted with the digest of mode plain and of the native run; one
wrong hinted value, at a place in each kind of product, makes the guest fail; and the hints the guest
must refuse (none, too few, too many, not a whole number of values, those of another request, honest
hints for a reply that is not the greedy reply). `sp1/tests/tamper.rs` holds the tamper tests of
milestone M4 on the synthetic models, which also ask for the reason of each refusal (next section). A
third file of tests, `sp1/tests/program.rs`, is about the guest program as built and runs nothing in
the executor (see "The guest program and the folder of the checkout").

## Tamper tests (milestone M4)

From a request that the guest accepts in mode checked, one thing is changed, and the guest must stop
for the reason that the change implies. **A case that passes shows that this change was refused. It
shows nothing about changes that were not tried, and no security claim follows from it.** Nothing is
proved: this is SP1's local executor.

A case passes only if the native run of the guest's steps refuses it for the expected reason, the
guest ends with exit code 1, it commits no public values, and its panic is raised in the expected
source file with the expected message, word for word. A guest that stops for another reason does not
pass, and neither does one that crashes (`sp1/tests/tamper.rs`,
`a_stop_for_another_reason_does_not_pass`).

`host/src/tamper.rs` makes 29 cases from a request (`Base::cases`), cheapest first for the guest:

| What is changed | Cases | What must refuse | What the case shows, and what it does not |
|---|---|---|---|
| one byte of the weights file, the claim as it was (first, middle, last byte) | 3 | the commitment | The SHA-256 of the file is no longer the commitment of the claim, and the guest stops there, before it loads the file, reads a hint or makes a check. It does not show that a changed model is refused as such: see the last row but one |
| the hints as a whole: one byte short, one value short, one value long | 3 | the count of the hints | The guest stops after hashing the hints and before any check |
| one hinted value: the first; the last; one of each of the seven kinds of product, at places spread over blocks, heads and positions; one change that leaves every later value as it was | 10 | the check of that product, block, head and position | The place of a value in the order of SPEC-0002, section 8, says which check must fail, and the guest names exactly that one. The absorbed change is rounded away by the requantisation: the operands of every product, the residual stream and every logit stay as they were (`downstream`), so a guest without the check would compute the same reply. Only the check notices it |
| two hinted values exchanged: two neighbours, and two far apart | 2 | the check of the first of the two | |
| a prompt token, the hints as they were (first and last prompt token) | 2 | product 1 of block 0 at that position | The first check that has the token's position among its operands fails |
| a reply token, the hints as they were (first, middle, last reply token) | 3 | product 1 of block 0 at the position the token is the input of | The last reply token is the input of the last position, which predicts nothing and which the guest processes all the same; its check is the one that fails |
| a prompt token, with hints made again by the witness for the changed prompt | 1 | the top-token rule | Every check passes, because the hints are the products of the changed request, and the reply is not the greedy reply to the changed prompt. If the model gives the same reply to the changed prompt, the claim is true and the guest accepts it: the case then has the name `another-prompt-with-the-same-reply` and must be accepted (two of the three synthetic models are like that) |
| a reply token, with hints made again (first, middle, last) | 3 | the top-token rule | The rule alone refuses a changed last reply token: no position that predicts a reply token reads it |
| one weight, **and the commitment of the claim set to the SHA-256 of the changed file**, hints made again | 1 | nothing: the guest accepts | A limit, not a rejection. This is a claim about another model, and every requirement of the guest is met. The public values carry the other commitment. Only whoever compares the commitment with the published one can refuse it: the verifier of milestone M5, not the guest |
| nothing: the control | 1 | nothing: the guest accepts | The honest request passes under the same harness, with the cycles of the record of milestone M3 |

The sweep is wider and native: on each synthetic model, every hinted value of one request is changed
in four ways (plus one, minus one, one bit flipped, another 32-bit word), one value at a time, and the
native check must reject each changed set of hints with the check of the value's place
(`host/tests/tamper.rs`; `intgpt2-sp1 sweep --all` prints the counts). The native check and the guest are
the same crate, `check`, compiled twice, which is why a native sweep says something about the guest.
It is still not a run of the guest, so a seeded sample of 96 changed values per synthetic model goes
through the guest as well (`sp1/tests/tamper.rs`; the seed is `SWEEP_SEED` in `host/src/tamper.rs`).

`intgpt2-sp1 tamper` prints one line per case: `CASE`, its number, `pass` or `FAIL`, its name, the
change, the expected reason, the reason the native run found, what the guest did, and the cycles and
prover gas the guest ran before it ended. The last line, `TAMPER`, has the counts.
`model/m4_tamper.py` derives figures from those lines. On GPT-2 124M the cases are the exit test of
milestone M4: `scripts/m4-exit-test.sh`, recorded in `research/runs/M4-exit-test.md`.

What a failed run ends with is a panic, exit code 1, for every requirement of the guest. SP1 has
another code, 3, for a prover's bad input, and a comment in its source on what should use it. It was
decided on 23 Nov 2026 that this guest keeps exit code 1 (`plan/DECISIONS.md`, D-010, which settled
P-9); the reading is in `specs/SPEC-0002-checked-matmul.md`, section 14, and
`research/evidence/sp1-findings.md`, section H11, which also says what a verifier must require of the
exit code.

## Proving and verifying (milestone M5)

Part A, 22 Nov 2026, on one laptop, at no cost: a run on a synthetic model with random weights, proved with
SP1's CPU prover. It says nothing about GPT-2 and does not predict a GPU. Part B, made on a rented GPU machine
on 22 Nov 2026 and recorded on 23 Nov 2026: the request of 16 + 16 tokens of GPT-2 124M, proved with SP1's
CUDA prover on one NVIDIA L40S, 1048.124 s of proving, 1,272,787 bytes, accepted here (measured); and, in a
second run the same day, the request of 64 + 64 tokens, 1441.584 s and 1,273,171 bytes, accepted here too
(measured). Milestone M6, on a rented machine of the same kind on 23 Nov 2026: the full request of 512 + 512
tokens, 6358.076 s of proving and 1,276,755 bytes, accepted here, and the same 10 changed cases of it refused
(measured; `research/runs/M6-exit-test.md`), with the same program, commands and scripts. One proof of each
request. **No security claim is made for any of them.** Commands, output and figures:
`research/runs/M5-exit-test.md` and `research/runs/M6-exit-test.md`; what was read of SP1 for it:
`research/evidence/sp1-findings.md`, section H12.

### The command that proves

```
crates/sp1/target/release/intgpt2-sp1 prove --weights FILE --request FILE --hints FILE --proof OUT
    [--prover cpu|cuda|mock] [--kind compressed|core] [--count] [--log] [--any-program] [--unchecked]
```

Mode checked only. In this order it

1. refuses to start unless the guest it was built with is the recorded program: size and SHA-256 of the ELF
   file against `verifier/program.txt`;
2. runs the check of the hints natively, as `execute` does, and stops if that rejects: a guest that stops
   proves nothing about the request;
3. with `--count`, runs the guest in SP1's executor for its cycles and prover gas, which SP1's provers do
   not report;
4. sets up the key, proves, and asks SP1's own client about the proof once;
5. writes the proof file (`bincode`, what `SP1ProofWithPublicValues::save` writes), before anything is
   concluded from it, so that a proof that took hours is not lost to a check that fails;
6. requires the key to be the recorded one, SP1's client to accept, and the public values to be the claim and
   the digest of the logits of the native run; prints the public values in hexadecimal and one `RESULT prove`
   line: prover, kind, mode, sizes, cycles and gas or `not-counted`, seconds for building SP1's client, for
   the key, for proving and for the one verification, the peak resident memory of this process, the size of
   the proof and of the public values, and the hash of the verifying key.

Defaults: the CPU prover, a compressed proof. `--log` shows SP1's progress log. `--prover cuda` needs a build
with `--features cuda` on x86-64 Linux; there SP1's GPU server is another process, whose memory is not in
`peak_rss_bytes`. The command says so, and on Linux reads the peaks of its children from `/proc` when the
proof is made. That was seen on the GPU machine: the line `memory: child process sp1-gpu-server`
(`research/runs/M5-exit-test.md`, part B). Processes that the server starts are not its children and are not
read.
`--prover mock` makes SP1's mock, which is no proof, and the line about its file says so; it exists to try
the command.

Two options and a command exist only for the tests of the verifier, which must refuse what they make:
`--any-program` (step 1), `--unchecked` (step 2, and it writes the proof of a run that stopped), and
`prove-elf --elf FILE [--u32 N]...`, which proves another program on a list of numbers.

`intgpt2-sp1 vkey` makes SP1's verifying key of the guest and prints the text of `verifier/program.txt`.

### The verifier

```
crates/verifier/target/release/intgpt2-verify --proof FILE --request FILE --commitment HEX
    [--semantics ID] [--mode checked|plain]
```

`crates/verifier` (`src/lib.rs`) works in two steps. `open`: is this a compressed SP1 proof that a run of the
recorded program ended with exit code 0 and committed these public values? `compare`: are the public values
exactly the claim the caller expects, followed by a digest of 32 bytes? The digest is the guest's test aid;
it is reported and nothing is required of it. The last line is `VERIFIED`, or `REFUSED` with a word and the
reason; the exit code is 0, 1, or 2 if the command could not start.

| Word | Why the proof is refused |
|---|---|
| `request` | the request file names another commitment or semantics identifier than the caller passed: there is nothing to verify against |
| `file` | the bytes are not a proof file, or not the one encoding of what they say; a file with a TEE signature |
| `version` | another version of SP1's circuits |
| `kind` | a core, PLONK or Groth16 proof: SP1's verifier crate verifies compressed proofs here |
| `shape` | no recursion public values of the right number; a mock looks so |
| `program` | the hash of the verifying key is another one |
| `exit-code` | the run that was proved did not end with exit code 0 |
| `public-values` | the public values in the file are not those the proof commits to |
| `proof` | SP1's verifier rejects the proof, or panics on it |
| `not-a-claim` | the public values are not a claim and a digest |
| `claim-mode`, `claim-commitment`, `claim-semantics`, `claim-prompt`, `claim-reply` | the proof is about another claim, and in this it differs |

SP1 keeps the hash of the key, the exit code and the digest of the public values in the proof's own
(recursion) public values. The verifier reads them to name the reason; SP1's verifier checks all three
again, with the proof, and has the last word. `--commitment` is required and is not taken from the request
file: whoever made the request chose that one.

What it needs. SP1's crates `sp1-verifier`, `sp1-hypercube`, `sp1-primitives` and `sp1-recursion-executor`,
210 packages in its lockfile against 516 in that of `crates/sp1` (counted in the recorded run); no SP1 SDK,
no prover, no `protoc`, no Succinct toolchain, no guest. It compiled in 20.21 s in the recorded run, with
the crates already downloaded (measured). The recursion programs SP1 allows are fixed by the Merkle root of
their keys, which is compiled into SP1's crate; nothing is fetched when the command runs.

`verifier/program.txt` is the program an accepted proof must be about: the release of SP1, the size and
SHA-256 of the guest's ELF file, and the hash of its verifying key in two notations. A proof does not
contain the ELF file, so the SHA-256 is for the reader; the key is what is checked. Changing the guest means
a new file here, recorded runs made again, and older proofs refused (`plan/DECISIONS.md`, D-009 and D-010,
which kept the program of milestones M5 and M6). Milestone M7 made that change (D-011): the file names the
program of M7 since then, and the proofs of M5 and M6, of the program of M3, are refused by this verifier
for their key (`program`).

### Tests

- `verifier/tests/forged.rs`, `compare.rs`, `request.rs`, `command.rs` need no prover: files that are no
  proofs, SP1's dummy of a compressed proof with the statement filled in as a real one would have it
  (which SP1's verifier must refuse, and does), every byte of the public values changed, every field of the
  claim changed.
- `sp1/tests/prove.rs` runs the command with SP1's mock prover, which makes no proof, and
  `sp1/tests/program.rs` holds `program.txt` to the guest.
- `verifier/tests/real.rs` needs the proofs that `scripts/m5-exit-test.sh` makes in `out/m5`, so a plain
  `cargo test` lists its tests as ignored; the script runs them. The "other program" there is the trivial
  guest of milestone M0 (`spike/m0`), which the script builds; nothing under `crates/` depends on it. The
  SHA-256 of that guest's file, which `prove-elf` prints, depends on the folder of the checkout: `spike/m0`
  does nothing to keep the folder out of the file, as the guest here does. Its verifying key, which is what
  the verifier looks at, was the same in the folders tried on one machine
  (`research/runs/M5-exit-test.md`, section 8).
- `scripts/m5-gpu-verify.sh PROOF` runs the verifier on a proof that was made on the GPU machine and copied
  off it, against the recorded model commitment, on 11 cases: the proof must be accepted, and each of the
  10 changed cases refused for its reason. `tests/m5/change.py` makes the copies. It needs the proof, which
  is not tracked, so `test-all.sh` runs it with a stand-in only.
- `scripts/m5-exit-test.sh` also runs the command of the verifier on 15 cases, one accepted and 14 refused,
  and requires the expected word for each.

A proof differs from run to run: the same command writes another file of the same size.

### Scripts

`scripts/m5-guard.sh SECONDS GIB command...` stops a command past a time or a size of resident memory; every
proof in the exit test runs under it. `scripts/m5-bundle.sh`, `m5-gpu-setup.sh` and `m5-gpu-run.sh` are for the
rented GPU machine: what each does, what it needs and what was not tried is in `BUILDING.md`, "Set
up, M5". They ran there on 22 Nov 2026 (part B): the set-up once, and two runs, each of the smallest proof and
one request, 16 + 16 and 64 + 64 tokens; and on 23 Nov 2026 (milestone M6) the set-up and one run, of the
smallest proof and the request of 512 + 512 tokens. `m5-gpu-verify.sh` verifies a proof that was copied off
such a machine.
Since milestone M9, `m5-gpu-run.sh` also takes the settings of a run: `--env NAME=VALUE`, a variable in the
environment of the proving command, which SP1's client hands on to the GPU server it starts; `--cpus N`, a limit
on the CPUs of the command, the server and the executor (`taskset`); `--label` and `--skip-smallest`; and it
samples the container's CPU time and throttling (`research/evidence/sp1-findings.md`, section H15, for what the
server reads). `m9-gpu-runs.sh` ran the configurations of M9 one after another on each machine
(`research/runs/M9-exit-test.md`).
On this laptop the CUDA prover compiles and cannot run.

## A second architecture (milestone M10)

The claim under test at milestone M10 was "a new model is a new program, not a new prover": a model of
another architecture family should need new model code and nothing in SP1, in the check or in the
verifier. The second architecture is that of Gemma 3's text models, defined as integers in
`specs/SPEC-0004-integer-gemma3.md` (Draft) and run on Gemma 3 270M. The record is
`research/runs/M10-exit-test.md`; what the model's files say and the terms it is released under are in
`research/evidence/gemma3-findings.md`. Gemma 3 270M is Google's model, released under the Gemma Terms of Use
(https://ai.google.dev/gemma/terms) with the Gemma Prohibited Use Policy
(https://ai.google.dev/gemma/prohibited_use_policy); `scripts/m10-setup.sh` downloads it, and whoever runs that
script is bound by both. **No security claim**, as everywhere in this file.

**What was proved.** The checked guest of the second model on GPT-2's two requests' sizes, once each, with SP1's
CUDA prover on one rented NVIDIA L40S on 26 Nov 2026: 16 + 16 tokens in 1,387.265 s of proving and the full request
of 512 + 512 tokens in 5,254.337 s (measured). Both proofs verify on the laptop with the second build of the
verifier, which refuses the ten changed proofs and claims tried for each; the first verifier refuses both for their
program (the record, section 8).

### What was added

| Where | What |
|---|---|
| `gemma3/` | the forward pass of SPEC-0004: `weights.rs` (the layout of the weights file, magic `INTGEM3`, and its validity rules), `prim.rs` (RMSNorm and the rotation of queries and keys), `forward.rs` (`Model`, with the same `start` and `extend` as the first model's), `consts.rs`. The semantics identifier is `intgemma3-v1` |
| `guest-gemma3/` | `src/main.rs`, the steps of `guest/src/main.rs` with the second model: hash the weights file, require the commitment, hash the hints, derive the seed, run the forward pass with `Checked`, require the top-token rule, commit the claim. The same messages when it stops. No Keccak variant. It reaches `model`, `gemma3`, `claim` and `check` through four symbolic links, as `guest/` reaches its three |
| `verifier-gemma3/` | `Cargo.toml`, `Cargo.lock` and `program.txt` of its own; `src/` and `tests/` are symbolic links to the files of `verifier/` |
| `host/src/arch.rs` | `Arch`, told from the first eight bytes of a weights file, and `AnyModel`, either model behind the calls the commands make |
| `host/src/tamper.rs` | `Layout::gemma3`, the order of the hints written out from SPEC-0004, section 7.3, and `Sizes`, the sizes a layout needs |
| `sp1/` | `build.rs` compiles both guests; `guest_elf(arch)`, `arch_of`, and in `prove.rs` the second `program.txt` |

The commands take a weights file of either architecture and choose by its magic: `intgpt2 digests`,
`greedy`, `commit`, `make-request`, `request`, `witness`; `intgpt2-sp1 execute`, `check`, `tamper`,
`sweep`, `prove`. `intgpt2-sp1 program` and `vkey` take `--arch gpt2|gemma3` and print the first
program's lines without it. A claim names its semantics identifier, and each guest refuses the other's
(`sp1/tests/gemma3.rs`).

### What was not changed, and the two exceptions

Nothing under `guest/`, `claim/`, `verifier/src/` or `verifier/program.txt`, and no version of an SP1
crate. The first program is the same file as before M10, 202,456 bytes with the SHA-256 and the key of
`verifier/program.txt`; `sp1/tests/program.rs` and `sp1/tests/gemma3.rs` hold the build to that, and
`python3 -I model/m10_touched.py` prints what git counts for every area and for each of these paths.

Two crates that the plan wanted untouched did gain lines, and no line they had was changed:

- **`check/`** gained two generic functions, `request::hint_len_of` and `checked::with_shape` (exported
  as `checked_with_shape`), which take the sizes of the seven products from a `Shape` instead of from the
  first model's `Config`. Before M10 the number of hints and the sizes that `Checked` expects were
  computed from the fields of that `Config` alone (three results of width `n_embd` in product 1, heads of
  `n_embd / n_head`), which a model with one key-value head for four query heads does not fit. The field
  arithmetic, the seed, the challenges, the three checks and every existing function are as they were.
  This is a finding against the claim in its strict form: the check's *code* did not change, but its
  *interface* had the first model's sizes built in.
- **`model/`** gained `shape.rs`, the struct `Shape` and `Config::shape()`, for the same reason.

The two functions in `check/` had to be generic to leave the first program the same file: there, a function
that is not generic, or a second `impl` block, changed the order of the compiler's symbols and with it the
file's SHA-256, although no instruction of the program's own code differed. What `model/` gained is a plain
struct and a plain method in a file of its own, which left the program as it was. The second model's code could not
live in `model/` for the same reason, which is why it is a crate of its own.

`verifier/Cargo.lock` gained the lines of one package, `intgemma3-model`, which the verifier's *tests*
reach through `host`; the verifier itself does not depend on it.

### The second verifier

A verifier accepts proofs of one program, the one its `program.txt` names, and that file is compiled
in. A second program therefore needs a second build of the verifier, not a second verifier: the four
source files and the tests of `verifier-gemma3/` are links to those of `verifier/`, and a test
(`sp1/tests/gemma3.rs`) requires that they are links to those files and that the second manifest pins
`sp1-verifier` at `=6.10.0` with no feature. Each refuses the proofs of the other's program, for their
key (measured: `research/runs/M10-exit-test.md`).

On Windows a checkout has these links only if git is set to make symbolic links
(`core.symlinks`); without them the two folders with links do not build. `guest/` has had such
links since milestone M2.

### What differs in the hints

The seven kinds of product are those of the first architecture, and the same three checks check them.
Their sizes differ (SPEC-0004, section 7): product 1 gives the queries of `H` heads and the keys and
values of `G` key-value heads; product 5 gives the two first matrices of the MLP side by side. In a
block with a window, the scores of the positions before the window are still hinted and checked, and
then not used (7,879,680 of the 318,279,680 hinted values of the full request, derived:
`python3 -I model/m10_gemma3.py`). That keeps the calls of the forward pass, and with them the order of
the hints, the same for both kinds of block.

### Tests, scripts, figures

- `cargo test -p intgemma3-model` (vectors and synthetic models of the NumPy reference, the validity
  rules, the window on a model whose window is small); `cargo test -p intgpt2-host --test gemma3`
  (commands, witness, `Layout::gemma3` against the forward pass, a sweep over every hint, the tamper
  cases natively); `(cd crates/sp1 && cargo test --release --test gemma3)` (both programs, both modes
  against the native forward pass, refusals, the tamper cases in the guest);
  `(cd crates/verifier-gemma3 && cargo test --release)`.
- `scripts/m10-setup.sh` downloads and converts the model; `scripts/m10-exit-test.sh` is the exit test of
  part A. The scripts of milestone M5 take `--model gemma3`; `scripts/m10-gpu-runs.sh` made the runs on the
  rented machine, and `scripts/serve-gemma3.py` with `scripts/serve-gemma3-gpu.sh` the serving run.
- Figures: `model/m10_gemma3.py` (from the specification, and with `--runs` and `--tamper` from the
  record), `model/m10_touched.py`, and `model/m5_proof.py` and `model/serving.py` for the proofs and the
  serving time.

## Stage 2 complete (milestone M12)

Milestone M12 changed both guest programs, so both have new files and new verifying keys
(`verifier/program.txt`, `verifier-gemma3/program.txt`), and the proofs of milestones M9 and M10 are
refused by these verifiers for their program; they verify with the code of the last commit before M12,
`69d6616`. The record is `research/runs/M12-exit-test.md`. **No security claim**, for either change.

### The pass over a weight matrix, block after block (item 3)

`check/src/field.rs`, `pass`. The check of a product with a weight matrix makes one pass over the matrix,
`v[j] = sum_i W[i][j] * r[i]` for every column `j` (SPEC-0002, section 4.1). Until M12 it took the columns
one after the other, each over all rows. A zkVM that cuts a run into shards charges a shard for every word
of memory it touches the first time, and for a matrix with many rows that order meets new words at every
step (`research/evidence/sp1-findings.md`, section H16). Since M12 the pass goes block after block of
1,024 rows (`PASS_ROWS`), inside a block column after column, two rows a step. Every sum is kept over the
integers and reduced once, so each `v[j]` is the same field element in both orders; `pass_by_columns` keeps
the old order for the tests:

- `check/src/field.rs`, tests: matrices of rows around a step and around a block, and the largest terms;
- `host/tests/pass_orders.rs`: every weight matrix of the six synthetic models;
- `intgpt2-sp1 check`, its line `PASS-ORDERS matrices=N values=M differing=0 sha256=...`: every weight
  matrix of the model of a request, with the challenges that the check derives for that request
  (`intgpt2_host::pass_orders`). `scripts/m12-runs.sh` prints it for GPT-2 124M and Gemma 3 270M.

Nothing else of the check changed for this: the field, the seed, the challenges and the three checks are as
they were, and so is every tamper case.

### Several requests in one proof (item 2)

One run of a guest, and so one proof, may be about a batch of `N` requests on one model, from 1 to 256
(`claim/src/lib.rs`, `Batch`). The statement is `specs/SPEC-0001-claim.md`, sections 3 and 9; what the check
shares across the requests is `specs/SPEC-0002-checked-matmul.md`, section 10. In short:

- the claim begins with a version field, 2, then the mode, the commitment and the semantics identifier,
  then the number of requests and each request's prompt and reply. A claim of the encoding before M12 is
  refused (`the first input is not a claim: Version`);
- the guest hashes and loads the weights file once and runs the requests one after the other, each from
  an empty state; it commits the claim and then 32 bytes for each request, a digest of that request's
  logits (a test aid, as before);
- in mode checked the hints of the batch are those of its requests one after the other, with one digest
  and one seed (tag `intgpt2-check-v3`); the pass over a weight matrix is made once per batch, and the two
  attention checks share their challenge vectors and start their sums again with each request
  (`Checked::batch`, `Checked::begin` in `check/src/checked.rs`);
- the verifier is given one request file for each request, in the order of the batch, and prints every
  request it accepts (`verifier/src/lib.rs`, `compare_batch`).

The commands take `--request` once or several times: `intgpt2 witness` (the hints of the batch, in one
file), `intgpt2-sp1 execute`, `check`, `prove` and `tamper`, and `intgpt2-verify`. With one `--request`
their lines are those of before M12, apart from a field `requests=1` at the end of a `RESULT` line. For a
batch a `RESULT` line gives the tokens of all prompts and of all replies as `prompt=` and `reply=`, and
`requests=N`.

```
target/release/intgpt2 witness --weights W --request A.txt --request B.txt --out hints.bin
crates/sp1/target/release/intgpt2-sp1 execute --weights W --request A.txt --request B.txt --mode checked --hints hints.bin
crates/sp1/target/release/intgpt2-sp1 prove   --weights W --request A.txt --request B.txt --hints hints.bin --proof batch.proof
crates/verifier/target/release/intgpt2-verify --proof batch.proof --request A.txt --request B.txt --commitment HEX
```

**The tamper cases of a batch** (`host/src/tamper.rs`, `BatchBase::cases`; `intgpt2-sp1 tamper` with
`--request` given several times). Each changes one thing in a batch that the guest accepts, with the
hints as they were, and the guest must stop for the reason the change implies, with exit code 1, no
public values and the expected message, as for the cases of one request:

| Case | What is changed | What must refuse |
|---|---|---|
| `batch-count-one-more`, `batch-count-one-fewer` | the number of requests in the bytes of the claim, the requests as they were | the claim is not a claim: `Short`, `Trailing` |
| `batch-request-repeated` | request 0 a second time, at the end | the count of the hints |
| `batch-request-dropped` | the last request left out | the count of the hints |
| `batch-requests-swapped` | requests 0 and 1 exchanged in the claim | product 1 of block 0 of request 0, at the first position where the two requests differ |
| `batch-first-request-reply-token` | a reply token of request 0 | product 1 of block 0 of request 0, at the position that token is the input of |
| `batch-last-request-prompt-token` | the first prompt token of the last request | product 1 of block 0 of the last request, at position 0 |
| `batch-control` | nothing | nothing: the guest accepts |

The verifier refuses the same changes when they are made to the claim it is asked to accept, without a
guest: another number of requests (`claim-requests`), a request that is another one at its place
(`claim-prompt`, `claim-reply`, with the request named), and bytes whose count does not fit their requests
(`not-a-claim`); `verifier/tests/compare.rs`. A case that passes shows that this change was refused. It
shows nothing about changes that were not tried.

**Tests.** `claim/src/lib.rs` (the encoding); `check/tests/vectors.rs` (the seed of a batch against the
Python oracle); `host/tests/batch.rs` (natively, the six synthetic models); `sp1/tests/batch.rs` (in the
guest, both modes, the tamper cases, a batch against its requests alone); `verifier/tests/compare.rs`;
`convert/tests/test_check.py` (the Python oracle on a batch).

### The programs of M12 on a GPU (part B)

On 28 Nov 2026 one rented machine with one NVIDIA L40S ran `scripts/m12-gpu-all.sh` from the bundle of
`scripts/m12-bundle.sh`: two checkouts (this one and the baseline commit `69d6616`, for the control), the
patched GPU server built from SP1's source with `patches/sp1-gpu-server-v6.10.0-permit.patch`, and then
one proof after another with the settings of M9's configuration R5, each verified on the machine. The
laptop copied the machine's archive after every step and verified every proof again with
`scripts/m12-verify.sh` (no GPU, no weights, no hints, no prover). Measured, one proof each
(`research/runs/M12-exit-test.md`, part B; `python3 -I model/m12_stage2.py --proofs` derives the rest):

| Run | GPT-2 124M | Gemma 3 270M |
|---|---|---|
| The program before M12, 16 + 16 tokens, the released server (the control) | 567.112 s, 594 shards | 1,652.159 s, 1,873 shards |
| The program of M12, the same request and server | 540.375 s, 559 shards | 1,165.405 s, 1,230 shards |
| The same with the patched server | 536.780 s | 1,162.088 s |
| Eight requests of 16 + 16 tokens in one proof, the patched server | 879.427 s, 109.928 s per request | 1,974.469 s, 246.809 s per request |
| The full request of 512 + 512 tokens, the patched server | 3,185.269 s, 3,507 shards | 5,627.036 s, 6,205 shards |
| The same full request on a faster machine, the released server (`research/runs/M12-full-requests.md`) | 2,466.357 s, 3,507 shards | 4,340.115 s, 6,205 shards |
| The program before M12, 16 + 16 tokens, on that faster machine (its control) | 423.634 s | 1,278.247 s |

What these show, and what they do not:

- **Items 2 and 3 together** (the programs of M12 hold both; none with item 3 alone was proved) cut Gemma's
  proof of 16 + 16 tokens into 0.657 times the shards and it took 0.705 times the
  time, for 0.969 times the prover gas: the pass over the head matrix of 262,144 rows no longer meets new
  words of memory at every step (H16). For GPT-2 124M, whose largest matrix has 50,257 rows, 0.941 times the
  shards and 0.953 times the time. Each ratio is of two runs.
- **Item 1**, the patched server, made no difference that one run of each can show: 0.996 times the time
  over both models, with the permit held 98 % to 99 % of the time by either server. The machine's script
  went on with the patched one because its sum was the smaller, so the batches and the full requests are
  proofs made with the patched server. That server is not SP1's code and Succinct Labs has not reviewed
  it; the zkVM, its proof system and its verifier are SP1's own.
- **Item 2**: a request of a batch of eight cost 4.883 (GPT-2 124M) and 4.708 (Gemma 3 270M) times less
  proving time than one such request alone, a little under the 5.125 and 5.107 times of the prover gas.
- **The machine** took 1.328 (GPT-2 124M) and 1.191 (Gemma 3 270M) times as long on the programs before M12
  as the machines of M9 and M10 had on the same request with the same settings; its container had a quota
  of 30.72 CPUs, between M9's 40.96 and M10's 30.60, and was held back by it in far more periods. Why it was
  slower is not established. A time of M12 beside a time of M9 or M10 is of another program and another
  machine.

`scripts/m12-verify.sh RESULTS --baseline FOLDER` requires, for a proof of one request, `VERIFIED` and ten
changed copies refused (`scripts/m5-gpu-verify.sh`); for a proof of eight requests, `VERIFIED` with every
request named in order, and a refusal with the first two exchanged, with the last left out, with the first
named once more, with a reply token of the last changed, with one bit of the proof changed, and by the other
model's build of the verifier; for a proof of the control, the same ten cases with the code of the baseline
commit, and a refusal for its program by the verifier of this checkout. **No security claim**: a refusal
shows that this change was refused.

## The variant of milestone M13: the sums through SP1's 256-bit multiply-add

Milestone M13 costs an inner-product operation for SP1 without building one, and measures the one path SP1 6.10.0
already has: its 256-bit multiply-add, `syscall_uint256_mul_with_carry` (a * b + c of three 256-bit integers; one
row of SP1's table `Uint256Ops` a call; `research/evidence/sp1-findings.md`, section H17). The record is
`research/runs/M13-exit-test.md`; `model/m13_precompile.py` derives its figures. **No security claim.**

**Never a recorded program.** The variant is `check/src/wide.rs`, compiled only with the feature `sums-uint256` of
`check`, which the features of the same name of `guest/` and `guest-gemma3/` turn on. `sp1/build.rs` passes them only
when `INTGPT2_GUEST_FEATURES` and `INTGEMMA3_GUEST_FEATURES` name them, both or neither. Without them both programs
are the files of `verifier/program.txt` and `verifier-gemma3/program.txt`, byte for byte: M13 added a module, put two
re-exports of `check/src/lib.rs` under a condition and added lines at its end, which holds no code, and appended an
`impl` to each guest's `src/main.rs`; no line of code that the programs hold moved (`sp1/tests/program.rs` and
`sp1/tests/gemma3.rs` held them to the files after every build of M13).

**What it computes.** A term of a check, an integer times a pair of challenges, is one call: the pair as one
256-bit integer, copy 0 in its low 128 bits and copy 1 in its high 128, the integer made non-negative by an offset
(x + 2^31 for a 32-bit word, x + 2^7 for an int8 weight), the accumulator both the third operand and the result.
Every lane stays below 2^128 (`python3 -I model/m3_bounds.py`, its lines of M13), so the offset times the sum of
the challenges, taken away at the end, gives the integer the loop of `check/src/field.rs` adds: the same sums, so
the same field elements. The rest of the check, the order of the hints, the challenges, the failures and their
messages, is the code of `check/src/checked.rs` and `check/src/checks.rs` repeated in `wide.rs`, since changing that
code would change the recorded programs. A failed check therefore panics in `check/src/wide.rs`, and the tamper
tests expect that file for a build of the variant (`sp1/src/tamper.rs`, `check_file`).

**The self-test**, the feature `sums-uint256-selftest`: every sum is also made by the recorded loop, and the two
must be the same integer (the pass over a weight matrix, the same field elements; its integers are compared in the
native tests); a guest built so panics at the first that differs. Its runs on the real models in SP1's executor are
how M13 shows, with SP1's own operation, that every sum of the variant is the loop's; and its prover gas less the
variant's is what the loop's sums add to a run.

| Test | Where |
|---|---|
| the operation natively against plain integers; every sum, the pass and the running sum against the loop, at the largest terms too | `check/src/wide.rs`, tests; `cargo test -p intgpt2-check --features sums-uint256` |
| every test of `check` with the variant in place of the check, and with the self-test | `cargo test -p intgpt2-check --features sums-uint256` and `--features sums-uint256-selftest` (`scripts/test-all.sh`, step 6) |
| both guests built with each feature, in SP1's executor on the synthetic models: both modes, the refusals, the tamper cases (the file `check/src/wide.rs`), batches | `scripts/m13-runs.sh`, steps 2 and 3 |
| the self-test and the variant on both real models and both requests, and the recorded programs again | `scripts/m13-runs.sh`, step 5 |

`python3 -I model/guest_loops.py --m13 ELF` prints the variant's inner loops from its disassembly;
`scripts/m13-runs.sh` keeps a copy of each variant's file in `out/m13/variant/`.

## Build B's first slice (milestone M15)

Build B proves the tensor work of a request beside the zkVM, and the guest verifies that proof
(`docs/07-stage4-build-b.md`). Milestone M15 built its first slice: product 5 of block 0 of GPT-2 124M with its
rounding, clamp and GELU, on 16 and 1,024 positions (the note, section 8). Nothing of the recorded programs uses
it, and nothing under `guest`, `guest-gemma3`, `model`, `gemma3`, `claim` or `check` changed for it.

| Workspace | Members | Why separate |
|---|---|---|
| `tensor/` | `verify` (`tensor-verify`), `prove` (`tensor-prove`) | plain Rust, no SP1. SP1's Poseidon2 comes in through the trait `Perm16`; the tests use a stand-in permutation of their own, so that no constant of SP1's is written here |
| `tensor-guest/` | `tensor-guest`, and `tensor-verify` through the link `verify` | compiled for SP1's guest target by the build script of `tensor-host`, with `sha2` patched to SP1's precompiles, as `guest/` is |
| `tensor-host/` | `tensor-host` | needs the SP1 SDK and `protoc`, as `sp1/` does; reads the integer weights file through `model` |

The command `tensor` (`tensor-host/target/release/tensor`):

| Command | What it does |
|---|---|
| `tensor root WEIGHTS` | checks the weights file with `model`, lays the slice's arrays out as its `id` says, and prints `R` |
| `tensor data WEIGHTS TOKENS SEQUENCE LOG_T OUT` | runs the integer forward pass on a prompt of this repository and writes the slice's file: the weights of the slice, the input of product 5 on 2^LOG_T positions, the outputs; checked against `model` |
| `tensor prove SLICE PROOF` | commits `R`, makes the witness and the proof, verifies it natively, prints the time of each phase |
| `tensor program` | the guest program's size, SHA-256 and verifying key |
| `tensor guest R PROOF` | runs the guest in SP1's executor with gas estimation on, stopped after each stage, then to the end |
| `tensor units` | the units of the guest, each from a run without the measured thing and one with it |
| `tensor tamper SLICE` | the tamper cases, natively and in the guest, each refused with exit code 1, no public values, and its message and file word for word |

`(cd crates/tensor && cargo run --release --features count,stand-in --example counts -- SLICE)` prints the
prover's own counts by phase and kind of operation (exit test, step 4). `scripts/m15-exit-test.sh` runs all of it,
and `model/m15_slice.py` reads its record. Since Q34 the verifier sums a row's combination in an opening once, as
M14's inner product does (`field::inner_base`), and hashes a row with one update of SHA-256; the exit test run again
is `research/runs/M15-q34-rerun.md`.

Two tests hold the verifier and its reader on synthetic data, with no weights file. `tensor/prove/tests/checks.rs`
makes every check fire: named changes to a proof, each refused with its message, then single words moved by one,
none accepted; the two fold checks need a prover that shows one codeword and folds another (`Params::shown`, used by
that test only). `tensor-host/tests/tamper.rs` runs the 21 tamper cases natively and in the guest, each refused with
exit code 1, no public values, and its file and message. `tensor-verify` and `tensor-guest` are left as they are
between records, comments and long lines included: a moved line changes the guest's program and the lines the tamper
cases record. The prover's parallel sums are joined with no zero to start from, so its counts (feature `count`) do
not depend on the number of threads; the exit test's third run, `research/runs/M15-review-rerun.md`, has them.

Since Q35 the lookup argument is one tree of fractions where it was 25 instances. `lookup_layout`
(`tensor/verify/src/layout.rs`) places the 25 sets of leaves (the lookups of each domain's columns, and the rows of
the four tables) as segments of one vector, longest first, each at a place that is a multiple of its length, and pads
the vector to a power of two with leaves of numerator 0 and denominator 1. A lookup into a table, and that table's
rows, carry the table's tag, its number times a challenge drawn after the two of the lookups. The verifier reads one
root, requires its numerator to be 0 (`lookup argument: the lookups and the tables do not balance`), runs one sumcheck
a layer, and at the leaves sums each segment's value times the factor of its place. The batching computes the factors
over the high variables of its point once for all its claims (`eq_high`). The proof's format has version 2. The exit
test run again is `research/runs/M15-q35-rerun.md`; its guest program is another than that of the records before it.
**No security claim:** a refused tamper case shows that this change was refused, and nothing about changes that
were not tried.

## The bench of item 13

`tensor-gpu/` is its own workspace, without SP1: `include/zk/` is compiled for the host by the crate `cc` (its tests,
`tests/agree.rs`, hold every function and whole passes to `tensor-prove`, bit for bit) and for a card by nvcc, on a
rented machine only (`cuda/bench.cu`; `scripts/m16-gpu.sh`). On a laptop clang checks the card's code for syntax against
`cuda/stub/` (`scripts/m16-local.sh`). For its tests, `tensor-prove` made two of its loops public as functions,
`gkr_round` and `zero_round`, with the same arithmetic in the same order; the prover's results and the guest's program
are as they were. `tensor-gpu/README.md` says what the bench times and what it is not. What goes to a rented machine is
listed in `scripts/m16-paths.sh`: the bench's code, three scripts and the licences. It ran on one L40S and one H200
on 7 Dec 2026 (milestone M16, `research/runs/M16-cards.md`).

## One block of GPT-2 with build B (milestone M17)

Milestone M17, the first of roadmap item 14, proves block 0 of GPT-2 124M with build B: every operation of
`SPEC-0003` that a block has, on the first 16 and the first 128 tokens of `tests/requests/gpt2-512x512.txt`
(`docs/07-stage4-build-b.md`, section 12; `research/runs/M17-block.md`). Nothing of the recorded programs uses it,
nothing under `guest`, `guest-gemma3`, `model`, `gemma3`, `claim` or `check` changed for it, and the slice's guest
program did not change either.

| Workspace | Members | What they hold |
|---|---|---|
| `tensor/` | `full` (`tensor-full`), `full-prove` (`tensor-full-prove`) | the block's verifier and its CPU prover, beside the slice's two crates. `full` is the circuit (`circuit.rs`: domains, inputs, products, the tree of the lookup argument and the layouts of the commitments), the relations written once for the prover and the verifier (`terms.rs`), the small table of shifts and powers (`small.rs`), the block (`block.rs`) and the verifier (`verify.rs`). `full-prove` holds the zero-checks (`zero.rs`), the products' sumchecks (`product.rs`), the lookup argument (`gkr.rs`), the prover (`prover.rs`), the witness of GPT-2 from `model` (`gpt2.rs`) and the tamper cases (`tamper.rs`) |
| `tensor-full-guest/` | `tensor-full-guest`, and `tensor-full` and `tensor-verify` through the links `full` and `verify` | compiled for SP1's guest target by the build script of `tensor-host`, as `tensor-guest/` is |

The block's 18 domains are listed at the top of `tensor/full/src/block.rs`. Each has one zero-check, its relations
and the two terms of each of its lookups joined by the powers of one challenge (Q36); the lookups of every domain and
the rows of the five tables (ranges, `GELU`, the small table, `EXP`, the exceptions) are the leaves of one tree, each
table's tagged as since Q35; the eight matrix products each have a sumcheck. Every side is padded to a power of two,
with zero weights in the padding; boxes come with the whole model (M18). The proof's format has version 3.

The command `tensor` gained six subcommands:

| Command | What it does |
|---|---|
| `tensor block-sizes` | the block laid out at each number of positions, without a witness |
| `tensor block-root WEIGHTS L` | checks the weights file with `model`, lays out block `L`'s arrays, and prints its `R` |
| `tensor block-prove WEIGHTS REQUEST L LOG_T PROOF` | runs `model`'s forward pass on the first 2^LOG_T tokens of a request, makes block `L`'s witness, checks its outputs against `model`'s, commits `R`, proves, verifies natively, prints the time of each phase and the peak memory |
| `tensor block-program` | the block's guest program: its size, SHA-256 and verifying key |
| `tensor block-guest WEIGHTS R PROOF` | runs the block's guest in SP1's executor with gas estimation on, stopped after each stage, then to the end; its public values are the eight sizes, `R` and `C` |
| `tensor block-tamper WEIGHTS REQUEST L LOG_T` | the 28 tamper cases, natively and in the guest, each refused with exit code 1, no public values, and its message and file word for word |

`scripts/m17-exit-test.sh` runs all of it, and `model/m17_block.py` reads its record. The tests:
`tensor/full-prove/tests/block.rs` holds a block of the synthetic models (`tests/fixtures/`; synth-b's heads, `n_embd`
and `d_mlp` padded) to `model`'s integers, the residual stream and every product's activations, verifies its proof,
and refuses a changed word at each place the prover marks; `tensor/full-prove/tests/tamper.rs` refuses the tamper cases
natively; `tensor-host/tests/block.rs` runs the block's guest on synthetic data, accepted with its public values, and
refuses each tamper case in it for its reason. `tensor-full`, `tensor-verify` and `tensor-full-guest` are left as they
are between records: a moved line changes the block's guest program and the lines its tamper cases record. The
prover of M17 holds the whole proof at once; at 128 positions it peaks at 8.3 GB (the record), and a full request
needs the prover of M19. **No security claim:** a refused tamper case shows that this change was refused, and nothing
about changes that were not tried.

## A whole request of GPT-2 with build B (milestone M18)

Milestone M18, the second of roadmap item 14, proves a whole request of GPT-2 124M with build B: every operation of
`SPEC-0003` from the embedding to the arg-max, on the request `tests/requests/gpt2-16x16.txt` (16 + 16 tokens), with
the claim of `SPEC-0001`, section 10 (`docs/07-stage4-build-b.md`, section 12; `research/runs/M18-model.md`). Nothing
of the recorded programs uses it, nothing under `guest`, `guest-gemma3`, `model`, `gemma3`, `claim` or `check`
changed for it, and the slice's and the block's guest programs did not change either.

| Workspace | Members | What they hold |
|---|---|---|
| `tensor/` | `model` (`tensor-model`), `model-prove` (`tensor-model-prove`) | the whole request's verifier and its CPU prover, beside the slice's and the block's crates. `model` is the circuit (`circuit.rs`: committed columns cut into boxes, domains with their boxes, products with public operands, tables, the lookup arguments and the layouts of the two commitments and of each argument's tree), the values the verifier computes itself (`pubs.rs`), the relations of the embedding and of the logits with the arg-max beside a block's (`kinds.rs`), GPT-2 as domains and products from a file's nine sizes (`gpt2.rs`), the verifier (`verify.rs`) and build B's claim (`claim.rs`). `model-prove` holds the committed values (`store.rs`), the witness from `model` (`witness.rs`), the zero-checks (`zero.rs`), one lookup argument's tree (`gkr.rs`), the products' sumchecks (`product.rs`), the commitments, the batching and the openings (`commit.rs`), the prover (`prover.rs`) and the tamper cases (`tamper.rs`) |
| `tensor-model-guest/` | `tensor-model-guest`, and `tensor-model`, `tensor-full` and `tensor-verify` through the links `model`, `full` and `verify` | compiled for SP1's guest target by the build script of `tensor-host`, as `tensor-guest/` is |

GPT-2 124M is 198 domains: the embedding's 2, each block's 16, the head's 3 and the exceptions' 1; and 102 matrix
products. A side that is not a power of two (`n_embd` 768, `d_mlp` 3,072, the vocabulary of 50,257) is cut into boxes
by its binary digits, and a column is zero outside its boxes (Q32). `R` commits the whole weights file, each of its
values once (Q29). The lookups of the domains and the rows of the tables are cut into lookup arguments of at most
2^piece leaves, each domain whole in one and the tables' rows in the last, each argument one tree (Q35's form);
their sums are added up and must end at zero (since M19 a domain whose lookups are more than a piece is cut across
arguments, next section). `crates/tensor/model/examples/statement.rs` times the building of GPT-2's statement
natively, which the guest does in its stage "claim". The proof's format had version 4 (the block's had 3), and
names its piece; since M19 it has version 5.

The command `tensor` gained six subcommands:

| Command | What it does |
|---|---|
| `tensor model-sizes` | GPT-2 laid out at 2 to 1,024 positions, half of them the reply, without a witness: the domains, the lookups, the arguments at pieces of 2^24, 2^26 and 2^28, the request's and `R`'s elements; since M37 the request's columns' height and parts, at 2^`LOG_E` exceptions where `LOG_E` is set (one row otherwise) |
| `tensor model-root WEIGHTS` | checks the weights file with `model` and prints `R`; until M28 it laid every array out in memory. Since M28 it checks the file against the model's description (the file the variable `DESCRIPTION` names, GPT-2 124M's by default), commits `R` by streaming from the file mapped into memory, never holding the weights' values or their codeword whole, and saves it beside the file (`WEIGHTS.r`, the tree without its leaves, about 1 GiB at any size), where the requests read it |
| `tensor model-prove WEIGHTS REQUEST PIECE PROOF CLAIM [STORE]` | runs `model`'s forward pass on the request's prompt and reply, makes the witness, checks its residual stream and logits against `model`'s and its reply against the request file's, commits `R`, proves with arguments of at most 2^PIECE lookups, writes the proof and the claim, verifies natively, prints the time of each phase and the peak memory. Since M19, with a folder `STORE`, the request's cells and the products' outputs are held in files there mapped into memory; since M28 `R` is read from its saved file where there is one (`R_from=saved`), and made in memory otherwise |
| `tensor model-program` | the whole model's guest program: its size, SHA-256 and verifying key |
| `tensor model-guest WEIGHTS CLAIM PROOF` | runs the whole model's guest in SP1's executor with gas estimation on, stopped after each stage, then to the end; its public values are the claim, `C` and the nine sizes, since M28 the description's SHA-256 |
| `tensor model-tamper WEIGHTS REQUEST PIECE` | the tamper cases, 45 at M18, 47 since M19 and 50 since M28, natively and in the guest, each refused with exit code 1, no public values, and its message and file word for word; since M19 the piece must cut a domain across arguments |

`scripts/m18-exit-test.sh` ran all of it at M18's commit, and `model/m18_model.py` reads its record; since M19,
`scripts/m19-exit-test.sh` does. The tests:
`tensor/model/src` holds the boxes, the triangle of the causal mask, `R`'s layout of a weights file and the whole
model's statement; `tensor/model-prove/tests/model.rs` holds a whole request of the synthetic models (`tests/fixtures/`;
synth-b's `n_embd`, heads and `d_mlp` cut into boxes) to `model`'s integers and reply, verifies its proof at the
smallest piece and the largest, refuses a reply that is not the model's, refuses a changed word at each place the
prover marks, holds build B's claim to `claim`'s bytes, field by field, but for the version and the mode, and refuses
each tamper case natively for its reason; `tensor-host/tests/model.rs` runs the whole model's guest on synth-b,
accepted with its public values, commits nothing when stopped before the end, and refuses each tamper case in it for
its reason. `tensor-model`, `tensor-full`, `tensor-verify` and `tensor-model-guest` are left as they are between
records: a moved line changes the whole model's guest program and the lines its tamper cases record. The prover of
M18 held the whole request's columns at once; the full request of 512 + 512 tokens needed M19's. **No security
claim:** a refused tamper case shows that this change was refused, and nothing about changes that were not tried.

## GPT-2's full request with build B (milestone M19)

Milestone M19, the third of roadmap item 14, proves GPT-2 124M's full request, `tests/requests/gpt2-512x512.txt`
(512 + 512 tokens), on the laptop's CPU (`docs/07-stage4-build-b.md`, section 12; `research/runs/M19-full.md`). It
changes `tensor-model`, `tensor-model-prove`, `tensor-host` and so the whole model's guest program; nothing under
`guest`, `guest-gemma3`, `model`, `gemma3`, `claim` or `check`, nor the slice's or the block's crates.

| Change | Where | What it does |
|---|---|---|
| A domain cut across arguments | `tensor/model/src/circuit.rs` (`Arg::looks`, `others`, `held_home`, `reads`, `Reads`, `Claims::domain_cut`), `verify.rs` | a domain whose lookups are more than a piece holds is cut across lookup arguments, each lookup whole in one. Its zero-check runs at the point of the argument that holds its first lookup; each further argument has one more sumcheck of the lookups it holds, which gives the values of the inputs those lookups read (`reads`, found from the relations at fixed values) and never a product's output. A domain that fits a piece is not cut, so the layouts of M18 are unchanged. The proof's format has version 5 |
| The tables' sides | `tensor/model/src/circuit.rs` (`Circuit::args`) | when the piece is below them, in an argument of their own: the smallest piece is then the largest lookup's leaves, and the synthetic models' smallest piece cuts domains |
| The mapped store | `tensor/model-prove/src/store.rs`, `witness.rs` (`prepare_in`) | the request's cells and the products' outputs in files mapped into memory, shared, each removed as soon as it is mapped: their pages go back to the file, never to swap. The witness writes the files back after the embedding, each block and the head, and gives their pages back (`Flush`, `Store::release`: `msync` with `MS_SYNC` and `MS_INVALIDATE`, which on macOS frees the pages once written), and a domain's once it has counted its lookups; the prover gives back a column's pages once it has read it (`Store::give_back`, from `Segments::col`), a domain's once its zero-check is done, and the request's between its phases, so that the kernel need not make room by compressing memory |
| The forward pass's products | `tensor/model-prove/src/witness.rs` (`Rows`) | `model`'s forward pass, which the witness is checked against, computes its products with `model`'s own row functions, the rows in parallel; a test holds `Rows` to `model`'s `Direct` for each kind of product. `model` is not changed |
| The commitment and the openings | `tensor/model-prove/src/commit.rs` (the trait `Columns`) | a column at a time: the commitment encodes eight columns, hashes them into each row's SHA-256 state (eight elements are one block of SHA-256), and drops them; the openings encode the columns again |
| The batching | `tensor/model-prove/src/commit.rs` (`batch`), `prover.rs` (`HOLD`) | its rounds streamed column by column while its vectors are above 2^26 elements, then the folded vectors held |
| The zero-checks and the trees | `tensor/model-prove/src/zero.rs`, `gkr.rs` | a zero-check's inputs in the base field until their first fold, borrowed from the store where they can be; a tree's last layer split in place |

The tamper cases gained two (47): a round of a cut domain's further sumcheck, and the value of an input that a range
lookup of a cut domain reads there. `tensor/model-prove/tests/model.rs` proves the synthetic models at their smallest
piece, which cuts domains, and at the piece of the tables' sides, and holds a proof made with the mapped store and the
batching streamed from its first round to the proof made in memory, word for word. `scripts/m19-exit-test.sh` runs the
full request, M18's request at a piece of 2^22 and the tamper cases there, and `model/m19_full.py` reads its record.
**No security claim:** a refused tamper case shows that this change was refused, and nothing about changes that were
not tried.

## The prover on a card (milestones M20 and M21)

Milestones M20 and M21, roadmap items 14 and 15, prove GPT-2 124M's full request on one rented card, an L40S and an
H200 (`docs/07-stage4-build-b.md`, section 12). `tensor/model-prove` takes its passes through the trait `Engine`
(`src/engine.rs`): the commitment of a vector given a column at a time, a lookup argument's leaves and tree, a
domain's zero-check, the batching and the opening. `Cpu` is its own passes, and `prove` is `prove_with` with `Cpu`, so
the CPU prover's proofs are as they were. In the witness, the embedding, each block and the head are parts that start
from `model`'s residual stream before them; held in memory they run at once, and with the mapped store one at a time,
as in M19.

`tensor-card/` is its own workspace, without SP1. `include/card/` holds the relations of every kind of domain, written
again from `tensor/full` and `tensor/model`, and the passes over them, on the field of `tensor-gpu/include/zk/`, which
it does not change. The crate `cc` compiles it for the host (`ffi/host.cpp`); NVIDIA's compiler compiles
`cuda/card.cu` for a card, on a rented machine only (the feature `cuda`). Both give one table of functions
(`include/card/api.h`), from which `src/engine.rs` makes `CardEngine`, the passes of `Engine`. The commitment's
Poseidon2 tree, the transcript and the products' sumchecks stay on the CPU. `tests/relations.rs` holds every kind's
relations to the Rust at random points; `tests/engine.rs` holds whole proofs made with the host's table to the CPU
prover's, word for word, on the synthetic models at pieces that cut domains and, where `out/gpt2-int.bin` exists, on
GPT-2's request of 16 + 16 tokens at a piece of 2^22. On a laptop clang checks `cuda/card.cu` for syntax against
`cuda/stub/` (`scripts/m20-local.sh`).

`tensor-host` has three more commands with the feature `card-host` (the host's table, a rehearsal on any machine) or
`card` (the card's): `tensor card-prove WEIGHTS REQUEST PIECE PROOF CLAIM`, the request proved with the card's
passes, its store in memory; `tensor card-sp1-prove WEIGHTS CLAIM PROOF OUT cuda|cpu`, SP1's compressed proof of the
whole request's verifier, with SP1's CUDA prover under the feature `cuda`; and `tensor card-sp1-verify WEIGHTS CLAIM
PROOF SP1PROOF`, SP1 6.10.0's verifier on it. `scripts/m20-gpu.sh` runs them on the card, after the card's check,
`tensor-card`'s tests with the feature `cuda`, which hold the card's table to the CPU prover before any time is taken.
What goes to a rented machine is listed in `scripts/m20-paths.sh`. **No security claim.**

## Where the card's time goes, and the inputs read on the card (milestones M22 and M23)

Milestones M22 and M23, roadmap items 16 and 17, time each function of the card's table and move the largest of the
CPUs' work onto the card (`docs/07-stage4-build-b.md`, section 13; `research/runs/M22-card.md`, `M23-card.md`). They
change `tensor-card`, `tensor/model-prove` and `tensor-host`, and no verifier: the proof is the CPU prover's word for
word.

| Change | Where | What it does |
|---|---|---|
| The timers | `tensor-card/src/profile.rs` (`timed`, `scope`, `report`) | a table whose every function calls the table it wraps, waits for the card's work (a card's functions return once their work is queued), and adds the time to its total under the phase the engine named. The functions and their arguments are the wrapped table's |
| The two ways to lay inputs out | `tensor-card/src/engine.rs` (`Lay::Host`, `Lay::Card`, `Cells`) | `Host` is M20's way: the CPUs read each domain's inputs out of the cells and send them. `Card` keeps the witness's cells in the table's memory from the moment the witness has them, reads a domain's inputs from them there for the lookup arguments' leaves and for the zero-checks, makes the commitment's columns from them there, and computes the boxes' values there |
| The rows' uses counted on the card | `tensor-card/include/card/relations.cuh` (`Collect`), `passes.cuh` (`gather_at`, `collect_at`), `src/engine.rs` (`CardEngine` as the trait `Counter` of `tensor/model-prove`'s witness) | a domain's uses of the tables' rows, as `collect` of `tensor/model-prove` counts them, with the exceptions kept; a domain the card cannot count is counted again on the CPUs, and the run's line says how many were (`recounted`) |
| The prover's hooks | `tensor/model-prove/src/engine.rs`, `prover.rs`, `witness.rs`, `commit.rs` | the engine is told the cells when the witness has them and may count the rows' uses; a zero-check's inputs come through the engine. `Cpu` does what it did |
| One caller at a time | `tensor-card/cuda/card.cu` (`ONE_CALLER`), `tests/engine.rs` (`turn`), `ffi/host.cpp` (`cardh_poison`) | the card's build of the table keeps small buffers and the encoders' tables for one caller, so every function of it takes one lock for its whole call, and on a card the tests take turns. The host's table can fill each buffer with a pattern when it is made and when it is freed, as a card's memory holds what was there before |

`tensor card-prove WEIGHTS REQUEST PIECE PROOF CLAIM [host|card] [profile]` takes the way (`card` when none is given)
and the profile; with `profile` it prints a line `card_func` for each phase and function of the table, its calls and
the seconds inside it. `tests/engine.rs` holds the three ways (the host's layout, the card's layout, the card's layout
with its count) and the timed table to the CPU prover's proof, word for word, and the witness the card counted to the
CPUs'. `scripts/m20-gpu.sh --time` proves the request three times more on the card's machine, each proof compared
with the exit test's byte for byte. **No security claim.**

## A lighter verifier of the whole request in the guest (milestone M24)

Milestone M24, roadmap item 18, lowers the prover gas of the whole request's verifier in SP1's guest
(`docs/07-stage4-build-b.md`, section 13; `research/runs/M24-guest.md`). It changes `tensor/model` and
`tensor-model-guest`, and so the whole request's guest program; the proof's bytes, the prover, `tensor/verify`,
`tensor/full` and the slice's and the block's guest programs are unchanged.

| Change | Where | What it does |
|---|---|---|
| The allocator | `tensor-model-guest/Cargo.toml` | the feature `bump` of `sp1-zkvm`: memory is handed out and never taken back, where SP1's default allocator keeps lists of free blocks. A run that needs more than SP1's memory ends with a panic |
| The batching with kept points | `tensor/model/src/verify.rs` (`KEPT`) | the batching of `tensor/verify` copied for this verifier, with a list of the last 8 points it expanded: many claims are at one point, and its table was made again for each |
| The public inputs from tables | `tensor/model/src/pubs.rs` (`eq_all`, `below_all`) | the inputs that are one-hot, a comparison or a shift read from one table of the point, made once, in place of a product an entry |
| The boxes made once | `tensor/model/src/gpt2.rs` (`ccols`) | the boxes of the first column of a shape copied for the others of that shape, each with its own segment |

The verifier checks what it checked: the tests of `tensor/model-prove` and of `tensor-host` hold it as before, and
`scripts/m19-exit-test.sh` ran again (its record is `research/runs/M24-guest.md`). **No security claim:** a refused
tamper case shows that this change was refused, and nothing about changes that were not tried.

## The trees and the witness's products faster on the CPUs (milestone M26)

Milestone M26, roadmap item 20, shortens two parts of the request that M23 left to the machine's CPUs
(`docs/07-stage4-build-b.md`, section 14; `research/runs/M26-card.md`, `M26-h200.md`). It changes `tensor/prove`,
`tensor/model-prove`, `tensor-card` and `tensor-host`, and no verifier and no guest: the proof is the CPU prover's
word for word.

| Change | Where | What it does |
|---|---|---|
| A permutation of many states | `tensor/prove/src/merkle.rs` (`Many`, `Tree::new_many`, `pair_tree_many`, `leaves_of_states_many`), `tensor/model-prove/src/commit.rs` (`tree_of_states_many`) | the Merkle trees made with a function that applies the permutation to a slice of states in one call. A tree's digests are those of `Tree::new`, `pair_tree` and `tree_of_states`; `tensor/prove/tests/trees.rs` holds them together |
| SP1's permutation on packed states | `tensor-host/src/lib.rs` (`native_many`, `native_width`) | that function for SP1's Poseidon2: as many states a call as the build's field packs into one vector (4 on aarch64; 8 or 16 on x86-64 when the build is for a CPU with AVX2 or AVX-512; 1 otherwise). It is SP1's permutation and SP1's constants; `tests/many.rs` holds it to the permutation of one state |
| The engine's trees | `tensor-card/src/engine.rs` (`CardEngine::trees_with`) | the commitment's tree and the openings' trees through such a function when one is given, and as before when none is |
| The witness's products | `tensor/model-prove/src/witness.rs` (`linear`, `linear_wide`, the scores, the mix) | a product's rows through `model`'s own `linear_rows` and `dot` where 32 bits hold the sums, in 64 bits otherwise; the mix position after position |
| The place of a cell | `tensor/model-prove/src/store.rs` (`Locator`, `MAX_RUNS`) | a box's runs kept beside the box, so that finding a cell's place reads memory once |
| The parts of the cells timed | `tensor/model-prove/src/witness.rs` (`Prepared::parts`) | the embedding, each block and the head, each from its start to its end |

`tensor card-prove WEIGHTS REQUEST PIECE PROOF CLAIM [host|card] [profile] [single]` makes the trees through
`native_many` unless it is given `single`, and prints the states a call took (`RESULT card_trees`) and each part of
the cells (`RESULT card_witness_part`); `tensor model-witness WEIGHTS REQUEST` makes the witness alone and prints its
times. `scripts/m20-gpu.sh` builds for the machine's own CPU (`-C target-cpu=native`; the machine builds no guest),
and with `--trees` proves the request once more with `single`, the proof compared with the exit test's byte for byte.
`tensor-card/tests/engine.rs` holds both ways of making a tree to the CPU prover's proof, word for word. **No security
claim.**

## The witness's cells copied a run at a time (milestone M27)

Milestone M27, the second part of roadmap item 20, shortens the witness's cells (`docs/07-stage4-build-b.md`, section
14; `research/runs/M27-card.md`, `M27-h200.md`). It changes `tensor/model-prove` only, and no verifier and no guest:
the proof is the CPU prover's word for word.

| Change | Where | What it does |
|---|---|---|
| A column's values kept, then copied | `tensor/model-prove/src/witness.rs` (`Wr`: `held`, `HELD`, `copy`, `end`), `store.rs` (`Locator::span`) | a part of the witness writes a row's cells to many columns in turn, each column at the place after its last. `Wr` keeps a column's values while their places follow one another, up to 256, and copies them to the column's segment a run at a time; a part ends with `Wr::end`, which copies what is still kept. A column's values reach it in the order they were given, and a value outside the column's boxes must still be zero |
| Memory asked for as zeros | `tensor/model-prove/src/store.rs` (`zeros`) | the cells' segments, the products' outputs and the witness's other large vectors are taken from the system as zeros, where `vec![Gl::ZERO; n]` wrote every element on one thread before any part started. The system gives each page when it is first written, by the part that writes it |

The witness is held as before: its residual stream and logits are compared with `model`'s, and a proof made from it
is the CPU prover's (`tensor/model-prove/tests/`, `tensor-card/tests/engine.rs`). `store.rs` has a test of `zeros`.
**No security claim.**

## Build B's recorded program and its verifier (9 Dec 2026)

Build B's guest of a whole request, the program that milestones M24 to M27 ran, is recorded as the first design's
two are: its file is `programs/tensor-model-guest` and its record `tensor-model-verifier/program.txt` (size, SHA-256,
the hash of its verifying key). `tensor-host/tests/program.rs` holds the build to both: after a change under
`tensor-model-guest`, `tensor/model`, `tensor/full` or `tensor/verify` it fails until they are written again from
`tensor model-program`. No guest code changed for the record.

| Workspace | Members | What they hold |
|---|---|---|
| `tensor-model-verifier/` | `tensor-model-verifier`, command `tensor-model-verify` | the verifier of SP1's proof of the guest's run, built like `verifier/`: `sp1-verifier` and the crates whose types it names, no SDK, no `protoc`. `src/lib.rs`: `read` and `open`, copies of `verifier/src/lib.rs`'s, then `compare`: the public values must be the claim of `SPEC-0001`, section 10, that the caller expects (from a request file and `--root`), then 32 bytes, `C` (reported, nothing required), then the SHA-256 of the model's description (`--description FILE`, GPT-2 124M's by default; until M28 the nine sizes), which the proof does not tie to `R` (the reader's duty of section 10). `src/request.rs` reads request files; `src/program.rs` is a copy of `verifier/src/program.rs` with another header |

Its tests: `tests/forged.rs` (forged proofs, each refused for its reason, a copy of `verifier/tests/forged.rs`),
`tests/compare.rs` (made-up public values: another description, each field of the claim, each wrong length refused
for its reason), `tests/claim.rs` (the claim's bytes, GPT-2 124M's description as the guest reads it and the
specification's `id` against `tensor/model`, a dependency of the tests only), `tests/record.rs` (the tracked program,
request and `R` against the records), `tests/command.rs` (exit codes) and `tests/real.rs` (with `-- --ignored` where
M27's proof is: this checkout's program refuses it as another program's, and M27's program, rebuilt from its record,
opens it). `scripts/verify-release-b.sh` verifies M34's proof, of the program recorded on `main` from 13 to 18 Dec
2026, as a stranger would, with GPT-2 124M's description and nine changed cases, at the tag `v0.2.0`: since milestone
M37 `main` records another program, whose verifier refuses that proof as another program's. M27's proof it verifies
at commit `a7ec9be`, where M27's program is recorded, with that commit's script. **No security claim.**

## One prover for many models (milestone M28)

Build B's whole request goes through an operation library and reads the model's description
(`docs/07-stage4-build-b.md`, section 15; `descriptions/README.md`; the records `research/runs/M28-general.md` and
`M28-compare.md`). The slice's and the block's crates (`tensor/verify`, `tensor/full`, their guests) did not change.

| Where | What M28 added or changed |
|---|---|
| `tensor/model/src/ops/` | the statement's side of the library: GPT-2's eight operations in seven modules (`embedding` with the learned positions, `layernorm`, `linear`, `attention`, `activation`, `residual`, `head`), each with its columns, its domains and its products, and `KINDS`, which kinds of relation each module owns; `mod.rs` says what a new module brings |
| `tensor/model/src/gpt2.rs` | `model()` is the decoder's template, calling the modules slot after slot; its test holds the statement to the one before the library, digest for digest |
| `tensor/model/src/desc.rs` | the description, format 1: `Desc::parse` (strict: every field once, in order), the operations it names (`ops`), what this build lacks to prove it (`missing`), GPT-2's sizes from it (`gpt2_sizes`), its SHA-256 (`digest`), and `gpt2_text`, the description of a model of GPT-2's decoder |
| `tensor/model/src/verify.rs` | the proof's version is 6: the transcript takes the description's SHA-256 after the tokens and before `R` and `C`; `verify_described` reads the description, builds the statement from it and returns the claim, `C` and the description's SHA-256 |
| `tensor/model-prove/src/ops/` | the prover's side: the witness of each module's cells, under the same names |
| `tensor/model-prove/src/rstream.rs` | `R` by streaming: the weights file mapped read-only, each column of `R` made from it when the commitment takes it (`FileCols`), the file's pages given back after; `save` and `load` of the tree without its leaves, with the weights file's and the description's SHA-256, checked on reading |
| `tensor/model-prove/src/tamper.rs` | three cases of the description ("description", "described sizes", "unbuilt operation"): 50 cases, each under its module's name (`MODULES`) |
| `tensor-model-guest` | reads the stop, the description, the claim and the proof; commits the claim, `C` and the description's SHA-256 |
| `tensor-host` | the commands read the description (`DESCRIPTION`, GPT-2 124M's by default); `model-root` streams and saves `R`, `model-prove` and `card-prove` read it back; `model-program` prints SP1's set-up time (`setup_s`) |
| `tensor-model-verifier` | compares the description's SHA-256 in place of the nine sizes; `program.txt` records the new program |
| `convert/intgpt2/describe.py`, `scale.py` | a description from a `config.json`; a made-up weights file of GPT-2's decoder at a chosen size, with its description, for timing `R` at larger sizes (`scripts/m28-root-scale.sh`) |

Tests: `tensor/model`'s (`desc.rs`: GPT-2 124M's file is `Sizes::GPT2` and `gpt2_text`'s, the three others are
refused for the operations they lack, changed or misordered descriptions are refused; `gpt2.rs`: the statement's
digests); `tensor/model-prove/tests/rstream.rs` (`R` by streaming is the tree made in memory, level for level, on
the synthetic models and, with `--include-ignored`, on GPT-2 124M, and reads back); `tensor/model-prove/tests/model.rs`
and `tensor-host/tests/model.rs` (the 50 cases, natively and in the guest); `convert/tests/test_describe.py` (the four
descriptions written again byte for byte; what the writer does not describe is refused).

## Gemma 3 270M through the library (milestone M29)

The second template, of the decoders whose queries and keys are rotated, with `SPEC-0004`'s integers
(`docs/07-stage4-build-b.md`, section 15; the records `research/runs/M29-gemma3.md` and `M29-general.md`). GPT-2's
template, its statement and its 50 tamper cases did not change; neither did the slice's and the block's crates. Gemma 3
270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms); whoever runs
`scripts/m10-setup.sh`, which downloads it, is bound by them.

| Where | What M29 added or changed |
|---|---|
| `tensor/model/src/rotary.rs` | the template of the rotated decoders: its sizes (`Sizes`, `GEMMA3`), `R`'s layout (`weights`, every array of the file in its order), the decoder (`model`), the places of its domains and products (`Places`) |
| `tensor/model/src/ops/` | three modules more, `rmsnorm`, `rotation` and `gated`, and in `embedding`, `linear`, `attention`, `residual` and `head` the forms Gemma 3 needs (`r_cols`, `r_domains`, ...); `KINDS` lists the new kinds by module |
| `tensor/model/src/kinds.rs` | eight kinds of relation: `GEmbed`, `NormRow`, `StatRow`, `NormEl`, `QkPre`, `Rot`, `PostResid`, `Gated`, with their columns' places and `SPEC-0004`'s constants (`g`) |
| `tensor/model/src/circuit.rs`, `ops/mod.rs` | `boxes_capped`: a box of more than 2^24 entries cut into boxes of 2^24, which the rotated template asks for (`B::cap`) |
| `tensor/model/src/pubs.rs` | `Pub::Window`, the sliding window's mask, which the verifier evaluates |
| `tensor/model/src/desc.rs`, `verify.rs` | `Desc::template` chooses the template by the semantics; `rotary_sizes`, `rotary_text`; the verifier builds the statement of either |
| `tensor/model-prove/src/rotary.rs`, `ops/` | the witness of the rotated template, held to `crates/gemma3`'s forward pass stage by stage; `R`'s columns from the file (`r_columns`) |
| `tensor/model-prove/src/rstream.rs` | `R` by streaming of either template, by the file's magic |
| `tensor/model-prove/src/tamper.rs` | the cases of every model (`common`), GPT-2's witness's and the rotated template's (`rotary_cases`, 55 cases in all, `ROTARY_MODULES`) |
| `tensor-host` | the commands take either integer model (`Int`), by the weights file's magic and the description's template |
| `tensor-card` | the eight kinds as `card_kind` 14 to 21, their C++ in `include/card/relations.cuh` |
| `tensor-model-verifier` | `program.txt` records the program of both templates |

Tests: `tensor/model`'s (`rotary.rs`; `desc.rs`: Gemma 3 270M's file is `rotary_text`'s); `tensor/model-prove/tests/gemma3.rs`
(three synthetic Gemma-shaped models, their witness equal to `crates/gemma3`'s, verified at two pieces, a mapped store
giving the proof made in memory, a changed word at each place refused, the 55 cases natively, and, with
`--include-ignored`, Gemma 3 270M's request of 16 + 16 tokens); `tensor/model-prove/tests/rstream.rs` (`R` by streaming
of the Gemma-shaped models, and of Gemma 3 270M with `--include-ignored`); `tensor-host/tests/gemma3.rs` (a request in
SP1's executor, and the 55 cases in the guest); `tensor-card/tests/engine.rs` and `relations.rs` (the card's
passes, the host's build, on the three models).

## Llama 3.2 1B through the library (milestone M30)

The rotated template in a second form, Llama 3's, with `SPEC-0005`'s integers (`docs/07-stage4-build-b.md`, section
15; the records `research/runs/M30-llama3.md` and `M30-general.md`). GPT-2's template and Gemma 3's form, their
statements and their tamper cases did not change; neither did the slice's and the block's crates. Llama 3.2 1B and
Llama 3.1 8B are Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community License Agreements; whoever
runs `scripts/m30-setup.sh`, which downloads them, is bound by them.

| Where | What M30 added or changed |
|---|---|
| `llama3/` | the forward pass of `SPEC-0005`: `weights.rs` (the layout of the weights file and its validity rules, the head tied or untied), `forward.rs` (the decoder, the greedy reply), held to the NumPy reference on three synthetic models (`tests/model.rs`) |
| `tensor/model/src/rotary.rs` | `Form::{Gemma3, Llama3 { tied }}` in `Sizes`, chosen by the description's semantics (`intllama3-v1`); `R`'s layout of Llama 3's file (`llama_weights`, `EMB_W` where the embedding is untied); the places Llama 3 does not have, `NONE`; `LLAMA32_1B`, `LLAMA31_8B` |
| `tensor/model/src/ops/` | in `linear`, the queries and keys before their rotation as tensor-full's `Qkv` (`r_qk_cols`, `r_qk_domain`); in `residual`, the addition as tensor-full's `Resid` without a bias; in `embedding`, `rmsnorm`, `rotation` and `head`, Llama 3's constants and the untied embedding |
| `tensor/model/src/kinds.rs` | `GEmbed { res }`, `NormEl { bits, res }` and `Rot { .., offset }`: the residual's bound and the rotation's input offset, with Gemma 3's values M29's relations |
| `tensor/model/src/desc.rs` | the Llamas' descriptions read as the rotated template's, in Llama 3's form |
| `tensor/model-prove/src/rotary.rs`, `ops/`, `witness.rs` | the witness of Llama 3's form, held to `crates/llama3`'s forward pass stage by stage |
| `tensor/model-prove/src/store.rs`, `prover.rs`, `rstream.rs` | `R`'s values read from the mapped weights file (`FromFile`; `RData::mapped`, `gemma3_mapped`, `llama3_mapped`), the proof the same bytes as with `R` laid out; `R` by streaming of Llama 3's files |
| `tensor/model-prove/src/tamper.rs` | Llama 3's cases (`llama_cases`, 53 in all, `LLAMA_MODULES`), and each case's change of a value of `R` kept over the mapped file's values, which are read only, and taken off after (`RData::r_set`) |
| `tensor-host` | the commands take Llama 3's weights files (`Int::Llama3`); a file above 2^30 bytes is mapped and `R`'s values read from it (`R_VALUES` chooses otherwise); `tensor model-request` writes a request file of any of the three integer models |
| `tensor-card` | `CardKind` gains `c`, the rotation's offset; the kinds 14, 17 and 19 take the residual's bound and the offset |
| `tensor-model-verifier` | `program.txt` records the program of both templates and both forms |

Tests: `llama3`'s (`tests/model.rs`); `tensor/model`'s (`desc.rs`: the Llamas' files are `llama_text`'s);
`tensor/model-prove/tests/llama3.rs` (three synthetic Llama-shaped models, two with an untied embedding, their witness
equal to `crates/llama3`'s, verified at two pieces, a mapped store giving the proof made in memory, a changed word at
each place refused, the 53 cases natively, and the same with `R`'s values from the mapped file);
`tensor/model-prove/tests/mapped.rs` (GPT-2's, Gemma 3's and Llama 3's synthetic models: the proof with `R`'s values
from the mapped file the one with `R` laid out, word for word); `tensor/model-prove/tests/rstream.rs` (`R` by
streaming of the Llama-shaped models); `tensor-host/tests/llama3.rs` (a request in SP1's executor, and the 53 cases in
the guest); `tensor-card/tests/engine.rs` and `relations.rs` (the card's passes and kinds, the host's build, on the
three models and on the two Llamas' kinds).

## Uniform challenges and proofs of work (milestone M33)

Every challenge of the whole request is drawn from three words of the transcript a coordinate, and a proof of work of
16 bits stands before the lookups' challenges and before each opening's queries
(`research/soundness-terms-build-b.md`, section 7; `docs/07-stage4-build-b.md`, section 16; the records
`research/runs/M33-fix.md` and `M33-general.md`). The statement of each model, its cells and its relations did not
change; neither did the slice's and the block's crates, whose draws stay `tensor/verify`'s.

| Where | What M33 added or changed |
|---|---|
| `tensor/model/src/draw.rs` | `challenge`: a coordinate of `Gl2` from three words of one squeeze, `w0 + q·w1 + q²·w2` reduced modulo `p`; `round` and `rounds`, the sumcheck's rounds with it; `grind`, the check of a proof of work (squeeze, read the nonce, absorb it, squeeze, the low 16 bits of the first word zero); `passes`, the same from a saved state, for the prover's search |
| `tensor/model/src/opening.rs` | the opening's verifier, a copy of `tensor/verify`'s `open` with `draw`'s rounds and a proof of work before its queries' indices |
| `tensor/model/src/verify.rs` | the proof's version is 7; every challenge from `draw::challenge`; the lookups' proof of work after their shapes and before `γ`, `δ`, `ε`; the openings through `crate::opening` |
| `tensor/model-prove/src/commit.rs` | `grind`: the search for the first nonce from 0 that passes, in chunks of 2^14 nonces on every core, so the nonce is the same for any number of cores; its time in `GRIND_NANOS` |
| `tensor/model-prove/src/prover.rs`, `gkr.rs`, `product.rs`, `zero.rs` | the draws through `draw::challenge`; the lookups' proof of work before `γ`, `δ`, `ε` |
| `tensor/model-prove/src/tamper.rs` | three cases of the proofs of work ("lookups' work", "request's work", "R's work"); a changed word before them now fails at the lookups' proof of work: 53, 58 and 56 cases |
| `tensor-card/src/engine.rs` | the same draws and the opening's proof of work, the CPU prover's search: the card's proof stays the CPU prover's, word for word |
| `tensor-host` | `model-prove` prints the nonces of the proofs of work and the time of their search (`RESULT model_work`) |
| `tensor-model-verifier` | `program.txt` records the new program |

Tests: `tensor/model-prove`'s unit tests (the batching and the opening accepted by the whole request's verifier);
`tensor/model-prove/tests/model.rs`, `gemma3.rs` and `llama3.rs` (53, 58 and 56 cases natively);
`tensor-host/tests/model.rs`, `gemma3.rs` and `llama3.rs` (the same in the guest); `tensor-card/tests/engine.rs` (the
card's passes, the host's build, give the CPU prover's proof word for word).

## The trees and the witness on the card (milestone M36)

Milestone M36 moves the commitments' Merkle trees and GPT-2 124M's witness from the machine's CPUs to the card
(`docs/07-stage4-build-b.md`, section 17; the records `research/runs/M36-h200.md` and `M36-card.md`). It changes
`tensor-card`, `tensor/model-prove` and `tensor-host`, and no verifier and no guest: the proof is the CPU prover's
word for word. Both are behind switches, off unless they are set.

| Where | What M36 added or changed |
|---|---|
| `tensor-card/include/card/trees.cuh`, `src/trees.rs` | a range of leaves made into its subtree, and the subtrees' roots joined, so that a tree is made in pieces (`PIECE`, 2^22 leaves); the permutation's constants are handed in (`CardPerm` of `api.h`, `CPerm`) |
| `tensor-card/include/card/witness.cuh`, `src/witness.rs` | a pass for each operation of GPT-2's template, and `Blocks`: `embedding`, `block` and `head`, each giving its cells and its products' outputs (`Part`) |
| `tensor-card/src/engine.rs` | the engine makes the trees through the table when it is given the permutation, after comparing it with SP1's; it makes the witness's parts when it is given `Blocks`, and the proof reads the products' outputs where the card left them |
| `tensor-card/cuda/card.cu`, `ffi/host.cpp`, `src/lib.rs`, `src/profile.rs` | the new functions of the table, in its two builds, each under the lock `ONE_CALLER` on the card, and their timers |
| `tensor/model-prove/src/witness.rs`, `store.rs`, `commit.rs` | `Counter::parts`: an engine may make the witness's parts; a part it refuses is made again by the CPUs (`Counter::refused`). The store may be without the segments that only the card holds (`Store::absent`): reading one is a panic, never zeros |
| `tensor-host/src/lib.rs`, `card.rs`, `main.rs` | `sp1_perm`, the constants from SP1's own crate at run time; `CARD_TREES=card` (`CARD_TREES_PIECE`, a power of two) and `CARD_WITNESS=card` for `card-prove` and `card-session`; `tensor card-trees STATES_LOG LEAVES_LOG`, which compares the card's permutation and a tree with SP1's and times both |

The lines `RESULT card_trees` and `RESULT card_witness_by` say who made the trees and the witness. With the card's
witness, `card_claim` says `outputs_equal_crates_model=not_compared`, since `model`'s forward pass is not run beside
it.

Tests: `tensor-card/tests/trees.rs` (the trees are `tensor-prove`'s; a changed constant is found; an engine refuses
another permutation); `tensor-card/tests/witness.rs` (every cell and output of every block the CPU witness's, on the
synthetic models and GPT-2 124M at 16 + 16 tokens, and at 512 + 512 with `--ignored`; a wrong reply);
`tensor-card/tests/engine.rs` (two more ways of the engine, the CPU prover's proof word for word);
`tensor-host/tests/trees.rs` (SP1's permutation by the table, the host's build). **No security claim.**

## The request laid out block by block, RMSNorm's quotient held by form (milestone M37)

Milestone M37 records the whole request's guest program again with two changes (`docs/07-stage4-build-b.md`,
sections 1 and 18; the records `research/runs/M37-general.md` and `M37-layout.md`). The request's columns are laid
out block by block: the request's segments, in the order the circuit makes them, fall into parts (the embedding's,
one a block of the model, the head's, and last the exceptions and the five counts of the tables' rows), each part's
segments longest first, and each part from a column boundary of 2^24 cells. A block's columns are then its own: a
prover can commit them before the later blocks exist. And RMSNorm's quotient is held below its own residual's bound
squared in each form of the rotated template. `R`'s layout, every relation, every challenge and every step of the
transcript are as they were; the request's commitment `C` is another, its vector laid out otherwise.

| Where | What M37 added or changed |
|---|---|
| `tensor/model/src/layout.rs` | `request`: the request's layout from its segments and its parts; the height 2^24, or the request's cells where fewer; `n` from the columns the parts take; `part_columns`, the columns of each part |
| `tensor/model/src/circuit.rs`, `ops/mod.rs`, `gpt2.rs`, `rotary.rs` | `Circuit::parts`, the first segment of each part, marked by the builder (`B::part`) before the embedding, each block, the head and the tables' exceptions and counts; `request_layout` through `layout::request` |
| `tensor/model/src/kinds.rs`, `ops/rmsnorm.rs`, `ops/residual.rs` | `rms::q2_bits` and `rms::q2_w`: the quotient's top cell takes `bits - 48` bits, 48 in Llama 3's form and 52 in Gemma 3's; `NormRow` and `StatRow` carry the quotient's bits |
| `tensor/model/src/gpt2.rs` | `in_range`: the width below 2^13, where LayerNorm's quotient of 51 bits is the integers' |
| `tensor/model-prove/src/prover.rs` | `prove_laid`: a request proved with a layout given, which the tamper case of a column of the wrong part uses; `prove_with` gives it `request_layout` |
| `tensor/model-prove/src/tamper.rs` | "RMSNorm's second quotient", one case a form of the rotated template; "wrong part", block 0's first segment and the next part's first trading places in the layout: 54, 60 and 58 cases |
| `tensor/model-prove/src/ops/rmsnorm.rs`, `ops/residual.rs`, `ops/head.rs`, `rotary.rs`, `tensor-card` | the witness and the card's relations with the quotient's bits; the card's engine takes the layout the prover gives it |
| `tensor-host` | `model-sizes` prints the request's height, its parts and the description's SHA-256, at 2^`LOG_E` exceptions where `LOG_E` is set |
| `tensor-model-verifier` | `program.txt` records the new program; `tests/record.rs` holds it to M37's exit test |

Tests: `tensor/model`'s unit tests (the layout's rule on made-up segments; each model's columns and parts, and GPT-2
124M's statement digest for digest but the request's layout, which a test fixes by its columns);
`tensor/model-prove/tests/second_quotient.rs` (RMSNorm's row at a width of 4,096);
`tensor/model-prove/tests/model.rs`, `gemma3.rs` and `llama3.rs` (54, 60 and 58 cases natively);
`tensor-host/tests/model.rs`, `gemma3.rs` and `llama3.rs` (the same in the guest); `tensor-card/tests/engine.rs` (the
card's passes, the host's build, give the CPU prover's proof word for word). A refused case shows that this change
was refused, and nothing about changes that were not tried. **No security claim.**

## The card's memory by form (milestone M38, first part)

Milestone M38's first part lets the card's engine hold a request's proof in less memory, with the same proof word for
word (`docs/07-stage4-build-b.md`, section 19; the record `research/runs/M38-census.md`). It changes
`tensor/model-prove`, `tensor-card` and `tensor-host`, and no verifier and no guest. The second part's switch
`CARD_MEMORY` turns it on; one H200 ran it on 18 Dec 2026 (`research/runs/M38-h200.md`).

| Where | What M38's first part added or changed |
|---|---|
| `tensor/model-prove/src/widths.rs` | `Class` (`I8`, `U16`, `I16`, `I32`, `W64`) and `classes`: each segment's class by its kind and column in the template, GPT-2's and the rotated one's, never by its values; `misfit`, and the segments' names for errors |
| `tensor/model-prove/src/product.rs`, `engine.rs`, `prover.rs` | `prove_bound` split out of `prove_product` (`slot_bits`, `Bits`), and the trait `Engine`'s `product`, which the prover calls; the CPU's results as they were |
| `tensor/model-prove/src/witness.rs` | the hooks `Counter::statement` and `Counter::counted`, empty by default; `host_segments` |
| `tensor-card/include/card/passes.cuh`, `cuda/card.cu`, `ffi/host.cpp`, `include/card/api.h`, `src/lib.rs` | the table's new functions, in both builds, each under `ONE_CALLER`: `pack` (a segment to its class, the values outside it counted), `bind` (the products' operands), `fold_high` (the batching's claim tables), `combine_int8`, `eq_split`, `planes`, `rows_int8` (`__dp4a`) and `rows_side` (`R`'s combined column and queried rows from its copy), `add_words` (the counts); `cuda/stub/cuda_runtime.h` declares `__dp4a` and `__byte_perm` for clang's syntax check |
| `tensor-card/src/engine.rs` | `Memory` (`Off`, M36's engine; `All`); under `All` the cells at their classes (`Col::packed`, `again`), `R` as its int8 copy and a side table (`r_held`), the products' operands bound on the card, the batching in two passes from claim tables, the request's columns made again where they are read, the counts kept on the card (`Totals`, `counted`); `bufs_by_scope` |
| `tensor-card/src/witness.rs` | the card's witness writes its segments at their classes; a value outside its class is an error with its segment and class |
| `tensor-card/src/profile.rs` | the new functions timed; `scope_now` |
| `tensor-host/src/memory.rs`, `main.rs` | `tensor model-memory-form TOKENS REPLY PIECE [all|N]`: what the engine's buffers hold at once, phase by phase, from a description and the request's size alone |

Tests: `tensor-card/tests/engine.rs` (the way "the memory of M38" beside the others, the CPU prover's proof word for
word; with `--ignored`, the engine's own count of its buffers on GPT-2 124M's request of 16 + 16 tokens, M36's way and
M38's); `tensor-card/tests/classes.rs` (a class's values packed as they are, a value outside its class a problem of
the witness, the operands bound on the card the CPU's, `R`'s copy and side table the weights file's bytes);
`tensor-card/tests/rows.rs` (`R`'s rows by int8 products the encoded columns' symbols); `tensor-card/tests/witness.rs`;
`tensor/model-prove/tests/widths.rs`. **No security claim.**

## N blocks held, and the switch (milestone M38, second part)

Milestone M38's second part lets the card's engine hold N of GPT-2's blocks at once and make each other block again
where a pass reads it, with the same proof word for word (`docs/07-stage4-build-b.md`, section 20), and switches the
memory of M38 on from the command line. It changes `tensor/model-prove` (a hook's arguments), `tensor-card` and
`tensor-host`, and no verifier and no guest. One H200 ran it on 18 Dec 2026 (`research/runs/M38-h200.md`,
`model/m38_h200.py`): on GPT-2 124M's full request the engine's peak was 0.537 of M36's switches' with 2 blocks held,
for a reply 1.150 times as long, the proofs the same bytes.

| Where | What M38's second part added or changed |
|---|---|
| `tensor-card/src/engine.rs` | `Memory::Blocks(N)`: the blocks before the N-th stay, the others go one at a time through one slot; `Again` keeps, for each block that goes, its weights on the card (`LayerBufs`) and the stream before it, and the segments and products' outputs that another part reads; a block that goes is counted as it is first made, and made again (`visit`) where the domains' inputs are laid out, the boxes' values read, the products' operands bound, and the columns made for the commitment, the batching and the openings; `Makings` counts each block's makings and the passes that asked for them |
| `tensor-card/src/witness.rs` | `Blocks::again`, a maker of blocks without the model, from a block's `LayerBufs` and the stream before it (`block_with`); `LayerBufs` public, with the products' shifts |
| `tensor/model-prove/src/witness.rs` | `Counter::parts` takes `R`'s data and the tables, for an engine that counts a part as it makes it |
| `tensor-host/src/card.rs` | `CARD_MEMORY=off|all|N` for `tensor card-prove` and `tensor card-session` (N: GPT-2's template, `CARD_WITNESS=card`, below the model's blocks; otherwise an error before any proof); the lines `card_memory` (each block's makings) and `card_bufs` (the engine's high mark under each pass); each session request's tensor and SP1 proofs' start and end on the machine's clock |
| `tensor-host/src/memory.rs` | `tensor model-memory-form` at N counts as the engine holds: the blocks before the N-th, the segments and outputs read across parts, one slot, the block made again, and each going block's weights and stream (GPT-2's; the rotated template's projected) |

Tests: `tensor-card/tests/engine.rs` (the setting at 2 blocks and at 1 on the synthetic models and on GPT-2 124M's
request of 16 + 16 tokens, the CPU prover's proof word for word, each block that stays made once and each that goes
again, none made again for the witness's count; the setting refused for the rotated template and for a witness the
table did not make); `tensor-card/tests/witness.rs` (every block made again the CPU's, cell for cell);
`tensor-card/tests/batching.rs` (the batching from the claims' tables the CPU's on random columns, at four holds);
`tensor-host/tests/session.rs` (a session of a synthetic model at `all` and at 2 blocks with SP1's CPU prover, its
tensor proofs `card-prove`'s with the switch off; ignored by default). **No security claim.**

## The witness of Llama 3's form on the card (milestone M39)

Milestone M39 lets the card's table make the witness of Llama 3's form of the rotated template, a block at a time, as
M36's makes GPT-2's, with the same proof word for word (`docs/07-stage4-build-b.md`, section 21; the record
`research/runs/M39-laptop.md`). With it the memory of M38 holds Llama's blocks as it holds GPT-2's: every block
(`CARD_MEMORY=all`) or N of them, each other block made again by the card where a pass reads it (`CARD_MEMORY=N`).
Gemma 3's form keeps the CPUs' witness. It changes `tensor/model-prove` (a hook), `tensor-card` and `tensor-host`, and
no verifier and no guest. No card has run it yet.

| Where | What M39 added or changed |
|---|---|
| `tensor-card/include/card/lwitness.cuh` | the passes of Llama 3's form, one for each operation of the library: RMSNorm's rows and elements (with its 128-bit products), the queries', keys' and values' cells, the rotation from the tables `ROT_COS` and `ROT_SIN`, the scores over shared keys and the mix, with the domains' padding, the gated MLP, the embedding and the head; the int8 products: an operand cut into pieces of 7 bits (`Cut`), each pair of pieces one product with 32-bit sums (`products`, the table's `gemm`), the pieces' sums added with their shifts in 64 bits (`combined`), a value its pieces do not hold refused |
| `tensor-card/cuda/card.cu`, `ffi/host.cpp`, `include/card/api.h`, `src/lib.rs`, `src/profile.rs` | the table's ten functions of Llama 3's form (`wl_*`, each under the lock `ONE_CALLER` on the card) and the product's two builds: cuBLAS's int8 product to 32-bit sums on the card (`cublasGemmEx`, the columns in pieces of 65,536), a loop of 32-bit sums on the host; `card_wit_size`, which the host's table checks against Rust's `CWit` |
| `tensor-card/src/lwitness.rs` | `LBlocks`: the embedding, a block and the head of Llama 3's form from the stream before them, each block's weights as int8 matrices padded to 16 (`LLayer`), the tables of the exponential, the activation and the rotation (`LTables`); `LBlocks::again`, a maker of blocks without the model, for the setting N; `int8_product`, for the tests |
| `tensor-card/src/witness.rs` | `Maker`, the calls a maker of blocks has, for GPT-2's `Blocks` and Llama's `LBlocks`; `Layer`, a block's weights of either |
| `tensor-card/src/engine.rs` | `Counter::rparts`: the witness of Llama 3's form made by the table where `CARD_WITNESS=card` asks, refused (and made on the CPUs) where a model's heads do not suit its passes; `Again` and the setting N for either maker (`Remake`) |
| `tensor/model-prove/src/witness.rs`, `rotary.rs` | the hook `Counter::rparts`, asked before the CPUs make the witness of the rotated template; `owners`, which block owns each column, public |
| `tensor-host/src/card.rs`, `src/memory.rs` | `CARD_MEMORY=N` for Llama 3's form with the card's witness; the census of Llama 3's form with the card's witness, each block's weights kept beside it, `CARD_WITNESS=card` refused for Gemma 3's form |

Tests: `tensor-card/tests/witness.rs` (every part of the witness of the synthetic models of Llama 3's form and of
Llama 3.2 1B's request of 16 + 16 tokens, value for value, by value and by form, every block made again; a wrong reply
refused as the CPUs refuse it; Gemma 3's witness the CPUs'; with `--ignored`, Llama 3.2 1B's request of 512 + 512
tokens); `tensor-card/tests/engine.rs` (the synthetic models of Llama 3's form in every way of the engine, the witness
made by the table at `off`, `all` and 2 and 1 blocks, the CPU prover's proof word for word; the setting refused for a
witness of Llama 3's form the table did not make; with `--ignored`, Llama 3.2 1B's request of 16 + 16 tokens in four
ways, and the engine's own count of its buffers on it); `tensor-card/tests/gemm.rs` (the pieces' products against
plain integer products on every product shape of Llama 3.2 1B and Llama 3.1 8B, the operands at their extremes; more
columns than a card takes at once; a value its pieces do not hold refused). `model/m39_int8.py` derives that no sum
reaches 2^31. **No security claim.**

## The session's order (milestone M40)

Milestone M40 lets `tensor card-session` make every request's tensor proof before it starts SP1's GPU server, so that
SP1's server never sits on the card beside the engine's memory: the step that lets Llama 3.1 8B's request of
512 + 512 tokens fit one card in the census (`research/runs/M40-session.md`, `model/m40_session.py`). The tensor
proofs and claims are the same bytes in either order, and so are SP1's public values. It changes `tensor-card` (the
pool given back) and `tensor-host` (the session), and no verifier and no guest; no card has run it yet.

| Where | What M40 added or changed |
|---|---|
| `tensor-host/src/card.rs` | `CARD_SP1=beside|after` for `tensor card-session` (`beside`, the default: SP1's client and key first, then each request's two proofs in turn, as before; `after`: every tensor proof first, kept in the process's memory, then the card given back and `R`'s values and tree dropped, then SP1's client, its key and the SP1 proofs in order, each request's line `card_session_request` after its SP1 proof); an unknown order or prover refused before anything is read or written; the weights file hashed once a session, for the requests and `R`'s saved tree (`hash_s`); the line `card_session_before_sp1` (the card's memory just before SP1's client starts: the pool before and after, the table's own buffers freed, the card's use, free and whole memory, every process's); `sp1=` on `card_session_setup` and `card_session`; `public_values_sha256` on `card_sp1_prove` |
| `tensor-card/cuda/card.cu`, `src/lib.rs`, `cuda/stub/cuda_runtime.h` | `cardd_card_memory` and `card_memory(give_back)`, under `ONE_CALLER`: the encoders' tables and the scratch buffers freed (made again when next asked for) and the pool trimmed to nothing (`cudaMemPoolTrimTo`), its release threshold kept; zeros on the host's build; not a function of the table |
| `tensor-host/src/model.rs` | `checked_request_hashed` and `r_for_hashed`: the request's commitment and `R`'s saved tree checked against a SHA-256 given; the other commands hash the file once each, as before |
| `tensor-host/src/memory.rs` | `tensor model-memory-form` reads `CARD_SP1` and prints `form_order`: the engine's bytes in the tensor phase and beside SP1's server (its peak at `beside`, none at `after`) |

Tests: `tensor-host/tests/session.rs` (two requests of a synthetic model in a session at each order with SP1's CPU
prover: the same tensor proofs and claims, `card-prove`'s, and SP1 proofs with the same public values, each verified;
the lines in the order's order; ignored by default; not ignored, an unknown order and an unknown prover refused before
anything is read or written); `tensor-host/tests/order.rs` (the census's `form_order` in each order, the rest of the
census unchanged, an unknown order refused); `tests/m20/test_m40.py` (the card's step, `scripts/m40-session.sh`,
rehearsed with stand-ins on lines rendered from `card.rs`'s format strings, and `scripts/m40-peaks.py` on made-up
samples). **No security claim.**

## The claims' tables a column at a time (milestone M41)

Milestone M41 changes the step of the batching that milestone M38 added for the memory by form (`CARD_MEMORY=all` or
N): the claims' tables, its first pass. Before it the step called the card's table three times a claim, and
`fold_high` added each of a claim's 2^J sums' partial sums in one thread, up to 2^(20 - J) values one after another,
which on one H200 took about 11.9 s of each of GPT-2 124M's requests of 512 + 512 tokens (`research/runs/M38-h200.md`,
measured). Now the step calls the table once a claimed column. The sums are of the same field elements, in another
order, so every proof is the same bytes (`research/runs/M41-laptop.md`, `model/m41_batching.py`). It changes
`tensor-card` and `tensor-host`, and no verifier and no guest; no card has run it yet.

| Where | What M41 added or changed |
|---|---|
| `tensor-card/include/card/batching.cuh` (new), `cuda/card.cu`, `ffi/host.cpp`, `include/card/api.h`, `src/lib.rs`, `src/profile.rs` | the table's function `claim_tables`, in both builds, under `ONE_CALLER`, for one column: each unit (a claim on a segment of at least 2^J entries, or a block of 2^J entries for the claims on shorter ones) gets two tables of the equality polynomial over its high coordinates, of 2^(k/2) and 2^(k - k/2) entries (k = log - J), an entry of eq the product of one of each; its sums are cut into tiles of at most 2^max(16, J + 8) entries, a block of 256 threads a tile on the card, its values of eq in shared memory and its lanes added there; then a thread a sum adds the tiles' sums, and a thread a sum makes the weights. `fold_high` stays in the table; the engine no longer calls it |
| `tensor-card/src/engine.rs` | `claim_tables`: one call a claimed column, its units, claims, coordinates and tiles written as words into one buffer (`ColumnUnits`); the column made again once, as before |
| `tensor-host/src/batching.rs` (new), `src/main.rs`, `src/lib.rs` | `tensor card-batching TOKENS REPLY PIECE [request\|R\|both] [all\|off] [runs=K] [profile]` (feature `card-host`): the engine's batching of a model's request (`DESCRIPTION`) on synthetic values laid out as the request's columns, timed run by run, each run's words held to the first run's, with the claims' counts by the log of their segments |
| `tensor-host/src/memory.rs`, `src/card.rs` | the census counts the step's buffers as M41 makes them (`column_form`: a column's descriptions, its units' tables and its tiles' sums) in place of M38's table of eq; `claimed` and `table` visible to the bench |

Tests: `tensor-card/tests/batching.rs` (the batching from the claims' tables equal to `commit::batch`'s, point and
words, on random columns at three or four holds; since M41 also on segments of 2^17 and 2^18 entries in columns of 2^18
at J of 1, 2, 6, 9, 10 and 18: units of several tiles and tables of more than 256 entries);
`tensor-card/tests/engine.rs`, as before (every proof the CPU prover's at off, every block held, 2 blocks and 1);
`tests/m20/test_m41.py` (the card's check for a rental, `scripts/m41-card.sh`, its lines rendered from `card.rs`'s
format strings, run with a stand-in).
**No security claim.**

## R's copy once a session, and SP1 beside the next tensor proof (milestone M43)

Milestone M43 makes a session of Llama 3.1 8B's requests cheaper without changing a proof (`research/runs/M43-h200.md`,
`model/m43_plan.py`). Under the memory by form (`CARD_MEMORY=all` or N), `R`'s copy on the card and its side table are
made once a session, at the first request's first use of `R`, and handed from each request's engine to the next; in
milestone M42's session of Llama 3.1 8B the copy took 45.1 to 46.1 s of every request (measured). The copy is also
made a new way: packed to a byte an entry on the host's threads, straight from the weights file, and sent as bytes,
where M38's way made 8-byte values, sent them and packed them on the card. And a session has a third order,
`CARD_SP1=overlap`: SP1's proof of request k on a thread of its own while the card makes request k + 1's tensor proof,
one SP1 proof at a time. Every tensor proof and claim is the same bytes, and so are SP1's public values. It changes
`tensor-card` and `tensor-host`, and no verifier and no guest; no card has run it yet.

| Where | What M43 added or changed |
|---|---|
| `tensor-card/src/engine.rs` | `pack_i8` and `i8_of` (the table's int8 encoding on the host, an entry outside the class counted and named); `r_copy` packs each piece on the host's threads into a reused buffer and sends the bytes, the side table as before; `RHeld` (`R`'s copy and its cells): `keep_r` has the engine keep it after `R`'s opening, `give_r` gives it one made before, used only if it is of the same layout and classes, else made again; `take_r`, `r_made` (copies the engine made), `r_laps` (packed, sent, side table) |
| `tensor-card/Cargo.toml` | `rayon` `=1.12.0`, the version `tensor/model-prove` pins |
| `tensor/model-prove/src/witness.rs`, `store.rs`, `rstream.rs` | `fill_here`, `FromFile::segment_part` and `Reader::seg_part`: part of a segment of `R`'s values made from the mapped file into a slice, on the calling thread, the values of `segment` |
| `tensor-host/src/card.rs` | the session keeps `R`'s copy from one request's engine to the next, and gives it back with the card under `after` (`card_session_before_sp1`'s `r_copy_freed_MB`); the line `card_r_copy` (made, given or none; its bytes, entries and times); `CARD_SP1=overlap`; the prover `mock` for `card-session` (the guest in SP1's executor, its public values checked, no SP1 file written: a mock proof is no proof); `card_session_request` and `card_session` as M40 wrote them |
| `tensor-host/src/memory.rs` | `CARD_SP1=overlap`, counted as `beside`; the line `form_session`: what a session holds between two requests and its peak, the witness of a request that starts with `R`'s copy held |

Tests: `tensor-card/tests/rcopy.rs` (the host's encoding against the table's pack; `pack_i8`'s count and first misfit;
`R`'s copy byte for byte against the table's pack of `R`'s values on the synthetic models laid out and mapped and on
GPT-2 124M's file; a session's three requests through one copy, every proof the CPU prover's, at every block held on
the three templates and at 1 block on GPT-2's and Llama 3's; a copy of another layout made again; none kept under `off`; ignored, the copy timed
two ways); `tensor-host/tests/session.rs` (`the_orders_and_settings_give_the_same_bytes`: two requests of synth-b in a
session of each order at `off`, `all` and 2 with the prover `mock`, every tensor proof and claim `card-prove`'s, the
public values the same in every session, one copy of `R` a session under the memory by form, request 0's SP1 run beside
request 1's tensor proof under `overlap`; M40's ignored test with the three orders); `tensor-host/tests/order.rs`
(`overlap` in the census, and `form_session`). **No security claim.**
