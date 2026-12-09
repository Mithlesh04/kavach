// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The lists a draw's shared value holds (spec 15.3), read by index in
//! its vertex and fragment fns. List `k` is the storage buffer `dlist<k>`
//! at binding `1 + k`, after the shared value's words: 32-bit words, an
//! item's fields one after another. Its length is a word of the shared
//! value, after its numbers. A draw can't stop the program, so an index
//! out of range gives the item's zero value.

use crate::expr::{Body, Writer};
use crate::prelude::{load, wgsl_type};
use crate::struct_fields;
use crate::values::zero;
use kavach_kir::{Expr, ExprKind as K, Program, RtOp, Shape, Type};

/// The item type of list type `t`, when it is a list.
pub(crate) fn list_item(program: &Program, t: Type) -> Option<Type> {
    let Type::Ref(id) = t else { return None };
    match program.shapes.get(id as usize)? {
        Shape::List(item) => Some(*item),
        _ => None,
    }
}

/// The lists record type `t` holds: each field's place and item type.
pub(crate) fn shared_lists(program: &Program, t: Type) -> Vec<(u32, u32, Type)> {
    let Type::Ref(id) = t else { return Vec::new() };
    let Some(Shape::Record { fields, .. }) = program.shapes.get(id as usize) else {
        return Vec::new();
    };
    (fields.iter().enumerate())
        .filter_map(|(k, f)| Some((id, k as u32, list_item(program, f.ty)?)))
        .collect()
}

/// The buffers of the lists and their functions: `dlen<k>()`, the length
/// (the word after the shared value's `numbers`), and `dl<k>(j)`, item
/// `j`.
pub(crate) fn code(w: &mut Writer<'_>, numbers: usize) -> Option<String> {
    let mut text = String::new();
    let lists = w.draw_lists.clone();
    for (k, &(_, _, item)) in lists.iter().enumerate() {
        let fields = match wgsl_type(item) {
            Some(_) => vec![item],
            None => struct_fields(w.program(), item)?,
        };
        let ty = w.name_of(item)?;
        let loads: Vec<String> = (fields.iter().enumerate())
            .map(|(f, t)| load(&format!("dlist{k}[a + {f}u]"), *t))
            .collect();
        let value = match wgsl_type(item) {
            Some(_) => loads[0].clone(),
            None => format!("{ty}({})", loads.join(", ")),
        };
        text.push_str(&format!(
            "@group(0) @binding({}) var<storage, read> dlist{k}: array<u32>;\nfn dlen{k}() -> i32 {{\n    return bitcast<i32>(shared_words[{}u]);\n}}\nfn dl{k}(j: i32) -> {ty} {{\n    if (j < 0 || j >= dlen{k}()) {{ return {}; }}\n    let a = u32(j) * {}u;\n    return {value};\n}}\n",
            1 + k,
            numbers + k,
            zero(w.program(), item),
            fields.len(),
        ));
    }
    Some(text)
}

impl<'p> Body<'p> {
    /// In a vertex or fragment fn: `e` when it reads a list of the draw's
    /// shared value, an item or the length; `None` for anything else, and
    /// `Some(None)` for a read the GPU can't make.
    pub(crate) fn draw_list(&mut self, w: &mut Writer<'p>, e: &Expr) -> Option<Option<String>> {
        if w.draw_lists.is_empty() {
            return None;
        }
        let list = |w: &Writer<'p>, x: &Expr| match &x.kind {
            K::GetField(base, f) => match base.ty {
                Type::Ref(id) => (w.draw_lists.iter()).position(|l| l.0 == id && l.1 == *f),
                _ => None,
            },
            _ => None,
        };
        Some(match &e.kind {
            K::Index(base, key) | K::InRange(base, key) => {
                let k = list(w, base)?;
                // The key is an `Int32`, made an `Int` for the CPU's list.
                let j = match &key.kind {
                    K::Convert(x, _) if x.ty == Type::I32 => self.expr(w, x),
                    K::Int(n) => i32::try_from(*n).ok().map(|n| format!("i32({n})")),
                    _ if key.ty == Type::I32 => self.expr(w, key),
                    _ => None,
                };
                j.map(|j| format!("dl{k}({j})"))
            }
            // `xs.len()`, an `Int32` here.
            K::Convert(x, _) if e.ty == Type::I32 => match &x.kind {
                K::Rt(RtOp::ListLen, args) => {
                    let k = list(w, args.first()?)?;
                    Some(format!("dlen{k}()"))
                }
                _ => return None,
            },
            _ => return None,
        })
    }
}
