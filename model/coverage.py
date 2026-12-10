#!/usr/bin/env python3
"""What the most-used open-weight text models need of build B's prover: stage 1's study (docs/08-model-coverage.md).

Run:
    python3 -I model/coverage.py --record RAW > research/evidence/model-coverage-2026-12-11.md
    python3 -I model/coverage.py             # the tables and the shares, from the tracked record
    python3 -I model/coverage.py --check     # docs/08-model-coverage.md quotes what this prints

RAW is the folder `research/evidence/scripts/coverage_fetch.py` filled (ignored by git): the Hugging Face Hub's
list of its most-downloaded text-generation models with their 30-day downloads, and each model's `config.json`.
`--record` reads every config there and writes the record: one row per model, with what its config says of each
operation. Everything else reads only that record, so the study can be checked without fetching anything.

What a config does not say (that Qwen3 normalises queries and keys, that Gemma's RMSNorm multiplies by 1 + w) is
taken from the architecture's code in Hugging Face Transformers, read at one commit (TRANSFORMERS below), and named
per architecture in FIXED. An architecture that is not in FIXED is classified from its config alone, and only so
far as its config says: the record marks it.

The rules, in order (each is printed with the tables):
1. A test fixture is left out: a repository whose name has `tiny-random`, whose organisation ends in
   `-internal-testing`, or whose config has a width under 64.
2. A repository is classified by its own `config.json`; else by the config of the repository of the same name
   without `-GGUF`, or of the ungated copy of the same name under `unsloth/` (gated repositories whose config the
   token may not read: Meta's); else by the config of its base, when its base is in the list. A config that is
   not a model's but names a `base_model` is read through that base.
3. The study takes the first 200 repositories left, by downloads.
4. Classes: an encoder-decoder or a diffusion model; a model with a layer that is not attention (state-space,
   linear attention, convolution); a model with an operation of FAR (sparse attention chosen by an indexer,
   hyper-connections, n-gram embeddings, looped layers): "out of reach". Else a mixture of experts: "v2". Else
   "dense".
5. Library v1 is the set of operations GPT-2, Gemma 3 270M, Llama 3.2 1B and Llama 3.1 8B need, then each
   operation that adds dense models, in the order of how many it adds, while it adds at least MIN_GAIN of them.
"""

import json
import os
import re
import sys
from collections import Counter, OrderedDict, defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
RECORD = os.path.join(ROOT, "research", "evidence", "model-coverage-2026-12-11.md")
DOC = os.path.join(ROOT, "docs", "08-model-coverage.md")

LIST_URL = ("https://huggingface.co/api/models?pipeline_tag=text-generation&sort=downloads&direction=-1&limit=300"
            " (with expand[] of downloads, tags, gated, library_name, config, createdAt, lastModified, sha)")
TRANSFORMERS = "8a5c7dddfd4583a40d016d2e3a76d1e35d86b375"  # huggingface/transformers main, 10 Dec 2026 16:10 UTC
STUDY = 200
MIN_GAIN = 3

