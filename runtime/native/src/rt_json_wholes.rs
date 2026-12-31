// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Whole numbers with their own limits read from JSON (spec 2.1, 2.12):
//! `UInt<bits: 12>`, `Int<range: 1..=65535>`. Their values are `Int`s,
//! so the type alone doesn't say their limits: `json.decode` is given a
//! *plan* of where they are in the type it decodes
//! (`compiler/lower/src/lower_json_wholes.rs`), and the decoders walk it
//! beside the type. Node 0 stands for "nothing of the kind below here";
//! node 1 is the decoded type's own.
//!
//! The plan is a list of numbers, one node after another:
//! `0` any; `1 lo hi bits signed` a whole number (`bits` 0 for a range);
//! `2 x` a list's, set's or optional's item; `3 k v` a dict's key and
//! value; `4 n x…` a tuple's items; `5 n x…` a record's fields, in the
//! order of its shape; `6 n` then, for each of `n` variants, `m x…`;
//! `7 d p` a `Decimal<digits: d, places: p>`; `8 x k v… w c…` a form of
//! a declared union (`DbError without NotFound`, spec 2.24): the union's
//! node `x`, the places of the `k` variants kept, and the `w` bytes of
//! the type as written; `9 e n x` a text or collection of at most `n`,
//! or with `e` exactly `n`, whose own node is `x` (spec 2.12).

use kavach_runtime_core::AnyDecimal;
use std::cell::RefCell;
use std::rc::Rc;

/// One part of a type, as the plan describes it.
#[derive(Debug, PartialEq)]
enum Node {
    Any,
    Whole {
        lo: i64,
        hi: i64,
        bits: i64,
        signed: bool,
    },
    /// Items, keys and values, or fields, by their place.
    Parts(Vec<usize>),
    /// Each variant's fields.
    Variants(Vec<Vec<usize>>),
    /// A `Decimal<digits: d, places: p>`.
    Places(u32, u32),
    /// A form of a declared union: its node, the variants kept, and the
    /// type as written.
    Kept(usize, Vec<usize>, String),
    /// A text or collection with a limit.
    Limited(Limit),
}

/// A limit on what a value holds: at most `n`, or with `exact` just `n`;
/// `held` is the value's own node.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Limit {
    exact: bool,
    n: i64,
    pub(crate) held: usize,
}

impl Limit {
    /// The value in `slot`, of type `ty`, with this limit; or, released,
    /// what JSON should have had there.
    pub(crate) fn keep(self, slot: u64, ty: kavach_kir::Type) -> Result<u64, String> {
        use kavach_kir::Shape;
        use kavach_runtime_core::json::expected;
        let p = slot as i64;
        let (count, held) = match crate::shapes::shape(ty) {
            Shape::Str => (crate::shapes::with_str(p, str::len), expected::TEXT),
            Shape::Bytes => (crate::rt_bytes::with_bytes(p, <[u8]>::len), expected::BYTES),
            Shape::List(_) | Shape::Set(_) => (crate::capacity::entries(p), expected::ARRAY),
            Shape::Map(..) => (crate::capacity::entries(p), expected::OBJECT),
            _ => return Ok(slot),
        };
        let count = i64::try_from(count).unwrap_or(i64::MAX);
        if count > self.n || self.exact && count != self.n {
            crate::heap::release_slot(p, ty);
            return Err(expected::limited(held, self.exact, self.n));
        }
        let collection = !matches!(held, expected::TEXT | expected::BYTES);
        if let (true, false, Ok(n)) = (collection, self.exact, usize::try_from(self.n)) {
            crate::heap::set_limit(p, n);
        }
        Ok(slot)
    }
}

thread_local! {
    /// The plan of the `json.decode` running now, if it holds any.
    static PLAN: RefCell<Option<Rc<Vec<Node>>>> = const { RefCell::new(None) };
}

/// Where the plan starts: the decoded type itself.
pub(crate) const ROOT: usize = 1;

