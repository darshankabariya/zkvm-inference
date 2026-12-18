//! The layout of the request's commitment, block by block (milestone M37; docs/07-stage4-build-b.md, section 18).
//!
//! The request's segments are split, in the order the statement makes them, into parts ([`Circuit::parts`]): the
//! embedding's; one a block, from its first norm's rows (GPT-2's `ln1 rows`, the rotated decoders' `n1 rows`) to
//! the block's last segment; the head's, from the final norm's rows (`head rows`); last, the exceptions and the
//! five counts of the tables' rows. Each part's segments are laid longest first, those of one length in the order
//! made (as `tensor_verify::layout::Layout::new` lays a whole vector), from a column boundary: a part takes whole
//! columns, and no column holds two parts.
//!
//! A column is 2^`h` cells, `h` = min(24, ceil(log2 of the request's cells)): 2^24 for any request of more cells,
//! as before. The vector committed is 2^`n` cells, `n` = `h` + ceil(log2 of the columns). Every segment is at most
//! a column (GPT-2's template has no box above 2^24, the rotated decoders' boxes are cut there), so each lies in
//! one column, aligned to its length, as the batching needs of every claim's segment.
//!
//! The verifier takes the layout from the statement, which the description and the proof's header fix, and from
//! nothing the prover chooses. A block's columns are its own, whole columns: once the block is made a prover can
//! encode them and take them into the rows' hashes before the later blocks exist, and make them again for the
//! opening; the proof is the same bytes.
//!
//! Until M37 the request's segments were laid as one vector, longest first ([`Layout::new`]); `R`'s layout and
//! each lookup argument's tree are laid so still.
//!
//! [`Circuit::parts`]: crate::circuit::Circuit::parts
use alloc::vec::Vec;

use tensor_verify::layout::{ceil_log2, Layout, HEIGHT_LOG};

use crate::circuit::SegSpec;

/// The request's layout: the segments `segs` in the parts that begin at `parts` (each the first segment of its
/// part, the first 0, in increasing order), each part from a column boundary.
pub fn request(segs: &[SegSpec], parts: &[usize]) -> Layout<usize> {
    assert!(
        parts.first() == Some(&0) && parts.windows(2).all(|w| w[0] < w[1]) && parts.last().is_some_and(|&p| p < segs.len()),
        "the request's parts: from its first segment, in order, none empty"
    );
    let cells: usize = segs.iter().map(|s| 1usize << s.log).sum();
    let h = ceil_log2(cells).min(HEIGHT_LOG);
    let mut out: Vec<(usize, u32, usize)> = Vec::with_capacity(segs.len());
    let mut cols = 0usize;
    for (k, &from) in parts.iter().enumerate() {
        let to = parts.get(k + 1).copied().unwrap_or(segs.len());
        let mut part: Vec<(usize, u32)> = (from..to).map(|i| (i, segs[i].log)).collect();
        // Longest first; the sort is stable, so those of one length keep the order made.
        part.sort_by(|a, b| b.1.cmp(&a.1));
        let mut at = cols << h;
        for (i, log) in part {
            assert!(log <= h, "a segment within a column");
            out.push((i, log, at));
            at += 1usize << log;
        }
        cols = at.div_ceil(1usize << h);
    }
    Layout { segs: out, used: cells, n: h + ceil_log2(cols), h, cols }
}

/// The columns each part takes in a layout made by [`request`], in order.
pub fn part_columns(lay: &Layout<usize>, parts: &[usize]) -> Vec<usize> {
    let mut out = Vec::with_capacity(parts.len());
    for (k, &from) in parts.iter().enumerate() {
        let to = parts.get(k + 1).copied().unwrap_or(usize::MAX);
        let (mut lo, mut hi) = (usize::MAX, 0usize);
        for &(s, log, off) in &lay.segs {
            if s >= from && s < to {
                lo = lo.min(off >> lay.h);
                hi = hi.max((off + (1usize << log) - 1) >> lay.h);
            }
        }
        out.push(if lo == usize::MAX { 0 } else { hi - lo + 1 });
    }
    out
}

/// The parts by the names of their first segments, for the tests: a block's from its first norm's rows (`ln1 rows`,
/// `n1 rows`) after a segment of another name, the head's from `head rows`, the tables' from `exceptions`.
#[cfg(test)]
pub(crate) fn parts_by_name(segs: &[SegSpec]) -> Vec<usize> {
    let mut out = alloc::vec![0];
    for i in 1..segs.len() {
        let (name, prev) = (segs[i].name, segs[i - 1].name);
        if name != prev && ["ln1 rows", "n1 rows", "head rows", "exceptions"].contains(&name) {
            out.push(i);
        }
    }
    out
}

