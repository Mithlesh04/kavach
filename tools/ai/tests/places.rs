// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Places (spec 13.13): each part of a small file, then every declaration
//! of every Kavach file in this repository.

use kavach_ai::{SourceFile, count, places, read};
use std::path::{Path, PathBuf};

const ORDERS: &str = "\
/// Sum of all orders.
/// In cents.
pub fn total(orders: [Order], rate: Int) -> Int
    require rate > 0
{
    orders.sum(.amount) * rate
}

// The most.
const limit = 10

type Order {
    /// In cents.
    amount: Int = 1 // here
    note: String

    fn shown(self) -> String {
        `
        a

        // b
        `
    }
}

type State = Open | Closed(at: Int)
type Names = {String: Int}
";

/// `text` as the module `name`, in a folder of the test's own.
fn file(name: &str, text: &str) -> SourceFile {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("places");
    // Tests run at once, and two may have a file of one name.
    let dir = dir.join(std::thread::current().name().unwrap_or("one"));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{name}.kav"));
    std::fs::write(&path, text).unwrap();
    SourceFile {
        module: name.replace('-', "."),
        path: path.to_string_lossy().replace('\\', "/"),
        here: true,
    }
}

/// What `kavach read` prints after the line that says where it is.
fn code(files: &[SourceFile], place: &str) -> String {
    let out = read(files, &[place]).unwrap_or_else(|e| panic!("{place}: {e}"));
    out.split_once('\n').unwrap().1.to_string()
}

fn lines(from: usize, to: usize) -> String {
    let all: Vec<&str> = ORDERS.lines().collect();
    all[from - 1..to].join("\n") + "\n"
}

#[test]
fn each_part_of_a_file_has_a_place() {
    let files = [file("shop-orders", ORDERS)];
    for (place, from, to) in [
        ("orders.total", 1, 7),
        ("total", 1, 7),
        ("total/doc", 1, 2),
        ("total/sig", 3, 4),
        ("total/body", 5, 7),
        ("shop.orders.limit", 10, 10),
        ("total.rate", 3, 3),
        ("Order", 12, 24),
        ("Order.amount", 13, 14),
        ("Order.amount/doc", 13, 13),
        ("Order.note", 15, 15),
        ("shown", 17, 23),
        ("State.Closed", 26, 26),
        ("Names/sig", 27, 27),
        ("orders:3-4", 3, 4),
        ("shop.orders", 1, 27),
        ("orders", 1, 27),
    ] {
        assert_eq!(code(&files, place), lines(from, to), "{place}");
    }
    assert_eq!(code(&files, "Order/sig"), "type Order\n");
    assert_eq!(code(&files, "shown/sig"), "    fn shown(self) -> String\n");
}

#[test]
fn a_place_says_its_lines_and_their_mark() {
    let files = [file("marks", "const a = 1\nconst b = 1\n\nconst a2 = 1\n")];
    let first = |place: &str| {
        let out = read(&files, &[place]).unwrap();
        out.split_once('\n').unwrap().0.to_string()
    };
    assert_eq!(first("a"), first("marks:1"));
    assert_eq!(first("marks:1-3").split_once('#').unwrap().0, "marks:1-3");
    assert_ne!(
        first("a").split_once('#').unwrap().1,
        first("b").split_once('#').unwrap().1
    );
}

#[test]
fn lines_that_hold_more_than_was_shown_have_no_mark() {
    let files = [file(
        "inside",
        "fn one() -> Int { 1 }\n\n/// P.\ntype P { x: Int }\n",
    )];
    assert_eq!(code(&files, "P.x"), "type P { x: Int }\n");
    let out = read(&files, &["one/body"]).unwrap();
    assert_eq!(out, "inside:1\n{ 1 }\n");
}

