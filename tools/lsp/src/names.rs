// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Names in the wrong style (spec 1.5) renamed with every use: by
//! `kavach fix`, and as the editor's quick fix (`kavach fmt` sets only the
//! layout, 12.7). The resolver links most uses to their declaration;
//! fields and methods are found through the checked type of the value
//! they are read from, and named arguments through the function or type
//! they are passed to.
//!
//! A `pub` name may be used by other files, so it is left for a person to
//! rename. Each rename is kept only if the file gets no new error from it
//! (a new name that is already taken); the others are reported.

use crate::kept::same_names;
use crate::navigate::same_file;
use kavach_ast::visit::{self, VisitMut};
use kavach_ast::{Expr, ExprKind, Item, ItemKind, Span, TypeBody};
use kavach_checker::Ty;
use kavach_driver::{Compiled, Severity};
use kavach_resolver::DefKind;
use std::collections::HashMap;

/// One declaration to rename, and where its name is written: byte
/// offsets in its own file (`renames`) or in the combined source
/// (`places`).
pub(crate) struct Rename {
    pub(crate) old: String,
    pub(crate) new: String,
    pub(crate) at: Vec<usize>,
    /// Where a pattern's one name is the field and the variable that takes
    /// it: `{ amount }` becomes `{ total: amount }`.
    pub(crate) both: Vec<usize>,
}

/// The renames the compile `c` asks for in the file at `path` (its text
/// `src`), and the names left for a person to fix.
pub(crate) fn renames(c: &Compiled, path: &str, src: &str) -> (Vec<Rename>, Vec<String>) {
    let mut left = Vec::new();
    let Some(file) = c.files.iter().find(|f| same_file(&f.path, path)) else {
        return (Vec::new(), left);
    };
    let (base, end) = (file.start, file.start as usize + src.len());
    let here = |at: usize| (at >= base as usize && at < end).then(|| at - base as usize);
    let members = members(c);
    let mut wanted = Vec::new();
    for (span, fixed) in &c.resolution.name_fixes {
        if here(span.start as usize).is_none() {
            continue; // another file's, or the standard library's
        }
        let member = members.get(&span.start);
        if member.map_or(is_pub(&c.file.items, *span), |m| m.is_pub) {
            let old = &c.src[span.start as usize..span.end as usize];
            left.push(format!("`{old}` is `pub`: rename it to `{fixed}` by hand"));
            continue;
        }
        wanted.push((*span, fixed.clone()));
    }
    let mut groups = places(c, &wanted);
    for g in &mut groups {
        g.at = g.at.iter().filter_map(|a| here(*a)).collect();
        g.both = g.both.iter().filter_map(|a| here(*a)).collect();
    }
    (groups, left)
}

/// Every place the declarations whose names are at `wanted` are written,
/// with their new names: byte offsets in the combined source. For `kavach
/// fix`, and the editor's rename.
pub(crate) fn places(c: &Compiled, wanted: &[(Span, String)]) -> Vec<Rename> {
    let members = members(c);
    let params = params(&c.file.items, c);
    let mut groups: Vec<Rename> = Vec::new();
    // Fields and methods by (type, old name); parameters by (function,
    // old name): their group.
    let (mut member_groups, mut param_groups) = (HashMap::new(), HashMap::new());
    for (span, new) in wanted {
        let old = c.src[span.start as usize..span.end as usize].to_string();
        let member = members.get(&span.start);
        let def = c.resolution.defs.iter().position(|d| d.span == Some(*span));
        let mut at = vec![span.start as usize];
        // A method too: `Box.of(1)` names it with no value of its type.
        if let Some(def) = def {
            at.extend(
                (c.resolution.uses.iter())
                    .filter(|(_, d)| **d == def)
                    .map(|(a, _)| *a as usize),
            );
        }
        if let Some(m) = member {
            member_groups.insert((m.owner, old.clone()), groups.len());
        }
        if let Some(f) = params.get(&span.start) {
            param_groups.insert((*f, old.clone()), groups.len());
        }
        groups.push(Rename {
            old,
            new: new.clone(),
            at,
            both: Vec::new(),
        });
    }
    let mut finder = Uses {
        c,
        members: &member_groups,
        params: &param_groups,
        found: Vec::new(),
    };
    visit::walk_file(&mut finder, &mut c.file.clone());
    for (g, at) in finder.found {
        groups[g].at.push(at as usize);
    }
    if !member_groups.is_empty() {
        let mut patterns = crate::pattern_names::Named::new(c, &member_groups);
        visit::walk_file(&mut patterns, &mut c.file.clone());
        for (g, at) in patterns.fields {
            groups[g].at.push(at as usize);
        }
        for (g, at) in patterns.both {
            groups[g].both.push(at as usize);
        }
    }
    groups
}

