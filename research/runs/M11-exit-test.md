# M11 exit test: transcript

Date: 27 Nov 2026. Milestone M11 of `plan/BUILD-PLAN.md`, "going public": the repository made ready for
strangers. **Result: the exit test of M11 in `plan/BUILD-PLAN.md` is met, up to what only the owner can do (section 11).** Nothing was rented and nothing was proved. The one thing that was measured is
how long the two existing proofs of the full request take to verify on the laptop.

**No security claim is made.** `VERIFIED` means that SP1's verifier accepts the proof for the recorded guest
program and that the public values are the claim. A refusal shows that this change was refused, and nothing about
changes that were not tried. The specifications are drafts that nobody else has reviewed, and the code is
unaudited.

| In a fresh clone, on the laptop | GPT-2 124M | Gemma 3 270M | Grade |
|---|---|---|---|
| The proof of the full request, 512 + 512 tokens | 1,276,755 bytes, SHA-256 `bbc4fb70...9b35`, of `research/runs/M9-exit-test.md` | 1,276,757 bytes, SHA-256 `47e5e4e0...54c8`, of `research/runs/M10-exit-test.md` | measured |
| Building the verifier, the Rust crates already downloaded | 22.19 s | 17.94 s | measured, one run |
| Verifying the proof, the first run of the newly built command | 0.55 s | 0.38 s | measured, one run |
| Ten changed copies of the proof and of the request | each refused for its reason | each refused for its reason | measured; nothing about changes that were not tried |
| `scripts/verify-release.sh`, both models, the two builds included | 42.50 s | | measured, one run |

What the exit test asks (`plan/BUILD-PLAN.md`, "Milestone M11", "Exit test"), and where it is shown:

| Asked for | Evidence |
|---|---|
| Every box of the checklist ticked in one pull request, each with how it was checked | `plan/PUBLIC-RELEASE-CHECKLIST.md`, which has the check under each box; sections 6 to 9 here have the commands. Four boxes are left open because only the owner can tick them: the description and topics, two on `CLAUDE.md`, and what the owner does after the merge |
| The suite passes in a fresh clone | section 5 |
| Every number in the README, `RESULTS.md`, `INTEGRATION.md` and the figures matches the output of its script | section 7 for those that `model/public.py` holds; section 10 for the others, which a verifier traced to the scripts that the documents cite |
| Two verifier agents that did not write the changes read the repository as strangers would, each in a fresh clone, and find nothing the checklist rules out (at most three rounds of fixes) | section 10 |
| The pull request ends with what only the owner can do | section 11, and the pull request |
| Beside: the proofs of the release prepared and verified (D-016) | section 2 |
| Beside: the model's files from Google's repository first, the downloads run once more in an empty clone | section 3 |
| Beside: the commits that name the provider or hold anything ruled out, listed; nothing rewritten | section 6 |

How to read it:

- **Sections 1, 2, 4 and 5 were recorded at commit `77d34c1` (`77d34c1f62647cf38df710cf492572509f938c16`) of branch
  `m11-go-public-2026-11-27`, in one fresh clone** that had no downloaded file, no Python environment and no
  build output. From outside the clone came the tools of `BUILDING.md`, "Set up", the packages in the caches of
  cargo and uv, and the two proof files, which are not tracked. **The first round of fixes after the verifiers
  (section 10) is commit `b6036af` (`b6036afc911aa64e2c0d3483da05c71704afde01`)**: it changed `scripts/m10-setup.sh`, the messages of
  `scripts/verify-release.sh`, three comments and messages of other scripts, `model/public.py`,
  `model/figures.py` with three of the figures, and documents; no program, no test and no exit test. Section 3,
  and the quick suite at the end of section 5, were therefore recorded at `b6036af`, in a third fresh clone. The
  second round's fixes, the commit that follows `20558fb`, changed documents, `CLAUDE.md`, `model/figures.py` and
  two of the figures, and no script that a test runs but that one; `python3 -I model/figures.py --check` and
  `python3 -I model/public.py --check` in section 7 are of that state.
  Sections 6 to 9 are of the working copy at the commit before this file's.
- **A first fresh clone, at commit `6e7ce44`, was lost** when the laptop restarted in the middle of the session:
  the session's scratch folder, which held it and its logs, was emptied. What the session had read from it
  before that, of which no file is left: `scripts/verify-release.sh` in 46.14 s, the two verifications in 0.38 s
  and 0.73 s; and the whole suite, which stopped in the exit test of M1 (section 4). Everything in this file is
  from the second clone. The logs of this record are in the ignored `out/m11/` of the working copy.
- Lines beginning with `$` are commands, run from the root of the clone; what follows is their output, with the
  paths of this laptop replaced by the scripts (`scrub` in `scripts/env.sh`). Of what `/usr/bin/time -l` prints,
  the wall time and the lines on memory are kept.
- **The rental provider's name, the value of the rental index and a remark on the rental account are searched
  for in sections 6 and 8 and written nowhere in this file**: where a command held one of them as its pattern,
  the pattern is shown as a word in angle brackets.
- Grades as in `README.md`. *Measured*: a figure that a command in this file printed about its own run.

## Transcript

### 1. The clone

```
$ git clone -q <the working copy of this repository> clone
$ cd clone && git checkout -q m11-go-public-2026-11-27
$ git rev-parse HEAD
77d34c1f62647cf38df710cf492572509f938c16
$ git status --short | wc -l
       0
$ mkdir -p out/release-v0.1.0 && cp <the working copy of this repository>/out/release-v0.1.0/*.proof out/release-v0.1.0/ && ls out/release-v0.1.0 attachments
attachments:
README.md

out/release-v0.1.0:
gemma3-270m-512x512.proof
gpt2-124m-512x512.proof
```

The two proof files are copies, under the names of the release, of `out/m9/gpu-m1/gpu-512x512-20261124T214847Z.proof`
and `out/m10/gpu/gpu-512x512-20261126T102811Z.proof` of the working copy, the proofs of the records of M9 and M10.

### 2. The two published proofs, verified with nothing but Rust, Python 3 and the clone

`scripts/verify-release.sh` with the two files in place, so that it downloads nothing: the release does not exist
yet, and its assets could not be fetched from a private repository. The download itself was tried only against a
folder of this machine that stands in for the release page (`tests/m5/test_scripts.py`, `VerifyRelease`).

