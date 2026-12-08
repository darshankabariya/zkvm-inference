//! The committed values. A column holds 2^n places and is zero outside its boxes (tensor-model's `circuit`); a
//! box is a segment of its commitment. [`Locator`] finds the box and the entry of a place; [`Laid`] is a
//! commitment's vector with every segment at its offset; [`input`] gives a domain's input over the domain's
//! variables, summed over the variables that the input's map sums over.
use rayon::prelude::*;
use tensor_model::circuit::{At, Col};
use tensor_prove::poly::PAR;
use tensor_verify::field::Gl;
use tensor_verify::layout::Layout;

/// A box of a column: the bits its fixed variables must have, its segment, and its variables as runs of
/// neighbouring ones (from, length, place in the segment's index).
#[derive(Clone, Debug)]
struct BoxAt {
    mask: usize,
    val: usize,
    seg: usize,
    runs: Vec<(u32, u32, u32)>,
}

/// Finds a column's places in its boxes.
#[derive(Clone, Debug)]
pub struct Locator {
    boxes: Vec<BoxAt>,
}

impl Locator {
    pub fn new(col: &Col) -> Locator {
        let boxes = col
            .boxes
            .iter()
            .map(|b| {
                let (mut mask, mut val) = (0usize, 0usize);
                for &(k, bit) in &b.fixed {
                    mask |= 1 << k;
                    val |= (bit as usize) << k;
                }
                let mut runs: Vec<(u32, u32, u32)> = Vec::new();
                for (p, &k) in b.vars.iter().enumerate() {
                    match runs.last_mut() {
                        Some(r) if r.0 + r.1 == k => r.1 += 1,
                        _ => runs.push((k, 1, p as u32)),
                    }
                }
                BoxAt { mask, val, seg: b.seg, runs }
            })
            .collect();
        Locator { boxes }
    }

    /// The segment and the entry of place `i`, if it is in a box.
    #[inline(always)]
    pub fn find(&self, i: usize) -> Option<(usize, usize)> {
        for b in &self.boxes {
            if i & b.mask == b.val {
                let mut at = 0usize;
                for &(from, len, to) in &b.runs {
                    at |= ((i >> from) & ((1usize << len) - 1)) << to;
                }
                return Some((b.seg, at));
            }
        }
        None
    }
}

/// A commitment's vector, each segment at its offset, and the offsets.
pub struct Laid {
    pub vec: Vec<Gl>,
    pub off: Vec<usize>,
    pub logs: Vec<u32>,
}

impl Laid {
    /// The vector of `segs` laid out by `lay`; each segment is dropped once copied.
    pub fn new(lay: &Layout<usize>, segs: Vec<Vec<Gl>>) -> Laid {
        let mut vec = vec![Gl::ZERO; 1usize << lay.n];
        let mut off = vec![usize::MAX; segs.len()];
        let mut logs = vec![0u32; segs.len()];
        let mut segs: Vec<Option<Vec<Gl>>> = segs.into_iter().map(Some).collect();
        for &(s, log, o) in &lay.segs {
            let src = segs[s].take().expect("a segment once");
            assert_eq!(src.len(), 1usize << log, "segment {s} has its length");
            vec[o..o + src.len()].copy_from_slice(&src);
            off[s] = o;
            logs[s] = log;
        }
        Laid { vec, off, logs }
    }

    #[inline(always)]
    pub fn seg(&self, s: usize) -> &[Gl] {
        &self.vec[self.off[s]..self.off[s] + (1usize << self.logs[s])]
    }

    pub fn seg_mut(&mut self, s: usize) -> &mut [Gl] {
        let (o, n) = (self.off[s], 1usize << self.logs[s]);
        &mut self.vec[o..o + n]
    }
}

/// Reads columns, the request's or `R`'s: each segment's values and each column's places.
pub struct Reader<'a> {
    pub segs: Vec<&'a [Gl]>,
    pub locs: &'a [Locator],
}

impl<'a> Reader<'a> {
    /// From segments held one by one.
    pub fn of(segs: &'a [Vec<Gl>], locs: &'a [Locator]) -> Reader<'a> {
        Reader { segs: segs.iter().map(|v| &v[..]).collect(), locs }
    }
    /// From a vector laid out.
    pub fn laid(laid: &'a Laid, locs: &'a [Locator]) -> Reader<'a> {
        Reader { segs: (0..laid.off.len()).map(|s| laid.seg(s)).collect(), locs }
    }
    /// Column `c` at place `i`.
    #[inline(always)]
    pub fn get(&self, c: usize, i: usize) -> Gl {
        match self.locs[c].find(i) {
            Some((s, at)) => self.segs[s][at],
            None => Gl::ZERO,
        }
    }
    #[inline(always)]
    pub fn seg(&self, s: usize) -> &'a [Gl] {
        self.segs[s]
    }
}

/// The places of a column that a map reads: for each value `y` of the map's domain variables (`lo..hi`, in
/// order), the place with the map's fixed bits; and the offsets of the variables summed over.
pub fn map_places(map: &[At]) -> (u32, u32, Vec<usize>, Vec<usize>) {
    let vs: Vec<(usize, u32)> = map.iter().enumerate().filter_map(|(i, a)| if let At::V(k) = *a { Some((i, k)) } else { None }).collect();
    let lo = vs.first().map_or(0, |v| v.1);
    let hi = vs.last().map_or(0, |v| v.1 + 1);
    assert_eq!((hi - lo) as usize, vs.len(), "an input over neighbouring variables");
    let fixed: usize = map.iter().enumerate().map(|(i, a)| if *a == At::Bit(true) { 1 << i } else { 0 }).sum();
    let base: Vec<usize> = (0..1usize << vs.len())
        .map(|y| vs.iter().fold(fixed, |acc, &(i, k)| acc | ((y >> (k - lo)) & 1) << i))
        .collect();
    let halves: Vec<usize> = map.iter().enumerate().filter(|(_, a)| **a == At::Half).map(|(i, _)| i).collect();
    let sums: Vec<usize> = (0..1usize << halves.len()).map(|h| halves.iter().enumerate().fold(0, |acc, (p, &i)| acc | ((h >> p) & 1) << i)).collect();
    (lo, hi, base, sums)
}

/// A column's values through a map, over the map's domain variables `lo..hi`: `(lo, hi, values)`.
pub fn input(r: &Reader, c: usize, map: &[At]) -> (u32, u32, Vec<Gl>) {
    let (lo, hi, base, sums) = map_places(map);
    let f = |y: usize| -> Gl {
        let b = base[y];
        sums.iter().fold(Gl::ZERO, |acc, &h| acc.add(r.get(c, b | h)))
    };
    let vals: Vec<Gl> = if base.len() * sums.len() >= PAR { (0..base.len()).into_par_iter().map(f).collect() } else { (0..base.len()).map(f).collect() };
    (lo, hi, vals)
}
