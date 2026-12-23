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
    Path, RecordBody, Span, Stmt, StmtKind, TypeBody, TypeDecl, TypeExpr, TypeKind,
};
use kavach_resolver::Diagnostic;

/// A fake of one method: its capability's name, the method's name and
/// the lambda, as written.
type Fake = (Ident, Ident, Expr);

/// Writes the types of every test's fakes of methods; gives the mistakes.
pub(crate) fn write(file: &mut File) -> Vec<Diagnostic> {
    let caps: Vec<CapabilityDecl> = (file.items.iter())
        .filter_map(|item| match &item.kind {
            ItemKind::Capability(c) => Some(c.clone()),
            _ => None,
        })
        .collect();
    let mut errors = Vec::new();
    let mut made = Vec::new();
    let mut tests = 0;
    for (at, item) in file.items.iter_mut().enumerate() {
        let ItemKind::Test(t) = &mut item.kind else {
            continue;
        };
        if !t.with.iter().any(|(c, _)| c.name.contains('.')) {
            continue;
        }
        let with = std::mem::take(&mut t.with);
        let mut kept: Vec<(Ident, Expr)> = Vec::new();
        let mut fakes: Vec<(String, Vec<Fake>)> = Vec::new();
        for (name, value) in with {
            let Some((cap, method)) = name.name.split_once('.') else {
                kept.push((name, value));
                continue;
            };
            let dot = name.span.start + cap.len() as u32;
            let cap_ident = Ident {
                name: cap.to_string(),
                span: Span::new(name.span.start as usize, dot as usize),
            };
            let method_ident = Ident {
                name: method.to_string(),
                span: Span::new(dot as usize + 1, name.span.end as usize),
            };
            match fakes.iter_mut().find(|(c, _)| c == cap) {
                Some((_, list)) => list.push((cap_ident, method_ident, value)),
                None => fakes.push((cap.to_string(), vec![(cap_ident, method_ident, value)])),
            }
        }
        for (cap, list) in fakes {
            let first = &list[0].0;
            if kept.iter().any(|(c, _)| c.name == cap) {
                errors.push(error(first.span, format!("this test gives `{cap}` whole and fakes its methods too: write one or the other (spec 11.8)")));
                continue;
            }
            let Some(decl) = caps.iter().find(|c| c.name.name == cap) else {
                errors.push(error(first.span, format!("`{cap}` is no capability of this program: a test fakes the methods of one it declares (spec 11.8)")));
                continue;
            };
            let name = format!("{METHOD_FAKE}{cap}{tests}");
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
                    kept.push((first.clone(), Expr { kind: call, span }));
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
        tests += 1;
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
    let implements = TypeExpr {
        kind: TypeKind::Named {
            path: Path {
                segments: vec![cap_ident.clone()],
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
