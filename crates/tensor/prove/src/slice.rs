//! The file of one slice's data (milestone M15): the weights of block 0 the slice uses, the input of
//! product 5 on `T` positions and the outputs `u` the integer model gives. `tensor data` (crates/tensor-host)
//! writes it from the integer weights file and a prompt; the prover's runs and the counting run
//! (`examples/counts.rs`) read it, so that neither needs the model or SP1. Files under `out/` only: it
//! holds weights of GPT-2 and is never tracked.
//!
//! Little-endian throughout:
//!
//! | Bytes | What |
//! |---|---|
//! | 8 | `M15SLICE` |
//! | 4, 4, 4 | version 1, `log_t`, `FC_K` |
//! | 3,072 x 768 | `FC_W`, one byte a weight, row after row |
//! | 4 x 3,072, 4 x 3,072 | `FC_M`, `FC_B` |
//! | 4 x 16,384 | `GELU` |
//! | 4 x 768 T, 4 x T | `a`, `s` |
//! | 8 x 3,072 T | `u` |
use crate::witness::{Input, Weights};
use tensor_verify::layout::{D, F, MAX_LOG_T, N_GELU_LOG};

const MAGIC: &[u8; 8] = b"M15SLICE";
const VERSION: u32 = 1;

/// The slice's statement: its weights, its input and the outputs the integer model gives.
pub struct Slice {
    pub weights: Weights,
    pub input: Input,
    pub u: Vec<i64>,
}

pub fn write(s: &Slice) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    for v in [VERSION, s.input.log_t, s.weights.fc_k] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out.extend(s.weights.fc_w.iter().map(|&x| x as u8));
    for v in s.weights.fc_m.iter().chain(&s.weights.fc_b).chain(&s.weights.gelu).chain(&s.input.a) {
        out.extend_from_slice(&v.to_le_bytes());
    }
    for v in &s.input.s {
        out.extend_from_slice(&v.to_le_bytes());
    }
    for v in &s.u {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

struct Bytes<'a>(&'a [u8]);

impl<'a> Bytes<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        if self.0.len() < n {
            return Err("the slice file ends early".into());
        }
        let (head, rest) = self.0.split_at(n);
        self.0 = rest;
        Ok(head)
    }
    fn u32s(&mut self, n: usize) -> Result<Vec<u32>, String> {
        Ok(self.take(4 * n)?.chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect())
    }
    fn i32s(&mut self, n: usize) -> Result<Vec<i32>, String> {
        Ok(self.u32s(n)?.into_iter().map(|v| v as i32).collect())
    }
}

pub fn read(bytes: &[u8]) -> Result<Slice, String> {
    let mut b = Bytes(bytes);
    if b.take(8)? != MAGIC {
        return Err("not a slice file".into());
    }
    let head = b.u32s(3)?;
    if head[0] != VERSION {
        return Err(format!("slice file version {}", head[0]));
    }
    let (log_t, fc_k) = (head[1], head[2]);
    if log_t > MAX_LOG_T {
        return Err(format!("log_t {log_t}"));
    }
    let t = 1usize << log_t;
    let fc_w = b.take(F * D)?.iter().map(|&x| x as i8).collect();
    let fc_m = b.i32s(F)?;
    let fc_b = b.i32s(F)?;
    let gelu = b.i32s(1 << N_GELU_LOG)?;
    let a = b.i32s(t * D)?;
    let s = b.u32s(t)?;
    let u = b.take(8 * t * F)?.chunks_exact(8).map(|c| i64::from_le_bytes(c.try_into().unwrap())).collect();
    if !b.0.is_empty() {
        return Err("bytes after the slice".into());
    }
    let weights = Weights { fc_w, fc_m, fc_b, fc_k, gelu };
    let input = Input { log_t, a, s };
    weights.check();
    input.check();
    Ok(Slice { weights, input, u })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synthetic::{input, weights};

    #[test]
    fn a_slice_file_reads_back_as_written() {
        let s = Slice { weights: weights(3), input: input(4, 1), u: (0..2 * F as i64).map(|x| x * 64 - 5).collect() };
        let bytes = write(&s);
        let back = read(&bytes).expect("a slice file");
        assert_eq!(write(&back), bytes);
        assert!(read(&bytes[..bytes.len() - 1]).is_err());
        let mut longer = bytes.clone();
        longer.push(0);
        assert!(read(&longer).is_err());
    }
}
