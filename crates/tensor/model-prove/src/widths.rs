//! The width at which a card holds each value of a request (milestone M38): a class fixed by the value's form,
//! never by the value. A committed segment takes the class of the column it belongs to, in the kind of the domain
//! that owns the column ([`Statement::cols`]). A product's output takes the class of the input it is to its domain.
//! A segment of `R` takes the class of its array in the weights file. The card packs each value at its class and
//! counts the values outside it. One outside is an error naming the kind and the column; no value is cut short.
//!
//! | Class | Code | Holds | Values of this class |
//! |---|---|---|---|
//! | `I8` | 1 | -128 to 127 | flags (-1, 0 or 1, [`flag`]) and marks (0 or 1) |
//! | `U16` | 2 | 0 to 2^16 - 1 | a rounding's five cells ([`round`]); the cells of a clamp ([`clamp_small`], [`clamp_wide`]), of Quantise ([`quantise`]) and of a number in limbs ([`nonneg`]), each range-checked to at most 16 bits |
//! | `I16` | 3 | -2^15 to 2^15 - 1 | the rotation's value (`rot::QV`), within its clamp's bound, below 2^15 |
//! | `I32` | 4 | -2^31 to 2^31 - 1 | `EXP`'s and `GELU`'s values (`scores::E`, `mlp::GV`, `gated::GV`); the products' outputs that element domains read, within 32 bits by their operands' bits ([`tensor_full::block::act_bits`], [`tensor_full::block::qk_bits`]); `R`'s 32-bit arrays |
//! | `W64` | 8 | any element | every cell of a row domain (one index a row, or a row and a head); the squares (`DSQ`, below 2^52) and the marked values (`MV`, up to 2^43); a query's or key's norm before its rotation (`qk::O`: a gain of any 32 bits times the norm, unbounded by its relation); the counts and the exceptions; the products' outputs that rows read, and the logits' top (up to 2^32 - 1); `R`'s header |
//!
//! The classes rest on each relation's range checks and on the weights file's types, not on any request's
//! values. The tests of this crate hold every value of every witness they make to its class (`tests/widths.rs`).
//!
//! [`flag`]: tensor_full::terms::flag
//! [`round`]: tensor_full::terms::round
//! [`clamp_small`]: tensor_full::terms::clamp_small
//! [`clamp_wide`]: tensor_full::terms::clamp_wide
//! [`quantise`]: tensor_full::terms::quantise
//! [`nonneg`]: tensor_full::terms::nonneg
use tensor_full::block::{self as fb, ln, mix, mlp, qkv, resid, scores};
use tensor_full::terms::bitlen;
use tensor_model::circuit::Src;
use tensor_model::kinds::{emb, gated, logits, nel, post, qk, rot, Kind};
use tensor_verify::field::{Gl, G};

use crate::witness::Statement;

/// A width at which a value is held.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Class {
    I8,
    U16,
    I16,
    I32,
    W64,
}

impl Class {
    pub const ALL: [Class; 5] = [Class::I8, Class::U16, Class::I16, Class::I32, Class::W64];

    /// The code the card's table reads in an element size's place (`es`): 1, 2, 3, 4 or 8.
    pub const fn code(self) -> u32 {
        match self {
            Class::I8 => 1,
            Class::U16 => 2,
            Class::I16 => 3,
            Class::I32 => 4,
            Class::W64 => 8,
        }
    }

    /// The bytes of one value.
    pub const fn bytes(self) -> usize {
        match self {
            Class::I8 => 1,
            Class::U16 | Class::I16 => 2,
            Class::I32 => 4,
            Class::W64 => 8,
        }
    }

    pub fn of_code(code: u32) -> Option<Class> {
        Class::ALL.into_iter().find(|c| c.code() == code)
    }

    /// The integers the class holds, from `lo` to `hi`; none for a whole element.
    pub const fn range(self) -> Option<(i64, i64)> {
        match self {
            Class::I8 => Some((-128, 127)),
            Class::U16 => Some((0, 65_535)),
            Class::I16 => Some((-32_768, 32_767)),
            Class::I32 => Some((i32::MIN as i64, i32::MAX as i64)),
            Class::W64 => None,
        }
    }

    /// Whether element `x` (its word, below g) is an integer of the class, a negative integer `-v` being g - v.
    #[inline(always)]
    pub fn fits(self, x: u64) -> bool {
        match self.range() {
            None => true,
            Some((lo, hi)) => x <= hi as u64 || (lo < 0 && x >= G - lo.unsigned_abs()),
        }
    }

