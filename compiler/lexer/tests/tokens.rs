// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Table-driven tests: each case is a piece of source and the tokens it must
//! produce. Spec section numbers are in the comments.

mod common;
use common::{check_all, errors};

#[test]
fn names_and_keywords() {
    // 1.5, 1.6
    check_all(&[
        ("const total = count", "const total = count"),
        ("नाम नमस्ते _x x1", "नाम नमस्ते _x x1"),
        ("result fails fix context", "result fails fix context"),
        ("self none true", "self none true"),
    ]);
}

#[test]
fn numbers() {
    // 1.7
    check_all(&[
        (
            "42 1_000_000 0xff 0b1010",
            "int:42 int:1000000 int:255 int:10",
        ),
        (
            "3.14 1e9 2.5e-3 0.1",
            "float:3.14 float:1e9 float:2.5e-3 float:0.1",
        ),
        ("0..10 1..=9", "int:0 .. int:10 int:1 ..= int:9"),
        ("x.len() 5.method()", "x . len ( ) int:5 . method ( )"),
        ("18446744073709551615", "int:18446744073709551615"),
    ]);
}

#[test]
fn bad_numbers() {
    check_all(&[
        // Meant as a name: reported, then read as one (spec 1.5).
        ("12abc", "12abc"),
        // Reported, then read as `0`, so they cause no second error.
        ("0x", "int:0"),
        ("0b102", "int:0"),
        // Too big for 64 bits, in any base: its place says its type (2.1).
        ("18446744073709551616", "bigint:18446744073709551616"),
        ("0x1_0000000000000000", "bigint:0x1_0000000000000000"),
    ]);
    assert_eq!(errors("0b102"), ["1: invalid digit in binary number"]);
    assert_eq!(
        errors("2nd_place"),
        ["1: a name can't start with a digit (spec 1.5): start it with a letter, as `place_2nd`"]
    );
}

