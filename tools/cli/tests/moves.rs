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
];

/// As many moves as `KAVACH_MOVES` says, 48 by default, each of a project
/// that earlier moves changed.
#[test]
fn a_program_does_the_same_after_every_move() {
    let count: usize = std::env::var("KAVACH_MOVES").map_or(48, |n| n.parse().unwrap());
    let workers = std::thread::available_parallelism().map_or(2, |n| n.get().min(44));
    let workers = if count <= 48 { 2 } else { workers };
    let home = folder("all");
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
                    // Some made-up names clash: that project is no program.
                    if !fine {
                        continue;
                    }
                    for _ in 0..left.min(8) {
                        left -= 1;
                        let (from, to) = some_move(&mut random, &files);
                        let (done, said) = kavach(&dir, &["mv", &from, &to]);
                        let now = held(&dir);
                        let mut fault = None;
                        if done {
                            made.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            let (fine, after) = run(&dir);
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
                            let mut text = format!("seed {seed}: mv {from} {to}: {said}{fault}\n");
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
        "[{} moves made; refused: {:?}]",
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
