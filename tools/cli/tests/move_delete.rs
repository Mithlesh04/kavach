// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach move` and `kavach delete` (spec 13.13) in a project with tests,
//! settings, embedded files and a workspace: what follows a move, and what
//! is refused. Made-up projects are moved about in `moves.rs`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const TOML: &str = r#"[package]
name = "app"
version = "0.1.0"

[workspace]
members = ["libs/tools"]

[dependencies]
tools = { path = "libs/tools" }

[architecture.modules]
"shop/cart" = { may_use = ["shop/prices"] }

[limits.files]
"src/shop/cart.kav" = 40
"#;

const FILES: &[(&str, &str)] = &[
    ("kavach.toml", TOML),
    (
        "src/main.kav",
        "use greeting.{hello}\nuse shop.cart\nuse tools.text\n\nfn main() {\n    print(hello())\n    print(cart.total([1, 2]))\n    print(text.twice(\"ab\"))\n}\n",
    ),
    (
        "src/greeting.kav",
        "pub const words = embed_text(\"src/hello.txt\")\n\npub fn hello() -> String {\n    words.trim()\n}\n",
    ),
    ("src/hello.txt", "bonjour\n"),
    (
        "src/shop/cart.kav",
        "use shop.prices\n\n/// The price of all.\npub fn total(ids: [Int]) -> Int {\n    ids.sum(id => prices.of(id))\n}\n",
    ),
    (
        "src/shop/cart.test.kav",
        "test \"two\" {\n    assert total([1, 2]) == 30\n}\n",
    ),
    (
        "src/shop/prices.kav",
        "pub fn of(id: Int) -> Int {\n    id * 10\n}\n",
    ),
    ("src/unused.kav", "fn nothing() {}\n"),
    (
        "libs/tools/kavach.toml",
        "[package]\nname = \"tools\"\nversion = \"0.1.0\"\n",
    ),
    (
        "libs/tools/src/lib.kav",
        "pub(out) fn name() -> String { \"tools\" }\n",
    ),
    (
        "libs/tools/src/text.kav",
        "pub(out) fn twice(s: String) -> String { s + s }\n",
    ),
];

/// What the program prints, before and after every move.
const PRINTS: &str = "bonjour\n30\nabab\n";

/// A folder with these files, gone when it is dropped.
struct Project(PathBuf);

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl Project {
    fn new(name: &str) -> Project {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("kavach-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let project = Project(dir);
        for (path, text) in FILES {
            project.write(path, text);
        }
        project
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.0.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
    }

    /// Every file but those in `.kavach`, by path.
    fn all(&self) -> BTreeMap<String, String> {
        let mut all = BTreeMap::new();
        let mut folders = vec![self.0.clone()];
        while let Some(folder) = folders.pop() {
            for entry in fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                let shown = path.strip_prefix(&self.0).unwrap();
                let shown = shown.display().to_string().replace('\\', "/");
                if path.is_dir() {
                    if !shown.ends_with(".kavach") {
                        folders.push(path);
                    }
                } else if shown != "kavach.lock" {
                    all.insert(shown, fs::read_to_string(path).unwrap());
                }
            }
        }
        all
    }

    /// Runs `kavach` with `args`: whether it worked, and what it said.
    fn kavach(&self, args: &str) -> (bool, String) {
        kavach(&self.0, args)
    }

    /// What `args` says; it must work, and the program must do the same.
    fn changes(&self, args: &str) -> String {
        let (ok, said) = self.kavach(args);
        assert!(ok, "{args}: {said}");
        let (ok, printed) = self.kavach("run");
        assert!(ok && printed.starts_with(PRINTS), "after {args}: {printed}");
        said
    }

    /// `args` is refused with `why`, and no file changes.
    fn refuses(&self, args: &str, why: &str) {
        let before = self.all();
        let (ok, said) = self.kavach(args);
        assert!(!ok && said.contains(why), "{args}: {said}");
        assert_eq!(before, self.all(), "{args} changed files");
    }
}

