// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Text views and builders (spec 2.18): the methods of `StrView`, the
//! calls a builder's catalog signature can't say, and `s.view()` on a
//! `String`; and the text methods that take a `Char` as well as text.

use crate::builtins::MethodSig;
use crate::checker::Checker;
use crate::ty::{Prim, Ty};
use kavach_ast::{Arg, Code};

/// `StrView`.
pub(crate) fn view_ty() -> Ty {
    Ty::Builtin("StrView", Vec::new())
}

/// Whether `t` is text a view or builder method takes: a `String` or a
/// `StrView`.
pub(crate) fn is_text(t: &Ty) -> bool {
    matches!(t, Ty::Prim(Prim::String) | Ty::Builtin("StrView", _))
}

impl Checker<'_> {
    /// The methods of a `StrView`. A `TextBuilder`'s are in the catalog
    /// (`kavach_kir::catalog`).
    pub(crate) fn view_method(&mut self, recv: &Ty, name: &str) -> Option<MethodSig> {
        let int = Ty::Prim(Prim::Int);
        let boolean = Ty::Prim(Prim::Bool);
        let string = Ty::Prim(Prim::String);
        let view = view_ty();
        let sig = |params: Vec<Ty>, ret: Ty| {
            Some(MethodSig {
                params,
                ret,
                named: Vec::new(),
            })
        };
        let views = Ty::List(Box::new(view.clone()));
        if !matches!(recv, Ty::Builtin("StrView", _)) {
            return None;
        }
        match name {
            "len" => sig(vec![], int),
            "is_empty" => sig(vec![], boolean),
            "trim" | "trim_start" | "trim_end" => sig(vec![], view),
            "split" => sig(vec![string], views),
            "lines" => sig(vec![], views),
            "find" => sig(vec![string], Ty::Optional(Box::new(int))),
            "starts_with" | "ends_with" | "contains" => sig(vec![string], boolean),
            "to_string" => sig(vec![], string),
            _ => None,
        }
    }

    /// The calls a signature can't say: `s.view()` with no positions, and
    /// text given as a `String` or a `StrView` to a builder.
    pub(crate) fn view_call(&mut self, recv: &Ty, name: &str, args: &[Arg]) -> Option<Ty> {
        let text_like = matches!(
            recv,
            Ty::Prim(Prim::String) | Ty::Builtin("StrView" | "TextBuilder", _)
        );
        if text_like && name == "view" && args.is_empty() {
            return Some(view_ty());
        }
        let builder = matches!(recv, Ty::Builtin("TextBuilder", _));
        let at = match name {
            "push" => 0,
            "insert" => 1,
            "replace" => 2,
            _ => return None,
        };
        if !builder || args.len() != at + 1 || args.iter().any(|a| a.name.is_some()) {
            return None;
        }
        let int = Ty::Prim(Prim::Int);
        for a in &args[..at] {
            let found = self.value(&a.value, None);
            if !self.fits(&found, &int, crate::fits::Flow::Value(&a.value)) {
                self.mismatch(&a.value, &int, &found);
            }
        }
        let text = &args[at].value;
        let found = self.value(text, None);
        let found = self.inf.resolve(&found);
        if !is_text(&found)
            && !self.fits(
                &found,
                &Ty::Prim(Prim::String),
                crate::fits::Flow::Value(text),
            )
        {
            let shown = self.show(&found);
            // A `Char` is added with `push_char` (spec 2.18).
            let fix = match found {
                Ty::Prim(Prim::Char) if name == "push" => ": write `push_char` for a `Char`",
                _ => "",
            };
            self.error(
                text.span,
                Code::TypeMismatch,
                format!(
                    "`{name}` takes a `String` or a `StrView`, but this is `{shown}`{fix} (spec 2.18)"
                ),
            );
        }
        Some(Ty::Unit)
    }

    /// `v == "text"`, `v < w`: when one side is a view, the other may be
    /// a view or a `String`. False when `left` is neither, and `right`
    /// is still to be checked.
    pub(crate) fn compare_text(
        &mut self,
        l: &kavach_ast::Expr,
        left: &Ty,
        right: &kavach_ast::Expr,
    ) -> bool {
        let left = self.inf.resolve(left);
        if !is_text(&left) {
            return false;
        }
        let view = matches!(left, Ty::Builtin("StrView", _));
        let found = self.value(right, if view { None } else { Some(&left) });
        let found = self.inf.resolve(&found);
        // `"h" == s[0]` compares `Char`s (spec 2.1).
        if self.char_text(l, &found) {
            return true;
        }
        let fits = is_text(&found) || matches!(found, Ty::Error | Ty::Never);
        if !fits && !self.fits(&found, &left, crate::fits::Flow::Value(right)) {
            self.mismatch(right, &left, &found);
        }
        true
    }

    /// `s.contains(c)`, `starts_with`, `ends_with`, `split`, `index_of`,
    /// `last_index_of`, `count`, `remove_prefix` and `remove_suffix`: a `Char` is looked for as its
    /// text (spec 14.2). The call's type.
    pub(crate) fn text_by_char(&mut self, recv: &Ty, name: &str, args: &[Arg]) -> Option<Ty> {
        let by_char = [
            "contains",
            "starts_with",
            "ends_with",
            "split",
            "index_of",
            "last_index_of",
            "count",
            "remove_prefix",
            "remove_suffix",
        ];
        let [arg] = args else {
            return None;
        };
        if *recv != Ty::Prim(Prim::String) || !by_char.contains(&name) || arg.name.is_some() {
            return None;
        }
        let found = self.value(&arg.value, None);
        let string = Ty::Prim(Prim::String);
        if !matches!(self.inf.resolve(&found), Ty::Prim(Prim::Char))
            && !self.fits(&found, &string, crate::fits::Flow::Value(&arg.value))
        {
            self.mismatch(&arg.value, &string, &found);
        }
        // A built-in's parameter isn't `secret` (8.7).
        let called = format!("`{name}`");
        self.check_secret_arg(&arg.value, "argument", "argument 1", &called);
        Some(match name {
            "split" => Ty::List(Box::new(string)),
            "remove_prefix" | "remove_suffix" => string,
            "index_of" | "last_index_of" => Ty::Optional(Box::new(Ty::Prim(Prim::Int))),
            "count" => Ty::Prim(Prim::Int),
            _ => Ty::Prim(Prim::Bool),
        })
    }
}
