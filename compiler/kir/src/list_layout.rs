// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! How a list lays out its items in machine code: flat records and
//! tuples, by rows or by columns, packed small numbers, and text kept
//! inside its two words
//! (`docs/architecture/flat-lists.md`). Split from `ir.rs`.

use crate::ir::{Shape, Type};

/// The most fields an item of a flat list may have.
pub const FLAT_MAX: usize = 8;

/// How many words each item of list type `list` takes when the list is
/// flat, or 0. A list is flat when its items are records or tuples whose
/// fields are all scalars (numbers, booleans, characters): their fields
/// are stored in the list's buffer, not in an object per item
/// (`docs/architecture/flat-lists.md`).
pub fn flat_width(shapes: &[Shape], list: Type) -> usize {
    let Type::Ref(id) = list else { return 0 };
    let Some(Shape::List(Type::Ref(item))) = shapes.get(id as usize) else {
        return 0;
    };
    let fields: Vec<Type> = match &shapes[*item as usize] {
        Shape::Record { drop: true, .. } => return 0,
        // A sealed value is never stored flat: the runtime reads it whole.
        Shape::Record { name, .. } if name == crate::SEALED => return 0,
        Shape::Record { fields, .. } => fields.iter().map(|f| f.ty).collect(),
        Shape::Tuple(ts) => ts.clone(),
        _ => return 0,
    };
    // A `Columns` record has no limit: its fields are columns (spec 2.26).
    let wide = matches!(&shapes[*item as usize], Shape::Record { columns: true, .. });
    let plain = !fields.is_empty() && (fields.len() <= FLAT_MAX || wide);
    if plain && fields.iter().all(|t| !t.is_ref()) {
        fields.len()
    } else {
        0
    }
}

/// Whether list type `list` is flat and keeps its items by columns: its
/// items implement `Columns` (spec 2.26), so field `k` of item `i` is word
/// `k × cap + i` of its buffer, `cap` being the list's capacity in items
/// (`docs/architecture/flat-lists.md`).
pub fn columns(shapes: &[Shape], list: Type) -> bool {
    let Type::Ref(id) = list else { return false };
    let Some(Shape::List(Type::Ref(item))) = shapes.get(id as usize) else {
        return false;
    };
    matches!(&shapes[*item as usize], Shape::Record { columns: true, .. })
        && flat_width(shapes, list) > 0
}

/// The bytes a list packs each item of type `item` into (decisions 0030
/// and 0045), or 0 for one 64-bit slot. `Char` stays a slot: it is a
/// code point, not a number.
pub fn packed_size(item: Type) -> usize {
    match item {
        Type::U8 | Type::I8 | Type::Bool => 1,
        Type::U16 | Type::I16 => 2,
        Type::U32 | Type::I32 | Type::F32 => 4,
        _ => 0,
    }
}

/// The bytes per item of list type `list` when it packs them, or 0.
pub fn item_bytes(shapes: &[Shape], list: Type) -> usize {
    let Type::Ref(id) = list else { return 0 };
    match shapes.get(id as usize) {
        Some(Shape::List(item)) => packed_size(*item),
        _ => 0,
    }
}

/// Whether list type `list` holds text. Such a list keeps each item in
/// two words: text up to 15 bytes inside them, longer text as a pointer
/// to a text object (`docs/architecture/flat-lists.md`).
pub fn text_list(shapes: &[Shape], list: Type) -> bool {
    let Type::Ref(id) = list else { return false };
    matches!(shapes.get(id as usize), Some(Shape::List(Type::Ref(item)))
        if shapes.get(*item as usize) == Some(&Shape::Str))
}

#[cfg(test)]
mod tests {
    use super::{FLAT_MAX, columns, flat_width};
    use crate::ir::{FieldShape, Shape, Type};

    /// A list of records of `n` floats, the record `Columns` or not.
    fn list(n: usize, cols: bool) -> Vec<Shape> {
        let fields = (0..n)
            .map(|k| FieldShape {
                name: format!("f{k}"),
                ty: Type::F64,
                secret: false,
                json: Vec::new(),
            })
            .collect();
        vec![
            Shape::List(Type::Ref(1)),
            Shape::Record {
                name: "P".into(),
                fields,
                drop: false,
                columns: cols,
            },
        ]
    }

    /// A list of `Columns` records is kept by columns, with no limit on
    /// its fields; one of other records by rows, up to `FLAT_MAX` fields.
    #[test]
    fn columns_are_flat_and_take_any_number_of_fields() {
        let wide = FLAT_MAX + 4;
        for (n, cols, width, by_columns) in [
            (3, false, 3, false),
            (3, true, 3, true),
            (wide, false, 0, false),
            (wide, true, wide, true),
        ] {
            let shapes = list(n, cols);
            assert_eq!(flat_width(&shapes, Type::Ref(0)), width);
            assert_eq!(columns(&shapes, Type::Ref(0)), by_columns);
        }
    }
}