# What an architecture's code fixes and its config does not say, read in Transformers at TRANSFORMERS
# (src/transformers/models/<name>/modeling_<name>.py). Keys: norm (LayerNorm, RMSNorm), offset (the gain is
# 1 + w), mlp (plain, gated), pos (learned, rotation, alibi), qkv_bias, qk_norm, post_norms (a norm after the
# attention and after the MLP, as well as before), emb_scale, parallel (attention and MLP on the same input),
# other (operations of their own), tied (the default of tie_word_embeddings).
FIXED = {
    "gpt2": dict(norm="LayerNorm", mlp="plain", pos="learned", qkv_bias=True, act_default="gelu_new", tied=True),
    "gpt_neo": dict(norm="LayerNorm", mlp="plain", pos="learned", qkv_bias=False, act_default="gelu_new",
                    tied=True, note="no 1/sqrt(d) on the scores (a constant)"),
    "gpt_neox": dict(norm="LayerNorm", mlp="plain", pos="rotation", act_default="gelu", tied=False,
                     parallel_key="use_parallel_residual"),
    "opt": dict(norm="LayerNorm", mlp="plain", pos="learned", qkv_bias=True, act_default="relu", tied=True,
                eps_default=1e-5),
    "bloom": dict(norm="LayerNorm", mlp="plain", pos="alibi", qkv_bias=True, act_default="gelu_tanh", tied=True,
                  other=["embedding LayerNorm"]),
    "llama": dict(norm="RMSNorm", mlp="gated", pos="rotation", act_default="silu", tied=False),
    "mistral": dict(norm="RMSNorm", mlp="gated", pos="rotation", act_default="silu", tied=False),
    "qwen2": dict(norm="RMSNorm", mlp="gated", pos="rotation", qkv_bias=True, act_default="silu", tied=False),
    "qwen2_5_vl": dict(norm="RMSNorm", mlp="gated", pos="rotation", qkv_bias=True, act_default="silu", tied=False,
                       note="multimodal rotation: with text alone its three positions are equal"),
    "qwen3": dict(norm="RMSNorm", mlp="gated", pos="rotation", qk_norm=True, act_default="silu", tied=False),
    "qwen3_moe": dict(norm="RMSNorm", mlp="gated", pos="rotation", qk_norm=True, act_default="silu", tied=False),
    "phi3": dict(norm="RMSNorm", mlp="gated", pos="rotation", act_default="silu", tied=False),
    "gemma2": dict(norm="RMSNorm", offset=True, mlp="gated", pos="rotation", post_norms=True, emb_scale="sqrt(d)",
                   act_default="gelu_pytorch_tanh", tied=True),
    "gemma3": dict(norm="RMSNorm", offset=True, mlp="gated", pos="rotation", post_norms=True, qk_norm=True,
                   emb_scale="sqrt(d)", act_default="gelu_pytorch_tanh", tied=True),
    "granite": dict(norm="RMSNorm", mlp="gated", pos="rotation", act_default="silu", tied=True,
                    note="four constant multipliers (embedding, scores, residual branches, logits)"),
    "smollm3": dict(norm="RMSNorm", mlp="gated", pos="rotation", act_default="silu", tied=True,
                    note="no rotation in every fourth layer (no_rope_layers)"),
    "nemotron": dict(norm="LayerNorm", offset=True, mlp="plain", pos="rotation", act_default="relu2", tied=False),
    "gpt_oss": dict(norm="RMSNorm", mlp="gated", pos="rotation", act_default="silu", tied=False,
                    other=["attention sinks"]),
    "deepseek_v3": dict(norm="RMSNorm", mlp="gated", pos="rotation", act_default="silu", tied=False),
    "gemma4": dict(norm="RMSNorm", mlp="gated", pos="rotation", post_norms=True, qk_norm=True, emb_scale="sqrt(d)",
                   act_default="gelu_pytorch_tanh", tied=True, other=["norms on values"],
                   note="a constant per layer (layer_scalar), folded"),
    "glm4_moe_lite": dict(norm="RMSNorm", mlp="gated", pos="rotation", act_default="silu", tied=False),
    "qwen3_5": dict(norm="RMSNorm", mlp="gated", pos="rotation", act_default="silu", tied=False,
                    note="its layers of linear attention: Qwen3_5GatedDeltaNet"),
    "nemotron_h": dict(norm="RMSNorm", pos="rotation", tied=False, note="its state-space layers: NemotronHMamba2Mixer"),
}
# Read for the record but not in FIXED: their code is the repository's own (exaone, EXAONE 3.5) or was not read.
CONFIG_ONLY_NOTE = "classified from its config alone"

ACT = {"gelu": "GELU", "gelu_new": "GELU tanh", "gelu_pytorch_tanh": "GELU tanh", "gelu_fast": "GELU tanh",
       "gelu_tanh": "GELU tanh", "silu": "SiLU", "swish": "SiLU", "relu": "ReLU", "relu2": "ReLU squared"}

# Layer kinds that are attention; any other kind (linear_attention, mamba, conv, ...) is out of reach.
ATTENTION_KINDS = {"full_attention", "sliding_attention", "attention", "global", "local", "moe", "mlp", "dense",
                   "sparse", "full", "minicpm4"}
# The names of the layer kinds that are not attention, as configs spell them.
KIND_NAMES = {"linear_attention": "linear attention", "mamba": "state-space (Mamba)", "conv": "short convolution",
              "lightning-attn": "linear attention", "deepseek_sparse_attention": "sparse attention chosen by an indexer",
              "qwen_sparse_attention": "sparse attention chosen by an indexer"}
# Keys of operations out of reach whatever else a model has (rule 4), and what each is.
FAR = OrderedDict([
    ("index_topk", "sparse attention chosen by an indexer"),
    ("indexer_budget", "sparse attention chosen by an indexer"),
    ("hc_mult", "hyper-connections"),
    ("hc_count", "hyper-connections"),
    ("engram_layer_ids", "n-gram embedding tables"),
    ("ngram_size", "n-gram embedding tables"),
    ("loop_config", "looped layers"),
    ("compress_ratios", "compressed attention"),
])
NOT_ATTENTION = OrderedDict([
    ("linear_conv_kernel_dim", "linear attention"),
    ("linear_attn_config", "linear attention"),
    ("conv_L_cache", "short convolution"),
    ("ssm_state_size", "state-space (Mamba)"),
    ("lightning_nh", "linear attention"),
    ("kda_lower_bound", "linear attention"),
    ("sconv_kernel_size", "short convolution"),
])


def merged(cfg):
    """A config with its text model's fields over the top level's (a multimodal config keeps them in text_config)."""
    c = dict(cfg)
    tc = cfg.get("text_config")
    if isinstance(tc, dict):
        c.update(tc)
    return c


def arch(cfg, card_type):
    t = cfg.get("model_type") or card_type or "?"
    t = re.sub(r"_text$", "", t)
    return {"gemma3_text": "gemma3"}.get(t, t)


def first(c, *keys, default=None):
    for k in keys:
        if c.get(k) is not None:
            return c[k]
    return default


