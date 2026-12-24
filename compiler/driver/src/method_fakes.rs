// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A test's fakes of methods, `with Payments.refund = (order_id, amount)
//! => …` (spec 11.8, decision 0317). Before names are resolved, each
//! test's fakes of one capability become a type that implements it,
//! written just before the test, and the test gives that type's value
//! instead: `with Payments = KavachFakePayments0()`. Each lambda is the
//! body of its method, its parameters taking the method's types, so every
//! way of running runs it as any implementation. A method the test
//! doesn't give is left out: a call of it panics (the checker, the
//! interpreter and native code allow that for these types alone).

use kavach_ast::{
    Block, CapabilityDecl, Code, Expr, ExprKind, File, Ident, Item, ItemKind, METHOD_FAKE, Param,
    Path, RecordBody, Span, Stmt, StmtKind, TypeBody, TypeDecl, TypeExpr, TypeKind, UseDecl,
};
use kavach_resolver::{Diagnostic, Module, with_parts};

/// A fake of one method: its capability as written (`Payments` or
/// `pay.Payments`), the method's name and the lambda, as written.
type Fake = (Ident, Ident, Expr);

/// Writes the types of every test's fakes of methods; gives the mistakes.
pub(crate) fn write(file: &mut File, modules: &[Module]) -> Vec<Diagnostic> {
    let caps: Vec<CapabilityDecl> = (file.items.iter())
        .filter_map(|item| match &item.kind {
            ItemKind::Capability(c) => Some(c.clone()),
            _ => None,
        })
        .collect();
    let uses: Vec<(u32, UseDecl)> = (file.items.iter())
        .filter_map(|item| match &item.kind {
            ItemKind::Use(u) => Some((item.span.start, u.clone())),
            _ => None,
        })
        .collect();
    let mut errors = Vec::new();
    let mut made = Vec::new();
    for (at, item) in file.items.iter_mut().enumerate() {
        let ItemKind::Test(t) = &mut item.kind else {
            continue;
        };
        if !t.with.iter().any(|(c, _)| with_parts(c).method.is_some()) {
            continue;
        }
        let here = Place {
            modules,
            uses: &uses,
            module: module_at(modules, item.span.start),
        };
        let with = std::mem::take(&mut t.with);
        let mut kept: Vec<(Ident, Expr)> = Vec::new();
        // By the capability each names: the place of its declaration.
        // Each with where its first fake was written among the others.
        let mut fakes: Vec<(u32, usize, Vec<Fake>)> = Vec::new();
        for (name, value) in with {
            let parts = with_parts(&name);
            let Some(method) = parts.method else {
                kept.push((name, value));
                continue;
            };
            let cap_ident = Ident {
                name: name.name[..(parts.capability.span.end - name.span.start) as usize].into(),
                span: Span::new(name.span.start as usize, parts.capability.span.end as usize),
            };
            let decl = match here.capability(&caps, &parts.module, &parts.capability, &method) {
                Ok(decl) => decl,
                Err(message) => {
                    errors.push(error(cap_ident.span, message));
                    continue;
                }
            };
            let key = decl.name.span.start;
            match fakes.iter_mut().find(|(c, ..)| *c == key) {
                Some((_, _, list)) => list.push((cap_ident, method, value)),
                None => fakes.push((key, kept.len(), vec![(cap_ident, method, value)])),
            }
        }
        let mut placed = 0;
        for (key, at_with, list) in fakes {
            let first = &list[0].0;
            let Some(decl) = caps.iter().find(|c| c.name.span.start == key) else {
                continue;
            };
            let cap = &decl.name.name;
            // The same capability, whole: `Payments` or `pay.Payments`.
            let whole = |c: &Ident| {
                let p = with_parts(c);
                let found = here.capability(&caps, &p.module, &p.capability, &p.capability);
                found.is_ok_and(|d| d.name.span.start == key)
            };
            if kept.iter().any(|(c, _)| whole(c)) {
                errors.push(error(first.span, format!("this test gives `{cap}` whole and fakes its methods too: write one or the other (spec 11.8)")));
                continue;
            }
            let name = format!("{METHOD_FAKE}{cap}{}", made.len());
            match fake_type(decl, &name, &list, &mut errors) {
                Some(ty) => {
                    let callee = Ident {
                        name: name.clone(),
                        span: list[0].1.span,
                    };
                    let call = ExprKind::Call {
                        callee: Box::new(Expr {
                            kind: ExprKind::Name(callee),
                            span: list[0].1.span,
                        }),
                        generics: Vec::new(),
                        args: Vec::new(),
                    };
                    let span = Span::new(first.span.start as usize, list[0].1.span.end as usize);
                    kept.insert(at_with + placed, (first.clone(), Expr { kind: call, span }));
                    placed += 1;
                    let item = Item {
                        kind: ItemKind::Type(ty),
                        docs: Vec::new(),
                        is_pub: false,
                        is_out: false,
                        span: item.span,
                    };
                    made.push((at, item));
                }
                None => continue,
            }
        }
        t.with = kept;
    }
    // Each type just before its test, so it is in the test's module.
    for (at, item) in made.into_iter().rev() {
        file.items.insert(at, item);
    }
    errors
}

