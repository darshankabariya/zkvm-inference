"""The two lookup tables of SPEC-0003 (section 5.2), computed with decimal arithmetic.

The tables are stored in the weights file, so the file and not this module defines them. They are
computed with Python's decimal module at 50 digits rather than with floating point, so that every
machine writes the same integers.
"""

from decimal import Decimal, getcontext, ROUND_HALF_EVEN

from .forward import EXP_ONE, GELU_IN_FRAC, GELU_OUT_FRAC, Z_FRAC

PI = Decimal("3.14159265358979323846264338327950288419716939937510")
GELU_CUBIC = Decimal("0.044715")      # the constant of GPT-2's activation ("gelu_new")
EXP_ENTRIES = 22 << Z_FRAC            # exp(-u / 2^10) * 2^30 rounds to 0 from u = 22 * 2^10 on
GELU_ENTRIES = 16 << GELU_IN_FRAC     # inputs from -8 up to, not including, 8


def _round(x):
    return int(x.to_integral_value(rounding=ROUND_HALF_EVEN))


def exp_table(n=EXP_ENTRIES):
    """Entry u is the integer nearest to 2^30 * exp(-u / 2^10)."""
    getcontext().prec = 50
    unit = Decimal(1 << Z_FRAC)
    return [_round(Decimal(EXP_ONE) * (-(Decimal(u) / unit)).exp()) for u in range(n)]


def gelu_new(x):
    """0.5 * x * (1 + tanh(sqrt(2 / pi) * (x + 0.044715 * x^3))), in decimal arithmetic."""
    y = (Decimal(2) / PI).sqrt() * (x + GELU_CUBIC * x * x * x)
    e = (2 * y).exp()
    return x * (1 + (e - 1) / (e + 1)) / 2


def gelu_table(n=GELU_ENTRIES):
    """Entry i is the integer nearest to 2^16 * gelu_new((i - n/2) / 2^10)."""
    getcontext().prec = 50
    unit = Decimal(1 << GELU_IN_FRAC)
    out_unit = Decimal(1 << GELU_OUT_FRAC)
    return [_round(out_unit * gelu_new(Decimal(i - n // 2) / unit)) for i in range(n)]
