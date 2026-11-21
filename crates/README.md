# crates

The Rust code of the prover, as far as it exists. The plan for the whole is `plan/ARCHITECTURE.md`.

| Crate | What it is | Since |
|---|---|---|
| `model` (`intgpt2-model`) | the integer forward pass of `specs/SPEC-0003-integer-gpt2.md`: `no_std` with `alloc`, no floating point, no dependencies, generic over the model configuration read from the weights file. Every matrix product goes through the trait `Products` (`src/product.rs`) | milestone M1 |
| `host` (`intgpt2-host`, command `intgpt2`) | native command: digests of logits, greedy replies, the model commitment; a threaded implementation of `Products` | milestone M1 |

There is no guest, no check of a product and no proof yet. `model` compiles for SP1's guest target
(`scripts/test-all.sh`, step 7), but has not been run there.

```
cargo test                      # with overflow checks
cargo test --release
cargo build --release
target/release/intgpt2 digests --weights out/gpt2-int.bin --tokens tests/prompts/prompts.tokens.txt --layers
target/release/intgpt2 greedy  --weights out/gpt2-int.bin --tokens tests/prompts/prompts.tokens.txt --new 16
target/release/intgpt2 commit  --weights out/gpt2-int.bin
```

The tests read the vectors and synthetic models under `tests/`; they need no download. The three commands
on `out/gpt2-int.bin` need `scripts/m1-setup.sh` first.