def kinds_of(c):
    """The kinds of layer a config names, as a Counter, or None."""
    for key in ("layer_types", "layers_block_type", "mixer_types"):
        v = c.get(key)
        if isinstance(v, list):
            return Counter(str(x) for x in v)
        if isinstance(v, dict):
            return Counter({str(k): int(n) for k, n in v.items()})
    if isinstance(c.get("hybrid_override_pattern"), str):
        p = c["hybrid_override_pattern"]
        return Counter({"mamba" if ch == "M" else "attention" if ch == "*" else "mlp": p.count(ch) for ch in set(p)})
    return None


def features(cfg, card_type):
    """What one config says of each operation: an OrderedDict of short strings (the record's columns)."""
    c = merged(cfg)
    t = arch(cfg, card_type)
    fx = FIXED.get(t, {})
    f = OrderedDict()
    f["type"] = t
    f["code"] = "fixed" if t in FIXED else "config"
    # Class first.
    enc_dec = bool(cfg.get("is_encoder_decoder")) or ("encoder" in cfg and "decoder" in cfg) or t in ("t5",)
    diffusion = "diffusion" in t or c.get("dlm_paradigm") is not None
    kinds = kinds_of(c)
    far = []
    mixers = []
    for k in sorted(kinds or {}):
        if k in ATTENTION_KINDS:
            continue
        name = KIND_NAMES.get(k, k)
        if name.startswith("sparse attention"):
            far.append(name)
        elif name not in mixers:
            mixers.append(name)
    for key, what in NOT_ATTENTION.items():
        if c.get(key) is not None and what not in mixers:
            mixers.append(what)
    for key, what in FAR.items():
        v = c.get(key)
        if v not in (None, 0, False, [], {}) and what not in far:
            far.append(what)
    if isinstance(c.get("extras"), dict) and "engram" in c["extras"]:
        far.append("n-gram embedding tables")
    if c.get("mlp") == "hadamard":
        far.append("a Hadamard MLP")
    experts = first(c, "num_experts", "num_local_experts", "n_routed_experts", "moe_num_experts", default=0) or 0
    if c.get("enable_moe_block") is False:
        experts = 0
    experts = int(experts) if isinstance(experts, (int, float)) else 0
    topk = first(c, "num_experts_per_tok", "top_k_experts", "moe_topk", "num_selected_experts", default=0) or 0
    f["kind"] = ("encoder-decoder" if enc_dec else "diffusion" if diffusion else
                 "not attention" if mixers else "far" if far else "experts" if experts > 1 else "dense")
    f["mixers"] = "+".join(mixers) or "-"
    f["far"] = "+".join(far) or "-"
    # Sizes.
    f["layers"] = str(first(c, "num_hidden_layers", "n_layer", "num_layers", default="?"))
    f["width"] = str(first(c, "hidden_size", "n_embd", "n_embed", "d_model", default="?"))
    heads = first(c, "num_attention_heads", "n_head", "num_heads", default=None)
    f["heads"] = str(heads if heads is not None else "?")
    kv = first(c, "num_key_value_heads", "num_kv_heads", "multi_query_group_num", default=None)
    if kv is None and heads is not None:
        kv = 1 if c.get("multi_query") else heads
    f["kv"] = str(kv if kv is not None else "?")
    hd = first(c, "head_dim", "kv_channels", "qk_head_dim", default=None)
    if c.get("qk_nope_head_dim") is not None and c.get("qk_rope_head_dim") is not None:
        hd = c["qk_nope_head_dim"] + c["qk_rope_head_dim"]  # latent attention: the queries' and keys' size
    width = first(c, "hidden_size", "n_embd", "n_embed")
    if (hd in (None, 0)) and heads and isinstance(width, int):
        hd = width // heads
    f["head"] = str(hd if hd is not None else "?")
    f["vocab"] = str(first(c, "vocab_size", default="?"))
    mw = first(c, "intermediate_size", "n_inner", "ffn_dim", "d_ff")
    if mw is None and t == "gpt2" and isinstance(c.get("n_embd"), int):
        mw = 4 * c["n_embd"]  # GPT2MLP: n_inner, else 4 * n_embd
    f["mlp_width"] = str(mw if mw is not None else "?")
    # Norm.
    # From a config alone only `rms_norm_eps` names its norm: `layer_norm_epsilon` serves either in code of its own.
    norm = fx.get("norm") or ("RMSNorm" if c.get("rms_norm_eps") is not None else "?")
    f["norm"] = norm + (" 1+w" if fx.get("offset") else "")
    eps = first(c, "rms_norm_eps", "layer_norm_eps", "layer_norm_epsilon", "norm_eps", "norm_epsilon",
                default=fx.get("eps_default"))
    f["eps"] = "?" if eps is None else ("%g" % eps)
    # Activation and MLP.
    act = first(c, "hidden_activation", "hidden_act", "activation_function", "mlp_hidden_act",
                default=fx.get("act_default"))
    if t == "bloom":
        act = "gelu_tanh"
    f["act"] = ACT.get(str(act), str(act) if act else "?")
    # From a config alone an MLP is gated only where the config says so.
    f["mlp"] = fx.get("mlp") or ("gated" if c.get("block_use_swiglu") else "?")
    # Attention.
    bias = c.get("attention_bias")
    if fx.get("qkv_bias") is not None and bias is None:
        bias = fx["qkv_bias"]
    if t in ("gpt2", "gpt_neox", "bloom", "opt") and bias is None:
        bias = True
    f["bias"] = "qkv" if (fx.get("qkv_bias") or bias) else "-"
    if c.get("mlp_bias"):
        f["bias"] += "+mlp"
    # Positions and rotation.
    rp = c.get("rope_parameters") or c.get("rope_scaling") or {}
    pos = fx.get("pos") or ("rotation" if (c.get("rope_theta") is not None or rp) else "?")
    if pos == "rotation":
        if isinstance(rp, dict) and ("full_attention" in rp or "sliding_attention" in rp):
            types = sorted({str((v or {}).get("rope_type") or (v or {}).get("type") or "default")
                            for v in rp.values() if isinstance(v, dict)})
            parts = sorted({str((v or {}).get("partial_rotary_factor", 1.0)) for v in rp.values() if isinstance(v, dict)})
            rot = "/".join(types) + " (per layer kind)"
            partial = "/".join(parts) if parts != ["1.0"] else ""
        else:
            rot = str((rp or {}).get("rope_type") or (rp or {}).get("type") or "default")
            partial = first(c, "partial_rotary_factor", "rotary_pct", default=None)
            if isinstance(rp, dict) and rp.get("partial_rotary_factor") is not None:
                partial = rp["partial_rotary_factor"]
            partial = "" if partial in (None, 1, 1.0) else "%g" % partial
        if rp.get("mrope_section") is not None or c.get("use_mrope"):
            rot += " mrope"
        if c.get("rope_local_base_freq") is not None:
            rot += ", local base"
        f["pos"] = "rot " + rot + ((" partial " + partial) if partial else "")
        if c.get("no_rope_layers") is not None or c.get("no_rope_layer_interval") is not None:
            f["pos"] += ", none in some layers"
    else:
        f["pos"] = pos
    # Window.
    win = "-"
    sw = first(c, "sliding_window", "sliding_window_size", "local_attention_window", "window_size")
    if kinds and kinds.get("sliding_attention"):
        win = "%s in %d of %d" % (sw, kinds["sliding_attention"], sum(v for k, v in kinds.items()
                                                                      if k in ("sliding_attention", "full_attention")))
    elif t == "gemma2" and sw:
        win = "%s in half" % sw
    elif t == "gemma3" and sw:
        win = "%s, pattern %s" % (sw, c.get("sliding_window_pattern"))
    elif t == "gpt_neo":
        win = "%s in half" % c.get("window_size")
    elif sw and c.get("use_sliding_window") is not False and t not in ("qwen2", "qwen3", "qwen3_moe", "qwen2_5_vl"):
        win = "%s in all" % sw
    f["window"] = win
    # Queries' and keys' norms, soft caps.
    qkn = fx.get("qk_norm") or bool(first(c, "use_qk_norm", "qk_norm", "query_key_norm", "qk_layernorm"))
    f["qk_norm"] = "yes" if qkn else "-"
    caps = []
    if c.get("attn_logit_softcapping"):
        caps.append("scores %g" % c["attn_logit_softcapping"])
    if c.get("final_logit_softcapping"):
        caps.append("logits %g" % c["final_logit_softcapping"])
    f["caps"] = ", ".join(caps) or "-"
    # Embedding.
    tied = c.get("tie_word_embeddings", c.get("tie_embedding"))
    if tied is None:
        tied = fx.get("tied")
    scale = fx.get("emb_scale") or ("x %g" % c["embedding_multiplier"] if c.get("embedding_multiplier") else
                                     "x %g" % c["scale_emb"] if c.get("scale_emb") else "")
    f["embedding"] = ("tied" if tied else "untied" if tied is not None else "?") + ((" " + scale) if scale else "")
    # Experts.
    if experts > 1:
        router = first(c, "scoring_func", "router_score_func", "moe_routing_method", "score_function",
                       default="softmax")
        shared = first(c, "n_shared_experts", "num_shared_experts", default=None)
        if shared is None and first(c, "shared_expert_intermediate_size", "moe_shared_expert_intermediate_size",
                                    "shared_intermediate_size"):
            shared = 1
        f["experts"] = "%d, top %s, %s, shared %s" % (experts, topk, router, shared or 0)
    else:
        f["experts"] = "-"
    # Other attention and other operations.
    other = list(fx.get("other", []))
    if c.get("kv_lora_rank") or c.get("q_lora_rank"):
        other.append("latent attention")
    if fx.get("post_norms") or c.get("use_sandwich_norm"):
        other.append("norms after attention and MLP")
    if fx.get("parallel_key") and c.get(fx["parallel_key"], True):
        other.append("parallel attention and MLP")
    if first(c, "attn_output_gate", "headwise_attn_output_gate", "attn_use_output_gate", "use_output_gate") or \
            c.get("gate_attn_act_mode") or c.get("output_gate_type"):
        other.append("attention output gate")
    if c.get("hidden_size_per_layer_input"):
        other.append("per-layer input embeddings")
    if c.get("num_kv_shared_layers"):
        other.append("keys and values shared across layers")
    if c.get("attention_k_eq_v"):
        other.append("keys equal values")
    if c.get("global_head_dim") and c.get("global_head_dim") != c.get("head_dim"):
        other.append("other head size in global layers")
    if c.get("rope_type") == "proportional" or "proportional" in json.dumps(rp):
        other.append("proportional rotation")
    if c.get("swiglu_limit"):
        other.append("clamped SwiGLU")
    if c.get("mtp_num_hidden_layers") or c.get("num_nextn_predict_layers"):
        pass  # layers that predict further tokens: not used to generate one token at a time
    f["other"] = "; ".join(other) or "-"
    f["note"] = fx.get("note", "" if t in FIXED else CONFIG_ONLY_NOTE)
    return f


