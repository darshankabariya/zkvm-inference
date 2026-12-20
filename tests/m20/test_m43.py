#!/usr/bin/env python3
"""Tests of milestone M43's run on a rented card, scripts/m43-gpu.sh with its functions scripts/m43-session.sh and its
bundle scripts/m43-bundle.sh, on the laptop: they parse; a wrong call is refused; a changed file of the bundle stops the
run before the card is asked; the pins it reads are scripts/m5-gpu-setup.sh's; no address of a file and no rental
provider is written in them; the constants, the requests and the plan's line agree. Then the functions, sourced into a
shell with `set -euo pipefail` as the run's script runs them: m43_fetch downloads two files from local addresses, in
byte ranges and in one stream, holds each to its SHA-256 and never prints an address; m43_census and m43_session with
stand-ins for the command `tensor` whose lines are rendered from the code's own format strings
(crates/tensor-host/src/card.rs and memory.rs): they go on where the lines are the code's and the proofs milestone
M42's, and stop with their reason otherwise, the session at once where a request's tensor proof or claim differs; a
session that fails by itself returns 2, which the run's script answers with Llama 3.1 8B's session with A alone (the
order after, every block held), rehearsed too. And model/m43_plan.py's section 5 on changed copies of the record: it
refuses a record without M42's rental or the files' sizes, a longer build adds its time to the run, and the fallback
adds its session. And model/m43_h200.py, the figures of the run on one H200, on the record and on changed copies of it.
Nothing of a card is rehearsed here; the times are made up.

Run: python3 -I tests/m20/test_m43.py
"""
import hashlib
import os
import re
import shutil
import subprocess
import tempfile
import time
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..", "..")
GPU = os.path.join(ROOT, "scripts", "m43-gpu.sh")
FUNCS = os.path.join(ROOT, "scripts", "m43-session.sh")
PACK = os.path.join(ROOT, "scripts", "m43-bundle.sh")
N, PIECE, SETTING = 5, 28, "21"
W8 = "b46e9d13cc8dc66e05455e63c6d197a9964fab38610dbf7f31b3b8f62e6f5358"
R8 = "b0ea893c58b3b73517b10d185cb02849cf8995072d5b0a70061dcd618c34a73a"
W2 = "9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a"   # GPT-2 124M (research/runs/M37-general.md)
R2 = "96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777"
# The census's lines at 21 and 22 (research/runs/M43-h200.md) and the plan's line RUN8B (model/m43_plan.py).
BESIDE = {"21": 101209764304, "22": 103963094960}
PLAN = "RUN8B setting=21 blocks_going=12 sp1_server_bytes=27919384576 own_bytes=1975994160 line_bytes=132120576000\n"


def read(*parts):
    with open(os.path.join(ROOT, *parts), encoding="utf-8") as f:
        return f.read()


def write(path, text, mode=0o644):
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)
    os.chmod(path, mode)


def stand_in(folder, name, body):
    os.makedirs(folder, exist_ok=True)
    write(os.path.join(folder, name), "#!/bin/bash\n" + body, 0o755)
    return os.path.join(folder, name)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def rust_format(source, start):
    """The format string of the println! whose text starts with `start`, as the source writes it."""
    m = set(re.findall(r'"(' + re.escape(start) + r'(?:[^"\\]|\\.)*)"', source))
    assert len(m) == 1, (start, m)
    return m.pop().replace('\\"', '"')


def render(fmt, named, positional):
    """A Rust format string with its named arguments from `named` (by the name before any `:`; "1" for a name not
    given) and its `{}` and `{:..}` in order from `positional`, which must be used up."""
    it = iter(positional)

    def one(m):
        name = m.group(1).split(":", 1)[0]
        return str(named.get(name, "1")) if name else str(next(it))
    out = re.sub(r"\{([^{}]*)\}", one, fmt)
    assert next(it, None) is None, ("arguments left over", fmt)
    return out


def shell(script, env=None, timeout=60):
    """The script after the functions, sourced into a shell with `set -euo pipefail`; a sha256sum where the system has
    none."""
    box = tempfile.mkdtemp()
    try:
        path = os.environ["PATH"]
        if shutil.which("sha256sum") is None:
            path = os.path.dirname(stand_in(os.path.join(box, "bin"), "sha256sum", 'exec shasum -a 256 "$@"\n')) + os.pathsep + path
        env = dict(env or {})
        if "PATH" in env:  # folders of stand-ins, before the system's
            path = env.pop("PATH") + os.pathsep + path
        full = dict(os.environ, PATH=path, **env)
        return subprocess.run(["bash", "-c", f'set -euo pipefail\nsource "{FUNCS}"\n{script}'], env=full,
                              capture_output=True, text=True, timeout=timeout)
    finally:
        shutil.rmtree(box, ignore_errors=True)


