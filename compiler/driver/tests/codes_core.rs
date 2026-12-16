// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The codes spec 13.6's table gives the mistakes of chapters 1 to 7: a
//! program, words of its first error, and that error's code.

use kavach_driver::{Options, Severity, compile};

#[test]
fn mistakes_of_the_core_language_have_the_codes_the_spec_names() {
    let cases = [
        (
            "fn main() {\n    let limits = [1].freeze()\n    limits.push(2)\n}\n",
            "`limits` is frozen",
            "cannot-change",
        ),
        (
            "fn main() {\n    let limits = [1].freeze()\n    limits[0] = 2\n}\n",
            "`limits` is frozen",
            "cannot-change",
        ),
        (
            "fn main() {\n    const f = [1].freeze()\n    print(f.unfreeze(key: 1))\n}\n",
            "isn't sealed with a key",
            "arguments",
        ),
        (
            "fn main() {\n    const f = [1].freeze(key: 1)\n    print(f.unfreeze())\n}\n",
            "is sealed with a key",
            "arguments",
        ),
        (
            "fn main() {\n    print([{\"a\": 1}].sort())\n}\n",
            "its items need an order",
            "operators",
        ),
        (
            "fn add(a: Int) -> Int {\n    a\n}\n\nfn main() {\n    print(add == add)\n}\n",
            "functions can't be compared",
            "operators",
        ),
        (
            "fn main() {\n    const x = 5\n    print(x(1))\n}\n",
            "not a function",
            "type-mismatch",
        ),
        (
            "type S = A(n: Int) | B\n\nfn main() {\n    const S.A(n) = S.A(n: 1)\n    print(n)\n}\n",
            "may not match",
            "wrong-place",
        ),
        (
            "type P {\n    x: Int\n}\n\nfn main() {\n    const [P(x)] = [P(x: 1)]\n    print(x)\n}\n",
            "a record pattern with its type's name can't go in a list",
            "wrong-place",
        ),
        (
            "const a = b\nconst b = 2\n\nfn main() {\n    print(a, b)\n}\n",
            "isn't defined yet",
            "unknown-name",
        ),
        (
            "const s: Stream<Int> = [1]\n\nfn main() {\n    print(s.sum(x => x))\n}\n",
            "can't hold a stream",
            "wrong-place",
        ),
        (
            "fn main() {\n    let a = 0\n    (a, a) = (1, 2)\n    print(a)\n}\n",
            "is set twice",
            "duplicate",
        ),
        (
            "fn main() {\n    rows: while true {\n        break cells\n    }\n}\n",
            "names no loop around it",
            "unknown-name",
        ),
        (
            "fn main() {\n    a: for _ in 0..2 {\n        a: for _ in 0..2 {\n            break a\n        }\n    }\n}\n",
            "can't be named `a` too",
            "duplicate",
        ),
        (
            "fn main() {\n    print([on cores for i in 0..3 { i }])\n}\n",
            "takes no label and no `on`",
            "wrong-place",
        ),
        (
            "fn main() {\n    let d = {\"a\": [1]}\n    d.get(\"a\")?.push(3)\n}\n",
            "would change a copy",
            "wrong-place",
        ),
        (
            "extend String {\n    fn upper(self) -> String { self }\n}\n\nfn main() {\n    print(\"a\".upper())\n}\n",
            "already has a method `upper`",
            "duplicate",
        ),
        (
            "type E = A\n\nfn f() -> Int ! E {\n    fail 3\n}\n\nfn main() {\n    print(f() catch 1)\n}\n",
            "expected `E`, found `Int`",
            "type-mismatch",
        ),
        (
            "type T {\n    invariant n > 0\n    n: Int\n}\n\nfn main() {\n    print(T(n: 1))\n}\n",
            "after the type's fields",
            "contract",
        ),
        (
            "fn main() {\n    const n: Int8 = 300\n    print(n)\n}\n",
            "doesn't fit",
            "type-mismatch",
        ),
        (
            "fn main() {\n    let a = \"x\"\n    arena {\n        a = \"u\".upper()\n    }\n    print(a)\n}\n",
            "made inside the `arena`",
            "wrong-place",
        ),
    ];
    for (src, words, code) in cases {
        let c = compile(src, "main.kav", Options::default());
        let first = (c.messages.iter())
            .find(|m| m.severity == Severity::Error)
            .unwrap_or_else(|| panic!("no error for:\n{src}"));
        assert!(first.text.contains(words), "{}\n{src}", first.text);
        assert_eq!(first.code, code, "{}", first.text);
    }
}
