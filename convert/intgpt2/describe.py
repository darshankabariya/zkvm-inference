"""A model's description for build B's prover, from its config.json (milestone M28; descriptions/README.md).

    python -I -m intgpt2.describe CONFIG NAME SOURCE > descriptions/NAME.txt

CONFIG is the model's config.json, NAME the description's name, SOURCE where the config was read (a repository
and a commit), written into the description's comments. The fields follow format 1 of
crates/tensor/model/src/desc.rs, in its order. What config.json does not say is the architecture's, from its
code in Hugging Face Transformers at commit 8a5c7dd (the commit docs/08-model-coverage.md read): that GPT-2 has
learned positions, biases and a LayerNorm; that Gemma 3 scales its embedding by the square root of the width,
normalises queries and keys, has norms after the attention and the MLP and takes the gain as 1 + w. The integer
semantics and its tables are the specifications' (SPEC-0003 for GPT-2, SPEC-0004 for Gemma 3, and since milestone
M30 SPEC-0005 for Llama 3, whose activation's table is its own SILU).

Reads only the config: never weights. A config of an architecture not listed here is refused.
"""

import json
import sys

from intgpt2.llama3.tables import SILU_ENTRIES
from intgpt2.tables import EXP_ENTRIES, GELU_ENTRIES

TRANSFORMERS = "8a5c7dd"

# The integer semantics of each architecture: identifier, entries of EXP and of the activation's table.
SEMANTICS = {
    "gpt2": ("intgpt2-v1", EXP_ENTRIES, GELU_ENTRIES, "SPEC-0003"),
    "gemma3_text": ("intgemma3-v1", EXP_ENTRIES, GELU_ENTRIES, "SPEC-0004, Draft: the tables of SPEC-0003"),
    "llama": ("intllama3-v1", EXP_ENTRIES, SILU_ENTRIES, "SPEC-0005, Draft: EXP of SPEC-0003 and its own SILU"),
}

ACTIVATIONS = {"gelu_new": "gelu-tanh", "gelu_pytorch_tanh": "gelu-tanh", "gelu": "gelu", "silu": "silu", "relu": "relu"}

NOTICES = {
    "gemma3_text": "Gemma 3 is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms).",
    "llama": "Llama is Meta's model, released under its Llama Community License Agreement.",
}


def real(x):
    """A real number of config.json as Python writes it back: the shortest form that reads as the same."""
    if isinstance(x, bool) or not isinstance(x, (int, float)):
        raise ValueError(f"{x!r} is not a number")
    return repr(float(x)) if isinstance(x, float) else str(x)


def fields(c):
    """The fields of format 1, in order, for the config `c`."""
    kind = c.get("model_type")
    if kind not in SEMANTICS:
        raise ValueError(f"model_type {kind!r}: no description of this architecture")
    sem, n_exp, n_act, _ = SEMANTICS[kind]
    none = lambda v: "none" if v is None else str(v)  # noqa: E731
    if kind == "gpt2":
        d, heads = c["n_embd"], c["n_head"]
        f = [
            ("layers", c["n_layer"]),
            ("width", d),
            ("heads", heads),
            ("kv-heads", heads),
            ("head-size", d // heads),
            ("mlp-width", c.get("n_inner") or 4 * d),
            ("vocab", c["vocab_size"]),
            ("context", c["n_positions"]),
        ]
        rest = [
            ("embedding", "tied" if c.get("tie_word_embeddings", True) else "untied"),
            ("positions", "learned"),
            ("norm", "layernorm"),
            ("norm-eps", real(c["layer_norm_epsilon"])),
            ("attention-bias", "all"),
            ("qk-norm", "none"),
            ("rotation", "none"),
            ("window", "none"),
            ("post-norms", "none"),
            ("mlp", "plain"),
            ("mlp-bias", "yes"),
            ("activation", ACTIVATIONS[c["activation_function"]]),
            ("softcap", "none"),
        ]
    else:
        gemma = kind == "gemma3_text"
        f = [
            ("layers", c["num_hidden_layers"]),
            ("width", c["hidden_size"]),
            ("heads", c["num_attention_heads"]),
            ("kv-heads", c["num_key_value_heads"]),
            ("head-size", c.get("head_dim") or c["hidden_size"] // c["num_attention_heads"]),
            ("mlp-width", c["intermediate_size"]),
            ("vocab", c["vocab_size"]),
            ("context", c["max_position_embeddings"]),
        ]
        rope = c.get("rope_scaling")
        if gemma:
            if rope is not None:
                raise ValueError("Gemma 3 with rope_scaling: not described here")
            rotation = f"default {real(c['rope_theta'])} local {real(c['rope_local_base_freq'])}"
            local = [i for i, t in enumerate(c["layer_types"]) if t == "sliding_attention"]
            window = f"{c['sliding_window']} layers " + " ".join(map(str, local)) if local else "none"
            caps = [(k, c.get(k)) for k in ("attn_logit_softcapping", "final_logit_softcapping")]
            softcap = " ".join(f"{k.split('_')[0]} {real(v)}" for k, v in caps if v is not None) or "none"
            act = c["hidden_activation"]
        else:
            if rope is None:
                rotation = f"default {real(c['rope_theta'])}"
            elif rope.get("rope_type") == "llama3":
                rotation = (
                    f"llama3 {real(c['rope_theta'])} factor {real(rope['factor'])} low {real(rope['low_freq_factor'])} "
                    f"high {real(rope['high_freq_factor'])} original {real(rope['original_max_position_embeddings'])}"
                )
            else:
                raise ValueError(f"rope_scaling {rope!r}: not described here")
            window = "none"
            softcap = "none"
            act = c["hidden_act"]
        rest = [
            ("embedding", ("tied" if c.get("tie_word_embeddings", True) else "untied") + (" scale sqrt-width" if gemma else "")),
            ("positions", "none"),
            ("norm", "rmsnorm offset-one" if gemma else "rmsnorm"),
            ("norm-eps", real(c["rms_norm_eps"])),
            ("attention-bias", "all" if c.get("attention_bias") else "none"),
            ("qk-norm", "yes" if gemma else "none"),
            ("rotation", rotation),
            ("window", window),
            ("post-norms", "yes" if gemma else "none"),
            ("mlp", "gated"),
            ("mlp-bias", "yes" if c.get("mlp_bias") else "no"),
            ("activation", ACTIVATIONS[act]),
            ("softcap", softcap),
        ]
    head = [("format", 1), ("model", None), ("semantics", none(sem))]
    tables = [("exp-table", none(n_exp)), ("activation-table", none(n_act))]
    return head + f + tables + rest


def describe(c, name, source):
    """The description's text."""
    kind = c.get("model_type")
    lines = [
        "# A model's description for build B's prover, format 1 (descriptions/README.md).",
        "# Made by convert/intgpt2/describe.py from config.json of",
        f"# {source};",
        f"# what config.json does not say is the architecture's, from Hugging Face Transformers at commit {TRANSFORMERS}.",
        f"# The integer semantics: {SEMANTICS[kind][3]}.",
    ]
    if kind in NOTICES:
        lines.append(f"# {NOTICES[kind]} This file holds no weights.")
    for k, v in fields(c):
        lines.append(f"{k} {name if k == 'model' else v}")
    return "\n".join(lines) + "\n"


def main(argv):
    if len(argv) != 4:
        sys.exit(__doc__.split("\n\n")[1])
    with open(argv[1], encoding="utf-8") as fh:
        c = json.load(fh)
    sys.stdout.write(describe(c, argv[2], argv[3]))


if __name__ == "__main__":
    main(sys.argv)
