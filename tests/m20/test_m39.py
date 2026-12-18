#!/usr/bin/env python3
"""Tests of milestone M39's scripts for a rented card, on the laptop: scripts/m39-gpu.sh and scripts/m39-bundle.sh
parse; the run refuses a wrong call, and a bundle with a changed file before it looks at the card; the pins that it
reads from scripts/m5-gpu-setup.sh are there; the test files, the tests and the commands that it names exist; every
line it matches is a line the code prints, rendered from the code's own format strings (M38's first rental stopped on
a line cargo prints otherwise): cargo's line of a test that must panic, the lines tests/witness.rs prints for each
request compared, and the lines of `tensor card-prove` and `tensor card-session` that the steps 5 to 7 read; and the
steps' functions `prove` and `same`, run with a stand-in for the command `tensor` that prints those lines, go on where
the lines are the code's and stop where the witness's maker, the setting or a proof's bytes are not what the way asks.
`m39-bundle.sh --list` gives one SHA-256, the same twice. Nothing of a card is rehearsed here.

Run: python3 -I tests/m20/test_m39.py
"""
import os
import re
import shutil
import subprocess
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..", "..")
GPU, PACK = (os.path.join(ROOT, "scripts", name) for name in ("m39-gpu.sh", "m39-bundle.sh"))


def read(*parts):
    with open(os.path.join(ROOT, *parts), encoding="utf-8") as f:
        return f.read()


def stand_in(folder, name, body):
    path = os.path.join(folder, name)
    with open(path, "w", encoding="utf-8") as f:
        f.write("#!/bin/bash\n" + body)
    os.chmod(path, 0o755)


def function(script, name):
    """A shell function of the script, as written there."""
    m = re.search(rf"^{name}\(\) \{{[^\n]*\}}$", script, flags=re.M)
    if not m:
        m = re.search(rf"^{name}\(\) \{{.*?^\}}$", script, flags=re.M | re.S)
    assert m, name
    return m.group(0)


def rust_format(source, start):
    """The format string of the println! whose text starts with `start`, as the source writes it (the same wherever the
    source writes it more than once)."""
    m = set(re.findall(r'"(' + re.escape(start) + r'(?:[^"\\]|\\.)*)"', source))
    assert len(m) == 1, (start, m)
    return m.pop().replace('\\"', '"')


def render(fmt, named, positional):
    """A Rust format string with its named arguments from `named` (by the name before any `:`) and its `{}` and `{:..}`
    in order from `positional`."""
    it = iter(positional)

    def one(m):
        inner = m.group(1)
        name = inner.split(":", 1)[0]
        if name:
            return str(named[name])
        return str(next(it))
    out = re.sub(r"\{([^{}]*)\}", one, fmt)
    assert next(it, None) is None, ("arguments left over", fmt)
    return out


