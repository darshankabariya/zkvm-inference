//! `native_many` (milestone M26) against `Native`: SP1's permutation applied to many states in one call gives,
//! state for state, what it gives of each alone. Run with `-- --nocapture --ignored` for the time of each.
use std::time::Instant;

use tensor_host::{native_many, native_width, Native};
use tensor_verify::sponge::{Perm16, Q};

fn states(n: usize) -> Vec<[u32; 16]> {
    let word = |i: u64| {
        let mut x = i.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03;
        x ^= x >> 29;
        x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        ((x ^ (x >> 32)) % Q as u64) as u32
    };
    (0..n as u64).map(|i| core::array::from_fn(|k| word(16 * i + k as u64))).collect()
}

fn one_by_one(states: &mut [[u32; 16]]) {
    let mut p = Native::default();
    for s in states {
        *p.state() = *s;
        p.permute();
        *s = *p.state();
    }
}

#[test]
fn many_states_as_each_alone() {
    // Lengths that are and are not multiples of the packed width, and the edges of the field.
    for n in [0usize, 1, 2, 3, 4, 5, 7, 8, 15, 16, 17, 31, 33, 100, 1024, 1027] {
        let mut a = states(n);
        if n > 2 {
            a[0] = [0; 16];
            a[1] = [Q - 1; 16];
        }
        let mut b = a.clone();
        one_by_one(&mut a);
        native_many(&mut b);
        assert_eq!(a, b, "{n} states");
        assert!(b.iter().flatten().all(|&v| v < Q), "an element is not below the modulus");
    }
}

#[test]
#[ignore = "a timing, not a check"]
fn the_time_of_each() {
    let n = 1 << 20;
    let mut a = states(n);
    let mut b = a.clone();
    let t0 = Instant::now();
    one_by_one(&mut a);
    let one = t0.elapsed();
    let t0 = Instant::now();
    native_many(&mut b);
    let many = t0.elapsed();
    assert_eq!(a, b);
    println!(
        "RESULT native_many states={n} width={} one_by_one_ns={:.1} many_ns={:.1}",
        native_width(),
        one.as_nanos() as f64 / n as f64,
        many.as_nanos() as f64 / n as f64
    );
}
