// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Tags (spec 1.16): where a `<` starts one, the tokens of a tag, the
//! spaces of its text, and the errors of tags left open.

mod common;
use common::{check_all, errors};

#[test]
fn where_a_tag_starts() {
    check_all(&[
        ("x = <hr />", "x = < hr />"),
        ("f(<hr />, <br />)", "f ( < hr /> , < br /> )"),
        ("[<a />]", "[ < a /> ]"),
        ("return <a />", "return < a />"),
        ("x => <a />", "x => < a />"),
        // After a name, a value or a closing bracket: less than, or a type.
        ("a <b", "a < b"),
        ("f(x) <y", "f ( x ) < y"),
        ("Shared<Int>", "Shared < Int >"),
        ("fn f<T>(x: T)", "fn f < T > ( x : T )"),
        ("a < b", "a < b"),
        ("x = < b", "x = < b"),
    ]);
}

#[test]
fn a_tags_tokens() {
    check_all(&[
        (
            r#"<p class="card" wide>Hi</p>"#,
            r#"< p class = "< text:"card" >" wide > tagtext:"Hi" </p>"#,
        ),
        (
            "<roop.main x={1 + 2} />",
            "< roop . main x = { int:1 + int:2 } />",
        ),
        ("<p>Items: {n}</p>", r#"< p > tagtext:"Items: " { n } </p>"#),
        (
            "<ul>{for n in names { <li>{n}</li> }}</ul>",
            "< ul > { for n in names { < li > { n } </li> } } </ul>",
        ),
    ]);
}

#[test]
fn text_keeps_spaces_as_jsx_does() {
    check_all(&[
        (
            "<p>\n    Hello\n    world\n</p>",
            r#"< p > tagtext:"Hello world" </p>"#,
        ),
        (
            "<p>Hello <b>Anna</b> !</p>",
            r#"< p > tagtext:"Hello " < b > tagtext:"Anna" </b> tagtext:" !" </p>"#,
        ),
        (
            "<p>\n    <b>a</b>\n\n    <i>b</i>\n</p>",
            r#"< p > < b > tagtext:"a" </b> < i > tagtext:"b" </i> </p>"#,
        ),
        ("<p>  a  </p>", r#"< p > tagtext:"  a  " </p>"#),
        // Quotes, keywords and `//` inside a line are text.
        (
            r#"<p>it's "for" http://x</p>"#,
            r#"< p > tagtext:"it's \"for\" http://x" </p>"#,
        ),
    ]);
}

#[test]
fn mistakes_in_tags() {
    let open = errors("fn f() -> Node {\n    <div><br></div>\n}");
    assert_eq!(open.len(), 1, "{open:?}");
    assert!(open[0].contains("`<br>` is never closed: write `<br />`"));
    let wrong = errors("x = <p>a</span>");
    assert!(
        wrong[0].contains("`</span>` doesn't close `<p>`, opened on line 1"),
        "{wrong:?}"
    );
    let entity = errors("x = <p>a&nbsp;b</p>");
    assert!(
        entity[0].contains("Kavach reads no HTML entities"),
        "{entity:?}"
    );
    let comment = errors("x = <p>\n    // a note\n</p>");
    assert!(comment[0].contains("`{/* … */}`"), "{comment:?}");
    let brace = errors("x = <p>a } b</p>");
    assert!(brace[0].contains("`{\"}\"}`"), "{brace:?}");
    let fragment = errors("x = <>a</>");
    assert!(fragment[0].contains("Kavach has no `<>`"), "{fragment:?}");
}

#[test]
fn a_tag_left_open_spoils_nothing_after_it() {
    // While someone types: one error, and the declarations after it are
    // read as code.
    let src = "fn a() -> Node {\n    <div>\n        <p>Hi\n}\n\nfn b() {}\n";
    let found = errors(src);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("`<p>` is never closed"), "{found:?}");
    let src = "x = <di\nfn b() {}\n";
    assert_eq!(errors(src).len(), 1, "{:?}", errors(src));
    assert!(
        common::show(src).contains("< di /> ⏎ fn b ( ) { }"),
        "{}",
        common::show(src)
    );
    let src = "x = <p>Hi\nfn b() {}\n";
    assert_eq!(errors(src).len(), 1, "{:?}", errors(src));
    assert!(
        common::show(src).contains("</> ⏎ fn b ( ) { }"),
        "{}",
        common::show(src)
    );
}

/// Every Kavach file written before tags lexes as it did: no `<` in it
/// starts a tag. Only the tests of spec 1.16 have tags.
#[test]
fn files_without_tags_lex_as_before() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    for dir in ["stdlib", "examples", "tests/conformance"] {
        kav_files(&root.join(dir), &mut files);
    }
    assert!(files.len() > 500, "found only {} .kav files", files.len());
    let tagged: Vec<String> = (files.iter())
        .filter_map(|path| {
            let src = std::fs::read_to_string(path).ok()?;
            let tags = (kavach_lexer::lex(&src).tokens.iter())
                .any(|t| t.kind == kavach_lexer::TokenKind::TagOpen);
            (tags && !src.contains("// Spec: 1.16")).then(|| path.display().to_string())
        })
        .collect();
    assert!(tagged.is_empty(), "tags found in: {tagged:?}");
}

fn kav_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            kav_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "kav") {
            out.push(path);
        }
    }
}
