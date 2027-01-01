// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach edit` by place (spec 13.13): each change on a small file, then
//! changes to every declaration of every Kavach file in this repository.

use kavach_ai::{Change, Op, SourceFile, changes, places, plan, read};
use std::path::{Path, PathBuf};

const SHOP: &str = "\
const limit = 10
const most = 20 // euros

/// An order.
type Order {
    /// In cents.
    amount: Int
    note: String

    fn shown(self) -> String {
        self.note
    }
}

type State = Open | Closed

/// Doubles.
fn double(n: Int) -> Int {
    n * 2
}
";

/// `text` as the module `name`, in a folder of the test's own.
fn file(name: &str, text: &str) -> [SourceFile; 1] {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("edit");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{name}.kav"));
    std::fs::write(&path, text).unwrap();
    [SourceFile {
        module: name.to_string(),
        path: path.to_string_lossy().replace('\\', "/"),
        here: true,
    }]
}

fn change(op: Op, place: &str, code: &str) -> Change {
    Change {
        op,
        place: place.to_string(),
        code: code.to_string(),
    }
}

/// `place` with the mark `kavach read` gives it.
fn marked(files: &[SourceFile], place: &str) -> String {
    let out = read(files, &[place]).unwrap();
    out.lines().next().unwrap().to_string()
}

#[test]
fn each_change_of_each_place() {
    let files = file("shop", SHOP);
    for (op, place, code, old, new) in [
        (
            Op::Replace,
            "limit",
            "const limit = 11\n",
            "limit = 10",
            "limit = 11",
        ),
        // The indent and the doc comment stay; a comment after it does too.
        (
            Op::Replace,
            "Order.shown",
            "fn shown(self) -> String {\n    `{self.amount}`\n}\n",
            "self.note",
            "`{self.amount}`",
        ),
        (
            Op::Replace,
            "most",
            "const most = 30",
            "most = 20 // euros",
            "most = 30 // euros",
        ),
        (
            Op::Replace,
            "double",
            "/// Twice.\nfn double(n: Int) -> Int {\n    n * 2\n}",
            "Doubles",
            "Twice",
        ),
        (
            Op::Replace,
            "double/doc",
            "/// Twice.\n/// Always.",
            "/// Doubles.",
            "/// Twice.\n/// Always.",
        ),
        (
            Op::Replace,
            "double/sig",
            "fn double(n: Int = 1) -> Int",
            "n: Int",
            "n: Int = 1",
        ),
        (
            Op::Replace,
            "shown/body",
            "{\n    `!`\n}",
            "        self.note",
            "        `!`",
        ),
        (
            Op::Replace,
            "Order.amount",
            "amount: Int = 5",
            "amount: Int",
            "amount: Int = 5",
        ),
        (
            Op::Before,
            "limit",
            "const less = 1",
            "const limit",
            "const less = 1\nconst limit",
        ),
        (
            Op::Before,
            "double",
            "fn one() {}",
            "/// Doubles",
            "fn one() {}\n\n/// Doubles",
        ),
        (
            Op::Before,
            "limit",
            "/// The limit.",
            "const limit",
            "/// The limit.\nconst limit",
        ),
        (
            Op::After,
            "Order.note",
            "paid: Bool",
            "note: String",
            "note: String\n    paid: Bool",
        ),
        (
            Op::After,
            "double",
            "fn one() {}",
            "n * 2\n}\n",
            "n * 2\n}\n\nfn one() {}\n",
        ),
        (
            Op::After,
            "Order.shown",
            "fn one(self) {\n}",
            "note\n    }\n",
            "note\n    }\n\n    fn one(self) {\n    }\n",
        ),
        (Op::Delete, "limit", "", "const limit = 10\n", ""),
        (Op::Delete, "most", "", "const most = 20 // euros\n", ""),
        (
            Op::Delete,
            "State",
            "",
            "type State = Open | Closed\n\n",
            "",
        ),
        (
            Op::Delete,
            "Order.amount",
            "",
            "    /// In cents.\n    amount: Int\n",
            "",
        ),
        (Op::Delete, "double/doc", "", "/// Doubles.\n", ""),
        (
            Op::Delete,
            "shown",
            "",
            "\n    fn shown(self) -> String {\n        self.note\n    }\n",
            "",
        ),
        (
            Op::Delete,
            "double",
            "",
            "\n/// Doubles.\nfn double(n: Int) -> Int {\n    n * 2\n}\n",
            "",
        ),
        (
            Op::Before,
            "shop",
            "// Shop.",
            "const limit",
            "// Shop.\nconst limit",
        ),
        (
            Op::After,
            "shop",
            "// End.",
            "n * 2\n}\n",
            "n * 2\n}\n// End.\n",
        ),
    ] {
        let (texts, answer) = plan(&files, &[change(op, place, code)], true)
            .unwrap_or_else(|e| panic!("{op:?} {place}: {e}"));
        assert_eq!(SHOP.matches(old).count(), 1, "{old}");
        assert_eq!(texts[0].text, SHOP.replace(old, new), "{op:?} {place}");
        assert!(answer.starts_with("saved shop"), "{answer}");
    }
}

