"""GPT-2 in float64 NumPy, used only by the converter to look at the ranges of activations.

This is not the float reference of the fidelity report: that one is the published model run unchanged
in PyTorch (floatref.py). This copy exists so that the converter can observe the values it needs for
calibration (the largest query, key and value entries) without PyTorch hooks.
convert/tests_download/test_real.py checks it against the PyTorch reference.
"""

import math

import numpy as np


def load_safetensors(path):
    """Reads a .safetensors file into a dict of NumPy arrays. The format holds data only."""
    from safetensors.numpy import load_file

    return load_file(path)


def config_from_tensors(sd):
    n_layer = 0
    while f"h.{n_layer}.ln_1.weight" in sd:
        n_layer += 1
    vocab, d = sd["wte.weight"].shape
    return {
        "n_layer": n_layer,
        "n_embd": d,
        "n_ctx": sd["wpe.weight"].shape[0],
        "vocab": vocab,
        "d_mlp": sd["h.0.mlp.c_fc.weight"].shape[1],
    }


def gelu_new(x):
    """The activation of GPT-2 ("gelu_new" in its configuration): the tanh form."""
    return 0.5 * x * (1.0 + np.tanh(math.sqrt(2.0 / math.pi) * (x + 0.044715 * x ** 3)))


def layer_norm(x, g, b, eps):
    mu = x.mean(axis=-1, keepdims=True)
    var = ((x - mu) ** 2).mean(axis=-1, keepdims=True)
    return (x - mu) / np.sqrt(var + eps) * g + b


def forward(sd, tokens, n_head, eps=1e-5, observe=None):
    """Logits at every position, float64. `observe(name, layer, array)` is called on intermediate values."""
    cfg = config_from_tensors(sd)
    d = cfg["n_embd"]
    dh = d // n_head
    t = len(tokens)
    f64 = lambda a: a.astype(np.float64)
    x = f64(sd["wte.weight"][tokens]) + f64(sd["wpe.weight"][:t])
    mask = np.tril(np.ones((t, t), dtype=bool))
    obs = observe or (lambda *a: None)
    for l in range(cfg["n_layer"]):
        p = f"h.{l}."
        obs("resid", l, x)
        a = layer_norm(x, f64(sd[p + "ln_1.weight"]), f64(sd[p + "ln_1.bias"]), eps)
        obs("ln1", l, a)
        qkv = a @ f64(sd[p + "attn.c_attn.weight"]) + f64(sd[p + "attn.c_attn.bias"])
        q, k, v = (qkv[:, i * d:(i + 1) * d].reshape(t, n_head, dh).transpose(1, 0, 2) for i in range(3))
        obs("q", l, q)
        obs("k", l, k)
        obs("v", l, v)
        s = q @ k.transpose(0, 2, 1) / math.sqrt(dh)
        s = np.where(mask, s, -np.inf)
        obs("score", l, s)
        s = s - s.max(axis=-1, keepdims=True)
        pr = np.exp(s)
        pr = pr / pr.sum(axis=-1, keepdims=True)
        o = (pr @ v).transpose(1, 0, 2).reshape(t, d)
        obs("mix", l, o)
        x = x + o @ f64(sd[p + "attn.c_proj.weight"]) + f64(sd[p + "attn.c_proj.bias"])
        a = layer_norm(x, f64(sd[p + "ln_2.weight"]), f64(sd[p + "ln_2.bias"]), eps)
        obs("ln2", l, a)
        hpre = a @ f64(sd[p + "mlp.c_fc.weight"]) + f64(sd[p + "mlp.c_fc.bias"])
        obs("gelu_in", l, hpre)
        hid = gelu_new(hpre)
        obs("gelu_out", l, hid)
        x = x + hid @ f64(sd[p + "mlp.c_proj.weight"]) + f64(sd[p + "mlp.c_proj.bias"])
    obs("resid", cfg["n_layer"], x)
    a = layer_norm(x, f64(sd["ln_f.weight"]), f64(sd["ln_f.bias"]), eps)
    obs("lnf", 0, a)
    return a @ f64(sd["wte.weight"]).T
