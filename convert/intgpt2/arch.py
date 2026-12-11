"""Which integer model a weights file is: the integer GPT-2 of SPEC-0003, the integer Gemma 3 of SPEC-0004 or the
integer Llama 3 of SPEC-0005.

The first eight bytes of a weights file, its magic, name the specification it follows. The commands that
run a model on token ids (`run`, `fidelity`) take any weights file and find here the code that reads it
and the forward pass that goes with it; they need no option that names the model.
"""

from . import forward, weights
from .gemma3 import forward as gemma3_forward, weights as gemma3_weights
from .llama3 import forward as llama3_forward, weights as llama3_weights


class Arch:
    def __init__(self, name, weights_module, forward_module, config_keys):
        self.name = name
        self.weights = weights_module
        self.forward = forward_module
        self.config_keys = config_keys          # the header fields a `config` line prints, in order

    @property
    def semantics_id(self):
        return self.weights.SEMANTICS_ID


GPT2 = Arch("gpt2", weights, forward, ("n_layer", "n_head", "n_embd", "n_ctx", "vocab", "d_mlp"))
GEMMA3 = Arch("gemma3", gemma3_weights, gemma3_forward,
              ("n_layer", "n_head", "n_kv_head", "d_head", "n_embd", "n_ctx", "vocab", "d_mlp", "window"))
LLAMA3 = Arch("llama3", llama3_weights, llama3_forward,
              ("n_layer", "n_head", "n_kv_head", "d_head", "n_embd", "n_ctx", "vocab", "d_mlp", "tied"))
BY_MAGIC = {a.weights.MAGIC: a for a in (GPT2, GEMMA3, LLAMA3)}


def of_file(path):
    """The architecture of the weights file at `path`, by its magic."""
    with open(path, "rb") as f:
        magic = f.read(8)
    if magic not in BY_MAGIC:
        raise ValueError("invalid weights file: magic")
    return BY_MAGIC[magic]


def load(path):
    """(architecture, cfg, arrays, model) for the weights file at `path`."""
    arch = of_file(path)
    cfg, arrays = arch.weights.read(path)
    return arch, cfg, arrays, arch.forward.Model(cfg, arrays)
