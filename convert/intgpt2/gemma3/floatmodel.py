"""Gemma 3 (text) in float64 NumPy, used only by the converter to look at the ranges of activations.

This is not the float reference of the fidelity report: that one is the published model run unchanged
in PyTorch (floatref.py). This copy exists so that the converter can observe the values it calibrates
with. It follows `transformers` 5.24.0, `models/gemma3/modeling_gemma3.py` (Gemma3TextModel,
Gemma3DecoderLayer, Gemma3Attention, Gemma3MLP, Gemma3RMSNorm, Gemma3RotaryEmbedding) and
`masking_utils.py` (the sliding window); convert/tests_download/test_gemma3.py holds it to that model in
PyTorch, on a sequence longer than the window as well.
"""

import json
import math
import struct

import numpy as np


def load_safetensors(path):
    """Reads a .safetensors file into a dict of float32 NumPy arrays. The format holds data only: eight
    bytes with the length of a JSON header, the header, then the tensors. bfloat16, which NumPy does
    not have, is widened to float32 exactly: a bfloat16 is the upper half of a float32."""
    with open(path, "rb") as f:
        (n,) = struct.unpack("<Q", f.read(8))
        header = json.loads(f.read(n))
        data = f.read()
    out = {}
    for name, info in header.items():
        if name == "__metadata__":
            continue
        lo, hi = info["data_offsets"]
        raw = data[lo:hi]
        if info["dtype"] == "BF16":
            arr = (np.frombuffer(raw, dtype="<u2").astype(np.uint32) << 16).view(np.float32)
        elif info["dtype"] == "F32":
            arr = np.frombuffer(raw, dtype="<f4")
        else:
            raise ValueError(f"{name}: dtype {info['dtype']} is not read here")
        out[name] = arr.reshape(info["shape"])
    return out


def config_from_files(hf, sd):
    """The configuration of the float model: the sizes from the shapes of the tensors, and what no
    tensor shows from the model's config.json (`hf`). Fails if the two disagree where both speak."""
    n_layer = 0
    while f"model.layers.{n_layer}.input_layernorm.weight" in sd:
        n_layer += 1
    vocab, d = sd["model.embed_tokens.weight"].shape
    dh = sd["model.layers.0.self_attn.q_norm.weight"].shape[0]
    cfg = {
        "n_layer": n_layer,
        "d": d,
        "vocab": vocab,
        "d_head": dh,
        "n_head": sd["model.layers.0.self_attn.q_proj.weight"].shape[0] // dh,
        "n_kv_head": sd["model.layers.0.self_attn.k_proj.weight"].shape[0] // dh,
        "d_mlp": sd["model.layers.0.mlp.gate_proj.weight"].shape[0],
    }
    said = {"n_layer": "num_hidden_layers", "d": "hidden_size", "vocab": "vocab_size", "d_head": "head_dim",
            "n_head": "num_attention_heads", "n_kv_head": "num_key_value_heads", "d_mlp": "intermediate_size"}
    for mine, theirs in said.items():
        if hf[theirs] != cfg[mine]:
            raise ValueError(f"config.json says {theirs} = {hf[theirs]}, the tensors say {cfg[mine]}")
    if hf["model_type"] != "gemma3_text" or hf["hidden_activation"] != "gelu_pytorch_tanh":
        raise ValueError("not a Gemma 3 text model with the tanh form of GELU")
    if hf["attn_logit_softcapping"] is not None or hf["final_logit_softcapping"] is not None:
        raise ValueError("this model caps its logits; the integer scheme has no such step")
    if hf["attention_bias"] or hf["use_bidirectional_attention"]:
        raise ValueError("attention biases or bidirectional attention: not this architecture")
    kinds = {"sliding_attention": True, "full_attention": False}
    cfg.update({
        "local": [kinds[t] for t in hf["layer_types"]],
        "window": hf["sliding_window"],
        "theta_local": hf["rope_local_base_freq"],
        "theta_global": hf["rope_theta"],
        "eps": hf["rms_norm_eps"],
        "query_scale": hf["query_pre_attn_scalar"] ** -0.5,
        "bos": hf["bos_token_id"],
    })
    if len(cfg["local"]) != n_layer:
        raise ValueError("config.json names another number of layer types than there are layers")
    return cfg


def gelu_tanh(x):
    """`gelu_pytorch_tanh`: 0.5 x (1 + tanh(sqrt(2 / pi) (x + 0.044715 x^3))), the form of GPT-2's."""
    return 0.5 * x * (1.0 + np.tanh(math.sqrt(2.0 / math.pi) * (x + 0.044715 * x ** 3)))


