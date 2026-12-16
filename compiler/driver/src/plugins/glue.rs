// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The Kavach code written for one `plugin.load<T>` call (spec 8.10): a
//! type that implements `T` by asking the plugin's process, a function
//! that answers the plugin's capability calls with the game's
//! implementations, and the text the process checks the plugin against.
//! Values cross as JSON, in records and unions written here.

use super::declared;
use crate::project::Source;
use kavach_ast::{CapabilityDecl, FnDecl, Item, ItemKind, Span, TypeBody, TypeExpr, TypeKind};

/// What a call needs: `T`'s methods, the granted capabilities, and every
/// type their signatures name, each with its file's text.
pub(super) struct Decls<'p> {
    interface: String,
    methods: Vec<(&'p FnDecl, &'p str)>,
    caps: Vec<(&'p Item, &'p CapabilityDecl, &'p str)>,
    types: Vec<(&'p Item, &'p str)>,
    uses: Vec<String>,
}

/// Why a generic interface is refused.
pub(super) const GENERIC: &str = "a plugin's interface can't be generic yet (spec 8.10)";

/// The standard library modules a plugin may use (spec 8.10, rule 5).
pub(super) const PURE: &[&str] = &[
    "math",
    "text",
    "collections",
    "json",
    "regex",
    "vec",
    "base64",
    "random",
];

impl<'p> Decls<'p> {
    pub(super) fn find(
        parsed: &'p [Vec<Item>],
        sources: &'p [Source],
        interface: &str,
        caps: &[(String, usize)],
    ) -> Result<Decls<'p>, String> {
        let Some((at, item)) = declared(parsed, interface) else {
            return Err(format!(
                "`{interface}` must be an interface of this program (spec 8.10)"
            ));
        };
        let ItemKind::Interface(i) = &item.kind else {
            return Err(format!("`{interface}` must be an interface (spec 8.10)"));
        };
        if !i.generics.is_empty() {
            return Err(GENERIC.into());
        }
        let mut d = Decls {
            interface: interface.to_string(),
            methods: Vec::new(),
            caps: Vec::new(),
            types: Vec::new(),
            uses: Vec::new(),
        };
        for m in &i.methods {
            if let ItemKind::Fn(f) = &m.kind {
                d.methods.push((f, sources[at].text.as_str()));
            }
        }
        // Rule 1: each method can be refused.
        for (f, src) in &d.methods {
            if let Some(e) = &f.errors
                && !refusable(parsed, e)
            {
                return Err(format!(
                    "`{}`, the error of `{interface}.{}`, must have the variant `Denied(reason: String)`: a plugin's call can always be refused (spec 8.10)",
                    text(e, src),
                    f.name.name
                ));
            }
        }
        for (name, _) in caps {
            match declared(parsed, name) {
                Some((at, item)) if matches!(item.kind, ItemKind::Capability(_)) => {
                    let ItemKind::Capability(c) = &item.kind else {
                        continue;
                    };
                    d.caps.push((item, c, sources[at].text.as_str()));
                }
                _ => {
                    return Err(format!(
                        "`{name}` must be a capability this program declares: only those can be granted to a plugin (spec 8.10)"
                    ));
                }
            }
        }
        let mut names = Vec::new();
        let fns = (d.methods.iter().map(|(f, s)| (*f, *s))).chain(
            d.caps
                .iter()
                .flat_map(|(_, c, s)| fns_of(&c.methods).map(move |f| (f, *s))),
        );
        for (f, _) in fns.collect::<Vec<_>>() {
            if f.params.iter().any(|p| p.is_inout) {
                return Err(format!(
                    "`{}` has an `inout` parameter, which a plugin's calls can't have yet (spec 8.10)",
                    f.name.name
                ));
            }
            let types = f.params.iter().filter_map(|p| p.ty.as_ref());
            for t in types.chain(&f.ret).chain(&f.errors) {
                named(t, &mut names);
            }
        }
        // The types those name, and the types theirs name, in turn.
        let mut k = 0;
        while k < names.len() {
            if let Some((at, item)) = declared(parsed, &names[k])
                && let ItemKind::Type(t) = &item.kind
                && !d.types.iter().any(|(i, _)| std::ptr::eq(*i, item))
            {
                match &t.body {
                    TypeBody::Record(r) => r.fields.iter().for_each(|f| named(&f.ty, &mut names)),
                    TypeBody::Union(vs) => {
                        (vs.iter().flat_map(|v| &v.fields)).for_each(|f| named(&f.ty, &mut names))
                    }
                    TypeBody::Alias(a) => named(a, &mut names),
                }
                d.types.push((item, sources[at].text.as_str()));
            }
            k += 1;
        }
        for items in parsed {
            for item in items {
                if let ItemKind::Use(u) = &item.kind {
                    let path: Vec<&str> = u.path.segments.iter().map(|s| s.name.as_str()).collect();
                    if let ["std", m] = path.as_slice()
                        && PURE.contains(m)
                        && !d.uses.iter().any(|x| x.ends_with(&format!(".{m}")))
                    {
                        d.uses.push(format!("use std.{m}"));
                    }
                }
            }
        }
        Ok(d)
    }
}

