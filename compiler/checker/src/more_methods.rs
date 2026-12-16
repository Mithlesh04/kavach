// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! More methods of built-in types (spec 14.2): what text, lists, maps
//! and numbers have beyond their own methods.

use crate::builtins::MethodSig;
use crate::checker::Checker;
use crate::ty::{Prim, Ty};
use kavach_ast::Code;

use crate::stdlib::number;

impl Checker<'_> {
    /// `b.as_list<T>()` (spec 2.13): `[T]?`, for a number of fixed size.
    pub(crate) fn bytes_as_list(
        &mut self,
        generics: &[kavach_ast::TypeExpr],
        args: &[kavach_ast::Arg],
        span: kavach_ast::Span,
    ) -> Ty {
        if !args.is_empty() {
            self.error(
                span,
                Code::Arguments,
                "`as_list` takes no arguments: `b.as_list<Float32>()`",
            );
        }
        match self.fixed_number(generics, span, "as_list", "b.as_list<Float32>()") {
            Ty::Error => Ty::Error,
            item => Ty::Optional(Box::new(Ty::List(Box::new(item)))),
        }
    }

    /// `b.read<T>(at, big_endian: false)` (spec 2.13): `T?`.
    pub(crate) fn bytes_read(
        &mut self,
        generics: &[kavach_ast::TypeExpr],
        args: &[kavach_ast::Arg],
        span: kavach_ast::Span,
    ) -> Ty {
        let item = self.fixed_number(generics, span, "read", "b.read<UInt32>(at)");
        let params = [
            ("at".to_string(), Ty::Prim(Prim::Int), false),
            ("big_endian".to_string(), Ty::Prim(Prim::Bool), true),
        ];
        self.args(args, &params, span, "`read`", "argument");
        match item {
            Ty::Error => Ty::Error,
            item => Ty::Optional(Box::new(item)),
        }
    }

    /// `b.write<T>(at, n, big_endian: false)` (spec 2.13): nothing. It
    /// changes `b` in place, so `b` must be a `let`.
    pub(crate) fn bytes_write(
        &mut self,
        base: &kavach_ast::Expr,
        generics: &[kavach_ast::TypeExpr],
        args: &[kavach_ast::Arg],
        span: kavach_ast::Span,
    ) -> Ty {
        let item = self.fixed_number(generics, span, "write", "b.write<UInt32>(at, n)");
        self.require_var(base, "write");
        self.check_captured_change(base);
        let params = [
            ("at".to_string(), Ty::Prim(Prim::Int), false),
            ("n".to_string(), item, false),
            ("big_endian".to_string(), Ty::Prim(Prim::Bool), true),
        ];
        self.args(args, &params, span, "`write`", "argument");
        Ty::Unit
    }

    /// `Bytes.of<T>(n, big_endian: false)` (spec 2.13): `Bytes`.
    pub(crate) fn bytes_of(
        &mut self,
        generics: &[kavach_ast::TypeExpr],
        args: &[kavach_ast::Arg],
        span: kavach_ast::Span,
    ) -> Ty {
        let item = self.fixed_number(generics, span, "Bytes.of", "Bytes.of<UInt32>(n)");
        let params = [
            ("n".to_string(), item, false),
            ("big_endian".to_string(), Ty::Prim(Prim::Bool), true),
        ];
        self.args(args, &params, span, "`Bytes.of`", "argument");
        Ty::Prim(Prim::Bytes)
    }

    /// `Bytes.of_list<T>(xs, big_endian: false)` (spec 2.13): `Bytes`.
    pub(crate) fn bytes_of_list(
        &mut self,
        generics: &[kavach_ast::TypeExpr],
        args: &[kavach_ast::Arg],
        span: kavach_ast::Span,
    ) -> Ty {
        let how = "Bytes.of_list<Int>(xs)";
        let item = self.fixed_number(generics, span, "Bytes.of_list", how);
        let params = [
            ("xs".to_string(), Ty::List(Box::new(item)), false),
            ("big_endian".to_string(), Ty::Prim(Prim::Bool), true),
        ];
        self.args(args, &params, span, "`Bytes.of_list`", "argument");
        Ty::Prim(Prim::Bytes)
    }

    /// The one type argument of `as_list`, `read`, `write` or `of` (`name`): a
    /// number of fixed size, or `Ty::Error` after saying why. `how`
    /// shows a call. Inside the standard library it may be a type
    /// parameter, whose calls see to the size (`tensor.from_bytes`).
    pub(crate) fn fixed_number(
        &mut self,
        generics: &[kavach_ast::TypeExpr],
        span: kavach_ast::Span,
        name: &str,
        how: &str,
    ) -> Ty {
        let item = match generics {
            [g] => self.lower(g, None),
            _ => {
                self.error(
                    span,
                    Code::Check,
                    format!("write the type of the numbers: `{how}`"),
                );
                return Ty::Error;
            }
        };
        let in_std = || {
            self.res.modules[self.res.module_at(span.start)]
                .name
                .starts_with("std.")
        };
        let fixed = matches!(&item, Ty::Prim(p) if p.is_int())
            || matches!(item, Ty::Prim(Prim::Float | Prim::Float32))
            || (matches!(self.inf.resolve(&item), Ty::Param(_)) && in_std());
        if !fixed && !matches!(item, Ty::Error) {
            self.error(
                span,
                Code::TypeMismatch, format!("`{name}` takes numbers of a fixed size: `Int8`, `Int16`, `Int32`, `Int`, `UInt8`, `UInt16`, `UInt32`, `UInt64`, `Float32` or `Float`"),
            );
            return Ty::Error;
        }
        item
    }

    /// `Float.from_bits(n)` (spec 14.2): the `Float` with IEEE 754 bits `n`.
    pub(crate) fn float_from_bits(
        &mut self,
        args: &[kavach_ast::Arg],
        span: kavach_ast::Span,
    ) -> Ty {
        let params = [("bits".to_string(), Ty::Prim(Prim::UInt64), false)];
        self.args(args, &params, span, "`from_bits`", "argument");
        Ty::Prim(Prim::Float)
    }

    /// More methods of built-in types (spec 14.2).
    pub(crate) fn more_methods(&mut self, recv: &Ty, name: &str) -> Option<MethodSig> {
        let (int, boolean, string) = (
            Ty::Prim(Prim::Int),
            Ty::Prim(Prim::Bool),
            Ty::Prim(Prim::String),
        );
        let sig = |params: Vec<Ty>, ret: Ty| {
            Some(MethodSig {
                params,
                ret,
                named: Vec::new(),
            })
        };
        let list = |t: Ty| Ty::List(Box::new(t));
        let opt = |t: Ty| Ty::Optional(Box::new(t));
        match recv {
            // A `Decimal<digits: …, places: …>` has a `Decimal`'s (2.1).
            t if number(t) || matches!(t, Ty::Prim(Prim::Places(..))) => match name {
                "abs" => sig(vec![], t.clone()),
                // Its text for people: `price.text(places: 2)` (14.2).
                "text" => Some(MethodSig {
                    params: vec![],
                    ret: string.clone(),
                    named: vec![("places", int), ("thousands", string)],
                }),
                // The operator interfaces' methods (spec 2.16): `a.add(b)` is `a + b`.
                "add" | "sub" | "mul" | "div" | "rem" => sig(vec![t.clone()], t.clone()),
                "neg" => sig(vec![], t.clone()),
                "compare" => sig(vec![t.clone()], Ty::Prim(Prim::Int)),
                "min" | "max" => sig(vec![t.clone()], t.clone()),
                "clamp" => sig(vec![t.clone(), t.clone()], t.clone()),
                // A `Decimal`'s own are in the catalog; these give the
                // same `Decimal<digits: …, places: …>` (2.1).
                "round" | "round_even" if matches!(t, Ty::Prim(Prim::Places(..))) => {
                    sig(vec![int.clone()], t.clone())
                }
                // Decision 0051.
                "div_floor" | "mod" if matches!(t, Ty::Prim(p) if p.is_int()) => {
                    sig(vec![t.clone()], t.clone())
                }
                // The bit operators' methods, for whole numbers (spec 2.16).
                "bit_and" | "bit_or" if bits_of(t) => sig(vec![t.clone()], t.clone()),
                "bit_not" if bits_of(t) => sig(vec![], t.clone()),
                // Whole numbers of a fixed size (spec 14.2): `x ** n`, and
                // what their bits hold, for `Int<bits: n>` too.
                "pow" if sized_int(t) => sig(vec![t.clone()], t.clone()),
                "is_even" | "is_odd" if bit_width(t) => sig(vec![], boolean.clone()),
                "count_ones" | "leading_zeros" | "trailing_zeros" if bit_width(t) => {
                    sig(vec![], int.clone())
                }
                _ => None,
            },
            Ty::List(t) => {
                let t = (**t).clone();
                let item = self.inf.resolve(&t);
                // `List.members()`'s `[T]` (spec 14.32) has the methods
                // only some items allow.
                let any = crate::reflect::any_item(&item);
                match name {
                    // `[Char]` joins too: `s.chars()[::-1].join("")` (spec 14.2).
                    "join" if any || matches!(item, Ty::Prim(Prim::Char)) => {
                        sig(vec![string.clone()], string)
                    }
                    "join" if self.inf.unify(&t, &string) => sig(vec![string.clone()], string),
                    "sort" | "min" | "max" if !any && self.ordered(&item) == Some(false) => None,
                    "sort" => sig(vec![], list(t)),
                    "min" | "max" => sig(vec![], opt(t)),
                    _ => None,
                }
            }
            Ty::Builtin("Regex", _) => {
                let opt_list = |t: Ty| opt(list(t));
                match name {
                    "is_match" => sig(vec![string], boolean),
                    "find" => sig(vec![string.clone()], opt(string)),
                    "find_all" | "split" => sig(vec![string.clone()], list(string)),
                    "captures" => sig(vec![string.clone()], opt_list(opt(string))),
                    "named_captures" => sig(
                        vec![string.clone()],
                        opt(Ty::Map(Box::new(string.clone()), Box::new(string))),
                    ),
                    "replace" | "replace_all" => sig(vec![string.clone(), string.clone()], string),
                    _ => None,
                }
            }
            // Every number has a text for people, so a `T: Number` does.
            Ty::Param(_) if name == "text" && self.number_param(recv, false) => {
                self.more_methods(&Ty::Prim(Prim::Int), name)
            }
            // The methods a `T`'s bounds give it (spec 2.16, 1.11).
            Ty::Param(_) => self.bound_method_sig(recv, name),
            _ => None,
        }
    }
}

