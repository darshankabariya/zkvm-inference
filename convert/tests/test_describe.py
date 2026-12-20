"""The models' descriptions (milestone M28, descriptions/README.md): convert/intgpt2/describe.py writes each tracked
file byte for byte from the fields of its config.json, and refuses what it does not describe; convert/intgpt2/scale.py
writes a made-up file of GPT-2's decoder whose description is in the same form.

The configurations below hold only the fields the descriptions are made from, with the values each tracked file
states; they are not copies of any config.json, whose source and commit each description's comments give.
"""

import os
import tempfile
import unittest

from common import ROOT
from intgpt2 import describe, scale, weights

DESCRIPTIONS = os.path.join(ROOT, "descriptions")

GEMMA_LAYERS = ["full_attention" if (i + 1) % 6 == 0 else "sliding_attention" for i in range(18)]
LLAMA3_ROPE = {"rope_type": "llama3", "low_freq_factor": 1.0, "high_freq_factor": 4.0,
               "original_max_position_embeddings": 8192}

CONFIGS = {
    "gpt2-124m": {
        "model_type": "gpt2", "n_layer": 12, "n_embd": 768, "n_head": 12, "n_inner": None, "vocab_size": 50257,
        "n_positions": 1024, "layer_norm_epsilon": 1e-05, "activation_function": "gelu_new",
    },
    "gemma-3-270m": {
        "model_type": "gemma3_text", "num_hidden_layers": 18, "hidden_size": 640, "num_attention_heads": 4,
        "num_key_value_heads": 1, "head_dim": 256, "intermediate_size": 2048, "vocab_size": 262144,
        "max_position_embeddings": 32768, "rope_theta": 1000000.0, "rope_local_base_freq": 10000.0,
        "rope_scaling": None, "layer_types": GEMMA_LAYERS, "sliding_window": 512, "attn_logit_softcapping": None,
        "final_logit_softcapping": None, "hidden_activation": "gelu_pytorch_tanh", "rms_norm_eps": 1e-06,
        "attention_bias": False,
    },
    "llama-3.2-1b": {
        "model_type": "llama", "num_hidden_layers": 16, "hidden_size": 2048, "num_attention_heads": 32,
        "num_key_value_heads": 8, "head_dim": 64, "intermediate_size": 8192, "vocab_size": 128256,
        "max_position_embeddings": 131072, "rope_theta": 500000.0, "rope_scaling": dict(LLAMA3_ROPE, factor=32.0),
        "hidden_act": "silu", "rms_norm_eps": 1e-05, "attention_bias": False, "mlp_bias": False,
        "tie_word_embeddings": True,
    },
    "llama-3.1-8b": {
        "model_type": "llama", "num_hidden_layers": 32, "hidden_size": 4096, "num_attention_heads": 32,
        "num_key_value_heads": 8, "head_dim": 128, "intermediate_size": 14336, "vocab_size": 128256,
        "max_position_embeddings": 131072, "rope_theta": 500000.0, "rope_scaling": dict(LLAMA3_ROPE, factor=8.0),
        "hidden_act": "silu", "rms_norm_eps": 1e-05, "attention_bias": False, "mlp_bias": False,
        "tie_word_embeddings": False,
    },
}
# Llama 3.1 8B Instruct (milestone M44): the same fields as Llama 3.1 8B, from the configuration of the copy that the
# inference-proofs benchmark pins; only the model's name differs in its description.
CONFIGS["llama-3.1-8b-instruct"] = dict(CONFIGS["llama-3.1-8b"])


def tracked(name):
    with open(os.path.join(DESCRIPTIONS, name + ".txt"), "rb") as f:
        return f.read()


def source(text):
    """Where the tracked description says its config.json was read: its third comment line."""
    line = text.decode("ascii").split("\n")[2]
    return line[len("# "):-len(";")]


class Descriptions(unittest.TestCase):
    def test_each_tracked_description_is_the_writers_byte_for_byte(self):
        for name, c in CONFIGS.items():
            text = tracked(name)
            self.assertEqual(describe.describe(c, name, source(text)).encode("ascii"), text, name)

    def test_every_field_once_in_the_order_of_format_1(self):
        keys = [k for k, _ in describe.fields(CONFIGS["gpt2-124m"])]
        self.assertEqual(len(keys), 26)
        for name in CONFIGS:
            lines = [ln for ln in tracked(name).decode("ascii").split("\n") if ln and not ln.startswith("#")]
            self.assertEqual([ln.split(" ")[0] for ln in lines], keys, name)

    def test_what_it_does_not_describe_is_refused(self):
        for change in ({"model_type": "mistral"}, {"model_type": None}):
            with self.assertRaises(ValueError):
                describe.fields(dict(CONFIGS["llama-3.2-1b"], **change))
        with self.assertRaises(ValueError):
            describe.fields(dict(CONFIGS["llama-3.2-1b"], rope_scaling={"rope_type": "yarn", "factor": 4.0}))
        with self.assertRaises(ValueError):
            describe.fields(dict(CONFIGS["gemma-3-270m"], rope_scaling={"rope_type": "linear", "factor": 8.0}))

    def test_the_notices_are_written(self):
        self.assertIn(b"Gemma Terms of Use (https://ai.google.dev/gemma/terms)", tracked("gemma-3-270m"))
        for name in ("llama-3.2-1b", "llama-3.1-8b", "llama-3.1-8b-instruct"):
            self.assertIn(b"Llama Community License Agreement", tracked(name))
        for name in CONFIGS:
            self.assertIn(b"This file holds no weights." if name != "gpt2-124m" else b"SPEC-0003", tracked(name))


class Scale(unittest.TestCase):
    def test_a_made_up_file_is_valid_and_its_description_is_gpt2s_form(self):
        cfg = scale.config(2, 64, 4, 256)
        with tempfile.TemporaryDirectory() as tmp:
            n = scale.write(tmp + "/s.bin", cfg)
            self.assertEqual(n, weights.file_size(cfg))
            back, arrays = weights.read(tmp + "/s.bin")
            weights.check_arrays(back, arrays)
            self.assertEqual({k: back[k] for k in weights.HEADER_FIELDS}, {k: cfg[k] for k in weights.HEADER_FIELDS})
        lines = scale.description("s", cfg).split("\n")
        gpt2 = [ln for ln in tracked("gpt2-124m").decode("ascii").split("\n") if ln and not ln.startswith("#")]
        mine = [ln for ln in lines if ln and not ln.startswith("#")]
        self.assertEqual([ln.split(" ")[0] for ln in mine], [ln.split(" ")[0] for ln in gpt2])
        differ = {a.split(" ")[0] for a, b in zip(mine, gpt2) if a != b}
        self.assertEqual(differ, {"model", "layers", "width", "heads", "kv-heads", "head-size", "mlp-width"})


if __name__ == "__main__":
    unittest.main()