    /// The narrowest class that holds every integer of both.
    pub fn join(self, o: Class) -> Class {
        if self == o {
            return self;
        }
        let (Some((a0, a1)), Some((b0, b1))) = (self.range(), o.range()) else { return Class::W64 };
        let (lo, hi) = (a0.min(b0), a1.max(b1));
        Class::ALL.into_iter().find(|c| c.range().is_none_or(|(l, h)| l <= lo && hi <= h)).expect("W64 holds every element")
    }
}

/// A value range-checked to `w` bits: from 0 to below 2^w.
const fn ranged(w: u32) -> Class {
    if w <= 16 {
        Class::U16
    } else if w <= 31 {
        Class::I32
    } else {
        Class::W64
    }
}

/// A value from -b to b.
const fn within(b: u64) -> Class {
    if b <= 127 {
        Class::I8
    } else if b <= 32_767 {
        Class::I16
    } else if b <= i32::MAX as u64 {
        Class::I32
    } else {
        Class::W64
    }
}

/// Whether `j` is one of the five cells of a rounding that starts at `at`.
const fn rounding(j: usize, at: usize) -> bool {
    j >= at && j < at + 5
}

/// The elements of a norm with Quantise after it (GPT-2's `Ln`, the rotated template's `NormEl`, whose columns
/// are `Ln`'s): the square, three roundings, Quantise's cell of `bits + 1` bits, the flag, the mark and the
/// marked value.
fn norm_el(j: usize, bits: u32) -> Class {
    match j {
        ln::DSQ | ln::MV => Class::W64,
        ln::CELL => ranged(bits + 1),
        ln::F | ln::MARK => Class::I8,
        _ if rounding(j, ln::U1) || rounding(j, ln::U2) || rounding(j, ln::UQ) => Class::U16,
        _ => Class::W64,
    }
}

/// The class of column `j` of a domain of kind `k`, one of the domain's own columns (`j` below its kind's
/// `COLS`). A column no rule names is a whole element.
pub fn col_class(k: &Kind, j: usize) -> Class {
    use Class::*;
    match *k {
        Kind::B(b) => match b {
            fb::Kind::Ln { bits } => norm_el(j, bits),
            fb::Kind::Qkv { bound } => match j {
                _ if rounding(j, qkv::U) => U16,
                // `clamp_small`: the cell is the value + b, from 0 to 2b, range-checked to bitlen(2b) bits.
                qkv::CELL => ranged(bitlen(2 * bound)),
                qkv::F => I8,
                _ => W64,
            },
            fb::Kind::Scores { .. } => match j {
                _ if rounding(j, scores::U) => U16,
                // `o`, the mark and `p1` are 0 or 1 (`x^2 = x`).
                scores::O | scores::MARK | scores::P1 => I8,
                // The distance in four cells of `DC_W`'s widths, the remainder in three of `REM_W`'s, `p0` 16 bits.
                _ if (scores::DC..scores::DC + 4).contains(&j) => ranged(scores::DC_W[j - scores::DC]),
                _ if (scores::REM..scores::REM + 3).contains(&j) => ranged(scores::REM_W[j - scores::REM]),
                scores::P0 => U16,
                // `EXP`'s value at the distance, or 0: `EXP`'s entries are from 0 to 2^30 (`SPEC-0003`, 5.3).
                scores::E => I32,
                _ => W64,
            },
            fb::Kind::Mix { bits } => match j {
                _ if rounding(j, mix::UQ) => U16,
                mix::CELL => ranged(bits + 1),
                mix::F | mix::MARK => I8,
                _ => W64,
            },
            fb::Kind::Resid => match j {
                _ if rounding(j, resid::U) => U16,
                // `clamp_wide`'s four cells: 16 bits and the rest of at most 32.
                resid::E0 | resid::E1 | resid::D0 | resid::D1 => U16,
                resid::F => I8,
                _ => W64,
            },
            fb::Kind::Mlp { bits, .. } => match j {
                _ if rounding(j, mlp::U) || rounding(j, mlp::UQ) => U16,
                _ if (mlp::GC..mlp::GC + 4).contains(&j) => U16,
                mlp::GF | mlp::BR | mlp::F | mlp::MARK => I8,
                // `GELU`'s value or 0: the table's entries are 32-bit (`SPEC-0003`, 5.2).
                mlp::GV => I32,
                mlp::CELL => ranged(bits + 1),
                _ => W64,
            },
            fb::Kind::X | fb::Kind::LnRow { .. } | fb::Kind::Head | fb::Kind::SRow | fb::Kind::QRow { .. } | fb::Kind::Exc => W64,
        },
        Kind::Embed | Kind::GEmbed { .. } => match j {
            _ if rounding(j, emb::U) => U16,
            emb::E0 | emb::E1 | emb::D0 | emb::D1 => U16,
            emb::F => I8,
            _ => W64,
        },
        Kind::Logits => match j {
            _ if rounding(j, logits::U) => U16,
            logits::E0 | logits::E1 | logits::D0 | logits::D1 => U16,
            logits::F => I8,
            _ => W64,
        },
        Kind::NormRow { .. } | Kind::StatRow { .. } => W64,
        Kind::NormEl { bits, .. } => norm_el(j, bits),
        Kind::QkPre => match j {
            _ if rounding(j, qk::U) || rounding(j, qk::U1) || rounding(j, qk::U2) => U16,
            _ if (qk::E..qk::E + 4).contains(&j) => U16,
            qk::F => I8,
            // The square of a value within 2^26 - 1; the norm's output, which no relation bounds.
            _ => W64,
        },
        Kind::Rot { bound, .. } => match j {
            _ if rounding(j, rot::U) => U16,
            // `clamp_small`: `QV + bound` from 0 to 2 bound, so `QV` from -bound to bound.
            rot::QV => within(bound),
            rot::F => I8,
            _ => W64,
        },
        Kind::PostResid => match j {
            _ if rounding(j, post::U) || rounding(j, post::U1) || rounding(j, post::U2) || rounding(j, post::U3) => U16,
            _ if (post::E..post::E + 4).contains(&j) || (post::XE0..post::XE0 + 4).contains(&j) => U16,
            post::F | post::FX => I8,
            _ => W64,
        },
        Kind::Gated { bits, .. } => match j {
            _ if rounding(j, gated::U) || rounding(j, gated::UU) || rounding(j, gated::UH) || rounding(j, gated::UQ) => U16,
            _ if (gated::GC..gated::GC + 4).contains(&j) || (gated::UC..gated::UC + 4).contains(&j) => U16,
            gated::GF | gated::BR | gated::UF | gated::F | gated::MARK => I8,
            gated::GV => I32,
            gated::CELL => ranged(bits + 1),
            _ => W64,
        },
    }
}