/// The names of built-in method `name`'s parameters, so a call may give
/// them by name (spec 3.2); empty for a method whose parameters have none.
pub(crate) fn param_names(recv: &Ty, name: &str) -> &'static [&'static str] {
    match recv {
        Ty::Builtin("Regex", _) => regex_params(name),
        Ty::Builtin("Connection" | "UdpSocket", _) => crate::catalog::net_params(name),
        // `d.round(places)`, `d.round_even(places)` (spec 14.2).
        Ty::Prim(p) if p.is_decimal() && matches!(name, "round" | "round_even") => &["places"],
        Ty::List(_) if name == "remove_many" => &["places"],
        _ => &[],
    }
}

/// The parameters of a `Regex`'s method `name` (spec 14.8): `text`, and
/// for `replace` and `replace_all` then `new`.
pub fn regex_params(name: &str) -> &'static [&'static str] {
    match name {
        "replace" | "replace_all" => &["text", "new"],
        "is_match" | "find" | "find_all" | "captures" | "named_captures" | "split" => &["text"],
        _ => &[],
    }
}

/// A whole number whose bits a method reads (spec 14.2): `Int8` …
/// `UInt64`, and `Int<bits: n>` and `UInt<bits: n>` of at most 64 bits.
/// A wider one is a `BigInt` underneath, which they don't read yet.
fn bit_width(t: &Ty) -> bool {
    sized_int(t) || matches!(t, Ty::Prim(Prim::Bits(n, _)) if *n <= 64)
}

/// A whole number the bit operators work on: any but a range, which is
/// about values, not bits (spec 2.1).
fn bits_of(t: &Ty) -> bool {
    matches!(t, Ty::Prim(p) if p.is_int() && !matches!(p, Prim::Ranged(..)))
}

/// `Int`, `Int8` … `UInt64`: a whole number of 8, 16, 32 or 64 bits.
pub(crate) fn sized_int(t: &Ty) -> bool {
    matches!(t, Ty::Prim(p) if p.is_int() && !matches!(p, Prim::Bits(..) | Prim::Ranged(..)))
}
