// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Numbers in types (spec 2.9, decision 0137): types are positional,
//! numbers are named. `[Float]<len: 3>`, `List<Int, max: 2>`,
//! `Bytes<len: 32>`, and a program's own `type Grid<T, width: Int>`.
//! Here: the numbers a program declares and gives, and the types they
//! make. Literals, conversions and the rest are in `size_checks.rs`.

use crate::checker::Checker;
use crate::ty::{SizeKind, Ty};
use kavach_ast::Code;
use kavach_ast::*;
use kavach_resolver::DefId;
use std::collections::{HashMap, HashSet};

/// The largest limit a collection may have (spec 2.2): 2³² − 2.
pub(crate) const MAX_LIMIT: i64 = 4_294_967_294;

/// A call of a function with number parameters: where, the function's
/// name, and each number parameter with what it was given.
pub(crate) type NumCall = (Span, String, Vec<(DefId, Ty)>);

/// What the checker keeps about numbers in types.
#[derive(Default)]
pub(crate) struct Sizes {
    /// Every number parameter (`width: Int`), with its default.
    pub(crate) params: HashMap<DefId, Option<Expr>>,
    /// The generic parameters of every type, types and numbers, in the
    /// order they are declared.
    pub(crate) type_generics: HashMap<DefId, Vec<DefId>>,
    /// Constants known while compiling: `const n = 4`.
    pub(crate) consts: HashMap<DefId, i64>,
    /// `const`s set to number literals: `==` between two warns not (1.8).
    pub(crate) exact: HashSet<DefId>,
    /// Where the numbers variables hold came from (`number_made.rs`).
    pub(crate) made: crate::number_made::Made,
    /// Operators and values given where a `Decimal` goes, by span, and the
    /// messages that advise a float but for a `Decimal` around them.
    pub(crate) decimal_places: HashSet<(u32, u32)>,
    pub(crate) float_advice: Vec<(Span, String, String)>,
    /// Messages that advise to convert what a function gives, and the
    /// function, as a division inside it would have lost the fraction.
    pub(crate) call_advice: Vec<crate::number_mismatch::CallAdvice>,
    /// Values of a range type given as an `Int` (`range_values.rs`).
    pub(crate) widened: HashSet<(u32, u32)>,
    /// Which parameters of the call whose arguments are checked next are
    /// `inout`: what they are given comes back changed.
    pub(crate) two_way: Vec<bool>,
    /// The next call takes floats where its types are open (`math.sqrt`).
    pub(crate) takes_floats: bool,
    /// The written number a method is called on, and the method:
    /// `2.max(x)` (`number_mismatch.rs`).
    pub(crate) literal_base: Option<(String, String)>,
    /// Constants set to a list literal, with how many items it has:
    /// `const sizes = [2, 3]` (spec 1.12).
    pub(crate) lists: HashMap<DefId, usize>,
    /// Values made with a `max` limit in their type, by span: the limit,
    /// a `Num` or a number parameter's `Param`.
    pub(crate) limits: HashMap<(u32, u32), Ty>,
    /// `try List<Int, max: 2>(xs)`: conversions checked while running.
    /// The type as it is shown, with `{n}` for its number.
    pub(crate) checks: HashMap<(u32, u32), (SizeKind, Ty, String)>,
    /// `List<T, len: n>.filled(v)`: how many items each makes, by span.
    pub(crate) filled: HashMap<(u32, u32), Ty>,
    /// The number arguments of each call of a function with number
    /// parameters, by its span.
    pub(crate) calls: Vec<NumCall>,
    /// Each written `Int<bits: n>`, `UInt<bits: n>` or `Int<range: …>`
    /// with its own limits, by the written type's span.
    pub(crate) wholes: HashMap<(u32, u32), crate::ty::Prim>,
    /// Text given to a `String<max: n>` (`text_limits.rs`).
    pub(crate) texts: crate::text_limits::Texts,
    /// Number literals, to check against the type each ends up with.
    pub(crate) written: crate::written_numbers::Written,
}

