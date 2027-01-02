// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach edit text` and `kavach read --find` (spec 13.13): what is
//! changed, what is refused, then texts of every Kavach file in this
//! repository.

use kavach_ai::{SourceFile, places, plan, read, read_lines, swap};
use std::path::{Path, PathBuf};

const SHOP: &str = "\
/// The total, in cents.
fn total(prices: [Int], n: Int) -> Int {
    let sum = 0
    for price in prices {
        sum += price // price
    }
    const rate = 1.5
    const ten = 10
    sum + n
}

fn other(n: Int) -> Int {
    n + 1
}
";

fn file(name: &str, text: &str) -> [SourceFile; 1] {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("swap");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{name}.kav"));
    std::fs::write(&path, text).unwrap();
    [SourceFile {
        module: name.to_string(),
        path: path.to_string_lossy().replace('\\', "/"),
        here: true,
    }]
}

/// The file's text with `new` in place of `old`.
fn swapped(files: &[SourceFile], place: &str, old: &str, new: &str) -> Result<String, String> {
    let change = swap(files, place, old, new)?;
    plan(files, &[change], true).map(|(texts, _)| texts[0].text.clone())
}

#[test]
fn a_text_that_is_there_once_changes() {
    for ends in ["\n", "\r\n"] {
        let shop = SHOP.replace('\n', ends);
        let files = file(&format!("shop{}", ends.len()), &shop);
        for (place, old, new) in [
            ("total", "let sum = 0", "let sum = 1"),
            ("total", "rate = 1.5", "rate = 2.5"),
            ("total", "ten = 10", "ten = 11"),
            ("total", "in cents", "in euros"),
            ("total/body", "sum + n", "sum - n"),
            ("other", "n + 1", "n + 2"),
            ("other/sig", "n: Int", "m: Int"),
            // Lines need no mark: the old text says what was there.
            ("shop:5", "price // price", "2 * price // `{price}` \"$5\""),
            // Over several lines, and into several.
            (
                "total",
                "1.5\n    const ten",
                "2\n    // Ten.\n    const ten",
            ),
            ("total", "    }\n", "    }\n\n"),
            ("other", "n + 1", "const m = n\n    m + 1"),
            // A part of a line goes.
            ("shop:5", " // price", ""),
        ] {
            let place = place.replace("shop:", &format!("shop{}:", ends.len()));
            let now = swapped(&files, &place, old, new).unwrap_or_else(|e| panic!("{old}: {e}"));
            let (old, new) = (old.replace('\n', ends), new.replace('\n', ends));
            let from = places(&files, &place).unwrap()[0].lines().0;
            let start: usize = shop
                .split_inclusive('\n')
                .take(from - 1)
                .map(str::len)
                .sum();
            let at = start + shop[start..].find(&old).unwrap();
            let want = format!("{}{new}{}", &shop[..at], &shop[at + old.len()..]);
            assert_eq!(now, want, "{old}");
        }
        // The whole of a line: the line goes too.
        let now = swapped(&files, "total", "const ten = 10", "").unwrap();
        assert_eq!(now, shop.replace(&format!("    const ten = 10{ends}"), ""));
    }
}

#[test]
fn anything_unclear_is_refused() {
    let files = file("refused", SHOP);
    for (place, old, new, why) in [
        ("total", "price", "cost", "has `price` 3 times"),
        ("total", "price", "cost", "refused:5#"),
        ("total", "ten = 1", "ten = 2", "has no `ten = 1`"),
        ("total", "rate = 1", "rate = 2", "has no `rate = 1`"),
        ("total", "5", "6", "has no `5`"),
        ("total", "um = 0", "um = 1", "has no `um = 0`"),
        ("total", "LET sum", "x", "has no `LET sum`"),
        ("total", "n + 1", "n + 2", "has no `n + 1`"),
        ("total", "", "x", "old text is empty"),
        ("total", " \n", "x", "old text is empty"),
        ("total", "ten", "ten", "new text is the old one"),
        ("none", "ten", "x", "nothing is named"),
        ("refused:5#0000", "sum", "x", "changed since they were read"),
    ] {
        let e = swapped(&files, place, old, new).unwrap_err();
        assert!(e.contains(why), "{place} {old}: {e}");
    }
    let lines = swap(&files, "total", "price", "x").unwrap_err();
    assert_eq!(lines.lines().count(), 3, "{lines}");
}