#[test]
fn an_answer_names_the_new_lines_and_their_mark() {
    let files = file("answer", SHOP);
    let two = [
        change(Op::After, "limit", "const less = 1"),
        change(
            Op::Replace,
            "double",
            "fn double(n: Int) -> Int {\n    n + n\n}",
        ),
    ];
    let (texts, answer) = plan(&files, &two, true).unwrap();
    let after = file("answer", &texts[0].text);
    let less = marked(&after, "less");
    let double = marked(&after, "answer:19-21");
    assert_eq!(answer, format!("saved {less}\nsaved {double}\n"));
    let (_, shown) = plan(&after, &[change(Op::Delete, "less", "")], false).unwrap();
    assert_eq!(shown, "would save answer\n-const less = 1\n");
}

#[test]
fn lines_are_changed_only_with_their_mark() {
    let files = file("lines", SHOP);
    let asked = marked(&files, "lines:1-2");
    let (texts, _) = plan(&files, &[change(Op::Replace, &asked, "const a = 1")], true).unwrap();
    assert!(texts[0].text.starts_with("const a = 1\n\n/// An order."));
    for place in ["lines:1-2", "lines:1-2#0000", "lines:1-2#"] {
        let why = plan(&files, &[change(Op::Delete, place, "")], true).unwrap_err();
        assert!(
            why.contains(&format!("now:\n{asked}\nconst limit = 10\n")),
            "{why}"
        );
    }
}

/// `/2` after the mark: some of the lines that were read.
#[test]
fn some_of_the_lines_read_need_no_mark_of_their_own() {
    let text = "// a\n// b\n// c\n// d\n";
    let files = file("some-lines", text);
    let read = marked(&files, "some-lines:2-3");
    let new = |place: &str| {
        let done = plan(&files, &[change(Op::Replace, place, "// new\n")], true);
        done.map(|(t, _)| t[0].text.clone())
    };
    assert_eq!(
        new(&format!("{read}/3")).unwrap(),
        "// a\n// b\n// new\n// d\n"
    );
    assert_eq!(new(&format!("{read}/2-3")).unwrap(), "// a\n// new\n// d\n");
    for lines in ["1", "3-4", "1-4"] {
        let why = new(&format!("{read}/{lines}")).unwrap_err();
        assert_eq!(
            why,
            format!("error: `{lines}` isn't among the lines 2-3 that were read\n")
        );
    }
    let why = new("some-lines:2-3#0000/3").unwrap_err();
    assert!(why.starts_with("error: these lines changed since"), "{why}");
}

#[test]
fn what_cant_be_changed_says_why() {
    let files = file("refused", SHOP);
    for (op, place, code, why) in [
        (Op::Replace, "double", "", "no code to put there"),
        (
            Op::Replace,
            "double",
            "fn twice() {}",
            "doesn't declare `double`",
        ),
        (
            Op::Replace,
            "State.Open",
            "Opened",
            "has other code on its line",
        ),
        (Op::Delete, "double.n", "", "has other code on its line"),
        (Op::Replace, "double/doc", "Twice.", "starts with `///`"),
        (Op::Replace, "double/body", "n", "starts with its `{`"),
        (Op::Before, "double/body", "x", "only `replace`"),
        (Op::Delete, "refused", "", "kavach delete"),
        (Op::Delete, "nothing", "", "nothing is named"),
    ] {
        let e = plan(&files, &[change(op, place, code)], true).unwrap_err();
        assert!(e.contains(why), "{op:?} {place}: {e}");
    }
    let same = [
        change(Op::Delete, "shown", ""),
        change(Op::Delete, "Order", ""),
    ];
    let e = plan(&files, &same, true).unwrap_err();
    assert!(e.contains("change the same lines"), "{e}");
}

#[test]
fn several_changes_are_read_from_one_input() {
    let all =
        changes("\n>>> replace a.b\nfn b() {\n}\n>>> delete c:1#aaaa\n>>> x\n>>> end\n").unwrap();
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].place, "a.b");
    assert_eq!(all[0].code, "fn b() {\n}\n");
    assert_eq!((all[1].op, all[1].code.as_str()), (Op::Delete, ">>> x\n"));
    assert!(
        changes("fn b() {}")
            .unwrap_err()
            .contains("before any change")
    );
    assert!(changes(" \n").unwrap_err().contains("no changes"));
    for cut in ["", ">>> en", "    n >>> end"] {
        let input = format!(">>> replace a\nfn a() {{}}\n{cut}");
        assert!(changes(&input).unwrap_err().contains("cut off"), "{input}");
    }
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

