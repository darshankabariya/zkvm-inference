#![no_std]
// Kernels for counting RISC-V instructions per multiply-accumulate (MAC).
// int8 weights times int8 activations, exact int32 accumulation (W8A8 linear layer).

/// K1: plain dot product, slices (bounds checks removed by zip).
#[no_mangle]
#[inline(never)]
pub fn dot_i8(w: &[i8], x: &[i8]) -> i32 {
    let mut acc: i32 = 0;
    for (a, b) in w.iter().zip(x.iter()) {
        acc = acc.wrapping_add((*a as i32).wrapping_mul(*b as i32));
    }
    acc
}

/// K2: matrix times vector, row-major weights, one int32 output per row.
#[no_mangle]
#[inline(never)]
pub fn matvec_i8(w: &[i8], x: &[i8], y: &mut [i32]) {
    let cols = x.len();
    for (row, out) in w.chunks_exact(cols).zip(y.iter_mut()) {
        let mut acc: i32 = 0;
        for (a, b) in row.iter().zip(x.iter()) {
            acc = acc.wrapping_add((*a as i32).wrapping_mul(*b as i32));
        }
        *out = acc;
    }
}

/// K3: hand-unrolled by 8 with fixed-size chunks (what a careful guest author writes).
#[no_mangle]
#[inline(never)]
pub fn dot_i8_unrolled8(w: &[i8], x: &[i8]) -> i32 {
    let mut acc: i32 = 0;
    let mut wc = w.chunks_exact(8);
    let mut xc = x.chunks_exact(8);
    for (a, b) in (&mut wc).zip(&mut xc) {
        acc = acc
            .wrapping_add((a[0] as i32) * (b[0] as i32))
            .wrapping_add((a[1] as i32) * (b[1] as i32))
            .wrapping_add((a[2] as i32) * (b[2] as i32))
            .wrapping_add((a[3] as i32) * (b[3] as i32))
            .wrapping_add((a[4] as i32) * (b[4] as i32))
            .wrapping_add((a[5] as i32) * (b[5] as i32))
            .wrapping_add((a[6] as i32) * (b[6] as i32))
            .wrapping_add((a[7] as i32) * (b[7] as i32));
    }
    for (a, b) in wc.remainder().iter().zip(xc.remainder().iter()) {
        acc = acc.wrapping_add((*a as i32) * (*b as i32));
    }
    acc
}

/// K4: packed dot product for a 64-bit machine (RV64).
/// Each u64 holds three offset-binary bytes (value + 128, in 0..=255) at bit offsets
/// 0, 21, 42; the activation word is packed in reverse order (x2, x1, x0), so the
/// coefficient at bit 42 of the product is sum_{k<3} (w_k+128)(x_k+128), at most
/// 3*255*255 = 195,075. The coefficient at bit 63 would pollute bit 63, so the field
/// is 21 bits (42..=62): at most 10 products may be added before extraction
/// (10*195,075 = 1,950,750 < 2^21 = 2,097,152; the lower coefficients stay below
/// 2^21 as well: 10*2*65,025 = 1,300,500). This kernel adds 8, then shifts and masks.
/// The caller removes the offsets with the row sum and the vector sum (see `unbias`).
pub const PACK_SHIFT: u32 = 21;
pub const GROUP: usize = 8;

#[no_mangle]
#[inline(never)]
pub fn dot_packed3_u64(w: &[u64], x: &[u64]) -> u64 {
    let mut total: u64 = 0;
    let mut wc = w.chunks_exact(GROUP);
    let mut xc = x.chunks_exact(GROUP);
    for (a, b) in (&mut wc).zip(&mut xc) {
        let mut acc: u64 = 0;
        let mut i = 0;
        while i < GROUP {
            acc = acc.wrapping_add(a[i].wrapping_mul(b[i]));
            i += 1;
        }
        total = total.wrapping_add((acc << 1) >> 43);
    }
    for (a, b) in wc.remainder().iter().zip(xc.remainder().iter()) {
        total = total.wrapping_add((a.wrapping_mul(*b) << 1) >> 43);
    }
    total
}

/// Pack three int8 weights (w0, w1, w2) into one word.
pub fn pack_w(v: [i8; 3]) -> u64 {
    let b = |t: i8| (t as i64 + 128) as u64;
    b(v[0]) | (b(v[1]) << PACK_SHIFT) | (b(v[2]) << (2 * PACK_SHIFT))
}
/// Pack three int8 activations in reverse order.
pub fn pack_x(v: [i8; 3]) -> u64 {
    let b = |t: i8| (t as i64 + 128) as u64;
    b(v[2]) | (b(v[1]) << PACK_SHIFT) | (b(v[0]) << (2 * PACK_SHIFT))
}
/// Remove the offsets: sum (w+128)(x+128) = sum wx + 128 sum w + 128 sum x + n*16384.
pub fn unbias(packed_total: u64, sum_w: i64, sum_x: i64, n: i64) -> i64 {
    packed_total as i64 - 128 * sum_w - 128 * sum_x - n * 16384
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::vec::Vec;

    fn lcg(s: &mut u64) -> i8 {
        *s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (*s >> 33) as i8
    }

    #[test]
    fn packed_matches_plain() {
        let mut seed = 20261120u64;
        for &n in &[3usize, 24, 48, 4095, 4098, 14337] {
            for mode in 0..3 {
                let n3 = n - n % 3;
                let (mut w, mut x) = (Vec::new(), Vec::new());
                for _ in 0..n3 {
                    let (a, b) = match mode {
                        0 => (lcg(&mut seed), lcg(&mut seed)),
                        1 => (-128i8, -128i8), // largest offset products are 0*0; check extremes
                        _ => (127i8, 127i8),   // offset value 255 everywhere: the overflow worst case
                    };
                    w.push(a);
                    x.push(b);
                }
                let plain: i64 = w.iter().zip(&x).map(|(a, b)| *a as i64 * *b as i64).sum();
                let wp: Vec<u64> = w.chunks(3).map(|c| pack_w([c[0], c[1], c[2]])).collect();
                let xp: Vec<u64> = x.chunks(3).map(|c| pack_x([c[0], c[1], c[2]])).collect();
                let sw: i64 = w.iter().map(|v| *v as i64).sum();
                let sx: i64 = x.iter().map(|v| *v as i64).sum();
                let got = unbias(dot_packed3_u64(&wp, &xp), sw, sx, n3 as i64);
                assert_eq!(got, plain, "n={n3} mode={mode}");
                assert_eq!(dot_i8(&w, &x) as i64, plain);
                assert_eq!(dot_i8_unrolled8(&w, &x) as i64, plain);
            }
        }
    }
}
