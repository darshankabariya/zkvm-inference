"""Llama 3 (text) in float64 NumPy, used by the converter to look at the ranges of activations.

This is not the float reference of the fidelity report: that one is the published model run unchanged in PyTorch
(floatref.py). This copy exists so that the converter can observe the values it calibrates with. It follows
`transformers` 5.24.0, `models/llama/modeling_llama.py` (LlamaModel, LlamaDecoderLayer, LlamaAttention, LlamaMLP,
LlamaRMSNorm, LlamaRotaryEmbedding) and `modeling_rope_utils.py` (`_compute_llama3_parameters`).

The weights are read through a mapping of the safetensors files (`StateDict`): a tensor is widened from bfloat16
when it is asked for, and the forward pass asks for one block's tensors at a time, so that a model larger than the
memory, as Llama 3.1 8B is in float64, is run block by block from the mapped files.
"""

import json
import math
import os

import numpy as np


class StateDict:
    """The tensors of one or more .safetensors files, mapped. The format holds data only: eight bytes with the
    length of a JSON header, the header, then the tensors. bfloat16, which NumPy does not have, is widened to
    float32 exactly: a bfloat16 is the upper half of a float32."""

    def __init__(self, paths):
        self.where = {}
        for path in paths:
            raw = np.memmap(path, dtype=np.uint8, mode="r")
            n = int(raw[:8].view("<u8")[0])
            header = json.loads(bytes(raw[8:8 + n]))
            base = 8 + n
            for name, info in header.items():
                if name == "__metadata__":
                    continue
                if name in self.where:
                    raise ValueError(f"{name}: in two files")
                lo, hi = info["data_offsets"]
                self.where[name] = (raw, base + lo, base + hi, info["dtype"], tuple(info["shape"]))

    def __contains__(self, name):
        return name in self.where

    def shape(self, name):
        return self.where[name][4]

    def raw(self, name):
        """The stored values, as float32 (bfloat16 widened), without a copy beyond the widening."""
        raw, lo, hi, dtype, shape = self.where[name]
        data = raw[lo:hi]
        if dtype == "BF16":
            return (data.view("<u2").astype(np.uint32) << 16).view(np.float32).reshape(shape)
        if dtype == "F32":
            return data.view("<f4").reshape(shape)
        raise ValueError(f"{name}: dtype {dtype} is not read here")

    def rows(self, name, index):
        """Some rows of a matrix, as float32: the embedding's rows of the tokens, without widening the matrix."""
        raw, lo, hi, dtype, shape = self.where[name]
        width = int(np.prod(shape[1:]))
        size = {"BF16": 2, "F32": 4}[dtype]
        out = []
        for i in np.asarray(index).ravel():
            a = lo + int(i) * width * size
            out.append(raw[a:a + width * size])
        data = np.stack(out)
        if dtype == "BF16":
            return (data.view("<u2").astype(np.uint32) << 16).view(np.float32).reshape((-1,) + tuple(shape[1:]))
        return data.view("<f4").reshape((-1,) + tuple(shape[1:]))

    def __getitem__(self, name):
        return self.raw(name)


class InMemory(dict):
    """Tensors held in memory under their names (the synthetic models of synth.py), read as StateDict reads."""

    def shape(self, name):
        return tuple(self[name].shape)

    def rows(self, name, index):
        return np.asarray(self[name], dtype=np.float32)[np.asarray(index)]


def load(paths):
    """A StateDict of the model's files: one .safetensors file, or several (the shards an index names)."""
    if isinstance(paths, str):
        paths = [paths]
    out = []
    for p in paths:
        if p.endswith(".index.json"):
            with open(p, encoding="utf-8") as f:
                shards = sorted(set(json.load(f)["weight_map"].values()))
            out += [os.path.join(os.path.dirname(p), s) for s in shards]
        else:
            out.append(p)
    return StateDict(out)


def config_from_files(hf, sd):
    """The configuration of the float model: the sizes from the shapes of the tensors, and what no tensor shows
    from the model's config.json (`hf`). Fails if the two disagree where both speak, or if the model is not one of
    this architecture."""
    n_layer = 0
    while f"model.layers.{n_layer}.input_layernorm.weight" in sd:
        n_layer += 1
    vocab, d = sd.shape("model.embed_tokens.weight")
    n_head = hf["num_attention_heads"]
    q_rows = sd.shape("model.layers.0.self_attn.q_proj.weight")[0]
    if q_rows % n_head:
        raise ValueError("the queries' rows are not a multiple of the heads")
    dh = q_rows // n_head
    cfg = {
        "n_layer": n_layer, "d": d, "vocab": vocab, "d_head": dh, "n_head": n_head,
        "n_kv_head": sd.shape("model.layers.0.self_attn.k_proj.weight")[0] // dh,
        "d_mlp": sd.shape("model.layers.0.mlp.gate_proj.weight")[0],
    }
    said = {"n_layer": "num_hidden_layers", "d": "hidden_size", "vocab": "vocab_size",
            "n_kv_head": "num_key_value_heads", "d_mlp": "intermediate_size"}
    for mine, theirs in said.items():
        if hf[theirs] != cfg[mine]:
            raise ValueError(f"config.json says {theirs} = {hf[theirs]}, the tensors say {cfg[mine]}")
    if hf.get("head_dim", dh) != dh:
        raise ValueError(f"config.json says head_dim = {hf['head_dim']}, the tensors say {dh}")
    if hf["model_type"] != "llama" or hf["hidden_act"] != "silu":
        raise ValueError("not a Llama model with SiLU")
    if hf.get("attention_bias") or hf.get("mlp_bias"):
        raise ValueError("biases: not this architecture")
    rope = hf.get("rope_scaling")
    if rope is None or rope.get("rope_type") != "llama3":
        raise ValueError("not Llama 3's rule for the rotation")
    tied = bool(hf.get("tie_word_embeddings", False))
    if tied == ("lm_head.weight" in sd):
        raise ValueError("config.json and the tensors disagree on whether the head is tied")
    cfg.update({
        "theta": hf["rope_theta"],
        "rule": {k: rope[k] for k in ("factor", "low_freq_factor", "high_freq_factor",
                                      "original_max_position_embeddings")},
        "eps": hf["rms_norm_eps"],
        "tied": tied,
        "bos": hf["bos_token_id"],
    })
    return cfg


