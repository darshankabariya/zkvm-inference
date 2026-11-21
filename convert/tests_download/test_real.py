"""Tests that need the GPT-2 download (attachments/raw/gpt2, made by scripts/m1-setup.sh).

Run from the repository root:  convert/.venv/bin/python -I -m unittest discover -s convert/tests_download
"""

import json
import os
import unittest

os.environ.setdefault("HF_HUB_OFFLINE", "1")
os.environ.setdefault("TRANSFORMERS_OFFLINE", "1")
os.environ.setdefault("HF_HUB_DISABLE_TELEMETRY", "1")

import numpy as np

from intgpt2 import floatmodel
from intgpt2.tokens import encode_texts, read_token_file

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
GPT2 = os.path.join(ROOT, "attachments", "raw", "gpt2")
PROMPTS = os.path.join(ROOT, "tests", "prompts")
CALIBRATION = os.path.join(ROOT, "convert", "calibration")


class PromptSet(unittest.TestCase):
    def test_tracked_token_ids_are_what_the_tokenizer_gives(self):
        for folder, name in ((PROMPTS, "prompts"), (CALIBRATION, "calibration")):
            tracked = read_token_file(os.path.join(folder, name + ".tokens.txt"))
            fresh = encode_texts(os.path.join(GPT2, "tokenizer.json"), os.path.join(folder, name + ".json"))
            self.assertEqual(tracked, fresh, name)

    def test_twenty_prompts_of_at_least_32_tokens(self):
        prompts = read_token_file(os.path.join(PROMPTS, "prompts.tokens.txt"))
        self.assertEqual(len(prompts), 20)
        self.assertGreaterEqual(min(len(ids) for _, ids in prompts), 32)
        self.assertEqual(len({tuple(ids) for _, ids in prompts}), 20)

    def test_calibration_text_is_not_a_prompt(self):
        with open(os.path.join(PROMPTS, "prompts.json"), encoding="utf-8") as f:
            prompts = [p["text"] for p in json.load(f)]
        with open(os.path.join(CALIBRATION, "calibration.json"), encoding="utf-8") as f:
            calibration = [c["text"] for c in json.load(f)]
        for c in calibration:
            for p in prompts:
                self.assertNotIn(c[:40], p)
                self.assertNotIn(p[:40], c)

    def test_long_sequence_is_the_prompts_one_after_the_other(self):
        ids = [t for _, seq in read_token_file(os.path.join(PROMPTS, "prompts.tokens.txt")) for t in seq][:1024]
        self.assertEqual(read_token_file(os.path.join(PROMPTS, "long.tokens.txt")), [("long1024", ids)])


class FloatCopy(unittest.TestCase):
    def test_numpy_copy_of_gpt2_is_close_to_pytorch(self):
        """The float64 copy the converter calibrates with, against the published model in PyTorch."""
        import torch
        import transformers
        from transformers import GPT2LMHeadModel

        transformers.utils.logging.set_verbosity_error()
        transformers.utils.logging.disable_progress_bar()
        model = GPT2LMHeadModel.from_pretrained(GPT2, local_files_only=True, use_safetensors=True).eval()
        sd = floatmodel.load_safetensors(os.path.join(GPT2, "model.safetensors"))
        with open(os.path.join(GPT2, "config.json"), encoding="utf-8") as f:
            n_head = json.load(f)["n_head"]
        for _, ids in read_token_file(os.path.join(CALIBRATION, "calibration.tokens.txt"))[:3]:
            with torch.no_grad():
                ref = model(torch.tensor([ids])).logits[0].numpy().astype(np.float64)
            got = floatmodel.forward(sd, ids, n_head)
            self.assertLess(float(np.abs(got - ref).max()), 0.02)
            # Same top token wherever the reference is not within 0.1 of a tie (float32 against
            # float64 may break a near-tie either way).
            ordered = np.sort(ref, axis=-1)
            clear = (ordered[:, -1] - ordered[:, -2]) > 0.1
            self.assertGreater(int(clear.sum()), len(ids) // 2)
            self.assertEqual(got.argmax(axis=-1)[clear].tolist(), ref.argmax(axis=-1)[clear].tolist())

if __name__ == "__main__":
    unittest.main()
