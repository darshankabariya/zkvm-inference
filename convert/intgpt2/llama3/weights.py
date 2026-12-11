"""The integer weights file of SPEC-0005, section 5: layout, reading, writing, validity checks.

The file is the model, as for SPEC-0003 and SPEC-0004, and its SHA-256 is the model commitment: `commitment` is
imported from the module `weights` one folder up, so that the Python side still computes it in one place.

`read` maps the file (`numpy.memmap`) rather than reading it: the int8 matrices of Llama 3.1 8B are 8 GB, and a
forward pass that reads one block's matrices at a time needs no more of them in memory than that block's.
"""

import struct

import numpy as np

from ..weights import commitment  # noqa: F401  (the one place that computes it)

MAGIC = b"INTLLM3\x00"
VERSION = 1
HEADER_BYTES = 64
SEMANTICS_ID = "intllama3-v1"

# Header fields after the magic, each a little-endian u32, in this order (SPEC-0005, section 5.1).
HEADER_FIELDS = ("version", "n_layer", "n_head", "n_kv_head", "d_head", "n_embd", "n_ctx", "vocab", "d_mlp",
                 "tied", "n_exp", "n_silu")

ROT_MAX = 1 << 20                # the rotation tables are in units of 2^-20


def sizes(cfg):
    """(d, d_head, H, G, F, d_att, R1): the sizes of section 3."""
    d, dh, h, g, f = cfg["n_embd"], cfg["d_head"], cfg["n_head"], cfg["n_kv_head"], cfg["d_mlp"]
    return d, dh, h, g, f, h * dh, (h + 2 * g) * dh


def layer_i32_fields(cfg):
    """Names and lengths of the int32 arrays of one block, in file order."""
    d, _, h, g, f, _, r1 = sizes(cfg)
    return (
        ("n1_eps", 1), ("n1_g", d),
        ("attn_k", 1), ("attn_m", r1),
        ("q_shift", h), ("k_shift", g),
        ("score_m", h), ("score_k", h),
        ("proj_k", 1), ("proj_m", d),
        ("n2_eps", 1), ("n2_g", d),
        ("fc_k", 1), ("fc_m", 2 * f),
        ("mproj_k", 1), ("mproj_m", d),
    )


def layer_i8_fields(cfg):
    """Names and shapes (rows, columns) of the int8 matrices of one block, in file order."""
    d, _, _, _, f, d_att, r1 = sizes(cfg)
    return (("attn_w", (r1, d)), ("proj_w", (d, d_att)), ("fc_w", (2 * f, d)), ("mproj_w", (d, f)))