def fixture(mid, cfg):
    name = mid.split("/", 1)[1] if "/" in mid else mid
    org = mid.split("/", 1)[0]
    if "tiny-random" in name.lower() or org.lower().endswith("-internal-testing"):
        return True
    w = first(merged(cfg or {}), "hidden_size", "n_embd", "d_model")
    return isinstance(w, int) and w < 64


# ---------- --record: from the raw fetch to the record ----------

COLUMNS = ["rank", "repository", "downloads", "config", "commit", "rule", "type", "code", "kind", "mixers", "far",
           "layers", "width", "heads", "kv", "head", "mlp_width", "vocab", "norm", "eps", "act", "mlp", "bias", "pos",
           "window", "qk_norm", "caps", "embedding", "experts", "other", "note"]


def record(raw):
    data = json.load(open(os.path.join(raw, "models.json")))
    commits = json.load(open(os.path.join(raw, "commits.json")))
    fetched = open(os.path.join(raw, "fetched.txt")).read().split()
    stamp = fetched[fetched.index("list") + 1]
    by_id = {r["id"]: r for r in data["models"]}

    def cfg_of(src):
        with open(os.path.join(raw, "configs", src.replace("/", "__") + ".json")) as fh:
            return json.load(fh)

    rows = []
    for r in data["models"]:
        src, rule = r.get("config_from"), r.get("config_rule") or ("own" if r.get("config_from") == r["id"] else
                                                                    "base" if r.get("config_from") else "")
        cfg = cfg_of(src) if src else None
        if cfg is not None and cfg.get("model_type") is None and cfg.get("base_model"):
            base = cfg["base_model"]
            if os.path.exists(os.path.join(raw, "configs", base.replace("/", "__") + ".json")):
                src, rule, cfg = base, "the base_model its config names", cfg_of(base)
        if cfg is None:
            for b in r.get("bases") or []:
                if b in by_id and by_id[b].get("config_from"):
                    src = by_id[b]["config_from"]
                    rule, cfg = "its base's (%s)" % b, cfg_of(src)
                    break
        card = r.get("card_model_type")
        if cfg is None and card is None:
            for b in r.get("bases") or []:
                if b in by_id and by_id[b].get("card_model_type"):
                    card = by_id[b]["card_model_type"]
                    break
        row = OrderedDict()
        row["rank"] = str(r["rank"])
        row["repository"] = r["id"]
        row["downloads"] = str(r["downloads"])
        row["config"] = src or "-"
        row["commit"] = (commits.get(src) or "?")[:12] if src else "-"
        row["rule"] = rule if src else ("card's model type only" if card else "none")
        if fixture(r["id"], cfg):
            row.update(OrderedDict((k, "") for k in COLUMNS[6:]))
            row["kind"] = "fixture"
        elif cfg is None and card is None:
            row.update(OrderedDict((k, "") for k in COLUMNS[6:]))
            row["kind"] = "unknown"
        else:
            f = features(cfg or {}, card)
            if cfg is None:
                f["note"] = "config not readable: card's model type only"
            row.update(f)
        rows.append(row)
    named = []
    also = json.load(open(os.path.join(raw, "also.json"))) if os.path.exists(os.path.join(raw, "also.json")) else {}
    for name, src in NAMED:
        if not (also.get(src) or {}).get("config"):
            continue
        row = OrderedDict()
        row["rank"] = "-"
        row["repository"] = name
        row["downloads"] = "-"
        row["config"] = src
        row["commit"] = (also[src].get("commit") or "?")[:12]
        row["rule"] = "named" if not src.startswith("unsloth/") else "ungated copy (Meta's is gated: 403)"
        row.update(features(cfg_of(src), None))
        named.append(row)
    out = []
    w = out.append
    w("# The most-downloaded text-generation models of the Hugging Face Hub, and what their configs say")
    w("")
    w("Written by `python3 -I model/coverage.py --record RAW` from the files `research/evidence/scripts/coverage_fetch.py`")
    w("fetched into RAW (ignored by git); read by `python3 -I model/coverage.py` for `docs/08-model-coverage.md`. Do not")
    w("edit it by hand: change the script and write it again.")
    w("")
    w("- **The list:** %s, fetched at %s (UTC). The Hub gives `downloads` as the downloads of the last 30 days." %
      (LIST_URL, stamp))
    w("- **The configs:** each model's `config.json` at the head of `main`, at the commit the column `commit` gives (its")
    w("  first 12 hexadecimal digits, from the file's `X-Repo-Commit`); the column `rule` says whose config it is when it")
    w("  is not the repository's own (rule 2 of the script). No weights were fetched.")
    w("- **What configs do not say** is taken from Transformers at commit `%s` (10 Dec 2026), for the" % TRANSFORMERS)
    w("  architectures whose column `code` reads `fixed`; the others are read from their configs alone.")
    w("- **The columns** are those of the script's `features`: `kind` is the class before library v1 is chosen (dense,")
    w("  experts, not attention, far, encoder-decoder, diffusion, fixture, unknown); `mixers` the layers that are not")
    w("  attention; `far` the operations of rule 4; `pos` the positions (learned, ALiBi, or the rotation's type, its")
    w("  fraction when partial); `window` the sliding window and how many layers have it; `experts` the number, top-k,")
    w("  scoring and shared experts.")
    w("")
    w("## The models")
    w("")
    w("| " + " | ".join(COLUMNS) + " |")
    w("|" + "---|" * len(COLUMNS))
    for row in rows:
        w("| " + " | ".join(str(row.get(k, "")).replace("|", "/") for k in COLUMNS) + " |")
    w("")
    w("## The models of stage 2")
    w("")
    w("GPT-2 124M, which build B proves, and the three models stage 2 is to describe, whether in the list or not; Meta's")
    w("configs are gated and the token of this laptop may not read them (HTTP 403, 11 Dec 2026), so Llama's are read from")
    w("the ungated copies under `unsloth/`, not compared with Meta's own.")
    w("")
    w("| " + " | ".join(COLUMNS) + " |")
    w("|" + "---|" * len(COLUMNS))
    for row in named:
        w("| " + " | ".join(str(row.get(k, "")).replace("|", "/") for k in COLUMNS) + " |")
    return "\n".join(out) + "\n"


