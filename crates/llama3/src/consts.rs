//! Constants of the scheme (SPEC-0005, section 3). `RES_MAX`, `SHIFT_CAP`, `V_MAX`, `GELU_IN_MAX` (here the bound
//! of the activation's input), `P_BITS` and the functions `act_bits` and `qk_bits` are taken from
//! [`intgpt2_model::consts`]; `UP_MAX`, `HID_SHIFT` and `ROT_MAX` from [`intgemma3_model::consts`].

pub use intgemma3_model::consts::{HID_SHIFT, ROT_MAX, UP_MAX};
pub use intgpt2_model::consts::{GELU_IN_MAX as ACT_IN_MAX, RES_MAX};
