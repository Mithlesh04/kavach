// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A file with syntax errors gets only those (spec 13.6): the later
//! checks would report on code the parser couldn't read.

use kavach_driver::{Options, Severity, compile};

#[test]
fn syntax_errors_come_alone() {
    // A string broken by a raw line break swallows what follows, so the
    // checks after parsing would see a long `main` and a missing function.
    let mut src = String::from("use std.fs\n\nfn main() ! Error {\n");
    src.push_str("    const w = try fs.create_writer(\"export.csv\")\n");
    src.push_str("    try w.write_text(\"id,total\n\")\n");
    for i in 0..90 {
        src.push_str(&format!("    print({i})\n"));
    }
    src.push_str("}\n");
    let c = compile(&src, "main.kav", Options::default());
    let shown: Vec<&str> = c.messages.iter().map(|m| m.text.as_str()).collect();
    assert!(
        c.messages.iter().all(|m| m.severity == Severity::Error),
        "{shown:?}"
    );
    assert!(
        shown
            .iter()
            .any(|t| t.starts_with("text in quotes can't continue")),
        "{shown:?}"
    );
    // The checks' messages: an unknown `create_writer`, or a `main` too
    // many lines long.
    assert!(
        !shown
            .iter()
            .filter(|t| !t.starts_with("text in quotes"))
            .any(|t| t.contains("create_writer") || t.contains("lines")),
        "{shown:?}"
    );
}

/// A block never closed ends at its file's end: the standard library's
/// files after it aren't read as its statements, which hid the error
/// behind one about `Taken`.
#[test]
fn a_block_never_closed_is_the_error_shown() {
    let src = "fn main() {\n    const (_s, r) = Channel<Int>(capacity: 4)\n    select {\n        Taken.Item(n) = r.take() => print(n),\n        after 1.seconds => print(\"late\"),\n}\n";
    let c = compile(src, "main.kav", Options::default());
    let shown: Vec<(&str, usize)> = (c.messages.iter())
        .map(|m| (m.text.as_str(), c.location(m.span.start).1))
        .collect();
    assert_eq!(shown, [("expected `}` to close the block", 6)]);
}
