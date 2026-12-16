// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Calls of the built-ins whose `require` the runtime keeps, with no
//! Kavach code to work out: one given a known number that breaks its
//! `require` is a compile error, from a table (spec 7.7).

use super::Known;
use crate::ty::Ty;
use kavach_ast::*;
use num_bigint::BigInt;

/// Where a built-in's checked argument is: a module's function, or a
/// method of a `Decimal` or of any number.
enum Of {
    Module(&'static str),
    Decimal,
    Number,
}

/// One built-in's `require` on a whole-number argument: what it is
/// called on, its name, the argument's name and place (after the
/// receiver, for a method), its lowest and highest value, and the
/// `require` as the spec writes it.
struct Require {
    of: Of,
    name: &'static str,
    param: &'static str,
    place: usize,
    lo: i64,
    hi: Option<i64>,
    text: &'static str,
}

const REQUIRES: &[Require] = &[
    Require {
        of: Of::Module("gpu"),
        name: "run",
        param: "n",
        place: 1,
        lo: 0,
        hi: Some(2_147_483_647),
        text: "n >= 0 and n <= 2147483647",
    },
    Require {
        of: Of::Module("crypto"),
        name: "random_bytes",
        param: "n",
        place: 0,
        lo: 0,
        hi: None,
        text: "n >= 0",
    },
    Require {
        of: Of::Module("compress"),
        name: "encode_bytes",
        param: "format",
        place: 1,
        lo: 0,
        hi: Some(4),
        text: "format >= 0 and format <= 4",
    },
    Require {
        of: Of::Module("compress"),
        name: "decode_bytes",
        param: "format",
        place: 1,
        lo: 0,
        hi: Some(4),
        text: "format >= 0 and format <= 4",
    },
    Require {
        of: Of::Module("compress"),
        name: "deflate_piece",
        param: "level",
        place: 1,
        lo: 0,
        hi: Some(9),
        text: "level >= 0 and level <= 9",
    },
    Require {
        of: Of::Module("compress"),
        name: "crc32",
        param: "before",
        place: 1,
        lo: 0,
        hi: Some(4_294_967_295),
        text: "before >= 0 and before <= 4294967295",
    },
    Require {
        of: Of::Module("math"),
        name: "round",
        param: "places",
        place: 1,
        lo: 0,
        hi: None,
        text: "places >= 0",
    },
    Require {
        of: Of::Decimal,
        name: "round",
        param: "places",
        place: 0,
        lo: 0,
        hi: None,
        text: "places >= 0",
    },
    Require {
        of: Of::Decimal,
        name: "round_even",
        param: "places",
        place: 0,
        lo: 0,
        hi: None,
        text: "places >= 0",
    },
    Require {
        of: Of::Number,
        name: "text",
        param: "places",
        place: 0,
        lo: 0,
        hi: Some(1_000_000),
        text: "places >= 0 and places <= 1000000",
    },
];

impl Known<'_, '_> {
    /// A call of a built-in in `REQUIRES` whose checked argument is known
    /// and breaks the `require`: a compile error.
    pub(super) fn builtin_require(&mut self, e: &Expr, callee: &Expr, args: &[Arg]) {
        let ExprKind::Field { base, name, .. } = &callee.kind else {
            return;
        };
        let module = match &base.kind {
            ExprKind::Name(id) => (self.checker.res.uses.get(&id.span.start))
                .and_then(|d| self.checker.std_modules.get(d)),
            _ => None,
        };
        let on = match self.types.get(&(base.span.start, base.span.end)) {
            Some(Ty::Prim(p)) => Some(*p),
            _ => None,
        };
        let Some(r) = REQUIRES.iter().find(|r| {
            r.name == name.name
                && match r.of {
                    Of::Module(m) => module.is_some_and(|got| got == m),
                    Of::Decimal => module.is_none() && on.is_some_and(|p| p.is_decimal()),
                    Of::Number => module.is_none() && on.is_some_and(|p| p.is_numeric()),
                }
        }) else {
            return;
        };
        let by_name = args
            .iter()
            .find(|a| a.name.as_ref().is_some_and(|n| n.name == r.param));
        let arg = by_name.or_else(|| args.iter().filter(|a| a.name.is_none()).nth(r.place));
        let Some(v) = arg.and_then(|a| self.value(&a.value)) else {
            return;
        };
        let inside = v >= BigInt::from(r.lo) && r.hi.is_none_or(|hi| v <= BigInt::from(hi));
        if inside {
            return;
        }
        let shown = match r.of {
            Of::Module(m) => format!("{m}.{}", r.name),
            Of::Decimal => format!("Decimal.{}", r.name),
            Of::Number => r.name.to_string(),
        };
        self.errors.push((
            e.span,
            format!(
                "this call always breaks `require {}` of `{shown}`: `{}` is {v} (spec 7.7)",
                r.text, r.param
            ),
        ));
    }
}