# ---------------------------------------------------------------------------------------------------- the census


def census_lines(setting, desc):
    src = read("crates", "tensor-host", "src", "memory.rs")
    pre = "T=1024 R=512 piece=28"
    census = render(rust_format(src, "RESULT form_census "), {"pre": pre, "setting": setting, "n_layer": 32},
                    ["card", "card", 22, 20, "cap", 33 - int(setting), "2.0838", 31, 11, 4096, 30, 12, 8192, 600, 40,
                     2900, desc])
    order = render(rust_format(src, "RESULT form_order "),
                   {"pre": pre, "setting": setting, "session_peak": BESIDE[setting], "beside_sp1": BESIDE[setting]},
                   ["overlap", round(BESIDE[setting] / 1e6)])
    return [census, order]


def census_tensor(folder, lines, code=0):
    body = ('[ "$1 $2 $3 $4" = "model-memory-form 1024 512 28" ] || exit 9\n'
            '[ "$CARD_TREES/$CARD_WITNESS/$CARD_SP1" = card/card/overlap ] || { echo "switches"; exit 8; }\n'
            "cat <<'EOF'\n" + "\n".join(lines) + f"\nEOF\nexit {code}\n")
    return stand_in(folder, "tensor", body)


# ---------------------------------------------------------------------------------------------------- the session


def proof_bytes(k, other=False):
    return f"tensor proof {k}{' other' if other else ''}\n".encode()


def claim_bytes(k, other=False):
    return f"claim {k}{' other' if other else ''}\n".encode()


def session_chunks(out, **case):
    """The lines of `tensor card-session` in the order the overlap prints them, rendered from card.rs, in chunks: the
    set-up and request 0's tensor proof, then for k = 1 to 4 request k's tensor proof with request k - 1's SP1 proof
    and line, then request 4's SP1 proof and line and the end. `case` changes one thing."""
    src = read("crates", "tensor-host", "src", "card.rs")
    tt, t0, d = 1024, 1797800000.0, 200.0
    r_from = case.get("r_from", "saved")
    setting, order = case.get("setting", SETTING), case.get("order", "overlap")
    setup = render(rust_format(src, "RESULT card_session_setup "),
                   {"backend": "cuda", "client_s": "0.684", "sp1_setup_s": "12.594", "setup_s": "19.499"},
                   [N, PIECE, "card", 16, "load_s=0.065 R_values_s=0.889 commit_R_s=0.752", r_from, R8, setting,
                    order, "0.811"])

    def tensor_lines(k):
        p = proof_bytes(k, case.get("proof_differs") == k)
        c = claim_bytes(k, case.get("claim_differs") == k)
        made = case.get("copies", ["made"] + ["given"] * (N - 1))[k]
        return [
            render(rust_format(src, "RESULT card_witness_by "), {"tt": tt, "piece": PIECE},
                   ["cpu" if case.get("witness_cpu") == k else "table", "no"]),
            render(rust_format(src, "RESULT card_memory "), {"tt": tt, "piece": PIECE},
                   [setting, 95, 12, 12, "witness:40,commitment:55"]),
            render(rust_format(src, "RESULT card_r_copy "), {"tt": tt, "piece": PIECE, "int8": 8036286464, "side": 1},
                   [setting, made, 1 if made == "made" else 0, 8045, "7.856", "0.612", "0.004"]),
            render(rust_format(src, "RESULT card_prove "), {"tt": tt, "pn": 512, "rn": 512, "piece": PIECE,
                                                            "which": "card", "lay_word": "card", "threads": 15,
                                                            "cuts": 0, "r_values": "0.000", "witness": "60.1",
                                                            "commit_r_s": "0.0", "proving": "95.2", "native": "1.2",
                                                            "r_from": "saved"},
                   ["no", 0, "NVIDIA H200", 101210, 101300, 2900, "156.000", len(p), sha(p), "14117.8",
                    "236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d", "file", 101000]),
            render(rust_format(src, "RESULT card_claim "), {"tt": tt, "piece": PIECE, "rn": 512},
                   ["llama3", "not_compared", R8, "c" * 64, len(c), sha(c)]),
        ]

    def sp1_lines(k):
        equal = "no" if case.get("values_differ") == k else "yes"
        sp1_from = t0 + (k + 1) * d + (2 * d if case.get("apart") == k else 0)
        return [
            render(rust_format(src, "RESULT card_sp1_prove "), {"backend": "cuda", "kind": "compressed",
                                                                "setup_s": "0.000", "prove_s": "93.000",
                                                                "bytes": 1276797, "sha": "e" * 64},
                   [200, equal, "f" * 64]),
            render(rust_format(src, "RESULT card_session_request "),
                   {"k": k, "path": f"tests/requests/r{k}.txt", "sp1_s": "93.000", "seconds": "200.000",
                    "sp1_from": f"{sp1_from:.3f}", "sp1_to": f"{sp1_from + 93:.3f}"},
                   ["156.000", f"{out}/{k}.proof", f"{out}/{k}.claim", f"{out}/{k}.sp1", f"{t0 + k * d:.3f}",
                    f"{t0 + k * d + 156:.3f}"]),
        ]
    chunks = [[setup] + tensor_lines(0)]
    for k in range(1, N):
        chunks.append(tensor_lines(k) + sp1_lines(k - 1))
    end = render(rust_format(src, "RESULT card_session "), {"backend": "cuda", "setup_s": "19.499"},
                 [N, "1100.000", order])
    chunks.append(sp1_lines(N - 1) + ([] if case.get("no_end") else [end]))
    return chunks