```
$ /usr/bin/time -l scripts/verify-release.sh

## The two proof files, in out/release-v0.1.0, against release/v0.1.0/SHA256SUMS
bbc4fb706bdd59bcca8702a4d243aa4f111bc6786826526e4087581e1fac9b35  gpt2-124m-512x512.proof  (1276755 bytes) OK
47e5e4e01c070e2e2271a72d464a335289c452d81c0957b0caaa5b75e52d54c8  gemma3-270m-512x512.proof  (1276757 bytes) OK

# GPT-2 124M, the full request of 512 + 512 tokens

## Machine and tool versions
$ sysctl -n machdep.cpu.brand_string
Apple M4 Pro
$ uname -srm
Darwin 24.6.0 arm64
$ rustc --version
rustc 1.100.0 (0ef1bc386 2026-11-09)
$ python3 --version
Python 3.14.7

## Build of the verifier, which needs neither the SP1 SDK nor protoc nor the Succinct toolchain
$ /usr/bin/time -l env -u PROTOC cargo build --release --locked --manifest-path crates/verifier/Cargo.toml 2>&1 | grep -E '^(warning|error|    Finished)| real |maximum resident'
    Finished `release` profile [optimized] target(s) in 22.16s
       22.19 real        86.27 user         8.34 sys
           733446144  maximum resident set size

## The proof made on the GPU machine, verified here against the recorded model commitment
$ /usr/bin/time -l crates/verifier/target/release/intgpt2-verify --proof out/release-v0.1.0/gpt2-124m-512x512.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a 2>&1 && echo 'exit code 0'
expected program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5, guest file of 202456 bytes with sha256 c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c, SP1 6.10.0
expected claim: mode checked commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 512 tokens reply 512 tokens
proof file: 1276755 bytes, sha256 bbc4fb706bdd59bcca8702a4d243aa4f111bc6786826526e4087581e1fac9b35
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 4186 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 4154 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 6af01b0f725a2c158dba54086178d260a777a0152e2240615d9d86580e2cdd0f (a test aid)
VERIFIED
        0.55 real         0.06 user         0.01 sys
             8355840  maximum resident set size
             7111040  peak memory footprint
exit code 0

## The changed copies, each with one thing changed
$ python3 -I tests/m5/change.py out/release-v0.1.0/gpt2-124m-512x512.proof tests/requests/gpt2-512x512.txt out/release-v0.1.0/changed-gpt2
in out/release-v0.1.0/changed-gpt2:
  commitment.txt: the request with the first digit of the commitment changed
  semantics.txt: the request with another semantics identifier
  prompt.txt: the request with prompt token 0 changed from 464 to 465
  reply.txt: the request with reply token 511 changed from 373 to 374
  public-values.proof: the proof file with the last reply token changed in its public values, as in reply.txt
  flipped.proof: the proof file with one bit of byte 638377 of 1276755 changed
  half.proof: the first 638377 bytes of the proof file
  short.proof: the proof file without its last byte

## The verifier on the proof, on changed claims, changed public values, a changed and two truncated proofs, and a caller who contradicts the request
$ crates/verifier/target/release/intgpt2-verify --proof out/release-v0.1.0/gpt2-124m-512x512.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v1 --mode checked
VERIFIED
CASE 1 pass: accepted, exit code 0
$ crates/verifier/target/release/intgpt2-verify --proof out/release-v0.1.0/gpt2-124m-512x512.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --mode plain
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
CASE 2 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/release-v0.1.0/gpt2-124m-512x512.proof --request out/release-v0.1.0/changed-gpt2/commitment.txt --commitment 0143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-commitment: the proof is about another claim: another model commitment
CASE 3 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/release-v0.1.0/gpt2-124m-512x512.proof --request out/release-v0.1.0/changed-gpt2/semantics.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a --semantics intgpt2-v2
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
CASE 4 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/release-v0.1.0/gpt2-124m-512x512.proof --request out/release-v0.1.0/changed-gpt2/prompt.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 464, expected 465
CASE 5 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/release-v0.1.0/gpt2-124m-512x512.proof --request out/release-v0.1.0/changed-gpt2/reply.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED claim-reply: the proof is about another claim: reply token 511 is 373, expected 374
CASE 6 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/release-v0.1.0/changed-gpt2/public-values.proof --request out/release-v0.1.0/changed-gpt2/reply.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED public-values: the public values in the file are not those the proof commits to
CASE 7 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/release-v0.1.0/changed-gpt2/flipped.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
CASE 8 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/release-v0.1.0/changed-gpt2/half.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED file: not a proof file: io error: unexpected end of file
CASE 9 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/release-v0.1.0/changed-gpt2/short.proof --request tests/requests/gpt2-512x512.txt --commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED file: not a proof file: io error: unexpected end of file
CASE 10 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/release-v0.1.0/gpt2-124m-512x512.proof --request tests/requests/gpt2-512x512.txt --commitment 0143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
REFUSED request: the request file names another model commitment than --commitment
CASE 11 pass: refused for the expected reason, exit code 1
VERIFIER cases=11 faults=0

M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED

# Gemma 3 270M, the full request of 512 + 512 tokens

## Machine and tool versions
$ sysctl -n machdep.cpu.brand_string
Apple M4 Pro
$ uname -srm
Darwin 24.6.0 arm64
$ rustc --version
rustc 1.100.0 (0ef1bc386 2026-11-09)
$ python3 --version
Python 3.14.7

## Build of the verifier, which needs neither the SP1 SDK nor protoc nor the Succinct toolchain
$ /usr/bin/time -l env -u PROTOC cargo build --release --locked --manifest-path crates/verifier-gemma3/Cargo.toml 2>&1 | grep -E '^(warning|error|    Finished)| real |maximum resident'
    Finished `release` profile [optimized] target(s) in 17.92s
       17.94 real        92.15 user         7.73 sys
           725090304  maximum resident set size

## The proof made on the GPU machine, verified here against the recorded model commitment
$ /usr/bin/time -l crates/verifier-gemma3/target/release/intgpt2-verify --proof out/release-v0.1.0/gemma3-270m-512x512.proof --request tests/requests/gemma3-512x512.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1 2>&1 && echo 'exit code 0'
expected program: verifying key hash 0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181, guest file of 218040 bytes with sha256 186a2761088478185817a846cc39c687b6b23c17bfcc4ddb66506af92a96ff63, SP1 6.10.0
expected claim: mode checked commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 512 tokens reply 512 tokens
proof file: 1276757 bytes, sha256 47e5e4e01c070e2e2271a72d464a335289c452d81c0957b0caaa5b75e52d54c8
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 4188 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 4156 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 3f0fde64b808ca4f77b41a73ed10786e9799db620eecab5652feb64f3cc97d1a (a test aid)
VERIFIED
        0.38 real         0.05 user         0.01 sys
             8192000  maximum resident set size
             6930816  peak memory footprint
exit code 0

## The changed copies, each with one thing changed
$ python3 -I tests/m5/change.py out/release-v0.1.0/gemma3-270m-512x512.proof tests/requests/gemma3-512x512.txt out/release-v0.1.0/changed-gemma3
in out/release-v0.1.0/changed-gemma3:
  commitment.txt: the request with the first digit of the commitment changed
  semantics.txt: the request with another semantics identifier
  prompt.txt: the request with prompt token 0 changed from 2 to 3
  reply.txt: the request with reply token 511 changed from 1699 to 1700
  public-values.proof: the proof file with the last reply token changed in its public values, as in reply.txt
  flipped.proof: the proof file with one bit of byte 638378 of 1276757 changed
  half.proof: the first 638378 bytes of the proof file
  short.proof: the proof file without its last byte

## The verifier on the proof, on changed claims, changed public values, a changed and two truncated proofs, and a caller who contradicts the request
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/release-v0.1.0/gemma3-270m-512x512.proof --request tests/requests/gemma3-512x512.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1 --mode checked
VERIFIED
CASE 1 pass: accepted, exit code 0
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/release-v0.1.0/gemma3-270m-512x512.proof --request tests/requests/gemma3-512x512.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1 --mode plain
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
CASE 2 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/release-v0.1.0/gemma3-270m-512x512.proof --request out/release-v0.1.0/changed-gemma3/commitment.txt --commitment 017470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED claim-commitment: the proof is about another claim: another model commitment
CASE 3 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/release-v0.1.0/gemma3-270m-512x512.proof --request out/release-v0.1.0/changed-gemma3/semantics.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgpt2-v2
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
CASE 4 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/release-v0.1.0/gemma3-270m-512x512.proof --request out/release-v0.1.0/changed-gemma3/prompt.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 2, expected 3
CASE 5 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/release-v0.1.0/gemma3-270m-512x512.proof --request out/release-v0.1.0/changed-gemma3/reply.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED claim-reply: the proof is about another claim: reply token 511 is 1699, expected 1700
CASE 6 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/release-v0.1.0/changed-gemma3/public-values.proof --request out/release-v0.1.0/changed-gemma3/reply.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED public-values: the public values in the file are not those the proof commits to
CASE 7 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/release-v0.1.0/changed-gemma3/flipped.proof --request tests/requests/gemma3-512x512.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
CASE 8 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/release-v0.1.0/changed-gemma3/half.proof --request tests/requests/gemma3-512x512.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED file: not a proof file: io error: unexpected end of file
CASE 9 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/release-v0.1.0/changed-gemma3/short.proof --request tests/requests/gemma3-512x512.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED file: not a proof file: io error: unexpected end of file
CASE 10 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/release-v0.1.0/gemma3-270m-512x512.proof --request tests/requests/gemma3-512x512.txt --commitment 017470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED request: the request file names another model commitment than --commitment
CASE 11 pass: refused for the expected reason, exit code 1
VERIFIER cases=11 faults=0

M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED

BOTH PROOFS VERIFIED, 10 CHANGED CASES REFUSED FOR EACH
       42.50 real       179.17 user        16.49 sys
           733446144  maximum resident set size
             3047784  peak memory footprint
```

Each proof was accepted by its own verifier, and each of the ten changed copies of each refused for the reason
expected. The first verifier's `program.txt` names GPT-2's program and the second's Gemma's; the proofs are of
those programs, which milestone M11 did not change (section 5: the tests that hold them to their files).

**What was looked at in the two proof files before they were prepared for a release.** A proof file is binary.
Its strings of twelve characters or more are the names of SP1's chips (`Poseidon2WideDeg3`, `PrefixSumChecks`,
`PublicValues` and the like); no path, host name, user name or address is among them (`strings -n 6` of each,
searched for `/`, `home`, `root`, `users`, `host`, `@`, `.com`, `ssh`, `token`, `key`: chance matches of two or
three characters inside binary data, no word). The public values of each are its claim: the mode, the model
commitment, the semantics identifier, 512 prompt and 512 reply token ids, and a digest of logits.

### 3. The model's files: Google's repository first, and the copy when it refuses

`scripts/m10-setup.sh` as changed at M11 (`BUILDING.md`, "Set up"), at commit `b6036af`. On 27 Nov 2026 the
project's access to `google/gemma-3-270m` was still pending, so the first source could not hand out a file. Three
things were tried.

**A fault of the first version, found by a verifier.** `scripts/env.sh`, which every script reads, tells the
Hugging Face tools to stay offline, for the tests. The first version of the change ran its one command to
Google's repository under that setting: it could never have succeeded, and the refusal that the session first
recorded here was the tool's, not Google's. The command now runs without the setting, and the script prints what
the tool answered. Everything below is of the corrected script.

**a. Told to use Google's repository alone, the script stops, with the hub's answer.** Run in the working copy,
which holds the files of the copy; the last lines of its output; exit code 1.

```
$ M10_SOURCE=google scripts/m10-setup.sh
=== 2/6 Gemma 3 270M, into attachments/raw/gemma3
google/gemma-3-270m did not hand out its files to this machine. What the hf command said:
    Error: Access denied. Model 'google/gemma-3-270m' requires approval.
For Google's repository, its form must be accepted on the model's page and this machine logged in
(convert/.venv/bin/hf auth login).
M10_SOURCE=google: stopping here.
```

**b. A file that is not the published one stops it.** A stand-in for the `hf` command (a script of the session,
not tracked) "downloads" every file it is asked for as a file of one made-up line. The script takes the first
source to be open, downloads, and stops at the first file; exit code 1.

```
$ M10_HF=<a stand-in that hands out made-up files> scripts/m10-setup.sh
=== 2/6 Gemma 3 270M, into attachments/raw/gemma3
source: google/gemma-3-270m at revision 9b0cfec892e2bc2afd938c98eabe4e4a7b1e0ca1, with the login of whoever runs this
MISMATCH: model.safetensors is not the file that Hugging Face publishes for google/gemma-3-270m (536223056 bytes, sha256 abb58eb73aece5163624090d5383c59cbcdb9e9539ec84cb864f74386c4b21d5)
```

**c. In the empty clone, with nothing set, it falls back to the copy.** The folder of the stand-in's files was
moved aside first.