/// The type named `name` that implements `cap` with the lambdas in `list`.
fn fake_type(
    cap: &CapabilityDecl,
    name: &str,
    list: &[Fake],
    errors: &mut Vec<Diagnostic>,
) -> Option<TypeDecl> {
    let mut methods = Vec::new();
    for (k, (_, method, value)) in list.iter().enumerate() {
        let shown = format!("{}.{}", cap.name.name, method.name);
        if list[..k].iter().any(|(_, m, _)| m.name == method.name) {
            errors.push(error(
                method.span,
                format!("`{shown}` is faked twice in this test"),
            ));
            return None;
        }
        let found = cap.methods.iter().find_map(|m| match &m.kind {
            ItemKind::Fn(f) if f.name.name == method.name => Some((m, f)),
            _ => None,
        });
        let Some((item, f)) = found else {
            errors.push(error(
                method.span,
                format!("`{}` has no method `{}`", cap.name.name, method.name),
            ));
            return None;
        };
        let ExprKind::Lambda { params, body } = &value.kind else {
            errors.push(error(
                value.span,
                format!(
                    "a fake of `{shown}` is a lambda with its parameters, `({}) => …` (spec 11.8)",
                    names(f)
                ),
            ));
            return None;
        };
        if params.len() != f.params.len() {
            errors.push(error(
                value.span,
                format!(
                    "`{shown}` takes {} parameters, so its fake takes them too: `({}) => …`",
                    f.params.len(),
                    names(f)
                ),
            ));
            return None;
        }
        let mut made = f.clone();
        made.name = method.clone();
        made.requires.clear();
        made.ensures.clear();
        made.examples.clear();
        // `self` has no definition of its own (the resolver skips it).
        made.params = vec![Param {
            name: Ident {
                name: "self".into(),
                span: method.span,
            },
            ty: None,
            default: None,
            is_secret: false,
            is_inout: false,
        }];
        for (lp, p) in params.iter().zip(&f.params) {
            made.params.push(Param {
                name: lp.name.clone(),
                ty: lp.ty.clone().or_else(|| p.ty.clone()),
                default: None,
                is_secret: p.is_secret,
                is_inout: p.is_inout,
            });
        }
        made.body = Some(match &body.kind {
            ExprKind::Block(b) => b.clone(),
            _ => Block {
                stmts: vec![Stmt {
                    kind: StmtKind::Expr((**body).clone()),
                    span: body.span,
                }],
                span: body.span,
            },
        });
        methods.push(Item {
            kind: ItemKind::Fn(made),
            docs: Vec::new(),
            is_pub: item.is_pub,
            is_out: false,
            span: value.span,
        });
    }
    let (cap_ident, method, _) = &list[0];
    // As written: `pay.Payments` implements the capability of `pay`.
    let parts = with_parts(cap_ident);
    let mut segments = parts.module;
    segments.push(parts.capability);
    let implements = TypeExpr {
        kind: TypeKind::Named {
            path: Path {
                segments,
                span: cap_ident.span,
            },
            args: Vec::new(),
        },
        span: cap_ident.span,
    };
    // Its name's place: the `.` before the first method, where nothing
    // else begins.
    let dot = method.span.start - 1;
    Some(TypeDecl {
        name: Ident {
            name: name.to_string(),
            span: Span::new(dot as usize, dot as usize + 1),
        },
        generics: Vec::new(),
        implements: vec![implements],
        body: TypeBody::Record(RecordBody {
            fields: Vec::new(),
            methods,
            invariants: Vec::new(),
            distinct: false,
            c_union: false,
            json_camel: false,
        }),
    })
}

/// Where a test is: the program's modules and `use`s, and the test's
/// module, by its place in `modules`.
struct Place<'p> {
    modules: &'p [Module],
    uses: &'p [(u32, UseDecl)],
    module: Option<usize>,
}