def session_tensor(box, chunks, code=0, pause=0.1, hold_after=None, setting=SETTING, order="overlap"):
    """A stand-in for `tensor card-session WEIGHTS 28 OUT cuda REQUEST...`: writes each request's files into OUT and
    prints the chunks, `pause` seconds apart (`hold_after`: 5 s after that chunk), then touches box/ended."""
    folder = os.path.join(box, "chunks")
    os.makedirs(folder, exist_ok=True)
    for i, lines in enumerate(chunks):
        write(os.path.join(folder, f"{i}.txt"), "\n".join(lines) + "\n")
    body = ['[ "$1 $3 $5" = "card-session 28 cuda" ] || exit 9',
            f'[ "$CARD_TREES/$CARD_WITNESS/$CARD_MEMORY/$CARD_SP1" = card/card/{setting}/{order} ] || {{ echo switches; exit 8; }}',
            'out="$4"', 'mkdir -p "$out"']
    for k in range(N):
        body.append(f'printf "%s" "{proof_bytes(k).decode()}" > "$out/{k}.proof"')
        body.append(f'printf "%s" "{claim_bytes(k).decode()}" > "$out/{k}.claim"')
        body.append(f'printf "sp1 {k}\\n" > "$out/{k}.sp1"')
    for i in range(len(chunks)):
        body.append(f'cat "{folder}/{i}.txt"')
        body.append(f"sleep {5 if hold_after == i else pause}")
    body += [f'touch "{box}/ended"', f"exit {code}"]
    return stand_in(os.path.join(box, "bin"), "tensor", "\n".join(body) + "\n")


def gnu_time(box):
    return stand_in(os.path.join(box, "bin"), "time",
                    '[ "$1" = -v ] || exit 5\nshift\ncode=0\n"$@" || code=$?\n'
                    'printf "\\tMaximum resident set size (kbytes): 14456672\\n" >&2\nexit $code\n')


def reference(box, n=N):
    path = os.path.join(box, "reference.txt")
    write(path, "".join(f"REFERENCE request={k} proof_sha256={sha(proof_bytes(k))} claim_sha256={sha(claim_bytes(k))} "
                        f"of=M42\n" for k in range(n)))
    return path


def run_session(box, tensor, ref, setting=SETTING, **env):
    out, res = os.path.join(box, "out"), os.path.join(box, "res")
    os.makedirs(res, exist_ok=True)
    requests = " ".join(f"tests/requests/r{k}.txt" for k in range(N))
    p = shell(f'm43_session "{tensor}" "{box}/w.bin" {setting} "{out}" "{res}" "{ref}" {R8} {requests}',
              env={"M43_TIME": gnu_time(box), "M43_POLL": "0.1", **env})
    return p.returncode, p.stdout + p.stderr


