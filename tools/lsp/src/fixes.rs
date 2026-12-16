// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Quick fixes: code that never runs taken out (spec 4.7, `dead_code.rs`);
//! a call to a deprecated function rewritten (spec 12.6, `deprecated.rs`);
//! what is gone from Kavach written the new way (spec 12.7, `gone.rs`);
//! a tag checker's fix for its literal (spec 10.15, `literal_fix.rs`);
//! and a plain `fn` called from a `gpu fn` marked `gpu` (spec 15.1). A
//! fix changes what its message names and nothing else (spec 12.7).

use crate::{Document, position};
use kavach_ast::ItemKind;
use kavach_driver::{Compiled, Severity};
use serde_json::{Value, json};
use std::collections::HashSet;

/// A fix: its title, and the bytes `from..to` of the file replaced by
/// `text`. A fix that isn't `safe` may be wrong: the editor offers it,
/// `kavach fix` leaves it.
pub(crate) struct Edit {
    pub(crate) title: String,
    pub(crate) from: usize,
    pub(crate) to: usize,
    pub(crate) text: String,
    pub(crate) safe: bool,
}

/// The fix of message `m`, for `kavach check --format json` (spec 13.6):
/// the text it replaces, the text it puts there, and whether it is safe,
/// so `kavach fix` applies it.
pub fn fix_of(c: &Compiled, m: &kavach_driver::Message) -> Option<(String, String, bool)> {
    let i = c.files.iter().rposition(|f| f.start <= m.span.start)?;
    let file = &c.files[i];
    let end = c.files.get(i + 1).map_or(c.src.len(), |f| f.start as usize);
    let text = c.src.get(file.start as usize..end)?;
    let at = (m.span.start - file.start) as usize;
    let e = fix(c, &file.path, text, &m.text, at)?;
    Some((text.get(e.from..e.to)?.to_string(), e.text, e.safe))
}

/// The fix for the message `message` at byte `at` of the file at `path`
/// (its text `text`), if it has one.
pub(crate) fn fix(c: &Compiled, path: &str, text: &str, message: &str, at: usize) -> Option<Edit> {
    let file = c
        .files
        .iter()
        .find(|f| crate::navigate::same_file(&f.path, path))?;
    let base = file.start as usize;
    if let Some(e) = crate::literal_fix::fix(c, base, text, message, at) {
        return Some(e);
    }
    if let Some(e) = crate::mixed_fix::write_type(c, base, message, at) {
        return Some(e);
    }
    if message.contains("` is deprecated: ") {
        return crate::deprecated::rewrite(c, path, (base, text), at);
    }
    if let Some(e) = crate::gone::fix(c, base, text, message, at) {
        return Some(e);
    }
    if let Some(e) = crate::dead_code::remove(c, base, text, message, at) {
        let after = crate::kept::after(path, text, &e);
        return crate::kept::numbers(c, base, &e, &after).then_some(e);
    }
    crate::suggest::suggest(c, base, text, message, at)
}

impl crate::Server {
    /// Quick fixes for the diagnostics the editor shows: a plain `fn` that
    /// fits the GPU's rules, called from a `gpu fn`, becomes one (spec
    /// 15.1); code that never runs is taken out (spec 4.7, `fixes.rs`).
    pub(crate) fn code_actions(&self, params: &Value) -> Value {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let Some(doc) = self.docs.get(uri) else {
            return json!([]);
        };
        let mut actions: Vec<Value> = self.result_range_action(uri, params).into_iter().collect();
        for d in params["context"]["diagnostics"]
            .as_array()
            .into_iter()
            .flatten()
        {
            let message = d["message"].as_str().unwrap_or("");
            if let Some(rename) = self.rename_action(uri, doc, d, message) {
                actions.push(rename);
                continue;
            }
            if let Some(fix) = self.fix_action(uri, doc, d, message) {
                actions.push(fix);
                continue;
            }
            let Some(name) = message
                .split("Mark it `gpu fn ")
                .nth(1)
                .and_then(|rest| rest.split('`').next())
            else {
                continue;
            };
            let Some(at) = self.plain_fn(doc, name) else {
                continue;
            };
            let here = position::position(&doc.text, at);
            actions.push(json!({
                "title": format!("Mark `{name}` as a `gpu fn`"),
                "kind": "quickfix",
                "diagnostics": [d],
                "isPreferred": true,
                "edit": {"changes": {uri: [{"range": {"start": here, "end": here}, "newText": "gpu "}]}},
            }));
        }
        json!(actions)
    }

