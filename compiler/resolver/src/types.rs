// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Written types: each name in a type linked to its definition, through
//! its module for `orders.Order` (spec 10.2).

use crate::DefKind;
use crate::resolver::Resolver;
use kavach_ast::*;

impl Resolver {
    /// A type declaration, or a test's fake of methods (decision 0317).
    pub(crate) fn type_or_fake(&mut self, t: &TypeDecl) {
        let outer = std::mem::replace(&mut self.in_fake, is_method_fake(&t.name.name));
        let fields = match &t.body {
            TypeBody::Record(r) => r.fields.iter().map(|f| f.name.name.clone()).collect(),
            _ => Vec::new(),
        };
        let around = std::mem::replace(&mut self.own_fields, fields);
        self.type_decl(t);
        self.own_fields = around;
        self.in_fake = outer;
    }

    /// The capability of a test's `with`: `Payments`, also in
    /// `Payments.refund`, a fake of one method (decision 0317), or named
    /// through its module, `pay.Payments` (spec 11.8).
    pub(crate) fn with_capability(&mut self, with: &Ident) {
        let parts = crate::naming::with_parts(with);
        if parts.module.is_empty() {
            return self.use_type(&parts.capability);
        }
        let end = parts.capability.span.end as usize;
        let mut segments = parts.module;
        segments.push(parts.capability);
        let span = Span::new(with.span.start as usize, end);
        self.path_type(&Path { segments, span });
    }

    /// A capability in `uses` or `can`: `Payments`, `Fs.read`, or one
    /// named through its module, `pay.Payments` (spec 8.1, 10.2).
    pub(crate) fn cap_use(&mut self, path: &Path) {
        if let [first, second, ..] = path.segments.as_slice()
            && (self.lookup(&first.name)).is_some_and(|d| self.res.module_defs.contains_key(&d))
        {
            let segments = vec![first.clone(), second.clone()];
            let span = Span::new(first.span.start as usize, second.span.end as usize);
            return self.path_type(&Path { segments, span });
        }
        self.use_type(&path.segments[0]);
    }

    /// Whether `span` is a type a test's fake copied from a capability of
    /// another module: it was resolved there, where it is written, and its
    /// names may not be names in the test's module.
    pub(crate) fn copied(&self, span: Span) -> bool {
        self.in_fake && self.res.module_at(span.start) != self.modules.current
    }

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
        if self.copied(t.span) {
            return;
        }
        match &t.kind {
            // `Omit<User, password>`, when the program has no `Omit`.
            TypeKind::Named { path, args }
                if path.segments.len() == 1 && self.lookup(&path.segments[0].name).is_none() =>
            {
                if let Some(message) = typescript_type(&path.segments[0].name, args) {
                    self.error(t.span, Code::NotKavach, message);
                    return;
                }
                let name = &path.segments[0].name;
                let own = |n: &str| self.lookup(n).is_some();
                if let Some(help) = other_type(name, args, &own) {
                    let message = format!("`{}` is not a Kavach type: {help}", show(t));
                    self.error(t.span, Code::NotKavach, message);
                    return;
                }
                self.use_type(&path.segments[0]);
                args.iter().for_each(|a| self.type_expr(a));
            }
            TypeKind::Named { path, args } => {
                match path.segments.as_slice() {
                    [one] => self.use_type(one),
                    _ => self.path_type(path),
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
            // `string | null` (spec 2.7).
            TypeKind::Union(items)
                if let Some(kavach) = other_union(items, &|n| self.lookup(n).is_some()) =>
            {
                let message = format!(
                    "a type that may have no value ends in `?`: write `{kavach}` (spec 2.7)"
                );
                self.error(t.span, Code::NotKavach, message);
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
                    self.cap_use(path);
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