class Scripts(unittest.TestCase):
    def test_they_parse(self):
        for path in (GPU, FUNCS, PACK):
            p = subprocess.run(["bash", "-n", path], capture_output=True, text=True)
            self.assertEqual(p.returncode, 0, (path, p.stderr))

    def test_a_wrong_call_is_refused(self):
        for args in (["--bogus"], ["--cpus", "x"], ["--wait", "y"]):
            p = subprocess.run(["bash", GPU] + args, capture_output=True, text=True, timeout=60)
            self.assertEqual(p.returncode, 2, (args, p.stdout + p.stderr))
        for args in ([], ["a", "b"], ["-x"]):
            p = subprocess.run(["bash", PACK] + args, capture_output=True, text=True, timeout=60)
            self.assertEqual(p.returncode, 2, (args, p.stdout + p.stderr))

    def test_a_changed_file_of_the_bundle_stops_it_before_the_card(self):
        with tempfile.TemporaryDirectory() as box:
            bundle, bin_ = os.path.join(box, "m43-bundle"), os.path.join(box, "bin")
            os.makedirs(bundle)
            shutil.copy(GPU, bundle)
            for name in ("code.txt", "programs.txt", "plan.txt", "reference.txt"):
                write(os.path.join(bundle, name), "made up\n")
            listed = subprocess.run(["shasum", "-a", "256", "code.txt", "programs.txt", "plan.txt", "reference.txt"],
                                    cwd=bundle, capture_output=True, text=True, check=True).stdout
            write(os.path.join(bundle, "SHA256SUMS"), listed)
            with open(os.path.join(bundle, "plan.txt"), "a", encoding="utf-8") as f:
                f.write("changed\n")
            seen = os.path.join(box, "card-was-asked")
            stand_in(bin_, "sha256sum", 'exec shasum -a 256 "$@"\n')
            stand_in(bin_, "nvidia-smi", f'touch "{seen}"; exit 1\n')
            env = dict(os.environ, PATH=bin_ + os.pathsep + os.environ["PATH"])
            p = subprocess.run(["bash", os.path.join(bundle, "m43-gpu.sh"), "--foreground"], env=env,
                               capture_output=True, text=True, timeout=60)
            self.assertEqual(p.returncode, 1, p.stdout + p.stderr)
            self.assertIn("M43 GPU STOPPED: a file of the bundle has another SHA-256", p.stdout)
            self.assertFalse(os.path.exists(seen), "the card was asked before the bundle was checked")

    def test_the_pins_it_reads_are_there(self):
        setup = read("scripts", "m5-gpu-setup.sh")
        names = re.search(r"grep -E '\^\(([A-Z0-9_|]+)\)='", read("scripts", "m43-gpu.sh")).group(1).split("|")
        for name in names:
            self.assertEqual(len(re.findall(rf"^{name}=\S+", setup, flags=re.M)), 1, name)

    def test_no_address_of_a_file_and_no_provider_is_written(self):
        banned = re.compile(r"(?i)google|usercontent|drive\.|nebius|vast\.ai|\bvast\b|runpod|lambda ?labs|coreweave|"
                            r"\baws\b|azure|huggingface|hf\.co")
        for path in (GPU, FUNCS, PACK):
            with open(path, encoding="utf-8") as f:
                text = f.read()
            self.assertIsNone(banned.search(text), (path, banned.search(text)))
            # Nothing prints an address it read: the only lines that name urls.txt's values pass them to curl.
            for line in text.splitlines():
                if re.search(r"\$url\b|\$\{url\}", line):
                    self.assertRegex(line, r"^\s*(curl |m43_get )", (path, line))

    def test_the_constants_the_requests_and_the_plan_agree(self):
        gpu, pack = read("scripts", "m43-gpu.sh"), read("scripts", "m43-bundle.sh")
        for name, want in (("W8_SHA", W8), ("R8", R8), ("W2_SHA", W2), ("R2", R2)):
            got = {re.search(rf"^{name}=([0-9a-f]{{64}})", t, flags=re.M).group(1) for t in (gpu, pack)}
            self.assertEqual(got, {want}, name)
        m37 = read("research", "runs", "M37-general.md")
        self.assertIn(W2, m37)
        self.assertIn(R2, m37)
        for name, desc in (("D8_SHA", "llama-3.1-8b.txt"), ("D2_SHA", "gpt2-124m.txt")):
            d = re.search(rf"^{name}=([0-9a-f]{{64}})", gpu, flags=re.M).group(1)
            with open(os.path.join(ROOT, "descriptions", desc), "rb") as f:
                self.assertEqual(sha(f.read()), d, name)
        lists = [re.findall(r"tests/requests/[\w.-]+\.txt", re.search(r"(?sm)^REQUESTS=\((.*?)\)", t).group(1))
                 for t in (gpu, pack)]
        self.assertEqual(lists[0], lists[1])
        self.assertEqual(len(lists[0]), N)
        for path in lists[0]:
            self.assertIn(f"\ncommitment {W8}\n", read(*path.split("/")), path)
        p = subprocess.run(["python3", "-I", os.path.join(ROOT, "model", "m43_plan.py")], capture_output=True,
                           text=True, check=True, timeout=300)
        runs = [l + "\n" for l in p.stdout.splitlines() if l.startswith("RUN8B ")]
        self.assertEqual(runs, [PLAN])
        # The fallback: only after a session that failed by itself (m43_session's 2), A alone at every block held.
        self.assertIn('if [ "$code" = 2 ]; then', gpu)
        self.assertIn("run session-after all after ", gpu)
        self.assertIn("run session-gpt2 all overlap ", gpu)

    def test_the_list_of_the_code_is_one_sha256(self):
        got = [subprocess.run(["bash", PACK, "--list"], capture_output=True, text=True, check=True).stdout for _ in range(2)]
        self.assertRegex(got[0], r"\A[0-9a-f]{64}\n\Z")
        self.assertEqual(got[0], got[1])