# ---------- the study, from the record ----------

# The models of stage 2: a name, and the repository whose config stands for it.
NAMED = [("GPT-2 124M", "openai-community/gpt2"), ("Gemma 3 270M", "google/gemma-3-270m"),
         ("Llama 3.2 1B", "unsloth/Llama-3.2-1B"), ("Llama 3.1 8B", "unsloth/Llama-3.1-8B")]


def read_record(path=RECORD, section="## The models"):
    lines = open(path).read().splitlines()
    i = lines.index(section)
    head = None
    rows = []
    for line in lines[i + 1:]:
        if not line.startswith("|"):
            if rows:
                break
            continue
        cells = [x.strip() for x in line.strip().strip("|").split("|")]
        if head is None:
            head = cells
            continue
        if set(line.replace("|", "").strip()) <= {"-"}:
            continue
        rows.append(OrderedDict(zip(head, cells)))
    assert head == COLUMNS, "the record's columns are the script's"
    return rows


def needs(r):
    """The operations one dense or expert model needs, as a set of names."""
    n = {"embedding", "linear", "attention", "residual", "head"}
    if "?" in (r["norm"], r["act"], r["mlp"]):
        n.add("code not read")
    norm = r["norm"].split()[0]
    if norm in ("LayerNorm", "RMSNorm"):
        n.add(norm)
    pos = r["pos"]
    if pos == "learned":
        n.add("learned positions")
    elif pos == "alibi":
        n.add("ALiBi")
    elif pos.startswith("rot"):
        n.add("rotation")
    act = r["act"]
    if act in ("GELU", "GELU tanh", "SiLU", "ReLU"):
        n.add("activation table")
    elif act != "?":
        n.add("activation " + act)
    if r["mlp"] == "gated":
        n.add("gated MLP")
    if r["window"] != "-":
        n.add("sliding window")
    if r["qk_norm"] == "yes":
        n.add("query and key norms")
    if r["caps"] != "-":
        n.add("soft caps")
    for o in r["other"].split("; "):
        if o in ("-", "norms after attention and MLP", "parallel attention and MLP", "embedding LayerNorm",
                 "proportional rotation", "latent attention"):
            continue  # the same operations wired otherwise, or a rotation table of another rule
        n.add(("wiring: " + o) if o in WIRING else o)
    if "latent attention" in r["other"]:
        n.add("latent attention")
    if r["experts"] != "-":
        n.add("experts")
    return n