#[test]
fn a_name_that_names_nothing_or_several_is_an_error() {
    let files = [
        file("one", "fn same() {}\nfn alone(same: Int) {}\n"),
        file("two", "fn same() {}\n\nfn one() {}\n"),
        file("three", "fn total_paid() {}\n"),
    ];
    let error = |place: &str| read(&files, &[place]).unwrap_err();
    assert!(error("same").starts_with("`same` could be several: one.same ("));
    assert!(error("one").contains("two.one (") && error("one").contains("the file "));
    assert_eq!(
        error("alon"),
        "nothing is named `alon`; did you mean `one.alone`?"
    );
    // A part of a name is enough, after the nearer ones.
    assert_eq!(
        error("three.paid"),
        "nothing is named `three.paid`; did you mean `three.total_paid`?"
    );
    assert_eq!(error("zzz"), "nothing is named `zzz`");
    assert_eq!(error("two:4"), "two has 3 lines");
    assert_eq!(error("alone/doc"), "`one.alone` has no doc comment");
    for lines in ["0", "3-2", "x", "", "1-", "-2"] {
        assert!(error(&format!("two:{lines}")).contains("isn't a line or a range"));
    }
    assert_eq!(code(&files, "two.one"), "fn one() {}\n");
}

#[test]
fn a_file_with_errors_or_windows_lines_is_read_too() {
    let files = [
        file("broken", "fn a() {}\n\nfn b( {\n"),
        file("windows", "/// A.\r\nfn c() {\r\n}\r\n"),
    ];
    let note = "// the file has errors: what is above comes from its syntax alone\n";
    assert_eq!(code(&files, "a"), format!("fn a() {{}}\n{note}"));
    assert_eq!(code(&files, "c"), "/// A.\nfn c() {\n}\n");
}

#[test]
fn count_tells_code_comments_and_blank_lines() {
    let files = [file("shop-orders", ORDERS)];
    // The blank line and the `// b` inside the text are code.
    assert_eq!(
        count(&files, &["orders", "total"]).unwrap(),
        "code comments blank\n19 4 4 shop.orders\n5 2 0 shop.orders:1-7\n24 6 4 total\n"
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

/// Reading a declaration by name gives the lines it says, no others: its
/// doc, signature and body are all of it, it is one declaration when read
/// alone, and its lines read by number are the same.
#[test]
fn every_declaration_of_the_repository_reads_right() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut paths = Vec::new();
    for dir in ["stdlib", "examples", "tests/conformance"] {
        every_file(&repo.join(dir), &mut paths);
    }
    paths.sort();
    let mut checked = 0;
    for p in &paths {
        let path = p.to_string_lossy().replace('\\', "/");
        let Ok(text) = std::fs::read_to_string(p) else {
            continue;
        };
        let text = text.replace("\r\n", "\n");
        let files = [SourceFile {
            module: "m".into(),
            path: path.clone(),
            here: true,
        }];
        let total: usize = (count(&files, &[&path]).unwrap().lines().nth(1).unwrap())
            .split(' ')
            .take(3)
            .map(|n| n.parse::<usize>().unwrap())
            .sum();
        assert_eq!(total, text.lines().count(), "{path}");
        let parsed = kavach_parser::parse(&text);
        for d in kavach_lsp::declared_in(&parsed.file.items, "m") {
            let Ok(found) = places(&files, &d.full) else {
                continue; // Two of one name, or a part the compiler makes.
            };
            let whole = &found[0];
            let what = format!("{path}: {}", d.full);
            let part = |p: &str| {
                places(&files, &format!("{}/{p}", d.full)).map_or(String::new(), |f| {
                    f[0].code().split_whitespace().collect::<String>()
                })
            };
            let own = whole.code().split_whitespace().collect::<String>();
            assert_eq!(part("doc") + &part("sig") + &part("body"), own, "{what}");
            assert!(whole.code().contains(d.simple()), "{what}");
            let (a, b) = whole.lines();
            let lines: Vec<&str> = text.lines().skip(a - 1).take(b + 1 - a).collect();
            if whole.shown().contains('#') {
                assert_eq!(whole.code(), lines.join("\n"), "{what}");
                let same = &places(&files, &format!("m:{a}-{b}")).unwrap()[0];
                assert_eq!(same.shown(), whole.shown(), "{what}");
            }
            if d.full.matches('.').count() == 1 && parsed.errors.is_empty() {
                let alone = kavach_parser::parse(&format!("{}\n", whole.code()));
                assert_eq!(alone.file.items.len(), 1, "{what}");
            }
            checked += 1;
        }
    }
    assert!(checked > 10_000, "only {checked} declarations");
}
