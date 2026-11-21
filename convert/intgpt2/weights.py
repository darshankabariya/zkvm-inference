"""The integer weights file of SPEC-0003, section 5: layout, reading, writing, validity checks.

The file is the model. Its SHA-256 is the model commitment (commitment(), the only place on the Python
side where the commitment is computed). Everything a forward pass needs beyond the constants of the
scheme is in the file: configuration, tables, multipliers, shifts, biases and the int8 matrices.
"""

import hashlib
import struct

import numpy as np

MAGIC = b"INTGPT2\x00"
VERSION = 1
HEADER_BYTES = 64
SEMANTICS_ID = "intgpt2-v1"

# Header fields after the magic, each a little-endian u32, in this order.
HEADER_FIELDS = ("version", "n_layer", "n_head", "n_embd", "n_ctx", "vocab", "d_mlp",
                 "ln_eps", "n_exp", "n_gelu")


def layer_i32_fields(cfg):
    """Names and lengths of the int32 arrays of one block, in file order."""
    d, f, h = cfg["n_embd"], cfg["d_mlp"], cfg["n_head"]
    return (
        ("ln1_g", d), ("ln1_b", d),
        ("attn_k", 1), ("attn_m", 3 * d), ("attn_b", 3 * d),
        ("score_m", h), ("score_k", h),
        ("proj_k", 1), ("proj_m", d), ("proj_b", d),
        ("ln2_g", d), ("ln2_b", d),
        ("fc_k", 1), ("fc_m", f), ("fc_b", f),
        ("mproj_k", 1), ("mproj_m", d), ("mproj_b", d),
    )


def layer_i8_fields(cfg):
    """Names and shapes (rows, columns) of the int8 matrices of one block, in file order."""
    d, f = cfg["n_embd"], cfg["d_mlp"]
    return (("attn_w", (3 * d, d)), ("proj_w", (d, d)), ("fc_w", (f, d)), ("mproj_w", (d, f)))


def i32_layout(cfg):
    """Every int32 array of the file in order: (name, shape)."""
    d, v = cfg["n_embd"], cfg["vocab"]
    out = [("exp", (cfg["n_exp"],)), ("gelu", (cfg["n_gelu"],)), ("wpe", (cfg["n_ctx"], d))]
    for l in range(cfg["n_layer"]):
        out += [(f"h{l}.{name}", (n,)) for name, n in layer_i32_fields(cfg)]
    out += [("lnf_g", (d,)), ("lnf_b", (d,)), ("head_k", (1,)), ("head_m", (v,)),
            ("emb_k", (1,)), ("emb_m", (v,)), ("emb_c", (d,))]
    return out


def i8_layout(cfg):
    out = []
    for l in range(cfg["n_layer"]):
        out += [(f"h{l}.{name}", shape) for name, shape in layer_i8_fields(cfg)]
    out.append(("head_w", (cfg["vocab"], cfg["n_embd"])))
    return out


def file_size(cfg):
    n32 = sum(int(np.prod(s)) for _, s in i32_layout(cfg))
    n8 = sum(int(np.prod(s)) for _, s in i8_layout(cfg))
    return HEADER_BYTES + 4 * n32 + n8


def check_config(cfg):
    """The validity rules of SPEC-0003, section 5.3, on the header."""
    def need(cond, what):
        if not cond:
            raise ValueError("invalid weights file: " + what)

    need(cfg["version"] == VERSION, "version")
    need(1 <= cfg["n_layer"] <= 64, "n_layer")
    need(1 <= cfg["n_head"] <= 64, "n_head")
    need(1 <= cfg["n_embd"] <= 4096 and cfg["n_embd"] % cfg["n_head"] == 0, "n_embd")
    need(1 <= cfg["n_ctx"] <= 65536, "n_ctx")
    need(1 <= cfg["vocab"] <= 1 << 24, "vocab")
    need(1 <= cfg["d_mlp"] <= 16384, "d_mlp")
    need(1 <= cfg["ln_eps"] < 1 << 31, "ln_eps")
    need(1 <= cfg["n_exp"] <= 1 << 20, "n_exp")
    need(2 <= cfg["n_gelu"] <= 1 << 20 and cfg["n_gelu"] % 2 == 0, "n_gelu")


