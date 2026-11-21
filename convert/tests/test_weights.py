"""The weights file: layout, round trip, and the validity rules of SPEC-0003, section 5.3."""

import hashlib
import os
import struct
import tempfile
import unittest

import numpy as np

from common import FIXTURES, SYNTH
from intgpt2 import weights


class WeightsFile(unittest.TestCase):
    def setUp(self):
        with open(f"{FIXTURES}/synth-c.bin", "rb") as f:
            self.data = f.read()

    def test_round_trip_is_byte_exact(self):
        for name in SYNTH:
            path = f"{FIXTURES}/{name}.bin"
            cfg, arrays = weights.read(path)
            with tempfile.TemporaryDirectory() as tmp:
                weights.write(tmp + "/w.bin", cfg, arrays)
                with open(tmp + "/w.bin", "rb") as f1, open(path, "rb") as f2:
                    again, tracked = f1.read(), f2.read()
            self.assertEqual(again, tracked)
            self.assertEqual(len(tracked), weights.file_size(cfg))
            self.assertEqual(weights.commitment(path), hashlib.sha256(tracked).hexdigest())

    def test_layout(self):
        cfg, arrays = weights.parse(self.data)
        self.assertEqual(self.data[:8], b"INTGPT2\x00")
        fields = struct.unpack_from("<10I", self.data, 8)
        self.assertEqual(fields, (1, cfg["n_layer"], cfg["n_head"], cfg["n_embd"], cfg["n_ctx"], cfg["vocab"],
                                  cfg["d_mlp"], cfg["ln_eps"], cfg["n_exp"], cfg["n_gelu"]))
        self.assertEqual(self.data[48:64], bytes(16))
        # the first int32 array is the exp table, the last int8 matrix is the head
        self.assertEqual(struct.unpack_from("<i", self.data, 64)[0], 1 << 30)
        tail = np.frombuffer(self.data[-cfg["vocab"] * cfg["n_embd"]:], dtype="i1")
        self.assertTrue(np.array_equal(tail.reshape(cfg["vocab"], cfg["n_embd"]), arrays["head_w"]))

    def reject(self, data):
        with self.assertRaises(ValueError):
            weights.parse(bytes(data))

    def patch_u32(self, offset, value):
        data = bytearray(self.data)
        struct.pack_into("<I", data, offset, value)
        return data

    def test_rejects_invalid_files(self):
        self.reject(self.data[:-1])                       # wrong length
        self.reject(self.data + b"\x00")
        self.reject(b"INTGPT3\x00" + self.data[8:])       # magic
        self.reject(self.patch_u32(8, 2))                 # version
        self.reject(self.patch_u32(36, 0))                # ln_eps = 0
        self.reject(self.patch_u32(36, 1 << 31))          # ln_eps too large
        self.reject(self.patch_u32(20, 13))               # n_embd not a multiple of n_head (and wrong length)
        self.reject(self.patch_u32(52, 1))                # reserved bytes
        self.reject(self.patch_u32(64, (1 << 30) - 1))    # exp[0] must be 2^30
        self.reject(self.patch_u32(68, (1 << 30) + 1))    # exp entry above 2^30
        self.reject(self.patch_u32(68, 0xFFFFFFFF))       # negative exp entry

    def test_rejects_shifts_and_multipliers_out_of_range(self):
        cfg, arrays = weights.parse(self.data)
        for name, bad in (("h0.attn_k", 30), ("h1.mproj_k", 63), ("h0.score_k", 0), ("head_k", 30),
                          ("emb_k", 0), ("emb_k", 63), ("emb_m", 1 << 24), ("emb_c", -(1 << 24))):
            changed = dict(arrays)
            changed[name] = arrays[name].copy()
            changed[name][0] = bad
            with self.assertRaises(ValueError, msg=name):
                weights.check_arrays(cfg, changed)


if __name__ == "__main__":
    unittest.main()
