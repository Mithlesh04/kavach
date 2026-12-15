// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `secret` fields as a part of an anonymous record's type (spec 8.7,
//! decision 0292): a type made from a record (2.24) whose field is
//! `secret` and one whose field isn't are two types, so no change of type
//! makes a secret plain.

use crate::checker::Checker;
use crate::ty::Ty;

impl Checker<'_> {
    /// The message for a value of type `actual` given where `expected` is,
    /// when a field is secret in one and not in the other; `want` and
    /// `got` show the two.
    pub(crate) fn secret_mismatch(
        &self,
        expected: &Ty,
        actual: &Ty,
        want: &str,
        got: &str,
    ) -> Option<String> {
        let (field, in_value) = secrets_apart(expected, actual)?;
        Some(match in_value {
            true => format!(
                "expected `{want}`, found `{got}`: `{field}` is secret in the value, so it can't go into a field that isn't `secret`; keep the type the value has, or use `reveal(…)` on the field if you really mean to (spec 8.7)"
            ),
            false => format!(
                "expected `{want}`, found `{got}`: `{field}` is secret in the type expected, and not in the value: write the record where that type is expected (spec 8.7)"
            ),
        })
    }
}

/// The first field, at any depth, that is secret in one of two types and
/// not in the other, and whether it is in `actual`.
fn secrets_apart(expected: &Ty, actual: &Ty) -> Option<(String, bool)> {
    let all = |xs: &[Ty], ys: &[Ty]| xs.iter().zip(ys).find_map(|(x, y)| secrets_apart(x, y));
    match (expected, actual) {
        (Ty::Anon(xs, want), Ty::Anon(ys, got)) => {
            xs.iter().zip(ys).find_map(|((name, x), (other, y))| {
                let (w, g) = (want.is_secret(name), got.is_secret(name));
                match name == other {
                    true if w != g => Some((name.clone(), g)),
                    true => secrets_apart(x, y),
                    false => None,
                }
            })
        }
        (Ty::List(x), Ty::List(y))
        | (Ty::Set(x), Ty::Set(y))
        | (Ty::Optional(x), Ty::Optional(y)) => secrets_apart(x, y),
        (Ty::Optional(x), y) => secrets_apart(x, y),
        (Ty::Sized(x, ..) | Ty::Frozen(x, ..), y) => secrets_apart(x, y),
        (x, Ty::Sized(y, ..) | Ty::Frozen(y, ..)) => secrets_apart(x, y),
        (Ty::Map(k, v), Ty::Map(j, w)) | (Ty::Result(k, v), Ty::Result(j, w)) => {
            secrets_apart(k, j).or_else(|| secrets_apart(v, w))
        }
        (Ty::Fn(ps, r, _), Ty::Fn(qs, s, _)) => all(ps, qs).or_else(|| secrets_apart(r, s)),
        (Ty::Tuple(xs), Ty::Tuple(ys)) => all(xs, ys),
        (Ty::Adt(d, xs), Ty::Adt(e, ys)) if d == e => all(xs, ys),
        (Ty::Builtin(d, xs), Ty::Builtin(e, ys)) if d == e => all(xs, ys),
        // The member of the same fields, for `(password: String) | Int`.
        (Ty::Union(xs), y @ Ty::Anon(..)) => xs.iter().find_map(|x| secrets_apart(x, y)),
        _ => None,
    }
}