class PlanRental(unittest.TestCase):
    """model/m43_plan.py's section 5 on changed copies of the record: it reads M42's rental from the record."""

    def plan(self, text):
        with tempfile.TemporaryDirectory() as box:
            path = os.path.join(box, "M43-h200.md")
            write(path, text)
            return subprocess.run(["python3", "-I", os.path.join(ROOT, "model", "m43_plan.py"), path],
                                  capture_output=True, text=True, timeout=300)

    @staticmethod
    def billed(out):
        m = re.search(r"(?m)^  billed: ([0-9.]+) to ([0-9.]+) min, ([0-9.]+) to ([0-9.]+) GPU-hours", out)
        assert m, out[-800:]
        return [float(x) for x in m.groups()]

    def test_a_record_without_the_rental_is_refused(self):
        text = read("research", "runs", "M43-h200.md")
        for line in (r"RENTAL run=m42 ", r"FILES model=gpt2 ", r"FILES model=llama3-8b "):
            with self.subTest(line=line):
                self.assertRegex(text, rf"(?m)^{line}")
                p = self.plan(re.sub(rf"(?m)^{line}.*\n", "", text))
                self.assertNotEqual(p.returncode, 0)
                self.assertIn("the section of M42's rental lacks a line RENTAL or FILES", p.stderr)

    def test_the_fallback_adds_a_session_with_a_alone(self):
        p = self.plan(read("research", "runs", "M43-h200.md"))
        self.assertEqual(p.returncode, 0, p.stderr)
        b = self.billed(p.stdout)
        m = re.search(r"(?m)^  where Llama 3\.1 8B's session with A and B fails by itself .*: ([0-9.]+) min more .*; "
                      r"billed at most ([0-9.]+) to ([0-9.]+) min, ([0-9.]+) to ([0-9.]+) GPU-hours", p.stdout)
        self.assertIsNotNone(m, p.stdout[-1500:])
        more, lo, hi = (float(x) for x in m.groups()[:3])
        self.assertGreater(more, 15.0)
        self.assertAlmostEqual(lo - b[0], more, delta=0.11)
        self.assertAlmostEqual(hi - b[1], more, delta=0.11)

    def test_a_longer_build_adds_its_time(self):
        text = read("research", "runs", "M43-h200.md")
        base = self.plan(text)
        self.assertEqual(base.returncode, 0, base.stderr)
        self.assertRegex(text, r"(?m)^RENTAL run=m42 .* build_s=289 ")
        longer = self.plan(text.replace(" build_s=289 ", " build_s=889 "))
        self.assertEqual(longer.returncode, 0, longer.stderr)
        b, l = self.billed(base.stdout), self.billed(longer.stdout)
        self.assertAlmostEqual(l[0] - b[0], 10.0, delta=0.051)
        self.assertAlmostEqual(l[1] - b[1], 10.0, delta=0.051)