    /// A name in the wrong style renamed with every use in its file
    /// (spec 1.5, `names.rs`).
    fn rename_action(&self, uri: &str, doc: &Document, d: &Value, message: &str) -> Option<Value> {
        if !message.contains(" use snake_case: ") && !message.contains(" use PascalCase: ") {
            return None;
        }
        let path = doc.path.as_ref()?;
        let at = position::offset(&doc.text, &d["range"]["start"]);
        let checked = self.checked(path, &doc.text);
        let (renames, _) = crate::names::renames(&checked.0, path, &doc.text);
        let mut r = renames.into_iter().find(|r| r.at.first() == Some(&at))?;
        let places = crate::names::edits(&[&r]);
        let fixed = crate::names::apply(&doc.text, places.clone());
        let open = |p: &str| match crate::navigate::same_file(p, path) {
            true => Some(fixed.clone()),
            false => self.open(p).map(|(_, d)| d.text.clone()),
        };
        let after = crate::diagnostics::check(path, &fixed, open, None).0;
        if !crate::kept::same_names(&checked.0, path, places, &after) {
            return None;
        }
        r.at.sort_unstable();
        r.at.dedup();
        let edits: Vec<Value> = (r.at.iter())
            .map(|&a| {
                let (start, end) = (
                    position::position(&doc.text, a),
                    position::position(&doc.text, a + r.old.len()),
                );
                json!({"range": {"start": start, "end": end}, "newText": r.new})
            })
            .collect();
        Some(json!({
            "title": format!("Rename `{}` to `{}`", r.old, r.new),
            "kind": "quickfix",
            "diagnostics": [d],
            "isPreferred": true,
            "edit": {"changes": {uri: edits}},
        }))
    }

    /// Where `fn name` is declared in `doc`, a plain function.
    fn plain_fn(&self, doc: &Document, name: &str) -> Option<usize> {
        let path = doc.path.as_ref()?;
        let checked = self.checked(path, &doc.text);
        let c = &checked.0;
        let file = (c.files.iter()).find(|f| crate::navigate::same_file(&f.path, path))?;
        c.file.items.iter().find_map(|item| match &item.kind {
            ItemKind::Fn(f) if f.name.name == name => {
                let at = (f.name.span.start.checked_sub(file.start)?) as usize;
                let before = doc.text.get(..at)?.trim_end();
                before.strip_suffix("fn").map(str::len)
            }
            _ => None,
        })
    }

    /// The quick fix for a warning with one right answer (`fix`).
    fn fix_action(&self, uri: &str, doc: &Document, d: &Value, message: &str) -> Option<Value> {
        let path = doc.path.as_ref()?;
        let at = position::offset(&doc.text, &d["range"]["start"]);
        let checked = self.checked(path, &doc.text);
        let e = fix(&checked.0, path, &doc.text, message, at)?;
        let range = json!({"start": position::position(&doc.text, e.from), "end": position::position(&doc.text, e.to)});
        Some(json!({
            "title": e.title,
            "kind": "quickfix",
            "diagnostics": [d],
            "isPreferred": e.safe,
            "edit": {"changes": {uri: [{"range": range, "newText": e.text}]}},
        }))
    }
}

/// `kavach fix` (spec 10.4) on the file at `path`: the fixes that have one
/// right answer, applied until none is left, then names in the wrong
/// style renamed (spec 1.5), and the file written back. A fix that would
/// add an error (a replacement not in scope where the call is, a new name
/// already taken) is left out. Gives what it did, one title per fix, and
/// the names left for a person to fix.
pub fn fix_file(path: &str) -> std::io::Result<(Vec<String>, Vec<String>)> {
    // In a project the other files are read from disk; this one is the
    // text fixed so far.
    let compile = |text: &str| {
        crate::diagnostics::check(
            path,
            text,
            |p| crate::navigate::same_file(p, path).then(|| text.to_string()),
            None,
        )
        .0
    };
    let errors = |c: &Compiled| {
        (c.messages.iter())
            .filter(|m| m.severity == Severity::Error)
            .count()
    };
    let mut text = std::fs::read_to_string(path)?;
    let mut c = compile(&text);
    let named_before = crate::unused_uses::counts(&c, path);
    let mut done = Vec::new();
    let mut left_out = HashSet::new();
    // Each fix changes the text, so the next is found in a new compile.
    while done.len() < 1000 {
        let Some(file) = c
            .files
            .iter()
            .find(|f| crate::navigate::same_file(&f.path, path))
        else {
            break;
        };
        let start = file.start;
        let next = c.messages.iter().find_map(|m| {
            let at = (m.span.start.checked_sub(start)?) as usize;
            let key = (m.text.clone(), at);
            if at > text.len() || left_out.contains(&key) {
                return None;
            }
            fix(&c, path, &text, &m.text, at)
                .filter(|e| e.safe)
                .map(|e| (key, e))
        });
        let Some((key, e)) = next else {
            break;
        };
        let mut fixed = text.clone();
        fixed.replace_range(e.from..e.to, &e.text);
        let after = compile(&fixed);
        // Widening must take its overflow away, not put a type mismatch
        // in its place (`widen.rs`): fewer errors, not as many.
        let worse = match e.title.starts_with(crate::widen::TITLE) {
            true => errors(&after) >= errors(&c),
            false => errors(&after) > errors(&c),
        };
        // What is added must take its message away, or it would be added
        // again and again.
        let still = |m: &kavach_driver::Message| {
            m.text == key.0 && m.span.start as usize == start as usize + key.1
        };
        let worse = worse || (e.from == e.to && after.messages.iter().any(still));
        if worse {
            left_out.insert(key);
            continue;
        }
        (text, c) = (fixed, after);
        done.push(e.title);
    }
    // A `use` the fixes left unused goes too, the last line first.
    let unused = crate::unused_uses::left_unused(&c, path, &text, &named_before);
    for (from, to, line) in unused.into_iter().rev() {
        let mut fixed = text.clone();
        fixed.replace_range(from..to, "");
        let after = compile(&fixed);
        if errors(&after) <= errors(&c) {
            (text, c) = (fixed, after);
            done.push(format!("Remove `{line}`, now unused"));
        }
    }
    let (named, renamed, left) = crate::names::fix_names(&text, path, compile);
    done.extend(renamed);
    if !done.is_empty() {
        std::fs::write(path, named)?;
    }
    Ok((done, left))
}

