# Releases

For each release, this folder holds what the repository tracks of it: the SHA-256 of the proof files that are
published with it (`SHA256SUMS`) and the notes that stand on its page (`NOTES.md`). The proof files themselves
are assets of the release on GitHub and are never tracked (`plan/DECISIONS.md`, D-016): a proof verifies only
against the guest program that made it, so a release ties the proofs to the code they verify with.
`scripts/verify-release.sh` downloads and verifies them.

## How a release is made

By the maintainer; nothing here is done by a script of the repository. For `v0.1.0`, with the two proofs in the
ignored folder `out/release-v0.1.0/`, at the commit of `main` that the release is to mark. The third asset is
tracked: `release/v0.1.0/NOTICE-gemma.txt`, one sentence, the notice that the Gemma Terms of Use word (their
section 3.1). `NOTES.md` says what that notice does and does not do; whether more is owed for a proof is the
maintainer's to decide before publishing.

```
(cd out/release-v0.1.0 && shasum -a 256 -c ../../release/v0.1.0/SHA256SUMS)
scripts/verify-release.sh                      # with the files in place it downloads nothing
gh release create v0.1.0 --repo darshankabariya/zkvm-inference --target main \
  --title "v0.1.0" --notes-file release/v0.1.0/NOTES.md \
  out/release-v0.1.0/gpt2-124m-512x512.proof out/release-v0.1.0/gemma3-270m-512x512.proof \
  release/v0.1.0/NOTICE-gemma.txt
```

`gh release create` makes the tag `v0.1.0` at that commit. While the repository is private, the assets cannot
be downloaded without a login, so `scripts/verify-release.sh` in a clone without the files works only once
the repository is public. Create the release in the same step as the switch to public: until both are done,
the commands of `README.md`, "Check a real proof yourself", fail at `git checkout v0.1.0`. After that, in an empty clone: `git checkout v0.1.0 && scripts/verify-release.sh`.

Where the two proofs come from: the third rented machine of milestone M12, where the run of the full request
of each model, with SP1's released GPU server, wrote `gpu-512x512-20261128T150730Z.proof` (GPT-2 124M) and
`gpu-512x512-20261128T154927Z.proof` (Gemma 3 270M, Google's model, released under the Gemma Terms of Use,
https://ai.google.dev/gemma/terms); they were copied to the development machine in the machine's archive and
then under their release names. Their SHA-256 are those of `research/runs/M12-full-requests.md`, sections 9 and
12. Before them this folder named the two proofs of the exit test of M12, made on a slower machine with a
patched build of SP1's GPU server (`research/runs/M12-exit-test.md`, sections 9 and 13), which these verifiers
accept too, and until milestone M12 the proofs of M9 and M10, of the programs before M12: the verifiers of
`main` refuse those for their program, and they verify with the code of commit `69d6616`.

## A later release

A change to a guest program changes its key, and the proofs of an earlier release are then refused by the
verifiers of `main` (`REFUSED program`). They still verify at their tag. A release after such a change needs
new proofs, which need a GPU: a stated cost in GPU-hours and a decision first.