#[test]
fn lines_are_read_by_their_text() {
    let files = file("lines", SHOP);
    let mark = |place| {
        read(&files, &[place])
            .unwrap()
            .lines()
            .next()
            .unwrap()
            .to_string()
    };
    let (total, other) = (mark("total"), mark("other"));
    let said = |asked: &[&str], text| read_lines(&files, asked, text);
    assert_eq!(
        said(&["total"], "RATE").unwrap(),
        format!("{total}\n7:     const rate = 1.5\n")
    );
    assert_eq!(
        said(&["total", "other"], "^ *n \\+|sum \\+=").unwrap(),
        format!("{total}\n5:         sum += price // price\n{other}\n13:     n + 1\n")
    );
    // A place without one isn't named.
    assert_eq!(
        said(&["total", "other"], "ten").unwrap(),
        format!("{total}\n8:     const ten = 10\n")
    );
    let none = said(&["other"], "price").unwrap_err();
    assert_eq!(none, "no line there has `price` in it");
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

/// Every text of one to four tokens in a row, in the declarations of every
/// file: changed when the tokens' own text says it is there once, refused
/// when it is there more often. One file in 40: `KAVACH_EVERY=1` takes each.
#[test]
fn every_text_of_the_repository_changes_right() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut paths = Vec::new();
    for dir in ["stdlib", "examples", "tests/conformance"] {
        every_file(&repo.join(dir), &mut paths);
    }
    paths.sort();
    let every = std::env::var("KAVACH_EVERY").map_or(40, |n| n.parse().unwrap());
    let (mut changed, mut refused) = (0, 0);
    for (i, p) in paths.iter().step_by(every).enumerate() {
        let Ok(text) = std::fs::read_to_string(p) else {
            continue;
        };
        let text = text.replace("\r\n", "\n");
        if !kavach_parser::parse(&text).errors.is_empty() {
            continue;
        }
        let files = file("m", &text);
        let items = kavach_parser::parse(&text).file.items;
        for (k, d) in kavach_lsp::declared_in(&items, "m").iter().enumerate() {
            let Ok(found) = places(&files, &d.full) else {
                continue;
            };
            let (from, to) = (found[0].from, found[0].to);
            let tokens: Vec<(usize, usize)> = (kavach_lexer::lex(&text).tokens.iter())
                .map(|t| (t.span.start as usize, t.span.end as usize))
                .filter(|(a, b)| from <= *a && *b <= to && !text[*a..*b].trim().is_empty())
                .collect();
            if tokens.is_empty() {
                continue;
            }
            let first = (i * 7 + k * 3) % tokens.len();
            let last = (first + k % 4).min(tokens.len() - 1);
            let (a, b) = (tokens[first].0, tokens[last].1);
            let old = &text[a..b];
            // How often it is there as whole words, counted another way: a
            // pattern with what may not stand beside it.
            let edge = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
            let mut times = 0;
            for at in (from..=to - old.len()).filter(|at| text.is_char_boundary(*at)) {
                if !text[at..].starts_with(old) {
                    continue;
                }
                let (left, right) = (&text[..at], &text[at + old.len()..]);
                let (l, r) = (left.chars().next_back(), right.chars().next());
                let (o, c) = (old.chars().next(), old.chars().next_back());
                let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
                let in_number = digit(o) && l == Some('.') && digit(left.chars().rev().nth(1))
                    || digit(c) && r == Some('.') && digit(right.chars().nth(1));
                if !(edge(o) && edge(l) || edge(c) && edge(r) || in_number) {
                    times += 1;
                }
            }
            let what = format!("{}: {}: {old}", p.display(), d.full);
            let now = swapped(&files, &d.full, old, "@@");
            match (times, now) {
                (1, now) => {
                    let want = format!("{}@@{}", &text[..a], &text[b..]);
                    assert_eq!(
                        now.unwrap_or_else(|e| panic!("{what}: {e}")),
                        want,
                        "{what}"
                    );
                    changed += 1;
                }
                (_, Err(e)) => {
                    assert!(
                        e.contains(&format!(" {times} times")),
                        "{times} {what}: {e}"
                    );
                    refused += 1;
                }
                (_, Ok(_)) => panic!("{what}: {times} of them, and one changed"),
            }
        }
    }
    println!("[{changed} changed, {refused} refused]");
    assert!(changed > 100 && refused > 50, "{changed}, {refused}");
}