def rms_norm(x, w, eps):
    """Gemma3RMSNorm: x / sqrt(mean(x^2) + eps) * (1 + w)."""
    return x / np.sqrt((x * x).mean(axis=-1, keepdims=True) + eps) * (1.0 + w)


def rotary(positions, d_head, theta):
    """cos and sin of the rotary embedding, each (positions, d_head / 2): position times
    theta^(-2 i / d_head) for i = 0 .. d_head / 2 - 1."""
    inv = 1.0 / theta ** (np.arange(0, d_head, 2, dtype=np.float64) / d_head)
    ang = np.asarray(positions, dtype=np.float64)[:, None] * inv
    return np.cos(ang), np.sin(ang)


def rotate(x, cos, sin):
    """x: (..., positions, d_head). Entry i of the first half is paired with entry i of the second:
    (a, b) becomes (a cos - b sin, b cos + a sin)."""
    half = x.shape[-1] // 2
    a, b = x[..., :half], x[..., half:]
    return np.concatenate([a * cos - b * sin, b * cos + a * sin], axis=-1)


def forward(sd, cfg, tokens, observe=None):
    """Logits at every position, float64. `observe(name, layer, array)` is called on intermediate values."""
    d, dh, nh, nkv = cfg["d"], cfg["d_head"], cfg["n_head"], cfg["n_kv_head"]
    t = len(tokens)
    f64 = lambda a: a.astype(np.float64)
    obs = observe or (lambda *a: None)
    x = f64(sd["model.embed_tokens.weight"][tokens]) * math.sqrt(d)
    i, j = np.arange(t)[:, None], np.arange(t)[None, :]
    causal = j <= i
    local = causal & (j > i - cfg["window"])
    tables = {True: rotary(range(t), dh, cfg["theta_local"]), False: rotary(range(t), dh, cfg["theta_global"])}
    for l in range(cfg["n_layer"]):
        p = f"model.layers.{l}."
        w = lambda name: f64(sd[p + name + ".weight"])
        obs("resid", l, x)
        a = rms_norm(x, w("input_layernorm"), cfg["eps"])
        obs("norm1", l, a)
        q = (a @ w("self_attn.q_proj").T).reshape(t, nh, dh).transpose(1, 0, 2)
        k = (a @ w("self_attn.k_proj").T).reshape(t, nkv, dh).transpose(1, 0, 2)
        v = (a @ w("self_attn.v_proj").T).reshape(t, nkv, dh).transpose(1, 0, 2)
        obs("q_raw", l, q)
        obs("k_raw", l, k)
        q = rms_norm(q, w("self_attn.q_norm"), cfg["eps"])
        k = rms_norm(k, w("self_attn.k_norm"), cfg["eps"])
        obs("q_norm", l, q)
        obs("k_norm", l, k)
        cos, sin = tables[cfg["local"][l]]
        q, k = rotate(q, cos, sin), rotate(k, cos, sin)
        obs("q", l, q)
        obs("k", l, k)
        obs("v", l, v)
        rep = nh // nkv
        k, v = np.repeat(k, rep, axis=0), np.repeat(v, rep, axis=0)
        s = q @ k.transpose(0, 2, 1) * cfg["query_scale"]
        s = np.where(local if cfg["local"][l] else causal, s, -np.inf)
        obs("score", l, s)
        s = s - s.max(axis=-1, keepdims=True)
        pr = np.exp(s)
        pr = pr / pr.sum(axis=-1, keepdims=True)
        o = (pr @ v).transpose(1, 0, 2).reshape(t, nh * dh)
        obs("mix", l, o)
        o = o @ w("self_attn.o_proj").T
        obs("attn_out", l, o)
        o = rms_norm(o, w("post_attention_layernorm"), cfg["eps"])
        obs("attn_normed", l, o)
        x = x + o
        obs("resid_mid", l, x)
        a = rms_norm(x, w("pre_feedforward_layernorm"), cfg["eps"])
        obs("norm2", l, a)
        gate = a @ w("mlp.gate_proj").T
        up = a @ w("mlp.up_proj").T
        obs("gate", l, gate)
        obs("up", l, up)
        hid = gelu_tanh(gate) * up
        obs("hidden", l, hid)
        m = hid @ w("mlp.down_proj").T
        obs("mlp_out", l, m)
        m = rms_norm(m, w("post_feedforward_layernorm"), cfg["eps"])
        obs("mlp_normed", l, m)
        x = x + m
    obs("resid", cfg["n_layer"], x)
    a = rms_norm(x, f64(sd["model.norm.weight"]), cfg["eps"])
    obs("normf", 0, a)
    return a @ f64(sd["model.embed_tokens.weight"]).T