/// `src`, the text of the file at `path`, with its names fixed, for
/// `kavach fix`; `compile` checks a text of it. Also gives a title for
/// each rename made, and the names left for a person to fix.
pub(crate) fn fix_names(
    src: &str,
    path: &str,
    compile: impl Fn(&str) -> Compiled,
) -> (String, Vec<String>, Vec<String>) {
    let c = compile(src);
    let (groups, mut left) = renames(&c, path, src);
    if groups.is_empty() {
        return (src.to_string(), Vec::new(), left);
    }
    // Keep every rename that adds no error; try them all at once first.
    let errors = |c: &Compiled| {
        let style = |t: &str| t.contains(" use snake_case: ") || t.contains(" use PascalCase: ");
        c.messages
            .iter()
            .filter(|m| m.severity == Severity::Error && !style(&m.text))
            .count()
    };
    let before = errors(&c);
    let fits = |chosen: &[&Rename]| {
        let after = compile(&apply(src, edits(chosen)));
        errors(&after) <= before && same_names(&c, path, edits(chosen), &after)
    };
    let titles = |chosen: &[&Rename]| -> Vec<String> {
        (chosen.iter())
            .map(|g| format!("Rename `{}` to `{}`", g.old, g.new))
            .collect()
    };
    let all: Vec<&Rename> = groups.iter().collect();
    if fits(&all) {
        return (apply(src, edits(&all)), titles(&all), left);
    }
    let mut kept: Vec<&Rename> = Vec::new();
    for g in &groups {
        kept.push(g);
        if !fits(&kept) {
            kept.pop();
            left.push(format!(
                "`{}` can't become `{}`: that name is already in use",
                g.old, g.new
            ));
        }
    }
    (apply(src, edits(&kept)), titles(&kept), left)
}

/// Each place to rename: where, the old name and the new one.
pub(crate) fn edits(chosen: &[&Rename]) -> Vec<(usize, String, String)> {
    chosen
        .iter()
        .flat_map(|g| {
            let both = format!("{}: {}", g.new, g.old);
            (g.at.iter().map(|a| (*a, g.new.clone())))
                .chain(g.both.iter().map(move |a| (*a, both.clone())))
                .map(|(a, new)| (a, g.old.clone(), new))
        })
        .collect()
}

/// The edits applied from the end, so earlier offsets stay right. An edit
/// whose text isn't the old name (twice listed, or a bug) is skipped.
pub(crate) fn apply(src: &str, mut edits: Vec<(usize, String, String)>) -> String {
    edits.sort_by_key(|a| std::cmp::Reverse(a.0));
    edits.dedup_by_key(|e| e.0);
    let mut out = src.to_string();
    for (at, old, new) in edits {
        if out.get(at..at + old.len()) == Some(old.as_str()) {
            out.replace_range(at..at + old.len(), &new);
        }
    }
    out
}

/// A field or method of a record or union.
struct Member {
    /// The record, or the union's variant, it belongs to.
    owner: usize,
    is_pub: bool,
}

/// Every field and method, by where its name is declared.
fn members(c: &Compiled) -> HashMap<u32, Member> {
    let mut out = HashMap::new();
    for item in &c.file.items {
        let ItemKind::Type(t) = &item.kind else {
            continue;
        };
        let Some(owner) = c
            .resolution
            .defs
            .iter()
            .position(|d| d.span == Some(t.name.span))
        else {
            continue;
        };
        let mut add = |span: Span, is_pub: bool| {
            out.insert(span.start, Member { owner, is_pub });
        };
        match &t.body {
            TypeBody::Record(r) => {
                r.fields
                    .iter()
                    .for_each(|f| add(f.name.span, f.is_pub || item.is_pub));
                for m in &r.methods {
                    if let ItemKind::Fn(f) = &m.kind {
                        add(f.name.span, m.is_pub);
                    }
                }
            }
            TypeBody::Alias(_) => {}
            TypeBody::Union(vs) => {
                for v in vs {
                    let owner = (c.resolution.defs.iter())
                        .position(|d| d.span == Some(v.name.span))
                        .unwrap_or(owner);
                    for f in &v.fields {
                        let is_pub = item.is_pub;
                        out.insert(f.name.span.start, Member { owner, is_pub });
                    }
                }
            }
        }
    }
    out
}