/// The class of input `i` of a domain of kind `k` where that input is a product's output (`Src::Y`). Element
/// domains read products whose operands' bits hold them within 32 bits: an `int8` matrix times activations of
/// `act_bits`, queries times keys of `qk_bits`, the attention's weights (summing to at most 2^16) times values
/// within 2^15, a token's row of an embedding's arrays. The final norm reads the residual at one position, its
/// clamp's two cells as one value, from 0 to below 2^w (`clamp_wide`, w the bits of twice the residual's bound).
/// Rows read sums over a row, and the logits the top logit plus 2^31: whole elements.
pub fn y_class(k: &Kind, i: usize) -> Class {
    match *k {
        Kind::B(fb::Kind::Ln { .. }) if i == ln::X0 => return ranged(bitlen(2 * fb::RES_MAX)),
        Kind::NormEl { res, .. } if i == nel::X0 => return ranged(bitlen(2 * res)),
        _ => {}
    }
    let i32_input = match *k {
        Kind::B(fb::Kind::Qkv { .. }) => i == qkv::Y,
        Kind::B(fb::Kind::Scores { .. }) => i == scores::Y,
        Kind::B(fb::Kind::Mix { .. }) => i == mix::Y,
        Kind::B(fb::Kind::Resid) => i == resid::Y,
        Kind::B(fb::Kind::Mlp { .. }) => i == mlp::Y,
        Kind::Embed | Kind::GEmbed { .. } => i == emb::Y1 || i == emb::Y2,
        Kind::Logits => i == logits::Y,
        Kind::QkPre => i == qk::Y,
        Kind::PostResid => i == post::Y,
        Kind::Gated { .. } => i == gated::YG || i == gated::YU,
        _ => false,
    };
    if i32_input {
        Class::I32
    } else {
        Class::W64
    }
}

/// The class of a segment of `R` of the array `name`: the `int8` matrices (`*_W`), the header's words, and the
/// 32-bit arrays (`SPEC-0003`, `SPEC-0004` and `SPEC-0005`, section 5).
pub fn r_class(name: &str) -> Class {
    if name.ends_with("_W") {
        Class::I8
    } else if name == "header" {
        Class::W64
    } else {
        Class::I32
    }
}

/// The classes of a statement's values, and the names an error gives them.
#[derive(Clone, Debug)]
pub struct Classes {
    /// Each committed segment's (`circuit.segs`).
    pub segs: Vec<Class>,
    /// The domain and column that own each committed segment, where a domain does.
    pub owner: Vec<Option<(usize, usize)>>,
    /// Each product's output's (`circuit.products`).
    pub ys: Vec<Class>,
    /// Each segment's of `R` (`circuit.wsegs`).
    pub r: Vec<Class>,
    seg_names: Vec<&'static str>,
    r_names: Vec<&'static str>,
    doms: Vec<(&'static str, Kind)>,
    prod_doms: Vec<usize>,
}

impl Classes {
    /// Committed segment `s` named for an error: its name, and the domain, kind and column that own it.
    pub fn name(&self, s: usize) -> String {
        match self.owner[s] {
            Some((d, j)) => format!("segment {s} ({}), column {j} of domain {} ({:?})", self.seg_names[s], self.doms[d].0, self.doms[d].1),
            None => format!("segment {s} ({}), of no domain's own columns", self.seg_names[s]),
        }
    }