def check_arrays(cfg, a):
    """The validity rules of SPEC-0003, section 5.3, on the body."""
    def need(cond, what):
        if not cond:
            raise ValueError("invalid weights file: " + what)

    exp = a["exp"]
    need(int(exp[0]) == 1 << 30 and int(exp.min()) >= 0 and int(exp.max()) <= 1 << 30, "exp table")
    for l in range(cfg["n_layer"]):
        for name in ("attn_k", "proj_k", "fc_k", "mproj_k"):
            need(31 <= int(a[f"h{l}.{name}"][0]) <= 62, f"h{l}.{name}")
        sk = a[f"h{l}.score_k"]
        need(int(sk.min()) >= 1 and int(sk.max()) <= 62, f"h{l}.score_k")
    need(31 <= int(a["head_k"][0]) <= 62, "head_k")
    need(1 <= int(a["emb_k"][0]) <= 62, "emb_k")
    for name in ("emb_m", "emb_c"):
        need(int(np.abs(a[name]).max()) < 1 << 24, name)


def write(path, cfg, arrays):
    """Writes the file. `arrays` maps every name of i32_layout and i8_layout to an integer array."""
    cfg = dict(cfg, version=VERSION)
    check_config(cfg)
    check_arrays(cfg, arrays)
    with open(path, "wb") as f:
        head = MAGIC + struct.pack("<10I", *(cfg[k] for k in HEADER_FIELDS))
        f.write(head + bytes(HEADER_BYTES - len(head)))
        for name, shape in i32_layout(cfg):
            arr = np.asarray(arrays[name])
            if arr.shape != tuple(shape):
                raise ValueError(f"{name}: shape {arr.shape}, expected {shape}")
            if arr.min() < -(1 << 31) or arr.max() > (1 << 31) - 1:
                raise ValueError(f"{name}: does not fit int32")
            f.write(arr.astype("<i4").tobytes())
        for name, shape in i8_layout(cfg):
            arr = np.asarray(arrays[name])
            if arr.shape != tuple(shape):
                raise ValueError(f"{name}: shape {arr.shape}, expected {shape}")
            if arr.min() < -128 or arr.max() > 127:
                raise ValueError(f"{name}: does not fit int8")
            f.write(arr.astype("i1").tobytes())


def read(path):
    """Returns (cfg, arrays). The int32 arrays come back as int64, the int8 matrices as int8."""
    with open(path, "rb") as f:
        data = f.read()
    return parse(data)


def parse(data):
    if len(data) < HEADER_BYTES or data[:8] != MAGIC:
        raise ValueError("invalid weights file: magic")
    cfg = dict(zip(HEADER_FIELDS, struct.unpack_from("<10I", data, 8)))
    if any(data[8 + 4 * len(HEADER_FIELDS):HEADER_BYTES]):
        raise ValueError("invalid weights file: reserved header bytes are not zero")
    check_config(cfg)
    if len(data) != file_size(cfg):
        raise ValueError(f"invalid weights file: length {len(data)}, expected {file_size(cfg)}")
    arrays = {}
    off = HEADER_BYTES
    for name, shape in i32_layout(cfg):
        n = int(np.prod(shape))
        arrays[name] = np.frombuffer(data, dtype="<i4", count=n, offset=off).reshape(shape).astype(np.int64)
        off += 4 * n
    for name, shape in i8_layout(cfg):
        n = int(np.prod(shape))
        arrays[name] = np.frombuffer(data, dtype="i1", count=n, offset=off).reshape(shape)
        off += n
    check_arrays(cfg, arrays)
    return cfg, arrays


def commitment(path):
    """The model commitment: SHA-256 of the weights file (SPEC-0003, section 6). Hex string."""
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()
