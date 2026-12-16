// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a newcomer meets with a first project (spec 13.2).

#[path = "common/projects.rs"]
mod projects;

use projects::{Layout, kavach, project, write};

const USUAL: Layout = Layout {
    toml: "",
    source: "src/",
    main: "src/main.kav",
    tests: "tests/",
};

/// `query callers` finds the calls of a method (spec 13.2), by its own
/// name or with its type's.
#[test]
fn callers_of_a_method_are_found() {
    let dir = project("methods", &USUAL);
    write(
        &dir.join("src/cart.kav"),
        "pub type Cart {\n    pub cents: Int\n\n    pub fn total(self) -> Int {\n        self.cents\n    }\n}\n\npub type Bag {\n    pub fn total(self) -> Int {\n        0\n    }\n}\n",
    );
    write(
        &dir.join("src/main.kav"),
        "use cart.{Bag, Cart}\n\nfn main() {\n    print(Cart(cents: 3).total())\n    print(Bag().total())\n}\n",
    );
    let (cart, bag) = (
        "src/main.kav:4  in main: print(Cart(cents: 3).total())\n",
        "src/main.kav:5  in main: print(Bag().total())\n",
    );
    let has = |name: &str| {
        let (code, out, err) = kavach(&dir, &["query", "callers", name]);
        assert_eq!(code, 0, "{err}");
        (out.contains(cart), out.contains(bag))
    };
    assert_eq!(has("total"), (true, true));
    assert_eq!(has("Cart.total"), (true, false));
    assert_eq!(has("cart.Bag.total"), (false, true));
    std::fs::remove_dir_all(&dir).unwrap();
}