/// What the tests hold of a request's layout: the template's parts are those of [`parts_by_name`], one a block and
/// three more; every segment laid once, aligned to its length, inside one column; each part from a column boundary,
/// in the order made, its segments longest first; the vector's length. Returns the columns of each part.
#[cfg(test)]
pub(crate) fn holds(segs: &[SegSpec], parts: &[usize], layers: usize) -> Vec<usize> {
    assert_eq!(parts, parts_by_name(segs), "the parts the template marks are those of the names");
    assert_eq!(parts.len(), layers + 3, "the embedding's, one a block, the head's, the tables'");
    let lay = request(segs, parts);
    let mut seen = alloc::vec![false; segs.len()];
    let mut last_col = 0usize;
    for (k, &from) in parts.iter().enumerate() {
        let to = parts.get(k + 1).copied().unwrap_or(segs.len());
        let mine: Vec<&(usize, u32, usize)> = lay.segs.iter().filter(|x| x.0 >= from && x.0 < to).collect();
        assert_eq!(mine.len(), to - from);
        assert_eq!(mine[0].2, last_col << lay.h, "part {k} from a column boundary");
        assert!(mine.windows(2).all(|w| w[0].1 > w[1].1 || (w[0].1 == w[1].1 && w[0].0 < w[1].0)), "longest first");
        for &&(s, log, off) in &mine {
            assert!(!seen[s]);
            seen[s] = true;
            assert_eq!(log, segs[s].log);
            assert_eq!(off % (1usize << log), 0, "aligned to its length");
            assert_eq!(off >> lay.h, (off + (1usize << log) - 1) >> lay.h, "inside one column");
        }
        let end = mine.iter().map(|x| x.2 + (1usize << x.1)).max().expect("a segment");
        last_col = end.div_ceil(1usize << lay.h);
    }
    assert!(seen.iter().all(|&s| s));
    assert_eq!(lay.cols, last_col);
    assert!(lay.cols << lay.h <= 1usize << lay.n && lay.cols << lay.h > 1usize << (lay.n - 1).max(lay.h) >> 1);
    part_columns(&lay, parts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    fn segs(logs: &[u32]) -> Vec<SegSpec> {
        logs.iter().map(|&log| SegSpec { name: "s", log }).collect()
    }

    #[test]
    fn each_part_starts_a_column_and_its_segments_go_longest_first() {
        // Three parts of a vector of more than 2^24 cells: columns of 2^24.
        let s = segs(&[20, 24, 3, 22, 22, 24, 0, 5]);
        let lay = request(&s, &[0, 3, 6]);
        assert_eq!(lay.h, 24);
        // Part 0: 2^24, 2^20, 2^3 in two columns; part 1 from column 2: 2^24, 2^22, 2^22; part 2 from column 4.
        let at = |i: usize| lay.segs.iter().find(|x| x.0 == i).expect("laid").2;
        assert_eq!((at(1), at(0), at(2)), (0, 1 << 24, (1 << 24) + (1 << 20)));
        assert_eq!((at(5), at(3), at(4)), (2 << 24, 3 << 24, (3 << 24) + (1 << 22)));
        assert_eq!((at(7), at(6)), (4 << 24, (4 << 24) + 32));
        assert_eq!((lay.cols, lay.n), (5, 27));
        assert_eq!(part_columns(&lay, &[0, 3, 6]), vec![2, 2, 1]);
        assert_eq!(lay.used, s.iter().map(|x| 1usize << x.log).sum::<usize>());
        for &(_, log, off) in &lay.segs {
            assert_eq!(off % (1 << log), 0, "aligned to its length");
            assert_eq!(off >> 24, (off + (1 << log) - 1) >> 24, "inside one column");
        }
    }

    #[test]
    fn a_request_of_one_column_or_less_keeps_its_height() {
        // 2^9 + 2^10 + 2^3 + 2^8 cells, below 2^11: columns of 2^11, one a part.
        let lay = request(&segs(&[9, 10, 3, 8]), &[0, 2]);
        assert_eq!((lay.h, lay.cols, lay.n), (11, 2, 12));
        assert_eq!(lay.segs, vec![(1, 10, 0), (0, 9, 1024), (3, 8, 2048), (2, 3, 2304)]);
    }

    #[test]
    #[should_panic(expected = "the request's parts")]
    fn an_empty_part_is_refused() {
        request(&segs(&[3, 4]), &[0, 2]);
    }
}
