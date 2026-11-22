#!/usr/bin/env python3
"""Makes the changed copies that the verifier must refuse, for scripts/m5-exit-test.sh.

Run: python3 -I tests/m5/change.py FOLDER

FOLDER holds synth-c.proof, a proof of the request synth-c-4x5.txt. The changed copies go to
FOLDER/changed. Each is the honest file with one thing changed, and what it is is printed. The proof
file is the encoding of SP1's SDK (crates/verifier/src/lib.rs, `ProofFile`): the proof, then the
public values as a 64-bit length and the bytes, then the version as a length and the bytes, then one
byte that says that there is no TEE signature.
"""

import os
import sys

VERSION = b"v6.1.0"
PUBLIC_VALUES = 126             # bytes: a claim of 4 + 5 tokens, and a digest


def main():
    folder = sys.argv[1]
    out = os.path.join(folder, "changed")
    os.makedirs(out, exist_ok=True)
    with open(os.path.join(folder, "synth-c.proof"), "rb") as f:
        proof = f.read()
    with open(os.path.join(folder, "synth-c-4x5.txt"), encoding="ascii") as f:
        request = f.read()

    tail = 1 + len(VERSION) + 8
    start = len(proof) - tail - PUBLIC_VALUES
    assert proof[-1] == 0 and proof[-1 - len(VERSION):-1] == VERSION
    assert int.from_bytes(proof[start - 8:start], "little") == PUBLIC_VALUES

    def line(name):
        return next(x for x in request.splitlines() if x.startswith(name + " "))

    def write(name, data, what):
        mode = "wb" if isinstance(data, bytes) else "w"
        with open(os.path.join(out, name), mode) as f:
            f.write(data)
        print(f"  {name}: {what}")

    def with_line(name, new):
        return request.replace(line(name), f"{name} {new}")

    print(f"in {folder}/changed:")
    commitment = line("commitment").split()[1]
    other = ("0" if commitment[0] != "0" else "1") + commitment[1:]
    write("commitment.txt", with_line("commitment", other), "the request with the first digit of the commitment changed")
    write("semantics.txt", with_line("semantics", "intgpt2-v2"), "the request with another semantics identifier")
    prompt = [int(x) for x in line("prompt").split()[1:]]
    reply = [int(x) for x in line("reply").split()[1:]]
    changed = [prompt[0] + 1] + prompt[1:]
    write("prompt.txt", with_line("prompt", " ".join(map(str, changed))),
          f"the request with prompt token 0 changed from {prompt[0]} to {changed[0]}")
    changed = reply[:-1] + [reply[-1] + 1]
    write("reply.txt", with_line("reply", " ".join(map(str, changed))),
          f"the request with reply token {len(reply) - 1} changed from {reply[-1]} to {changed[-1]}")
    # The same change in the public values of the proof file, so that file and request agree: the
    # last reply token is the last thing of the claim, before the digest of 32 bytes.
    at = start + PUBLIC_VALUES - 32 - 4
    assert int.from_bytes(proof[at:at + 4], "little") == reply[-1]
    values = proof[:at] + changed[-1].to_bytes(4, "little") + proof[at + 4:]
    write("public-values.proof", values, "the proof file with the last reply token changed in its public values, as in reply.txt")
    middle = len(proof) // 2
    flipped = proof[:middle] + bytes([proof[middle] ^ 1]) + proof[middle + 1:]
    write("flipped.proof", flipped, f"the proof file with one bit of byte {middle} of {len(proof)} changed")
    write("half.proof", proof[:middle], f"the first {middle} bytes of the proof file")
    write("short.proof", proof[:-1], "the proof file without its last byte")


if __name__ == "__main__":
    main()