def i32_layout(cfg):
    """Every int32 array of the file in order: (name, shape)."""
    d, dh, v = cfg["n_embd"], cfg["d_head"], cfg["vocab"]
    rot = (cfg["n_ctx"], dh // 2)
    out = [("exp", (cfg["n_exp"],)), ("silu", (cfg["n_silu"],)), ("rot_cos", rot), ("rot_sin", rot)]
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
    if cfg["tied"] == 0:
        out.append(("emb_w", (cfg["vocab"], cfg["n_embd"])))
    return out


def file_size(cfg):
    n32 = sum(int(np.prod(s)) for _, s in i32_layout(cfg))
    n8 = sum(int(np.prod(s)) for _, s in i8_layout(cfg))
    return HEADER_BYTES + 4 * n32 + n8


def check_config(cfg):
    """The validity rules of SPEC-0005, section 5.3, on the header."""
    def need(cond, what):
        if not cond:
            raise ValueError("invalid weights file: " + what)

    need(cfg["version"] == VERSION, "version")
    need(1 <= cfg["n_layer"] <= 256, "n_layer")
    need(1 <= cfg["n_head"] <= 256, "n_head")
    need(1 <= cfg["n_kv_head"] <= cfg["n_head"] and cfg["n_head"] % cfg["n_kv_head"] == 0, "n_kv_head")
    need(2 <= cfg["d_head"] <= 1024 and cfg["d_head"] % 2 == 0 and cfg["n_head"] * cfg["d_head"] <= 16384,
         "d_head")
    need(1 <= cfg["n_embd"] <= 16384, "n_embd")
    need(1 <= cfg["n_ctx"] <= 1 << 20, "n_ctx")
    need(1 <= cfg["vocab"] <= 1 << 24, "vocab")
    need(1 <= cfg["d_mlp"] <= 65536, "d_mlp")
    need(cfg["tied"] in (0, 1), "tied")
    need(1 <= cfg["n_exp"] <= 1 << 20, "n_exp")
    need(2 <= cfg["n_silu"] <= 1 << 20 and cfg["n_silu"] % 2 == 0, "n_silu")


EPS_FIELDS = ("n1_eps", "n2_eps")
WIDE_SHIFTS = ("attn_k", "proj_k", "fc_k", "mproj_k")
SHIFTS = ("score_k", "q_shift", "k_shift")


def check_arrays(cfg, a):
    """The validity rules of SPEC-0005, section 5.3, on the body."""
    def need(cond, what):
        if not cond:
            raise ValueError("invalid weights file: " + what)

    exp = np.asarray(a["exp"])
    need(int(exp[0]) == 1 << 30 and int(exp.min()) >= 0 and int(exp.max()) <= 1 << 30, "exp table")
    for name in ("rot_cos", "rot_sin"):
        need(int(np.abs(np.asarray(a[name], dtype=np.int64)).max()) <= ROT_MAX, name)
    for l in range(cfg["n_layer"]):
        for name in EPS_FIELDS:
            need(int(a[f"h{l}.{name}"][0]) >= 1, f"h{l}.{name}")
        for name in WIDE_SHIFTS:
            need(31 <= int(a[f"h{l}.{name}"][0]) <= 62, f"h{l}.{name}")
        for name in SHIFTS:
            s = np.asarray(a[f"h{l}.{name}"])
            need(int(s.min()) >= 1 and int(s.max()) <= 62, f"h{l}.{name}")
    need(int(a["nf_eps"][0]) >= 1, "nf_eps")
    need(31 <= int(a["head_k"][0]) <= 62, "head_k")
    need(1 <= int(a["emb_k"][0]) <= 62, "emb_k")
    for name in ("emb_m", "emb_c"):
        need(int(np.abs(np.asarray(a[name], dtype=np.int64)).max()) < 1 << 24, name)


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
    """Returns (cfg, arrays). The int32 arrays come back as int64 in memory, the int8 matrices as int8 views of
    the mapped file."""
    data = np.memmap(path, dtype=np.uint8, mode="r")
    return parse(data)


def parse(data):
    """`data`: the file's bytes, or a uint8 array of them (a mapping)."""
    buf = data if isinstance(data, np.ndarray) else np.frombuffer(data, dtype=np.uint8)
    if len(buf) < HEADER_BYTES or bytes(buf[:8]) != MAGIC:
        raise ValueError("invalid weights file: magic")
    head = bytes(buf[:HEADER_BYTES])
    cfg = dict(zip(HEADER_FIELDS, struct.unpack_from(f"<{len(HEADER_FIELDS)}I", head, 8)))
    if any(head[8 + 4 * len(HEADER_FIELDS):HEADER_BYTES]):
        raise ValueError("invalid weights file: reserved header bytes are not zero")
    check_config(cfg)
    if len(buf) != file_size(cfg):
        raise ValueError(f"invalid weights file: length {len(buf)}, expected {file_size(cfg)}")
    arrays = {}
    off = HEADER_BYTES
    for name, shape in i32_layout(cfg):
        n = int(np.prod(shape))
        arrays[name] = buf[off:off + 4 * n].view("<i4").reshape(shape).astype(np.int64)
        off += 4 * n
    for name, shape in i8_layout(cfg):
        n = int(np.prod(shape))
        arrays[name] = buf[off:off + n].view("i1").reshape(shape)
        off += n
    check_arrays(cfg, arrays)
    return cfg, arrays
