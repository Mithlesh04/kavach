// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Written types as checker types (spec 2): names, collections, function
//! types, numbers in types, and inline unions (`inline_unions.rs`).

use crate::built_in_types::wrong_built_in;
use crate::checker::Checker;
use crate::collect::builtin_type;
use crate::ty::Ty;
use kavach_ast::Code;
use kavach_ast::*;
use kavach_resolver::DefKind;

impl Checker<'_> {
    /// A written type as a checker type. `self_ty` is what `Self` means.
    pub(crate) fn lower(&mut self, t: &TypeExpr, self_ty: Option<&Ty>) -> Ty {
        self.read_types.insert(t.span.start);
        let boxed = |c: &mut Self, t: &TypeExpr| Box::new(c.lower(t, self_ty));
        match &t.kind {
            TypeKind::Named {
                path,
                args: written,
            } => {
                // `regex.Regex`, `fs.FsError`: the type is the last name.
                let named = path.segments.last().unwrap_or(&path.segments[0]);
                let Some(&def) = self.res.uses.get(&named.span.start) else {
                    return Ty::Error;
                };
                if let Some(t) = self.aliases.get(&def) {
                    return t.clone();
                }
                if self.unions.aliases.contains(&def) {
                    self.error(t.span, Code::TypeMismatch, "an inline union can't hold itself (spec 2.6)\nhelp: declare a union with variants, as `type Tree = Leaf(value: Int) | Node(items: [Tree])`");
                    return Ty::Error;
                }
                let kind = self.res.defs[def].kind;
                if matches!(kind, DefKind::Type) && self.tensor_def() == Some(def) {
                    return self.written_tensor(def, written, self_ty, t.span);
                }
                if matches!(kind, DefKind::Type) {
                    let args = self.adt_args(def, written, self_ty, t.span, false);
                    self.written_bounds.push((def, args.clone(), t.span, None));
                    return Ty::Adt(def, args);
                }
                // An interface takes its own arguments, and no others (2.15).
                if matches!(kind, DefKind::Interface) {
                    let args = self.adt_args(def, written, self_ty, t.span, false);
                    self.too_many_types(def, args.len(), t.span);
                    return Ty::Adt(def, args);
                }
                // Numbers come after the types (spec 2.9).
                let nums: Vec<&TypeExpr> = (written.iter())
                    .filter(|a| matches!(a.kind, TypeKind::Num { .. }))
                    .collect();
                let args: Vec<Ty> = (written.iter())
                    .filter(|a| !matches!(a.kind, TypeKind::Num { .. }))
                    .map(|a| self.lower(a, self_ty))
                    .collect();
                if matches!(kind, DefKind::Builtin) {
                    let what = match self.res.defs[def].name.as_str() {
                        "List" => "list",
                        "Dict" => "dict",
                        "Set" => "set",
                        "Ring" => "ring",
                        _ => "",
                    };
                    if let (false, Some(item)) = (what.is_empty(), args.last()) {
                        self.held_stream(what, item, t.span);
                    }
                }
                let d = &self.res.defs[def];
                match d.kind {
                    DefKind::Capability | DefKind::Agent => {
                        if let Some(n) = nums.first() {
                            let name = d.name.clone();
                            self.not_built_numbers(&name, n.span);
                        }
                        self.too_many_types(def, args.len(), t.span);
                        Ty::Adt(def, args)
                    }
                    DefKind::GenericParam if self.is_num_param(def) => {
                        self.error(t.span, Code::Check, format!("`{}` is a number, not a type: it goes in `<…>` with a name, as `[Float]<len: {0}>` (spec 2.9)", d.name));
                        Ty::Error
                    }
                    DefKind::GenericParam => Ty::Param(def),
                    // `Int<bits: 24>`, `Int<range: 1..=65535>` (spec 2.1).
                    DefKind::Builtin
                        if matches!(d.name.as_str(), "Int" | "UInt") && !nums.is_empty() =>
                    {
                        let name = d.name.clone();
                        self.int_type(&name, &nums, t.span)
                    }
                    DefKind::Builtin if d.name == "UInt" => self.bare_uint(t.span),
                    DefKind::Builtin if d.name == "Range" => {
                        self.written_range(args, &nums, t.span)
                    }
                    // `Decimal<digits: 10, places: 2>` (spec 2.1).
                    DefKind::Builtin if d.name == "Decimal" && !nums.is_empty() => {
                        self.decimal_type(&nums, t.span)
                    }
                    DefKind::Builtin if !nums.is_empty() => {
                        let name = d.name.clone();
                        // `List<max: 2>`: the item types are inferred.
                        let args = match (args.is_empty(), name.as_str()) {
                            (true, "Dict") => vec![self.fresh(), self.fresh()],
                            (true, _) => vec![self.fresh()],
                            (false, _) => args,
                        };
                        let base = builtin_type(&name, args, self_ty);
                        self.sized_type(&name, base, &nums)
                    }
                    DefKind::Builtin => {
                        let name = d.name.clone();
                        if let Some((code, why)) = wrong_built_in(&name, args.len()) {
                            self.error_once(t.span, code, why);
                            return Ty::Error;
                        }
                        let d = &self.res.defs[def];
                        self.frozen.used |= d.name == "Frozen";
                        // `Task<()>`: of a task that gives nothing (spec 9.1).
                        let args = match (d.name.as_str(), &args[..]) {
                            ("Task", [Ty::Tuple(none)]) if none.is_empty() => vec![Ty::Unit],
                            _ => args,
                        };
                        let t = builtin_type(&d.name, args, self_ty);
                        if let Ty::Builtin("Ptr", pointee) = &t
                            && let Some(p) = pointee.first()
                        {
                            self.ptr_checks.push((p.clone(), named.span));
                        }
                        t
                    }
                    // `a: log`: the module's own name, no type of it.
                    DefKind::Import | DefKind::Module
                        if path.segments.len() == 1
                            && d.name.starts_with(|c: char| c.is_ascii_lowercase()) =>
                    {
                        self.error(t.span, Code::WrongPlace, format!("`{0}` is a module, not a type: name one of its types, like `{0}.Name` (spec 10.2)", d.name));
                        Ty::Error
                    }
                    _ => Ty::Error,
                }
            }
            TypeKind::List(t) => {
                let item = boxed(self, t);
                self.held_stream("list", &item, t.span);
                Ty::List(item)
            }
            TypeKind::Map(k, v) => {
                let (key, value) = (boxed(self, k), boxed(self, v));
                self.held_stream("dict", &value, v.span);
                Ty::Map(key, value)
            }
            TypeKind::Optional(t) => Ty::Optional(boxed(self, t)),
            TypeKind::Tuple(ts) => {
                let items: Vec<Ty> = ts.iter().map(|t| self.lower(t, self_ty)).collect();
                for (item, t) in items.iter().zip(ts) {
                    self.held_stream("tuple", item, t.span);
                }
                Ty::Tuple(items)
            }
            TypeKind::AnonRecord(fields) => {
                let mut fs: Vec<(String, Ty)> = Vec::new();
                let mut skip = Vec::new();
                for (name, ft, may_skip) in fields {
                    let ty = self.lower(ft, self_ty);
                    if *may_skip {
                        skip.push(name.name.clone());
                    }
                    if fs.iter().any(|(n, _)| *n == name.name) {
                        self.error(
                            name.span,
                            Code::Duplicate,
                            format!("the field `{}` is written twice", name.name),
                        );
                        continue;
                    }
                    fs.push((name.name.clone(), ty));
                }
                // Its values print their fields in this order (2.14).
                let order = fs.iter().map(|(n, _)| n.clone()).collect();
                self.made.facts.note_order(t.span.start, order);
                fs.sort_by(|a, b| a.0.cmp(&b.0));
                Ty::Anon(fs, crate::ty::Made::may_leave_out(skip))
            }
            // A function that can fail returns a `Result` (spec 3.4).
            TypeKind::Fn {
                params,
                ret,
                errors,
                uses,
            } => {
                let r = ret.as_ref().map_or(Ty::Unit, |r| self.lower(r, self_ty));
                let r = match errors {
                    Some(e) => Ty::Result(Box::new(r), Box::new(self.error_type(e, self_ty))),
                    None => r,
                };
                let limit = uses.as_ref().map(|paths| {
                    (paths.iter())
                        .map(|p| self.res.cap_path_key(&p.segments))
                        .collect()
                });
                Ty::Fn(
                    params.iter().map(|t| self.lower(t, self_ty)).collect(),
                    Box::new(r),
                    limit,
                )
            }
            // `[Int]<max: 2>`, `{K: V}<max: 100>` (spec 2.2).
            TypeKind::WithNums(base, nums) => {
                let what = match base.kind {
                    TypeKind::Map(..) => "Dict",
                    _ => "List",
                };
                let lowered = self.lower(base, self_ty);
                let nums: Vec<&TypeExpr> = nums.iter().collect();
                for n in &nums {
                    if !matches!(n.kind, TypeKind::Num { .. }) {
                        self.error(n.span, Code::Check, format!("a type in `<…>` after a {} type: write the item type inside it (spec 2.2)", if what == "Dict" { "dict's" } else { "list's" }));
                    }
                }
                self.sized_type(what, lowered, &nums)
            }
            TypeKind::Union(members) => self.lower_union(t, members, self_ty),
            TypeKind::Made { base, only, names } => self.made_type(t, base, *only, names, self_ty),
            TypeKind::Partial(base) => self.partial_type(t, base, self_ty),
            TypeKind::None => {
                self.error(t.span, Code::TypeMismatch, "`none` alone is not a type: write it in a union, `String | none`, or write an optional, `String?` (spec 2.6, 2.7)");
                Ty::Error
            }
            // A number is written only in `<…>`, and what it is written for
            // reads it: `json.schema<3>()` takes a type.
            TypeKind::Num { .. } => {
                self.error_once(
                    t.span,
                    Code::TypeMismatch,
                    "a number is not a type: write a type here, as `Int` (spec 2.9)".to_string(),
                );
                Ty::Error
            }
            TypeKind::Error => Ty::Error,
        }
    }

    /// `Range<T>`, a range of the whole-number type `T` (spec 2.2).
    fn written_range(&mut self, args: Vec<Ty>, nums: &[&TypeExpr], span: Span) -> Ty {
        let [item] = args.as_slice() else {
            self.error(
                span,
                Code::Arguments,
                "`Range` takes one type, the type of its numbers, as `Range<Int>` (spec 2.2)",
            );
            return Ty::Error;
        };
        if !nums.is_empty() {
            self.error(span, Code::Arguments, "`Range` takes no number: write the type of its numbers alone, as `Range<Int>` (spec 2.2)");
            return Ty::Error;
        }
        match item {
            Ty::Prim(p) if p.is_int() => Ty::Range(Box::new(item.clone())),
            Ty::Error => Ty::Error,
            other => {
                let shown = self.show(other);
                self.error(span, Code::TypeMismatch, format!("a range counts whole numbers, so `Range<{shown}>` is not a type: write `Range<Int>` or another whole-number type (spec 1.8, 2.2)"));
                Ty::Error
            }
        }
    }
}