    /// Product `p`'s output named for an error: its domain and kind.
    pub fn y_name(&self, p: usize) -> String {
        let (name, kind) = self.doms[self.prod_doms[p]];
        format!("the output of product {p}, of domain {name} ({kind:?})")
    }

    /// Segment `s` of `R` named for an error: its array.
    pub fn r_name(&self, s: usize) -> String {
        format!("segment {s} of R ({})", self.r_names[s])
    }
}

/// The classes of statement `tm`'s values, from its circuit alone: no witness, no weights.
pub fn classes<M: Statement>(tm: &M) -> Classes {
    let circ = tm.circuit();
    let mut segs: Vec<Option<Class>> = vec![None; circ.segs.len()];
    let mut owner: Vec<Option<(usize, usize)>> = vec![None; circ.segs.len()];
    for (d, own) in tm.cols().iter().enumerate() {
        let kind = &circ.domains[d].kind;
        for (j, &c) in own.iter().enumerate() {
            let cl = col_class(kind, j);
            for bx in &circ.ccols[c].boxes {
                segs[bx.seg] = Some(segs[bx.seg].map_or(cl, |x| x.join(cl)));
                owner[bx.seg].get_or_insert((d, j));
            }
        }
    }
    let mut ys: Vec<Option<Class>> = vec![None; circ.products.len()];
    for dom in &circ.domains {
        for (i, src) in dom.inputs.iter().enumerate() {
            if let Src::Y(p) = *src {
                let cl = y_class(&dom.kind, i);
                ys[p] = Some(ys[p].map_or(cl, |x| x.join(cl)));
            }
        }
    }
    Classes {
        segs: segs.into_iter().map(|c| c.unwrap_or(Class::W64)).collect(),
        owner,
        ys: ys.into_iter().map(|c| c.unwrap_or(Class::W64)).collect(),
        r: circ.wsegs.iter().map(|s| r_class(s.name)).collect(),
        seg_names: circ.segs.iter().map(|s| s.name).collect(),
        r_names: circ.wsegs.iter().map(|s| s.name).collect(),
        doms: circ.domains.iter().map(|d| (d.name, d.kind)).collect(),
        prod_doms: circ.products.iter().map(|p| p.dom).collect(),
    }
}

/// The first value of `v` outside `class`: its place and its word.
pub fn misfit(class: Class, v: &[Gl]) -> Option<(usize, u64)> {
    v.iter().position(|x| !class.fits(x.0)).map(|i| (i, v[i].0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_class_holds_its_range_and_nothing_more() {
        let el = |v: i64| Gl::from_i64(v).0;
        for c in Class::ALL {
            match c.range() {
                None => assert!([0, 1, G - 1, 1 << 63].iter().all(|&x| c.fits(x))),
                Some((lo, hi)) => {
                    assert!(c.fits(el(lo)) && c.fits(el(hi)) && c.fits(0), "{c:?} holds its ends");
                    assert!(!c.fits(el(lo - 1)) && !c.fits(el(hi + 1)), "{c:?} holds nothing beyond them");
                    assert!(!c.fits(1 << 40) && !c.fits(G - (1 << 40)), "{c:?} holds no wide element");
                }
            }
            assert_eq!(Class::of_code(c.code()), Some(c));
        }
        assert!(!Class::U16.fits(el(-1)), "U16 holds no negative value");
    }

    #[test]
    fn a_join_is_the_narrowest_class_that_holds_both() {
        use Class::*;
        assert_eq!(I8.join(U16), I32);
        assert_eq!(I8.join(I16), I16);
        assert_eq!(U16.join(I16), I32);
        assert_eq!(U16.join(I32), I32);
        assert_eq!(I32.join(W64), W64);
        for c in Class::ALL {
            assert_eq!(c.join(c), c);
        }
    }

    #[test]
    fn the_rotated_norms_elements_have_ln_s_columns() {
        assert_eq!((nel::DSQ, nel::U1, nel::U2, nel::UQ), (ln::DSQ, ln::U1, ln::U2, ln::UQ));
        assert_eq!((nel::CELL, nel::F, nel::MARK, nel::MV, nel::COLS), (ln::CELL, ln::F, ln::MARK, ln::MV, ln::COLS));
    }
}
