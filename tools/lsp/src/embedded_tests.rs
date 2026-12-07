// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Colours inside tagged literals, by their tag's `language`
//! (`embedded.rs`, spec 10.15).

use crate::tokens::{TYPES, marks};

/// The tags of these tests: SQL under a name that isn't `sql`, SQL with
/// parameters, JSON, CSS, a language the server doesn't know, and none.
const TAGS: &str = "pub type Query {\n    text: String\n    params: [Json] = []\n}\n\npub literal script: Query check check_any language \"sql\"\npub literal sql: Query check check_any param pg_param language \"sql\"\npub literal data: Query check check_any language \"json\"\npub literal style: Query check check_any language \"css\"\npub literal lua: Query check check_any language \"lua\"\npub literal plain: Query check check_any\n\nfn check_any(text: String) -> [LiteralProblem] {\n    []\n}\n\nfn pg_param(n: Int) -> String {\n    `${n}`\n}\n\n";

/// The marks inside literals in `body` (the lines of `main` after the
/// tags), as (line within `body`, the text marked, its type).
fn coloured(body: &str) -> Vec<(u64, String, &'static str)> {
    let text = format!("{TAGS}fn main() {{\n{body}}}\n");
    let c = kavach_driver::compile(&text, "main.kav", Default::default());
    let first = TAGS.lines().count() as u64 + 1;
    let lines: Vec<&str> = text.lines().collect();
    marks(&c, "main.kav", &text)
        .into_iter()
        .filter(|m| m.0 >= first && m.3 >= 5)
        .map(|(line, col, len, ty, _)| {
            let units: Vec<u16> = lines[line as usize].encode_utf16().collect();
            let piece = String::from_utf16(&units[col as usize..(col + len) as usize]).unwrap();
            (line - first, piece, TYPES[ty as usize])
        })
        .collect()
}

fn owned(want: &[(u64, &str, &'static str)]) -> Vec<(u64, String, &'static str)> {
    want.iter()
        .map(|(l, s, t)| (*l, s.to_string(), *t))
        .collect()
}

/// `script"…"` is coloured as SQL because its declaration says
/// `language "sql"`, though the tag isn't called `sql` (the pg packages'
/// ask): keywords in any case, a string with a doubled quote, a number,
/// a comment; a column name stays as the grammar colours it.
#[test]
fn a_tag_is_coloured_by_its_declared_language() {
    let got = coloured(
        "    const v1 = script\"SELECT id, 'it''s' FROM orders WHERE qty > 2.5 -- cheap\"\n",
    );
    let want = [
        (0, "SELECT", "keyword"),
        (0, "'it''s'", "string"),
        (0, "FROM", "keyword"),
        (0, "WHERE", "keyword"),
        (0, "2.5", "number"),
        (0, "-- cheap", "comment"),
    ];
    assert_eq!(got, owned(&want));
}

/// A tag with no `language`, or one the server doesn't know, keeps the
/// grammar's colours.
#[test]
fn no_language_or_an_unknown_one_colours_nothing() {
    let got = coloured("    const v2 = plain\"select 1\"\n    const v3 = lua\"local x = 1\"\n");
    assert_eq!(got, Vec::new());
}

/// A template over lines: a comment over two lines is marked on each,
/// and each `{…}` stays Kavach code, even inside an SQL string.
#[test]
fn a_template_is_coloured_around_its_parameters() {
    let body = "    const owner = \"asha\"\n    const q = sql`\n        select id /* the\n        key */ from orders where owner = {owner} and note like '%{owner}'\n        `\n    print(q.text)\n";
    let want = [
        (2, "select", "keyword"),
        (2, "/* the", "comment"),
        (3, "        key */", "comment"),
        (3, "from", "keyword"),
        (3, "where", "keyword"),
        (3, "and", "keyword"),
        (3, "like", "keyword"),
        (3, "'%", "string"),
        (3, "'", "string"),
    ];
    assert_eq!(coloured(body), owned(&want));
}

/// Columns and lengths count UTF-16 code units, as the protocol does.
#[test]
fn text_after_other_scripts_is_placed_in_utf16() {
    let got = coloured("    const v4 = script\"select 'नमस्ते' from t\"\n");
    let want = [
        (0, "select", "keyword"),
        (0, "'नमस्ते'", "string"),
        (0, "from", "keyword"),
    ];
    assert_eq!(got, owned(&want));
}

/// JSON: a quoted name before `:` is a property; CSS: a name before `:`
/// is one inside `{…}`, or anywhere in a list of declarations, and
/// lengths, colours and `!important` are marked.
#[test]
fn json_and_css_mark_their_names_and_values() {
    let body = "    const v5 = data`\\{\"n\": 1.5, \"ok\": [true, null, \"x\"]}`\n    const v6 = style\"color: red; padding: 4px 50%; border: 1px solid #fff !important\"\n    const v7 = style`a:hover \\{ color: red }`\n";
    let want = [
        (0, "\"n\"", "property"),
        (0, "1.5", "number"),
        (0, "\"ok\"", "property"),
        (0, "true", "keyword"),
        (0, "null", "keyword"),
        (0, "\"x\"", "string"),
        (1, "color", "property"),
        (1, "padding", "property"),
        (1, "4px", "number"),
        (1, "50%", "number"),
        (1, "border", "property"),
        (1, "1px", "number"),
        (1, "#fff", "number"),
        (1, "!important", "keyword"),
        (2, "color", "property"),
    ];
    assert_eq!(coloured(body), owned(&want));
}
