"""Tests that need the Gemma 3 270M download (attachments/raw/gemma3, made by scripts/m10-setup.sh).

Run from the repository root:
  convert/.venv/bin/python -I -m unittest discover -s convert/tests_download -p 'test_gemma3.py'

What they hold to the model's own files and to transformers, the float reference
(research/evidence/gemma3-findings.md): the tracked token ids and their first token; the float64 copy of
the model that the converter calibrates with; and the window of the local blocks, on a sequence longer
than the window, with the window one position shorter and one longer as controls, for the float copy, and
by top token for the integer model itself. Floats are compared by the size of the difference and by the
top token; nothing here compares integers.
"""

import json
import os
import unittest

os.environ.setdefault("HF_HUB_OFFLINE", "1")
os.environ.setdefault("TRANSFORMERS_OFFLINE", "1")
os.environ.setdefault("HF_HUB_DISABLE_TELEMETRY", "1")

import numpy as np

from intgpt2.gemma3 import floatmodel, floatref
from intgpt2.gemma3.tokens import encode_texts, long_sequence
from intgpt2.tokens import read_token_file

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
GEMMA3 = os.path.join(ROOT, "attachments", "raw", "gemma3")
REF = os.path.join(GEMMA3, "ref")              # Google's config.json made again, and links to the files
PROMPTS = os.path.join(ROOT, "tests", "prompts")
CALIBRATION = os.path.join(ROOT, "convert", "calibration")
LONGER = 600                                   # tokens of the sequence that is longer than the window

_cache = {}


def reference():
    """transformers' model in float32, loaded once."""
    if "model" not in _cache:
        _cache["model"] = floatref.load(REF)
    return _cache["model"]


def float_copy():
    """The tensors of the weights file and the configuration the converter reads, loaded once."""
    if "copy" not in _cache:
        sd = floatmodel.load_safetensors(os.path.join(GEMMA3, "model.safetensors"))
        with open(os.path.join(REF, "config.json"), encoding="utf-8") as f:
            hf = json.load(f)
        _cache["copy"] = (sd, floatmodel.config_from_files(hf, sd), hf)
    return _cache["copy"]


def reference_logits(ids):
    import torch

    with torch.no_grad():
        return reference()(torch.tensor([ids])).logits[0].numpy().astype(np.float64)


def clear_positions(ref, margin=0.1):
    """Positions where the reference's top token leads by more than `margin`: float32 against float64
    may break a near-tie either way."""
    ordered = np.sort(ref, axis=-1)
    return (ordered[:, -1] - ordered[:, -2]) > margin


class Tokens(unittest.TestCase):
    def test_tracked_token_ids_are_what_both_tokenizer_files_give(self):
        """tokenizer.model is Google's file; tokenizer.json is the copy's, held to the same ids."""
        for folder, name in ((PROMPTS, "prompts"), (CALIBRATION, "calibration")):
            tracked = read_token_file(os.path.join(folder, f"gemma3.{name}.tokens.txt"))
            fresh = encode_texts(os.path.join(GEMMA3, "tokenizer.model"), os.path.join(folder, name + ".json"),
                                 tokenizer_json=os.path.join(GEMMA3, "tokenizer.json"))
            self.assertEqual(tracked, fresh, name)

    def test_every_sequence_starts_with_the_token_the_configuration_names(self):
        _, cfg, hf = float_copy()
        self.assertEqual((hf["bos_token_id"], cfg["bos"]), (2, 2))
        for folder, name in ((PROMPTS, "prompts"), (CALIBRATION, "calibration"), (PROMPTS, "long")):
            for ident, ids in read_token_file(os.path.join(folder, f"gemma3.{name}.tokens.txt")):
                self.assertEqual(ids[0], cfg["bos"], ident)
                self.assertNotIn(cfg["bos"], ids[1:], ident)
                self.assertLess(max(ids), cfg["vocab"], ident)

    def test_twenty_prompts_of_at_least_32_tokens(self):
        prompts = read_token_file(os.path.join(PROMPTS, "gemma3.prompts.tokens.txt"))
        self.assertEqual(len(prompts), 20)
        self.assertGreaterEqual(min(len(ids) for _, ids in prompts), 32)
        self.assertEqual(len({tuple(ids) for _, ids in prompts}), 20)

    def test_long_sequence_is_the_prompts_one_after_the_other(self):
        prompts = read_token_file(os.path.join(PROMPTS, "gemma3.prompts.tokens.txt"))
        tracked = read_token_file(os.path.join(PROMPTS, "gemma3.long.tokens.txt"))
        self.assertEqual(tracked, long_sequence(prompts, 1024))
        self.assertEqual(len(tracked[0][1]), 1024)


