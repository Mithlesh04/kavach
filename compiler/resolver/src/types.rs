// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Written types: each name in a type linked to its definition, through
//! its module for `orders.Order` (spec 10.2).

use crate::DefKind;
use crate::resolver::Resolver;
use kavach_ast::*;

impl Resolver {
    /// `u.without(password)`, `u.only(id, name)` and `c.has(nick)` (spec 2.24): the
    /// arguments are field names, so a name that isn't a value here is no
    /// error. A type's own `without` method may take values, so a name
    /// that is one is still linked. `false` for other calls.
    pub(crate) fn field_name_args(&mut self, callee: &Expr, args: &[Arg]) -> bool {
        let ExprKind::Field { name, .. } = &callee.kind else {
            return false;
        };
        let names =
            (args.iter()).all(|a| a.name.is_none() && matches!(a.value.kind, ExprKind::Name(_)));
        if !matches!(name.name.as_str(), "without" | "only" | "has") || args.is_empty() || !names {
            return false;
        }
        for a in args {
            if let ExprKind::Name(id) = &a.value.kind
                && self.lookup(&id.name).is_some()
            {
                self.use_value(id);
            }
        }
        true
    }

    /// A call's type arguments. `x < y > (z)` is read as the call
    /// `x<y>(z)` (spec 1.8), so when `y` names a value the error says how
    /// to write the comparison.
    pub(crate) fn call_type_args(&mut self, callee: &Expr, generics: &[TypeExpr], args: &[Arg]) {
        if let [t] = generics
            && let TypeKind::Named { path, args: inner } = &t.kind
            && let [y] = path.segments.as_slice()
            && inner.is_empty()
            && let [arg] = args
            && arg.name.is_none()
            && let Some(id) = self.lookup(&y.name)
            && matches!(
                self.res.defs[id].kind,
                DefKind::Fn | DefKind::Local { .. } | DefKind::Param | DefKind::Field
            )
            && !self.names_a_function(callee)
        {
            self.res.uses.insert(y.span.start, id);
            let (x, z) = match (plain(callee), plain(&arg.value)) {
                (Some(x), Some(z)) => (x, z),
                _ => ("x".to_string(), "z".to_string()),
            };
            let name = &y.name;
            let y = match x == "x" {
                true => "y",
                false => name.as_str(),
            };
            let message = format!(
                "`{name}` is a value, not a type: `<` after a name and `>` before `(` make a call with a type argument, not two comparisons (spec 1.8)
help: to compare, write `{x} < {y} > {z}` or `{x} < {y} and {y} > {z}`"
            );
            return self.error(t.span, Code::Operators, message);
        }
        generics.iter().for_each(|t| self.type_expr(t));
    }

    /// Whether `callee` is a name that is surely called, a function or a
    /// type: `pick<b>(a)` then means a type argument, not comparisons.
    fn names_a_function(&self, callee: &Expr) -> bool {
        let ExprKind::Name(id) = &callee.kind else {
            return false;
        };
        let kind = self.lookup(&id.name).map(|d| self.res.defs[d].kind);
        !matches!(
            kind,
            None | Some(DefKind::Local { .. } | DefKind::Param | DefKind::Field)
        )
    }

