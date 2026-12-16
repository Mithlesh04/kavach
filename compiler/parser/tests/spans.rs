// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The checked types are kept by each expression's place, so no two
//! expressions may share one: the limits of the one noted first would be
//! lost (`Expr::type_span`). Looked for in every Kavach file of the repo.

use kavach_ast::visit::{VisitMut, walk_expr, walk_file};
use kavach_ast::{Expr, ExprKind};
use std::collections::HashMap;
use std::path::Path;

#[derive(Default)]
struct Places {
    seen: HashMap<(u32, u32), String>,
    twice: Vec<String>,
}

impl VisitMut for Places {
    fn expr(&mut self, e: &mut Expr) {
        let shown: String = format!("{:?}", e.kind).chars().take(60).collect();
        // `user?.name` makes a block that gives `none`: both are that `none`.
        let none = matches!(e.kind, ExprKind::None);
        if let Some(other) = self.seen.insert(e.type_key(), shown.clone())
            && !(none && other.starts_with("Block"))
        {
            self.twice
                .push(format!("{:?}: {other} and {shown}", e.span));
        }
        walk_expr(self, e);
    }
}

fn files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("a folder").flatten() {
        let path = entry.path();
        if path.is_dir() {
            files(&path, out);
        } else if path.extension().is_some_and(|e| e == "kav") {
            out.push(path);
        }
    }
}

#[test]
fn no_two_expressions_share_a_place() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut all = Vec::new();
    for dir in ["stdlib", "tests/conformance", "examples"] {
        files(&root.join(dir), &mut all);
    }
    assert!(all.len() > 1000);
    let mut wrong = Vec::new();
    for path in all {
        let src = std::fs::read_to_string(&path).expect("read");
        let mut file = kavach_parser::parse(&src).file;
        let mut places = Places::default();
        walk_file(&mut places, &mut file);
        wrong.extend((places.twice.iter()).map(|t| format!("{}: {t}", path.display())));
    }
    assert!(
        wrong.is_empty(),
        "{}:\n{}",
        wrong.len(),
        wrong[..wrong.len().min(40)].join("\n")
    );
}
