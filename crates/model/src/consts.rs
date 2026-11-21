//! Constants of the scheme (SPEC-0003, section 3).

/// Residual stream: units of 2^-10.
pub const RES_FRAC: u32 = 10;
/// Residual values are clamped to [-RES_MAX, RES_MAX].
pub const RES_MAX: i64 = (1 << 24) - 1;
/// Normalised values inside LayerNorm: units of 2^-14.
pub const NRM_FRAC: u32 = 14;
/// Shift after multiplying a normalised value by a gain: 14 + 14 - 20.
pub const LN_GAIN_SHIFT: u32 = 8;
/// Largest dynamic shift of an activation.
pub const SHIFT_CAP: u32 = 30;
/// Activations entering a linear layer have at most this many bits.
pub const ACT_BITS_MAX: u32 = 14;
/// Queries and keys have at most this many bits.
pub const QK_BITS_MAX: u32 = 12;
/// Values are clamped to [-V_MAX, V_MAX].
pub const V_MAX: i64 = (1 << 14) - 1;
/// Exp table entry for 0.
pub const EXP_ONE: i32 = 1 << 30;
/// Attention weights: units of 2^-16; a row sums to at most 2^16.
pub const P_BITS: u32 = 16;
/// The GELU input is clamped to [-GELU_IN_MAX, GELU_IN_MAX], in units of 2^-10.
pub const GELU_IN_MAX: i64 = 1 << 24;
/// Left shift that turns a GELU input (2^-10) into a GELU output (2^-16).
pub const GELU_ID_SHIFT: u32 = 6;

/// Bits of an activation entering a linear layer with `n` inputs: the largest b <= 14 with
/// n * 128 * (2^b - 1) <= 2^31 - 1. With it a product of such activations and int8 weights fits
/// int32 whatever the weights are.
pub fn act_bits(n: usize) -> u32 {
    let mut b = ACT_BITS_MAX;
    while b > 1 && (n as i64) * 128 * ((1i64 << b) - 1) > i32::MAX as i64 {
        b -= 1;
    }
    b
}

/// Bits of a query or key entry: the largest b <= 12 with d_head * (2^b - 1)^2 <= 2^31 - 1.
pub fn qk_bits(d_head: usize) -> u32 {
    let mut b = QK_BITS_MAX;
    while b > 1 && (d_head as i64) * ((1i64 << b) - 1) * ((1i64 << b) - 1) > i32::MAX as i64 {
        b -= 1;
    }
    b
}