/// Whether the error type `e` is a union of the program's with the
/// variant `Denied(reason: String)` (spec 8.10, rule 1).
fn refusable(parsed: &[Vec<Item>], e: &TypeExpr) -> bool {
    let named = |t: &TypeExpr| match &t.kind {
        TypeKind::Named { path, args } if args.is_empty() => {
            path.segments.last().map(|s| s.name.clone())
        }
        _ => None,
    };
    let Some((_, item)) = named(e).and_then(|n| declared(parsed, &n)) else {
        return false;
    };
    let ItemKind::Type(t) = &item.kind else {
        return false;
    };
    let TypeBody::Union(vs) = &t.body else {
        return false;
    };
    vs.iter().any(|v| {
        v.name.name == "Denied"
            && matches!(v.fields.as_slice(), [f] if f.name.name == "reason" && named(&f.ty).as_deref() == Some("String"))
    })
}

fn fns_of(items: &[Item]) -> impl Iterator<Item = &FnDecl> {
    items.iter().filter_map(|m| match &m.kind {
        ItemKind::Fn(f) => Some(f),
        _ => None,
    })
}

/// Every type name `t` holds, first letters capital.
fn named(t: &TypeExpr, out: &mut Vec<String>) {
    match &t.kind {
        TypeKind::Named { path, args } => {
            if let Some(last) = path.segments.last()
                && !out.contains(&last.name)
            {
                out.push(last.name.clone());
            }
            args.iter().for_each(|a| named(a, out));
        }
        TypeKind::List(x) | TypeKind::Optional(x) => named(x, out),
        TypeKind::Map(a, b) => {
            named(a, out);
            named(b, out);
        }
        TypeKind::Tuple(xs) => xs.iter().for_each(|x| named(x, out)),
        TypeKind::AnonRecord(fs) => fs.iter().for_each(|(_, x, _)| named(x, out)),
        _ => {}
    }
}

fn text<'s>(t: &TypeExpr, src: &'s str) -> &'s str {
    t.span.text(src).trim()
}

