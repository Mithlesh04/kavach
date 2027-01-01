// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach query find` and `callers` (spec 13.2, 13.13): on a small file,
//! then on the programs of this repository's conformance tests, compared
//! with what the resolver says each name means.

use kavach_ai::{Decl, Index, callers, find, find_comments};
use std::path::{Path, PathBuf};

const SHOP: &str = "\
/// An order's money. See TOTAL.
type Order {
    amount: Int // the amount
    note: String = \"-\"

    fn total(self, rate: Int) -> Int {
        const total_now = self.amount * rate
        total_now
    }
}

agent Seller {
    on order(amount: Int) -> Int {
        amount
    }
}

fn total(amount: Int) -> Int {
    Order(amount: amount).total(2)
}

test \"the total\" {
    // the total again: \"// no comment\"
    for amount in [1, 2] {
        assert total(amount) == amount * 2
    }
}

print(total(3))
";

fn file(name: &str, text: &str) -> String {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("find");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{name}.kav"));
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().replace('\\', "/")
}

#[test]
fn find_gives_every_kind_of_name_its_place() {
    let shop = file("shop", SHOP);
    let ask = |text: &str| find(Some(&shop), text, false).unwrap();
    assert_eq!(
        ask("total"),
        "shop:6-9 method Order.total\nshop:18-20 fn total\nshop:22-27 test \"the total\"\nshop:7 let total_now in Order.total\n"
    );
    assert_eq!(
        ask("amount"),
        "shop:3 field Order.amount\nshop:13 param Seller.order.amount\nshop:18 param total.amount\nshop:24 let amount\n"
    );
    assert_eq!(
        ask("Seller."),
        "shop:13-15 on Seller.order\nshop:13 param Seller.order.amount\n"
    );
    // A pattern: names many others contain cost no lines.
    assert_eq!(
        ask("^total$"),
        "shop:6-9 method Order.total\nshop:18-20 fn total\n"
    );
    assert_eq!(
        ask("^Order\\.(total|note)$"),
        "shop:4 field Order.note\nshop:6-9 method Order.total\n"
    );
    assert_eq!(ask("_NOW$"), "shop:7 let total_now in Order.total\n");
    assert_eq!(ask("[wrong"), "no name has `[wrong` in it\n");
    assert_eq!(ask("nothing"), "no name has `nothing` in it\n");
    let comments = |text: &str| find_comments(Some(&shop), text, false).unwrap();
    assert_eq!(
        comments("total"),
        "shop:1 /// An order's money. See TOTAL.\nshop:23 // the total again: \"// no comment\"\n"
    );
    assert_eq!(
        comments("^// the (total|amount)"),
        "shop:3 // the amount\nshop:23 // the total again: \"// no comment\"\n"
    );
    assert_eq!(comments("the amount"), "shop:3 // the amount\n");
}

#[test]
fn callers_gives_fields_methods_and_named_arguments() {
    let shop = file("uses", SHOP);
    let ask = |name: &str| callers(Some(&shop), name, false).unwrap();
    assert_eq!(
        ask("Order.amount"),
        "uses:7 in Order.total: const total_now = self.amount * rate\nuses:19 in total: Order(amount: amount).total(2)\n"
    );
    assert_eq!(
        ask("Order.total"),
        "uses:19 in total: Order(amount: amount).total(2)\n"
    );
    assert_eq!(ask("Order.note"), "nothing there uses `Order.note`\n");
    assert!(ask("total").starts_with("`total` is several: uses.Order.total, uses.total\n"));
    let none = callers(Some(&shop), "totall", false).unwrap_err();
    assert!(
        none.starts_with("nothing is named `totall`; did you mean"),
        "{none}"
    );
}

