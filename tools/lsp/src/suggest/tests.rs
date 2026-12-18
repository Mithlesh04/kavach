// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Tests of the fixes messages offer (`suggest.rs`).

/// `src` after the fix for its first message, and whether that fix
/// is safe.
fn fixed(src: &str) -> (String, bool) {
    let c = kavach_driver::compile(src, "fix.kav", Default::default());
    let m = c.messages.first().expect("a message");
    // The program's own file, not a standard library module it uses.
    let file = c
        .files
        .iter()
        .find(|f| f.path == "fix.kav")
        .expect("fix.kav");
    let at = (m.span.start - file.start) as usize;
    let e = crate::fixes::fix(&c, "fix.kav", src, &m.text, at).expect("a fix");
    (
        format!("{}{}{}", &src[..e.from], e.text, &src[e.to..]),
        e.safe,
    )
}

#[test]
fn each_suggestion_is_made() {
    let cases = [
        (
            "fn main() {\n    let x = 3\n    if x = 4 {\n        print(x)\n    }\n}\n",
            "if x == 4 {",
        ),
        (
            "fn show(xs: [Int]) {\n    for i in 0..=xs.len() {\n        print(xs[i])\n    }\n}\n\nfn main() {\n    show([1])\n}\n",
            "for i in 0..xs.len() {",
        ),
        (
            "fn main() {\n    const xs = [1]\n    xs.push(2)\n    print(xs)\n}\n",
            "    let xs = [1]\n",
        ),
        (
            "fn odd(x: Int) -> Bool {\n    x % 2 == 1\n}\n\nfn main() {\n    print(odd(3))\n}\n",
            "    x % 2 != 0\n",
        ),
        (
            "fn even(x: Int) -> Bool {\n    x % 2 != 1\n}\n\nfn main() {\n    print(even(4))\n}\n",
            "    x % 2 == 0\n",
        ),
        (
            // `Console` is a default capability (spec 8.1, rule 7), so
            // these use `Clock`, which a function must still write.
            "use std.time\n\npub fn hi() {\n    time.sleep(1.ms)\n}\n\nfn main() {\n    hi()\n}\n",
            "pub fn hi() uses Clock {\n",
        ),
        (
            "use std.time\n\npub fn hi(n: Int)\n    require n > 0\n{\n    time.sleep(1.ms)\n}\n\nfn main() {\n    hi(1)\n}\n",
            "pub fn hi(n: Int)\n    uses Clock\n    require n > 0\n{",
        ),
        (
            "use std.time\n\nfn shout(s: String) uses Fs {\n    print(s)\n    time.sleep(1.ms)\n}\n\nfn main() {\n    shout(\"x\")\n}\n",
            "fn shout(s: String) uses Fs, Clock {\n",
        ),
    ];
    for (src, want) in cases {
        let (out, safe) = fixed(src);
        assert!(out.contains(want), "{src}\n---\n{out}");
        assert!(safe, "{src}");
        let after = kavach_driver::compile(&out, "fix.kav", Default::default());
        assert!(after.messages.is_empty(), "{out}\n{:?}", after.messages);
    }
}

/// A `let` that hides an outer variable: made an assignment to it,
/// offered, not applied.
#[test]
fn a_hiding_let_is_only_offered() {
    let src = "fn main() {\n    let total = 0\n    for i in 0..3 {\n        let total = total + i\n    }\n    print(total)\n}\n";
    let (out, safe) = fixed(src);
    assert!(out.contains("        total = total + i\n"), "{out}");
    assert!(!safe);
}

/// A `Drop` value given to `_` is named, to keep it to the block's
/// end (spec 6.1); `.unwrap()` says why it can't be `none` (spec 2.7).
/// Both change what the code does, or wait for words: offered only.
#[test]
fn fixes_that_change_the_code_are_only_offered() {
    let guard = "type Guard: Drop {\n    name: String\n\n    fn drop(self) {\n        print(self.name)\n    }\n}\n\nfn main() {\n    const _ = Guard(name: \"x\")\n    print(1)\n}\n";
    let (out, safe) = fixed(guard);
    assert!(
        out.contains("    const _guard = Guard(name: \"x\")\n"),
        "{out}"
    );
    assert!(!safe);
    let cases = [
        ("const y = x.unwrap()", "const y = x ?? panic(\"…\")"),
        ("print(x.unwrap())", "print(x ?? panic(\"…\"))"),
        ("print(x.unwrap() + 1)", "print((x ?? panic(\"…\")) + 1)"),
        ("print(1 == x.unwrap())", "print(1 == (x ?? panic(\"…\")))"),
    ];
    for (line, want) in cases {
        let src = format!(
            "fn find() -> Int? {{\n    none\n}}\n\nfn main() {{\n    const x = find()\n    {line}\n    print(y)\n}}\n"
        );
        let src = src.replace(
            "    print(y)\n",
            if line.starts_with("const") {
                "    print(y)\n"
            } else {
                ""
            },
        );
        let (out, safe) = fixed(&src);
        assert!(out.contains(want), "{out}");
        assert!(!safe);
    }
}

/// The closest name may not be the one meant: offered, not applied.
#[test]
fn a_misspelled_name_is_only_offered() {
    let (out, safe) = fixed("fn main() {\n    const total = 1\n    print(totl)\n}\n");
    assert!(out.contains("print(total)"), "{out}");
    assert!(!safe);
}