/// Text as a template literal holds it, on one line.
fn template(s: &str) -> String {
    let mut out = String::from("`");
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '`' => out.push_str("\\`"),
            '{' => out.push_str("\\{"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('`');
    out
}

/// A call's parameters as a record's fields, its arguments by name, and
/// the error type, which must have `Denied` (rule 1). A capability's
/// method with none (`of_cap`) fails with `CapabilityError` (spec 8.2).
fn parts(f: &FnDecl, src: &str, of_cap: bool) -> Result<(String, String, String), String> {
    let params: Vec<_> = f.params.iter().filter(|p| p.name.name != "self").collect();
    let fields = (params.iter())
        .map(|p| {
            format!(
                "    {}: {}\n",
                p.name.name,
                p.ty.as_ref().map_or("", |t| text(t, src))
            )
        })
        .collect::<String>();
    let given = (params.iter())
        .map(|p| format!("{0}: {0}", p.name.name))
        .collect::<Vec<_>>()
        .join(", ");
    let error = match &f.errors {
        Some(e) => text(e, src).to_string(),
        None if of_cap => "CapabilityError".to_string(),
        None => {
            return Err(format!(
                "`{}` must be able to fail with an error that has `Denied(reason: String)`: a plugin's call can always be refused (spec 8.10)",
                f.name.name
            ));
        }
    };
    Ok((fields, given, error))
}

/// The code for call number `n`; `FUNCTION_NAME` is the load function's.
pub(super) fn write(n: usize, d: &Decls<'_>) -> Result<String, String> {
    let mut out = String::new();
    let mut methods = String::new();
    let mut checks = String::new();
    let grants: Vec<&str> = d
        .caps
        .iter()
        .map(|(_, c, _)| c.name.name.as_str())
        .collect();
    let uses = if grants.is_empty() {
        String::new()
    } else {
        format!(" uses {}", grants.join(", "))
    };
    let fn_uses = match grants.len() {
        0 => String::new(),
        1 => uses.clone(),
        _ => format!(" uses ({})", grants.join(", ")),
    };
    for (m, (f, src)) in d.methods.iter().enumerate() {
        let (fields, given, error) = parts(f, src, false)?;
        let value = f.ret.as_ref().map_or("Int", |t| text(t, src));
        let (args, reply) = (
            format!("KvPlugin{n}Args{m}"),
            format!("KvPlugin{n}Reply{m}"),
        );
        out.push_str(&format!("type {args} {{\n{fields}}}\ntype {reply} = Ok(value: {value}) | Err(error: {error}) | Denied(reason: String)\n"));
        let params = (f.params.iter().filter(|p| p.name.name != "self"))
            .map(|p| {
                format!(
                    ", {}: {}",
                    p.name.name,
                    p.ty.as_ref().map_or("", |t| text(t, src))
                )
            })
            .collect::<String>();
        let ret = f
            .ret
            .as_ref()
            .map_or(String::new(), |t| format!(" -> {}", text(t, src)));
        let ok = if f.ret.is_some() { "value" } else { "{}" };
        let name = &f.name.name;
        methods.push_str(&format!(
            "    fn {name}(self{params}){ret} ! {error} {{\n        const text = self.conn.call(\"{name}\", plugin.encode({args}({given})), self.serve)\n        const r = plugin.decode<{reply}>(text) catch e => fail {error}.Denied(reason: `{{e}}`)\n        match r {{\n            {reply}.Ok(value) => {ok},\n            {reply}.Err(error) => fail error,\n            {reply}.Denied(reason) => fail {error}.Denied(reason: reason),\n        }}\n    }}\n"
        ));
        let types = (f.params.iter().filter(|p| p.name.name != "self"))
            .map(|p| p.ty.as_ref().map_or("", |t| text(t, src)))
            .collect::<Vec<_>>()
            .join(", ");
        checks.push_str(&format!(
            "fn kv_check_{name}(){uses} {{\n    const f: fn({types}){ret} ! {error}{fn_uses} = mod_code.{name}\n}}\n"
        ));
    }
    let interface = &d.interface;
    out.push_str(&format!("type KvPlugin{n}: {interface} {{\n    conn: plugin.Conn\n    serve: fn(String, String) -> String\n{methods}}}\n"));
    // The capabilities' calls, answered by the game's implementations.
    let bounds = (grants.iter().enumerate())
        .map(|(c, g)| format!("G{c}: {g}"))
        .collect::<Vec<_>>()
        .join(", ");
    let params = (grants.iter().enumerate())
        .map(|(c, g)| format!("{}: G{c}, ", g.to_lowercase()))
        .collect::<String>();
    let mut serve = String::new();
    for (c, (_, cap, src)) in d.caps.iter().enumerate() {
        for (m, f) in fns_of(&cap.methods).enumerate() {
            let (fields, _, error) = parts(f, src, true)?;
            let value = f.ret.as_ref().map_or("Int", |t| text(t, src));
            let (ask, answer) = (
                format!("KvPlugin{n}Ask{c}M{m}"),
                format!("KvPlugin{n}Answer{c}M{m}"),
            );
            out.push_str(&format!("type {ask} {{\n{fields}}}\ntype {answer} = Ok(value: {value}) | Err(error: {error}) | Denied(reason: String)\n"));
            let given = (f.params.iter().filter(|p| p.name.name != "self"))
                .map(|p| format!("a.{}", p.name.name))
                .collect::<Vec<_>>()
                .join(", ");
            let (cap_name, name, g) = (&cap.name.name, &f.name.name, cap.name.name.to_lowercase());
            let call = format!(
                "{g}.{name}({given}) catch e => return plugin.encode({answer}.Err(error: e))"
            );
            let done = match f.ret {
                Some(_) => format!(
                    "        const v = {call}\n        return plugin.encode({answer}.Ok(value: v))\n"
                ),
                None => {
                    format!("        {call}\n        return plugin.encode({answer}.Ok(value: 0))\n")
                }
            };
            serve.push_str(&format!(
                "    if call == \"{cap_name}.{name}\" {{\n        const a = plugin.decode<{ask}>(args) catch e => return plugin.refuse(`{{e}}`)\n{done}    }}\n"
            ));
        }
    }
    let generic = if bounds.is_empty() {
        String::new()
    } else {
        format!("<{bounds}>")
    };
    let pass = (grants.iter())
        .map(|g| format!("{}, ", g.to_lowercase()))
        .collect::<String>();
    out.push_str(&format!(
        "fn kv_plugin_serve_{n}{generic}({params}call: String, args: String) -> String {{\n{serve}    plugin.refuse(`no capability call {{call}}`)\n}}\n"
    ));
    // The text the plugin is checked with: `host`'s types, and a check
    // that each method of `T` has its function.
    let mut host = d.uses.join("\n");
    host.push('\n');
    let items = (d.types.iter().copied()).chain(d.caps.iter().map(|(i, _, s)| (*i, *s)));
    for (item, src) in items {
        host.push_str(&declaration(item, src));
        host.push('\n');
    }
    out.push_str(&format!(
        "fn FUNCTION_NAME{generic}(name: String, source: String, {params}steps: Int = 1_000_000, memory: Int = 67_108_864) -> {interface} ! plugin.PluginError {{\n    const serve = (call: String, args: String) => kv_plugin_serve_{n}({pass}call, args)\n    const conn = try plugin.open(name, source, {}, {}, steps, memory)\n    KvPlugin{n}(conn: conn, serve: serve)\n}}\n",
        template(&host),
        template(&checks)
    ));
    Ok(out)
}

/// A type's declaration for `host`: a record's fields without defaults,
/// invariants or methods; a union's variants; an alias; a capability's
/// text as written, or its methods up to their `uses` when they have
/// bodies (spec 8.2), which a plugin never runs.
fn declaration(item: &Item, src: &str) -> String {
    if let ItemKind::Capability(c) = &item.kind
        && c.has_bodies()
    {
        let methods = fns_of(&c.methods).zip(&c.methods).filter_map(|(f, m)| {
            // Where the body starts, or the first name after `uses`.
            let body = f.body.as_ref()?.span.start;
            let end = f.uses.first().map_or(body, |u| u.span.start);
            let text = Span { end, ..m.span }.text(src);
            let text = match f.uses.is_empty() {
                true => text,
                false => &text[..text.rfind("uses")?],
            };
            Some(format!("    {}\n", text.trim()))
        });
        let methods: String = methods.collect();
        return format!("pub capability {} {{\n{methods}}}", c.name.name);
    }
    let ItemKind::Type(t) = &item.kind else {
        let written = item.span.text(src).trim();
        return match written.starts_with("pub") {
            true => written.to_string(),
            false => format!("pub {written}"),
        };
    };
    let generics = if t.generics.is_empty() {
        String::new()
    } else {
        let names: Vec<&str> = t.generics.iter().map(|g| g.name.name.as_str()).collect();
        format!("<{}>", names.join(", "))
    };
    let field = |f: &kavach_ast::Field| format!("{}: {}", f.name.name, text(&f.ty, src));
    let name = &t.name.name;
    match &t.body {
        TypeBody::Record(r) => {
            let fields: Vec<String> = r
                .fields
                .iter()
                .map(|f| format!("    pub {}", field(f)))
                .collect();
            format!("pub type {name}{generics} {{\n{}\n}}", fields.join("\n"))
        }
        TypeBody::Union(vs) => {
            let vs: Vec<String> = (vs.iter())
                .map(|v| {
                    let mut s = v.name.name.clone();
                    if !v.fields.is_empty() {
                        let fs: Vec<String> = v.fields.iter().map(field).collect();
                        s.push_str(&format!("({})", fs.join(", ")));
                    }
                    match &v.value {
                        Some(kavach_ast::VariantValue::Int(i)) => s.push_str(&format!(" = {i}")),
                        Some(kavach_ast::VariantValue::Text(x)) => {
                            s.push_str(&format!(" = \"{x}\""))
                        }
                        None => {}
                    }
                    s
                })
                .collect();
            format!("pub type {name}{generics} = {}", vs.join(" | "))
        }
        TypeBody::Alias(a) => format!("pub type {name}{generics} = {}", text(a, src)),
    }
}