# What v1's operations do not compute but its description cannot state either: the same arithmetic, wired otherwise.
WIRING = {"other head size in global layers", "keys equal values", "keys and values shared across layers",
          "per-layer input embeddings", "norms on values"}
# What GPT-2 uses now (built), and what the three models of stage 2 add (v1 must hold them).
BUILT = {"embedding", "learned positions", "LayerNorm", "linear", "attention", "activation table", "residual", "head"}


def study(rows, named):
    picked = [r for r in rows if r["kind"] not in ("fixture", "unknown")][:STUDY]
    left_out = [r for r in rows if r["kind"] in ("fixture", "unknown")]
    last_rank = int(picked[-1]["rank"])
    left_before = [r for r in left_out if int(r["rank"]) <= last_rank]
    dl = lambda rs: sum(int(r["downloads"]) for r in rs)
    total, total_dl = len(picked), dl(picked)
    dense = [r for r in picked if r["kind"] == "dense"]
    experts = [r for r in picked if r["kind"] == "experts"]
    far = [r for r in picked if r["kind"] not in ("dense", "experts")]
    # Library v1: what the four models need, then the greedy additions over the dense models.
    musts = OrderedDict()
    for name, _ in NAMED:
        hit = [r for r in named if r["repository"] == name]
        assert hit, "the record holds %s" % name
        musts[name] = needs(hit[0])
    v1 = set().union(*musts.values())
    order = []
    while True:
        best = None
        for op in sorted(set().union(*(needs(r) for r in dense)) - v1):
            gain = [r for r in dense if needs(r) <= v1 | {op} and not needs(r) <= v1]
            if best is None or len(gain) > len(best[1]):
                best = (op, gain)
        if best is None or len(best[1]) < MIN_GAIN:
            break
        order.append((best[0], len(best[1]), dl(best[1])))
        v1.add(best[0])
    covered = [r for r in dense if needs(r) <= v1]
    v2_ops = {"experts", "latent attention"}
    covered2 = [r for r in experts if needs(r) <= v1 | v2_ops]
    missing = Counter()
    for r in dense:
        for op in needs(r) - v1:
            missing[op] += 1
    missing2 = Counter()
    for r in experts:
        for op in needs(r) - v1 - v2_ops:
            missing2[op] += 1
    return dict(named=named, picked=picked, left_out=left_out, left_before=left_before, last_rank=last_rank, total=total,
                total_dl=total_dl, dense=dense, experts=experts, far=far, musts=musts, v1=v1, order=order,
                covered=covered, covered2=covered2, missing=missing, missing2=missing2, dl=dl)


