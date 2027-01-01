// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! One kind of clause as a place, and the top and bottom of a body (spec
//! 13.13): each change by hand, then on every function of the repository.

use kavach_ai::{Change, Op, SourceFile, plan, read};
use kavach_ast::{AgentMember, FnDecl, Item, ItemKind, TypeBody};
use std::path::{Path, PathBuf};

const SHOP: &str = "\
// The shop.

use std.time
use prices.{of}

pub type Order {
    pub amount: Int
    secret note: String = \"\"

    invariant amount >= 0
    invariant (amount < 900
        or note != \"\")

    fn label(self) -> String {
        \"a\"
    }
}

/// The total.
pub fn total(n: Int) -> Int
    uses Console, Clock
    require n > 0
    // Not too many.
    require [n].all(x => { x < 9 })
    example total(1) == 2
{
    n * 2
}

fn short(n: Int) -> Int uses Clock { n }

fn given() -> fn() uses Clock {
    () => {}
}

agent Seller {
    can Console
    limit Bank.pay {
        sum(amount) <= 5 per day
    }

    on order(amount: Int) -> Int {
        amount
    }
}
";

fn file(name: &str, text: &str) -> [SourceFile; 1] {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("clauses");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{name}.kav"));
    std::fs::write(&path, text).unwrap();
    [SourceFile {
        module: name.to_string(),
        path: path.to_string_lossy().replace('\\', "/"),
        here: true,
    }]
}

fn run(files: &[SourceFile], op: Op, place: &str, code: &str) -> Result<String, String> {
    let change = Change {
        op,
        place: place.to_string(),
        code: code.to_string(),
    };
    plan(files, &[change], true).map(|(t, _)| t[0].text.clone())
}

#[test]
fn a_clause_is_read_by_its_kind() {
    let files = file("shop", SHOP);
    let code = |place: &str| match read(&files, &[place]) {
        Ok(text) => text.split_once('\n').unwrap().1.to_string(),
        Err(e) => e,
    };
    for (place, want) in [
        ("total/uses", "    uses Console, Clock\n"),
        (
            "total/require",
            "    require n > 0\n    // Not too many.\n    require [n].all(x => { x < 9 })\n",
        ),
        ("total/require1", "    require n > 0\n"),
        ("total/require2", "    require [n].all(x => { x < 9 })\n"),
        ("total/require3", "`shop.total` has 2 `require`"),
        ("total/ensure", "`shop.total` has no `ensure`"),
        ("total/example", "    example total(1) == 2\n"),
        ("short/uses", "uses Clock\n"),
        ("given/uses", "`shop.given` has no `uses`"),
        (
            "Order/invariant2",
            "    invariant (amount < 900\n        or note != \"\")\n",
        ),
        ("Seller/can", "    can Console\n"),
        (
            "Seller/limit",
            "    limit Bank.pay {\n        sum(amount) <= 5 per day\n    }\n",
        ),
        ("Seller.order/ensure", "`shop.Seller.order` has no `ensure`"),
        ("Order/require", "`shop.Order` is no place for `require`"),
        ("shop/use", "use std.time\nuse prices.{of}\n"),
        ("shop/use2", "use prices.{of}\n"),
    ] {
        assert_eq!(code(place), want, "{place}");
    }
}

/// What a change of `SHOP` takes away and brings, by lines.
#[test]
fn a_clause_is_added_changed_and_deleted() {
    let files = file("change", SHOP);
    for (op, place, new, old, want) in [
        // The first of its kind goes where the order of clauses has it.
        (
            Op::After,
            "total/ensure",
            "ensure result > 0",
            "",
            "x < 9 })\n    ensure result > 0\n    example",
        ),
        (
            Op::After,
            "total/require",
            "require n != 5",
            "",
            "x < 9 })\n    require n != 5\n    example",
        ),
        (
            Op::Before,
            "total/require",
            "require n != 5",
            "",
            "Clock\n    require n != 5\n    require n > 0",
        ),
        (
            Op::Replace,
            "total/require2",
            "require n < 9",
            "require [n].all(x => { x < 9 })",
            "many.\n    require n < 9\n    example",
        ),
        (
            Op::Delete,
            "total/uses",
            "",
            "    uses Console, Clock\n",
            "-> Int\n    require",
        ),
        (
            Op::Delete,
            "short/uses",
            "",
            "fn short(n: Int) -> Int uses",
            "fn short(n: Int) -> Int { n }",
        ),
        (
            Op::After,
            "short/uses",
            "require n > 0",
            "",
            "Int uses Clock\n    require n > 0\n{ n }",
        ),
        (
            Op::Replace,
            "short/require",
            "require n > 0",
            "",
            "Int uses Clock\n    require n > 0\n{ n }",
        ),
        (
            Op::After,
            "given/uses",
            "uses Clock",
            "",
            "uses Clock\n    uses Clock\n{\n    () =>",
        ),
        (
            Op::After,
            "Order/invariant",
            "invariant amount != 7",
            "",
            "!= \"\")\n    invariant amount != 7\n\n    fn",
        ),
        (
            Op::Delete,
            "Order/invariant1",
            "",
            "    invariant amount >= 0\n",
            "\"\"\n\n    invariant (amount <",
        ),
        (
            Op::After,
            "Seller/can",
            "can Clock",
            "",
            "can Console\n    can Clock\n    limit",
        ),
        (
            Op::After,
            "Seller/model",
            "model careful",
            "",
            "can Console\n    model careful\n    limit",
        ),
        (
            Op::After,
            "change/use",
            "use std.fs",
            "",
            "use prices.{of}\nuse std.fs\n\npub type",
        ),
        (
            Op::Delete,
            "change/use2",
            "",
            "use prices.{of}\n",
            "use std.time\n\npub",
        ),
        (
            Op::Before,
            "total/body",
            "print(n)",
            "",
            "{\n    print(n)\n    n * 2\n}",
        ),
        (
            Op::After,
            "total/body",
            "print(n)",
            "",
            "{\n    n * 2\n    print(n)\n}",
        ),
        (
            Op::Before,
            "short/body",
            "print(n)",
            "",
            "Clock {\n    print(n)\n    n\n}\n",
        ),
        (
            Op::After,
            "Seller/body",
            "on gone() {\n}",
            "",
            "amount\n    }\n\n    on gone() {\n    }\n}\n",
        ),
        (
            Op::Before,
            "Order/body",
            "pub id: Int = 1",
            "",
            "Order {\n    pub id: Int = 1\n    pub amount",
        ),
    ] {
        let got = run(&files, op, place, new).unwrap_or_else(|e| panic!("{place}: {e}"));
        assert!(got.contains(want), "{op:?} {place}:\n{got}");
        assert!(
            old.is_empty() || !got.contains(old),
            "{op:?} {place}:\n{got}"
        );
    }
    for (op, place, new, why) in [
        (Op::Delete, "total/ensure", "", "has no `ensure`"),
        (
            Op::Replace,
            "total/require",
            "ensure n > 0",
            "has no `require`",
        ),
        (Op::Delete, "total/body", "", "can be replaced"),
    ] {
        let said = run(&files, op, place, new).unwrap_err();
        assert!(said.contains(why), "{place}: {said}");
    }
    let bare = file("bare", "// A file.\n\nfn a() {}\n");
    assert_eq!(
        run(&bare, Op::After, "bare/use", "use std.fs").unwrap(),
        "// A file.\nuse std.fs\n\nfn a() {}\n"
    );
    assert_eq!(
        run(&bare, Op::After, "a/body", "print(1)").unwrap(),
        "// A file.\n\nfn a() {\n    print(1)\n}\n"
    );
}

/// Where a function's name is, its name, and how many of each clause and of
/// statements it has.
type Counted = (u32, String, [usize; 5]);

fn count(f: &FnDecl, out: &mut Vec<Counted>) {
    let body = f.body.as_ref().map_or(0, |b| b.stmts.len());
    let clauses = (f.requires.len(), f.ensures.len(), f.examples.len());
    let all = [f.uses.len(), clauses.0, clauses.1, clauses.2, body];
    out.push((f.name.span.start, f.name.name.clone(), all));
}

fn of_items(items: &[Item], out: &mut Vec<Counted>) {
    for item in items {
        match &item.kind {
            ItemKind::Fn(f) => count(f, out),
            ItemKind::Type(t) => {
                if let TypeBody::Record(r) = &t.body {
                    of_items(&r.methods, out);
                }
            }
            ItemKind::Interface(i) => of_items(&i.methods, out),
            ItemKind::Capability(c) => of_items(&c.methods, out),
            ItemKind::Extend(e) => of_items(&e.methods, out),
            ItemKind::Agent(a) => a.members.iter().for_each(|m| {
                if let AgentMember::On(f) = m {
                    count(f, out);
                }
            }),
            _ => {}
        }
    }
}

/// The functions of `text`; `None` when it has syntax errors.
fn counts(text: &str) -> Option<Vec<Counted>> {
    let parsed = kavach_parser::parse(text);
    let mut out = Vec::new();
    of_items(&parsed.file.items, &mut out);
    parsed.errors.is_empty().then_some(out)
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

/// Each function gets one more of each clause, or one statement, and loses
/// those it has: nothing else in the file changes. One file in 10, as all
/// of them take long: `KAVACH_EVERY=1` takes each.
#[test]
fn every_function_of_the_repository_takes_clauses() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut paths = Vec::new();
    for dir in ["stdlib", "examples", "tests/conformance"] {
        every_file(&repo.join(dir), &mut paths);
    }
    paths.sort();
    let every = std::env::var("KAVACH_EVERY").map_or(10, |n| n.parse().unwrap());
    let (mut made, mut wrong) = (0, Vec::new());
    for p in paths.iter().step_by(every) {
        let Ok(text) = std::fs::read_to_string(p) else {
            continue;
        };
        let text = text.replace("\r\n", "\n");
        let Some(before) = counts(&text) else {
            continue;
        };
        let files = file("m", &text);
        let items = kavach_parser::parse(&text).file.items;
        // A capability's method takes no contract (spec 8.2).
        let capabilities: Vec<String> = (items.iter())
            .filter_map(|i| match &i.kind {
                ItemKind::Capability(c) => Some(format!("m.{}.", c.name.name)),
                _ => None,
            })
            .collect();
        for d in kavach_lsp::declared_in(&items, "m") {
            if !matches!(d.kind, "fn" | "method" | "on") {
                continue;
            }
            let Some(at) = before.iter().position(|f| f.0 == d.name.start) else {
                continue;
            };
            // A C library's variable is declared as one with no parameters.
            let item = d.item.map_or("", |i| i.text(&text));
            if d.body.is_none() && !item.contains(&format!("{}(", d.simple())) {
                continue;
            }
            let has = before[at].2;
            for (i, part, code) in [
                (0, "uses", "uses Clock"),
                (1, "require", "require true"),
                (2, "ensure", "ensure true"),
                (3, "example", "example true"),
                (4, "body", "print(1)"),
            ] {
                for op in [Op::Before, Op::After, Op::Delete] {
                    if op == Op::Delete && (i == 4 || has[i] == 0)
                        || op != Op::Delete && i == 0 && has[0] > 0
                        || i > 0 && d.body.is_none()
                        || (1..4).contains(&i) && capabilities.iter().any(|c| d.full.starts_with(c))
                    {
                        continue;
                    }
                    let place = format!("{}/{part}", d.full);
                    let what = format!("{op:?} {}: {place}", p.display());
                    let text = match run(&files, op, &place, code) {
                        Ok(text) => text,
                        // Two of one name, or a lambda's code after the `{`.
                        Err(e)
                            if e.contains("could be several")
                                || e.contains("other code on its line")
                                || e.contains("after the `{`") =>
                        {
                            continue;
                        }
                        Err(e) => {
                            wrong.push(format!("{what}: {e}"));
                            continue;
                        }
                    };
                    made += 1;
                    let mut want: Vec<(String, [usize; 5])> =
                        before.iter().map(|f| (f.1.clone(), f.2)).collect();
                    want[at].1[i] = if op == Op::Delete { 0 } else { has[i] + 1 };
                    let got = counts(&text);
                    let got = got.map(|c| c.into_iter().map(|f| (f.1, f.2)).collect::<Vec<_>>());
                    if got.as_ref() != Some(&want) {
                        wrong.push(format!(
                            "{what}: {}",
                            if got.is_none() {
                                "no longer parses"
                            } else {
                                "changed something else"
                            }
                        ));
                    }
                }
            }
        }
    }
    println!("[{made} changes, {} wrong]", wrong.len());
    assert!(
        wrong.is_empty(),
        "{} of {made}:\n{}",
        wrong.len(),
        wrong[..wrong.len().min(20)].join("\n")
    );
    assert!(made > 500, "only {made}");
}
