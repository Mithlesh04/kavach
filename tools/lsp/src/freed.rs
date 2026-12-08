// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Where a variable's value is freed, for hover (spec 6.1): after its
//! last use; a `Drop` value at the end of its block, where its `drop`
//! runs. A value its function returns, stores outside its block or gives
//! to `spawn` is not freed there. Read from the function's tree; the
//! lowering's drop points are not part of the language server's compile.

use crate::decl::Index;
use crate::navigate::{file_text, uses_of};
use kavach_ast::visit::{VisitMut, walk_block, walk_expr, walk_stmt};
use kavach_ast::{Block, Expr, ExprKind, ItemKind, Stmt, StmtKind};
use kavach_driver::Compiled;
use kavach_resolver::DefId;

/// Where the value of local `def`, declared at byte `at`, is freed;
/// `drops` says its type implements `Drop`.
pub(crate) fn freed(c: &Compiled, def: DefId, at: u32, drops: bool) -> Option<String> {
    let uses = uses_of(c, def);
    if let Some((moved, how)) = moved_out(c, &uses, at) {
        return Some(format!(
            "{how} at line {}: not freed at the end of its block",
            line(c, moved)
        ));
    }
    if drops {
        let end = scope_end(c, at)?;
        return Some(format!(
            "freed at line {end} (end of the block); its `drop` runs there"
        ));
    }
    let last = uses.last().copied().unwrap_or(at);
    Some(format!("freed after its last use (line {})", line(c, last)))
}

/// The 1-based line of byte `at` in its file.
fn line(c: &Compiled, at: u32) -> usize {
    let (text, from) = file_text(c, at);
    text[..(at - from) as usize].matches('\n').count() + 1
}

/// The first place the function around byte `at` returns a value used at
/// `uses`, stores it outside its block or gives it to `spawn`.
fn moved_out(c: &Compiled, uses: &[u32], at: u32) -> Option<(u32, &'static str)> {
    let index = Index::new(c);
    let (_, item) = (index.fns())
        .filter(|(_, i)| i.span.start <= at && at < i.span.end)
        .min_by_key(|(_, i)| i.span.end - i.span.start)?;
    let ItemKind::Fn(f) = &item.kind else {
        return None;
    };
    let mut body = f.body.clone()?;
    let mut moves = Moves {
        uses,
        found: Vec::new(),
    };
    walk_block(&mut moves, &mut body);
    if f.ret.is_some() && tail(&body, uses) {
        moves
            .found
            .push((body.stmts.last()?.span.start, "returned"));
    }
    moves.found.into_iter().min_by_key(|(at, _)| *at)
}

struct Moves<'a> {
    uses: &'a [u32],
    found: Vec<(u32, &'static str)>,
}

impl VisitMut for Moves<'_> {
    fn expr(&mut self, e: &mut Expr) {
        match &e.kind {
            ExprKind::Return(Some(v)) if out(v, self.uses) => {
                self.found.push((e.span.start, "returned"));
            }
            ExprKind::Spawn(_, task, _)
                if (self.uses.iter()).any(|&u| task.span.start <= u && u < task.span.end) =>
            {
                self.found.push((e.span.start, "given to `spawn`"));
            }
            _ => {}
        }
        walk_expr(self, e);
    }

    fn stmt(&mut self, s: &mut Stmt) {
        if let StmtKind::Assign { target, value, .. } = &s.kind
            && out(value, self.uses)
            && !out(target, self.uses)
        {
            self.found.push((s.span.start, "stored"));
        }
        walk_stmt(self, s);
    }
}

/// Whether block `b` ends with a value used at `uses`.
fn tail(b: &Block, uses: &[u32]) -> bool {
    matches!(b.stmts.last(), Some(Stmt { kind: StmtKind::Expr(e), .. }) if out(e, uses))
}

