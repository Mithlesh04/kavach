// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach move` and `kavach delete` (spec 13.13) on made-up projects: the
//! program prints the same after every move, and a move that is refused
//! changes nothing.

mod moves_projects;

use moves_projects::{Random, project};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

fn kavach(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap();
    let text = [out.stdout, out.stderr].concat();
    (
        out.status.success(),
        String::from_utf8_lossy(&text).to_string(),
    )
}

/// What the program prints: every line it prints starts with `orders `. The
/// compiler's warnings name other lines after a move.
fn run(dir: &Path) -> (bool, String) {
    let (fine, text) = kavach(dir, &["run"]);
    if !fine {
        return (fine, text);
    }
    let lines = text.lines().filter(|l| l.starts_with("orders "));
    (fine, lines.map(|l| format!("{l}\n")).collect())
}

/// What a project's files hold, by path.
fn held(dir: &Path) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let mut folders = vec![dir.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for p in std::fs::read_dir(folder)
            .unwrap()
            .map(|e| e.unwrap().path())
        {
            let name = p
                .strip_prefix(dir)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            if p.is_dir() && !name.starts_with('.') {
                folders.push(p);
            } else if p.is_file() {
                out.insert(name, std::fs::read_to_string(&p).unwrap());
            }
        }
    }
    out
}