```
$ mv attachments/raw/gemma3 attachments/raw/gemma3-of-the-stand-in
$ /usr/bin/time -l scripts/m10-setup.sh

=== 1/6 Python environment convert/.venv (uv sync)
Checked 40 packages in 4ms
python 3.14.7 numpy 2.5.5 torch 2.15.0 transformers 5.24.0 tokenizers 0.23.3 sentencepiece 0.2.3

=== 2/6 Gemma 3 270M, into attachments/raw/gemma3
google/gemma-3-270m did not hand out its files to this machine. What the hf command said:
    Error: Access denied. Model 'google/gemma-3-270m' requires approval.
For Google's repository, its form must be accepted on the model's page and this machine logged in
(convert/.venv/bin/hf auth login).
Taking the copy that has no form, unsloth/gemma-3-270m, held to the same hashes.
The Gemma Terms of Use bind whoever runs this all the same.
source: the copy unsloth/gemma-3-270m at revision edcf1fe394ee1168e7c5538afd104cfb1f7947e6, without a token
model.safetensors         536223056 bytes  sha256 abb58eb73aece5163624090d5383c59cbcdb9e9539ec84cb864f74386c4b21d5  (downloaded)
tokenizer.model             4689074 bytes  sha256 1299c11d7cf632ef3b4e11937501358ada021bbdf7c47638d13c0ee982f2e79c  (downloaded)
config.json                    1372 bytes  sha256 7944b2cf8a011545b92c9158afef2cb681b076cace2e78eab350ec604a50ad82  (downloaded)
tokenizer.json             33384568 bytes  sha256 4667f2089529e8e7657cfb6d1c19910ae71ff5f28aa7ab2ff2763330affad795  (downloaded)
tokenizer_config.json       1155346 bytes  sha256 1233befa02fc7be3a6504c5ad20161f2f2b64009d232c3f6ba39e52afaaa0f76  (downloaded)
added_tokens.json                35 bytes  sha256 50b2f405ba56a26d4913fd772089992252d7f942123cc0a034d96424221ba946  (downloaded)
special_tokens_map.json         662 bytes  sha256 2f7b0adf4fb469770bb1490e3e35df87b1dc578246c5e7e6fc76ecf33213a397  (downloaded)

=== 3/6 what Hugging Face publishes for google/gemma-3-270m at revision 9b0cfec892e2bc2afd938c98eabe4e4a7b1e0ca1
model.safetensors: published sha256 abb58eb73aece5163624090d5383c59cbcdb9e9539ec84cb864f74386c4b21d5; pinned here: the same
tokenizer.model: published sha256 1299c11d7cf632ef3b4e11937501358ada021bbdf7c47638d13c0ee982f2e79c; pinned here: the same
tokenizer.json: published sha256 7d4046bf0505a327dd5a0abbb427ecd4fc82f99c2ceaa170bc61ecde12809b0c; pinned here: the same
config.json: published git blob id 48bf8ed00bfb682ff0d4713914e9934c85caae4f; pinned here: the same
tokenizer_config.json: published git blob id 550423832ceb5344d2910f2a099d79da8e850686; pinned here: the same
added_tokens.json: published git blob id e17bde03d42feda32d1abfca6d3b598b9a020df7; pinned here: the same
special_tokens_map.json: published git blob id 1a6193244714d3d78be48666cb02cdbfac62ad86; pinned here: the same

=== 4/6 Google's config.json, and the folder the float reference loads
config.json made again: 1352 bytes, git blob id 48bf8ed00bfb682ff0d4713914e9934c85caae4f, sha256 8983343e5bfbf8e336d222a522a1d781443491e9de2d081b8856f8fd26ab6046
IDENTICAL: it has the git blob id that Hugging Face publishes for Google's config.json

=== 5/6 the tracked token ids are what the model's tokenizer gives
ok: tests/prompts/gemma3.prompts.tokens.txt holds the token ids of tests/prompts/prompts.json: 20 texts, 1059 tokens, shortest 47, longest 58. The same ids from the tokenizer.json given.
ok: convert/calibration/gemma3.calibration.tokens.txt holds the token ids of convert/calibration/calibration.json: 12 texts, 743 tokens, shortest 48, longest 74. The same ids from the tokenizer.json given.
ok: tests/prompts/gemma3.long.tokens.txt is the first 1024 tokens of the texts of tests/prompts/gemma3.prompts.tokens.txt

=== 6/6 conversion to the integer weights file out/gemma3-int.bin
wrote out/gemma3-int.bin: 273120524 bytes, semantics intgemma3-v1
model commitment (SHA-256 of the file): 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df
calibration: 12 texts, 743 tokens
report: out/gemma3-convert-report.json
the commitment equals the one recorded in tests/expected/gemma3-int.digests.txt

=== what is on disk now (du counts in powers of 1024)
784M	convert/.venv
550M	attachments/raw/gemma3
 273120524 out/gemma3-int.bin

M10 SET-UP DONE (wall time of this script: 67 s)
       66.59 real        12.77 user         3.62 sys
          6908510208  maximum resident set size
             4112744  peak memory footprint
```