/// The function each parameter belongs to, by where its name is declared.
fn params(items: &[Item], c: &Compiled) -> HashMap<u32, usize> {
    let mut out = HashMap::new();
    for item in items {
        let methods: &[Item] = match &item.kind {
            ItemKind::Fn(_) => std::slice::from_ref(item),
            ItemKind::Type(t) => match &t.body {
                TypeBody::Record(r) => &r.methods,
                TypeBody::Union(_) | TypeBody::Alias(_) => &[],
            },
            ItemKind::Interface(i) => &i.methods,
            ItemKind::Capability(k) => &k.methods,
            ItemKind::Extend(e) => &e.methods,
            _ => &[],
        };
        let fns = methods.iter().filter_map(|m| match &m.kind {
            ItemKind::Fn(f) => Some(f),
            _ => None,
        });
        for f in fns {
            let Some(def) = c
                .resolution
                .defs
                .iter()
                .position(|d| d.span == Some(f.name.span))
            else {
                continue;
            };
            for p in &f.params {
                out.insert(p.name.span.start, def);
            }
        }
    }
    out
}

/// Whether the declaration whose name is at `span` is a `pub` item.
fn is_pub(items: &[Item], span: Span) -> bool {
    items.iter().any(|item| {
        let name = match &item.kind {
            ItemKind::Fn(f) => Some(f.name.span),
            ItemKind::Type(t) => Some(t.name.span),
            ItemKind::Interface(i) => Some(i.name.span),
            ItemKind::Capability(c) => Some(c.name.span),
            ItemKind::Agent(a) => Some(a.name.span),
            _ => None,
        };
        item.is_pub && name == Some(span)
    })
}

/// The record or union a value of type `t` is (through `?`).
pub(crate) fn owner(t: Option<&Ty>) -> Option<usize> {
    match t? {
        Ty::Adt(def, _) => Some(*def),
        Ty::Optional(inner) => owner(Some(inner)),
        _ => None,
    }
}

/// Finds reads of renamed fields and methods (`order.totalAmount`,
/// `order.payNow()`), named arguments that build a record or are passed
/// to a function, and `with`: each with its rename group.
struct Uses<'c> {
    c: &'c Compiled,
    members: &'c HashMap<(usize, String), usize>,
    params: &'c HashMap<(usize, String), usize>,
    found: Vec<(usize, u32)>,
}

impl Uses<'_> {
    /// The record or the union variant that calling `callee` builds.
    fn builds(&self, callee: &Expr, made: &Expr) -> Option<usize> {
        let (ExprKind::Name(id) | ExprKind::Field { name: id, .. }) = &callee.kind else {
            return None;
        };
        let def = *self.c.resolution.uses.get(&id.span.start)?;
        match self.c.resolution.defs[def].kind {
            DefKind::Type => owner(self.type_of(made)).or(Some(def)),
            DefKind::Variant { .. } => Some(def),
            _ => None,
        }
    }

    fn type_of(&self, e: &Expr) -> Option<&Ty> {
        self.c.expr_types.get(&e.type_key())
    }

    fn rename(&mut self, owner: Option<usize>, name: &kavach_ast::Ident) {
        let key = owner.map(|o| (o, name.name.clone()));
        if let Some(g) = key.and_then(|k| self.members.get(&k)) {
            self.found.push((*g, name.span.start));
        }
    }

    /// The function `callee` names, if it is one.
    fn function(&self, callee: &Expr) -> Option<usize> {
        let (ExprKind::Name(id) | ExprKind::Field { name: id, .. }) = &callee.kind else {
            return None;
        };
        let def = *self.c.resolution.uses.get(&id.span.start)?;
        (self.c.resolution.defs[def].kind == DefKind::Fn).then_some(def)
    }
}

impl VisitMut for Uses<'_> {
    fn expr(&mut self, e: &mut Expr) {
        match &e.kind {
            ExprKind::Field { base, name, .. } => {
                let owner = owner(self.type_of(base));
                self.rename(owner, name);
            }
            ExprKind::With { base, fields } => {
                let owner = owner(self.type_of(base));
                for (name, _) in fields {
                    self.rename(owner, name);
                }
            }
            ExprKind::Call { callee, args, .. } if self.builds(callee, e).is_some() => {
                // A record or variant built with named arguments.
                let owner = self.builds(callee, e);
                for a in args {
                    if let Some(name) = &a.name {
                        self.rename(owner, name);
                    }
                }
            }
            ExprKind::Call { callee, args, .. } => {
                // Named arguments of a function whose parameter is renamed.
                if let Some(f) = self.function(callee) {
                    for name in args.iter().filter_map(|a| a.name.as_ref()) {
                        if let Some(g) = self.params.get(&(f, name.name.clone())) {
                            self.found.push((*g, name.span.start));
                        }
                    }
                }
            }
            _ => {}
        }
        visit::walk_expr(self, e);
    }
}