fn names(text: &str) -> Vec<String> {
    let items = kavach_parser::parse(text).file.items;
    let all = kavach_lsp::declared_in(&items, "m").into_iter();
    all.map(|d| d.full).collect()
}

/// Of every declaration: replaced by itself, the file stays as it is;
/// something put before or after it and deleted again leaves the file as it
/// was; deleted, the others are all still there. In every other file, with
/// the line ends of Windows. One file in 40, as all of them take long:
/// `KAVACH_EVERY=1` takes each.
#[test]
fn every_declaration_of_the_repository_changes_right() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut paths = Vec::new();
    for dir in ["stdlib", "examples", "tests/conformance"] {
        every_file(&repo.join(dir), &mut paths);
    }
    paths.sort();
    let mut checked = [0; 4];
    let mut spaced = 0;
    let mut wrong = 0;
    let every = std::env::var("KAVACH_EVERY").map_or(40, |n| n.parse().unwrap());
    for (i, p) in paths.iter().step_by(every).enumerate() {
        let Ok(text) = std::fs::read_to_string(p) else {
            continue;
        };
        let parsed = kavach_parser::parse(&text);
        if !parsed.errors.is_empty() {
            continue;
        }
        let text = match i % 2 {
            0 => text.replace("\r\n", "\n"),
            _ => text.replace("\r\n", "\n").replace('\n', "\r\n"),
        };
        let files = file("m", &text);
        let all = names(&text);
        for name in &all {
            let what = format!("{}: {name}", p.display());
            let Ok(found) = places(&files, name) else {
                continue; // Two of one name, or a part the compiler makes.
            };
            let code = found[0].code().to_string();
            let run = |files: &[SourceFile], op: Op, place: &str, code: &str| {
                let done = plan(files, &[change(op, place, code)], true);
                done.map(|(t, _)| t[0].text.clone())
            };
            let same = match run(&files, Op::Replace, name, &code) {
                Err(e) if e.contains("has other code on its line") => continue,
                same => same.unwrap_or_else(|e| panic!("{what}: {e}")),
            };
            assert_eq!(same, text, "{what}");
            checked[0] += 1;
            let lines = found[0].lines();
            let lines = marked(&files, &format!("m:{}-{}", lines.0, lines.1));
            let own = read(&files, &[&lines]).unwrap();
            let own = own.split_once('\n').unwrap().1;
            assert_eq!(
                run(&files, Op::Replace, &lines, own).unwrap(),
                text,
                "{what}"
            );
            checked[1] += 1;
            // One of them, with the mark of them all.
            let (first, last) = found[0].lines();
            let at = first + i % (last + 1 - first);
            let end = if text.contains("\r\n") { "\r\n" } else { "\n" };
            let mut want: Vec<&str> = text.split(end).collect();
            want[at - 1] = "// Here.";
            let one = run(&files, Op::Replace, &format!("{lines}/{at}"), "// Here.\n");
            assert_eq!(one.unwrap(), want.join(end), "{what}:{at}");
            // Those of an `extern c` block are indented: it takes no others.
            if name.matches('.').count() == 1 && !code.starts_with(' ') {
                for (op, new) in [
                    (Op::Before, "fn put_there() {\n}"),
                    (Op::After, "/// One.\nconst put_there = 1"),
                ] {
                    let more = run(&files, op, name, new).unwrap();
                    let more = file("more", &more);
                    let back = run(&more, Op::Delete, "put_there", "")
                        .unwrap_or_else(|e| panic!("{op:?} {what}: {e}"));
                    let lines = |t: &str| -> Vec<String> {
                        let full = t.lines().filter(|l| !l.trim().is_empty());
                        full.map(str::to_string).collect()
                    };
                    if back != text {
                        // It got blank lines of its own between two that had none.
                        assert_eq!(lines(&back), lines(&text), "{op:?} {what}");
                        spaced += 1;
                    }
                    checked[2] += 1;
                }
            }
            let mut less = names(&run(&files, Op::Delete, name, "").unwrap());
            let inner = format!("{name}.");
            let mut want = all.clone();
            want.retain(|n| n != name && !n.starts_with(&inner));
            // An `extend` elsewhere may add to it: its methods stay.
            less.retain(|n| !n.starts_with(&inner));
            if less != want {
                println!("[{what}");
                wrong += 1;
            }

            checked[3] += 1;
        }
    }
    assert_eq!(wrong, 0);
    assert!(checked.iter().all(|n| *n > 100), "only {checked:?}");
    println!("[{checked:?}, {spaced} spaced]");
}
