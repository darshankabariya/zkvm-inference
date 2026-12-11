"""The integer Llama 3 of SPEC-0005: its tables (SiLU and its rule outside the table, the rotation by Llama 3's rule),
the NumPy forward pass on the synthetic models against the tracked logits and against the plain-integer oracle, in
pieces, the untied embedding, the weights file and the sizes of the two models' files, and that the tracked fixtures
are what the generator writes now."""

import hashlib
import math
import os
import tempfile
import unittest

import numpy as np

from common import FIXTURES
from intgpt2 import arch, run
from intgpt2 import forward as gpt2_forward
from intgpt2 import tables as gpt2_tables
from intgpt2.llama3 import floatmodel, forward, refint, synth, tables, weights
from intgpt2.tokens import read_token_file

SYNTH = tuple(synth.MODELS)
RULE_1B = dict(synth.RULE)                         # Llama 3.2 1B's config.json: factor 32
RULE_8B = dict(synth.RULE, factor=8.0)             # Llama 3.1 8B's: factor 8


def load(name):
    cfg, arrays = weights.read(f"{FIXTURES}/{name}.bin")
    return cfg, arrays, read_token_file(f"{FIXTURES}/{name}.tokens.txt")


def sha(rows):
    return hashlib.sha256(np.array(rows).astype("<i4").tobytes()).hexdigest()


