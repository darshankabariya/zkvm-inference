# spike/m0: toolchain spike for milestone M0

Written 21 Nov 2026. Throwaway code that answers the M0 questions of `plan/BUILD-PLAN.md` in SP1's local
executor: does SP1 install and run on the development machine, can a guest read 100 MB of input, how is a
hint passed, and what does one multiply-accumulate in the field 2^61 - 1 cost in cycles. Nothing is proved
and no GPU is used. Later milestones do not depend on this directory, and nothing here is a security claim.

Results and their commands: `research/runs/M0-exit-test.md`. Summary: `research/log.md`, entry of 21 Nov 2026.

## What is here

| Path | What |
|---|---|
| `field/` | `no_std` library: seven multiply-accumulate loops in the field 2^61 - 1 and a slow reference built on 128-bit remainders. Its unit tests compare the two on the host. |
| `guest/` | Three SP1 programs: `m0-guest-io` (read, sum, SHA-256), `m0-guest-hint` (the hint example), `m0-guest-field` (runs one loop of `field/`). A separate Cargo workspace with its own lockfile. |
| `host/` | The `m0` command and the integration tests. Builds the guests through `sp1-build`, runs them with `sp1-sdk`'s executor and checks every committed value against a native computation. |

Two workspaces, because SP1's SHA-256 precompile is reached by patching the `sha2` crate, and that patch must
stay in the guest: the host's unpatched `sha2` is the native reference for the hash check.

Versions: SP1 crates `sp1-sdk`, `sp1-build` and `sp1-zkvm` 6.10.0 from crates.io, pinned with `=6.10.0`;
`cargo prove` reports commit `d83ed91`. The SP1 API used here was read in the source at that tag.

## Run

Prerequisites are in the root `README.md`, "Set up". From the repository root:

```
scripts/m0-exit-test.sh                       # every measurement below; 36 s in the recorded run
(cd spike/m0 && cargo test --release)         # the same checks at small sizes
scripts/m0-extra-runs.sh                      # repeats of the large runs, and larger inputs; 217 s
```

Single measurements, after `(cd spike/m0 && cargo build --release)`:

```
spike/m0/target/release/m0 io none 0                  # trivial guest: start-up only
spike/m0/target/release/m0 io both 100000000          # 100 MB: read, sum, SHA-256; add --no-gas to time the bare executor
spike/m0/target/release/m0 hint                       # honest hint, accepted
spike/m0/target/release/m0 hint --bad                 # wrong hint, rejected
spike/m0/target/release/m0 field 1000000              # cycles per field multiply-accumulate
```

`io` takes `none`, `read`, `sum`, `hash` or `both`. Lines starting with `RESULT` carry the figures; a
mismatch between guest and native prints `MISMATCH` and exits non-zero.

## The hint example

Host side (`host/src/lib.rs`, `run_hint`, and `host/src/main.rs`):

```rust
let honest = (a / b, a % b);            // computed natively by the host
let mut stdin = SP1Stdin::new();
stdin.write(&a);                        // input
stdin.write(&b);                        // input
stdin.write(&honest);                   // hint: the guest checks it, it does not compute it
let (public_values, report) = client.execute(HINT_ELF, stdin).await?;
```

Guest side (`guest/src/bin/hint.rs`):

```rust
let a: u64 = io::read();                // input
let b: u64 = io::read();                // input
let (q, r): (u64, u64) = io::read();    // hint: claimed a / b and a % b
let back = q.checked_mul(b).and_then(|x| x.checked_add(r));
assert!(r < b && back == Some(a), "hint rejected");
io::commit(&(a, b, q, r));
```

This uses SP1's input stream: `SP1Stdin::write`, `write_slice` or `write_vec` on the host, and
`sp1_zkvm::io::read` or `read_vec` in the guest. In SP1 6.10.0 the guest's read is two syscalls, `HINT_LEN`
and `HINT_READ`, and SP1's own source calls the stream "prover-controlled": whatever comes from it is a hint
in the sense of `docs/00-question.md`, and the guest must check it.

Other ways SP1 6.10.0 passes untrusted data to a guest, read in its source and not used here:

| Mechanism | Host side | Guest side |
|---|---|---|
| Unconstrained block | nothing | the `unconstrained! { ... }` macro of `sp1-lib` (re-exported as `sp1_zkvm::lib`) runs guest code outside the proof; inside it `io::hint` or `io::hint_slice` writes to the hint stream, and the constrained code reads the value back with `io::read` |
| Hook | `client.execute(elf, stdin).with_hook(fd, f)` registers a function for a file descriptor | `io::write(fd, bytes)` calls it; its replies arrive on the input stream |
| Proof as input | `SP1Stdin::write_proof` | `sp1_zkvm::lib::verify::verify_sp1_proof`, behind the `verify` feature (proof aggregation) |

## What one multiply-accumulate is

`field/src/lib.rs` documents each loop. In short: operands are read from input buffers that the guest views
in place (field elements as `u64`, weights as `i8`, hinted outputs as `i32`); `*_each` loops reduce the
product and the accumulator to `[0, p)` at every step; `*_lazy` loops add unreduced 128-bit products and
reduce once per 32 products (`ff`) or once at the end (`i8f`, `i32f`); `i8f2_lazy` multiplies each weight by
two field elements, which is the check run with two challenge vectors. The cost is the cycle count of a run
over one million elements minus that of a run over none. The guest is built with `opt-level = 3`, fat LTO
and one codegen unit by the Succinct toolchain's rustc 1.96.0-dev.
