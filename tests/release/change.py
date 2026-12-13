#!/usr/bin/env python3
"""Makes the changed copies of build B's proof and of its request that the verifier must refuse
(scripts/verify-release-b.sh).

Run: python3 -I tests/release/change.py PROOF REQUEST DESCRIPTION OUT

The proof file is the encoding of SP1's SDK (crates/tensor-model-verifier/src/lib.rs, `ProofFile`): the proof, then
the public values as a 64-bit length and the bytes, then the version as a length and the bytes, then one byte that
says that there is no TEE signature. The public values are the claim of SPEC-0001, section 10 (version, mode, R,
the identifier after its length, the number of requests, which is one here, the prompt and the reply after theirs),
then the request's root C (32 bytes), then the SHA-256 of the model's description (32 bytes; since milestone M28 in
place of GPT-2 124M's nine sizes), which must be DESCRIPTION's. Each copy is the honest file with one thing changed,
and what it is is printed.
"""

import hashlib
import os
import sys

VERSION = b"v6.1.0"
C_BYTES = 32
DIGEST_BYTES = 32


def main():
    if len(sys.argv) != 5:
        sys.exit("usage: change.py PROOF REQUEST DESCRIPTION OUT")
    proof_path, request_path, description_path, out = sys.argv[1:]
    with open(proof_path, "rb") as f:
        proof = f.read()
    with open(request_path, encoding="ascii") as f:
        request = f.read()
    with open(description_path, "rb") as f:
        digest = hashlib.sha256(f.read()).digest()

    def line(name):
        return next(x for x in request.splitlines() if x.startswith(name + " "))

    semantics = line("semantics").split()[1]
    prompt = [int(x) for x in line("prompt").split()[1:]]
    reply = [int(x) for x in line("reply").split()[1:]]
    claim = 4 + 4 + 32 + 4 + len(semantics) + 4 + 4 + 4 * len(prompt) + 4 + 4 * len(reply)
    values_length = claim + C_BYTES + DIGEST_BYTES
    tail = 1 + len(VERSION) + 8
    start = len(proof) - tail - values_length
    if start < 8 or proof[-1] != 0 or proof[-1 - len(VERSION):-1] != VERSION or (
            int.from_bytes(proof[start - 8:start], "little") != values_length):
        sys.exit(f"{proof_path}: not a proof file with {values_length} bytes of public values for {VERSION.decode()}")
    # The description's SHA-256, after the claim and C: the last of the public values.
    at = start + claim + C_BYTES
    if proof[at:at + DIGEST_BYTES] != digest:
        sys.exit(f"{proof_path}: the public values do not end with the SHA-256 of {description_path} after the claim "
                 f"of {request_path} and C")
    os.makedirs(out, exist_ok=True)

    def write(name, data, what):
        mode = "wb" if isinstance(data, bytes) else "w"
        with open(os.path.join(out, name), mode) as f:
            f.write(data)
        print(f"  {name}: {what}")

    def with_line(name, new):
        return request.replace(line(name), f"{name} {new}")

    print(f"in {out}:")
    write("semantics.txt", with_line("semantics", "intgpt2-v2"), "the request with another semantics identifier")
    changed = [prompt[0] + 1] + prompt[1:]
    write("prompt.txt", with_line("prompt", " ".join(map(str, changed))),
          f"the request with prompt token 0 changed from {prompt[0]} to {changed[0]}")
    changed = reply[:-1] + [reply[-1] + 1]
    write("reply.txt", with_line("reply", " ".join(map(str, changed))),
          f"the request with reply token {len(reply) - 1} changed from {reply[-1]} to {changed[-1]}")
    other = proof[:at] + bytes([proof[at] ^ 1]) + proof[at + 1:]
    write("description.proof", other, "the proof file with one bit of the description's SHA-256 in its public values "
          "changed")
    middle = len(proof) // 2
    flipped = proof[:middle] + bytes([proof[middle] ^ 1]) + proof[middle + 1:]
    write("flipped.proof", flipped, f"the proof file with one bit of byte {middle} of {len(proof)} changed")
    write("half.proof", proof[:middle], f"the first {middle} bytes of the proof file")
    write("short.proof", proof[:-1], "the proof file without its last byte")


if __name__ == "__main__":
    main()