class Scripts(unittest.TestCase):
    def test_they_parse(self):
        for path in (GPU, PACK):
            out = subprocess.run(["bash", "-n", path], capture_output=True, text=True)
            self.assertEqual(out.returncode, 0, out.stderr)

    def test_a_wrong_call_is_refused(self):
        for args in (["check"], ["--cpus", "x"], ["--blocks", "0"], ["--blocks", "two"], ["--blocks"], ["--other"]):
            out = subprocess.run(["bash", GPU] + args, capture_output=True, text=True, timeout=60)
            self.assertEqual(out.returncode, 2, (args, out.stdout, out.stderr))
        out = subprocess.run(["bash", PACK, "requests"], capture_output=True, text=True, timeout=60)
        self.assertEqual(out.returncode, 2, out.stdout + out.stderr)

    def test_a_changed_file_of_the_bundle_stops_it_before_the_card(self):
        with tempfile.TemporaryDirectory() as box:
            bundle, bin_ = os.path.join(box, "m39-bundle"), os.path.join(box, "bin")
            os.makedirs(bundle)
            os.makedirs(bin_)
            shutil.copy(GPU, bundle)
            for name in ("code.txt", "programs.txt"):
                with open(os.path.join(bundle, name), "w", encoding="utf-8") as f:
                    f.write("made up\n")
            listed = subprocess.run(["shasum", "-a", "256", "code.txt", "programs.txt"], cwd=bundle,
                                    capture_output=True, text=True, check=True).stdout
            with open(os.path.join(bundle, "SHA256SUMS"), "w", encoding="utf-8") as f:
                f.write(listed)
            with open(os.path.join(bundle, "programs.txt"), "a", encoding="utf-8") as f:
                f.write("changed\n")
            seen = os.path.join(box, "card-was-asked")
            stand_in(bin_, "sha256sum", 'exec shasum -a 256 "$@"\n')
            stand_in(bin_, "nvidia-smi", f'touch "{seen}"; exit 1\n')
            env = dict(os.environ, PATH=bin_ + os.pathsep + os.environ["PATH"])
            out = subprocess.run(["bash", os.path.join(bundle, "m39-gpu.sh"), "--foreground"], env=env,
                                 capture_output=True, text=True, timeout=60)
            self.assertEqual(out.returncode, 1, out.stdout + out.stderr)
            self.assertIn("M39 GPU STOPPED: a file of the bundle has another SHA-256", out.stdout)
            self.assertFalse(os.path.exists(seen), "the card was asked before the bundle was checked")

    def test_the_pins_it_reads_are_there(self):
        setup = read("scripts", "m5-gpu-setup.sh")
        names = re.search(r"grep -E '\^\(([A-Z0-9_|]+)\)='", read("scripts", "m39-gpu.sh")).group(1).split("|")
        for name in names:
            self.assertEqual(len(re.findall(rf"^{name}=\S+", setup, flags=re.M)), 1, name)

    def test_the_tests_the_files_and_the_commands_it_names_exist(self):
        script, main = read("scripts", "m39-gpu.sh"), read("crates", "tensor-host", "src", "main.rs")
        files = set(re.findall(r"^tests ([\w-]+) --test (\w+)", script, flags=re.M))
        self.assertEqual({f for _, f in files}, {"gemm", "witness", "engine"})
        for _, name in files:
            self.assertTrue(os.path.isfile(os.path.join(ROOT, "crates", "tensor-card", "tests", name + ".rs")), name)
        checks = {name: f for name, f in files}
        # Each test the run must see pass is a test of its file, and an ignored one is run with --ignored.
        for name, tests in re.findall(r"^ran ([\w-]+) ((?:[\w ]|\\\n)+)$", script, flags=re.M):
            source = read("crates", "tensor-card", "tests", checks[name] + ".rs")
            call = re.search(rf"^tests {name} --test \w+(.*)$", script, flags=re.M).group(1)
            for t in tests.replace("\\\n", " ").split():
                attrs = re.search(rf"#\[test\]\n((?:#\[[^\n]+\]\n)*)fn {t}\(", source)
                self.assertTrue(attrs, (name, t))
                self.assertEqual("#[ignore" in attrs.group(1), "--ignored" in call, (name, t))
        for command in ("model-program", "card-trees", "model-root", "card-session", "card-prove"):
            self.assertIn(command, script)
            self.assertIn(f'"{command}"', main)
        # The files the run reads are in the bundle: the repository's by scripts/m20-paths.sh, the weights beside them.
        paths = read("scripts", "m20-paths.sh")
        for f in ("tests/requests/llama3-1b-16x16.txt", "tests/requests/llama3-1b-512x512.txt", "descriptions/llama-3.2-1b.txt",
                  "crates/tensor-card/tests", "crates/tensor-card/include", "crates/tensor-card/cuda/card.cu"):
            self.assertIn(f, script + paths, f)
            self.assertRegex(paths, rf"(?m)^  {re.escape(f)}$", f)
        pack = read("scripts", "m39-bundle.sh")
        for f in ("gpt2-int.bin", "llama3-1b-int.bin"):
            self.assertIn(f"out/{f}", pack)
            self.assertIn(f, re.search(r"^for f in ([^;]+); do \[ -f \"out/\$f\" \]", script, flags=re.M).group(1))

    def test_the_check_takes_the_lines_cargo_prints_for_the_tests_it_names(self):
        # cargo prints a test that must panic as `test NAME - should panic ... ok`: M38's first rental stopped after
        # its whole check had passed, because the run looked for `test NAME ... ok` alone.
        script = read("scripts", "m39-gpu.sh")
        ran = function(script, "ran")
        named = re.findall(r"^ran ([\w-]+) ((?:[\w ]|\\\n)+)$", script, flags=re.M)
        files = dict(re.findall(r"^tests ([\w-]+) --test (\w+)", script, flags=re.M))
        self.assertTrue(named)
        panics = 0
        for name, tests in named:
            source = read("crates", "tensor-card", "tests", files[name] + ".rs")
            tests = tests.replace("\\\n", " ").split()
            printed = []
            for t in tests:
                attrs = re.search(rf"#\[test\]\n((?:#\[[^\n]+\]\n)*)fn {t}\(", source).group(1)
                panics += "should_panic" in attrs
                printed.append(f"test {t}{' - should panic' if 'should_panic' in attrs else ''} ... ok")
            cases = [(printed, 0), ([printed[0].replace(" ... ok", " ... FAILED")] + printed[1:], 1)]
            if len(printed) > 1:
                cases.append((printed[1:], 1))
            for lines, code in cases:
                with tempfile.TemporaryDirectory() as res:
                    with open(os.path.join(res, f"test-{name}.txt"), "w", encoding="utf-8") as f:
                        f.write("\n".join(["running 5 tests"] + lines + ["test result: ok."]) + "\n")
                    call = f'RES="{res}"\nstop() {{ echo "STOPPED: $*"; exit 1; }}\n{ran}\nran {name} {" ".join(tests)}\n'
                    out = subprocess.run(["bash", "-c", call], capture_output=True, text=True, timeout=60)
                    self.assertEqual(out.returncode, code, (name, lines, out.stdout))
        self.assertEqual(panics, 3, "the three refusals of the setting N are tests that must panic")

    def test_the_lines_the_check_looks_for_are_those_the_witness_test_prints(self):
        script, source = read("scripts", "m39-gpu.sh"), read("crates", "tensor-card", "tests", "witness.rs")
        fmt = rust_format(source, "the {name}'s table: {} + {} tokens, by form {form}, ")
        seen = function(script, "seen")
        wanted = re.findall(r'^seen ([\w-]+) (.+)$', script, flags=re.M)
        self.assertEqual([n for n, _ in wanted], ["witness", "witness-512"])
        for name, args in wanted:
            starts = re.findall(r'"([^"]+)"', args)
            n = 16 if name == "witness" else 512
            printed = [render(fmt, {"name": "card", "form": form, "segs": 3, "outs": 4}, [n, n, 1.5]) for form in ("false", "true")]
            for s in starts:
                self.assertTrue(any(p.startswith(s) for p in printed), (s, printed))
            for lines, code in ((printed, 0), (printed[:1], 1), ([p.replace("card's", "host's") for p in printed], 1)):
                with tempfile.TemporaryDirectory() as res:
                    with open(os.path.join(res, f"test-{name}.txt"), "w", encoding="utf-8") as f:
                        f.write("\n".join(lines) + "\n")
                    call = f'RES="{res}"\nstop() {{ echo "STOPPED: $*"; exit 1; }}\n{seen}\nseen {name} {args}\n'
                    out = subprocess.run(["bash", "-c", call], capture_output=True, text=True, timeout=60)
                    self.assertEqual(out.returncode, code, (name, lines, out.stdout))
        # A test that finds no weights says so on a line the check stops on.
        for f in ("witness.rs", "engine.rs"):
            self.assertIn('eprintln!("skipped: no {path}");', read("crates", "tensor-card", "tests", f))
        self.assertIn("! grep -q '^skipped: '", function(script, "tests"))

    def card_lines(self, way_maker, setting, witness_s, request_s, t=32, piece=22):
        card = read("crates", "tensor-host", "src", "card.rs")
        by = render(rust_format(card, "RESULT card_witness_by "), {"tt": t, "piece": piece}, [way_maker, "no"])
        memory = render(rust_format(card, "RESULT card_memory "), {"tt": t, "piece": piece}, [setting, "1,1,3", 2, 0, "a:1"])
        prove_fmt = rust_format(card, "RESULT card_prove ")
        named = {k: "1.000" for k in re.findall(r"\{(\w+)(?::[^{}]*)?\}", prove_fmt)}
        named.update(tt=t, piece=piece, witness=witness_s)
        positional = ["no", 0, "NVIDIA H200", 150121, 81151, 84, request_s, 10352880, "ab" * 32, 1.0, "d" * 64, "mapped", 1]
        prove = render(prove_fmt, named, positional)
        self.assertIn(f" witness_s={witness_s} ", prove)
        self.assertIn(f" request_s={request_s} ", prove)
        return [by, memory, prove]

    def test_the_steps_go_on_with_the_lines_of_the_code_and_stop_on_others(self):
        script = read("scripts", "m39-gpu.sh")
        fns = "\n".join(function(script, f) for f in ("switches", "maker", "prove", "same"))
        # The stand-in has no `time -v` of GNU's: the call is the run's without it.
        fns = fns.replace("/usr/bin/time -v ", "")
        cases = [
            # (way, the maker the stand-in prints, the setting it prints, the proof's bytes, the exit code)
            ("cpu", "cpu", "off", "same", 0),
            ("card", "table", "off", "same", 0),
            ("all", "table", "all", "same", 0),
            ("n", "table", "2", "same", 0),
            ("card", "cpu", "off", "same", 1),
            ("cpu", "table", "off", "same", 1),
            ("all", "table", "off", "same", 1),
            ("n", "table", "3", "same", 1),
        ]
        for way, maker, setting, bytes_, code in cases:
            with tempfile.TemporaryDirectory() as box:
                res, bin_ = os.path.join(box, "results"), os.path.join(box, "bin")
                os.makedirs(res)
                os.makedirs(bin_)
                lines = self.card_lines(maker, setting, "12.345", "45.678")
                tensor = os.path.join(bin_, "tensor")
                body = "".join(f"echo '{l}'\n" for l in lines) + f'printf {bytes_} > "$5"\nprintf claim > "$6"\n'
                stand_in(bin_, "tensor", body)
                stand_in(bin_, "taskset", 'shift 2; exec "$@"\n')
                stand_in(bin_, "sha256sum", 'exec shasum -a 256 "$@"\n')
                call = (f'set -euo pipefail\nRES="{res}" LIST=0 BLOCKS=2 TENSOR="{tensor}" WEIGHTS=w\nmkdir -p out/m39\n'
                        f'stop() {{ echo "STOPPED: $*"; exit 1; }}\npack() {{ :; }}\nsha() {{ sha256sum "$1" | cut -d" " -f1; }}\n'
                        f'{fns}\nprove small {way} 22 request.txt\n')
                env = dict(os.environ, PATH=bin_ + os.pathsep + os.environ["PATH"])
                out = subprocess.run(["bash", "-c", call], cwd=box, env=env, capture_output=True, text=True, timeout=60)
                self.assertEqual(out.returncode, code, (way, maker, setting, out.stdout, out.stderr))
                if code == 0:
                    self.assertIn(f"WITNESS size=small way={way} witness_s=12.345 request_s=45.678", out.stdout)
                    self.assertRegex(out.stdout, rf"PROOF size=small way={way} sha256=[0-9a-f]{{64}} claim_sha256=[0-9a-f]{{64}}")
        # `same`: the proofs of one size the same bytes, or a stop.
        for proofs, code in ((["a" * 64, "a" * 64, "a" * 64], 0), (["a" * 64, "b" * 64], 1)):
            with tempfile.TemporaryDirectory() as res:
                with open(os.path.join(res, "proofs.txt"), "w", encoding="utf-8") as f:
                    for i, p in enumerate(proofs):
                        f.write(f"PROOF size=full way=w{i} sha256={p} claim_sha256={'c' * 64}\n")
                call = f'RES="{res}"\nstop() {{ echo "STOPPED: $*"; exit 1; }}\n{function(script, "same")}\nsame full\n'
                out = subprocess.run(["bash", "-c", call], capture_output=True, text=True, timeout=60)
                self.assertEqual(out.returncode, code, (proofs, out.stdout))
                if code == 0:
                    self.assertIn(f"SAME size=full ways=3 sha256={'a' * 64}", out.stdout)

    def test_the_session_lines_it_reads_are_the_codes(self):
        script, card = read("scripts", "m39-gpu.sh"), read("crates", "tensor-host", "src", "card.rs")
        for start in ("RESULT card_session_request ", "RESULT card_witness_by ", "RESULT card_memory ", "RESULT card_session "):
            rust_format(card, start)
        self.assertIn("grep -c '^RESULT card_session_request '", script)
        self.assertIn("'^RESULT card_memory .*setting=all '", script)
        memory = render(rust_format(card, "RESULT card_memory "), {"tt": 1024, "piece": 28}, ["all", "1", 0, 0, "x:0"])
        self.assertRegex(memory, r"^RESULT card_memory .*setting=all ")
        # memory_word writes the settings the run sets.
        self.assertIn('Memory::All => "all".into()', card)
        self.assertIn('Memory::Off => "off".into()', card)
        self.assertIn("Memory::Blocks(n) => n.to_string()", card)
        for word in ("cpu", "card"):
            self.assertIn(f'Ok("{word}")', card)
        self.assertIn('std::env::var("CARD_WITNESS")', card)
        self.assertIn('std::env::var("CARD_MEMORY")', card)
        program = read("crates", "tensor-host", "src", "model.rs")
        self.assertIn('println!("RESULT model_program bytes={size} sha256={sha} vkey={vkey} setup_s={setup_s:.3}");', program)

    def test_the_list_of_the_code_is_one_sha256(self):
        got = [subprocess.run(["bash", PACK, "--list"], capture_output=True, text=True, check=True).stdout for _ in range(2)]
        self.assertRegex(got[0], r"\A[0-9a-f]{64}\n\Z")
        self.assertEqual(got[0], got[1])


if __name__ == "__main__":
    unittest.main()