class Fetch(unittest.TestCase):
    MARK = "ADDRESS-NEVER-PRINTED"

    def setup_box(self, box, big=1_000_003, small=70_001):
        src = os.path.join(box, self.MARK)
        os.makedirs(src)
        files = {"llama3-8b-int.bin": os.urandom(big), "llama3-8b-int.bin.r": os.urandom(small)}
        for name, data in files.items():
            with open(os.path.join(src, name), "wb") as f:
                f.write(data)
        w = os.path.join(box, "weights-8b")
        os.makedirs(w)
        write(os.path.join(box, "sums"), "".join(f"{sha(d)}  {n}\n" for n, d in files.items()))
        write(os.path.join(box, "bytes"), "".join(f"{len(d)} {n}\n" for n, d in files.items()))
        write(os.path.join(w, "urls.txt"), "".join(f"{n} file://{src}/{n}\n" for n in files))
        return w, files

    def fetch(self, box, w, parts=8):
        return shell(f'm43_fetch "{w}" "{box}/sums" "{box}/bytes" {parts} || echo "returned $?"')

    def test_the_two_files_in_ranges_and_in_one_stream(self):
        for parts in (8, 1):
            with self.subTest(parts=parts), tempfile.TemporaryDirectory() as box:
                w, files = self.setup_box(box)
                p = self.fetch(box, w, parts)
                text = p.stdout + p.stderr
                self.assertEqual(p.returncode, 0, text)
                self.assertNotIn("returned", text)
                self.assertNotIn(self.MARK, text)
                self.assertTrue(os.path.exists(os.path.join(w, "FETCHED")))
                for name, data in files.items():
                    with open(os.path.join(w, name), "rb") as f:
                        self.assertEqual(f.read(), data, name)
                    self.assertIn(f"FETCH file={name} bytes={len(data)} sha256={sha(data)} same=yes", text)
                self.assertEqual([n for n in os.listdir(w) if ".part" in n], [])

    def test_it_stops_for_its_reason_and_prints_no_address(self):
        def wrong_sum(box, w):
            lines = read_text(os.path.join(box, "sums")).splitlines()
            lines[1] = ("0" * 64) + "  llama3-8b-int.bin.r"
            write(os.path.join(box, "sums"), "\n".join(lines) + "\n")

        def one_address(box, w):
            write(os.path.join(w, "urls.txt"), read_text(os.path.join(w, "urls.txt")).splitlines()[0] + "\n")

        def gone(box, w):
            os.remove(os.path.join(box, self.MARK, "llama3-8b-int.bin"))

        def unknown(box, w):
            write(os.path.join(w, "urls.txt"), read_text(os.path.join(w, "urls.txt")).replace("llama3-8b-int.bin.r ", "other.bin "))
        cases = {
            "llama3-8b-int.bin.r has another SHA-256 than sums gives": wrong_sum,
            "urls.txt does not give an address for each of the 2 files of sums": one_address,
            "llama3-8b-int.bin was not downloaded (exit code": gone,
            "other.bin is not a file of sums and bytes": unknown,
        }
        for why, change in cases.items():
            with self.subTest(why=why), tempfile.TemporaryDirectory() as box:
                w, _ = self.setup_box(box)
                change(box, w)
                p = self.fetch(box, w)
                text = p.stdout + p.stderr
                self.assertIn("returned 1", text)
                self.assertIn(f'FETCH not_fetched why="{why}', text)
                self.assertNotIn(self.MARK, text)
                self.assertTrue(os.path.exists(os.path.join(w, "NOT_FETCHED")))
                self.assertFalse(os.path.exists(os.path.join(w, "FETCHED")))


