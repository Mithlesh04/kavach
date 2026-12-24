// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Built-in methods found once for a call site, by the kind of value
//! its receiver has, instead of by name at each call: the op the catalog
//! gives (decision 0168), or a number's method (`numbers.rs`). Found only
//! where `method_plain` would reach the same function with nothing
//! before it taking the call, so the call does what it did.

use crate::interp::Interp;
use crate::numbers::Named;
use crate::value::{Eval, Value};
use kavach_kir::RtOp;
use std::cell::Cell;
use std::mem::Discriminant;

/// What a call site's method is for one kind of receiver.
#[derive(Clone, Copy)]
pub(super) enum Found {
    /// `catalog_call` with this op.
    Catalog(RtOp),
    /// `number_named`, the rest as `builtin_method`.
    Number(Named),
    /// Found by name at each call, as before.
    Slow,
}

/// The kind of receiver a site found its method for: the value's kind
/// and its type's name, which a program's own methods are added under
/// (spec 2.5), `Int32` apart from `Int`, a ring apart from a list.
type Kind<'a> = (Discriminant<Value<'a>>, *const u8);

/// A call site's last receiver kind and what it found for it.
pub(super) type Last<'a> = Cell<Option<(Kind<'a>, Found)>>;

/// Names something before the built-ins takes for some values:
/// optionals' methods, arguments arranged by name (`method_args`),
/// `parallel_map`, and the methods `builtin_method` finds by name.
const BY_NAME: [&str; 9] = [
    "unwrap",
    "is_some",
    "is_none",
    "map",
    "text",
    "to_list",
    "wait",
    "update",
    "update_with",
];

/// Whether a site calling method `name` may find its built-in once.
pub(super) fn may_find(name: &str) -> bool {
    !BY_NAME.contains(&name)
}

/// What `name` of `v` is, kept in `last` by `v`'s kind.
pub(super) fn found<'a>(i: &Interp<'a>, last: &Last<'a>, v: &Value<'a>, name: &str) -> Found {
    let plain = matches!(
        v,
        Value::Int(..)
            | Value::Float(_)
            | Value::Float32(_)
            | Value::Str(_)
            | Value::Char(_)
            | Value::List(_)
            | Value::Map(_)
            | Value::Set(_)
    );
    let Some(type_name) = crate::collect::type_name(v).filter(|_| plain) else {
        return Found::Slow;
    };
    let kind = (std::mem::discriminant(v), type_name.as_ptr());
    if let Some((k, f)) = last.get()
        && k == kind
    {
        return f;
    }
    let f = find(i, v, type_name, name);
    last.set(Some((kind, f)));
    f
}

fn find<'a>(i: &Interp<'a>, v: &Value<'a>, type_name: &str, name: &str) -> Found {
    // A program's own method of a built-in type comes first.
    if (i.ext_methods.get(type_name)).is_some_and(|m| m.contains_key(name)) {
        return Found::Slow;
    }
    if let Some(op) = crate::text_methods::catalog_op(v, name) {
        return Found::Catalog(op);
    }
    match (v, Named::of(name)) {
        (Value::Int(..) | Value::Float(_) | Value::Float32(_), Some(n)) => Found::Number(n),
        _ => Found::Slow,
    }
}

impl<'a> Interp<'a> {
    /// `recv.name(args)` by what its site found, never `Found::Slow`.
    pub(super) fn found_call(
        &mut self,
        found: Found,
        recv: Value<'a>,
        name: &str,
        args: crate::calls::Args<'a>,
        span: kavach_ast::Span,
    ) -> Eval<'a> {
        let n = match found {
            Found::Slow => unreachable!("a method found by name"),
            Found::Catalog(op) => {
                let args = self.values_of(args);
                let made = self.catalog_call(op, &recv, name, &args, span);
                self.spare_values(args);
                return made;
            }
            Found::Number(n) => n,
        };
        let args = self.values_of(args);
        let made = match self.number_named(&recv, n, name, &args, span) {
            Ok(Some(v)) => Ok(v),
            Ok(None) => return self.builtin_method(recv, name, args, span),
            Err(stop) => Err(stop),
        };
        self.spare_values(args);
        made
    }
}

#[cfg(test)]
mod tests {
    /// Methods found once for a call site, `math`'s functions of floats
    /// and tuples bound by moving give what finding them by name gave:
    /// `NaN` in, `NaN` out; `-0.0` and `0.0` equal; the integer type kept.
    #[test]
    fn methods_found_once_give_what_they_gave() {
        let src = "use std.math\n\nfn bigger(a: Int32, b: Int32) -> Int32 { a.max(b) }\n\nfn main() {\n    const nan = 0.0 / 0.0\n    print(1.5.max(nan).is_nan())\n    print(nan.min(2.0).is_nan())\n    print((-0.0).max(0.0))\n    print(0.0.min(-0.0))\n    print(5.clamp(1, 3))\n    print(bigger(Int32(7), Int32(9)) + Int32(1))\n    print(2.5.clamp(1.0, 2.0))\n    print(math.sqrt(16.0))\n    print(math.floor(-2.5))\n    const (a, b) = (1, \"bonjour\")\n    print(`{a} {b}`)\n    for i in 0..3 {\n        const (x, y) = (i, i * 2)\n        print([1, 2, 3].len() + x + y)\n    }\n    print(\"日本語\".len())\n    print([3.0, 0.1, 0.2].sum(x => x))\n    print(7.div_floor(-2))\n}\n";
        let program = kavach_driver::compile(src, "found.kav", Default::default());
        let want = "true\ntrue\n-0.0\n0.0\n3\n10\n2.0\n4.0\n-3.0\n1 bonjour\n3\n6\n9\n3\n3.3\n-4\n";
        assert_eq!(crate::run(&program).stdout, want);
    }
}