/// The module that holds the code at `at`.
fn module_at(modules: &[Module], at: u32) -> Option<usize> {
    modules.iter().position(|m| m.start <= at && at < m.end)
}

impl Place<'_> {
    /// The capability a test's fake names, `Payments` or `pay.Payments`
    /// (spec 11.8): through its module, that module's; without one, the
    /// test's module's own, or the one it brings in, or the only one.
    fn capability<'c>(
        &self,
        caps: &'c [CapabilityDecl],
        module: &[Ident],
        name: &Ident,
        method: &Ident,
    ) -> Result<&'c CapabilityDecl, String> {
        let named: Vec<&CapabilityDecl> =
            caps.iter().filter(|c| c.name.name == name.name).collect();
        let in_module = |c: &&CapabilityDecl, m: &str| {
            module_at(self.modules, c.name.span.start).is_some_and(|i| self.modules[i].name == m)
        };
        let cap = &name.name;
        match module {
            [] => {}
            [one] => {
                let m = self.module_named(&one.name);
                return (named.iter().find(|c| in_module(c, &m)).copied()).ok_or_else(|| {
                    format!(
                        "module `{}` declares no capability `{cap}` (spec 11.8)",
                        one.name
                    )
                });
            }
            [.., last] => {
                let shown = path_text(module);
                let last = &last.name;
                return Err(format!(
                    "`{shown}` is no module's name here: name a capability through the name a `use` gives its module, `with {last}.{cap}.{} = …` (spec 11.8)",
                    method.name
                ));
            }
        }
        let own = self.module.map(|i| self.modules[i].name.as_str());
        if let Some(c) = (named.iter()).find(|c| own.is_some_and(|m| in_module(c, m))) {
            return Ok(c);
        }
        if let Some(c) =
            (self.brought(cap).iter()).find_map(|m| named.iter().find(|c| in_module(c, m)))
        {
            return Ok(c);
        }
        match named.as_slice() {
            [one] => Ok(one),
            [] => Err(format!(
                "`{cap}` is no capability of this program: a test fakes the methods of one it declares (spec 11.8)"
            )),
            many => {
                let names: Vec<&str> = (many.iter())
                    .filter_map(|c| module_at(self.modules, c.name.span.start))
                    .map(|i| self.modules[i].name.as_str())
                    .collect();
                let first = names
                    .first()
                    .map_or("", |m| m.rsplit('.').next().unwrap_or(m));
                let listed: Vec<String> = names.iter().map(|m| format!("`{m}`")).collect();
                Err(format!(
                    "`{cap}` is declared in {}: name it through its module, `with {first}.{cap}.{} = …` (spec 11.8)",
                    listed.join(" and "),
                    method.name
                ))
            }
        }
    }

    /// The module the test's module calls `name`: `use billing.invoice`
    /// is `invoice`, `use orders as o` is `o`; else the module of that name.
    fn module_named(&self, name: &str) -> String {
        let found = self.here().find_map(|u| {
            let last = u.path.segments.last()?;
            let called = u.alias.as_ref().unwrap_or(last);
            (u.names.is_empty() && called.name == name).then(|| path_text(&u.path.segments))
        });
        found.unwrap_or_else(|| name.to_string())
    }

    /// The modules the test's module brings `name` in from, by a `use`.
    fn brought(&self, name: &str) -> Vec<String> {
        let mut from = Vec::new();
        for u in self.here() {
            let segs = &u.path.segments;
            if u.names.iter().any(|n| n.name == name) {
                from.push(path_text(segs));
            } else if u.names.is_empty()
                && u.alias.is_none()
                && segs.last().is_some_and(|l| l.name == name)
            {
                from.push(path_text(&segs[..segs.len() - 1]));
            }
        }
        from
    }

    /// The `use`s of the test's module.
    fn here(&self) -> impl Iterator<Item = &UseDecl> {
        let module = self.module;
        (self.uses.iter())
            .filter(move |(at, _)| module.is_some() && module_at(self.modules, *at) == module)
            .map(|(_, u)| u)
    }
}

/// `billing.invoice`.
fn path_text(segments: &[Ident]) -> String {
    (segments.iter().map(|s| s.name.as_str()))
        .collect::<Vec<_>>()
        .join(".")
}

/// The parameters of `f`, as a fake's lambda names them.
fn names(f: &kavach_ast::FnDecl) -> String {
    let names: Vec<&str> = f.params.iter().map(|p| p.name.name.as_str()).collect();
    names.join(", ")
}

fn error(span: Span, message: String) -> Diagnostic {
    Diagnostic {
        code: Code::Arguments,
        message,
        span,
    }
}
