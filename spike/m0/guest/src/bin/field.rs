//! M0 spike guest: one multiply-accumulate loop in the field 2^61 - 1 (open question Q2).
//!
//! Input stream: a `u32` loop selector, a `u32` count `n`, then four buffers that are the same in
//! every run: `a` and `r` (field elements, 8 bytes each, little endian), `w` (int8, 1 byte each)
//! and `y` (int32, 4 bytes each, little endian). The guest runs the selected loop over the first
//! `n` elements and commits the result (two results for selector 6, which uses `a` as a second
//! challenge vector).
//!
//! Running the same selector with `n = 0` and with `n = N` and subtracting the two cycle counts
//! leaves the cost of `N` multiply-accumulates: everything else in the program is identical.
#![no_main]
sp1_zkvm::entrypoint!(main);

use sp1_zkvm::io;

/// View an input buffer as a slice of a wider integer type, without copying.
/// `read_vec` returns 8-byte aligned buffers, so the prefix and suffix are empty.
fn cast<T: Copy>(bytes: &[u8]) -> &[T] {
    // SAFETY: every bit pattern is a valid u64, i32 or i8, and the alignment is checked below.
    let (head, body, tail) = unsafe { bytes.align_to::<T>() };
    assert!(
        head.is_empty() && tail.is_empty(),
        "input buffer is not aligned"
    );
    body
}

pub fn main() {
    let selector = io::read::<u32>();
    let n = io::read::<u32>() as usize;
    let a_bytes = io::read_vec();
    let r_bytes = io::read_vec();
    let w_bytes = io::read_vec();
    let y_bytes = io::read_vec();

    let a = &cast::<u64>(&a_bytes)[..n];
    let r = &cast::<u64>(&r_bytes)[..n];
    let w = &cast::<i8>(&w_bytes)[..n];
    let y = &cast::<i32>(&y_bytes)[..n];

    if selector == 6 {
        // Two challenge vectors in one pass; `a` serves as the second one.
        let (first, second) = m0_field::mac_i8f2_lazy(w, r, a);
        io::commit(&first);
        io::commit(&second);
        return;
    }
    let result = match selector {
        0 => m0_field::mac_ff_each(a, r),
        1 => m0_field::mac_ff_lazy(a, r),
        2 => m0_field::mac_i8f_each(w, r),
        3 => m0_field::mac_i8f_lazy(w, r),
        4 => m0_field::mac_i32f_each(y, r),
        5 => m0_field::mac_i32f_lazy(y, r),
        _ => panic!("unknown selector"),
    };
    io::commit(&result);
}