def silu(x):
    return x / (1.0 + np.exp(-x))


def rms_norm(x, w, eps):
    """LlamaRMSNorm: x / sqrt(mean(x^2) + eps) * w."""
    return x / np.sqrt((x * x).mean(axis=-1, keepdims=True) + eps) * w


def frequencies(d_head, theta, rule):
    """The angle per position of each pair, by Llama 3's rule, in float64."""
    f = 1.0 / theta ** (np.arange(0, d_head, 2, dtype=np.float64) / d_head)
    n = float(rule["original_max_position_embeddings"])
    low, high, factor = float(rule["low_freq_factor"]), float(rule["high_freq_factor"]), float(rule["factor"])
    wavelen = 2.0 * math.pi / f
    out = np.where(wavelen > n / low, f / factor, f)
    u = (n / wavelen - low) / (high - low)
    medium = ~(wavelen < n / high) & ~(wavelen > n / low)
    return np.where(medium, (1.0 - u) * f / factor + u * f, out)


def rotary(positions, d_head, theta, rule):
    ang = np.asarray(positions, dtype=np.float64)[:, None] * frequencies(d_head, theta, rule)
    return np.cos(ang), np.sin(ang)


def rotate(x, cos, sin):
    """x: (..., positions, d_head). Entry i of the first half is paired with entry i of the second:
    (a, b) becomes (a cos - b sin, b cos + a sin)."""
    half = x.shape[-1] // 2
    a, b = x[..., :half], x[..., half:]
    return np.concatenate([a * cos - b * sin, b * cos + a * sin], axis=-1)


def forward(sd, cfg, tokens, observe=None, logits=True):
    """Logits at every position, float64, or None with `logits=False`. `observe(name, layer, array)` is called
    on intermediate values."""
    d, dh, nh, nkv = cfg["d"], cfg["d_head"], cfg["n_head"], cfg["n_kv_head"]
    t = len(tokens)
    f64 = lambda a: np.asarray(a, dtype=np.float64)
    obs = observe or (lambda *a: None)
    x = f64(sd.rows("model.embed_tokens.weight", tokens))
    causal = np.arange(t)[None, :] <= np.arange(t)[:, None]
    cos, sin = rotary(range(t), dh, cfg["theta"], cfg["rule"])
    scale = dh ** -0.5
    for l in range(cfg["n_layer"]):
        p = f"model.layers.{l}."
        w = lambda name: f64(sd[p + name + ".weight"])
        obs("resid", l, x)
        a = rms_norm(x, w("input_layernorm"), cfg["eps"])
        q = (a @ w("self_attn.q_proj").T).reshape(t, nh, dh).transpose(1, 0, 2)
        k = (a @ w("self_attn.k_proj").T).reshape(t, nkv, dh).transpose(1, 0, 2)
        v = (a @ w("self_attn.v_proj").T).reshape(t, nkv, dh).transpose(1, 0, 2)
        obs("q_raw", l, q)
        obs("k_raw", l, k)
        q, k = rotate(q, cos, sin), rotate(k, cos, sin)
        obs("q", l, q)
        obs("k", l, k)
        obs("v", l, v)
        rep = nh // nkv
        k, v = np.repeat(k, rep, axis=0), np.repeat(v, rep, axis=0)
        s = np.where(causal, q @ k.transpose(0, 2, 1) * scale, -np.inf)
        obs("score", l, s)
        s = s - s.max(axis=-1, keepdims=True)
        pr = np.exp(s)
        pr = pr / pr.sum(axis=-1, keepdims=True)
        o = (pr @ v).transpose(1, 0, 2).reshape(t, nh * dh)
        obs("mix", l, o)
        o = o @ w("self_attn.o_proj").T
        obs("attn_out", l, o)
        x = x + o
        obs("resid_mid", l, x)
        a = rms_norm(x, w("post_attention_layernorm"), cfg["eps"])
        gate = a @ w("mlp.gate_proj").T
        up = a @ w("mlp.up_proj").T
        obs("gate", l, gate)
        obs("up", l, up)
        hid = silu(gate) * up
        obs("hidden", l, hid)
        m = hid @ w("mlp.down_proj").T
        obs("mlp_out", l, m)
        x = x + m
    obs("resid", cfg["n_layer"], x)
    if not logits:
        return None
    a = rms_norm(x, f64(sd["model.norm.weight"]), cfg["eps"])
    obs("normf", 0, a)
    head = "model.embed_tokens.weight" if cfg["tied"] else "lm_head.weight"
    return a @ f64(sd[head]).T