/// A module has callers too: the `use` lines; and a name may be asked for
/// as a text search would.
#[test]
fn a_module_is_found_by_its_uses() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("find modules");
    std::fs::create_dir_all(&dir).unwrap();
    let write = |name: &str, text: &str| std::fs::write(dir.join(name), text).unwrap();
    write(
        "till.kav",
        "use std.time\nuse prices.{of}\n\nfn sum() -> Int {\n    of()\n}\n",
    );
    write("prices.kav", "pub fn of() -> Int {\n    1\n}\n");
    let dir = dir.to_string_lossy().replace('\\', "/");
    let callers = |name: &str| callers(Some(&dir), name, false);
    assert_eq!(callers("prices").unwrap(), "till:2: use prices.{of}\n");
    assert_eq!(callers("std.time").unwrap(), "till:1: use std.time\n");
    assert_eq!(callers("till").unwrap(), "nothing uses `till`\n");
    assert_eq!(callers("std.fs").unwrap_err(), "nothing is named `std.fs`");
    let ask = |text: &str| find(Some(&dir), text, false).unwrap();
    assert_eq!(ask("prices"), "prices:1-3 module\n");
    assert_eq!(ask("fn sum"), "till:4-6 fn sum\n");
    assert_eq!(ask("sum()"), "till:4-6 fn sum\n");
    let files = kavach_ai::files(Some(&dir)).unwrap();
    let read = |place: &str| kavach_ai::read(&files, &[place]);
    assert!(read("pub fn sum").unwrap().starts_with("till:4-6#"));
    assert!(read("sum()").is_ok());
    let missing = read("till.kav").unwrap_err();
    assert!(
        missing.starts_with("there is no file `till.kav`; did you mean `"),
        "{missing}"
    );
}

#[test]
fn a_long_answer_says_how_much_is_left() {
    let many: String = (0..60).map(|i| format!("const a{i} = 1\n")).collect();
    let many = file("many", &many);
    let some = find(Some(&many), "a", false).unwrap();
    assert_eq!(some.lines().count(), 51);
    assert!(some.ends_with("\n10 more: --all lists them\n"));
    assert_eq!(find(Some(&many), "a", true).unwrap().lines().count(), 60);

    let long = format!(
        "fn f(n: Int) -> Int {{\n    {}f(1){}\n}}\n",
        "é + ".repeat(50),
        " + ü".repeat(50)
    );
    let long = format!("const é = 1\nconst ü = 1\n{long}");
    let one = callers(Some(&file("long", &long)), "f", false).unwrap();
    assert!(
        one.contains(" + f(1) + ") && one.chars().count() < 130,
        "{one}"
    );
}

fn every_file(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            every_file(&p, out);
        } else if p.extension().is_some_and(|x| x == "kav") {
            out.push(p);
        }
    }
}

/// `callers` of every function, method, type and variant gives each line
/// the resolver found a use on, and only lines with the name on them. One
/// file in 60; `KAVACH_EVERY=1` takes each.
#[test]
fn callers_agrees_with_the_resolver() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut paths = Vec::new();
    every_file(&repo.join("tests/conformance"), &mut paths);
    paths.sort();
    let every = std::env::var("KAVACH_EVERY").map_or(60, |n| n.parse().unwrap());
    let (mut asked, mut hits) = (0, 0);
    let mut wrong: Vec<String> = Vec::new();
    for p in paths.iter().step_by(every) {
        let path = p.to_string_lossy().replace('\\', "/");
        // A project's files are asked for together below.
        if p.ancestors().any(|d| d.join("kavach.toml").is_file()) {
            continue;
        }
        let Ok(c) = kavach_pipeline::check_file(&path, false) else {
            continue;
        };
        if c.has_errors() {
            continue;
        }
        let index = Index::build(&c, &path);
        let text = std::fs::read_to_string(p).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        for d in &index.decls {
            let name = match &d.owner {
                Some(owner) => format!("{}.{}", owner.split(['<', '[']).next().unwrap(), d.name),
                None => d.name.clone(),
            };
            let Ok(answer) = callers(Some(&path), &name, true) else {
                continue; // Made by the compiler: a `distinct` type's `value`.
            };
            asked += 1;
            let found: Vec<usize> = (answer.lines())
                .filter(|l| !l.starts_with('`') && !l.starts_with("nothing "))
                .map(|l| {
                    let rest = &l[l.find(':').unwrap() + 1..];
                    let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap();
                    rest[..end].parse().unwrap()
                })
                .collect();
            hits += found.len();
            for line in &found {
                if !lines[line - 1].contains(&d.name) {
                    wrong.push(format!("{path}: {name}: line {line} has no such name"));
                }
            }
            // The index doesn't tell a type from a variant of its name.
            let same = |o: &&Decl| o.name == d.name && o.owner == d.owner && o.module == d.module;
            if index.decls.iter().filter(same).count() > 1 {
                continue;
            }
            let known = index
                .refs
                .iter()
                .filter(|r| r.name == d.name && r.owner == d.owner && r.module == d.module);
            for r in known.filter(|r| !found.contains(&r.line)) {
                wrong.push(format!("{path}: {name}: line {} is missing", r.line));
            }
        }
    }
    println!("[{asked} names, {hits} uses]");
    assert!(
        wrong.is_empty(),
        "{} wrong:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    assert!(asked > 100, "only {asked} names");
}