/// Reads plan `words`; `None` when it is empty or broken.
fn parse(words: &[i64]) -> Option<Vec<Node>> {
    let mut nodes = Vec::new();
    let mut at = 0;
    let mut next = || {
        let w = *words.get(at)?;
        at += 1;
        Some(w)
    };
    let index = |w: i64| usize::try_from(w).ok();
    while let Some(kind) = next() {
        nodes.push(match kind {
            0 => Node::Any,
            1 => Node::Whole {
                lo: next()?,
                hi: next()?,
                bits: next()?,
                signed: next()? != 0,
            },
            2 => Node::Parts(vec![index(next()?)?]),
            3 => Node::Parts(vec![index(next()?)?, index(next()?)?]),
            4 | 5 => {
                let n = next()?;
                let parts = (0..n).map(|_| index(next()?)).collect::<Option<_>>()?;
                Node::Parts(parts)
            }
            6 => {
                let n = next()?;
                let mut variants = Vec::new();
                for _ in 0..n {
                    let m = next()?;
                    variants.push((0..m).map(|_| index(next()?)).collect::<Option<_>>()?);
                }
                Node::Variants(variants)
            }
            7 => Node::Places(u32::try_from(next()?).ok()?, u32::try_from(next()?).ok()?),
            8 => {
                let union = index(next()?)?;
                let k = next()?;
                let kept = (0..k).map(|_| index(next()?)).collect::<Option<_>>()?;
                let w = next()?;
                let bytes = (0..w)
                    .map(|_| u8::try_from(next()?).ok())
                    .collect::<Option<_>>()?;
                Node::Kept(union, kept, String::from_utf8(bytes).ok()?)
            }
            9 => Node::Limited(Limit {
                exact: next()? != 0,
                n: next()?,
                held: index(next()?)?,
            }),
            _ => return None,
        });
    }
    (nodes.len() > ROOT).then_some(nodes)
}

/// Starts a decode with plan `words` (empty: none).
pub fn begin(words: &[i64]) {
    let plan = parse(words).map(Rc::new);
    PLAN.with(|p| *p.borrow_mut() = plan);
}

/// Ends what `begin` started.
pub fn end() {
    PLAN.with(|p| *p.borrow_mut() = None);
}

/// Where to start: `ROOT` while a plan is in force, else nothing.
pub fn root() -> usize {
    PLAN.with(|p| if p.borrow().is_some() { ROOT } else { 0 })
}

fn with_node<R>(n: usize, f: impl FnOnce(&Node) -> R) -> Option<R> {
    if n == 0 {
        return None;
    }
    PLAN.with(|p| p.borrow().as_ref().and_then(|nodes| nodes.get(n).map(f)))
}

/// Part `i` of node `n`: an item, key or value, or field. Node 0, a
/// decode with no plan, has none, at no cost.
#[inline]
pub(crate) fn part(n: usize, i: usize) -> usize {
    if n == 0 {
        return 0;
    }
    with_node(n, |node| match node {
        Node::Parts(parts) => parts.get(i).copied().unwrap_or(0),
        _ => 0,
    })
    .unwrap_or(0)
}

/// The fields of variant `v` of node `n`.
pub(crate) fn variant(n: usize, v: usize) -> Vec<usize> {
    if n == 0 {
        return Vec::new();
    }
    let fields = with_node(n, |node| match node {
        Node::Variants(all) => Ok(all.get(v).cloned().unwrap_or_default()),
        Node::Kept(union, ..) => Err(*union),
        _ => Ok(Vec::new()),
    });
    match fields {
        Some(Ok(fields)) => fields,
        Some(Err(union)) => variant(union, v),
        None => Vec::new(),
    }
}

/// The limit of node `n`, when it is a text or collection with one.
#[inline]
pub(crate) fn limit(n: usize) -> Option<Limit> {
    with_node(n, |node| match node {
        Node::Limited(limit) => Some(*limit),
        _ => None,
    })
    .flatten()
}