#[cfg(test)]
mod tests {
    use kavach_driver::{Options, compile};
    use serde_json::json;

    fn fixed(src: &str) -> (String, Vec<String>, Vec<String>) {
        super::fix_names(src, "t.kav", |t| compile(t, "t.kav", Options::default()))
    }

    /// Names in the wrong style are renamed with every use: variables,
    /// parameters (and named arguments), functions, types, fields and
    /// methods (through the values they are read from).
    #[test]
    fn names_are_fixed_with_their_uses() {
        let src = "type order_status = Open | Closed\n\ntype Order {\n    orderId: Int\n    status: order_status\n\n    fn isOpen(self) -> Bool {\n        self.orderId > 0\n    }\n}\n\nfn makeOrder(orderId: Int) -> Order {\n    Order(orderId: orderId, status: Open)\n}\n\nfn main() {\n    const firstOrder = makeOrder(orderId: 7)\n    const copy = firstOrder with { orderId: 8 }\n    print(`{copy.orderId} {firstOrder.isOpen()}`)\n}\n";
        let want = "type OrderStatus = Open | Closed\n\ntype Order {\n    order_id: Int\n    status: OrderStatus\n\n    fn is_open(self) -> Bool {\n        self.order_id > 0\n    }\n}\n\nfn make_order(order_id: Int) -> Order {\n    Order(order_id: order_id, status: Open)\n}\n\nfn main() {\n    const first_order = make_order(order_id: 7)\n    const copy = first_order with { order_id: 8 }\n    print(`{copy.order_id} {first_order.is_open()}`)\n}\n";
        let (out, done, left) = fixed(src);
        assert_eq!(out, want);
        assert!(
            done.contains(&"Rename `orderId` to `order_id`".to_string()),
            "{done:?}"
        );
        assert!(left.is_empty(), "{left:?}");
    }

    /// A `pub` name, and a rename whose new name is taken, are left as
    /// they are and reported; the other renames still happen.
    #[test]
    fn names_that_cant_change_are_reported() {
        let src = "pub fn sharedName() -> Int {\n    1\n}\n\nfn main() {\n    const my_total = 1\n    const myTotal = 2\n    const otherOne = 3\n    print(my_total + myTotal + otherOne + sharedName())\n}\n";
        let (out, done, left) = fixed(src);
        assert!(out.contains("const other_one = 3") && out.contains("myTotal + other_one"));
        assert!(out.contains("const myTotal = 2") && out.contains("fn sharedName"));
        assert_eq!(done, ["Rename `otherOne` to `other_one`"]);
        assert_eq!(left.len(), 2, "{left:?}");
    }

    /// A new name that an inner lambda already has would change what the
    /// lambda reads, with no error: it is left, and reported.
    #[test]
    fn a_rename_never_changes_what_a_name_means() {
        let src = "fn main() {\n    const userName = \"a\"\n    const f = (user_name: String) => user_name + userName\n    print(f(\"b\"))\n}\n";
        let (out, done, left) = fixed(src);
        assert_eq!(
            (out.as_str(), done.len(), left.len()),
            (src, 0, 1),
            "{left:?}"
        );
        assert!(left[0].contains("that name is already in use"), "{left:?}");
    }

    /// The editor's quick fix for the error renames the declaration and
    /// every use.
    #[test]
    fn a_quick_fix_renames_with_every_use() {
        let uri = "file:///kavach-lsp-test/no-such-folder/main.kav";
        let text = "fn main() {\n    const orderCount = 3\n    print(orderCount + 1)\n}\n";
        let mut server = crate::Server::default();
        server.notification(
            "textDocument/didOpen",
            &json!({"textDocument": {"uri": uri, "text": text}}),
        );
        let range =
            json!({"start": {"line": 1, "character": 10}, "end": {"line": 1, "character": 20}});
        let message = "variables use snake_case: write `order_count`";
        let params = json!({"textDocument": {"uri": uri}, "range": range,
            "context": {"diagnostics": [{"range": range, "message": message}]}});
        let actions = server.code_actions(&params);
        assert_eq!(actions[0]["title"], "Rename `orderCount` to `order_count`");
        let edits = actions[0]["edit"]["changes"][uri].as_array().unwrap();
        let lines: Vec<&serde_json::Value> =
            edits.iter().map(|e| &e["range"]["start"]["line"]).collect();
        assert_eq!(lines, [1, 2], "{edits:?}");
        assert!(edits.iter().all(|e| e["newText"] == "order_count"));
    }
}