fn kavach(dir: &Path, args: &str) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .args(args.split(' '))
        .current_dir(dir)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let text = [out.stdout, out.stderr].concat();
    (
        out.status.success(),
        String::from_utf8_lossy(&text).into_owned(),
    )
}

#[test]
fn a_module_moves_with_its_tests_and_settings() {
    let p = Project::new("move-module");
    let said = p.changes("mv shop.cart store.basket");
    assert!(
        said.contains("moved src/shop/cart.kav to src/store/basket.kav")
            && said.contains("moved src/shop/cart.test.kav to src/store/basket.test.kav"),
        "{said}"
    );
    let toml = p.read("kavach.toml");
    assert!(
        toml.contains("\"store/basket\" = { may_use = [\"shop/prices\"] }"),
        "{toml}"
    );
    assert!(toml.contains("\"src/store/basket.kav\" = 40"), "{toml}");
    let main = p.read("src/main.kav");
    assert!(main.contains("use store.basket\n"), "{main}");
    assert!(main.contains("basket.total([1, 2])"), "{main}");
    let (ok, said) = p.kavach("test");
    assert!(ok, "{said}");
}

#[test]
fn a_folder_moves_with_all_in_it() {
    let p = Project::new("move-folder");
    p.changes("mv src/shop src/store");
    assert!(
        p.read("src/store/cart.kav")
            .starts_with("use store.prices\n")
    );
    let toml = p.read("kavach.toml");
    assert!(
        toml.contains("\"store/cart\" = { may_use = [\"store/prices\"] }"),
        "{toml}"
    );
    assert!(!p.0.join("src/shop").exists());
}

#[test]
fn an_embedded_file_and_what_embeds_it_move() {
    let p = Project::new("move-embedded");
    p.changes("mv src/hello.txt src/words.txt");
    assert!(
        p.read("src/greeting.kav")
            .contains("embed_text(\"src/words.txt\")")
    );
    p.changes("mv greeting talk.greeting");
    p.changes("mv src/words.txt src/talk");
    let code = p.read("src/talk/greeting.kav");
    assert!(
        code.contains("embed_text(\"src/talk/words.txt\")"),
        "{code}"
    );
}

#[test]
fn a_declaration_moves_with_what_it_needs() {
    let p = Project::new("move-declaration");
    let said = p.changes("mv prices.of shop.cart");
    assert!(said.contains("src/shop/cart.kav"), "{said}");
    assert!(!p.read("src/shop/cart.kav").contains("prices.of"));
    // Its doc comment goes with it, and its own test still finds it.
    p.changes("mv cart.total shop.prices");
    let prices = p.read("src/shop/prices.kav");
    assert!(
        prices.contains("/// The price of all.\npub fn total("),
        "{prices}"
    );
}

/// A file with the line ends of Windows keeps them.
#[test]
fn line_ends_stay() {
    let p = Project::new("move-crlf");
    for (path, text) in FILES.iter().filter(|(path, _)| path.ends_with(".kav")) {
        p.write(path, &text.replace('\n', "\r\n"));
    }
    p.changes("mv shop.prices costs");
    p.changes("mv costs.of shop.cart");
    for (path, text) in p.all().iter().filter(|(path, _)| path.ends_with(".kav")) {
        let bare = text.replace("\r\n", "");
        assert!(!bare.contains(['\n', '\r']), "{path}: {text:?}");
    }
}

#[test]
fn a_move_is_refused() {
    let p = Project::new("move-refused");
    for (args, why) in [
        ("mv src/main.kav src/start.kav", "starts at"),
        ("mv src source", "holds the project's source"),
        ("mv libs/tools libs/other", "holds a package"),
        ("mv shop.cart shop.prices", "is there already"),
        ("mv src/shop src/shop/old", "is inside"),
        (
            "mv src/shop/prices.kav libs/tools/src/prices.kav",
            "different packages",
        ),
        (
            "mv src/shop/cart.test.kav src/other.test.kav",
            "moves with it",
        ),
        ("mv greeting for", "no module can have the name"),
        ("mv kavach.toml other.toml", "isn't changed this way"),
        ("mv src/none.kav src/one.kav", "there is no file or folder"),
        ("mv greeting ../greeting.kav", "outside the project"),
    ] {
        p.refuses(args, why);
    }
}

