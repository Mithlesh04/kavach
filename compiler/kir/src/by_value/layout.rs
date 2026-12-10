// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Which values a board keeps by value, and as which parts (*leaves*): a
//! record or tuple is its fields' leaves one after another; a union is
//! its variant's number, then one place for each field position and type
//! any variant has; an optional is whether it is there, then its value's
//! leaves.

use crate::{Expr, ExprKind, Shape, Type};
use std::collections::HashMap;

pub(super) struct Layouts<'a> {
    shapes: &'a [Shape],
    known: HashMap<u32, Option<Vec<Type>>>,
}

impl<'a> Layouts<'a> {
    pub(super) fn new(shapes: &'a [Shape]) -> Self {
        Layouts {
            shapes,
            known: HashMap::new(),
        }
    }

    pub(super) fn shape(&self, t: Type) -> Option<&'a Shape> {
        match t {
            Type::Ref(id) => self.shapes.get(id as usize),
            _ => None,
        }
    }

    /// Whether values of `t` are kept by value as leaves (not a number).
    pub(super) fn split(&mut self, t: Type) -> bool {
        matches!(t, Type::Ref(_)) && self.leaves(t).is_some()
    }

    /// The leaves of a value of type `t`, or `None` when it can't be
    /// kept by value: it holds something on the heap, or itself.
    pub(super) fn leaves(&mut self, t: Type) -> Option<Vec<Type>> {
        let Type::Ref(id) = t else {
            return (t != Type::Unit).then(|| vec![t]);
        };
        if let Some(known) = self.known.get(&id) {
            return known.clone();
        }
        // A type that holds itself is never by value.
        self.known.insert(id, None);
        let found = self.find(id);
        self.known.insert(id, found.clone());
        found
    }

    fn find(&mut self, id: u32) -> Option<Vec<Type>> {
        let mut out = Vec::new();
        match self.shapes.get(id as usize)? {
            Shape::Record { fields, .. } => {
                for f in fields.clone() {
                    out.extend(self.part(f.ty)?);
                }
            }
            Shape::Tuple(items) => {
                for t in items.clone() {
                    out.extend(self.part(t)?);
                }
            }
            Shape::Union { .. } => {
                out.push(Type::I64);
                for (_, t) in self.slots(Type::Ref(id)) {
                    out.extend(self.part(t)?);
                }
            }
            Shape::Optional(inner) => {
                out.push(Type::Bool);
                out.extend(self.part(*inner)?);
            }
            // A list of numbers: its length, its limit and its items'
            // address (`lists.rs`).
            Shape::List(item) if !item.is_ref() && *item != Type::Unit => {
                out.extend([Type::I64, Type::I64, Type::I64]);
            }
            // A list of records, tuples, unions or optionals of numbers:
            // each item is its leaves, a word each (`list_items.rs`).
            Shape::List(item) if self.record_item(*item) => {
                out.extend([Type::I64, Type::I64, Type::I64]);
            }
            // A task's handle, a channel's address (`tasks.rs`).
            Shape::Task(_) | Shape::Channel(_) => out.push(Type::I64),
            // What a spawned task captured: no text, whose room may end
            // before the task does.
            Shape::Closure(captures) => {
                for t in captures.clone() {
                    if matches!(self.shape(t), Some(Shape::Str)) {
                        return None;
                    }
                    out.extend(self.part(t)?);
                }
            }
            // An error of any type: a board keeps only that there is one.
            Shape::Error => {}
            _ => return None,
        }
        Some(out)
    }

    /// The leaves of a part of a value: a list is kept only as a value
    /// of its own, not inside another; text is its length and address.
    pub(super) fn part(&mut self, t: Type) -> Option<Vec<Type>> {
        match self.shape(t) {
            Some(Shape::List(_)) => None,
            Some(Shape::Str) => Some(vec![Type::I64, Type::I64]),
            _ => self.leaves(t),
        }
    }

    /// Whether a list of `t` keeps each item as its leaves: `t` is a
    /// record, tuple, union or optional of numbers, with no text.
    pub(super) fn record_item(&mut self, t: Type) -> bool {
        let shape = matches!(
            self.shape(t),
            Some(Shape::Record { .. } | Shape::Tuple(_) | Shape::Union { .. } | Shape::Optional(_))
        );
        shape && self.leaves(t).is_some() && self.pairs(t).is_empty()
    }

    /// The leaves of a value of type `t`, text's too; none when it isn't
    /// kept by value.
    pub(super) fn value_leaves(&mut self, t: Type) -> Vec<Type> {
        match self.shape(t) {
            Some(Shape::Str) => vec![Type::I64, Type::I64],
            _ => self.leaves(t).unwrap_or_default(),
        }
    }

    /// Where each text's two leaves (its length, then its address) start
    /// among the leaves of a value of type `t`.
    pub(super) fn pairs(&mut self, t: Type) -> Vec<usize> {
        let Some(shape) = self.shape(t) else {
            return Vec::new();
        };
        if matches!(shape, Shape::Str) {
            return vec![0];
        }
        if self.leaves(t).is_none() {
            return Vec::new();
        }
        let (parts, start): (Vec<Type>, usize) = match shape {
            Shape::Record { fields, .. } => (fields.iter().map(|f| f.ty).collect(), 0),
            Shape::Tuple(items) => (items.clone(), 0),
            Shape::Union { .. } => (self.slots(t).into_iter().map(|(_, t)| t).collect(), 1),
            Shape::Optional(inner) => (vec![*inner], 1),
            _ => return Vec::new(),
        };
        let mut out = Vec::new();
        let mut at = start;
        for p in parts {
            out.extend(self.pairs(p).into_iter().map(|k| k + at));
            at += self.part(p).map_or(0, |l| l.len());
        }
        out
    }

    /// A union's field places: each field position and type, once, in
    /// the order the variants first have them.
    pub(super) fn slots(&self, t: Type) -> Vec<(u32, Type)> {
        let mut out: Vec<(u32, Type)> = Vec::new();
        if let Some(Shape::Union { variants, .. }) = self.shape(t) {
            for v in variants {
                for (i, f) in v.fields.iter().enumerate() {
                    if !out.contains(&(i as u32, f.ty)) {
                        out.push((i as u32, f.ty));
                    }
                }
            }
        }
        out
    }

    /// Where field `i` of a value of type `t` is among its leaves, and
    /// how many it has; for a union, the place of field `i` of type `ty`.
    pub(super) fn field(&mut self, t: Type, i: u32, ty: Type) -> Option<(usize, usize)> {
        let count = |s: &mut Self, t: Type| s.part(t).map(|l| l.len());
        match self.shape(t)? {
            Shape::Record { fields, .. } => {
                let fields = fields.clone();
                let mut at = 0;
                for f in &fields[..i as usize] {
                    at += count(self, f.ty)?;
                }
                Some((at, count(self, fields.get(i as usize)?.ty)?))
            }
            Shape::Tuple(items) => {
                let items = items.clone();
                let mut at = 0;
                for t in &items[..i as usize] {
                    at += count(self, *t)?;
                }
                Some((at, count(self, *items.get(i as usize)?)?))
            }
            // A closure's field 0 is its function: the captures follow.
            Shape::Closure(captures) => {
                let captures = captures.clone();
                let i = (i as usize).checked_sub(1)?;
                let mut at = 0;
                for t in &captures[..i] {
                    at += count(self, *t)?;
                }
                Some((at, count(self, *captures.get(i)?)?))
            }
            Shape::Union { .. } => {
                let mut at = 1;
                for (k, slot) in self.slots(t) {
                    let n = count(self, slot)?;
                    if (k, slot) == (i, ty) {
                        return Some((at, n));
                    }
                    at += n;
                }
                None
            }
            _ => None,
        }
    }
}

/// The value nothing set: 0, `false`, `'\0'` or 0.0.
pub(super) fn zero(t: Type, line: u32) -> Expr {
    let kind = match t {
        Type::Bool => ExprKind::Bool(false),
        Type::Char => ExprKind::Char('\0'),
        Type::F64 | Type::F32 => ExprKind::Float(0.0),
        _ => ExprKind::Int(0),
    };
    Expr { kind, ty: t, line }
}