/// The type as written when node `n` is a form of a declared union that
/// leaves variant `v` out (spec 2.24): decoding refuses it.
pub(crate) fn left_out(n: usize, v: usize) -> Option<String> {
    with_node(n, |node| match node {
        Node::Kept(_, kept, written) if !kept.contains(&v) => Some(written.clone()),
        _ => None,
    })
    .flatten()
}

/// Each field's node of record node `n`, `count` fields in all: none
/// (each 0) for node 0, so a plain decode makes no list.
#[inline]
pub(crate) fn fields(n: usize, count: usize) -> Vec<usize> {
    if n == 0 {
        return Vec::new();
    }
    (0..count).map(|i| part(n, i)).collect()
}

/// The width and sign of node `n`'s whole number when it is a `bits`
/// type wider than 64, held as a `BigInt` (`rt_wide.rs`).
pub(crate) fn wide(n: usize) -> Option<kavach_runtime_core::wide::Wide> {
    with_node(n, |node| match *node {
        Node::Whole { bits, signed, .. } if bits > 64 => Some(kavach_runtime_core::wide::Wide {
            bits: u16::try_from(bits).unwrap_or(u16::MAX),
            signed,
        }),
        _ => None,
    })
    .flatten()
}

/// Whether `value` is within node `n`'s limits; `None` when the node
/// is no whole number with its own limits. Asked for every number read,
/// so it makes nothing.
pub(crate) fn inside(n: usize, value: i64) -> Option<bool> {
    with_node(n, |node| match *node {
        Node::Whole { lo, hi, .. } => Some((lo..=hi).contains(&value)),
        _ => None,
    })
    .flatten()
}

/// The whole number written as `text` as a slot of type `t`, within plan
/// node `n`'s limits: a `UInt64` past `Int`'s largest is the slot's bits.
#[inline]
pub(crate) fn whole_of(text: &str, t: kavach_kir::Type, n: usize) -> Option<u64> {
    match text.parse::<i64>() {
        Ok(v) => crate::rt_json_decode::int_fits(v, t, n).then_some(v as u64),
        Err(_) if t == kavach_kir::Type::U64 => text.parse().ok(),
        Err(_) => None,
    }
}

/// Node `n`'s digits and places when it is a `Decimal<digits: d,
/// places: p>`.
pub(crate) fn places(n: usize) -> Option<(u32, u32)> {
    with_node(n, |node| match *node {
        Node::Places(d, p) => Some((d, p)),
        _ => None,
    })
    .flatten()
}

/// Decimal `d` as node `n` holds it, with no rounding (spec 2.12): `None`
/// when it doesn't fit; `d` itself when the node has no places.
pub(crate) fn held(n: usize, d: AnyDecimal) -> Option<AnyDecimal> {
    match places(n) {
        Some((digits, places)) => d.holds(digits, places),
        None => Some(d),
    }
}

/// Number `text` (from JSON, maybe as text) as node `n`'s
/// `Decimal<digits: d, places: p>` of type `ty`: `None` when it is no
/// number, or doesn't fit with no rounding.
pub(crate) fn decimal_at(n: usize, text: &str, ty: kavach_kir::Type) -> Option<u64> {
    if !kavach_runtime_core::json::is_number(text)
        || !kavach_runtime_core::json::exponent_fits(text)
    {
        return None;
    }
    let d = held(n, AnyDecimal::parse(text)?)?;
    Some(crate::rt_big_decimal::new_decimal(d, crate::rt::type_code(ty)) as u64)
}

/// The number written as `text` as a `Decimal` or `BigInt` of type `ty`,
/// exactly (decision 0071): `None` when it isn't one, or its exponent is
/// past `EXPONENT_LIMIT`.
pub(crate) fn exact_number(text: &str, ty: kavach_kir::Type) -> Option<u64> {
    let code = crate::rt::type_code(ty);
    match crate::shapes::shape(ty) {
        kavach_kir::Shape::Decimal if kavach_runtime_core::json::exponent_fits(text) => {
            let d = kavach_runtime_core::AnyDecimal::parse(text)?;
            Some(crate::rt_big_decimal::new_decimal(d, code) as u64)
        }
        kavach_kir::Shape::BigInt => {
            Some(crate::rt_bigint::new_big(text.parse().ok()?, code) as u64)
        }
        _ => None,
    }
}