Step 3 of that output asks Hugging Face, without a token, what it publishes for Google's repository: all seven
pinned values are the published ones, among them the three that only the first source would use (the SHA-256 of
Google's `tokenizer.json` and the git blob ids of its three small files). **Not tried: a download from Google's
repository that succeeds.** The model commitment of the file made here is the recorded one.

### 4. The two set-ups in either order: a fault found, and corrected

In the first clone the set-up of GPT-2 was run after that of Gemma, the other order than `BUILDING.md` gives, and
the whole suite then stopped in the exit test of M1: its step "Unit tests that need the downloaded files" runs
every test of `convert/tests_download`, one of which, of the second architecture, failed with `ModuleNotFoundError:
No module named 'sentencepiece'`. The cause: `scripts/m1-setup.sh` made the Python environment with `uv sync
--extra float`, which removes every package that is not of that set, and SentencePiece, which
`scripts/m10-setup.sh` had installed, is not. The fault is of milestone M10, where the suite was not run whole.
`scripts/m1-setup.sh` now passes `--inexact`, which leaves such packages in place. In the clone of sections 1
and 2, after the set-up of Gemma 3 270M there (which fell back to the copy, as in section 3):

```
$ scripts/install-protoc.sh
$ /usr/bin/time -l scripts/m1-setup.sh

=== 1/3 Python environment convert/.venv (uv sync)
Checked 39 packages in 5ms
python 3.14.7 numpy 2.5.5 torch 2.15.0 transformers 5.24.0 safetensors 0.8.0 tokenizers 0.23.3

=== 2/3 GPT-2 124M, openai-community/gpt2 at revision 607a30d783dfa663caf39e06633721c8d4cfcd7e, into attachments/raw/gpt2
config.json                   665 bytes  sha256 0daed7749b4f02b8f76240d5444551d7b08712dab4d0adb8239c56ba823bb7b4  (downloaded)
merges.txt                 456318 bytes  sha256 1ce1664773c50f3e0cc8842619a93edc4624525b728b188a9e0be33b7726adc5  (downloaded)
model.safetensors       548105171 bytes  sha256 248dfc3911869ec493c76e65bf2fcf7f615828b0254c12b473182f0f81d3a707  (downloaded)
tokenizer.json            1355256 bytes  sha256 8414cab924d8b9b33013f0d221c5862f365ee9be39c5c2bfae8a5a9e970478a6  (downloaded)
tokenizer_config.json          26 bytes  sha256 5e04eb606e3a1583530a42e36c2a6b6615c86f34fe77e44d9ddeb43ff940931f  (downloaded)
vocab.json                1042301 bytes  sha256 196139668be63f3b5d6574427317ae82f612a97c5d1cdaf36ed2256dbf636783  (downloaded)

=== 3/3 conversion to the integer weights file out/gpt2-int.bin
ok: convert/calibration/calibration.tokens.txt holds the token ids of convert/calibration/calibration.json: 12 texts, 761 tokens, shortest 51, longest 87
wrote out/gpt2-int.bin: 128057104 bytes, semantics intgpt2-v1, head matrix equalised
model commitment (SHA-256 of the file): 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
calibration: 12 texts, 761 tokens
report: out/convert-report.json
the commitment equals the one recorded in tests/expected/gpt2-int.digests.txt

=== what is on disk now (du counts in powers of 1024)
784M	convert/.venv
531M	attachments/raw/gpt2
 128057104 out/gpt2-int.bin
uv keeps the packages it downloaded in its own cache, outside this checkout (uv cache dir).

M1 SET-UP DONE (wall time of this script: 112 s)
      111.87 real         7.62 user         9.02 sys
          2505965568  maximum resident set size
             3719528  peak memory footprint
$ convert/.venv/bin/python -I -c 'import sentencepiece; print("sentencepiece", sentencepiece.__version__, "is still installed")'
sentencepiece 0.2.3 is still installed
```

### 5. The whole suite

`scripts/test-all.sh`, every step, in the clone of sections 1, 2 and 4, at commit `77d34c1`. Its first step runs
`model/public.py --check` and `model/figures.py --check`; its step 8 holds both guest programs to the files that the
two `program.txt` name; its step 9 has the tests of `scripts/verify-release.sh`.

**The first run went across a sleep of the laptop and failed one test for that reason.** The lid was closed at
15:04 local time on 27 Nov 2026 (09:34 UTC), eight minutes into the run, and the laptop woke at 00:08 on 28 Nov
(18:38 UTC), as `pmset -g log` has it; in between, the suite went on in the short wakes that the system makes by
itself. Steps 1 to 14 passed. In step 15, a test of `scripts/m5-gpu-run.sh` with stand-ins failed: the script
tries a proof again if it failed within two minutes, and by the clock the stand-in's failure took 12,569 s. The
steps the run reached, and the failure:

```
$ /usr/bin/time -l scripts/test-all.sh
=== 1/17 cost model scripts run (model/model.py, designs.py, m0_sp1.py, m1_products.py, m1_runs.py, m2_guest.py, m3_bounds.py, m3_checked.py, m4_tamper.py, m5_proof.py, serving.py, m7_guest.py, m10_gemma3.py, m10_touched.py); the figures of README.md and INTEGRATION.md are those of the records (model/public.py --check), and the four figures of README.md are what model/figures.py draws from them
=== 2/17 packed kernel equals the plain loop (model/kernels)
=== 3/17 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
=== 4/17 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
=== 5/17 integer GPT-2 and integer Gemma 3, Python: primitives against the test vectors, synthetic models against plain integers; the check of the matrix products a second time in Python, on the synthetic models (convert/tests)
=== 6/17 integer GPT-2 and integer Gemma 3, Rust: the same vectors and synthetic models, the claim encoding, the native reference of a request, the check of the matrix products and the witness, and the native side of the tamper cases with a sweep over every hint of a request (crates/model, gemma3, claim, check, host), first with overflow checks, then optimised
=== 7/17 crates/model, crates/gemma3 and crates/check have no floating point and compile for SP1's guest target
=== 8/17 the guest in SP1's executor, in mode plain and in mode checked, equals the native forward pass on the synthetic models; claims and hints it must refuse; the tamper cases, each refused for its reason; the guest program holds no path of this machine and is the one the verifier accepts proofs of; its inner loops can be read; the command prove with SP1's mock prover (crates/sp1, crates/guest)
=== 9/17 the verifier on files that are no proofs and on forged ones, and its comparison of claims; the scripts of milestone M5 on made-up input; model/m5_proof.py on made-up lines; model/serving.py on made-up lines and the serving scripts (crates/verifier, tests/m5, tests/serving)
=== 10/17 full-size M0 exit test (scripts/m0-exit-test.sh)
M0 EXIT TEST PASSED
=== 11/17 M1 exit test on GPT-2 124M (scripts/m1-exit-test.sh)
M1 EXIT TEST PASSED
=== 12/17 M2 exit test, GPT-2 124M in the guest, mode plain (scripts/m2-exit-test.sh)
M2 EXIT TEST PASSED
=== 13/17 M3 exit test, GPT-2 124M in the guest, mode checked (scripts/m3-exit-test.sh)
M3 EXIT TEST PASSED
=== 14/17 M4 exit test, the tamper cases on GPT-2 124M in the guest (scripts/m4-exit-test.sh)
M4 EXIT TEST PASSED
=== 15/17 M5 exit test, part A, real proofs with SP1's CPU prover and the bundle for the GPU machine (scripts/m5-exit-test.sh)
FAIL: test_a_proof_that_fails_at_once_is_tried_again (__main__.GpuRun.test_a_proof_that_fails_at_once_is_tried_again)
Traceback (most recent call last):
  File "<repo>/tests/m5/test_scripts.py", line 271, in test_a_proof_that_fails_at_once_is_tried_again
    self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
    ~~~~~~~~~~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
AssertionError: 1 != 0 : request smallest, prover cpu, time cap 3 hours, a sample every 1 s
configuration -: CPUs all (all), 0 CPUs this script may run on, the container's quota none CPUs
Stand-in, 24576 MiB, 0.0
Darwin 24.6.0 arm64
PROGRAM bytes=1 sha256=stand-in
RUN proof=smallest label=- cpus=all cpu_list=all cpus_allowed=0 cpu_quota=none
start 2026-11-27T15:08:56Z: proof smallest, prover cpu, compressed
end   2026-11-27T18:38:25Z: proof smallest, exit code 1, 12569 s by the clock of this script
Could not connect to a socket (stand-in)
attempt 1 of the proof smallest failed
FAILED: the smallest proof could not be made
Ran 88 tests in 148.220s
FAILED (failures=1)
    33267.60 real      4472.86 user       235.02 sys
```

**The second run, with the laptop awake**, in the same clone, which by then held the build output and the files
of the first: the lines that name a step, the totals of the test commands, the last line of each exit test, and
the time and memory of the whole.

```
$ /usr/bin/time -l scripts/test-all.sh
=== 1/17 cost model scripts run (model/model.py, designs.py, m0_sp1.py, m1_products.py, m1_runs.py, m2_guest.py, m3_bounds.py, m3_checked.py, m4_tamper.py, m5_proof.py, serving.py, m7_guest.py, m10_gemma3.py, m10_touched.py); the figures of README.md and INTEGRATION.md are those of the records (model/public.py --check), and the four figures of README.md are what model/figures.py draws from them
ok
=== 2/17 packed kernel equals the plain loop (model/kernels)
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 3/17 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 4/17 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.78s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 5/17 integer GPT-2 and integer Gemma 3, Python: primitives against the test vectors, synthetic models against plain integers; the check of the matrix products a second time in Python, on the synthetic models (convert/tests)
Ran 47 tests in 16.825s
OK
=== 6/17 integer GPT-2 and integer Gemma 3, Rust: the same vectors and synthetic models, the claim encoding, the native reference of a request, the check of the matrix products and the witness, and the native side of the tamper cases with a sweep over every hint of a request (crates/model, gemma3, claim, check, host), first with overflow checks, then optimised
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.76s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.34s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.14s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.57s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.55s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.41s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.43s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.75s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 7/17 crates/model, crates/gemma3 and crates/check have no floating point and compile for SP1's guest target
no f32 or f64 in crates/model/src, crates/gemma3/src and crates/check/src
=== 8/17 the guest in SP1's executor, in mode plain and in mode checked, equals the native forward pass on the synthetic models; claims and hints it must refuse; the tamper cases, each refused for its reason; the guest program holds no path of this machine and is the one the verifier accepts proofs of; its inner loops can be read; the command prove with SP1's mock prover (crates/sp1, crates/guest)
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.84s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.69s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.92s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.50s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.83s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.92s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.71s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ok: model/guest_loops.py reads the guest's disassembly
=== 9/17 the verifier on files that are no proofs and on forged ones, and its comparison of claims; the scripts of milestone M5 on made-up input; model/m5_proof.py on made-up lines; model/serving.py on made-up lines and the serving scripts (crates/verifier, tests/m5, tests/serving)
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.25s
test result: ok. 0 passed; 0 failed; 10 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.25s
test result: ok. 0 passed; 0 failed; 10 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Ran 88 tests in 132.958s
OK
Ran 64 tests in 2.703s
OK
Ran 22 tests in 0.449s
OK
=== 10/17 full-size M0 exit test (scripts/m0-exit-test.sh)
           656130048  maximum resident set size
           540017648  peak memory footprint
          2257911808  maximum resident set size
          2040694848  peak memory footprint
          5529681920  maximum resident set size
          5316153856  peak memory footprint
          8457502720  maximum resident set size
          8245467784  peak memory footprint
           653672448  maximum resident set size
           539804608  peak memory footprint
           653852672  maximum resident set size
           539919296  peak memory footprint
           654589952  maximum resident set size
           540378144  peak memory footprint
           654442496  maximum resident set size
           539886504  peak memory footprint
wall time of this script: 36 s
M0 EXIT TEST PASSED
=== 11/17 M1 exit test on GPT-2 124M (scripts/m1-exit-test.sh)
ok: tests/prompts/prompts.tokens.txt holds the token ids of tests/prompts/prompts.json: 20 texts, 1070 tokens, shortest 47, longest 78
ok: convert/calibration/calibration.tokens.txt holds the token ids of convert/calibration/calibration.json: 12 texts, 761 tokens, shortest 51, longest 87
Ran 14 tests in 58.032s
OK
wall time of this script: 174 s
M1 EXIT TEST PASSED
=== 12/17 M2 exit test, GPT-2 124M in the guest, mode plain (scripts/m2-exit-test.sh)
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.81s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.68s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.48s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.50s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.83s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.94s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.43s
      143.91 real       400.81 user        10.99 sys
          9085157376  maximum resident set size
          9159630096  peak memory footprint
wall time of this script: 170 s
M2 EXIT TEST PASSED
=== 13/17 M3 exit test, GPT-2 124M in the guest, mode checked (scripts/m3-exit-test.sh)
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.57s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.80s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.74s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.39s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.50s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.82s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.96s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.45s
       29.22 real        56.35 user         1.44 sys
          7590297600  maximum resident set size
          7304189976  peak memory footprint
wall time of this script: 61 s
M3 EXIT TEST PASSED
=== 14/17 M4 exit test, the tamper cases on GPT-2 124M in the guest (scripts/m4-exit-test.sh)
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.72s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.63s
      633.92 real      1090.37 user        43.17 sys
          8642199552  maximum resident set size
          6945987472  peak memory footprint
wall time of this script: 761 s
M4 EXIT TEST PASSED
=== 15/17 M5 exit test, part A, real proofs with SP1's CPU prover and the bundle for the GPU machine (scripts/m5-exit-test.sh)
        0.21 real         0.03 user         0.04 sys
            57556992  maximum resident set size
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.25s
test result: ok. 0 passed; 0 failed; 10 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.83s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.41s
Ran 88 tests in 133.651s
OK
Ran 64 tests in 2.675s
OK
       44.67 real       329.31 user        67.31 sys
         10125459456  maximum resident set size
         13295794432  peak memory footprint
        0.03 real         0.03 user         0.00 sys
             8093696  maximum resident set size
             6832512  peak memory footprint
       23.80 real       170.86 user        37.32 sys
         12190973952  maximum resident set size
          8954162504  peak memory footprint
       44.37 real       333.64 user        64.69 sys
         12920127488  maximum resident set size
         13276280776  peak memory footprint
       42.10 real       318.35 user        57.84 sys
         13047971840  maximum resident set size
         12963035128  peak memory footprint
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.12s
wall time of this script: 467 s
M5 EXIT TEST, PART A, PASSED
=== 16/17 M7 exit test, GPT-2 124M in the guest with the program of M7, both requests, and mode plain (scripts/m7-exit-test.sh)
       30.25 real        58.26 user         1.58 sys
          7327563776  maximum resident set size
          7038097240  peak memory footprint
      169.72 real       362.77 user        12.37 sys
         11919491072  maximum resident set size
         15327129144  peak memory footprint
      131.87 real       369.30 user         7.87 sys
         11629019136  maximum resident set size
         11341964192  peak memory footprint
wall time of this script: 339 s
M7 EXIT TEST PASSED
=== 17/17 M10 exit test, part A: the integer Gemma 3 270M natively and in the guest, its tamper cases, a CPU proof of a synthetic model with the second verifier (scripts/m10-exit-test.sh)
ok: tests/prompts/gemma3.prompts.tokens.txt holds the token ids of tests/prompts/prompts.json: 20 texts, 1059 tokens, shortest 47, longest 58. The same ids from the tokenizer.json given.
ok: convert/calibration/gemma3.calibration.tokens.txt holds the token ids of convert/calibration/calibration.json: 12 texts, 743 tokens, shortest 48, longest 74. The same ids from the tokenizer.json given.
ok: tests/prompts/gemma3.long.tokens.txt is the first 1024 tokens of the texts of tests/prompts/gemma3.prompts.tokens.txt
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.05s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Ran 21 tests in 12.971s
OK
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.56s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.81s
Ran 9 tests in 56.680s
OK
       69.53 real       139.44 user         3.37 sys
          9500475392  maximum resident set size
          9394511264  peak memory footprint
        6.07 real        15.39 user         0.55 sys
          3082878976  maximum resident set size
          2837203560  peak memory footprint
      317.44 real       648.40 user        21.66 sys
         12114149376  maximum resident set size
         19678984832  peak memory footprint
     1073.74 real      2062.24 user        64.32 sys
         10634412032  maximum resident set size
          9155436632  peak memory footprint
       45.58 real       337.69 user        69.80 sys
         11662016512  maximum resident set size
         13494941592  peak memory footprint
        0.03 real         0.03 user         0.00 sys
             8208384  maximum resident set size
             7012760  peak memory footprint
       45.79 real       355.21 user        66.18 sys
         14214594560  maximum resident set size
         12653082784  peak memory footprint
       40.76 real       321.36 user        56.04 sys
         14215380992  maximum resident set size
         12947388528  peak memory footprint
       24.49 real       181.47 user        38.79 sys
         12361170944  maximum resident set size
          9331551752  peak memory footprint
       44.67 real       331.17 user        66.16 sys
         13348667392  maximum resident set size
         12761249688  peak memory footprint
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.46s
wall time of this script: 2154 s
M10 EXIT TEST, PART A, PASSED
wall time of this script: 4388 s
ALL TESTS PASSED
     4388.88 real     10452.04 user       908.52 sys
         14215380992  maximum resident set size
             3916112  peak memory footprint
```

It ended with `ALL TESTS PASSED`.

**The quick suite at the commit of the fixes, `b6036af`**, in the third fresh clone, after the set-up of section 3
and `scripts/m1-setup.sh --env-only`: the first round of fixes changed two scripts and the two scripts of the
public figures after the runs above, and this run has the steps that read them (1 and 9).

```
$ /usr/bin/time -l scripts/test-all.sh --quick
=== 1/17 cost model scripts run (model/model.py, designs.py, m0_sp1.py, m1_products.py, m1_runs.py, m2_guest.py, m3_bounds.py, m3_checked.py, m4_tamper.py, m5_proof.py, serving.py, m7_guest.py, m10_gemma3.py, m10_touched.py); the figures of README.md and INTEGRATION.md are those of the records (model/public.py --check), and the four figures of README.md are what model/figures.py draws from them
ok
=== 2/17 packed kernel equals the plain loop (model/kernels)
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 3/17 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 4/17 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.92s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 5/17 integer GPT-2 and integer Gemma 3, Python: primitives against the test vectors, synthetic models against plain integers; the check of the matrix products a second time in Python, on the synthetic models (convert/tests)
Ran 47 tests in 18.393s
OK
=== 6/17 integer GPT-2 and integer Gemma 3, Rust: the same vectors and synthetic models, the claim encoding, the native reference of a request, the check of the matrix products and the witness, and the native side of the tamper cases with a sweep over every hint of a request (crates/model, gemma3, claim, check, host), first with overflow checks, then optimised
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.02s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.42s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.56s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.84s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.72s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.33s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.95s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 7/17 crates/model, crates/gemma3 and crates/check have no floating point and compile for SP1's guest target
no f32 or f64 in crates/model/src, crates/gemma3/src and crates/check/src
=== 8/17 the guest in SP1's executor, in mode plain and in mode checked, equals the native forward pass on the synthetic models; claims and hints it must refuse; the tamper cases, each refused for its reason; the guest program holds no path of this machine and is the one the verifier accepts proofs of; its inner loops can be read; the command prove with SP1's mock prover (crates/sp1, crates/guest)
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.91s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.25s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.80s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.56s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.91s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.10s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.28s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ok: model/guest_loops.py reads the guest's disassembly
=== 9/17 the verifier on files that are no proofs and on forged ones, and its comparison of claims; the scripts of milestone M5 on made-up input; model/m5_proof.py on made-up lines; model/serving.py on made-up lines and the serving scripts (crates/verifier, tests/m5, tests/serving)
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.38s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.26s
test result: ok. 0 passed; 0 failed; 10 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.28s
test result: ok. 0 passed; 0 failed; 10 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Ran 88 tests in 137.162s
OK
Ran 64 tests in 2.892s
OK
Ran 22 tests in 0.501s
OK
=== 10/17 full-size M0 exit test: skipped (--quick)
=== 11/17 M1 exit test on GPT-2 124M: skipped (--quick)
=== 12/17 M2 exit test, GPT-2 124M in the guest, mode plain: skipped (--quick)
=== 13/17 M3 exit test, GPT-2 124M in the guest, mode checked: skipped (--quick)
=== 14/17 M4 exit test, the tamper cases on GPT-2 124M in the guest: skipped (--quick)
=== 15/17 M5 exit test, part A, real proofs with SP1's CPU prover: skipped (--quick)
=== 16/17 M7 exit test, GPT-2 124M in the guest with the program of M7: skipped (--quick)
=== 17/17 M10 exit test, part A, the integer Gemma 3 270M: skipped (--quick)
wall time of this script: 480 s
ALL TESTS PASSED
      480.42 real      1995.81 user       134.73 sys
          3551379456  maximum resident set size
             3998056  peak memory footprint
```

It ended with `ALL TESTS PASSED`.

### 6. History: what the commits hold, listed and not rewritten

The branch as it was when this was run. For each thing: how many commits have a tree that holds it, and the
commits whose own diff adds or removes a line with it. `out/m11/history.sh`, a script of the session, runs `git
grep` on every commit's tree and `git log -G` for each pattern.

```
$ out/m11/history.sh <the provider's name> <the remark on the rental account>
commits on this branch: 183
identities: 19 Darshan <a noreply address>;164 darshankabariya <an address>
commit messages with a line Co-Authored-By: 163; with a session link: 152

## the rental provider's name
the tree of 176 of 183 commits holds such a line (first da6b9e8 2026-11-20, last c920333 2026-11-27); commit messages with one: 0
commits whose diff adds or removes such a line:
  34f6528 2026-11-27 M11: no rental provider named, no dollar figure from a rental index (D-014)
  714f3dc 2026-11-26 Plan milestones M10 (a second architecture) and M11 (going public)
  760a36f 2026-11-25 Plan milestone M9: feed the GPU (a better machine, SP1's settings)
  35d56b9 2026-11-22 M5 part A: record the exit test (sections 1 to 3 and 5); the card and the terms; bring the documents up to date
  da6b9e8 2026-11-20 Collect research notes, cost model and draft specs

## the value of the rental index
the tree of 176 of 183 commits holds such a line (first da6b9e8 2026-11-20, last c920333 2026-11-27); commit messages with one: 0
commits whose diff adds or removes such a line:
  34f6528 2026-11-27 M11: no rental provider named, no dollar figure from a rental index (D-014)
  05d3e54 2026-11-23 M6: record the proof of 512 + 512 tokens; M6 passes
  a7d3aa0 2026-11-22 M3 correction: third recording of the test suite and the test of the cause (sections 5 to 8); run times in the README
  e8ce7f8 2026-11-22 M3 correction: third recording of the exit test and the runs (sections 1 to 4); documents
  12d8518 2026-11-22 M3 correction: record the whole test suite again and the test of the cause (sections 5 to 8); run times in the README
  aa20ac3 2026-11-22 M3 correction: record the exit test and the runs again (sections 1 to 4); bring the documents up to date
  f545b4f 2026-11-22 M3: record the whole test suite (sections 5 to 7); run times in the README
  bf9f831 2026-11-22 M3: record the exit test and the runs up to 512 + 512 tokens (sections 1 to 4); bring the documents up to date
  da6b9e8 2026-11-20 Collect research notes, cost model and draft specs

## the dollar figures of the estimates at that index
the tree of 176 of 183 commits holds such a line (first da6b9e8 2026-11-20, last c920333 2026-11-27); commit messages with one: 0
commits whose diff adds or removes such a line:
  34f6528 2026-11-27 M11: no rental provider named, no dollar figure from a rental index (D-014)
  05d3e54 2026-11-23 M6: record the proof of 512 + 512 tokens; M6 passes
  4a85c01 2026-11-23 M5 part B fix round 2: record the proof of 64 + 64 tokens; the documents say what was proved
  57cbd3d 2026-11-23 M5 part B: record the first proof of GPT-2 124M; M5 passes
  a7d3aa0 2026-11-22 M3 correction: third recording of the test suite and the test of the cause (sections 5 to 8); run times in the README
  e8ce7f8 2026-11-22 M3 correction: third recording of the exit test and the runs (sections 1 to 4); documents
  12d8518 2026-11-22 M3 correction: record the whole test suite again and the test of the cause (sections 5 to 8); run times in the README
  aa20ac3 2026-11-22 M3 correction: record the exit test and the runs again (sections 1 to 4); bring the documents up to date
  f545b4f 2026-11-22 M3: record the whole test suite (sections 5 to 7); run times in the README
  bf9f831 2026-11-22 M3: record the exit test and the runs up to 512 + 512 tokens (sections 1 to 4); bring the documents up to date
  f2ea571 2026-11-22 M2: record the whole test suite (sections 5 and 6); run times in the README
  da453ca 2026-11-22 M2: record the exit test (sections 1 to 4) and bring the documents up to date
  da6b9e8 2026-11-20 Collect research notes, cost model and draft specs

## a remark on the rental account
the tree of 60 of 183 commits holds such a line (first 760a36f 2026-11-25, last 6e7ce44 2026-11-27); commit messages with one: 1
commits whose diff adds or removes such a line:
  770697d 2026-11-27 M11: the README by stages, three guides, the roadmap by stage, the release notes
  34f6528 2026-11-27 M11: no rental provider named, no dollar figure from a rental index (D-014)
  760a36f 2026-11-25 Plan milestone M9: feed the GPU (a better machine, SP1's settings)

## a home path of the development machine
the tree of 0 of 183 commits holds such a line (first , last ); commit messages with one: 0
commits whose diff adds or removes such a line:
```

So the provider's name, the index and the dollar figures computed from it are in every commit from the first one,
`da6b9e8`, to `c920333`, the last before the commit of M11 that took them out, `34f6528`; and they are in every
branch that holds those commits. No commit message names the provider; one, of `760a36f`, holds the remark on the
rental account. No commit holds a home path of the development machine. Every commit that is not a merge made on
GitHub carries the owner's own address as author and committer, and most messages carry a line `Co-Authored-By`
and a link to the coding session that made the commit. **Nothing was rewritten**: a rewrite changes every commit
hash that the records cite, and is the owner's decision (`plan/DECISIONS.md`, D-014).

The descriptions of the pull requests are published with the repository too:

```
$ gh pr list --state all --limit 100 --json number,title,state,body | <a search of each description>
22 pull requests, descriptions scanned for the provider's name, prices, the rental index, account details and home paths
0 descriptions with a hit
```

Their comments and review comments were searched for the provider's name and the remark on the account as well:
none. Three more commits with the provider's name are on two branches that were never merged (`8862ed3` and
`6118547` on `plan-m10-llama-2026-11-26`, `9226942` on `plan-m7-m8-2026-11-24`), as a verifier found: 179 of the
185 commits of all branches. GitHub also keeps the head of each of the 22 pull requests under a name of its own,
which a rewrite of the branches would not change. On 27 Nov 2026 the repository had 23 branches on GitHub, this
one among them, was private, had issues enabled, the description
"Research: proving llm inference in a general-purpose zkVM" and no topics (read, not changed).

