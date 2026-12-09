"""Tests of programs/ and scripts/place-programs.sh (programs/README.md): the three tracked guest programs are the
ones their program.txt records; the script accepts them, copies the first design's two where the build of
crates/sp1 reads them and not build B's, and refuses a changed copy, a missing one, and an unknown option. Needs
Python 3 and bash only.

    python3 -I tests/programs/test_programs.py
"""

import hashlib
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts" / "place-programs.sh"
PROGRAMS = {
    "intgpt2-guest": "crates/verifier/program.txt",
    "intgemma3-guest": "crates/verifier-gemma3/program.txt",
    "tensor-model-guest": "crates/tensor-model-verifier/program.txt",
}
DESTS = {
    "intgpt2-guest": "crates/guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/intgpt2-guest",
    "intgemma3-guest": "crates/guest-gemma3/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/intgemma3-guest",
}


def recorded(record: Path) -> tuple[int, str]:
    lines = dict(line.split(" ", 1) for line in record.read_text().splitlines() if line and not line.startswith("#"))
    return int(lines["elf_bytes"]), lines["elf_sha256"].strip()


def run(root: Path, *args: str) -> subprocess.CompletedProcess[str]:
    env = {"PATH": "/usr/bin:/bin:/usr/sbin:/sbin", "PROGRAMS_ROOT": str(root)}
    return subprocess.run(["bash", str(SCRIPT), *args], env=env, capture_output=True, text=True, check=False)


def copy_of_checkout(into: Path) -> Path:
    """The files the script reads: programs/ and the three program.txt."""
    root = into / "checkout"
    shutil.copytree(ROOT / "programs", root / "programs")
    for record in PROGRAMS.values():
        (root / record).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(ROOT / record, root / record)
    return root


def main() -> int:
    failures = []

    def expect(ok: bool, what: str) -> None:
        print(("ok: " if ok else "FAILED: ") + what)
        if not ok:
            failures.append(what)

    for name, record in PROGRAMS.items():
        data = (ROOT / "programs" / name).read_bytes()
        want_bytes, want_sha = recorded(ROOT / record)
        expect(len(data) == want_bytes and hashlib.sha256(data).hexdigest() == want_sha,
               f"programs/{name} is the program of {record}")

    p = run(ROOT, "--check")
    expect(p.returncode == 0 and p.stdout.count("ok: programs/") == 3 and "placed" not in p.stdout,
           "--check accepts the three tracked files and copies nothing")

    with tempfile.TemporaryDirectory() as tmp:
        root = copy_of_checkout(Path(tmp))
        p = run(root)
        placed = all((root / dest).read_bytes() == (ROOT / "programs" / name).read_bytes()
                     for name, dest in DESTS.items())
        expect(p.returncode == 0 and placed and p.stdout.count("placed: ") == 2,
               "without --check the first design's two files are copied where the build of crates/sp1 reads them")
        model_dest = root / "crates/tensor-model-guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release"
        expect(p.stdout.count("ok: programs/") == 3 and not model_dest.exists(),
               "build B's file is checked and not copied")

        changed = bytearray((root / "programs" / "intgpt2-guest").read_bytes())
        changed[1000] ^= 1
        (root / "programs" / "intgpt2-guest").write_bytes(bytes(changed))
        p = run(root, "--check")
        expect(p.returncode != 0 and "REFUSED: programs/intgpt2-guest" in p.stdout
               and "ok: programs/intgemma3-guest" in p.stdout, "a changed byte is refused, the other file accepted")

        (root / "programs" / "intgemma3-guest").unlink()
        p = run(root, "--check")
        expect(p.returncode != 0 and "REFUSED: programs/intgemma3-guest is not there" in p.stdout,
               "a missing file is refused")

    p = run(ROOT, "--other")
    expect(p.returncode == 2 and "usage" in p.stderr, "an unknown option is refused")

    print(f"{len(failures)} failure(s)" if failures else "all tests of programs/ passed")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