#[test]
fn dry_run_changes_nothing() {
    let p = Project::new("move-dry");
    let before = p.all();
    for (args, says) in [
        (
            "mv shop.cart basket --dry-run",
            "would move src/shop/cart.kav to src/basket.kav",
        ),
        ("mv prices.of shop.cart --dry-run", "src/shop/cart.kav"),
        (
            "rename cart.total sum --dry-run",
            "src/shop/cart.kav: would make",
        ),
        ("rm unused --dry-run", "would delete src/unused.kav"),
    ] {
        let (ok, said) = p.kavach(args);
        assert!(ok && said.contains(says), "{args}: {said}");
        assert_eq!(before, p.all(), "{args} changed files");
    }
}

#[test]
fn only_what_nothing_uses_is_deleted() {
    let p = Project::new("delete");
    p.refuses("rm shop.cart", "src/main.kav");
    p.refuses("rm src/shop", "src/main.kav");
    p.refuses("rm src/hello.txt", "src/greeting.kav");
    p.refuses("rm src/main.kav", "starts at");
    p.refuses("rm libs/tools", "holds a package");
    // A declaration too: one that is used stays.
    p.refuses("rm cart.total", "src/main.kav");
    let cart = p.read("src/shop/cart.kav");
    p.write(
        "src/shop/cart.kav",
        &format!("{cart}\npub fn nobody() -> Int {{\n    1\n}}\n"),
    );
    p.changes("rm shop.cart.nobody");
    assert_eq!(p.read("src/shop/cart.kav").trim_end(), cart.trim_end());
    assert_eq!(p.changes("rm unused"), "deleted src/unused.kav\n");
    // A program with other errors still says what uses a file.
    p.write("src/extra.kav", "pub fn extra() -> Int { missing }\n");
    let main = p.read("src/main.kav");
    p.write("src/main.kav", &format!("use extra\n{main}"));
    p.refuses("rm extra", "src/main.kav");
    p.write("src/main.kav", &main);
    p.changes("rm extra");
}

/// A package of the workspace uses the module that moves.
#[test]
fn other_packages_follow() {
    let p = Project::new("move-member");
    let (ok, said) = kavach(&p.0.join("libs/tools"), "mv text words");
    assert!(ok, "{said}");
    let (ok, printed) = p.kavach("run");
    assert!(ok && printed.starts_with(PRINTS), "{said}{printed}");
    assert!(p.read("src/main.kav").contains("use tools.words"));
}

/// A type's own module makes the methods known that another module adds to
/// it, so its `use` of that one stays when all it names there moves away.
#[test]
fn a_module_that_adds_methods_stays_known() {
    let p = Project::new("move-adder");
    let money = "use words\n\npub type Money {\n    pub cents: Int\n}\n\n\
        pub fn two() -> String {\n    words.name(2)\n}\n";
    p.write("src/money.kav", money);
    let words = "use money\n\npub fn name(n: Int) -> String {\n    `{n} cents`\n}\n\n\
        extend money.Money {\n    pub fn text(self) -> String {\n        \"some\"\n    }\n}\n";
    p.write("src/words.kav", words);
    let main = "use money\n\nfn main() {\n    const m = money.Money(cents: 3)\n    \
        print(`{money.two()} {m.text()}`)\n}\n";
    p.write("src/main.kav", main);
    let (ok, said) = p.kavach("mv words.name names");
    assert!(ok, "{said}");
    let money = p.read("src/money.kav");
    assert!(
        money.contains("use words\n") && money.contains("names.name(2)"),
        "{money}"
    );
    let (ok, printed) = p.kavach("run");
    assert!(ok && printed.contains("2 cents some"), "{printed}");
}
