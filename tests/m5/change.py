#!/usr/bin/env python3
"""Makes the changed copies of a proof and its request that the verifier must refuse.

Run: python3 -I tests/m5/change.py FOLDER                 for scripts/m5-exit-test.sh
     python3 -I tests/m5/change.py PROOF REQUEST OUT      for scripts/m5-gpu-verify.sh

The first form takes FOLDER/synth-c.proof, a proof of the request FOLDER/synth-c-4x5.txt, and writes
to FOLDER/changed. Each copy is the honest file with one thing changed, and what it is is printed.
The proof file is the encoding of SP1's SDK (crates/verifier/src/lib.rs, `ProofFile`): the proof, then
the public values as a 64-bit length and the bytes, then the version as a length and the bytes, then
one byte that says that there is no TEE signature. The public values are the claim of the request
(crates/claim/src/lib.rs), a batch of one request since milestone M12, and a digest of 32 bytes.
"""

import os
import sys

VERSION = b"v6.1.0"
DIGEST = 32                     # bytes of the digest of the logits, after the claim


def main():
    if len(sys.argv) == 2:
        folder = sys.argv[1]
        proof_path, request_path = os.path.join(folder, "synth-c.proof"), os.path.join(folder, "synth-c-4x5.txt")
        out = os.path.join(folder, "changed")
    elif len(sys.argv) == 4:
        proof_path, request_path, out = sys.argv[1:]
    else:
        sys.exit("usage: change.py FOLDER, or change.py PROOF REQUEST OUT")
    with open(proof_path, "rb") as f:
        proof = f.read()
    with open(request_path, encoding="ascii") as f:
        request = f.read()

    def line(name):
        return next(x for x in request.splitlines() if x.startswith(name + " "))

    prompt = [int(x) for x in line("prompt").split()[1:]]
    reply = [int(x) for x in line("reply").split()[1:]]
    # The claim of one request since milestone M12 (crates/claim/src/lib.rs, `Batch`): version, mode,
    # commitment, the identifier after its length, the number of requests, which is one here, then the
    # prompt and the reply, each after its length.
    claim = 4 + 4 + 32 + 4 + len(line("semantics").split()[1]) + 4 + 4 + 4 * len(prompt) + 4 + 4 * len(reply)
    values_length = claim + DIGEST
    tail = 1 + len(VERSION) + 8
    start = len(proof) - tail - values_length
    if proof[-1] != 0 or proof[-1 - len(VERSION):-1] != VERSION or (
            int.from_bytes(proof[start - 8:start], "little") != values_length):
        sys.exit(f"{proof_path}: not a proof file with {values_length} bytes of public values for {VERSION.decode()}")
    # The same change in the public values of the proof file as in reply.txt, so that file and request
    # agree: the last reply token is the last thing of the claim, before the digest.
    at = start + claim - 4
    if int.from_bytes(proof[at:at + 4], "little") != reply[-1]:
        sys.exit(f"{proof_path}: the public values do not end with the reply of {request_path}")

    os.makedirs(out, exist_ok=True)

    def write(name, data, what):
        mode = "wb" if isinstance(data, bytes) else "w"
        with open(os.path.join(out, name), mode) as f:
            f.write(data)
        print(f"  {name}: {what}")

    def with_line(name, new):
        return request.replace(line(name), f"{name} {new}")

    print(f"in {out}:")
    commitment = line("commitment").split()[1]
    other = ("0" if commitment[0] != "0" else "1") + commitment[1:]
    write("commitment.txt", with_line("commitment", other), "the request with the first digit of the commitment changed")
    write("semantics.txt", with_line("semantics", "intgpt2-v2"), "the request with another semantics identifier")
    changed = [prompt[0] + 1] + prompt[1:]
    write("prompt.txt", with_line("prompt", " ".join(map(str, changed))),
          f"the request with prompt token 0 changed from {prompt[0]} to {changed[0]}")
    changed = reply[:-1] + [reply[-1] + 1]
    write("reply.txt", with_line("reply", " ".join(map(str, changed))),
          f"the request with reply token {len(reply) - 1} changed from {reply[-1]} to {changed[-1]}")
    values = proof[:at] + changed[-1].to_bytes(4, "little") + proof[at + 4:]
    write("public-values.proof", values, "the proof file with the last reply token changed in its public values, as in reply.txt")
    middle = len(proof) // 2
    flipped = proof[:middle] + bytes([proof[middle] ^ 1]) + proof[middle + 1:]
    write("flipped.proof", flipped, f"the proof file with one bit of byte {middle} of {len(proof)} changed")
    write("half.proof", proof[:middle], f"the first {middle} bytes of the proof file")
    write("short.proof", proof[:-1], "the proof file without its last byte")


if __name__ == "__main__":
    main()