/// Whether expression `e` gives, as its result or a part of it, the
/// value used at `uses`: the name itself, or inside a list, a tuple, a
/// record or variant it makes, or a branch's result.
fn out(e: &Expr, uses: &[u32]) -> bool {
    match &e.kind {
        ExprKind::Name(n) => uses.contains(&n.span.start),
        ExprKind::List(es) | ExprKind::ListOf(es) | ExprKind::Tuple(es) => any(es, uses),
        ExprKind::ItemsFor { body, .. } => tail(body, uses),
        ExprKind::Map(kv) => any(kv.iter().flat_map(|(k, v)| [k, v]), uses),
        ExprKind::AnonRecord(fs) => any(fs.iter().map(|(_, e)| e), uses),
        ExprKind::With { base, fields } => {
            out(base, uses) || any(fields.iter().map(|(_, e)| e), uses)
        }
        ExprKind::Call { callee, args, .. } => {
            let made = match &callee.kind {
                ExprKind::Name(n) | ExprKind::Field { name: n, .. } => {
                    n.name.starts_with(char::is_uppercase)
                }
                _ => false,
            };
            made && any(args.iter().map(|a| &a.value), uses)
        }
        ExprKind::Try { expr, .. } | ExprKind::On { value: expr, .. } => out(expr, uses),
        ExprKind::Catch { expr, handler, .. } => out(expr, uses) || out(handler, uses),
        ExprKind::If {
            then, otherwise, ..
        }
        | ExprKind::IfLet {
            then, otherwise, ..
        } => tail(then, uses) || otherwise.as_ref().is_some_and(|e| out(e, uses)),
        ExprKind::Match { arms, .. } => arms.iter().any(|a| out(&a.body, uses)),
        ExprKind::Block(b) => tail(b, uses),
        _ => false,
    }
}

/// Whether any of `es` gives the value used at `uses`.
fn any<'e>(es: impl IntoIterator<Item = &'e Expr>, uses: &[u32]) -> bool {
    es.into_iter().any(|e| out(e, uses))
}

/// The line a variable declared at byte `at` goes out of scope: the end
/// of the block holding a `let` or `const`; of the block a `for` or an
/// `if let` opens. Read from the indentation, which `kavach fmt` keeps.
fn scope_end(c: &Compiled, at: u32) -> Option<usize> {
    let (text, from) = file_text(c, at);
    let at = (at - from) as usize;
    let line_start = text[..at].rfind('\n').map_or(0, |i| i + 1);
    let line = text[line_start..].lines().next()?;
    let indent = |l: &str| l.len() - l.trim_start().len();
    let own = indent(line);
    let first = line.trim_start();
    let statement = first.starts_with("let ") || first.starts_with("const ");
    let opens = !statement && line.trim_end().ends_with('{');
    let mut n = text[..line_start].matches('\n').count() + 1;
    for l in text[line_start..].lines().skip(1) {
        n += 1;
        if l.trim().is_empty() {
            continue;
        }
        if indent(l) < own || (opens && indent(l) == own) {
            return Some(n);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    /// A value returned, stored outside its block or given to `spawn` is
    /// not freed at the end of its block; a `Drop` value is; any other
    /// after its last use.
    #[test]
    fn where_a_value_is_freed() {
        let text = "type Order {\n    id: Int\n}\n\ntype Guard: Drop {\n    name: String\n\n    fn drop(self) {\n    }\n}\n\nfn make() -> [String] {\n    let names = [\"a\"]\n    names.push(\"b\")\n    names\n}\n\nfn pick(flag: Bool) -> Order {\n    const order = Order(id: 1)\n    if flag {\n        return order\n    }\n    Order(id: 2)\n}\n\nfn count(xs: [String]) -> Int {\n    xs.len()\n}\n\nfn main() ! Error {\n    let kept = Order(id: 0)\n    if kept.id == 0 {\n        const other = Order(id: 2)\n        kept = other\n    }\n    const list = [\"p\"]\n    const task = spawn count(list)\n    const g = Guard(name: \"g\")\n    const late = [\"x\"]\n    print(late.len())\n    print(make().len() + pick(true).id + kept.id + try task.wait())\n}\n";
        let c = kavach_driver::compile(text, "freed.kav", Default::default());
        let errors: Vec<_> = (c.messages.iter())
            .filter(|d| d.severity == kavach_driver::Severity::Error)
            .map(|d| &d.text)
            .collect();
        assert!(errors.is_empty(), "{errors:?}");
        let hover = |line: u64, character: u64| {
            let at = serde_json::json!({"line": line, "character": character});
            let h = crate::hover::hover(&c, "freed.kav", text, &at);
            h["contents"]["value"].as_str().unwrap_or("").to_string()
        };
        for (line, character, says) in [
            (12, 8, "returned at line 15: not freed"),
            (18, 10, "returned at line 21: not freed"),
            (32, 14, "stored at line 34: not freed"),
            (35, 10, "given to `spawn` at line 37: not freed"),
            (
                37,
                10,
                "freed at line 42 (end of the block); its `drop` runs there",
            ),
            (38, 10, "freed after its last use (line 40)"),
        ] {
            let found = hover(line, character);
            assert!(found.contains(says), "line {line}: {says} in {found}");
        }
    }
}
