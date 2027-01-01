// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach test <place>` (spec 13.14): which tests a place has.

use crate::files::{SourceFile, prefer_here};
use crate::places::{Place, What, places};
use kavach_ast::ItemKind;
use kavach_lsp::{Declared, declared_in};

/// The options of `kavach test` that run the tests of `place`: its file,
/// then `--fn` or `--test` for less than all of it.
pub fn tests_of(files: &[SourceFile], place: &str) -> Result<Vec<String>, String> {
    // A module wins: its declaration has a longer name of its own.
    let mut modules: Vec<&SourceFile> = files.iter().filter(|f| f.module == place).collect();
    prefer_here(&mut modules, |f| f.here);
    if let [f] = modules[..] {
        return Ok(vec![f.path.clone()]);
    }
    let found = places(files, place)?;
    let [one] = &found[..] else {
        return Err(format!("`{place}` is {} files: give one", found.len()));
    };
    let mut out = vec![one.path.clone()];
    match &one.what {
        What::File => {}
        What::Lines => out.extend(around(one)?),
        What::Named { full, .. } | What::Clause { full, .. } => {
            let module = files.iter().find(|f| f.path == one.path);
            let module = module.map_or("", |f| f.module.trim_end_matches(".test"));
            let own = full.strip_prefix(module).unwrap_or(full);
            out.extend(["--fn".to_string(), own.trim_start_matches('.').to_string()]);
        }
    }
    Ok(out)
}

/// The `test` block or the function the first line of `place` is in.
fn around(place: &Place) -> Result<[String; 2], String> {
    let (line, _) = place.lines();
    let text = &place.text;
    let line_of = |at: u32| text[..at as usize].matches('\n').count() + 1;
    let holds = |span: kavach_ast::Span| {
        // A declaration's first line, then up to where it ends.
        (line_of(span.start)..=line_of(span.end.saturating_sub(1))).contains(&line)
    };
    let items = kavach_parser::parse(text).file.items;
    for item in items.iter().filter(|i| holds(i.span)) {
        if let ItemKind::Test(t) = &item.kind {
            let name = &text[t.name.span.start as usize..t.name.span.end as usize];
            let name = name.trim_matches(['"', '`']);
            return Ok(["--test".to_string(), name.to_string()]);
        }
    }
    let declared: Vec<Declared> = declared_in(&items, "");
    let found = (declared.iter().rev())
        .find(|d| matches!(d.kind, "fn" | "method") && d.item.is_some_and(holds));
    match found {
        Some(d) => Ok(["--fn".to_string(), d.full.trim_matches('.').to_string()]),
        None => Err(format!("no test or function is at line {line}")),
    }
}
