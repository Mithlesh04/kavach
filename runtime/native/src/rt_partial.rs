// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Values of `partial` types (spec 2.24): records named
//! `kavach_kir::PARTIAL`, whose last field is the mask of the fields
//! given a value or cleared. They print and write JSON with only those,
//! a cleared one as `none` or `null`, as the interpreter does
//! (`compiler/interp/src/partial_values.rs`).

use kavach_kir::FieldShape;

/// The fields of a `partial` record whose slots are `items`, its mask
/// last, that were given a value or cleared, with their slots.
pub(crate) fn given<'f>(fields: &'f [FieldShape], items: &[u64]) -> Vec<(&'f FieldShape, u64)> {
    let Some((mask, slots)) = items.split_last() else {
        return Vec::new();
    };
    (fields.iter().zip(slots).enumerate())
        .filter(|(i, _)| *i < 64 && mask >> i & 1 == 1)
        .map(|(_, (f, s))| (f, *s))
        .collect()
}

/// How `print` shows a `partial` record: `(email: "asha@new.in")`.
pub(crate) fn text(fields: &[FieldShape], items: &[u64]) -> String {
    let parts: Vec<String> = (given(fields, items).into_iter())
        .map(|(f, s)| match f.secret {
            true => format!("{}: <secret>", f.name),
            false => format!(
                "{}: {}",
                f.name,
                crate::display::display(s as i64, f.ty, false)
            ),
        })
        .collect();
    format!("({})", parts.join(", "))
}

/// Whether field `i` of a `partial` record named `name` can be cleared.
pub(crate) fn can_clear(name: &str, i: usize) -> bool {
    i < 64 && kavach_kir::clearable(name) >> i & 1 == 1
}