### 7. The numbers of the public documents against the records

`model/public.py` derives every figure that `README.md` states about the two models from the records, and those
that `INTEGRATION.md` shares with it, and with `--check` requires each, written as printed, to stand in them. The
times of section 2 are read from this file. The other figures of `INTEGRATION.md`'s table "What it cost here" (the
sizes of the weights files and of the hints, the memory, the CPUs of the containers) are printed by the scripts
that the table cites, `model/m5_proof.py --m9` and `--m10` and `model/m10_gemma3.py`, and were traced to them by a
verifier (section 10).

```
$ python3 -I model/public.py --check
measured inputs: research/runs/M2-exit-test.md, M3-exit-test.md, M6-exit-test.md, M8-exit-test.md, M9-exit-test.md, M10-exit-test.md, serving-time.md, M11-exit-test.md
== the full request, 512 prompt + 512 reply tokens, proved once on one rented NVIDIA L40S (times and sizes measured; multiples and GPU-hours derived)
  GPT-2 124M, first proof of the full request (research/runs/M6-exit-test.md): 6,358.076 s of proving, 1.77 GPU-hours; proof 1,276,755 bytes, sha256 00c8c139941c663fc872221b8340a3f6f68aa76e751b1d990839004df5428aa6; b = 3.0962e-02 GPU-s per served reply; multiple of serving cost 2.05 x 10^5
  GPT-2 124M, cheaper digests and tuned code (research/runs/M8-exit-test.md): 4,673.533 s of proving, 1.30 GPU-hours; proof 1,276,755 bytes, sha256 f8b575fbf26ae587da9a21cfb81fe8a46a24b09ab592e25d51e64016093a6207; b = 3.0962e-02 GPU-s per served reply; multiple of serving cost 1.51 x 10^5
  GPT-2 124M, more CPUs and eight of SP1's core workers (research/runs/M9-exit-test.md): 2,484.701 s of proving, 0.69 GPU-hours; proof 1,276,755 bytes, sha256 bbc4fb706bdd59bcca8702a4d243aa4f111bc6786826526e4087581e1fac9b35; b = 3.0962e-02 GPU-s per served reply; multiple of serving cost 8.02 x 10^4; on the laptop, in a fresh clone, its verifier built in 22.19 s and verified it in 0.55 s (measured, one run, research/runs/M11-exit-test.md)
  Gemma 3 270M, the second architecture (research/runs/M10-exit-test.md): 5,254.337 s of proving, 1.46 GPU-hours; proof 1,276,757 bytes, sha256 47e5e4e01c070e2e2271a72d464a335289c452d81c0957b0caaa5b75e52d54c8; b = 4.3907e-02 GPU-s per served reply; multiple of serving cost 1.20 x 10^5; on the laptop, in a fresh clone, its verifier built in 17.94 s and verified it in 0.38 s (measured, one run, research/runs/M11-exit-test.md)
  scripts/verify-release.sh, both proofs, the builds of the two verifiers included: 42.50 s (measured, one run, research/runs/M11-exit-test.md)
  GPT-2 124M, the newest proof over the first: 0.391 times the proving time (derived; two proofs, two machines, two programs)
  the two models on the full request, in round figures: about 10^5 times serving; a reply served in 0.03 to 0.04 GPU-seconds at full load took 41 to 88 minutes to prove (derived)
  on the laptop's CPU, a small synthetic model of each architecture (measured; says nothing about the real models): GPT-2 124M's architecture 37.281 s of proving (research/runs/M5-exit-test.md); Gemma 3 270M's architecture 36.074 s of proving (research/runs/M10-exit-test.md)
  the matrix products in the whole model run as ordinary code, GPT-2 124M on 16 + 16 tokens: 97.26 % of the cycles (cycles measured, share derived)
== the stages (stage 1 projected on the full request; stage 2 measured; stages 3 and 4 not estimated yet)
  stage 1, the whole model as ordinary code, GPT-2 124M: 24,147,804,228 cycles for 16 + 16 tokens in SP1's executor (measured); the full request 166,619 to 247,300 s of proving, 46 to 69 hours, multiple 5.38 x 10^6 to 7.99 x 10^6 (projected: never run on that request, never proved)
  stage 2, the products checked, on 16 + 16 tokens: 3,260,186,740 cycles against 24,116,716,849 for the same program computing them, 7.40 times fewer (derived from measured runs)
  stage 2, GPT-2 124M, first proof of the full request: multiple 2.05 x 10^5
  stage 2, GPT-2 124M, cheaper digests and tuned code: multiple 1.51 x 10^5
  stage 2, GPT-2 124M, more CPUs and eight of SP1's core workers: multiple 8.02 x 10^4
  stage 2, Gemma 3 270M, the second architecture: multiple 1.20 x 10^5
  the target of the question: 1,000 to 10,000 times serving (docs/00-question.md); the newest proof of GPT-2 124M is 8.0 times above its upper end, that of Gemma 3 270M 12.0 times (derived)
  stage 3 (an inner-product precompile) and stage 4 (a tensor unit): not estimated yet
== the integer models beside their float models, and what the second model touched
  GPT-2 124M: the float model's top token at 1,050 of 1,070 positions of the 20 prompts, 98.13 % (counts measured, research/runs/M1-exit-test.md; percentage derived)
  Gemma 3 270M: the float model's top token at 1,015 of 1,059 positions of the 20 prompts, 95.85 % (counts measured, research/runs/M10-exit-test.md; percentage derived)
  crates/check/src/: 3 files, 154 lines added, 0 changed or removed, for the second architecture (derived, model/m10_touched.py)
  crates/model/src/: 2 files, 53 lines added, 0 changed or removed, for the second architecture (derived, model/m10_touched.py)
  crates/guest/: 0 files, 0 lines added, 0 changed or removed, for the second architecture (derived, model/m10_touched.py)
  crates/claim/: 0 files, 0 lines added, 0 changed or removed, for the second architecture (derived, model/m10_touched.py)
  crates/verifier/src/: 0 files, 0 lines added, 0 changed or removed, for the second architecture (derived, model/m10_touched.py)
== check: every figure above, as printed, in the documents that state it
  all there
$ python3 -I model/figures.py --check
docs/figures: 4 figures, each what model/figures.py writes; no script, no link, no external font; light and dark; still under reduced motion
```

