"""The rotation tables of SPEC-0004 (sections 4.6 and 8), computed with decimal arithmetic.

`ROT_COS[t][i]` is the integer nearest to 2^20 * cos(t * theta^(-2i / d_head)), `ROT_SIN` the same with
the sine. Like the exp and GELU tables of SPEC-0003 (`tables` one folder up, which this specification
takes unchanged) they are computed with Python's decimal module and not with floating point, so that
every machine writes the same integers. The tables are stored in the weights file; the file defines them.
"""

from decimal import Decimal, getcontext, ROUND_HALF_EVEN

from ..tables import exp_table, gelu_table  # noqa: F401  (the tables of SPEC-0003, unchanged)

ROT_FRAC = 20
DIGITS = 60
# pi to 70 digits; the angles here stay below 10^5, so reducing them by 2 pi keeps over 50 digits.
PI = Decimal("3.141592653589793238462643383279502884197169399375105820974944592307816")


def _round(x):
    return int(x.to_integral_value(rounding=ROUND_HALF_EVEN))


def _cos_sin(x):
    """cos and sin of a Decimal, by their series after reducing the angle to [-pi, pi]."""
    two_pi = 2 * PI
    x = x - two_pi * (x / two_pi).to_integral_value(rounding=ROUND_HALF_EVEN)
    x2 = x * x
    cos, sin = Decimal(1), x
    term_c, term_s = Decimal(1), x
    tiny = Decimal(10) ** -(DIGITS - 5)
    n = 0
    while True:
        n += 1
        term_c = -term_c * x2 / ((2 * n - 1) * (2 * n))
        term_s = -term_s * x2 / ((2 * n) * (2 * n + 1))
        cos += term_c
        sin += term_s
        if abs(term_c) < tiny and abs(term_s) < tiny:
            return cos, sin


def rot_tables(n_ctx, d_head, theta):
    """(cos, sin): two lists of n_ctx rows of d_head / 2 integers. `theta` may be a float or an int: it
    is taken as the decimal number that `repr` prints for it."""
    getcontext().prec = DIGITS
    base = Decimal(repr(theta)) if not isinstance(theta, int) else Decimal(theta)
    ln = base.ln()
    freq = [(-(Decimal(2 * i) / Decimal(d_head)) * ln).exp() for i in range(d_head // 2)]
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