    pub(crate) fn type_expr(&mut self, t: &TypeExpr) {
        match &t.kind {
            // `Omit<User, password>`, when the program has no `Omit`.
            TypeKind::Named { path, args }
                if path.segments.len() == 1 && self.lookup(&path.segments[0].name).is_none() =>
            {
                if let Some(message) = typescript_type(&path.segments[0].name, args) {
                    self.error(t.span, Code::NotKavach, message);
                    return;
                }
                self.use_type(&path.segments[0]);
                args.iter().for_each(|a| self.type_expr(a));
            }
            TypeKind::Named { path, args } => {
                // `orders.Order`: a type in another module (spec 10.2).
                let module = match path.segments.as_slice() {
                    [first, _, ..] => self
                        .lookup(&first.name)
                        .and_then(|d| self.res.module_defs.get(&d).copied()),
                    _ => None,
                };
                match module {
                    Some(m) => {
                        let first = &path.segments[0];
                        if let Some(d) = self.lookup(&first.name) {
                            self.res.uses.insert(first.span.start, d);
                        }
                        let last = &path.segments[path.segments.len() - 1];
                        // A built-in type named through its standard
                        // module, `regex.Regex`: the module's file
                        // doesn't declare it, the language does.
                        if self.member(m, last).is_none()
                            && let Some(d) = self.lookup(&last.name)
                            && self.res.defs[d].kind == DefKind::Builtin
                        {
                            self.res.uses.insert(last.span.start, d);
                        }
                    }
                    None => {
                        self.use_type(&path.segments[0]);
                        // `regex.Regex`: a module the runtime provides
                        // whole, with no file of its own.
                        if let [_, .., last] = path.segments.as_slice()
                            && let Some(d) = self.lookup(&last.name)
                            && self.res.defs[d].kind == DefKind::Builtin
                        {
                            self.res.uses.insert(last.span.start, d);
                        }
                    }
                }
                args.iter().for_each(|a| self.type_expr(a));
            }
            TypeKind::List(inner) | TypeKind::Optional(inner) | TypeKind::Partial(inner) => {
                self.type_expr(inner)
            }
            // The names after `without` and `only` are fields, variants or
            // an inline union's member types (spec 2.24): a name that is a
            // type here is linked, for the checker to compare.
            TypeKind::Made { base, names, .. } => {
                self.type_expr(base);
                for n in names {
                    let kind = self.lookup(&n.name).map(|d| self.res.defs[d].kind);
                    let upper = n.name.starts_with(|c: char| c.is_ascii_uppercase());
                    if upper
                        && matches!(
                            kind,
                            Some(DefKind::Type | DefKind::Builtin | DefKind::Import)
                        )
                    {
                        self.use_type(n);
                    }
                }
            }
            TypeKind::Map(k, v) => {
                self.type_expr(k);
                self.type_expr(v);
            }
            TypeKind::Tuple(items) | TypeKind::Union(items) => {
                items.iter().for_each(|x| self.type_expr(x))
            }
            TypeKind::AnonRecord(fields) => fields.iter().for_each(|(_, x, _)| self.type_expr(x)),
            TypeKind::Fn {
                params,
                ret,
                errors,
                uses,
            } => {
                params.iter().for_each(|x| self.type_expr(x));
                for r in ret.iter().chain(errors) {
                    self.type_expr(r);
                }
                for path in uses.iter().flatten() {
                    self.use_type(&path.segments[0]);
                }
            }
            // `len: n`: a literal, a constant or a number parameter (2.9).
            TypeKind::Num { value, .. } => self.expr(value),
            TypeKind::WithNums(base, nums) => {
                self.type_expr(base);
                nums.iter().for_each(|x| self.type_expr(x));
            }
            TypeKind::Error | TypeKind::None => {}
        }
    }
}

/// The message for TypeScript's utility type `name` written with `args`,
/// which Kavach writes with words (spec 2.24); `None` for other names.
fn typescript_type(name: &str, args: &[TypeExpr]) -> Option<String> {
    let shown: Vec<String> = args.iter().map(show).collect();
    let (base, rest) = shown.split_first()?;
    let rest = rest.join(", ");
    let kavach = match name {
        "Omit" | "Exclude" => format!("{base} without {rest}"),
        "Pick" | "Extract" => format!("{base} only {rest}"),
        "Partial" => format!("partial {base}"),
        _ => return None,
    };
    Some(format!(
        "`{name}` is TypeScript's, not a Kavach type (spec 2.24)
help: write `{kavach}`"
    ))
}

/// A written type, plainly, for the help line above.
fn show(t: &TypeExpr) -> String {
    match &t.kind {
        TypeKind::Named { path, args } => {
            let name: Vec<&str> = path.segments.iter().map(|s| s.name.as_str()).collect();
            match args.is_empty() {
                true => name.join("."),
                false => {
                    let args: Vec<String> = args.iter().map(show).collect();
                    format!("{}<{}>", name.join("."), args.join(", "))
                }
            }
        }
        // `Exclude<Item, A | B>` names two members.
        TypeKind::Union(ms) => ms.iter().map(show).collect::<Vec<_>>().join(", "),
        TypeKind::List(x) => format!("[{}]", show(x)),
        TypeKind::Optional(x) => format!("{}?", show(x)),
        _ => "…".to_string(),
    }
}

/// A name, a field of one or a whole number, as written, for the help line
/// of `call_type_args`.
fn plain(e: &Expr) -> Option<String> {
    match &e.kind {
        ExprKind::Name(id) => Some(id.name.clone()),
        ExprKind::Int(n) => Some(n.to_string()),
        ExprKind::Field {
            base,
            name,
            optional: false,
        } => Some(format!("{}.{}", plain(base)?, name.name)),
        _ => None,
    }
}