def read_text(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


class Census(unittest.TestCase):
    D8 = "236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d"

    def census(self, box, setting, lines, code=0, plan=PLAN):
        t = census_tensor(os.path.join(box, "bin"), lines, code)
        write(os.path.join(box, "plan.txt"), plan)
        res = os.path.join(box, "res")
        os.makedirs(res, exist_ok=True)
        return shell(f'm43_census "{t}" {setting} "{res}" "{box}/plan.txt" {self.D8}')

    def test_it_goes_on_under_the_line(self):
        with tempfile.TemporaryDirectory() as box:
            p = self.census(box, "21", census_lines("21", self.D8))
            self.assertEqual(p.returncode, 0, p.stdout + p.stderr)
            self.assertIn("CENSUS tokens=1024 reply=512 piece=28 setting=21 engine_beside_sp1_bytes=101209764304 "
                          "sp1_server_bytes=27919384576 own_bytes=1975994160 need_bytes=131105143040 "
                          "line_bytes=132120576000 fits=yes", p.stdout)

    def test_it_stops_for_its_reason(self):
        cases = {
            "the setting 22 is above the line with SP1's server beside": ("22", census_lines("22", self.D8), 0, PLAN),
            "the census at the setting 21 is not of Llama 3.1 8B's description": ("21", census_lines("21", "0" * 64), 0, PLAN),
            "the census at the setting 21 failed": ("21", census_lines("21", self.D8), 1, PLAN),
            "the census at the setting 21 gave no bytes beside SP1's server": ("21", census_lines("21", self.D8)[:1], 0, PLAN),
            "plan.txt has no line RUN8B with SP1's server's bytes, the process's own and the line": ("21", census_lines("21", self.D8), 0, "other\n"),
        }
        for why, (setting, lines, code, plan) in cases.items():
            with self.subTest(why=why), tempfile.TemporaryDirectory() as box:
                p = self.census(box, setting, lines, code, plan)
                self.assertEqual(p.returncode, 1, p.stdout + p.stderr)
                self.assertEqual(p.stdout.strip().splitlines()[-1], why)


class Session(unittest.TestCase):
    def test_it_goes_on_with_the_codes_lines_and_m42s_bytes(self):
        with tempfile.TemporaryDirectory() as box:
            out = os.path.join(box, "out")
            code, text = run_session(box, session_tensor(box, session_chunks(out)), reference(box))
            self.assertEqual(code, 0, text)
            for k in range(N):
                self.assertRegex(text, rf"(?m)^SAME request={k} proof_sha256={sha(proof_bytes(k))} "
                                       rf"claim_sha256={sha(claim_bytes(k))} reference=M42$")
                self.assertRegex(text, rf"(?m)^PROOF size=full run=session request={k} sha256={sha(proof_bytes(k))} "
                                       rf"claim_sha256={sha(claim_bytes(k))} sp1_sha256=[0-9a-f]{{64}}$")
            for k in range(N - 1):
                self.assertRegex(text, rf"(?m)^OVERLAP request={k} .* beside_s=93\.000$")
            self.assertIn("HOSTPEAK run=session max_rss_kib=14456672", text)
            self.assertTrue(os.path.exists(os.path.join(box, "ended")))

    def test_a_proof_that_differs_ends_the_session_at_once(self):
        with tempfile.TemporaryDirectory() as box:
            out = os.path.join(box, "out")
            t = session_tensor(box, session_chunks(out, proof_differs=2), hold_after=2)
            start = time.monotonic()
            code, text = run_session(box, t, reference(box))
            took = time.monotonic() - start
            self.assertEqual(code, 1, text)
            self.assertIn(f"request 2's tensor proof is not milestone M42's (its SHA-256 {sha(proof_bytes(2, True))}, "
                          f"M42's {sha(proof_bytes(2))}); the session was ended", text)
            self.assertIn("SAME request=1 ", text)
            self.assertNotIn("SAME request=2 ", text)
            self.assertFalse(os.path.exists(os.path.join(box, "ended")), "the session ran on after the proof differed")
            self.assertLess(took, 4.5, "the session was not ended at once")
            with open(os.path.join(box, "res", "m43-runs.txt"), encoding="utf-8") as f:
                self.assertRegex(f.read(), r"(?m)^RUN name=session to_unix=\d+ exit=ended$")

    def test_it_stops_for_its_reason(self):
        cases = {
            "request 1's claim is not milestone M42's": dict(claim_differs=1),
            "R's copy was not made once, by the first request, and given to the others: copy made given made given given":
                dict(copies=["made", "given", "made", "given", "given"]),
            "request 0's SP1 proof was not made beside request 1's tensor proof": dict(apart=0),
            "the session did not start its 5 requests with R from the saved tree and equal to the R given, at the "
            "setting 21, SP1 beside the next request": dict(r_from="file"),
            "an SP1 proof of the session whose public values are not the claim": dict(values_differ=3),
            "a witness of the session is not the card's": dict(witness_cpu=4),
            "the session did not end": dict(no_end=True),
            "reference.txt does not hold a line for each of the 5 requests": dict(short=True),
        }
        for why, case in cases.items():
            with self.subTest(why=why), tempfile.TemporaryDirectory() as box:
                out = os.path.join(box, "out")
                code_ = case.pop("code", 0)
                short = case.pop("short", False)
                t = session_tensor(box, session_chunks(out, **case), code=code_)
                code, text = run_session(box, t, reference(box, N - 1 if short else N))
                self.assertEqual(code, 1, text)
                self.assertTrue(text.rstrip().endswith(why) or why in text.rstrip().splitlines()[-1], (why, text[-600:]))

    def test_a_session_that_fails_by_itself_returns_2(self):
        with tempfile.TemporaryDirectory() as box:
            out = os.path.join(box, "out")
            code, text = run_session(box, session_tensor(box, session_chunks(out), code=1), reference(box))
            self.assertEqual(code, 2, text)
            self.assertEqual(text.rstrip().splitlines()[-1], "the session failed (exit code 1)")

    def test_after_with_every_block_held_goes_on_without_overlap(self):
        with tempfile.TemporaryDirectory() as box:
            out = os.path.join(box, "out")
            t = session_tensor(box, session_chunks(out, setting="all", order="after", apart=0), setting="all",
                               order="after")
            code, text = run_session(box, t, reference(box), setting="all", M43_ORDER="after", M43_NAME="session-after")
            self.assertEqual(code, 0, text)
            self.assertNotIn("OVERLAP ", text)
            for k in range(N):
                self.assertRegex(text, rf"(?m)^PROOF size=full run=session-after request={k} sha256={sha(proof_bytes(k))} ")
            self.assertIn("HOSTPEAK run=session-after max_rss_kib=14456672", text)
            self.assertTrue(os.path.exists(os.path.join(box, "res", "m43-session-after.txt")))
            with open(os.path.join(box, "res", "m43-runs.txt"), encoding="utf-8") as f:
                self.assertRegex(f.read(), r"(?m)^RUN name=session-after to_unix=\d+ exit=0$")

    def test_another_order_is_refused(self):
        with tempfile.TemporaryDirectory() as box:
            out = os.path.join(box, "out")
            code, text = run_session(box, session_tensor(box, session_chunks(out)), reference(box), M43_ORDER="beside")
            self.assertEqual(code, 1, text)
            self.assertEqual(text.rstrip().splitlines()[-1], "the order beside is neither overlap nor after")


class CardFree(unittest.TestCase):
    """m43_card_free with stand-ins for nvidia-smi and pkill: free when nvidia-smi lists no process id."""

    def free(self, smi):
        with tempfile.TemporaryDirectory() as box:
            stand_in(os.path.join(box, "bin"), "nvidia-smi", smi)
            stand_in(os.path.join(box, "bin"), "pkill", "exit 1\n")
            env = {"PATH": os.path.join(box, "bin"), "M43_FREE_S": "2"}
            return shell("m43_card_free", env=env)

    def test_free_with_no_process_or_a_message(self):
        for smi in ("exit 0\n", 'echo "No running processes found"\n'):
            with self.subTest(smi=smi):
                p = self.free(smi)
                self.assertEqual(p.returncode, 0, p.stdout + p.stderr)
                self.assertIn("CARD free waited_s=0", p.stdout)

    def test_a_process_that_stays_stops_it(self):
        p = self.free('echo "  4242"\n')
        self.assertEqual(p.returncode, 1, p.stdout + p.stderr)
        self.assertEqual(p.stdout.strip().splitlines()[-1], "the card still holds a process after 2 s")


class H200Figures(unittest.TestCase):
    """model/m43_h200.py on the record and on changed copies of it: each change stops it with its reason."""

    def figures(self, text):
        with tempfile.TemporaryDirectory() as box:
            path = os.path.join(box, "M43-h200.md")
            write(path, text)
            return subprocess.run(["python3", "-I", os.path.join(ROOT, "model", "m43_h200.py"), path],
                                  capture_output=True, text=True, timeout=300)

    def test_the_record_gives_the_figures_it_quotes(self):
        text = read("research", "runs", "M43-h200.md")
        p = self.figures(text)
        self.assertEqual(p.returncode, 0, p.stderr)
        quoted = text[text.index("### The run's figures"):]
        for line in p.stdout.strip().splitlines():
            self.assertIn(line, quoted)

    def test_each_change_is_refused_for_its_reason(self):
        text = read("research", "runs", "M43-h200.md")
        run = text.index("## The run on one H200, 20 Dec 2026")
        head, tail = text[:run], text[run:]
        same = re.search(r"(?m)^SAME request=2 proof_sha256=([0-9a-f]{64})", tail[tail.index("### Llama 3.1 8B"):])
        verify = re.search(r"(?m)^VERIFY model=llama3-8b request=3 .* result=VERIFIED$", tail)
        cases = {
            "a tensor proof or claim of the session is not the one held to M42's":
                tail.replace(same.group(0), same.group(0)[:-1] + ("0" if same.group(1)[-1] != "0" else "1"), 1),
            "the laptop did not verify each of the session's SP1 proofs":
                tail.replace(verify.group(0), verify.group(0).replace("result=VERIFIED", "result=REFUSED"), 1),
            "the rental's parts, its line MACHINE and its billed time disagree":
                tail.replace(" billed_s=2154", " billed_s=2254", 1),
            "R's copy is not made by the first request and given to the 4 others at 21":
                re.sub(r"(?m)^(RESULT card_r_copy T=1024 piece=28 setting=21 copy=)given", r"\1made", tail, count=1),
            "not one line OVERLAP for each of the requests 0 to 3":
                re.sub(r"(?m)^OVERLAP request=3 .*\n", "", tail, count=1),
        }
        for why, changed in cases.items():
            with self.subTest(why=why):
                self.assertNotEqual(changed, tail)
                p = self.figures(head + changed)
                self.assertNotEqual(p.returncode, 0, p.stdout[-500:])
                self.assertIn(why, p.stderr)


if __name__ == "__main__":
    unittest.main()
