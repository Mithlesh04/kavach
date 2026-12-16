// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The editor's offer to write a range in a function's result (spec 2.1,
//! 13.12, decision 0269): `-> Int`, when every value it returns has one
//! range type, becomes `-> Int<range: 1..=5>`, so callers know the limit.
//! It is an action on the function's first line, never a message: the
//! compiler says nothing of it, and what callers see changes only when
//! the author takes the offer.

use crate::{Server, position};
use kavach_ast::{FnDecl, TypeKind};
use kavach_checker::{Prim, Ty};
use kavach_driver::Compiled;
use serde_json::{Value, json};

/// The range every value `f` returns has, when its result is a plain `Int`.
fn range(c: &Compiled, f: &FnDecl) -> Option<&'static str> {
    let plain = matches!(&f.ret.as_ref()?.kind, TypeKind::Named { path, args }
        if args.is_empty() && path.segments.len() == 1 && path.segments[0].name == "Int");
    if !plain {
        return None;
    }
    let mut found = None;
    for e in kavach_checker::results(f.body.as_ref()?) {
        match c.expr_types.get(&e.type_key())? {
            // `return x`, `panic(…)`: no value here.
            Ty::Never => {}
            Ty::Prim(p @ Prim::Ranged(..)) if found.is_none_or(|q| q == *p) => found = Some(*p),
            _ => return None,
        }
    }
    found.map(|p| p.name())
}

impl Server {
    /// The offer for the function whose first line, from its name to its
    /// result, has the cursor `params` gives.
    pub(crate) fn result_range_action(&self, uri: &str, params: &Value) -> Option<Value> {
        let doc = self.docs.get(uri)?;
        let path = doc.path.as_ref()?;
        let checked = self.checked(path, &doc.text);
        let c = &checked.0;
        let file = (c.files.iter()).find(|f| crate::navigate::same_file(&f.path, path))?;
        let at = file.start + position::offset(&doc.text, &params["range"]["start"]) as u32;
        let (f, ret) = (c.file.items.iter())
            .flat_map(|i| crate::run_lenses::fns_of(c, i))
            .find_map(|(_, f)| {
                let ret = f.ret.as_ref()?.span;
                (f.name.span.start <= at && at <= ret.end).then_some((f, ret))
            })?;
        let name = range(c, f)?;
        let place = |x: u32| position::position(&doc.text, (x - file.start) as usize);
        Some(json!({
            "title": format!("Write `-> {name}`, which every result keeps to"),
            "kind": "refactor.rewrite",
            "edit": {"changes": {uri: [{
                "range": {"start": place(ret.start), "end": place(ret.end)},
                "newText": name,
            }]}},
        }))
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::{URI, open, request, run};
    use serde_json::{Value, json};

    /// What the editor offers with the cursor on the `f` of `fn f`, in
    /// `program`, whose first line declares it; and its messages.
    fn offered(program: &str) -> (Value, Value) {
        let at = json!({"line": 0, "character": 3});
        let (sent, _) = run(&[
            request(1, "initialize", json!({"capabilities": {}})),
            open(program),
            request(
                2,
                "textDocument/codeAction",
                json!({"textDocument": {"uri": URI}, "range": {"start": at, "end": at}, "context": {"diagnostics": []}}),
            ),
        ]);
        let reply = sent.iter().find(|m| m["id"] == 2).unwrap();
        let said = (sent.iter())
            .find(|m| m["method"] == "textDocument/publishDiagnostics")
            .map_or(Value::Null, |m| m["params"]["diagnostics"].clone());
        (reply["result"].clone(), said)
    }

    #[test]
    fn a_result_that_keeps_to_a_range_is_offered_with_no_message() {
        let range = "Int<range: 1..=5>";
        let main = "\nfn main() {\n    print(f(3))\n}\n";
        let src = format!(
            "fn f(s: {range}) -> Int {{\n    if s > 4 {{ return s }}\n    s + 1\n}}\n{main}"
        );
        let (actions, said) = offered(&src);
        assert_eq!(said, json!([]));
        assert_eq!(actions[0]["kind"], "refactor.rewrite");
        assert_eq!(
            actions[0]["title"],
            format!("Write `-> {range}`, which every result keeps to")
        );
        let edit = &actions[0]["edit"]["changes"][URI][0];
        assert_eq!(edit["newText"], range);
        assert_eq!(edit["range"]["start"], json!({"line": 0, "character": 30}));
        assert_eq!(edit["range"]["end"], json!({"line": 0, "character": 33}));
        // One value that may be outside it, two ranges, or a range that is
        // written already: nothing to offer.
        for f in [
            format!("fn f(s: {range}) -> Int {{\n    if s > 4 {{ return 9 }}\n    s\n}}\n"),
            format!(
                "fn f(s: {range}) -> Int {{\n    if s > 4 {{ return Int<range: 0..=9>(s) }}\n    s\n}}\n"
            ),
            format!("fn f(s: {range}) -> {range} {{\n    s\n}}\n"),
            "fn f(s: Int) -> Int {\n    s\n}\n".to_string(),
        ] {
            let (actions, _) = offered(&format!("{f}{main}"));
            assert_eq!(actions, json!([]), "{f}");
        }
    }
}
