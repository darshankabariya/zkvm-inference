# crates

The Rust code of the prover, as far as it exists. The plan for the whole is `plan/ARCHITECTURE.md`.

| Crate | What it is | Since |
|---|---|---|
| `model` (`intgpt2-model`) | the integer forward pass of `specs/SPEC-0003-integer-gpt2.md`: `no_std` with `alloc`, no floating point, no dependencies, generic over the model configuration read from the weights file. Every matrix product goes through the trait `Products` (`src/product.rs`) | milestone M1 |
| `claim` (`intgpt2-claim`) | what one run of the guest is about, as bytes: mode, model commitment, semantics identifier, prompt, reply. `no_std`, no dependencies. The encoding is written out at the top of `src/lib.rs` | milestone M2 |
| `host` (`intgpt2-host`, command `intgpt2`) | native command: digests of logits, greedy replies, the model commitment; a threaded implementation of `Products`; since M2 also request files and the native reference for one request | milestone M1 |
| `guest` (`intgpt2-guest`) | the SP1 program. Mode plain (design 1): it computes the whole forward pass itself, with `model` as its only model code. Mode checked (design 2) is milestone M3 and is refused | milestone M2 |
| `sp1` (`intgpt2-sp1`, command `intgpt2-sp1`) | the SP1 side of the host: compiles the guest, runs it in SP1's local executor and compares what it commits with the native reference | milestone M2 |

Not built yet: the check of a matrix product (`crates/check`), mode checked of the guest, proving, and a
verifier. Nothing here has been proved, and no security claim is made for any of it.

## Three Cargo workspaces

| Workspace | Members | Why separate |
|---|---|---|
| the top-level `Cargo.toml` | `model`, `claim`, `host` | plain Rust, builds in seconds, needs nothing of SP1 |
| `guest/` | `guest` | compiled for `riscv64im-succinct-zkvm-elf` by the Succinct toolchain, and patches `sha2` so that SHA-256 goes through SP1's precompiles. The patch must not reach the host, whose unpatched `sha2` computes the native values |
| `sp1/` | `sp1` | needs the SP1 SDK, a large build that needs `protoc`, and the Succinct toolchain: its build script compiles `guest/` with `sp1-build`, using the versions of `guest/Cargo.lock` (`--locked`) |

SP1 crates are pinned with `=6.10.0` (`sp1-zkvm` in the guest, `sp1-sdk` and `sp1-build` in `sp1/`), the
release installed with `sp1up --version v6.10.0` (commit `d83ed91`). The SP1 API used was read in the
source at that tag (`research/evidence/sp1-findings.md`, section H8).

## What the guest does

Input, from SP1's input stream: the claim as bytes, then the weights file. The guest stops with a panic,
which SP1 reports as exit code 1, unless

1. the claim is well formed and names the semantics `intgpt2-v1`;
2. the SHA-256 of the weights file equals the model commitment in the claim, and the file is a valid
   weights file (SPEC-0003, section 5.3);
3. at every reply position the reply token is the top token of the logits at the position before, for the
   forward pass over the prompt followed by the reply (`specs/SPEC-0001-claim.md`, section 3).

Then it commits, as public values, the claim byte for byte as it read it, followed by 32 bytes: the
SHA-256 of the logits it compared, as little-endian int32, position after position. **That digest is a
test aid**: it lets a test compare the guest's logits with the native ones bit for bit. It is not part of
the claim of SPEC-0001 and would be dropped from a prover.

Three things to know about it:

- The forward pass runs over all `P + R` positions, in three calls of `Model::extend`: positions `0` to
  `P - 2` without the output head, positions `P - 1` to `P + R - 2` with it, and the last position without
  it. The last reply token predicts nothing, so SPEC-0001 does not need the pass at its position; it is
  made all the same, so that a request has the positions that the yardstick and `model/designs.py`
  count.
- The mode is a field of the claim and so of the public values. It says how the guest computed, not what
  is claimed. In `src/main.rs` it chooses the implementation of `Products` and nothing else: mode checked
  will put its own implementation there.