/// JSON value `t` as node `n`'s `Decimal<digits: d, places: p>`, or the
/// problem at `path`; `None` when the node is no such type.
pub(crate) fn decimal_tree(
    t: &kavach_runtime_core::json::Tree,
    ty: kavach_kir::Type,
    path: &str,
    n: usize,
) -> Option<Result<u64, crate::rt_json_decode::Failed>> {
    use kavach_runtime_core::json::{Tree, expected};
    let (digits, places) = places(n)?;
    let text = match t {
        Tree::Int(v) => v.to_string(),
        Tree::Float(f) => kavach_runtime_core::format_float(*f),
        Tree::Number(s) | Tree::Text(s) => s.clone(),
        _ => return Some(Err((path.to_string(), expected::NUMBER.to_string()))),
    };
    let want = format!("a number that fits `Decimal<digits: {digits}, places: {places}>`");
    Some(decimal_at(n, &text, ty).ok_or_else(|| (path.to_string(), want)))
}

/// The name of node `n`'s whole number, when it has its own limits.
pub(crate) fn name(n: usize) -> Option<String> {
    with_node(n, |node| match *node {
        Node::Whole {
            lo,
            hi,
            bits,
            signed,
        } => Some(match (bits, signed) {
            (0, _) => format!("Int<range: {lo}..={hi}>"),
            (b, true) => format!("Int<bits: {b}>"),
            (b, false) => format!("UInt<bits: {b}>"),
        }),
        Node::Places(d, p) => Some(format!("Decimal<digits: {d}, places: {p}>")),
        _ => None,
    })
    .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_read_back() {
        // `[UInt<bits: 12>]`: a list of node 2, a whole number.
        let plan = parse(&[0, 2, 2, 1, 0, 4095, 12, 0]).unwrap();
        assert_eq!(plan[1], Node::Parts(vec![2]));
        begin(&[0, 2, 2, 1, 0, 4095, 12, 0]);
        assert_eq!(part(ROOT, 0), 2);
        assert_eq!(name(2), Some("UInt<bits: 12>".into()));
        assert_eq!(
            (inside(2, 4095), inside(2, 4096)),
            (Some(true), Some(false))
        );
        assert_eq!((inside(ROOT, 1), name(ROOT)), (None, None));
        end();
        assert_eq!(part(ROOT, 0), 0);
        // Broken or empty plans are none.
        assert!(parse(&[0, 2]).is_none());
        assert!(parse(&[]).is_none());
        assert!(parse(&[0, 6, 1, 2, 5]).is_none());
    }

    #[test]
    fn a_limit_has_its_values_own_node_below() {
        // `[Int<range: 1..=6>]<max: 2>`: node 2 is the list, 3 its item.
        begin(&[0, 9, 0, 2, 2, 2, 3, 1, 1, 6, 0, 1]);
        let l = limit(ROOT).unwrap();
        assert_eq!((l.exact, l.n, l.held), (false, 2, 2));
        assert_eq!((part(l.held, 0), inside(3, 7)), (3, Some(false)));
        assert_eq!((limit(2), limit(0)), (None, None));
        end();
    }

    #[test]
    fn a_union_form_refuses_its_left_out_variants() {
        // `E without A` of `type E = A(n: UInt8) | B(n: UInt8)`: node 2
        // is the union, node 3 its field's number; `B` (1) is kept.
        let plan = [
            0,
            8,
            2,
            1,
            1,
            1,
            b'E' as i64,
            6,
            2,
            1,
            3,
            1,
            3,
            1,
            0,
            255,
            8,
            0,
        ];
        begin(&plan);
        assert_eq!(left_out(ROOT, 0), Some("E".to_string()));
        assert_eq!(left_out(ROOT, 1), None);
        assert_eq!(variant(ROOT, 1), vec![3]);
        assert_eq!(left_out(2, 0), None);
        end();
    }
}