class Tables(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.silu = tables.silu_table()

    def test_silu_table(self):
        n, half = len(self.silu), len(self.silu) // 2
        self.assertEqual(n, 32768)
        self.assertEqual(self.silu[half], 0)
        # silu(x) = x / (1 + e^-x): checked in float64 where it is far from a rounding boundary
        for i in range(0, n, 97):
            x = (i - half) / 1024.0
            exact = 65536.0 * x / (1.0 + math.exp(-x))
            if abs(exact - math.floor(exact) - 0.5) > 1e-6:
                self.assertEqual(self.silu[i], round(exact), i)
        self.assertEqual(sha(self.silu), sha([tables.silu_value(i) for i in range(n)]))

    def test_the_rule_outside_the_table_is_the_formula(self):
        """Below -16 the rule gives 0 and above it the identity: the nearest integers of the formula (SPEC-0005,
        section 8), at the edges and over the whole clamped range."""
        table = np.array(self.silu, dtype=np.int64)
        half = len(table) // 2
        rng = np.random.default_rng(5)
        inputs = sorted({-half - 1, -half - 2, -half - 1024, half, half + 1, half + 1024, -(1 << 24), 1 << 24}
                        | {int(v) for v in rng.integers(-(1 << 24), -half, 40)}
                        | {int(v) for v in rng.integers(half, (1 << 24) + 1, 40)})
        got = forward.act_rule(np.array(inputs, dtype=np.int64), table)
        for g, v in zip(inputs, got):
            self.assertEqual(int(v), tables.silu_value(g + half), g)

    def test_the_exp_table_of_spec_0003_is_taken_unchanged(self):
        _, arrays, _ = load("llama3-synth-a")
        self.assertEqual(arrays["exp"].tolist(), gpt2_tables.exp_table())
        self.assertEqual(arrays["silu"].tolist(), self.silu)

    def test_llama3s_rule_for_the_frequencies(self):
        """The three cases of the rule, in decimal arithmetic, against float64."""
        for dh, rule in ((64, RULE_1B), (128, RULE_8B)):
            dec = [float(f) for f in tables.frequencies(dh, 500000.0, rule)]
            flt = floatmodel.frequencies(dh, 500000.0, rule)
            self.assertTrue(np.allclose(dec, flt, rtol=1e-12, atol=0), dh)
            base = [500000.0 ** (-2 * i / dh) for i in range(dh // 2)]
            kept = sum(1 for a, b in zip(dec, base) if abs(a - b) <= 1e-12 * b)
            divided = sum(1 for a, b in zip(dec, base) if abs(a - b / rule["factor"]) <= 1e-12 * b)
            self.assertGreater(kept, 0, dh)
            self.assertGreater(divided, 0, dh)
            self.assertGreater(dh // 2 - kept - divided, 0, f"{dh}: some pairs between the two")

    def test_rotation_tables_of_the_two_models(self):
        """Entries near the float formula; the digests hold every integer."""
        for dh, rule in ((64, RULE_1B), (128, RULE_8B)):
            cos, sin = tables.rot_tables(1024, dh, 500000.0, rule)
            w = floatmodel.frequencies(dh, 500000.0, rule)
            for t in (0, 1, 7, 511, 1023):
                for i in (0, 1, dh // 4, dh // 2 - 1):
                    self.assertLessEqual(abs(cos[t][i] - 2 ** 20 * math.cos(t * w[i])), 0.5 + 1e-6, (dh, t, i))
                    self.assertLessEqual(abs(sin[t][i] - 2 ** 20 * math.sin(t * w[i])), 0.5 + 1e-6, (dh, t, i))
            self.assertEqual(cos[0], [1 << 20] * (dh // 2))
            self.assertEqual(sin[0], [0] * (dh // 2))


class Forward(unittest.TestCase):
    def test_tracked_logits_and_trace(self):
        for name in SYNTH:
            cfg, arrays, seqs = load(name)
            logit_lines, trace_lines, _ = synth.expected(cfg, arrays, seqs)
            for ext, lines in ((".logits.txt", logit_lines), (".trace.txt", trace_lines)):
                with open(f"{FIXTURES}/{name}{ext}", encoding="ascii") as f:
                    tracked = [l.rstrip("\n") for l in f if not l.startswith("#")]
                self.assertEqual(lines, tracked, name + ext)

    def test_against_plain_integers(self):
        for name in SYNTH:
            cfg, arrays, seqs = load(name)
            model = forward.Model(cfg, arrays)
            for ident, ids in seqs:
                model.reset()
                self.assertEqual(model.extend(ids).tolist(), refint.logits(cfg, arrays, ids), f"{name} {ident}")

    def test_the_stress_model_reaches_the_clamps(self):
        cfg, arrays, seqs = load("llama3-synth-b")
        clamped = synth.expected(cfg, arrays, seqs)[2]
        for what in ("residual", "query_in", "key_in", "query", "key", "value", "silu_in", "up", "logit"):
            self.assertGreater(clamped[what], 0, what)

    def test_a_position_does_not_depend_on_later_tokens(self):
        for name in SYNTH:
            cfg, arrays, seqs = load(name)
            model = forward.Model(cfg, arrays)
            ident, ids = seqs[0]
            model.reset()
            whole = model.extend(ids)
            model.reset()
            parts, at, step = [], 0, 1
            while at < len(ids):
                parts.append(model.extend(ids[at:at + step]))
                at, step = at + step, step + 1
            self.assertTrue(np.array_equal(np.concatenate(parts), whole), name)
            other = [(t + 1) % cfg["vocab"] for t in ids]
            cut = len(ids) // 2
            model.reset()
            mixed = model.extend(ids[:cut] + other[cut:])
            self.assertTrue(np.array_equal(mixed[:cut], whole[:cut]), name)
            if name == "llama3-synth-a":
                self.assertFalse(np.array_equal(mixed[cut:], whole[cut:]), name)

    def test_the_embedding_reads_its_own_matrix_when_untied(self):
        for name, tied in (("llama3-synth-a", 1), ("llama3-synth-b", 0), ("llama3-synth-c", 0)):
            cfg, arrays, _ = load(name)
            self.assertEqual(cfg["tied"], tied, name)
            self.assertEqual("emb_w" in arrays, not tied, name)
            model = forward.Model(cfg, arrays)
            k = 3
            e = forward.rshr(np.asarray(arrays["emb_w" if not tied else "head_w"][k], dtype=np.int64)
                             * arrays["emb_m"][k] * arrays["emb_c"], int(arrays["emb_k"][0])) + arrays["emb_b"]
            want = np.clip(e, -forward.RES_MAX, forward.RES_MAX)
            self.assertEqual(model.embed([k])[0].tolist(), want.tolist(), name)

    def test_without_the_cache_of_widened_matrices(self):
        for name in SYNTH:
            cfg, arrays, seqs = load(name)
            a, b = forward.Model(cfg, arrays), forward.Model(cfg, arrays, cache=False)
            ids = seqs[0][1]
            self.assertTrue(np.array_equal(a.extend(ids), b.extend(ids)), name)
            self.assertEqual(b.w32, {}, name)

    def test_greedy_equals_repeated_full_passes(self):
        cfg, arrays, seqs = load("llama3-synth-a")
        model = forward.Model(cfg, arrays)
        prompt = seqs[0][1][:5]
        reply = forward.greedy(model, prompt, 6)
        self.assertEqual(reply, gpt2_forward.greedy(model, prompt, 6))
        seq = list(prompt)
        for tok in reply:
            model.reset()
            self.assertEqual(int(forward.argmax_lowest(model.extend(seq)[-1])), tok)
            seq.append(tok)

    def test_rejects_bad_input(self):
        cfg, arrays, _ = load("llama3-synth-a")
        model = forward.Model(cfg, arrays)
        for bad in ([], [cfg["vocab"]], [-1], [0] * (cfg["n_ctx"] + 1)):
            model.reset()
            with self.assertRaises(ValueError):
                model.extend(bad)


class WeightsFile(unittest.TestCase):
    def test_round_trip_and_length(self):
        for name in SYNTH:
            path = f"{FIXTURES}/{name}.bin"
            cfg, arrays = weights.read(path)
            self.assertEqual(os.path.getsize(path), weights.file_size(cfg))
            d, dh, h, g, f, d_att, r1 = weights.sizes(cfg)
            n32 = (cfg["n_exp"] + cfg["n_silu"] + cfg["n_ctx"] * dh
                   + cfg["n_layer"] * (r1 + 2 * f + 4 * d + 3 * h + g + 6) + 3 * d + 2 * cfg["vocab"] + 3)
            n8 = cfg["n_layer"] * (r1 * d + d * d_att + 3 * d * f) + (2 - cfg["tied"]) * cfg["vocab"] * d
            self.assertEqual(weights.file_size(cfg), 64 + 4 * n32 + n8, "the formula of SPEC-0005, section 5.2")
            with tempfile.TemporaryDirectory() as tmp:
                weights.write(f"{tmp}/again.bin", cfg, {k: np.asarray(v) for k, v in arrays.items()})
                with open(f"{tmp}/again.bin", "rb") as f1, open(path, "rb") as f2:
                    self.assertEqual(f1.read(), f2.read(), name)

    def test_the_two_models_files(self):
        """SPEC-0005, section 5.2: the files of Llama 3.2 1B and Llama 3.1 8B with n_ctx 1,024."""
        common = dict(version=1, n_head=32, n_kv_head=8, n_ctx=1024, vocab=128256, n_exp=gpt2_tables.EXP_ENTRIES,
                      n_silu=tables.SILU_ENTRIES)
        one = dict(common, n_layer=16, d_head=64, n_embd=2048, d_mlp=8192, tied=1)
        eight = dict(common, n_layer=32, d_head=128, n_embd=4096, d_mlp=14336, tied=0)
        self.assertEqual(weights.file_size(one), 1_239_057_356)
        self.assertEqual(weights.file_size(eight), 8_038_383_436)
        weights.check_config(one)
        weights.check_config(eight)

    def test_the_magic_names_the_architecture(self):
        self.assertIs(arch.of_file(f"{FIXTURES}/llama3-synth-a.bin"), arch.LLAMA3)
        with self.assertRaises(ValueError):
            arch.GEMMA3.weights.read(f"{FIXTURES}/llama3-synth-a.bin")
        with self.assertRaises(ValueError):
            weights.read(f"{FIXTURES}/gemma3-synth-a.bin")
        head = run.header_lines(f"{FIXTURES}/llama3-synth-a.bin", weights.read(f"{FIXTURES}/llama3-synth-a.bin")[0])
        self.assertEqual(head[1], "semantics intllama3-v1")

    def test_invalid_files_are_rejected(self):
        with open(f"{FIXTURES}/llama3-synth-c.bin", "rb") as f:
            good = f.read()
        cfg, _ = weights.parse(good)
        fields = {name: 8 + 4 * i for i, name in enumerate(weights.HEADER_FIELDS)}

        def with_u32(data, at, value):
            return data[:at] + int(value).to_bytes(4, "little") + data[at + 4:]

        def offset_of(name):
            at = weights.HEADER_BYTES
            for n, shape in weights.i32_layout(cfg):
                if n == name:
                    return at
                at += 4 * int(np.prod(shape))
            raise KeyError(name)

        bad = [good[:-1], good + b"\0", b"INTGEM3\0" + good[8:], good[:60] + b"\1" + good[61:],
               with_u32(good, fields["version"], 2), with_u32(good, fields["n_kv_head"], 3),
               with_u32(good, fields["d_head"], 7), with_u32(good, fields["n_embd"], 16385),
               with_u32(good, fields["tied"], 2), with_u32(good, fields["n_silu"], 31),
               with_u32(good, offset_of("exp"), (1 << 30) - 1),
               with_u32(good, offset_of("rot_sin"), (1 << 20) + 1),
               with_u32(good, offset_of("rot_cos"), (1 << 32) - (1 << 20) - 1),
               with_u32(good, offset_of("h0.n1_eps"), 0),
               with_u32(good, offset_of("h1.n2_eps"), (1 << 32) - 1),
               with_u32(good, offset_of("nf_eps"), 0),
               with_u32(good, offset_of("h0.attn_k"), 30), with_u32(good, offset_of("h1.mproj_k"), 63),
               with_u32(good, offset_of("h0.q_shift"), 0), with_u32(good, offset_of("h1.k_shift"), 63),
               with_u32(good, offset_of("h0.score_k"), 0), with_u32(good, offset_of("head_k"), 30),
               with_u32(good, offset_of("emb_k"), 0), with_u32(good, offset_of("emb_m"), 1 << 24),
               with_u32(good, offset_of("emb_c"), (1 << 32) - (1 << 24))]
        for i, data in enumerate(bad):
            with self.assertRaises(ValueError, msg=f"case {i}"):
                weights.parse(data)
        weights.parse(good)


class Tracked(unittest.TestCase):
    def test_synthetic_models(self):
        with tempfile.TemporaryDirectory() as tmp:
            for name in synth.MODELS:
                synth.build(tmp, name)
            for name in [n + e for n in synth.MODELS for e in synth.EXTENSIONS]:
                with open(os.path.join(tmp, name), "rb") as f1, open(os.path.join(FIXTURES, name), "rb") as f2:
                    self.assertEqual(f1.read(), f2.read(), name)


if __name__ == "__main__":
    unittest.main()
