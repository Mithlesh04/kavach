// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A call of a method the value's type doesn't have: the error, its code
//! (spec 13.6) and what to write instead.

use crate::checker::Checker;
use crate::ty::Ty;
use kavach_ast::{Arg, Code, Expr, ExprKind, Ident, StrPart};
use kavach_resolver::DefKind;

impl Checker<'_> {
    /// The error for `base.name(args)`, where `recv`, the type of `base`,
    /// has no method `name`.
    pub(crate) fn no_method(&mut self, recv: &Ty, base: &Expr, name: &Ident, args: &[Arg]) -> Ty {
        let recv = &self.decided(recv, base);
        let given = args.len();
        // `load(p).unwrap()`: that `load` can fail is told already.
        let unwraps = matches!(
            name.name.as_str(),
            "unwrap" | "expect" | "unwrap_or" | "is_ok" | "is_err"
        );
        let told = |e: &crate::Diagnostic| e.code == Code::CanFail && e.span == base.span;
        if unwraps && self.errors.iter().any(told) {
            return Ty::Error;
        }
        // `p.bit_and(1)` on a range is `p & 1` (spec 2.1).
        let bits = match name.name.as_str() {
            "bit_and" => Some("&"),
            "bit_or" => Some("|"),
            "bit_not" => Some("~"),
            _ => None,
        };
        if bits.is_some_and(|op| self.no_bits_on_range(base, recv, op)) {
            return Ty::Error;
        }
        // `s.join("-")` on a `Stream<Int>`: the method is there, its items
        // lack what it asks (13.6).
        if let Some(why) = self.stream_item_lacks(recv, &name.name) {
            // `min` and `max` lack an order, `join` text (13.6).
            let code = match name.name.as_str() {
                "join" => Code::TypeMismatch,
                _ => Code::Operators,
            };
            self.error(name.span, code, why);
            return Ty::Error;
        }
        if !matches!(recv, Ty::Error | Ty::Var(_)) {
            let shown = self.show(recv);
            // `people.sort((a, b) => a.age - b.age)`, with no order.
            let sort = matches!(recv, Ty::List(_)) && name.name == "sort";
            let sort =
                (sort.then(|| crate::what_to_write::sort_call(base, "sort", args))).flatten();
            let order = sort.or_else(|| self.order_hint(recv, &name.name));
            let unordered = order.is_some();
            let hint = (self.dict_read_hint(base, recv, &name.name, given))
                .or_else(|| crate::int_numbers::number_hint(recv, &name.name))
                .or(order)
                .or_else(|| crate::streams::needs_list(recv, base, &name.name))
                .or_else(|| self.unwrapped_method(recv, base, &name.name, args))
                .or_else(|| self.handlers_hint(recv))
                .or_else(|| self.pairs_first(recv, base, &name.name))
                .or_else(|| {
                    matches!(recv, Ty::Optional(_)).then(|| {
                        "it may be `none`: take its value first, with `if let` or `??` (spec 2.7)"
                            .to_string()
                    })
                });
            let kavach = (crate::other_names::kavach_name(recv, &name.name))
                .or(self.numpy_name(recv, &name.name))
                .or(self.library_name(recv, &name.name))
                .or(crate::table_methods::table_name(
                    recv,
                    self.table_row(recv).is_some(),
                    &name.name,
                ));
            // Another language's name for a job Kavach has (spec 13.6).
            let code = if kavach.is_some() {
                Code::NotKavach
            } else if unordered {
                Code::Operators // an order its items don't have (13.6)
            } else if matches!(recv, Ty::Optional(_)) && hint.is_some() {
                // `names.last().upper()`: the value in it has the method.
                Code::TypeMismatch
            } else {
                Code::NoMethod
            };
            self.error(
                name.span,
                code,
                match kavach {
                    Some(k) => {
                        // `a slice, `xs[a:b]``: the words bring their own quotes.
                        let k = crate::other_names::quoted(k);
                        format!("`{shown}` has no method `{}`: Kavach's is {k}", name.name)
                    }
                    None => match hint {
                        Some(hint) => format!("`{shown}` has no method `{}`: {hint}", name.name),
                        None => {
                            format!("`{shown}` has no method `{}`", name.name)
                                + &(self.union_method_help(recv, base, &name.name, given))
                                    .unwrap_or_default()
                        }
                    },
                },
            );
        }
        Ty::Error
    }

    /// `d.sort_by(…)` on a dict: a method its list of pairs has (spec 2.2).
    fn pairs_first(&mut self, recv: &Ty, base: &Expr, method: &str) -> Option<String> {
        let Ty::Map(key, value) = recv else {
            return None;
        };
        let pairs = Ty::List(Box::new(Ty::Tuple(vec![
            (**key).clone(),
            (**value).clone(),
        ])));
        self.builtin_method(&pairs, method)?;
        let d = match &base.kind {
            ExprKind::Name(id) => id.name.as_str(),
            _ => "d",
        };
        Some(format!(
            "its list of pairs has: write `{d}.to_list().{method}(…)`, where `p.0` is a pair's key and `p.1` its value (spec 2.2)"
        ))
    }

    /// `bot.run("hi")` on an agent: the handlers it has (spec 8.3).
    fn handlers_hint(&self, recv: &Ty) -> Option<String> {
        let Ty::Adt(def, _) = recv else {
            return None;
        };
        let agent = self
            .res
            .defs
            .get(*def)
            .is_some_and(|d| d.kind == DefKind::Agent);
        let methods = agent.then(|| self.methods.get(def)).flatten()?;
        let mut names: Vec<String> = (methods.keys())
            .filter(|n| !crate::agents::OWN_METHODS.contains(&n.as_str()) && !n.contains('.'))
            .map(|n| format!("`{n}`"))
            .collect();
        names.sort();
        Some(match &names[..] {
            [] => "it has no handler yet: add one, `on name(…)` (spec 8.3)".to_string(),
            [one] => format!("its handler is {one} (spec 8.3)"),
            _ => format!("its handlers are {} (spec 8.3)", names.join(", ")),
        })
    }

    /// `b["numbers"].len()`: a dict read is an optional, `none` when the key
    /// is missing (spec 2.2); say how to read through it. A changing
    /// method works on the entry itself (`method_call`).
    fn dict_read_hint(&mut self, base: &Expr, recv: &Ty, method: &str, n: usize) -> Option<String> {
        let ExprKind::Index { base: dict, index } = &base.kind else {
            return None;
        };
        let Ty::Optional(inner) = recv else {
            return None;
        };
        let is_dict = matches!(
            self.type_at(dict.type_span()).map(|t| self.inf.resolve(&t)),
            Some(Ty::Map(..))
        );
        if !is_dict || self.builtin_method(inner, method).is_none() {
            return None;
        }
        let key = match &index.kind {
            ExprKind::Str(parts) => match &parts[..] {
                [StrPart::Text(t)] => format!("\"{t}\""),
                _ => return None,
            },
            ExprKind::Int(i) => i.to_string(),
            ExprKind::Name(id) => id.name.clone(),
            _ => return None,
        };
        let read = match &dict.kind {
            ExprKind::Name(id) => format!("{}[{key}]", id.name),
            _ => return None,
        };
        let args = if n == 0 { "" } else { "…" };
        Some(format!(
            "reading a dict gives an optional, `none` when the key is missing (spec 2.2): write `{read}?.{method}({args})`, or `({read} ?? default).{method}({args})`"
        ))
    }
}