class Configuration(unittest.TestCase):
    def test_the_values_the_integer_model_uses_are_those_of_the_configuration_transformers_loads(self):
        """Every value of SPEC-0004, section 3, that no tensor shows, read from the loaded model."""
        _, cfg, _ = float_copy()
        c = reference().config
        self.assertEqual(c.model_type, "gemma3_text")
        self.assertEqual((c.num_hidden_layers, c.hidden_size, c.head_dim, c.num_attention_heads,
                          c.num_key_value_heads, c.intermediate_size, c.vocab_size),
                         (cfg["n_layer"], cfg["d"], cfg["d_head"], cfg["n_head"], cfg["n_kv_head"], cfg["d_mlp"],
                          cfg["vocab"]))
        self.assertEqual((cfg["n_layer"], cfg["d"], cfg["d_head"], cfg["n_head"], cfg["n_kv_head"], cfg["d_mlp"],
                          cfg["vocab"]), (18, 640, 256, 4, 1, 2048, 262144))
        self.assertEqual([t == "sliding_attention" for t in c.layer_types], cfg["local"])
        self.assertEqual([i for i, local in enumerate(cfg["local"]) if not local], [5, 11, 17])
        self.assertEqual((c.sliding_window, cfg["window"]), (512, 512))
        self.assertEqual((c.rms_norm_eps, cfg["eps"]), (1e-6, 1e-6))
        self.assertEqual((c.query_pre_attn_scalar, cfg["query_scale"]), (256, 1 / 16))
        self.assertEqual(c.hidden_activation, "gelu_pytorch_tanh")
        self.assertIsNone(c.attn_logit_softcapping)
        self.assertIsNone(c.final_logit_softcapping)
        self.assertFalse(c.attention_bias)
        self.assertFalse(c.use_bidirectional_attention)
        self.assertEqual((c.bos_token_id, cfg["bos"]), (2, 2))
        self.assertEqual((cfg["theta_local"], cfg["theta_global"]), (10000.0, 1000000.0))

    def test_the_two_bases_of_the_rotation_are_those_transformers_computes_with(self):
        """Not from a field of the configuration but from the frequencies of the loaded model's two
        rotations: base^(-2i / head_dim), one base for the blocks with a window and one for the others."""
        _, cfg, _ = float_copy()
        rotary = reference().model.rotary_emb
        found = {}
        for name, buffer in rotary.named_buffers():
            if name.endswith("inv_freq"):
                found[name] = buffer.double().numpy()
        self.assertEqual({"sliding" in name for name in found}, {True, False}, sorted(found))
        half = cfg["d_head"] // 2
        expected = {
            True: cfg["theta_local"] ** (-np.arange(half, dtype=np.float64) / half),
            False: cfg["theta_global"] ** (-np.arange(half, dtype=np.float64) / half),
        }
        for name, freq in found.items():
            local = "sliding" in name
            self.assertEqual(freq.shape, (half,), name)
            self.assertLess(float(np.abs(freq / expected[local] - 1).max()), 1e-5, name)
            self.assertGreater(float(np.abs(freq / expected[not local] - 1).max()), 0.5, name)