#[cfg(test)]
mod tests {
    use super::fix;

    /// The text after the fix for the warning on the first `marker` in it.
    fn fixed(src: &str, message: &str, marker: &str) -> String {
        let c = kavach_driver::compile(src, "fix.kav", Default::default());
        let at = src.find(marker).expect("the marker");
        let e = fix(&c, "fix.kav", src, message, at).expect("a fix");
        format!("{}{}{}", &src[..e.from], e.text, &src[e.to..])
    }

    #[test]
    fn an_arm_that_never_matches_is_taken_out() {
        let src = "fn name(n: Int) -> String {\n    match n {\n        _ => \"other\",\n        2 => \"two\",\n    }\n}\n\nfn main() {\n    print(name(2))\n}\n";
        let out = fixed(
            src,
            "this arm never matches: the arm above it matches every value first",
            "2 =>",
        );
        assert_eq!(out, src.replace("        2 => \"two\",\n", ""));
    }

    #[test]
    fn an_else_if_that_is_never_true_is_taken_out() {
        let src = "fn grade(s: Int) -> String {\n    if s > 10 {\n        \"good\"\n    } else if s > 50 {\n        \"great\"\n    } else {\n        \"low\"\n    }\n}\n\nfn main() {\n    print(grade(3))\n}\n";
        let out = fixed(
            src,
            "this condition is never true here: `s > 50` means `s > 10`",
            "s > 50",
        );
        assert_eq!(
            out,
            src.replace("else if s > 50 {\n        \"great\"\n    } ", "")
        );
    }

    /// `kavach fix`: every fix in the file, written back; then nothing.
    #[test]
    fn fix_file_applies_each_fix_once() {
        let path = std::env::temp_dir().join(format!("kavach-fix-{}.kav", std::process::id()));
        let path = path.to_string_lossy().into_owned();
        let src = "fn name(n: Int) -> String {\n    match n {\n        1 => \"one\",\n        1 => \"uno\",\n        _ => \"other\",\n        2 => \"two\",\n    }\n}\n\nfn main() {\n    print(name(2))\n}\n";
        std::fs::write(&path, src).unwrap();
        let done = super::fix_file(&path).unwrap().0;
        let again = super::fix_file(&path).unwrap().0;
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(done, ["Remove this arm", "Remove this arm"]);
        assert!(again.is_empty());
        assert_eq!(
            text,
            src.replace("        1 => \"uno\",\n", "")
                .replace("        2 => \"two\",\n", "")
        );
    }

    /// In a project, each fix is found in the text fixed so far, not in
    /// the file on disk: a branch, then an arm, in one file.
    #[test]
    fn fix_file_in_a_project_sees_its_own_fixes() {
        let root = std::env::temp_dir().join(format!("kavach-fix-project-{}", std::process::id()));
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(root.join("kavach.toml"), "[package]\nname = \"fix\"\n").unwrap();
        let main = root.join("src").join("main.kav");
        let src = "fn grade(score: Int) -> String {\n    if score > 50 {\n        \"pass\"\n    } else if score > 80 {\n        \"great\"\n    } else {\n        \"try again\"\n    }\n}\n\nfn medal(place: Int) -> String {\n    match place {\n        1 => \"gold\",\n        _ => \"none\",\n        2 => \"silver\",\n    }\n}\n\nfn main() {\n    print(grade(90))\n    print(medal(2))\n}\n";
        std::fs::write(&main, src).unwrap();
        let done = super::fix_file(&main.to_string_lossy()).unwrap().0;
        let text = std::fs::read_to_string(&main).unwrap();
        std::fs::remove_dir_all(&root).unwrap();
        assert_eq!(done, ["Remove this branch", "Remove this arm"]);
        assert_eq!(
            text,
            src.replace("else if score > 80 {\n        \"great\"\n    } ", "")
                .replace("        2 => \"silver\",\n", "")
        );
    }

    #[test]
    fn a_last_else_if_leaves_no_space_behind() {
        let src = "fn main() {\n    const x = 5\n    if x > 10 {\n        print(1)\n    } else if x > 20 {\n        print(2)\n    }\n}\n";
        let out = fixed(
            src,
            "this condition is never true here: `x > 20` means `x > 10`",
            "x > 20",
        );
        assert_eq!(
            out,
            src.replace(" else if x > 20 {\n        print(2)\n    }", "")
        );
    }
}