The table of what the second architecture touched, which `README.md` and `ADDING-A-MODEL.md` quote. Since M11 it
compares with the commit that merged milestone M10, so that later work is not counted:

```
$ python3 -I model/m10_touched.py
== what milestone M10 touched: git diff --numstat a8e8ad0 4101e01 (derived)
   148 files; 20,117 lines added, 322 lines removed
   area                               new files  changed  deleted  lines added  lines removed
   specification                              1        0        0          565              0
   converter and Python references           13        7        0        1,693             24
   model: the first one                       1        1        0           53              0
   model: the second one                      6        0        0          916              0
   guest: the first program                   0        0        0            0              0
   guest: the second program                  7        0        0        1,424              0
   claim                                      0        0        0            0              0
   check                                      0        3        0          154              0
   verifier: its code                         0        0        0            0              0
   verifier: its lockfile                     0        1        0            8              0
   verifier: the second build                13        0        0        2,327              0
   tests and their data                      42        7        0        3,944              5   (3 binary)
   prover, host side                          1       12        0          632            140
   scripts                                    5        7        0        1,029             88
   cost model                                 2        2        0          880             27
   documents and records                      2       15        0        6,492             38
== the paths that must not change (plan/BUILD-PLAN.md, "What must not change")
   crates/check/src/                    3 file(s), +154 -0: checked.rs changed +50 -0, lib.rs changed +5 -0, request.rs changed +99 -0
                                        the check: field, challenges, the three checks, Checked; no line that was there before was changed or removed
   crates/verifier/src/                 no file touched                      the verifier's code
   crates/verifier/program.txt          no file touched                      the program of the integer GPT-2 that the verifier accepts
   crates/guest/                        no file touched                      the guest of the integer GPT-2
   crates/claim/                        no file touched                      the claim of SPEC-0001 as bytes
   crates/model/src/                    2 file(s), +53 -0: lib.rs changed +7 -0, shape.rs new +46 -0
                                        the integer GPT-2; no line that was there before was changed or removed
   specs/SPEC-0001-claim.md             no file touched                      the claim
   specs/SPEC-0002-checked-matmul.md    no file touched                      the check's specification
   specs/SPEC-0003-integer-gpt2.md      no file touched                      the integer GPT-2's specification
   tests/expected/gpt2-int              no file touched                      the recorded digests of GPT-2 124M
   tests/requests/gpt2-                 no file touched                      the recorded requests of GPT-2 124M
== SP1: no file of SP1 is in this repository; what names its release
   17 dependencies on SP1's crates in crates/*/Cargo.toml at 4101e01, pinned to: =6.10.0
   lines about them changed in the manifests that were there before M10: 0
```

Does each script of the cost model still print what its record quotes? `out/m11/blocks.py`, a script of the
session: for each script, how many of the lines it prints stand in its record word for word, how many with the
same numbers in other words, and the others.