- The encoding of the claim is the one of this build (`claim/src/lib.rs`). SPEC-0001 leaves the encoding
  of the public inputs open.

## Cycle tracking

The guest prints marker lines for SP1's cycle tracker, and `intgpt2-sp1` prints the totals as `REGION`
lines: cycles and number of entries per region. `sp1-sdk` needs its feature `profiling` for this, which
`sp1/Cargo.toml` turns on. Each marker is one `write` syscall of a constant string; a region with nothing
in it has 6 cycles (measured: the region `empty` of every run).

| Region | What it covers |
|---|---|
| `hash-weights` | SHA-256 of the weights file |
| `load-weights` | `Model::new`: the validity rules and decoding the int32 arrays |
| `forward` | the three calls of the forward pass; the next two groups lie inside it |
| `product-1-attn` to `product-7-head` | the seven kinds of matrix product of SPEC-0003, section 7: every call of `Products` |
| `other-embedding` | from the start of a call of the forward pass to its first product: embedding, first LayerNorm, quantise |
| `other-after-1-attn` to `other-after-7-head` | from the end of a product of that kind to the start of the next product, or to the end of the call. After the scores of a head, for example, come requantisation, the exp table and the normalisation, until the mix of that head starts |
| `argmax` | the arg-max rule at the reply positions |
| `logits-digest` | the test aid |
| `commit` | writing the public values |
| `empty` | nothing: two markers one after the other |

`model/m2_guest.py` turns these lines into the figures the documents quote.

## Commands

From the repository root. The first block needs nothing of SP1; `out/gpt2-int.bin` needs
`scripts/m1-setup.sh` first.

```
cargo test                      # model, claim, host; with overflow checks
cargo test --release
cargo build --release
target/release/intgpt2 digests --weights out/gpt2-int.bin --tokens tests/prompts/prompts.tokens.txt --layers
target/release/intgpt2 greedy  --weights out/gpt2-int.bin --tokens tests/prompts/prompts.tokens.txt --new 16
target/release/intgpt2 commit  --weights out/gpt2-int.bin
target/release/intgpt2 make-request --weights out/gpt2-int.bin --tokens tests/prompts/prompts.tokens.txt --id p01 --prompt 16 --new 16
target/release/intgpt2 request --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt
```

`make-request` prints a request file: the first 16 tokens of sequence `p01` as the prompt, and the greedy
reply of 16 tokens that the model writes to them. `request` prints the native reference for a request
file: the digest of the logits at the reply positions, and whether the reply is the greedy reply.

The second block needs the SP1 toolchain and `protoc` (root `README.md`, "Set up"):

```
(cd crates/sp1 && cargo test --release)     # the guest against native on the synthetic models; a few seconds once built
(cd crates/sp1 && cargo build --release)
crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request tests/requests/gpt2-16x16.txt
scripts/m2-exit-test.sh                     # the same run with its checks and derived figures
```

`execute` runs the guest on the request, computes the native reference and compares the committed claim,
the verdict on the reply and the digest of the logits; any difference prints `MISMATCH` and exits
non-zero. Add `--no-gas` for the bare executor, which reports no cycle count and needs far less memory.
The run on GPT-2 124M with 16 + 16 tokens took 245.1 s and a peak memory footprint of 5.30 GB on the
development machine; with `--no-gas`, 235.1 s and 0.69 GB (measured, one run each:
`research/runs/M2-exit-test.md`, sections 2 and 4).

The tests of `model`, `claim` and `host` read the vectors and synthetic models under `tests/`; they need no
download. So do the tests of `sp1`, which run the guest on the three synthetic models: every request
accepted, with the digest of the logits equal to the native one, and the claims the guest must refuse (a
wrong reply token, another commitment, a changed weight byte, another semantics identifier, mode
checked, a token id outside the vocabulary, too many positions, bytes that are not a claim).
