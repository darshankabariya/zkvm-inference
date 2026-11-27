"""The integer weights file of SPEC-0004, section 5: layout, reading, writing, validity checks.

The file is the model, as for SPEC-0003 (the module `weights` one folder up), and its SHA-256 is the model
commitment: `commitment` is imported from there, so that the Python side still computes it in one place.
"""

import struct

import numpy as np

from ..weights import commitment  # noqa: F401  (the one place that computes it)

MAGIC = b"INTGEM3\x00"
VERSION = 1
HEADER_BYTES = 64
SEMANTICS_ID = "intgemma3-v1"

# Header fields after the magic, each a little-endian u32, in this order.
HEADER_FIELDS = ("version", "n_layer", "n_head", "n_kv_head", "d_head", "n_embd", "n_ctx", "vocab", "d_mlp",
                 "window", "n_exp", "n_gelu")

ROT_MAX = 1 << 20                # the rotation tables are in units of 2^-20


def sizes(cfg):
    """(d, d_head, H, G, F, d_att, R1): the sizes of section 3."""
    d, dh, h, g, f = cfg["n_embd"], cfg["d_head"], cfg["n_head"], cfg["n_kv_head"], cfg["d_mlp"]
    return d, dh, h, g, f, h * dh, (h + 2 * g) * dh


def layer_i32_fields(cfg):
    """Names and lengths of the int32 arrays of one block, in file order."""
    d, dh, h, g, f, _, r1 = sizes(cfg)
    return (
        ("local", 1),
        ("n1_eps", 1), ("n1_g", d),
        ("attn_k", 1), ("attn_m", r1),
        ("qn_eps", 1), ("qn_g", dh), ("q_shift", h),
        ("kn_eps", 1), ("kn_g", dh), ("k_shift", g),
        ("score_m", h), ("score_k", h),
        ("proj_k", 1), ("proj_m", d),
        ("n2_eps", 1), ("n2_g", d),
        ("n3_eps", 1), ("n3_g", d),
        ("fc_k", 1), ("fc_m", 2 * f),
        ("mproj_k", 1), ("mproj_m", d),
        ("n4_eps", 1), ("n4_g", d),
    )


def layer_i8_fields(cfg):
    """Names and shapes (rows, columns) of the int8 matrices of one block, in file order."""
    d, _, _, _, f, d_att, r1 = sizes(cfg)
    return (("attn_w", (r1, d)), ("proj_w", (d, d_att)), ("fc_w", (2 * f, d)), ("mproj_w", (d, f)))


def i32_layout(cfg):
    """Every int32 array of the file in order: (name, shape)."""
    d, dh, v = cfg["n_embd"], cfg["d_head"], cfg["vocab"]
    rot = (cfg["n_ctx"], dh // 2)
    out = [("exp", (cfg["n_exp"],)), ("gelu", (cfg["n_gelu"],)),
           ("rot_cos0", rot), ("rot_sin0", rot), ("rot_cos1", rot), ("rot_sin1", rot)]
    for l in range(cfg["n_layer"]):
        out += [(f"h{l}.{name}", (n,)) for name, n in layer_i32_fields(cfg)]
    out += [("nf_eps", (1,)), ("nf_g", (d,)), ("head_k", (1,)), ("head_m", (v,)),
            ("emb_k", (1,)), ("emb_m", (v,)), ("emb_c", (d,)), ("emb_b", (d,))]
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
    """The validity rules of SPEC-0004, section 5.3, on the header."""
    def need(cond, what):
        if not cond:
            raise ValueError("invalid weights file: " + what)

    need(cfg["version"] == VERSION, "version")
    need(1 <= cfg["n_layer"] <= 64, "n_layer")
    need(1 <= cfg["n_head"] <= 64, "n_head")
    need(1 <= cfg["n_kv_head"] <= cfg["n_head"] and cfg["n_head"] % cfg["n_kv_head"] == 0, "n_kv_head")
    need(2 <= cfg["d_head"] <= 2048 and cfg["d_head"] % 2 == 0 and cfg["n_head"] * cfg["d_head"] <= 4096,
         "d_head")
    need(1 <= cfg["n_embd"] <= 2048, "n_embd")
    need(1 <= cfg["n_ctx"] <= 65536, "n_ctx")
    need(1 <= cfg["vocab"] <= 1 << 24, "vocab")
    need(1 <= cfg["d_mlp"] <= 16384, "d_mlp")
    need(1 <= cfg["window"] <= 65536, "window")
    need(1 <= cfg["n_exp"] <= 1 << 20, "n_exp")
    need(2 <= cfg["n_gelu"] <= 1 << 20 and cfg["n_gelu"] % 2 == 0, "n_gelu")


EPS_FIELDS = ("n1_eps", "qn_eps", "kn_eps", "n2_eps", "n3_eps", "n4_eps")
WIDE_SHIFTS = ("attn_k", "proj_k", "fc_k", "mproj_k")
SHIFTS = ("score_k", "q_shift", "k_shift")


def check_arrays(cfg, a):
    """The validity rules of SPEC-0004, section 5.3, on the body."""
    def need(cond, what):
        if not cond:
            raise ValueError("invalid weights file: " + what)

    exp = a["exp"]
    need(int(exp[0]) == 1 << 30 and int(exp.min()) >= 0 and int(exp.max()) <= 1 << 30, "exp table")
    for name in ("rot_cos0", "rot_sin0", "rot_cos1", "rot_sin1"):
        need(int(np.abs(a[name]).max()) <= ROT_MAX, name)
    for l in range(cfg["n_layer"]):
        need(int(a[f"h{l}.local"][0]) in (0, 1), f"h{l}.local")
        for name in EPS_FIELDS:
            need(int(a[f"h{l}.{name}"][0]) >= 1, f"h{l}.{name}")
        for name in WIDE_SHIFTS:
            need(31 <= int(a[f"h{l}.{name}"][0]) <= 62, f"h{l}.{name}")
        for name in SHIFTS:
            s = a[f"h{l}.{name}"]
            need(int(s.min()) >= 1 and int(s.max()) <= 62, f"h{l}.{name}")
    need(int(a["nf_eps"][0]) >= 1, "nf_eps")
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
        head = MAGIC + struct.pack(f"<{len(HEADER_FIELDS)}I", *(cfg[k] for k in HEADER_FIELDS))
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
    cfg = dict(zip(HEADER_FIELDS, struct.unpack_from(f"<{len(HEADER_FIELDS)}I", data, 8)))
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
