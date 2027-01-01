// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a program's own files declare, by full name: `orders.total_paid`,
//! `orders.Order`, `orders.Order.amount` (spec 13.5).

use kavach_ast::{AgentMember, FnDecl, Ident, Item, ItemKind, Span, TypeBody, TypeKind};
use kavach_driver::Compiled;

pub struct Declared {
    /// `fn`, `method`, `on` (an agent's handler), `type`, `interface`,
    /// `capability`, `agent`, `const`, `literal`, `field`, `variant` or
    /// `param`.
    pub kind: &'static str,
    /// Its module, the type it belongs to, and its name.
    pub full: String,
    /// Where its name is written.
    pub name: Span,
    /// The whole declaration, for one that is an item: a function, a
    /// method, a type, an interface, a capability, an agent, a constant.
    pub item: Option<Span>,
    /// The body of a function or a method.
    pub body: Option<Span>,
    /// Whether it is a type, an interface, a capability or an agent whose
    /// parts are in braces: the first `{` after its name starts them.
    pub in_braces: bool,
    /// Where it ends: a field's default or type, a variant's fields.
    pub end: u32,
    /// Whether its name is written in PascalCase (spec 1.5).
    pub(super) is_type: bool,
    /// A field whose name is its key in JSON (spec 2.12).
    pub(super) in_json: bool,
}

impl Declared {
    /// Whether `name` is its full name, or the end of it.
    pub fn is_named(&self, name: &str) -> bool {
        let rest = self.full.strip_suffix(name);
        rest.is_some_and(|r| r.is_empty() || r.ends_with('.'))
    }

    /// Whether it is a parameter.
    pub fn is_param(&self) -> bool {
        self.kind == "param"
    }

    /// A variable, or a parameter of a function without a name.
    pub(super) fn variable(full: String, name: Span) -> Declared {
        Declared {
            kind: "let",
            full,
            name,
            item: None,
            body: None,
            in_braces: false,
            end: name.end,
            is_type: false,
            in_json: false,
        }
    }

    /// Its name alone.
    pub fn simple(&self) -> &str {
        self.full.rsplit('.').next().unwrap_or(&self.full)
    }
}

/// Everything the program's own files declare that another place can name.
pub(super) fn all(c: &Compiled) -> Vec<Declared> {
    let mut out = Vec::new();
    for item in c.own_items() {
        let module = &c.resolution.modules[c.resolution.module_at(item.span.start)].name;
        add(item, module, &mut out);
    }
    // Not the variant `Denied` that the compiler gives a union (spec 8.2).
    let written = |d: &Declared| {
        let text = c.src.get(d.name.start as usize..d.name.end as usize);
        text.is_some_and(|t| !t.is_empty())
    };
    out.retain(written);
    out
}

/// Everything `items`, a file's of module `module`, declare.
pub fn declared_in(items: &[Item], module: &str) -> Vec<Declared> {
    let mut out = Vec::new();
    items.iter().for_each(|item| add(item, module, &mut out));
    out
}