def pct(a, b):
    return "%.1f %%" % (100.0 * a / b)


def span(values):
    vs = sorted({v for v in values if v not in ("?", "")}, key=lambda x: (len(x), x))
    nums = []
    for v in vs:
        try:
            nums.append(int(v))
        except ValueError:
            return ", ".join(vs[:4]) + (" ..." if len(vs) > 4 else "")
    if not nums:
        return "?"
    return str(min(nums)) if min(nums) == max(nums) else "%d to %d" % (min(nums), max(nums))


def varied(values):
    vs = [v for v in values if v not in ("", "?")]
    c = Counter(vs)
    if not c:
        return "?"
    if len(c) == 1:
        return vs[0]
    return "; ".join("%s (%d)" % (k, n) for k, n in c.most_common(3)) + (" ..." if len(c) > 3 else "")


def lines(s):
    out = []
    w = out.append
    rows = s["picked"]
    w("== the study: the first %d repositories of the list, by 30-day downloads, after the test fixtures and the"
      " repositories with no architecture to read (rule 1 and 2): %d of the list's first %d were left out (%d fixtures,"
      " %d with none); %d downloads in all" % (s["total"], len(s["left_before"]), s["last_rank"],
                                                sum(1 for r in s["left_before"] if r["kind"] == "fixture"),
                                                sum(1 for r in s["left_before"] if r["kind"] == "unknown"),
                                                s["total_dl"]))
    by_class = OrderedDict([("dense", s["dense"]), ("experts (v2)", s["experts"]), ("out of reach", s["far"])])
    for k, rs in by_class.items():
        w("== class %s: %d of %d repositories (%s), %s of the downloads" % (k, len(rs), s["total"],
                                                                         pct(len(rs), s["total"]),
                                                                         pct(s["dl"](rs), s["total_dl"])))
    reasons = Counter()
    for r in s["far"]:
        reasons[r["kind"] if r["kind"] in ("encoder-decoder", "diffusion") else
                ("not attention: " + r["mixers"]) if r["kind"] == "not attention" else "far: " + r["far"]] += 1
    first_reason = Counter(k.split(": ", 1)[-1].split("+")[0] for k in reasons.elements())
    w("== out of reach, by the first reason: " + "; ".join("%s %d" % (k, n) for k, n in first_reason.most_common()))
    for k, n in reasons.most_common():
        w("   out of reach, %s: %d" % (k, n))
    w("== library v1, what the four models need: " + ", ".join(sorted(set().union(*s["musts"].values()))))
    for name, n in s["musts"].items():
        w("   %s: %s" % (name, ", ".join(sorted(n))))
    for op, n, d in s["order"]:
        w("   then %s: %d more dense repositories, %d downloads" % (op, n, d))
    w("== library v1 (%d operations): %s" % (len(s["v1"]), ", ".join(sorted(s["v1"]))))
    w("   of which built for GPT-2 before this study: %s" % ", ".join(sorted(BUILT & s["v1"])))
    w("   to build: %s" % ", ".join(sorted(s["v1"] - BUILT)))
    cov, dense = s["covered"], s["dense"]
    w("== library v1 covers %d of the %d dense repositories (%s), %d of the %d in the study (%s); by downloads %s of"
      " the dense, %s of all" % (len(cov), len(dense), pct(len(cov), len(dense)), len(cov), s["total"],
                                 pct(len(cov), s["total"]), pct(s["dl"](cov), s["dl"](dense)),
                                 pct(s["dl"](cov), s["total_dl"])))
    w("   dense repositories left out by v1, by the operation they need beyond it: " +
      "; ".join("%s %d" % (k, n) for k, n in s["missing"].most_common()))
    c2 = s["covered2"]
    w("== v2 (experts: a router, its top-k, the experts and shared experts; latent attention) adds %d of the %d expert"
      " repositories (%s of the study, %s of the downloads): v1 and v2 cover %d of %d (%s), %s of the downloads" %
      (len(c2), len(s["experts"]), pct(len(c2), s["total"]), pct(s["dl"](c2), s["total_dl"]),
       len(cov) + len(c2), s["total"], pct(len(cov) + len(c2), s["total"]),
       pct(s["dl"](cov) + s["dl"](c2), s["total_dl"])))
    w("   expert repositories left out by v2, by what they need beyond it: " +
      "; ".join("%s %d" % (k, n) for k, n in s["missing2"].most_common()))
    w("")
    w("== the table: one row an architecture, as the configs of its repositories in the study give it")
    groups = defaultdict(list)
    for r in rows:
        groups[r["type"]].append(r)
    head = ["architecture", "repositories", "downloads", "class", "norm", "eps", "activation", "MLP", "heads",
            "key-value heads", "head size", "bias", "positions", "window", "QK norms", "soft caps", "embedding",
            "vocabulary", "experts", "other", "not attention / far"]
    w("| " + " | ".join(head) + " |")
    w("|" + "---|" * len(head))
    for t, rs in sorted(groups.items(), key=lambda kv: (-len(kv[1]), -s["dl"](kv[1]), kv[0])):
        cls = Counter("v1" if r in s["covered"] else "dense, beyond v1" if r["kind"] == "dense" else
                      "v2" if r in s["covered2"] else "experts, beyond v2" if r["kind"] == "experts" else
                      "out of reach" for r in rs)
        w("| " + " | ".join([
            t + ("" if rs[0]["code"] == "fixed" else " (config only)"),
            str(len(rs)), pct(s["dl"](rs), s["total_dl"]),
            "; ".join("%s %d" % (k, n) if len(cls) > 1 else k for k, n in cls.most_common()),
            varied([r["norm"] for r in rs]), varied([r["eps"] for r in rs]), varied([r["act"] for r in rs]),
            varied([r["mlp"] for r in rs]), span([r["heads"] for r in rs]), span([r["kv"] for r in rs]),
            span([r["head"] for r in rs]), varied([r["bias"] for r in rs]), varied([r["pos"] for r in rs]),
            varied([r["window"] for r in rs]), varied([r["qk_norm"] for r in rs]), varied([r["caps"] for r in rs]),
            varied([r["embedding"] for r in rs]), span([r["vocab"] for r in rs]), varied([r["experts"] for r in rs]),
            varied([r["other"] for r in rs]),
            varied(["; ".join(x for x in (r["mixers"], r["far"]) if x != "-") for r in rs])
            if any(r["mixers"] != "-" or r["far"] != "-" for r in rs) else "-",
        ]).replace("\n", " ") + " |")
    return out


def check(out):
    """Every line of the derived figures that docs/08-model-coverage.md must quote, word for word."""
    doc = open(DOC).read()
    bad = []
    for line in out:
        if line.startswith(HELD):
            key = line[3:]
        elif line.startswith("| "):
            key = line
        else:
            continue
        if key not in doc:
            bad.append(key)
    return bad


# The lines of the output the document must quote: these, without their "== ", and every row of the table.
HELD = ("== class ", "== out of reach, by", "== library v1 (", "== library v1 covers", "== v2 ")


def main():
    args = sys.argv[1:]
    if args[:1] == ["--record"]:
        sys.stdout.write(record(args[1]))
        return
    out = lines(study(read_record(), read_record(section="## The models of stage 2")))
    if args[:1] == ["--check"]:
        bad = check(out)
        for b in bad:
            print("docs/08-model-coverage.md does not quote: " + b)
        if bad:
            sys.exit(1)
        print("docs/08-model-coverage.md quotes the study's %d lines of figures and the %d lines of its table" %
              (sum(1 for l in out if l.startswith(HELD)), sum(1 for l in out if l.startswith("| "))))
        return
    print("\n".join(out))


if __name__ == "__main__":
    main()
