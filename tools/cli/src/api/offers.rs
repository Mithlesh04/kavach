// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a library offers other packages (spec 10.1, 12.5): every
//! `pub(out)` declaration of its files, with the `pub` methods and fields
//! of its types, as they are written. The files are parsed, not checked,
//! so an old version needs none of its dependencies.

use kavach_ast::{
    AgentMember, FnDecl, GenericParam, Item, ItemKind, Param, PatternKind, Span, StmtKind,
    TypeBody, TypeExpr,
};
use kavach_driver::Layout;
use std::collections::BTreeMap;

/// Everything a library offers, by its name: `area`, `shapes.Circle`,
/// `shapes.Circle.scale`.
pub(crate) type Offers = BTreeMap<String, Offer>;

pub(crate) struct Offer {
    /// The file from the project's root, and the line.
    pub at: (String, usize),
    pub what: What,
}

pub(crate) enum What {
    Fn(Sig),
    Record(Record),
    /// Each variant with its fields.
    Union(Vec<(String, String)>),
    /// An alias, a constant's written type, a tag's type: one text.
    Text(&'static str, String),
    /// An interface or a capability: each method, and whether one that
    /// implements it may leave the method out.
    Methods(&'static str, BTreeMap<String, (String, bool)>),
    /// An agent: its `can`, and what it handles.
    Agent(Vec<String>, BTreeMap<String, Sig>),
    /// `pub(out) use`: the name alone; its declaration is compared where
    /// it is.
    Use,
}

pub(crate) struct Record {
    pub generics: String,
    pub implements: Vec<String>,
    pub fields: Vec<FieldOf>,
    pub rules: Vec<String>,
}

pub(crate) struct FieldOf {
    pub name: String,
    pub ty: String,
    /// `pub`, `pub(read)` or nothing.
    pub open: &'static str,
    pub has_default: bool,
}

#[derive(Default)]
pub(crate) struct Sig {
    pub kinds: String,
    pub generics: String,
    /// `self`, `inout self` or nothing.
    pub receiver: &'static str,
    pub params: Vec<ParamOf>,
    pub gives: String,
    pub fails: String,
    pub uses: Vec<String>,
    pub requires: Vec<String>,
    pub deprecated: bool,
}

pub(crate) struct ParamOf {
    pub name: String,
    pub ty: String,
    pub inout: bool,
    pub secret: bool,
    pub has_default: bool,
}

/// What the library with this `layout` offers; an error names a file that
/// can't be read as Kavach.
pub(crate) fn offers(layout: &Layout) -> Result<Offers, String> {
    let mut out = Offers::new();
    let mut files = Vec::new();
    for path in layout.sources() {
        let shown = layout.shown(&path);
        if shown.ends_with(".test.kav") {
            continue;
        }
        let src = std::fs::read_to_string(&path).map_err(|e| format!("can't read {shown}: {e}"))?;
        let parsed = kavach_parser::parse(&src);
        if let Some(e) = parsed.errors.first() {
            return Err(format!("{shown}: {}", e.message));
        }
        // The library's root module has the package's own name.
        let module = match path == layout.lib {
            true => String::new(),
            false => format!("{}.", layout.module_of(&path)),
        };
        files.push((shown, module, src, parsed.file));
    }
    for (shown, module, src, file) in &files {
        let text = Text { src, shown };
        for item in file.items.iter().filter(|i| i.is_out) {
            text.item(item, module, &mut out);
        }
    }
    // A type's methods may be in an `extend` of any file (spec 2.5).
    for (shown, module, src, file) in &files {
        let text = Text { src, shown };
        for item in &file.items {
            let ItemKind::Extend(e) = &item.kind else {
                continue;
            };
            let target = text.ty(&e.target);
            let target = target.split('<').next().unwrap_or(&target);
            let own = format!("{module}{target}");
            let ends = format!(".{target}");
            let named = |k: &&String| **k == own || *k == target || k.ends_with(&ends);
            let place = match out.contains_key(&own) {
                true => Some(own.clone()),
                false => out.keys().find(named).cloned(),
            };
            let Some(place) = place else {
                continue;
            };
            if let Some(Offer {
                what: What::Record(r),
                ..
            }) = out.get_mut(&place)
            {
                r.implements.extend(e.implements.iter().map(|t| text.ty(t)));
            }
            text.methods(&e.methods, &place, &mut out);
        }
    }
    Ok(out)
}

/// One file's text.
struct Text<'a> {
    src: &'a str,
    shown: &'a str,
}

impl Text<'_> {
    /// What is written at `span`, on one line.
    fn of(&self, span: Span) -> String {
        let written = &self.src[span.start as usize..span.end as usize];
        written.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// A type as it is written, without the names of modules.
    fn ty(&self, t: &TypeExpr) -> String {
        without_modules(&self.of(t.span))
    }

    fn at(&self, span: Span) -> (String, usize) {
        let line = self.src[..span.start as usize].matches('\n').count() + 1;
        (self.shown.to_string(), line)
    }

    fn item(&self, item: &Item, module: &str, out: &mut Offers) {
        let (name, what) = match &item.kind {
            ItemKind::Fn(f) => (&f.name, What::Fn(self.sig(f))),
            ItemKind::Type(t) => {
                let place = format!("{module}{}", t.name.name);
                let what = match &t.body {
                    TypeBody::Record(r) => {
                        self.methods(&r.methods, &place, out);
                        What::Record(Record {
                            generics: self.generics(&t.generics),
                            implements: t.implements.iter().map(|i| self.ty(i)).collect(),
                            fields: (r.fields.iter())
                                .map(|f| FieldOf {
                                    name: f.name.name.clone(),
                                    ty: secret(f.is_secret) + &self.ty(&f.ty),
                                    open: match (f.is_read, f.is_pub || r.distinct) {
                                        (true, _) => "pub(read)",
                                        (_, true) => "pub",
                                        _ => "",
                                    },
                                    has_default: f.default.is_some(),
                                })
                                .collect(),
                            rules: r.invariants.iter().map(|e| self.of(e.span)).collect(),
                        })
                    }
                    TypeBody::Union(variants) => What::Union(
                        (variants.iter())
                            .map(|v| {
                                let fields: Vec<String> = (v.fields.iter())
                                    .map(|f| format!("{}: {}", f.name.name, self.ty(&f.ty)))
                                    .collect();
                                let value = v.value.as_ref().map(|v| format!(" = {}", v.shown()));
                                let shown = format!("({})", fields.join(", "));
                                (v.name.name.clone(), shown + &value.unwrap_or_default())
                            })
                            .collect(),
                    ),
                    TypeBody::Alias(of) => What::Text("a name for", self.ty(of)),
                };
                (&t.name, what)
            }
            ItemKind::Interface(i) => (
                &i.name,
                What::Methods("interface", self.asked(&i.methods, false)),
            ),
            ItemKind::Capability(c) => (
                &c.name,
                What::Methods("capability", self.asked(&c.methods, c.has_bodies())),
            ),
            ItemKind::Agent(a) => {
                let mut can = Vec::new();
                let mut on = BTreeMap::new();
                for m in &a.members {
                    match m {
                        AgentMember::Can(paths) => {
                            can.extend(paths.iter().map(|p| self.of(p.span)));
                        }
                        AgentMember::On(f) => {
                            on.insert(f.name.name.clone(), self.sig(f));
                        }
                        _ => {}
                    }
                }
                (&a.name, What::Agent(can, on))
            }
            ItemKind::Literal(l) => (&l.name, What::Text("a tag for", self.ty(&l.ty))),
            ItemKind::Stmt(s) => {
                let StmtKind::Let { pattern, ty, .. } = &s.kind else {
                    return;
                };
                let PatternKind::Binding(name) = &pattern.kind else {
                    return;
                };
                let ty = ty.as_ref().map_or(String::new(), |t| self.ty(t));
                (name, What::Text("of type", ty))
            }
            ItemKind::Use(u) => {
                // `pub(out) use client.{Client, connect}` (spec 10.2).
                let last = u.path.segments.last().into_iter();
                let names = match (&u.alias, u.names.is_empty()) {
                    (Some(a), _) => vec![a],
                    (None, true) => last.collect(),
                    (None, false) => u.names.iter().collect(),
                };
                for n in names {
                    let at = self.at(item.span);
                    let what = What::Use;
                    out.insert(format!("{module}{}", n.name), Offer { at, what });
                }
                return;
            }
            ItemKind::Extend(_) | ItemKind::Test(_) => return,
        };
        let at = self.at(name.span);
        out.insert(format!("{module}{}", name.name), Offer { at, what });
    }

    /// The `pub` methods of the type `place` names.
    fn methods(&self, methods: &[Item], place: &str, out: &mut Offers) {
        for m in methods.iter().filter(|m| m.is_pub) {
            if let ItemKind::Fn(f) = &m.kind {
                let at = self.at(f.name.span);
                let what = What::Fn(self.sig(f));
                out.insert(format!("{place}.{}", f.name.name), Offer { at, what });
            }
        }
    }

    /// An interface's or a capability's methods, each as its whole
    /// signature: any change breaks what implements it.
    fn asked(&self, methods: &[Item], bodies: bool) -> BTreeMap<String, (String, bool)> {
        let mut out = BTreeMap::new();
        for m in methods {
            if let ItemKind::Fn(f) = &m.kind {
                let signature = self.sig(f).shown(&f.name.name);
                out.insert(f.name.name.clone(), (signature, bodies || f.body.is_some()));
            }
        }
        out
    }

    fn generics(&self, generics: &[GenericParam]) -> String {
        let one = |g: &GenericParam| {
            let bounds: Vec<String> = g.bounds.iter().map(|b| self.ty(b)).collect();
            match bounds.is_empty() {
                true => String::new(),
                false => format!(": {}", bounds.join(" + ")),
            }
        };
        // Their names are their function's own: only how many, and their
        // bounds, are the caller's.
        let all: Vec<String> = generics.iter().map(one).collect();
        all.join(", ")
    }

    fn sig(&self, f: &FnDecl) -> Sig {
        let is_self = |p: &&Param| p.name.name == "self" && p.ty.is_none();
        let receiver = match f.params.iter().find(is_self) {
            Some(p) if p.is_inout => "inout self",
            Some(_) => "self",
            None => "",
        };
        let kinds = [
            (f.is_hook, "hook "),
            (f.is_gpu, "gpu "),
            (f.is_unsafe, "unsafe "),
        ];
        let mut requires: Vec<String> = f.requires.iter().map(|e| self.of(e.span)).collect();
        requires.extend((f.where_bounds.iter()).map(|g| {
            let bound = self.generics(std::slice::from_ref(g));
            format!("{}{bound}", g.name.name)
        }));
        Sig {
            kinds: (kinds.iter()).filter(|k| k.0).map(|k| k.1).collect(),
            generics: self.generics(&f.generics),
            receiver,
            params: (f.params.iter())
                .filter(|p| !is_self(p))
                .map(|p| ParamOf {
                    name: p.name.name.clone(),
                    ty: p.ty.as_ref().map_or(String::new(), |t| self.ty(t)),
                    inout: p.is_inout,
                    secret: p.is_secret,
                    has_default: p.default.is_some(),
                })
                .collect(),
            gives: match &f.ret {
                Some(t) => secret(f.ret_secret) + &self.ty(t),
                None => "()".into(),
            },
            fails: f.errors.as_ref().map_or(String::new(), |t| self.ty(t)),
            uses: self.uses(f),
            requires,
            deprecated: f.deprecated.is_some(),
        }
    }

    /// Its capabilities, each with the folder, host or program it is kept
    /// to: `Fs("./data")`.
    fn uses(&self, f: &FnDecl) -> Vec<String> {
        let scope = |cap: &str| match cap {
            "Fs" => f.fs_scope.as_ref().map(|s| format!("(\"{s}\")")),
            "Process" => f.process_scope.as_ref().map(|s| format!("(\"{s}\")")),
            "Net" => f.net_scope.as_ref().map(|n| {
                let port = n.port.map(|p| format!(", port: {p}")).unwrap_or_default();
                let host = n.host.as_deref().unwrap_or("any");
                format!("(host: \"{host}\"{port})")
            }),
            _ => None,
        };
        (f.uses.iter())
            .map(|p| {
                let cap = self.of(p.span);
                let kept = scope(&cap).unwrap_or_default();
                cap + &kept
            })
            .collect()
    }
}

fn secret(is: bool) -> String {
    if is { "secret ".into() } else { String::new() }
}

impl Sig {
    /// The whole signature as one text, for an interface's method.
    fn shown(&self, name: &str) -> String {
        let params: Vec<String> = (self.params.iter())
            .map(|p| {
                let inout = if p.inout { "inout " } else { "" };
                format!("{}{inout}{}: {}", secret(p.secret), p.name, p.ty)
            })
            .collect();
        let part = |word: &str, text: &str| match text.is_empty() {
            true => String::new(),
            false => format!(" {word} {text}"),
        };
        format!(
            "{}fn {name}<{}>({}; {}) -> {}{}{}{}",
            self.kinds,
            self.generics,
            self.receiver,
            params.join(", "),
            self.gives,
            part("!", &self.fails),
            part("uses", &self.uses.join(", ")),
            part("require", &self.requires.join(" and ")),
        )
    }
}

/// `orders.Order` as `Order`: the same type by another `use`.
fn without_modules(ty: &str) -> String {
    let chars: Vec<char> = ty.chars().collect();
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let mut end = i;
        while end < chars.len() && word(chars[end]) {
            end += 1;
        }
        if end == i {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let is_module = chars[i].is_lowercase()
            && chars.get(end) == Some(&'.')
            && chars.get(end + 1).is_some_and(|c| c.is_alphabetic());
        if is_module {
            i = end + 1;
        } else {
            out.extend(&chars[i..end]);
            i = end;
        }
    }
    out
}