impl Checker<'_> {
    /// Notes every number parameter and module constant, before any
    /// type is lowered.
    pub(crate) fn collect_numbers(&mut self, file: &File) {
        for item in &file.items {
            match &item.kind {
                ItemKind::Stmt(s) => {
                    if let StmtKind::Let { value, .. } = &s.kind
                        && let Some(id) = kavach_resolver::module_const(s)
                        && let Some(&def) = self.decl.get(&id.span.start)
                        && let Some(v) = self.const_num(value)
                    {
                        self.sizes.consts.insert(def, v);
                    }
                }
                ItemKind::Type(t) => {
                    let defs = self.note_generics(&t.generics);
                    if let Some(&def) = self.decl.get(&t.name.span.start) {
                        self.sizes.type_generics.insert(def, defs);
                    }
                    if let TypeBody::Record(r) = &t.body {
                        self.note_method_generics(&r.methods);
                    }
                }
                ItemKind::Fn(f) => {
                    self.note_generics(&f.generics);
                }
                ItemKind::Extend(e) => self.note_method_generics(&e.methods),
                ItemKind::Interface(i) => {
                    let defs = self.note_generics(&i.generics);
                    if let Some(&def) = self.decl.get(&i.name.span.start) {
                        self.sizes.type_generics.insert(def, defs);
                    }
                    self.note_method_generics(&i.methods);
                }
                _ => {}
            }
        }
    }

    fn note_method_generics(&mut self, methods: &[Item]) {
        for m in methods {
            if let ItemKind::Fn(f) = &m.kind {
                self.note_generics(&f.generics);
            }
        }
    }

    fn note_generics(&mut self, generics: &[GenericParam]) -> Vec<DefId> {
        let mut defs = Vec::new();
        for g in generics {
            let Some(&def) = self.decl.get(&g.name.span.start) else {
                continue;
            };
            if g.is_number() {
                self.sizes.params.insert(def, g.default.clone());
            } else if g.default.is_some() {
                self.error(
                    g.name.span,
                    Code::Arguments,
                    "only a number parameter has a default (spec 2.9)",
                );
            }
            defs.push(def);
        }
        defs
    }

    /// Whether `def` is a number parameter.
    pub(crate) fn is_num_param(&self, def: DefId) -> bool {
        self.sizes.params.contains_key(&def)
    }

    /// Records a constant known while compiling (`const n = 4`).
    pub(crate) fn note_const(&mut self, pattern: &Pattern, value: &Expr, mutable: bool) {
        let (false, PatternKind::Binding(id)) = (mutable, &pattern.kind) else {
            return;
        };
        let Some(&def) = self.decl.get(&id.span.start) else {
            return;
        };
        if let Some(v) = self.const_num(value) {
            self.sizes.consts.insert(def, v);
        }
        if let ExprKind::List(items) = &value.kind {
            self.sizes.lists.insert(def, items.len());
        }
    }

    /// The value of `e` when it is known while compiling: whole-number
    /// literals and constants, joined by `+ - * / % **` and a minus.
    pub(crate) fn const_num(&self, e: &Expr) -> Option<i64> {
        match &e.kind {
            ExprKind::Int(n) => i64::try_from(*n).ok(),
            // The smallest `Int`'s digits alone are past the largest.
            ExprKind::Unary(UnaryOp::Neg, x) => match &x.kind {
                ExprKind::Int(n) => i64::try_from(-i128::from(*n)).ok(),
                _ => self.const_num(x)?.checked_neg(),
            },
            ExprKind::Name(id) => {
                let def = self.res.uses.get(&id.span.start)?;
                self.sizes.consts.get(def).copied()
            }
            ExprKind::Binary(op, l, r) => {
                let (a, b) = (self.const_num(l)?, self.const_num(r)?);
                match op {
                    BinaryOp::Add => a.checked_add(b),
                    BinaryOp::Sub => a.checked_sub(b),
                    BinaryOp::Mul => a.checked_mul(b),
                    BinaryOp::Div => a.checked_div(b),
                    BinaryOp::Rem => a.checked_rem(b),
                    BinaryOp::Pow => a.checked_pow(u32::try_from(b).ok()?),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// `[T]<…>`, `{K: V}<…>` and `List<T, …>`, `Dict`, `Set`, `Ring` and
    /// `Bytes` with their numbers: `base` with its `max` or `len`.
    pub(crate) fn sized_type(&mut self, what: &str, base: Ty, nums: &[&TypeExpr]) -> Ty {
        let allowed: &[SizeKind] = match what {
            "List" => &[SizeKind::Max, SizeKind::Len],
            "Bytes" => &[SizeKind::Len],
            "Dict" | "Set" | "Ring" | "String" => &[SizeKind::Max],
            _ => &[],
        };
        let takes = match allowed {
            [SizeKind::Max, SizeKind::Len] => "`max` or `len`",
            [SizeKind::Len] => "`len`",
            _ => "`max`",
        };
        let mut found: Option<(SizeKind, Ty)> = None;
        for n in nums {
            let TypeKind::Num { name, value } = &n.kind else {
                continue;
            };
            if allowed.is_empty() {
                self.not_built_numbers(what, n.span);
                return base;
            }
            let Some(name) = name else {
                let v = self
                    .const_num(value)
                    .map_or("2".to_string(), |v| v.to_string());
                let first = if allowed[0] == SizeKind::Len {
                    "len"
                } else {
                    "max"
                };
                self.error(
                    n.span,
                    Code::Arguments,
                    format!("a number in a type has a name: write `{first}: {v}` (spec 2.9)"),
                );
                continue;
            };
            let kind = match name.name.as_str() {
                "max" => SizeKind::Max,
                "len" => SizeKind::Len,
                _ => {
                    self.error(
                        name.span,
                        Code::Arguments,
                        format!(
                            "`{what}` has no number `{}`: it takes {takes} (spec 2.2)",
                            name.name
                        ),
                    );
                    continue;
                }
            };
            if !allowed.contains(&kind) {
                self.error(
                    name.span,
                    Code::Arguments,
                    format!("`{what}` takes {takes}, not `{}` (spec 2.2)", name.name),
                );
                continue;
            }
            if found.is_some() {
                self.error(
                    n.span,
                    Code::Check,
                    "a collection's type has one number: `max` or `len` (spec 2.2)",
                );
                continue;
            }
            let mut v = self.num_arg(value, what, &name.name);
            if let Ty::Num(x) = v
                && !(0..=MAX_LIMIT).contains(&x)
            {
                self.error(
                    value.span,
                    Code::Literal,
                    format!("a limit is from 0 to 4,294,967,294, not {x} (spec 2.2)"),
                );
                v = Ty::Error;
            }
            found = Some((kind, v));
        }
        match found {
            Some((kind, n)) => Ty::Sized(Box::new(base), kind, Box::new(n)),
            None => base,
        }
    }

    /// The arguments of a program's own type `def` written as `args`, in
    /// the order of its generic parameters: types in order, numbers by
    /// name (spec 2.9). A number left out takes its default; with
    /// `infer`, one with none is worked out, else it is an error.
    pub(crate) fn adt_args(
        &mut self,
        def: DefId,
        args: &[TypeExpr],
        self_ty: Option<&Ty>,
        span: Span,
        infer: bool,
    ) -> Vec<Ty> {
        let generics = self.generic_list(def);
        let has_nums = generics.iter().any(|g| self.is_num_param(*g))
            || args.iter().any(|a| matches!(a.kind, TypeKind::Num { .. }));
        if !has_nums {
            return args.iter().map(|a| self.lower(a, self_ty)).collect();
        }
        let owner = self.res.defs[def].name.clone();
        let mut out: Vec<Option<Ty>> = vec![None; generics.len()];
        let slots: Vec<usize> = (0..generics.len())
            .filter(|i| !self.is_num_param(generics[*i]))
            .collect();
        let (mut next_type, mut seen_num) = (0, false);
        let mut unnamed: Vec<(Span, String)> = Vec::new();
        let mut too_many = false;
        for a in args {
            let TypeKind::Num { name, value } = &a.kind else {
                if seen_num {
                    self.error(
                        a.span,
                        Code::Check, format!("the types come first, then the numbers with their names: `{owner}<Float, width: 3>` (spec 2.9)"),
                    );
                }
                match slots.get(next_type) {
                    Some(&i) => out[i] = Some(self.lower(a, self_ty)),
                    None => self.error(
                        a.span,
                        Code::Arguments,
                        format!(
                            "`{owner}` takes {} type argument{}, not more",
                            slots.len(),
                            if slots.len() == 1 { "" } else { "s" }
                        ),
                    ),
                }
                next_type += 1;
                continue;
            };
            seen_num = true;
            let place = match name {
                Some(n) => generics.iter().position(|g| self.def_name(*g) == n.name),
                None => (0..generics.len())
                    .find(|i| self.is_num_param(generics[*i]) && out[*i].is_none()),
            };
            let Some(i) = place.filter(|i| self.is_num_param(generics[*i])) else {
                // `Shape<3, 4>` is one mistake.
                if name.is_none() && std::mem::replace(&mut too_many, true) {
                    continue;
                }
                let (code, message) = match (name, place) {
                    (Some(n), Some(_)) => (
                        Code::Arguments,
                        format!(
                            "`{}` is a type parameter, and a type argument has no name: write the type before the numbers, as `{owner}<Float, …>` (spec 2.9)",
                            n.name
                        ),
                    ),
                    (Some(n), None) => {
                        let (code, named) = self.numbers_named(&generics);
                        (
                            code,
                            format!("`{owner}` has no number `{}`{named} (spec 2.9)", n.name),
                        )
                    }
                    (None, _) => {
                        let more = match generics.iter().any(|g| self.is_num_param(*g)) {
                            true => "more ",
                            false => "",
                        };
                        (
                            Code::Arguments,
                            format!("`{owner}` takes no {more}numbers (spec 2.9)"),
                        )
                    }
                };
                self.error_once(a.span, code, message);
                continue;
            };
            let pname = self.def_name(generics[i]).to_string();
            if name.is_none() {
                let v = self
                    .const_num(value)
                    .map_or("…".to_string(), |v| v.to_string());
                unnamed.push((a.span, format!("{pname}: {v}")));
            }
            if out[i].is_some() {
                self.error(a.span, Code::Duplicate, format!("`{pname}` is given twice"));
                continue;
            }
            out[i] = Some(self.num_arg(value, &owner, &pname));
        }
        // `Grid<Float, 2, 3>`: one error, showing every name.
        if let Some((at, _)) = unnamed.first() {
            let named: Vec<&str> = unnamed.iter().map(|(_, s)| s.as_str()).collect();
            self.error(
                *at,
                Code::Arguments,
                format!(
                    "a number in a type has a name, as a named argument has: write `{}` (spec 2.9)",
                    named.join(", ")
                ),
            );
        }
        let mut result = Vec::new();
        for (i, g) in generics.iter().enumerate() {
            let t = match out[i].take() {
                Some(t) => t,
                None if !self.is_num_param(*g) => self.fresh(),
                None => match self.sizes.params.get(g).cloned().flatten() {
                    Some(d) => {
                        let pname = self.def_name(*g).to_string();
                        self.num_arg(&d, &owner, &pname)
                    }
                    None if infer => self.fresh(),
                    None => {
                        let pname = self.def_name(*g).to_string();
                        self.error(
                            span,
                            Code::Arguments, format!("`{owner}` needs its number `{pname}`: write `{pname}: …` in `<…>` (spec 2.9)"),
                        );
                        Ty::Error
                    }
                },
            };
            result.push(t);
        }
        result
    }

    /// The generic parameters of type `def`, in order.
    pub(crate) fn generic_list(&self, def: DefId) -> Vec<DefId> {
        match self.sizes.type_generics.get(&def) {
            Some(g) => g.clone(),
            None => self
                .types
                .get(&def)
                .map(|t| t.generics.clone())
                .unwrap_or_default(),
        }
    }

    /// ": its numbers are `width` and `height`", for messages, with the
    /// code of the message it ends.
    fn numbers_named(&self, generics: &[DefId]) -> (Code, String) {
        let names: Vec<String> = (generics.iter())
            .filter(|g| self.is_num_param(**g))
            .map(|g| format!("`{}`", self.def_name(*g)))
            .collect();
        match names.len() {
            0 => (Code::Arguments, ": it takes no numbers".to_string()),
            _ => (
                Code::TypeMismatch,
                format!(": its numbers are {}", names.join(", ")),
            ),
        }
    }

    /// The explicit generic arguments of a call of a function with
    /// `generics`: types in order, numbers by name.
    pub(crate) fn explicit_generics(
        &mut self,
        generics: &[DefId],
        explicit: &[TypeExpr],
        name: &str,
    ) -> HashMap<DefId, Ty> {
        let mut out = HashMap::new();
        let types: Vec<DefId> = (generics.iter().copied())
            .filter(|g| !self.is_num_param(*g))
            .collect();
        let mut next = 0;
        for w in explicit {
            match &w.kind {
                TypeKind::Num {
                    name: Some(n),
                    value,
                } => match generics.iter().find(|g| self.def_name(**g) == n.name) {
                    Some(&g) if self.is_num_param(g) => {
                        let v = self.num_arg(value, name, &n.name);
                        out.insert(g, v);
                    }
                    _ => {
                        let (code, named) = self.numbers_named(generics);
                        self.error(
                            n.span,
                            code,
                            format!("`{name}` has no number `{}`{named} (spec 2.9)", n.name),
                        );
                    }
                },
                TypeKind::Num { name: None, value } => {
                    let first = (generics.iter())
                        .find(|g| self.is_num_param(**g) && !out.contains_key(*g))
                        .map(|g| self.def_name(*g).to_string());
                    let v = self
                        .const_num(value)
                        .map_or("…".to_string(), |v| v.to_string());
                    let (code, message) = match first {
                        Some(p) => (
                            Code::Arguments,
                            format!("a number in a type has a name: write `{p}: {v}` (spec 2.9)"),
                        ),
                        None => (
                            Code::Arguments,
                            format!("`{name}` takes no numbers (spec 2.9)"),
                        ),
                    };
                    self.error(w.span, code, message);
                }
                _ => {
                    if let Some(&g) = types.get(next) {
                        let t = self.lower(w, None);
                        out.insert(g, t);
                    }
                    next += 1;
                }
            }
        }
        out
    }
}