```
$ python3 -I out/m11/blocks.py
model/m0_sp1.py  against M0-exit-test.md: 148 lines, 141 word for word, 7 reworded with the same numbers, 0 other
model/m1_products.py  against M1-exit-test.md: 43 lines, 43 word for word, 0 reworded with the same numbers, 0 other
model/m1_runs.py  against M1-exit-test.md: 19 lines, 19 word for word, 0 reworded with the same numbers, 0 other
model/m2_guest.py  against M2-exit-test.md: 101 lines, 99 word for word, 0 reworded with the same numbers, 2 other
      other: model/designs.py assumed 5, 10, 40 instructions per nonlinear value at milestone M2, which left it unchanged: this figure is from a request with 528 a
      other: for design 2, where the products are checked and this part stays as it is: the forward pass outside the products and the arg-max project to 8.89e+09 c
model/m3_checked.py  against M3-exit-test.md: 137 lines, 135 word for word, 0 reworded with the same numbers, 2 other
      other: plain over checked: 7.41 times the cycles, 5.06 times the PGU (derived). A cycle of mode checked is reported at more gas than one of mode plain (the t
      other: mode plain on the same request with the guest of this milestone, same program as the checked run (measured, 2 runs in this file, the same counts in ea
model/designs.py  against M3-exit-test.md: 74 lines, 73 word for word, 0 reworded with the same numbers, 1 other
      other: the nonlinear values at 10 instructions each (assumed): 5.5e+10 cycles; total with them 3.4e+11
model/m4_tamper.py  against M4-exit-test.md: 84 lines, 84 word for word, 0 reworded with the same numbers, 0 other
model/m5_proof.py  against M5-exit-test.md: 119 lines, 119 word for word, 0 reworded with the same numbers, 0 other
model/m5_proof.py --m6 against M6-exit-test.md: 38 lines, 38 word for word, 0 reworded with the same numbers, 0 other
model/serving.py  against serving-time.md: 37 lines, 37 word for word, 0 reworded with the same numbers, 0 other
model/m7_guest.py  against M7-exit-test.md: 77 lines, 77 word for word, 0 reworded with the same numbers, 0 other
model/m5_proof.py --m8 against M8-exit-test.md: 107 lines, 107 word for word, 0 reworded with the same numbers, 0 other
model/m5_proof.py --m9 against M9-exit-test.md: 227 lines, 227 word for word, 0 reworded with the same numbers, 0 other
model/serving.py --proofs research/runs/M9-exit-test.md against M9-exit-test.md: 39 lines, 39 word for word, 0 reworded with the same numbers, 0 other
model/m5_proof.py --m10 against M10-exit-test.md: 134 lines, 133 word for word, 0 reworded with the same numbers, 1 other
      other: 218.51 s   2,528,657,408 bytes =  2.53 GB  /usr/bin/time -l scripts/test-all.sh --quick
model/serving.py --m10 against M10-exit-test.md: 34 lines, 34 word for word, 0 reworded with the same numbers, 0 other
model/m10_gemma3.py  against M10-exit-test.md: 49 lines, 49 word for word, 0 reworded with the same numbers, 0 other
model/m10_gemma3.py --runs against M10-exit-test.md: 38 lines, 37 word for word, 0 reworded with the same numbers, 1 other
      other: == the checked guest of the integer Gemma 3 in SP1's executor (research/runs/M10-exit-test.md), beside GPT-2 124M with the program of milestone M7 (re
model/m10_gemma3.py --tamper against M10-exit-test.md: 19 lines, 18 word for word, 1 reworded with the same numbers, 0 other
```

The lines that are not word for word: `m0_sp1.py`, seven lines whose remark on `designs.py` is in the past tense
since milestone M3, with the same numbers; `m2_guest.py`, two lines that the record of M2 itself lists as reworded
since, with the same figures; `m3_checked.py`, two lines of a later recording of M3, whose figures stand in the
record's sections 4 and 8; `designs.py`, one line on Llama 3.1 8B that was added after the record of M3;
`m5_proof.py --m10`, the time of a command of a later section of the same record; `m10_gemma3.py --runs`, a
heading that names the record where the record's own run named its log. No figure differs.

### 8. The other checks of the checklist

**Private material in the tracked files.** `out/m11/private.py`, a script of the session, reads every tracked file
that is text and counts the lines that hold each thing. The user name is in the addresses of this repository.

```
$ python3 -I out/m11/private.py <the provider's name> <the remark on the rental account> <the owner's GitHub user name>
tracked files: 372, of them read as text: 359
the rental provider's name: 0
a remark on the rental account: 0
the value of the rental index: 0
a dollar figure with a decimal point (shell lines of transcripts and scripts apart): 0
a home path (the folder of users on macOS or on Linux, then a name): 0
a mail address other than a noreply one: 0
an internet address (four numbers with dots) outside lockfiles: 0
a token or key by its form (hf_, ghp_, sk-, BEGIN ... PRIVATE KEY): 0
a link to a coding session: 0
a path in a lockfile (path = "/ or file://): 0
the owner's GitHub user name: 17; the first: README.md:50
files tracked under attachments/ and out/: attachments/README.md
```

The first searches of the session for dollar figures and for internet addresses used `git grep -E` with `\b`,
which this git does not read as a word boundary: they matched nothing whatever the files held. The script above
replaced them, and found one more figure, a cost per block in dollars inside a quotation of a vendor's post in
`research/evidence/openvm-findings.md`, which was taken out with the others.

**The sources of `docs/06-sources.md`.** Each link of the file was asked for once, with `curl`, on 27 Nov 2026;
for the two entries that are a base address followed by page names (SP1's documentation, the archive of
`rustup-init`), the pages were asked for. 74 addresses: 71 answered
200. The others are pages of files on GitHub at a pinned commit, which answered 504 to the scripted request; the
same files at the same commits were then asked of GitHub's API, which has each:

```
504 https://github.com/0xPolygonHermez/zisk/blob/8fb64a9e0328a0cafe8ed84cc1ae808279869d6a/docs/ziskemu-op-costs.md
504 https://github.com/a16z/jolt/blob/fe1cc674aa40a6036ff7310ee2344644bb45093a/book/src/how/optimizations/inlines.md
504 https://github.com/AbdelStark/tessera/blob/0f93332a3a72ebb0c076de2d2896147008429275/docs/perf/v0.1/decision.md
$ gh api repos/OWNER/REPO/contents/PATH?ref=COMMIT --jq .sha     (for each of them)
api: ba53ee63817828cbcb0962adf51f8f0a94335a95  https://github.com/0xPolygonHermez/zisk/blob/8fb64a9e0328a0cafe8ed84cc1ae808279869d6a/docs/ziskemu-op-costs.md
api: 8400fa712d28c579d3b14f8d5700958425325cfd  https://github.com/a16z/jolt/blob/fe1cc674aa40a6036ff7310ee2344644bb45093a/book/src/how/optimizations/inlines.md
api: a04de176ffd0eda6171c25f293b469b856a95820  https://github.com/AbdelStark/tessera/blob/0f93332a3a72ebb0c076de2d2896147008429275/docs/perf/v0.1/decision.md
```

**Where Gemma 3 270M is named.** Every tracked document and script was listed with how often it names the model,
the terms and the link to them. The sentence (Google's model, the Gemma Terms of Use with the link, the Prohibited
Use Policy, that `scripts/m10-setup.sh` downloads it and binds whoever runs it) was added to `ADDING-A-MODEL.md`,
`RESULTS.md`, `crates/README.md`, `convert/README.md`, `tests/README.md`, `specs/SPEC-0004-integer-gemma3.md`,
`docs/00-question.md`, `docs/FAQ.md` and to the heads of `scripts/m5-bundle.sh`, `m10-exit-test.sh`,
`m10-gpu-runs.sh` and `serve-gemma3-gpu.sh`; it stood in `README.md`, `INTEGRATION.md`, `BUILDING.md`,
`scripts/m10-setup.sh` and the notes of the release. Not given it: source files that carry `gemma3` as the name
of an architecture, the plans, the records and the log.

**The rest**, each a command of the session whose result the checklist states: the four specifications begin with
"Status: **Draft**"; `git log -- tests/prompts convert/calibration` has two commits, the texts of M1 and the token
ids of M10; GPT-2's licence at the pinned commit has both sentences that the checklist quotes; SP1's newest
release is `v6.10.0`, of 23 Oct 2026, the one pinned here; quoted passages of 40 characters or more in the 46
documents outside `research/runs/`: 693, the longest verbatim one about 600 characters, a comment of a source
file with its file and lines.

### 9. The four figures

Written by `model/figures.py` into `docs/figures/` (section 7 holds the tracked files to it):

```
$ wc -c docs/figures/*.svg
6727 docs/figures/how-a-reply-is-proved.svg
6467 docs/figures/one-prover.svg
6430 docs/figures/stages.svg
13252 docs/figures/the-check.svg
32876 total
```

How they were looked at: each file was drawn by a browser without a window (Chrome, `--headless --screenshot`)
into a picture, once with the colours of the light scheme and once with those of the dark one, and the pictures
were read; the first figure also as it stands 4.5 s into its animation, with the second model's card and the
GPU's card picked out. Two faults were found that way and corrected in the script: a label over a subtitle in the
third figure, and a line of text cut off at the edge of the fourth. The pictures are not tracked. Not looked at:
the figures on GitHub's own pages, in its light and its dark theme, and with reduced motion set in a system.
**That is for the owner.** Each file paints its own background, so that it reads on either page whatever the
reader's system says.

What the pull request adds once the branch is pushed: that GitHub serves each of the four files from the branch.

### 10. The verifiers, and the rounds of fixes

Two verifier agents that had not written the changes read the repository as strangers would, each in a clone of
its own at commit `fdf1777`, and changed nothing. They were told not to build or to run the suite, which was
running in another clone. One had the numbers and the claims, the other what must not go public, the licences
and terms, and whether the guides can be followed. Both were cut off once, when the laptop lost its network on
going to sleep, and were resumed where they had stopped. What follows is their reports as the session read them.

**Round 1, the numbers and the claims: no wrong number; 12 findings, 2 of them serious.** About 45 numbers of
`README.md`, 24 of `INTEGRATION.md`, 54 of `ADDING-A-MODEL.md` and those of `RESULTS.md`, "Milestone M11", were
traced to a script or a record and match, with their grades; 20 figures of `docs/01-baseline.md` and 14 of
`docs/02-designs.md` match `model/model.py` and `model/designs.py`; no derived number stood as measured.

