// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Making records and variants (spec 2.4): named arguments, defaults,
//! type arguments and the type's number bounds.

use crate::checker::{Checker, Shape};
use crate::ty::Ty;
use kavach_ast::Code;
use kavach_ast::*;
use kavach_resolver::DefId;

impl Checker<'_> {
    /// A type argument of the expected type that holds a function type
    /// with a `uses` limit is the instance's too, so the fields are
    /// checked against the limit (spec 3.4): `Box(item: f)` where a
    /// `Box<fn() -> Int uses Random>` is expected. So is one with a number:
    /// `Box(value: "abc")` where a `Box<String<max: 3>>` is (spec 2.9).
    fn limits_from(&mut self, instance: &Ty, expected: Option<&Ty>) {
        let want = match expected.map(|t| self.inf.shallow(t)) {
            Some(Ty::Optional(t)) => self.inf.shallow(&t),
            Some(t) => t,
            None => return,
        };
        let (Ty::Adt(d, args), Ty::Adt(w, wants)) = (instance, want) else {
            return;
        };
        if *d != w || args.len() != wants.len() {
            return;
        }
        for (a, w) in args.iter().zip(&wants) {
            // An `Unknown` is never inferred, so it comes from here: a
            // `Box<Unknown>` expected (spec 2.23).
            if self.has_limit(w) || self.holds_unknown(w) || self.inf.has_number(w) {
                self.inf.unify(a, w);
            }
        }
    }

    /// `Count(2)` where `type Count = Shared<Int>`: an error, as the name
    /// `name` stands for type `held` and makes no value (spec 2.14).
    fn called_alias(&mut self, name: &str, held: &Ty, args: &[Arg], span: Span) -> Ty {
        for a in args {
            self.value(&a.value, None);
        }
        let shown = self.show(held);
        let help = match held {
            Ty::Builtin(..) | Ty::Set(_) | Ty::Sized(..) | Ty::Prim(_) | Ty::Adt(..) => {
                format!("write `{shown}` in its place")
            }
            _ => "write the value alone".to_string(),
        };
        self.error(
            span,
            Code::WrongPlace,
            format!(
                "`{name}` is a name for the type `{shown}`, and makes no value: {help} (spec 2.14)"
            ),
        );
        Ty::Error
    }

    /// `User(name: …)` or `TooLarge(value: …)`: records and variants are
    /// created with named arguments (spec 2.4). `expected` is the type
    /// where the value goes, if known.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn construct(
        &mut self,
        def: DefId,
        variant: Option<DefId>,
        args: &[Arg],
        span: Span,
        name: &str,
        written: &[kavach_ast::TypeExpr],
        expected: Option<&Ty>,
    ) -> Ty {
        if let (None, Some(held)) = (variant, self.aliases.get(&def).cloned()) {
            return self.called_alias(name, &held, args, span);
        }
        let (instance, subst) = self.written_instance(def, written, span);
        self.limits_from(&instance, expected);
        let fields = match (variant, self.types.get(&def).map(|t| t.shape.clone())) {
            (Some(v), _) => self.variant_fields(def, v).unwrap_or_default(),
            (None, Some(Shape::Record(fields))) => fields,
            (None, Some(Shape::Union(vs))) => {
                let one = vs.first().filter(|_| vs.len() == 1).map(|v| &v.name);
                let declared = |n: &&String| self.types.keys().any(|d| self.def_name(*d) == **n);
                let (code, message) = match one.filter(declared) {
                    Some(v) => (
                        Code::Variant,
                        format!(
                            "`{name}` is a union with one variant, `{v}`, not another name for the type `{v}`: write `{v}` where that type is meant (spec 2.6)"
                        ),
                    ),
                    None => (
                        Code::Check,
                        format!("`{name}` is a union: create one of its variants instead"),
                    ),
                };
                self.error(span, code, message);
                return Ty::Error;
            }
            _ => return Ty::Error,
        };
        if variant.is_none() {
            self.note_drop(def, span);
            self.check_construct_access(def, &fields, span, name);
        }
        // A distinct type is made from its value alone (spec 2.21).
        let distinct = variant.is_none() && self.distinct.contains(&def);
        if distinct && (args.len() != 1 || args[0].name.is_some()) {
            self.error(
                span,
                Code::Check, format!("a distinct type is made from the value it holds alone: write `{name}(value)` (spec 2.21)"),
            );
            for a in args {
                self.value(&a.value, None);
            }
            return instance;
        }
        // `Response(404, "no")` and `Response(status: 400)` (spec 14.11).
        let given = |field: &str| {
            args.iter()
                .any(|a| a.name.as_ref().is_some_and(|n| n.name == field))
        };
        if self.is_std(&instance, "std.http", "Response") && !given("headers") {
            self.error(
                span,
                Code::Arguments,
                "a response is made with `http.text(404, \"not found\")`, or `http.json_response(200, json.of(value))` (spec 14.11)",
            );
            for a in args {
                self.value(&a.value, None);
            }
            return instance;
        }
        if !distinct && args.iter().any(|a| a.name.is_none()) && !fields.is_empty() {
            let example = fields
                .iter()
                .map(|f| format!("{}: …", f.name))
                .collect::<Vec<_>>()
                .join(", ");
            let name = match variant {
                Some(_) if !name.contains('.') => format!("{}.{name}", self.def_name(def)),
                _ => name.to_string(),
            };
            self.error(
                span,
                Code::Arguments,
                format!("records are created with named arguments: write `{name}({example})`"),
            );
            for a in args {
                self.value(&a.value, None);
            }
            return instance;
        }
        // A C union is made from one of its fields (spec 10.7).
        let fields = match self.c_unions.contains(&def) {
            true => match self.c_union_field(&fields, args, span, name) {
                Some(f) => vec![f],
                None => return instance,
            },
            false => fields,
        };
        let params: Vec<_> = fields
            .iter()
            .map(|f| (f.name.clone(), self.inf.subst(&f.ty, &subst), f.has_default))
            .collect();
        let secret: Vec<bool> = fields.iter().map(|f| f.secret).collect();
        let errors = self.errors.len();
        self.args_with(args, &params, &secret, span, &format!("`{name}`"), "field");
        let given_well = self.errors.len() == errors;
        self.defaults_filled(variant.unwrap_or(def), &fields, args, span);
        // A type's number bounds (spec 2.9), now its fields are known.
        for (g, t) in &subst {
            self.check_type_bounds(*g, t, span);
            // A field given wrongly may be why nothing says the type.
            if given_well {
                self.filled_checks.push((*g, t.clone(), span));
            }
        }
        let given = subst.iter().map(|(g, t)| (*g, t.clone())).collect();
        self.types_given.push((def, given, span, None));
        instance
    }
}

impl Checker<'_> {
    /// `Channel<Int>(capacity: 2)` where `Channel` names the program's own
    /// type `def`, with no field `capacity` (spec 1.15): one error says
    /// so, for the type arguments, the field and the two ends it gives.
    pub(crate) fn means_channel(&mut self, def: DefId, args: &[Arg], span: Span) -> bool {
        let capacity = |a: &Arg| a.name.as_ref().is_some_and(|n| n.name == "capacity");
        let hidden = self.res.hides.get(&def).map(|d| &self.res.defs[*d].name);
        let own = match self.types.get(&def).map(|t| &t.shape) {
            Some(Shape::Record(fields)) => fields.iter().any(|f| f.name == "capacity"),
            _ => false,
        };
        let meant = hidden.is_some_and(|n| n == "Channel") && args.iter().any(capacity) && !own;
        if meant {
            self.error(
                span,
                Code::Arguments,
                "a `built-in Channel` can't be made where `Channel` names a type of your own (spec 1.15)",
            );
        }
        meant
    }
}