class FloatCopy(unittest.TestCase):
    def test_the_float_copy_is_close_to_transformers(self):
        """The float64 copy the converter calibrates with, against the published model in transformers."""
        sd, cfg, _ = float_copy()
        for ident, ids in read_token_file(os.path.join(CALIBRATION, "gemma3.calibration.tokens.txt"))[:3]:
            ref = reference_logits(ids)
            got = floatmodel.forward(sd, cfg, ids)
            self.assertLess(float(np.abs(got - ref).max()), 0.005, ident)
            clear = clear_positions(ref)
            self.assertGreater(int(clear.sum()), len(ids) // 2)
            self.assertEqual(got.argmax(axis=-1)[clear].tolist(), ref.argmax(axis=-1)[clear].tolist(), ident)


class Window(unittest.TestCase):
    def test_the_window_on_a_sequence_longer_than_it(self):
        """600 tokens: from position 512 on, a local block no longer sees the first positions. The float
        copy with the window of the configuration stays close to transformers there; with a window one
        position shorter, one longer, or none, it does not, so the comparison tells them apart."""
        sd, cfg, _ = float_copy()
        ids = read_token_file(os.path.join(PROMPTS, "gemma3.long.tokens.txt"))[0][1][:LONGER]
        self.assertGreater(len(ids), cfg["window"])
        ref = reference_logits(ids)
        past = slice(cfg["window"], len(ids))            # positions whose window is cut

        def error(window):
            """The largest difference before either window cuts anything, and where the model's does."""
            before = slice(0, min(window, cfg["window"]))
            got = floatmodel.forward(sd, dict(cfg, window=window), ids)
            return float(np.abs(got[before] - ref[before]).max()), float(np.abs(got[past] - ref[past]).max()), got

        early, late, got = error(cfg["window"])
        self.assertLess(early, 0.005)
        self.assertLess(late, 0.005)
        clear = clear_positions(ref)
        self.assertEqual(got.argmax(axis=-1)[clear].tolist(), ref.argmax(axis=-1)[clear].tolist())
        for other in (cfg["window"] - 1, cfg["window"] + 1, len(ids)):
            early_other, late_other, _ = error(other)
            # Before any window is cut the three are the same model; where it is cut they are not.
            self.assertLess(early_other, 0.005, other)
            self.assertGreater(late_other, 20 * late, other)

    def test_the_integer_model_follows_the_window_too(self):
        """The integer model itself, the weights file that scripts/m10-setup.sh wrote, against transformers by
        top token on 768 tokens: past position 512 it agrees as it does before, and with the window taken out
        of its configuration it does not. Skipped where the weights file is not there. The counts go to
        standard error, one line that starts with WINDOW."""
        path = os.path.join(ROOT, "out", "gemma3-int.bin")
        if not os.path.exists(path):
            self.skipTest("out/gemma3-int.bin is not there; scripts/m10-setup.sh writes it")
        import sys

        from intgpt2 import arch

        _, cfg, arrays, model = arch.load(path)
        ids = read_token_file(os.path.join(PROMPTS, "gemma3.long.tokens.txt"))[0][1][:768]
        window = cfg["window"]
        self.assertGreater(len(ids), window)
        ref = reference_logits(ids).argmax(axis=-1)

        def tops(config):
            return np.asarray(type(model)(config, arrays).extend(ids, logits="all")).argmax(axis=-1)

        got = tops(cfg)
        no_window = tops(dict(cfg, window=cfg["n_ctx"]))
        before, past = slice(window // 2, window), slice(window, len(ids))
        same = lambda tokens, part: int((tokens[part] == ref[part]).sum())
        n_before, n_past = window - window // 2, len(ids) - window
        sys.stderr.write(f"WINDOW integer model against transformers, same top token: positions {window // 2} to "
                         f"{window - 1}: {same(got, before)} of {n_before}; positions {window} to {len(ids) - 1}: "
                         f"{same(got, past)} of {n_past}; the same positions with no window: "
                         f"{same(no_window, past)} of {n_past}\n")
        self.assertGreaterEqual(same(got, before), 0.85 * n_before)
        self.assertGreaterEqual(same(got, past), 0.85 * n_past)
        self.assertLess(same(no_window, past), 0.70 * n_past)


if __name__ == "__main__":
    unittest.main()
