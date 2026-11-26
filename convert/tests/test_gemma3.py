"""The integer Gemma 3 of SPEC-0004: the NumPy primitives against the vectors, the NumPy forward pass on
the synthetic models against the tracked logits and against the plain-integer oracle, in pieces, the
window of a local block, the weights file, and that the tracked fixtures and vectors are what the
generators write now."""

import hashlib
import os
import tempfile
import unittest

import numpy as np

from common import FIXTURES, VECTORS, vector_lines, ints
from intgpt2 import arch, run
from intgpt2 import forward as gpt2_forward
from intgpt2.gemma3 import forward, refint, synth, tables, vectors, weights
from intgpt2.tokens import read_token_file

SYNTH = tuple(synth.MODELS)


def load(name):
    cfg, arrays = weights.read(f"{FIXTURES}/{name}.bin")
    return cfg, arrays, read_token_file(f"{FIXTURES}/{name}.tokens.txt")


class Primitives(unittest.TestCase):
    def test_rms_norm(self):
        rows = vector_lines("gemma3-rmsnorm.txt")
        self.assertEqual(len(rows) % 4, 0)
        for head, x, g, o in zip(*[iter(rows)] * 4):
            got = forward.rms_norm(np.array([ints(x[1:])]), np.array(ints(g[1:])), int(head[2]))
            self.assertEqual(got[0].tolist(), ints(o[1:]), head)
        self.assertGreaterEqual(len(rows) // 4, 40)

    def test_rotation(self):
        rows = vector_lines("gemma3-rotate.txt")
        self.assertEqual(len(rows) % 5, 0)
        for head, o, cos, sin, r in zip(*[iter(rows)] * 5):
            shift, top = int(head[2]), int(head[3])
            turned = forward.rotate(np.array([ints(o[1:])], dtype=np.int64), np.array([ints(cos[1:])]),
                                    np.array([ints(sin[1:])]))
            got = np.clip(forward.rshr(turned, shift), -top, top)
            self.assertEqual(got[0].tolist(), ints(r[1:]), head)

    def test_weights_inside_a_window(self):
        _, arrays, _ = load("gemma3-synth-a")
        rows = vector_lines("gemma3-window.txt")
        for head, z, p in zip(*[iter(rows)] * 3):
            lo, z = int(head[1]), np.array([ints(z[1:])], dtype=np.int64)
            seen = (np.arange(z.shape[1]) >= lo)[None, :]
            self.assertEqual(forward.attention_weights(z, seen, arrays["exp"])[0].tolist(), ints(p[1:]), head)

    def test_hidden_value(self):
        _, arrays, _ = load("gemma3-synth-a")
        for _, g, up, r in vector_lines("gemma3-hidden.txt"):
            got = forward.rshr(forward.gelu(np.array([int(g)]), arrays["gelu"]) * int(up), forward.HID_SHIFT)
            self.assertEqual(int(got[0]), int(r))

    def test_rotation_tables(self):
        sha = lambda rows: hashlib.sha256(np.array(rows).astype("<i4").tobytes()).hexdigest()
        made = {theta: tables.rot_tables(1024, 256, float(theta)) for theta in (1000000, 10000)}
        seen = 0
        for w in vector_lines("gemma3-tables.txt"):
            cos, sin = made[int(w[1])]
            if w[0] == "rot_sha256":
                self.assertEqual(sha(cos if w[2] == "cos" else sin), w[3])
            else:
                t, i = int(w[2]), int(w[3])
                self.assertEqual((cos[t][i], sin[t][i]), (int(w[4]), int(w[5])))
            seen += 1
        self.assertGreaterEqual(seen, 24)

    def test_the_two_tables_of_spec_0003_are_taken_unchanged(self):
        _, arrays, _ = load("gemma3-synth-a")
        gcfg, garrays = arch.GPT2.weights.read(f"{FIXTURES}/synth-a.bin")
        self.assertTrue(np.array_equal(arrays["exp"], garrays["exp"]))
        self.assertTrue(np.array_equal(arrays["gelu"], garrays["gelu"]))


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
        cfg, arrays, seqs = load("gemma3-synth-b")
        clamped = synth.expected(cfg, arrays, seqs)[2]
        for what in ("residual", "norm_in", "query", "key", "value", "gelu_in", "up", "logit"):
            self.assertGreater(clamped[what], 0, what)

    def test_a_position_does_not_depend_on_later_tokens(self):
        for name in SYNTH:
            cfg, arrays, seqs = load(name)
            model = forward.Model(cfg, arrays)
            ident, ids = seqs[0]
            self.assertGreater(len(ids), cfg["window"], "the sequence is longer than the window")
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
            if name == "gemma3-synth-a":
                self.assertFalse(np.array_equal(mixed[cut:], whole[cut:]), name)

    def test_a_local_block_does_not_see_past_its_window(self):
        """With every block local, a position whose window no longer holds position 0 keeps its logits
        when the token at position 0 changes, and a position that still sees it does not."""
        cfg, arrays, seqs = load("gemma3-synth-a")
        arrays = dict(arrays)
        for l in range(cfg["n_layer"]):
            arrays[f"h{l}.local"] = np.array([1], dtype=np.int64)
        model = forward.Model(cfg, arrays)
        ids = seqs[0][1]
        w, depth = cfg["window"], cfg["n_layer"]
        whole = model.extend(ids)
        model.reset()
        changed = model.extend([(ids[0] + 1) % cfg["vocab"]] + ids[1:])
        # Through `depth` local blocks, position t reads positions back to t - depth * (w - 1).
        reach = depth * (w - 1)
        self.assertGreater(len(ids), reach + 1)
        self.assertTrue(np.array_equal(changed[reach + 1:], whole[reach + 1:]))
        self.assertFalse(np.array_equal(changed[:w], whole[:w]))
        # And with the tracked file, whose middle block looks at everything, the last position changes.
        cfg, arrays, _ = load("gemma3-synth-a")
        model = forward.Model(cfg, arrays)
        whole = model.extend(ids)
        model.reset()
        changed = model.extend([(ids[0] + 1) % cfg["vocab"]] + ids[1:])
        self.assertFalse(np.array_equal(changed[-1], whole[-1]))

    def test_greedy_equals_repeated_full_passes(self):
        cfg, arrays, seqs = load("gemma3-synth-a")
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
        cfg, arrays, _ = load("gemma3-synth-a")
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
            n32 = (cfg["n_exp"] + cfg["n_gelu"] + 2 * cfg["n_ctx"] * dh
                   + cfg["n_layer"] * (r1 + 2 * f + 6 * d + 2 * dh + 3 * h + g + 11) + 3 * d + 2 * cfg["vocab"] + 3)
            n8 = cfg["n_layer"] * (r1 * d + d * d_att + 3 * d * f) + cfg["vocab"] * d
            self.assertEqual(weights.file_size(cfg), 64 + 4 * n32 + n8, "the formula of SPEC-0004, section 5.2")
            with tempfile.TemporaryDirectory() as tmp:
                weights.write(f"{tmp}/again.bin", cfg, arrays)
                with open(f"{tmp}/again.bin", "rb") as f1, open(path, "rb") as f2:
                    self.assertEqual(f1.read(), f2.read(), name)

    def test_the_magic_names_the_architecture(self):
        self.assertIs(arch.of_file(f"{FIXTURES}/gemma3-synth-a.bin"), arch.GEMMA3)
        self.assertIs(arch.of_file(f"{FIXTURES}/synth-a.bin"), arch.GPT2)
        with self.assertRaises(ValueError):
            arch.GPT2.weights.read(f"{FIXTURES}/gemma3-synth-a.bin")
        with self.assertRaises(ValueError):
            weights.read(f"{FIXTURES}/synth-a.bin")
        head = run.header_lines(f"{FIXTURES}/gemma3-synth-a.bin", weights.read(f"{FIXTURES}/gemma3-synth-a.bin")[0])
        self.assertEqual(head[1], "semantics intgemma3-v1")

    def test_invalid_files_are_rejected(self):
        with open(f"{FIXTURES}/gemma3-synth-c.bin", "rb") as f:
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

        bad = [good[:-1], good + b"\0", b"INTGPT2\0" + good[8:], good[:60] + b"\1" + good[61:],
               with_u32(good, fields["version"], 2), with_u32(good, fields["n_kv_head"], 3),
               with_u32(good, fields["d_head"], 7), with_u32(good, fields["n_embd"], 2049),
               with_u32(good, fields["window"], 0),
               with_u32(good, offset_of("exp"), (1 << 30) - 1),
               with_u32(good, offset_of("rot_sin1"), (1 << 20) + 1),
               with_u32(good, offset_of("rot_cos0"), (1 << 32) - (1 << 20) - 1),
               with_u32(good, offset_of("h0.local"), 2),
               with_u32(good, offset_of("h1.qn_eps"), 0),
               with_u32(good, offset_of("h1.n4_eps"), (1 << 32) - 1),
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
    def compare(self, tmp, tracked_dir, names):
        for name in names:
            with open(os.path.join(tmp, name), "rb") as f1, open(os.path.join(tracked_dir, name), "rb") as f2:
                self.assertEqual(f1.read(), f2.read(), name)

    def test_synthetic_models(self):
        with tempfile.TemporaryDirectory() as tmp:
            for name in synth.MODELS:
                synth.build(tmp, name)
            self.compare(tmp, FIXTURES, [n + e for n in synth.MODELS for e in synth.EXTENSIONS])

    def test_vectors(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.compare(tmp, VECTORS, list(vectors.build(tmp)))


if __name__ == "__main__":
    unittest.main()