#[test]
fn characters() {
    // 1.7
    check_all(&[
        (
            "'a' 'क' '\\n' '\\'' '\\u{1F600}'",
            "char:'a' char:'क' char:'\\n' char:'\\'' char:'😀'",
        ),
        ("''", r#""< >""#),
        // Text in single quotes: one error, then read as the text.
        ("'ab'", r#""< text:"ab" >""#),
    ]);
}

#[test]
fn strings() {
    // 1.7
    check_all(&[
        ("\"hello\"", "\"< text:\"hello\" >\""),
        ("\"\"", "\"< >\""),
        // Text in quotes is exactly what is written (decision 0131).
        (r#""C:\path\{x} \n""#, r#""< text:"C:\\path\\{x} \\n" >""#),
        // A template reads escapes.
        (
            r#"`say "hi" \` \\ \u{0915}`"#,
            r#""< text:"say \"hi\" ` \\ क" >""#,
        ),
        (r#"`Use \{ and } here`"#, r#""< text:"Use { and } here" >""#),
    ]);
}

#[test]
fn interpolation() {
    // 1.7: only a template fills in `{…}`.
    check_all(&[
        (r#"`Hi {name}!`"#, r#""< text:"Hi " ${ name }$ text:"!" >""#),
        (r#""Hi {name}!""#, r#""< text:"Hi {name}!" >""#),
        ("`{a + b}`", r#""< ${ a + b }$ >""#),
        (
            "`{f(`in {x}`, \"{y}\")}`",
            r#""< ${ f ( "< text:"in " ${ x }$ >" , "< text:"{y}" >" ) }$ >""#,
        ),
        ("`{ {a} }`", r#""< ${ { a } }$ >""#),
    ]);
}

#[test]
fn line_ends_and_tabs() {
    // 1.1: `\r\n` ends a line as `\n` does, and a tab in indentation is a
    // space.
    check_all(&[
        ("a\r\nb\r\n", "a ⏎ b ⏎"),
        ("\tif a {\n\t\tb\n\t}", "if a { b ⏎ }"),
    ]);
    assert!(errors("fn f() {\r\n\tconst x = 1\r\n}\r\n").is_empty());
}

#[test]
fn multi_line_strings() {
    // 1.7: a template whose text starts on the next line spans lines; the
    // line breaks next to the backticks are dropped, then the common
    // indentation.
    check_all(&[
        (
            "`\n    first\n      second\n    `",
            "\"< text:\"first\\n  second\" >\"",
        ),
        ("`\n  a\n\n  b\n  `", "\"< text:\"a\\n\\nb\" >\""),
        // A line of only spaces doesn't count for the indentation.
        ("`\n    a\n \n    b\n    `", "\"< text:\"a\\n\\nb\" >\""),
        (
            "`\n  Hi {name},\n    bye\n  `",
            "\"< text:\"Hi \" ${ name }$ text:\",\\n  bye\" >\"",
        ),
        ("`\n  {x}\n  y\n  `", "\"< ${ x }$ text:\"\\ny\" >\""),
        ("`\n  last`", "\"< text:\"last\" >\""),
        ("`\n`", "\"< >\""),
        (
            "`\n  say \"hi\" \\{ \\` \\\\\n  `",
            "\"< text:\"say \\\"hi\\\" { ` \\\\\" >\"",
        ),
        // Spaces after the opening backtick, and `\r\n`, are not text.
        ("` \r\n  a\r\n  b\r\n  `", "\"< text:\"a\\nb\" >\""),
        // Tabs work as well as spaces, when every line has the same.
        ("`\n\t\ta\n\t\t\tb\n\t\t`", "\"< text:\"a\\n\\tb\" >\""),
        ("`\n\t a\n\t   b\n\t `", "\"< text:\"a\\n  b\" >\""),
    ]);
}

#[test]
fn text_over_lines_is_indented_with_the_same_characters() {
    // 1.7: the common indentation is the same characters on every line
    // that holds text; the line that differs from most gets the error.
    let tab = "this line's indentation uses a tab where the text's other lines use a space: indent every line of text over lines with the same characters, tabs or spaces (spec 1.7)";
    let space = "this line's indentation uses a space where the text's other lines use a tab: indent every line of text over lines with the same characters, tabs or spaces (spec 1.7)";
    assert_eq!(errors("`\n    a\n\tb\n    c\n    `"), [format!("3: {tab}")]);
    assert_eq!(
        errors("`\n\t\ta\n\t    b\n\t\tc\n`"),
        [format!("3: {space}")]
    );
    // Only the common part counts: deeper lines may differ after it.
    assert!(errors("`\n\ta\n\t\tb\n\t    c\n\t`").is_empty());
    // Blank lines, and the closing backtick's line, aren't checked.
    assert!(errors("`\n    a\n\t\n    b\n\t`").is_empty());
}

#[test]
fn triple_quotes_are_an_error_and_lexing_goes_on() {
    // 1.7, decision 0143: one error at the quotes, then the text is read
    // to its closing `"""` and the rest of the file as code.
    let plain = r#"1: Kavach has no `"""`: write the text in backticks, `` `…` ``, and write `\{` for a brace, `` \` `` for a backtick and `\\` for a backslash (spec 1.7)"#;
    assert_eq!(
        errors("const a = \"\"\"\n  x\n  \"\"\"\nconst b = 1"),
        [plain]
    );
    assert_eq!(errors("const a = r\"\"\"\n  x\n  \"\"\""), [plain]);
    // On one line too, with no second error.
    assert_eq!(errors("const a = \"\"\"x\"\"\""), [plain]);
    assert_eq!(
        errors("const q = sql\"\"\"\n  select\n  \"\"\""),
        [
            r#"1: Kavach has no `sql"""`: write the text in backticks, `` sql`…` ``, and write `\{` for a brace, `` \` `` for a backtick and `\\` for a backslash (spec 1.7)"#
        ]
    );
    // The text and the code after it are tokens as before.
    check_all(&[
        (
            "const a = \"\"\"\n  {x}\n  \"\"\"\nconst b = 1",
            "const a = \"< text:\"{x}\" >\" ⏎ const b = int:1",
        ),
        (
            "f(sql\"\"\"\n  a\n  \"\"\", 2)",
            "f ( sql \"< text:\"a\" >\" , int:2 )",
        ),
    ]);
    // Never closed: the error, and the text runs to the end.
    assert_eq!(errors("\"\"\"\n  open").len(), 2);
}

#[test]
fn operators_take_the_longest_match() {
    // 1.8
    check_all(&[
        ("a ..= b .. c", "a ..= b .. c"),
        ("a -> b => c", "a -> b => c"),
        ("a == b != c <= d >= e", "a == b != c <= d >= e"),
        ("a ?? b ?. c", "a ?? b ?. c"),
        (
            "a += 1 -= 2 *= 3 /= 4 %= 5",
            "a += int:1 -= int:2 *= int:3 /= int:4 %= int:5",
        ),
        ("a << b >> c & d | e ^ ~f", "a << b >> c & d | e ^ ~ f"),
        ("x: Int? ! E", "x : Int ? ! E"),
    ]);
}

#[test]
fn comments() {
    // 1.2
    check_all(&[
        ("a // note\nb", "a ⏎ b"),
        ("/// Adds.\nfn add", "doc:\"Adds.\" ⏎ fn add"),
        ("//// not a doc comment\nx", "x"),
        // A byte order mark at a file's start is a space (1.1).
        ("\u{feff}// note\nx", "x"),
    ]);
}

#[test]
fn statements_end_at_line_breaks() {
    // 1.1
    check_all(&[
        (
            "const a = 1\nconst b = 2",
            "const a = int:1 ⏎ const b = int:2",
        ),
        ("a\n\n\nb", "a ⏎ b"),
        ("\n\na", "a"),
        ("const t = 1 +\n  2", "const t = int:1 + int:2"),
        ("f(a,\n  b)", "f ( a , b )"),
        (
            "orders\n  .filter(x)\n  .sum(y)",
            "orders . filter ( x ) . sum ( y )",
        ),
        ("a\n  // comment\n  .b", "a . b"),
        ("a and\nb", "a and b"),
        ("[1,\n 2\n]", "[ int:1 , int:2 ]"),
        ("f(\n  a\n)", "f ( a )"),
    ]);
}

#[test]
fn braces_make_line_breaks_count_again() {
    // 1.1: a lambda body inside a call still has statements.
    check_all(&[
        ("f(x => {\n  a\n  b\n})", "f ( x => { a ⏎ b ⏎ } )"),
        ("if a {\n  b\n}\nc", "if a { b ⏎ } ⏎ c"),
    ]);
}

#[test]
fn types_do_not_continue_lines() {
    // 1.1: `>`, `>>` and `?` close types.
    check_all(&[
        ("const s: Set<String>\nx", "const s : Set < String > ⏎ x"),
        (
            "const m: Map<K, List<V>>\nx",
            "const m : Map < K , List < V >> ⏎ x",
        ),
        ("const a: Int?\nx", "const a : Int ? ⏎ x"),
    ]);
}

#[test]
fn errors_are_reported_and_lexing_continues() {
    check_all(&[
        ("const x = 1;", "const x = int:1 ERR"),
        ("/* old */ x", "x"),
        ("a /* one /* two */ still */ b", "a b"),
        ("a $ b", "a ERR b"),
    ]);
    assert_eq!(
        errors("const x = 1;\n\"open\nx"),
        [
            "1: Kavach has no semicolons: a statement ends at the end of its line",
            "2: text in quotes can't continue on the next line: close it with `\"`, or write text over lines in backticks (spec 1.7)",
        ]
    );
    // An unclosed comment runs to the end: nothing after it is read.
    assert_eq!(
        errors("x\n/* a /* b */\n\"open\nx"),
        ["2: this `/*` comment is never closed with `*/`"]
    );
    assert_eq!(
        errors(r"`bad \q`"),
        [
            r"1: unknown escape `\q`: a template knows `\n`, `\r`, `\t`, `\\`, `` \` ``, `\{` and `\u{1F600}`; write `\\` for a backslash (spec 1.7)"
        ]
    );
    assert_eq!(
        errors(r"'\q'"),
        [
            r"1: unknown escape `\q`: a Char knows `\n`, `\r`, `\t`, `\\`, `` \` ``, `\{`, `\'` and `\u{1F600}`; write `\\` for a backslash (spec 1.7)"
        ]
    );
    assert_eq!(errors(r"'\''"), [] as [&str; 0]);
    assert_eq!(errors(r#""bad \q""#), [] as [&str; 0]);
    assert_eq!(
        errors(r"`\u{110000}`"),
        ["1: U+110000 is not a valid Unicode character"]
    );
    assert_eq!(
        errors("`{x"),
        [
            r"1: this `{` is never closed: write `\{` for a brace in a template, or write the text in quotes (spec 1.7)"
        ]
    );
    assert_eq!(
        errors(r#"r"\d""#),
        ["1: a string in quotes is exactly what is written already: drop the `r` (spec 1.7)"]
    );
    // A tag before a template is a tagged template (spec 10.15).
    assert_eq!(errors(r"sql`a = {x}\n`"), [] as [&str; 0]);
    assert_eq!(errors("`\n  open"), ["2: this text is never closed"]);
    // A template whose text starts on its backtick's line stays there:
    // one error, and when a later backtick ends its line, as in
    // JavaScript, the text is read on to it.
    let on_one_line = "1: a template on one line can't continue on the next: start its text on the line after the backtick to span lines";
    assert_eq!(errors("`a\nb`"), [on_one_line]);
    assert_eq!(errors("f(`a\n  {b}\n  c`)\nx"), [on_one_line]);
    check_all(&[("f(`a\n  b`)\nx", "f ( \"< text:\"a\" text:\"b\" >\" ) ⏎ x")]);
    // A forgotten backtick: the text ends at its line.
    assert_eq!(errors("f(`a)\nf(`b`)"), [on_one_line]);
}

#[test]
fn brackets_are_tracked() {
    assert_eq!(
        errors("f(a))"),
        ["1: unexpected `)`: nothing here to close"]
    );
    assert_eq!(errors("{ f(a }"), ["1: this bracket is never closed"]);
    let divided = errors("{ f(7 // 2)\n}");
    assert!(divided[0].contains("`//` starts a comment"), "{divided:?}");
    assert!(errors("f(a, [b, {c}])").is_empty());
}