| Finding | What was done |
|---|---|
| Serious: the first figure drew the guest program as fixed and its legend said "the same for every model", while each model is its own guest program | the figure draws SP1 and the check as fixed and the model's own guest program as swapped; the legend says "the same for both models"; the README's lines under it say that each model has its own program, key and build of the verifier |
| Serious: the README's first sentence, "A laptop can check that a language model's answer was computed as claimed", read alone, implies a sound check and the served model | now "A laptop can verify a proof that a language model gave this reply to this prompt ... for an integer version of the model", and the agreement of the integer models with the float ones is in the lines under the first table |
| "Today's fast proofs of inference are built for one family of models at a time" was uncited and at odds with "Related work" | reworded, with the link to the prior art |
| `model/public.py --check` did not hold the share of the products, the two fidelity figures and the lines added to the check | it derives and holds them now |
| Stage 4 said "not estimated yet" without saying that early figures exist | it says so, as stage 3 did |
| `RESULTS.md` dated M9 on 25 Nov 2026 in its new table, and 24 Nov 2026 (UTC) elsewhere | 24 Nov 2026 (UTC), in the table and in `plan/ROADMAP.md` |
| "this repository's first line" in `RESULTS.md` is no longer the first line | "the README's first line at the time" |
| The second figure gave GPT-2's proof size for a proof of either model | "about 1.3 MB", which both are |
| 97.26 % stood without its request | "on 16 + 16 tokens" |
| "The verifier's code: nothing" left out the lockfile's one package; the table of `ADDING-A-MODEL.md` left out two areas | said in the README; the table has every area |
| The check was called Freivalds' check, and "r is random" | "a variant of Freivalds' check": the guest derives the vector from a hash of the hints, and whether that keeps the original's guarantee is named as the open question; the figure says "r is not chosen" |
| For a stranger: GPT-2's serving was timed on another machine than its proof; "in under a second" leaves out the build | both said |

**Round 1, what goes public: 14 findings, 3 of them serious.** It confirmed by its own searches that no tracked
file names the provider or holds the index, a home path, an address, a token or a key; that nothing of either
model is tracked; the licence files and the licence field of all 16 package manifests; that every script,
subcommand and flag that the guides name exists; and the counts of section 6 for this branch.

| Finding | What was done |
|---|---|
| Serious: the history holds what the files no longer do; three more commits on two unmerged branches; a rewrite pushed to this repository would not remove them or the pull requests' heads | the owner's decision; section 6 and the pull request say it |
| Serious: wording that described the rental provider more closely than decision D-014 means | several sentences reworded; three details of the summary of the terms made general (and more in round 2) |
| Serious: `scripts/m10-setup.sh` asked Google's repository under the offline setting of `scripts/env.sh`, so it could never succeed and its refusal was not Google's | corrected and run again (section 3) |
| The notes of the release carry one of the four conditions of section 3.1 of the Gemma terms and read as if that met the section; the notice file was not tracked | the notes say which condition is carried and which are not, and that whether more is owed is the owner's to decide; `release/v0.1.0/NOTICE-gemma.txt` is tracked |
| The plans keep the owner's words on the rental's money and account | left: the owner's judgement; the checklist says so under its first box |
| `research/evidence/gemma3-findings.md` said the model's files had gone to one machine that was destroyed after the run | corrected from the record of M10 |
| `BUILDING.md`: `--quick` also skips the exit test of M10; a full run also needs `scripts/m10-setup.sh`, and with it the Gemma terms | said, in bold |
| Stale pointers in two scripts; two places said the request of 64 + 64 tokens is not tracked | corrected |
| `INTEGRATION.md` cited a heading that `RESULTS.md` does not have, and gave no command that builds the prover with CUDA | both corrected |
| `git checkout v0.1.0` fails until the release exists, and `scripts/verify-release.sh` then ended with curl's bare error | the script says what may be the matter; `release/README.md` tells the owner to create the release with the switch to public |
| `scripts/verify-release.sh`: a relative folder, `RELEASE_URL`, a folder with a space | said in its header; a folder with a space is refused |
| The Gemma sentence was missing in `plan/ROADMAP.md`; GPT-2's licence without a link in `ADDING-A-MODEL.md` | added |
| Script names such as `m10-setup.sh` show a milestone number in the README | left: the plan of M11 names those scripts for the README |
| `docs/explainer.html` loads fonts from Google and carried a stray tag | `docs/README.md` already said what the page loads; the tag is gone |

It also named boxes of the checklist that were ticked on a check which could not have shown what the box says:
that every statement about another project is sourced, and that every number has a grade, both of which leaned on
the verifiers for the older documents, which neither had been asked to read; and the box on Google's repository.
The notes under those boxes now say what was and was not checked, and the older documents' statements about
other projects went to the second round.

**Round 2**, at commit `20558fb`, by the same two verifiers, each resumed in its clone: the fixes of round 1,
this record, and one reading that round 1 had left out.

*The numbers and the claims: 4 findings, none serious; eleven of its twelve findings confirmed fixed, one partly.*
`model/public.py --check` and `model/figures.py --check` pass; the five times of section 2 match the transcript
and stand the same in the five documents that state them; no number wrong or wrongly graded.

| Finding | What was done |
|---|---|
| This record held a line with a placeholder for this round | this text |
| This record said that `model/public.py` derives every figure of `INTEGRATION.md`; it derives those that the README shares | section 7 says which figures it holds and which were traced by hand |
| The new sentence under the README's first table gave 98.13 % and 95.85 % without the sample or the grade | "of 20 short prompts (counts measured, percentages derived)" |
| The third figure said "r is not chosen", which reads as a reassurance on the open point; the second figure still said "random challenges" and "a random projection" | "r is not picked by a verifier: the guest derives it from a hash of the hints"; "derive the challenges from that hash", "by a projection onto the challenges"; the README says "an open question", not "the" |

*What goes public: 10 findings, 1 serious; eight of its fourteen findings confirmed fixed, three partly, three
left to the owner as the checklist says.* It read the corrected `scripts/m10-setup.sh` and
`scripts/verify-release.sh` line by line and found nothing broken and no way for a token to be printed; it found
the release's notes plain on what the notice carries; and it found no tracked file, this record among them, that
holds the provider's name, the index's value, the remark on the account or the rental tool's path.

| Finding | What was done |
|---|---|
| Serious: after round 1 other sentences, two of them written by the fix itself, still told a reader where the provider's name had stood | reworded, in the rules file, a decision, the log, an evidence file, the checklist and this record. What is left is the reasoning of decision D-014 itself and the general description of the terms: how far to go is the owner's call, and the history names the provider in any case (section 6) |
| `BUILDING.md` still said that the request of 64 + 64 tokens has to be made first | corrected |
| This record said three files lie in the ignored folder of the release; the notice is tracked since round 1 | corrected (section 11) |
| The log had no entry for the rounds of fixes | the entry of milestone M11 has them |
| `docs/03-prior-art.md`: five of seven operation libraries named without a source; a sentence on Jolt Atlas that is an inference; a line on zkml-blueprints with no link; two papers of which only the abstracts are on record | each now says what was read and what was not |
| `docs/04-zkvm-choice.md`: "RISC Zero is the slowest by a wide margin" on figures that exist for three of the six systems only | "the lowest rate of the three that have third-party figures", with what they were measured on, and "not a ranking of the six" |
| Estimates for this workload without a grade in the line (the number of Jolt proofs a reply would need), and the cap of SP1's network without a source | graded as derived estimates for a workload those systems were not built for; the source given |
| A sentence that the estimates "price" proving on rented cards, which they no longer do | reworded |

**The reading that the checklist's box on statements about other projects needed.** The second verifier read
`docs/01-baseline.md`, section 3, `docs/03-prior-art.md` and `docs/04-zkvm-choice.md`: about 145 statements about
other projects. Its account: versions with commit and date, a grade and a date in every row of rates, "checked
for SP1 and OpenVM; not checked for the others" where it matters, the caveat that these are estimates for a
workload none of the systems was built for, nothing disparaging; and the misses of the last four rows above, all
in sourcing or wording. It did not open the sources themselves.

**Round 3**, at commit `7d09432`, a last look by both at the fixes of round 2. *The numbers and the claims:* the
four fixes confirmed, both checks pass, and one new finding, not serious: the search of section 8 counted this
record's own copy of its line on home paths, whose label spelt the pattern out, and so reported one home path
where none is tracked. The script's label no longer spells the pattern, and section 8 shows its output as it is
now. *What goes public:* the fixes confirmed, a last search of every tracked file for the provider's name, the
index's value, the remark on the account and the rental tool's path found none, and three findings, none
serious: one more sentence of the log that said where lines with the name had stood; a sentence of this record
that went beyond the verifier's own question; and "the other three have self-reported rates only" in
`docs/04-zkvm-choice.md`, where Jolt has none. All three corrected in the commit after `7d09432`, which changed
documents and nothing else. That was the third round of fixes, the last that the plan allows; what the verifiers
left to the owner is in section 11.

### 11. Open, for the owner

0. **The owner's word in the session, at its end (27 Nov 2026, UTC):** the release and the switch to public
   wait until the open items of stage 2 are done (`plan/ROADMAP.md`); this pull request makes neither, and the
   README's section "Check a real proof yourself" stays as written until then. Three of those items change both
   guest programs (several requests per proof, the weights hashed with Poseidon2, the pass over the head
   matrix): after any of them the two proofs prepared here no longer verify against `main`, and the release
   needs new proofs, with their SHA-256 and times in the documents.
1. **Merge**, then, when the time comes, **create the release `v0.1.0`** with the two proofs and `NOTICE-gemma.txt`
   (`release/README.md` has the commands; the two proofs are in the ignored `out/release-v0.1.0/` of the working
   copy, and the notice is tracked, `release/v0.1.0/NOTICE-gemma.txt`). Whether more than the notice is owed for
   the Gemma proof under section 3.1 of the Gemma terms is the owner's to decide before publishing it. Until it exists, `git checkout v0.1.0` and the download of `scripts/verify-release.sh` do not work,
   and both stand in the README.
2. **Switch to public; set the description and the topics; keep issues enabled.**
3. **The history** (section 6): the provider's name and the rental index in 176 commits of this branch and three
   more on unmerged branches, the owner's address as author, the links to coding sessions in commit messages,
   23 branches and the heads of 22 pull requests. Publish as it is, or start the public repository anew from
   one commit; a rewrite pushed to this repository would leave the pull requests' heads and the other
   branches.
4. **`CLAUDE.md`** was changed in a commit of its own: approve or revert. The two older boxes of the checklist on
   it are still open.
5. **The copyright line** of `LICENSE-MIT` says "The zkvm-inference authors".
6. **"Why this exists"** in the README is a draft in the owner's first person, for the owner to rewrite.
7. **Google's repository**: once the access is granted, `M10_SOURCE=google scripts/m10-setup.sh` in an empty
   clone tries the one path that could not be tried.
8. **The figures on GitHub**, in both themes (section 9).
