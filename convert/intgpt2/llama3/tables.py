"""The tables of SPEC-0005 (sections 4.6, 4.8 and 8), computed with decimal arithmetic.

`SILU[i]` is the integer nearest to 2^16 * silu((i - n/2) / 2^10), silu(x) = x / (1 + e^-x), for the n = 32,768
inputs from -16 up to 16. `ROT_COS[t][i]` is the integer nearest to 2^20 * cos(t * w_i) and `ROT_SIN` the same with
the sine, `w_i` the frequency of pair `i` by Llama 3's rule (section 8). `EXP` is SPEC-0003's, unchanged. Like the
tables of SPEC-0003 and SPEC-0004 they are computed with Python's decimal module and not with floating point, so
that every machine writes the same integers; the weights file stores them, and the file defines them.
"""

from decimal import Decimal, getcontext, ROUND_HALF_EVEN

from ..tables import exp_table  # noqa: F401  (the table of SPEC-0003, unchanged)
from ..gemma3.tables import DIGITS, PI, ROT_FRAC, _cos_sin

SILU_IN_FRAC = 10
SILU_OUT_FRAC = 16
SILU_ENTRIES = 32 << SILU_IN_FRAC      # inputs from -16 up to, not including, 16


def _round(x):
    return int(x.to_integral_value(rounding=ROUND_HALF_EVEN))


def _dec(v):
    """A number of config.json as the decimal number that `repr` prints for it."""
    return Decimal(v) if isinstance(v, int) else Decimal(repr(v))


def silu(x):
    """x / (1 + e^-x), in decimal arithmetic."""
    return x / (1 + (-x).exp())


def silu_value(i, n=SILU_ENTRIES):
    """The integer nearest to 2^16 * silu((i - n/2) / 2^10), for any integer i (inside the table or not)."""
    getcontext().prec = 50
    return _round(Decimal(1 << SILU_OUT_FRAC) * silu(Decimal(i - n // 2) / Decimal(1 << SILU_IN_FRAC)))


def silu_table(n=SILU_ENTRIES):
    """Entry i is the integer nearest to 2^16 * silu((i - n/2) / 2^10)."""
    getcontext().prec = 50
    unit, out = Decimal(1 << SILU_IN_FRAC), Decimal(1 << SILU_OUT_FRAC)
    return [_round(out * silu(Decimal(i - n // 2) / unit)) for i in range(n)]


def frequencies(d_head, theta, rule=None):
    """The angle per position of each pair, as Decimals: f_i = theta^(-2i / d_head), and with `rule` (a dict with
    factor, low_freq_factor, high_freq_factor and original_max_position_embeddings) Llama 3's change of them
    (SPEC-0005, section 8; `_compute_llama3_parameters` of transformers 5.24.0)."""
    getcontext().prec = DIGITS
    ln = _dec(theta).ln()
    out = []
    for i in range(d_head // 2):
        f = (-(Decimal(2 * i) / Decimal(d_head)) * ln).exp()
        if rule is not None:
            factor, low, high = (_dec(rule[k]) for k in ("factor", "low_freq_factor", "high_freq_factor"))
            n = _dec(rule["original_max_position_embeddings"])
            wavelen = 2 * PI / f
            if wavelen < n / high:
                pass
            elif wavelen > n / low:
                f = f / factor
            else:
                u = (n / wavelen - low) / (high - low)
                f = (1 - u) * f / factor + u * f
        out.append(f)
    return out


def rot_tables(n_ctx, d_head, theta, rule=None):
    """(cos, sin): two lists of n_ctx rows of d_head / 2 integers."""
    freq = frequencies(d_head, theta, rule)
    getcontext().prec = DIGITS
    unit = Decimal(1 << ROT_FRAC)
    cos, sin = [], []
    for t in range(n_ctx):
        row_c, row_s = [], []
        for f in freq:
            c, s = _cos_sin(Decimal(t) * f)
            row_c.append(_round(unit * c))
            row_s.append(_round(unit * s))
        cos.append(row_c)
        sin.append(row_s)
    return cos, sin
