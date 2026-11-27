//! Constants of the scheme (SPEC-0004, section 3) that are not those of SPEC-0003. `SHIFT_CAP`,
//! `V_MAX`, `GELU_IN_MAX`, `P_BITS` and the functions `act_bits` and `qk_bits` are taken from
//! [`intgpt2_model::consts`].

/// Residual values, in units of 2^-8, are clamped to [-RES_MAX, RES_MAX].
pub const RES_MAX: i64 = (1 << 26) - 1;
/// Every input of an RMSNorm is within [-RN_MAX, RN_MAX].
pub const RN_MAX: i64 = (1 << 26) - 1;
/// The normalised value inside an RMSNorm, in units of 2^-24, is `rshr(x * inv, 38 - h)`.
pub const NRM_SHIFT: u32 = 38;
/// Shift after multiplying a normalised value by a gain: 24 + 16 - 20.
pub const GAIN_SHIFT: u32 = 20;
/// Shift that turns the output of a norm (2^-20) into a residual value (2^-8).
pub const RES_SHIFT: u32 = 12;
/// Bound of an entry of the rotation tables, which are in units of 2^-20.
pub const ROT_MAX: i32 = 1 << 20;
/// The second factor of a hidden value, in units of 2^-12, is clamped to [-UP_MAX, UP_MAX].
pub const UP_MAX: i64 = (1 << 24) - 1;
/// Shift of the product of a GELU value (2^-16) and a second factor (2^-12): hidden values are
/// in units of 2^-16.
pub const HID_SHIFT: u32 = 12;
