// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Each step of a chain, loud or quiet, and whether it can fail or panic
//! (spec 6.1): the one answer both engines read to join chains.

/// The steps of `main`'s last line, by method, as `(loud, risky)`.
fn steps(before: &str, line: &str) -> Vec<(String, bool, bool)> {
    let src = format!("{before}\nfn main() {{\n    {line}\n}}\n");
    let c = kavach_driver::compile(&src, "main.kav", Default::default());
    assert!(!c.has_errors(), "{src}: {}", c.render());
    let mut found: Vec<_> = (c.chain_steps.iter())
        .map(|(&(start, end), s)| {
            let text = &src[start as usize..end as usize];
            let name = method_of(text).to_string();
            ((start, end), name, s.loud, s.risky)
        })
        .collect();
    found.sort();
    found.into_iter().map(|(_, n, l, r)| (n, l, r)).collect()
}

/// A step's method, whether it is loud, and whether it can fail or panic.
type Want = (&'static str, bool, bool);

/// The method call `text` makes: the name before its last `(…)`.
fn method_of(text: &str) -> &str {
    let mut depth = 0;
    for (i, c) in text.char_indices().rev() {
        depth += match c {
            ')' => 1,
            '(' => -1,
            _ => 0,
        };
        if depth == 0 {
            let before = &text[..i];
            return before.rsplit('.').next().unwrap_or(before);
        }
    }
    text
}

#[test]
fn each_step_is_marked_quiet_or_loud_and_safe_or_risky() {
    let helper = "fn show(x: Int) -> Int {\n    print(x)\n    x\n}\n\nfn half(x: Int) -> Int {\n    x / 2\n}\n";
    let cases: [(&str, &[Want]); 9] = [
        (
            "print((1..10).map(i => i % 7).find(x => x == 3))",
            &[("map", false, false), ("find", false, false)],
        ),
        (
            "print([1, 2].map(x => x * 2).sum(x => x))",
            &[("map", false, true), ("sum", false, true)],
        ),
        (
            "print([1, 2].map(show).filter(x => x > 1))",
            &[("map", true, true), ("filter", false, false)],
        ),
        (
            "print([1, 2].map(half).any(x => {\n        print(x)\n        x > 0\n    }))",
            &[("map", false, true), ("any", true, true)],
        ),
        (
            "print([1, 2].enumerate().count(p => p.0 > 0))",
            &[("enumerate", false, false), ("count", false, false)],
        ),
        (
            "print([1, 2].map(x => show(x)).all(x => x > 0))",
            &[("map", true, true), ("all", false, false)],
        ),
        (
            "print([1, 2].map(x => `<{x}>`).filter(t => t.trim().len() > 2 and t.starts_with(\"<\")))",
            &[("map", false, false), ("filter", false, false)],
        ),
        (
            "print([1, 2].map(x => if x > 1 { x } else { 0 }).filter(x => \"ab\"[x] == 'b'))",
            &[("map", false, false), ("filter", false, true)],
        ),
        ("print([[1], []].map(x => `{x}`))", &[("map", false, true)]),
    ];
    for (line, want) in cases {
        let got = steps(helper, line);
        let want: Vec<_> = (want.iter())
            .map(|(n, l, r)| (n.to_string(), *l, *r))
            .collect();
        assert_eq!(got, want, "{line}");
    }
}
