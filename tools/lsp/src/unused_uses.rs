// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A `use` that `kavach fix` leaves unused, as `use std.math` after the
//! last `math.mean` it rewrote, is removed too (spec 12.7). Only a `use`
//! of a whole module that the file named before the fixes and names no
//! more: one that was unused already is the person's to remove.

use kavach_ast::visit::{VisitMut, walk_expr, walk_item, walk_pattern, walk_type};
use kavach_ast::*;
use kavach_driver::Compiled;
use std::collections::HashMap;

/// How often the file `path` of `c` names each module it brings in with
/// `use` (`use std.math`, `use orders as o`), by the name it is used by.
pub(crate) fn counts(c: &Compiled, path: &str) -> HashMap<String, usize> {
    module_uses(c, path)
        .into_iter()
        .map(|(name, _, n)| (name, n))
        .collect()
}

/// The `use` lines of the modules the file names `before` the fixes and
/// not in `c` after them: each line's bytes in the file `text`, and what
/// it says.
pub(crate) fn left_unused(
    c: &Compiled,
    path: &str,
    text: &str,
    before: &HashMap<String, usize>,
) -> Vec<(usize, usize, String)> {
    let Some(base) = start_of(c, path) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (name, span, n) in module_uses(c, path) {
        if n > 0 || before.get(&name).is_none_or(|b| *b == 0) {
            continue;
        }
        let (Some(start), Some(end)) = (
            (span.start as usize).checked_sub(base),
            (span.end as usize).checked_sub(base),
        ) else {
            continue;
        };
        // The whole line, with its line break and a comment about it.
        let from = text[..start].rfind('\n').map_or(0, |i| i + 1);
        let mut to = text[end..].find('\n').map_or(text.len(), |i| end + i + 1);
        let after = text[end..to].trim();
        if !text[from..start].trim().is_empty() || !(after.is_empty() || after.starts_with("//")) {
            continue;
        }
        // No blank line left at the start, or two in a row.
        if (from == 0 || text[..from].ends_with("\n\n")) && text[to..].starts_with('\n') {
            to += 1;
        }
        out.push((from, to, text[start..end].trim().to_string()));
    }
    out
}

fn start_of(c: &Compiled, path: &str) -> Option<usize> {
    (c.files.iter())
        .find(|f| crate::navigate::same_file(&f.path, path))
        .map(|f| f.start as usize)
}

/// Each module `use` of the file: the name it is used by, the `use`'s
/// span, and how often the file's other items name it.
fn module_uses(c: &Compiled, path: &str) -> Vec<(String, Span, usize)> {
    let Some(base) = start_of(c, path) else {
        return Vec::new();
    };
    let end = (c.files.iter())
        .map(|f| f.start as usize)
        .filter(|s| *s > base)
        .min()
        .unwrap_or(c.src.len());
    let own = |i: &&Item| (base..end).contains(&(i.span.start as usize));
    let items: Vec<&Item> = c.file.items.iter().filter(own).collect();
    let mut out = Vec::new();
    for item in &items {
        let ItemKind::Use(u) = &item.kind else {
            continue;
        };
        let Some(name) = u.alias.as_ref().or(u.path.segments.last()) else {
            continue;
        };
        if !u.names.is_empty() {
            continue;
        }
        let mut count = Count {
            name: &name.name,
            n: 0,
        };
        for other in &items {
            if !matches!(other.kind, ItemKind::Use(_)) {
                walk_item(&mut count, &mut (*other).clone());
            }
        }
        out.push((name.name.clone(), item.span, count.n));
    }
    out
}

/// How often `name` starts a name in the code: `math.sqrt(x)`, the type
/// `orders.Order`, the pattern `fs.Failed(_, _)`.
struct Count<'a> {
    name: &'a str,
    n: usize,
}

impl Count<'_> {
    fn path(&mut self, path: &Path) {
        if path.segments.len() > 1 && path.segments[0].name == self.name {
            self.n += 1;
        }
    }
}

impl VisitMut for Count<'_> {
    fn expr(&mut self, e: &mut Expr) {
        if let ExprKind::Name(n) = &e.kind
            && n.name == self.name
        {
            self.n += 1;
        }
        walk_expr(self, e);
    }

    fn type_expr(&mut self, t: &mut TypeExpr) {
        if let TypeKind::Named { path, .. } = &t.kind {
            self.path(path);
        }
        walk_type(self, t);
    }

    fn pattern(&mut self, p: &mut Pattern) {
        if let PatternKind::Variant { path, .. } = &p.kind {
            self.path(path);
        }
        walk_pattern(self, p);
    }
}

#[cfg(test)]
mod tests {
    /// `kavach fix` rewrites `math.mean`, then removes `use std.math`,
    /// which nothing names any more; `use std.fs` stays.
    #[test]
    fn a_use_the_fixes_leave_unused_is_removed() {
        let path =
            std::env::temp_dir().join(format!("kavach-unused-use-{}.kav", std::process::id()));
        let body = "fn main() ! Error {\n    const scores = [80.0, 90.0, 100.0]\n    print(math.mean(scores))\n    try fs.write_text(\"scores.txt\", \"3 scores\")\n}\n";
        let src = format!("use std.fs\nuse std.math\n\n{body}");
        std::fs::write(&path, &src).unwrap();
        let done = crate::fixes::fix_file(&path.to_string_lossy()).unwrap().0;
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        let want =
            format!("use std.fs\n\n{body}").replace("math.mean(scores)", "scores.mean(x => x)");
        assert_eq!(text, want, "{done:?}");
        assert_eq!(
            done.last().map(String::as_str),
            Some("Remove `use std.math`, now unused")
        );
    }
}