fn add(item: &Item, owner: &str, out: &mut Vec<Declared>) {
    let kind = match &item.kind {
        ItemKind::Fn(f) if f.params.first().is_some_and(|p| p.name.name == "self") => "method",
        ItemKind::Fn(_) => "fn",
        ItemKind::Type(_) => "type",
        ItemKind::Interface(_) => "interface",
        ItemKind::Capability(_) => "capability",
        ItemKind::Agent(_) => "agent",
        ItemKind::Literal(_) => "literal",
        _ => "const",
    };
    let body = match &item.kind {
        ItemKind::Fn(f) => f.body.as_ref().map(|b| b.span),
        _ => None,
    };
    let in_braces = match &item.kind {
        ItemKind::Type(t) => !matches!(t.body, TypeBody::Alias(_)),
        ItemKind::Interface(_) | ItemKind::Capability(_) | ItemKind::Agent(_) => true,
        _ => false,
    };
    let mut put = |name: &Ident, whole: Option<Span>, is_type: bool| {
        out.push(Declared {
            kind,
            full: format!("{owner}.{}", name.name),
            name: name.span,
            item: whole,
            body,
            in_braces,
            end: item.span.end,
            is_type,
            in_json: false,
        });
    };
    let whole = Some(item.span);
    match &item.kind {
        ItemKind::Fn(f) => {
            put(&f.name, whole, false);
            params(f, owner, out);
        }
        ItemKind::Type(t) => {
            put(&t.name, whole, true);
            let owner = format!("{owner}.{}", t.name.name);
            match &t.body {
                TypeBody::Record(r) => {
                    fields(&r.fields, &owner, out);
                    r.methods.iter().for_each(|m| add(m, &owner, out));
                }
                TypeBody::Union(variants) => {
                    for v in variants {
                        let end = v
                            .fields
                            .last()
                            .map_or(v.name.span.end, super::edits::field_end);
                        part("variant", &v.name, &owner, end, out);
                        fields(&v.fields, &format!("{owner}.{}", v.name.name), out);
                    }
                }
                TypeBody::Alias(_) => {}
            }
        }
        ItemKind::Interface(i) => {
            put(&i.name, whole, true);
            let owner = format!("{owner}.{}", i.name.name);
            i.methods.iter().for_each(|m| add(m, &owner, out));
        }
        ItemKind::Capability(k) => {
            put(&k.name, whole, true);
            let owner = format!("{owner}.{}", k.name.name);
            k.methods.iter().for_each(|m| add(m, &owner, out));
        }
        ItemKind::Agent(a) => {
            put(&a.name, whole, true);
            let owner = format!("{owner}.{}", a.name.name);
            for m in &a.members {
                if let AgentMember::On(f) = m {
                    handler(f, &owner, out);
                }
            }
        }
        ItemKind::Extend(e) => {
            if let TypeKind::Named { path, .. } = &e.target.kind {
                let names: Vec<&str> = path.segments.iter().map(|s| s.name.as_str()).collect();
                let owner = format!("{owner}.{}", names.join("."));
                e.methods.iter().for_each(|m| add(m, &owner, out));
            }
        }
        ItemKind::Literal(l) => put(&l.name, whole, false),
        ItemKind::Stmt(s) => {
            if let Some(name) = kavach_resolver::module_const(s) {
                put(name, whole, false);
            }
        }
        ItemKind::Use(_) | ItemKind::Test(_) => {}
    }
}

/// The parameters of `f`, declared in `owner`.
fn params(f: &FnDecl, owner: &str, out: &mut Vec<Declared>) {
    let owner = format!("{owner}.{}", f.name.name);
    for p in f.params.iter().filter(|p| p.name.name != "self") {
        let ty = p.ty.as_ref().map_or(p.name.span.end, |t| t.span.end);
        let end = p.default.as_ref().map_or(ty, |d| d.span.end);
        part("param", &p.name, &owner, end, out);
    }
}

/// `on refund(order: Order) { … }`, as a place in its agent.
fn handler(f: &FnDecl, owner: &str, out: &mut Vec<Declared>) {
    let end = f.body.as_ref().map_or(f.name.span.end, |b| b.span.end);
    out.push(Declared {
        kind: "on",
        full: format!("{owner}.{}", f.name.name),
        name: f.name.span,
        item: Some(Span::new(f.name.span.start as usize, end as usize)),
        body: f.body.as_ref().map(|b| b.span),
        in_braces: false,
        end,
        is_type: false,
        in_json: false,
    });
    params(f, owner, out);
}

fn fields(fields: &[kavach_ast::Field], owner: &str, out: &mut Vec<Declared>) {
    for f in fields {
        part("field", &f.name, owner, super::edits::field_end(f), out);
        if let Some(last) = out.last_mut() {
            // `json camel` writes the name itself, in another style.
            last.in_json = f.json.first().is_none_or(|n| n.span == f.name.span);
        }
    }
}

/// A part of a declaration: a field, a parameter, or a variant.
fn part(kind: &'static str, name: &Ident, owner: &str, end: u32, out: &mut Vec<Declared>) {
    out.push(Declared {
        kind,
        full: format!("{owner}.{}", name.name),
        name: name.span,
        item: None,
        body: None,
        in_braces: false,
        end,
        is_type: kind == "variant",
        in_json: false,
    });
}