fn written(dir: &Path, files: &BTreeMap<String, String>) {
    let _ = std::fs::remove_dir_all(dir);
    for (name, text) in files {
        let path = dir.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
}

fn folder(name: &str) -> PathBuf {
    let dir =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("moves-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A move of a made-up project: what moves, and where to.
fn some_move(random: &mut Random, files: &BTreeMap<String, String>) -> (String, String) {
    const NEW: &[&str] = &[
        "fresh",
        "shop.extra",
        "deep.er.most",
        "json",
        "value",
        "first",
        "orders2",
        "shop",
        "bank.first",
    ];
    let modules: Vec<String> = (files.keys())
        .filter_map(|f| {
            Some(
                f.strip_prefix("src/")?
                    .strip_suffix(".kav")?
                    .replace('/', "."),
            )
        })
        .filter(|m| m != "main" && !m.ends_with(".test"))
        .collect();
    let module = random.of(&modules).clone();
    let path = |m: &str| format!("src/{}.kav", m.replace('.', "/"));
    let new = random.of(NEW).to_string();
    match random.below(10) {
        0 | 1 => (module, new),
        2 => (path(&module), path(&new)),
        3 if module.contains('.') => {
            let folder = module.split('.').next().unwrap();
            (
                format!("src/{folder}"),
                format!("src/{new}").replace('.', "/"),
            )
        }
        _ => {
            let text = &files[&path(&module)];
            let names: Vec<String> = (text.lines())
                .filter_map(|l| {
                    let l = l.strip_prefix("pub ").unwrap_or(l);
                    let rest = ["fn ", "type ", "const ", "interface "]
                        .iter()
                        .find_map(|k| l.strip_prefix(k))?;
                    let end = rest.find(|c: char| !c.is_alphanumeric() && c != '_')?;
                    Some(rest[..end].to_string())
                })
                .collect();
            if names.is_empty() {
                return (module, new);
            }
            let to = match random.below(4) {
                0 => new,
                _ => random.of(&modules).clone(),
            };
            (format!("{module}.{}", random.of(&names)), to)
        }
    }
}

/// Why a move may be refused.
const REASONS: &[&str] = &[
    "means a name already",
    // A constant that would have to go between two others.
    "isn't defined yet",
    "is inside",
    "which is something else in",
    "for something else",
    "rename it there first",
    "could be several",
    "already",
    // `use shop.first` where the moved module brings a `first` beside one.
    "is a module, not a value",
    // A rename: to the name of something that the code there can see.
    "pick another name",
    // A method that an interface asks for.
    "so it needs the method",
    "can have `main`",
    "not a function, so it can't be called",
    // A field and a method of one name, which an earlier rename made.
    "write which",
    "is a field and a method",
];

/// The command that renames a declaration, a field or a method.
fn some_rename(random: &mut Random, files: &BTreeMap<String, String>) -> Vec<String> {
    const NEW: &[&str] = &[
        "fresh", "json", "value", "first", "orders", "describe", "total", "shop", "x", "n", "get",
        "main", "group_by", "sum",
    ];
    let mut names: Vec<(String, bool)> = Vec::new();
    for (path, text) in files {
        let Some(m) = path
            .strip_prefix("src/")
            .and_then(|p| p.strip_suffix(".kav"))
        else {
            continue;
        };
        let (module, mut of) = (m.replace('/', "."), String::new());
        for line in text.lines() {
            let inner = line.starts_with(' ');
            let code = line.trim_start().trim_start_matches("pub ");
            let kinds = [
                "fn ",
                "type ",
                "const ",
                "let ",
                "for ",
                "interface ",
                "v: ",
            ];
            let Some(kind) = kinds.iter().find(|k| code.starts_with(**k)) else {
                if line.starts_with("extend") {
                    of.clear();
                }
                continue;
            };
            let rest = if *kind == "v: " {
                code
            } else {
                &code[kind.len()..]
            };
            let end = rest.find(|c: char| !c.is_alphanumeric() && c != '_');
            let name = &rest[..end.unwrap_or(rest.len())];
            let upper = name.starts_with(char::is_uppercase);
            match inner {
                true if !of.is_empty() => names.push((format!("{of}.{name}"), false)),
                true => {}
                false => {
                    of = format!("{module}.{name}");
                    if name != "main" {
                        names.push((of.clone(), upper));
                    }
                }
            }
        }
    }
    let (name, upper) = random.of(&names).clone();
    let new = *random.of(NEW);
    let new = match upper {
        true => format!("{}{}", new[..1].to_uppercase(), new[1..].replace('_', "")),
        false => new.to_string(),
    };
    vec!["rename".into(), name, new]
}

/// As many moves as `KAVACH_MOVES` says, 48 by default, each of a project
/// that earlier moves changed.
#[test]
fn a_program_does_the_same_after_every_move() {
    every("all", |random, files| {
        let (from, to) = some_move(random, files);
        vec!["mv".into(), from, to]
    });
}

/// As many renames, in the same way.
#[test]
fn a_program_does_the_same_after_every_rename() {
    every("renames", some_rename);
}

/// The command that adds a parameter to a function, or deletes the last one
/// that was added.
fn some_param(random: &mut Random, files: &BTreeMap<String, String>) -> Vec<String> {
    let added = |path: &str| -> Option<String> {
        let module = path.strip_prefix("src/")?.strip_suffix(".kav")?;
        Some(module.replace('/', "."))
    };
    let mut functions = Vec::new();
    for (path, text) in files {
        let Some(module) = added(path) else { continue };
        let mut of = String::new();
        for line in text.lines() {
            let code = line.trim_start().trim_start_matches("pub ");
            let word = |rest: &str| {
                let end = rest.find(|c: char| !c.is_alphanumeric() && c != '_');
                rest[..end.unwrap_or(rest.len())].to_string()
            };
            if line.is_empty() {
                continue;
            }
            match ["type ", "interface ", "extend "]
                .iter()
                .find_map(|k| code.strip_prefix(k))
            {
                Some(rest) => of = format!(".{}", word(rest)),
                None if !line.starts_with(' ') && !line.starts_with('}') => of.clear(),
                None => {}
            }
            if let Some(rest) = code.strip_prefix("fn ").filter(|r| !r.starts_with("main(")) {
                let owner = if line.starts_with(' ') {
                    of.as_str()
                } else {
                    ""
                };
                let name = format!("{module}{owner}.{}", word(rest));
                functions.push((name, line.contains("extra: Int")));
            }
        }
    }
    let (name, has) = random.of(&functions).clone();
    match has {
        true => vec!["delete".into(), format!("{name}.extra")],
        false => ["edit", "add-param", &name, "extra: Int", "4"]
            .map(String::from)
            .to_vec(),
    }
}

/// As many parameters, in the same way.
#[test]
fn a_program_does_the_same_with_another_parameter() {
    every("params", some_param);
}

type Some = fn(&mut Random, &BTreeMap<String, String>) -> Vec<String>;

fn every(name: &str, some: Some) {
    let count: usize = std::env::var("KAVACH_MOVES").map_or(48, |n| n.parse().unwrap());
    let workers = std::thread::available_parallelism().map_or(2, |n| n.get().min(44));
    let workers = if count <= 48 { 2 } else { workers };
    let home = folder(name);
    let made = &std::sync::atomic::AtomicUsize::new(0);
    let refused = &std::sync::Mutex::new(BTreeMap::<String, usize>::new());
    let wrong = &std::sync::Mutex::new(Vec::<String>::new());
    std::thread::scope(|scope| {
        for w in 0..workers {
            let home = &home;
            scope.spawn(move || {
                let dir = home.join(w.to_string());
                let mut left = count.div_ceil(workers);
                let mut seed = w as u64;
                while left > 0 {
                    seed += workers as u64;
                    let mut random = Random::new(seed);
                    let mut files = project(&mut random);
                    written(&dir, &files);
                    let (fine, before) = run(&dir);
                    // Its tests too.
                    let fine = fine && kavach(&dir, &["check"]).0;
                    // Some made-up names clash: that project is no program.
                    if !fine {
                        continue;
                    }
                    for _ in 0..left.min(8) {
                        left -= 1;
                        let asked = some(&mut random, &files);
                        let args: Vec<&str> = asked.iter().map(String::as_str).collect();
                        let (done, said) = kavach(&dir, &args);
                        let now = held(&dir);
                        let mut fault = None;
                        if done {
                            made.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            let (fine, after) = run(&dir);
                            let fine = fine && kavach(&dir, &["check"]).0;
                            if !fine || after != before {
                                fault = Some(format!("it prints other text:\n{after}"));
                            }
                        } else {
                            let why = REASONS.iter().find(|r| said.contains(**r));
                            match why {
                                Some(why) => {
                                    *refused.lock().unwrap().entry(why.to_string()).or_default() +=
                                        1
                                }
                                None => fault = Some("it is refused for no known reason".into()),
                            }
                            if now != files {
                                fault = Some("a refused move changed files".into());
                            }
                        }
                        if let Some(fault) = fault {
                            let mut text =
                                format!("seed {seed}: {}: {said}{fault}\n", asked.join(" "));
                            for (name, code) in &files {
                                text += &format!("--- {name}\n{code}");
                                if now.get(name) != Some(code) {
                                    text += &format!(
                                        "+++ now\n{}",
                                        now.get(name).map_or("gone\n", String::as_str)
                                    );
                                }
                            }
                            for (name, code) in now.iter().filter(|(n, _)| !files.contains_key(*n))
                            {
                                text += &format!("+++ {name}\n{code}");
                            }
                            wrong.lock().unwrap().push(text);
                            break;
                        }
                        files = now;
                    }
                }
            });
        }
    });
    let wrong = wrong.lock().unwrap();
    println!(
        "[{name}: {} made; refused: {:?}]",
        made.load(std::sync::atomic::Ordering::Relaxed),
        refused.lock().unwrap()
    );
    for w in wrong.iter() {
        println!("{}", w.lines().next().unwrap_or(""));
    }
    let shown: Vec<&str> = wrong.iter().take(40).map(String::as_str).collect();
    assert!(
        wrong.is_empty(),
        "{} wrong:\n{}",
        wrong.len(),
        shown.join("\n==========\n")
    );
    std::fs::remove_dir_all(home).unwrap();
}
