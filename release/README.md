# Releases

For each release, this folder holds what the repository tracks of it: the SHA-256 of the proof files that are
published with it (`SHA256SUMS`) and the notes that stand on its page (`NOTES.md`). The proof files themselves
are assets of the release on GitHub and are never tracked (`plan/DECISIONS.md`, D-016): a proof verifies only
against the guest program that made it, so a release ties the proofs to the code they verify with.
`scripts/verify-release.sh`, at the tag `v0.1.0`, downloads and verifies the proofs of `v0.1.0` (it was removed from
`main` on 14 Dec 2026); `scripts/verify-release-b.sh` the proof of build B of `v0.2.0` (below).

## How a release is made

By the maintainer; nothing here is done by a script of the repository. For `v0.1.0`, with the two proofs in the
ignored folder `out/release-v0.1.0/`, at the commit of `main` that the release is to mark. The third asset is
tracked: `release/v0.1.0/NOTICE-gemma.txt`, one sentence, the notice that the Gemma Terms of Use word (their
section 3.1). `NOTES.md` says what that notice does and does not do.

```
(cd out/release-v0.1.0 && shasum -a 256 -c ../../release/v0.1.0/SHA256SUMS)
scripts/verify-release.sh                      # with the files in place it downloads nothing
gh release create v0.1.0 --repo darshankabariya/zkvm-inference --target main \
  --title "v0.1.0" --notes-file release/v0.1.0/NOTES.md \
  out/release-v0.1.0/gpt2-124m-512x512.proof out/release-v0.1.0/gemma3-270m-512x512.proof \
  release/v0.1.0/NOTICE-gemma.txt
```

`gh release create` makes the tag `v0.1.0` at that commit. Then check the release as a stranger would, in a
fresh clone with nothing in `out/`: `git checkout v0.1.0 && scripts/verify-release.sh` downloads both proofs
from the release and must end with `BOTH PROOFS VERIFIED`. The assets of a private repository need a login:
there, fetch them first with `gh release download v0.1.0 --pattern '*.proof' --dir out/release-v0.1.0`, and the
script takes them from that folder.

Where the two proofs come from: the third rented machine of milestone M12, where the run of the full request
of each model, with SP1's released GPU server, wrote `gpu-512x512-20261128T150730Z.proof` (GPT-2 124M) and
`gpu-512x512-20261128T154927Z.proof` (Gemma 3 270M, Google's model, released under the Gemma Terms of Use,
https://ai.google.dev/gemma/terms); they were copied to the development machine in the machine's archive and
then under their release names. Their SHA-256 are those of `research/runs/M12-full-requests.md`, sections 9 and
12. Before them this folder named the two proofs of the exit test of M12, made on a slower machine with a
patched build of SP1's GPU server (`research/runs/M12-exit-test.md`, sections 9 and 13), which these verifiers
accept too, and until milestone M12 the proofs of M9 and M10, of the programs before M12: the verifiers of
`main` refuse those for their program, and they verify with the code of commit `69d6616`.

## Build B's release (13 to 15 Dec 2026)

`release/v0.2.0/` carries one proof, of GPT-2 124M's full request with build B: SP1's compressed proof of
build B's guest, made in milestone M34 on one H200 on 13 Dec 2026 (`research/runs/M34-h200.md`, the line `RESULT
card_sp1_prove`), `out/m34/proof/full.sp1` on the development machine. Its program is the one milestone M33 recorded
on 13 Dec 2026 (`crates/tensor-model-verifier/program.txt`, `programs/tensor-model-guest`); a commit that changes it
cannot carry this proof. The release is to mark a commit of `main` at which `program.txt` records that program and
this folder names this proof: the merge commit of the pull request that wrote these notes, `COMMIT` below. With the
proof in the ignored folder `out/release-v0.2.0/`, in a checkout of that commit, the maintainer runs:

```
cp out/m34/proof/full.sp1 out/release-v0.2.0/gpt2-124m-512x512-build-b.proof
(cd out/release-v0.2.0 && shasum -a 256 -c ../../release/v0.2.0/SHA256SUMS)
scripts/verify-release-b.sh                    # with the file in place it downloads nothing
gh release create v0.2.0 --repo darshankabariya/zkvm-inference --target COMMIT \
  --title "v0.2.0" --notes-file release/v0.2.0/NOTES.md \
  out/release-v0.2.0/gpt2-124m-512x512-build-b.proof
```

and then check it as a stranger would, in a fresh clone: `git checkout v0.2.0 && scripts/verify-release-b.sh` must
end with `BUILD B'S PROOF VERIFIED, 9 CHANGED CASES REFUSED`. The notes name GPT-2 124M only, so no notice of Gemma
goes with this release. The two proofs of `v0.1.0` stay assets of `v0.1.0`.

The notes also give the figures of milestone M35 (15 Dec 2026, `research/runs/M35-h200.md`): a session of five
requests of the same program on another H200, through the inference-proofs benchmark's harness, 74.054 s of proving
a reply. Its five proofs are not assets: one proof, M34's, is enough to check the program, and M35's are of other
requests' replies made the same way.

Until 13 Dec 2026 this draft named M27's proof (`research/runs/M27-h200.md`), of the program recorded on 9 Dec 2026,
and the commit `a7ec9be89108ee4592e7779df35803e23151b005`, the last of `main` with that program: milestone M28 changed
the program on 11 Dec 2026 (one guest program for every model, which reads the model's description) and milestone
M33 again on 13 Dec 2026 (the draws and the proofs of work). M27's proof verifies at that commit with that commit's
`scripts/verify-release-b.sh`; it is not an asset of this release.

## A later release

A change to a guest program changes its key, and the proofs of an earlier release are then refused by the
verifiers of `main` (`REFUSED program`). They still verify at their tag. A release after such a change needs
new proofs, which need a GPU: a stated cost in GPU-hours and a decision first.
