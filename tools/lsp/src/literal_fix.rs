// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A tag checker's suggested fix (spec 10.15): the `fix` of a
//! `LiteralProblem`, kept when the program was checked, as an edit. The
//! tag's package knows its language, so the fix is safe: `kavach fix`
//! applies it, and the editor offers it as the preferred quick fix.

use crate::fixes::Edit;
use kavach_driver::Compiled;

/// The fix a tag's checker gave for the problem `message` at byte `at` of
/// the file `text`, which starts at byte `base` of the source, if any.
pub(crate) fn fix(c: &Compiled, base: usize, text: &str, message: &str, at: usize) -> Option<Edit> {
    let found = (c.literal_fixes.get()?.iter())
        .find(|f| f.span.start as usize == base + at && f.message == message)?;
    let from = (found.span.start as usize).checked_sub(base)?;
    let to = (found.span.end as usize).checked_sub(base)?;
    let old = text.get(from..to)?;
    let title = match found.text.is_empty() {
        true => format!("Remove `{old}`"),
        false => format!("Write `{}`", found.text),
    };
    Some(Edit {
        title,
        from,
        to,
        text: found.text.clone(),
        safe: true,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    /// A tag whose checker suggests `select` for each `selct`, and a
    /// fix with a `"` for `delet`.
    const PROGRAM: &str = r##"pub type Query {
    text: String
}

pub literal sql: Query check check_sql

fn check_sql(text: String) -> [LiteralProblem] {
    if text.starts_with("delet") {
        return [LiteralProblem(at: 0, length: 5, message: "no keyword `delet`", fix: `"delete"`)]
    }
    const at = text.index_of("selct") ?? -1
    if at < 0 {
        return []
    }
    [LiteralProblem(at: at, length: 5, message: "no keyword `selct`", fix: "select")]
}

fn main() {
    print(sql"selct id from orders".text)
    print(sql`\tselct id`.text)
    print(sql`sel\u{63}t id`.text)
    print(sql"delet from orders".text)
}
"##;

    /// A literal problem's line, and its fix as (title, the text it
    /// replaces, the text it writes).
    type Found = (usize, Option<(String, String, String)>);

    /// Each literal problem of `PROGRAM`, in line order.
    fn fixes() -> Vec<Found> {
        let (c, _) = crate::diagnostics::check_alone("fix.kav", PROGRAM);
        let mut found: Vec<Found> = (c.messages.iter())
            .filter(|m| m.code == "literal")
            .map(|m| {
                let at = m.span.start as usize;
                let line = PROGRAM[..at].lines().count();
                let edit = crate::fixes::fix(&c, "fix.kav", PROGRAM, &m.text, at);
                let shown = edit.map(|e| (e.title, PROGRAM[e.from..e.to].to_string(), e.text));
                (line, shown)
            })
            .collect();
        found.sort();
        found
    }

    /// The fix replaces the characters the problem marks, in quotes and
    /// in a template; one over an escape, or holding a `"` in quotes,
    /// can't be written as it is, so the problem has none.
    #[test]
    fn a_checkers_fix_is_offered_where_it_can_be_written() {
        let write = |line: usize| {
            let edit: (String, String, String) =
                ("Write `select`".into(), "selct".into(), "select".into());
            (line, Some(edit))
        };
        assert_eq!(fixes(), [write(19), write(20), (21, None), (22, None)]);
    }

    /// `kavach fix` applies each fix that can be written, and leaves the
    /// problems that have none.
    #[test]
    fn kavach_fix_writes_the_checkers_fix() {
        let path = std::env::temp_dir().join(format!("kavach-tag-fix-{}.kav", std::process::id()));
        let path = path.to_string_lossy().into_owned();
        std::fs::write(&path, PROGRAM).unwrap();
        let done = crate::fix_file(&path).unwrap().0;
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(done, ["Write `select`", "Write `select`"]);
        let want = PROGRAM
            .replace("sql\"selct id", "sql\"select id")
            .replace("\\tselct id", "\\tselect id");
        assert_eq!(text, want);
    }

    /// The editor gets the fix as the preferred quick fix of its
    /// diagnostic.
    #[test]
    fn the_editor_offers_the_checkers_fix() {
        let uri = "file:///kavach-lsp-test/no-such-folder/main.kav";
        let mut server = crate::Server::default();
        server.notification(
            "textDocument/didOpen",
            &json!({"textDocument": {"uri": uri, "text": PROGRAM}}),
        );
        let at = PROGRAM.find("selct id from").unwrap();
        let range = json!({
            "start": crate::position::position(PROGRAM, at),
            "end": crate::position::position(PROGRAM, at + 5),
        });
        let message = "sql: no keyword `selct`";
        let params = json!({"textDocument": {"uri": uri}, "range": range,
            "context": {"diagnostics": [{"range": range, "message": message}]}});
        let actions = server.code_actions(&params);
        assert_eq!(actions[0]["title"], "Write `select`");
        assert_eq!(actions[0]["isPreferred"], true);
        let edit = &actions[0]["edit"]["changes"][uri][0];
        assert_eq!(edit["newText"], "select");
        assert_eq!(edit["range"], range);
    }
}
