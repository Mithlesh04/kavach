// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Made-up projects: modules whose declarations use one another in every
//! way `use` allows (spec 10.2).

use std::collections::BTreeMap;

/// Numbers that are the same for the same seed (splitmix64).
pub struct Random(u64);

impl Random {
    pub fn new(seed: u64) -> Random {
        Random(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15))
    }

    pub fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % n as u64) as usize
    }

    pub fn of<'a, T>(&mut self, all: &'a [T]) -> &'a T {
        &all[self.below(all.len())]
    }
}

const MODULES: &[&str] = &[
    "orders",
    "money",
    "shop.cart",
    "shop.types",
    "shop",
    "bank.first",
    "bank.sales",
    "sales",
    "deep.er.down",
];
const LOWER: &[&str] = &[
    "total", "rate", "first", "orders", "money", "value", "limit", "cents", "sum_up",
    // A word of `std.tensor`, which comes in with it.
    "describe",
];
const UPPER: &[&str] = &["Order", "Money", "Item", "Kind", "Shape", "Point", "Named"];

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Const,
    Fn,
    Record,
    Union,
    Interface,
    Answers,
}

struct Made {
    module: usize,
    name: String,
    kind: Kind,
}

/// What one file writes.
#[derive(Default)]
struct File {
    /// Each `use`, and the names they bring.
    uses: Vec<String>,
    brought: BTreeMap<String, String>,
    code: String,
}

pub fn project(random: &mut Random) -> BTreeMap<String, String> {
    let mut modules: Vec<&str> = Vec::new();
    for _ in 0..3 + random.below(4) {
        let m = random.of(MODULES);
        if !modules.contains(m) {
            modules.push(m);
        }
    }
    let mut files: Vec<File> = (0..=modules.len()).map(|_| File::default()).collect();
    let mut made: Vec<Made> = Vec::new();
    for _ in 0..6 + random.below(10) {
        let module = random.below(modules.len());
        let kinds = [
            Kind::Const,
            Kind::Fn,
            Kind::Fn,
            Kind::Record,
            Kind::Union,
            Kind::Interface,
            Kind::Answers,
        ];
        let kind = *random.of(&kinds);
        let name = match kind {
            Kind::Const | Kind::Fn => random.of(LOWER),
            _ => random.of(UPPER),
        };
        let has = files[module].brought.contains_key(*name);
        if has || made.iter().any(|m| m.module == module && m.name == *name) {
            continue;
        }
        declare(random, &modules, &mut files, &made, (module, kind, name));
        made.push(Made {
            module,
            name: name.to_string(),
            kind,
        });
    }
    for (i, m) in modules.iter().enumerate() {
        files[i].code += &format!(
            "\nextend Int {{\n    pub fn {}(self) -> Int {{\n        self + {i}\n    }}\n}}\n",
            added(m)
        );
    }
    // `main` uses them all.
    let main = modules.len();
    let mut body = String::new();
    for i in 0..made.len() {
        if let Some(value) = value(random, &modules, &mut files, &made, main, i) {
            body += &format!("    print(`orders {{{value}}}`)\n");
        }
    }
    files[main].code = format!("fn main() {{\n{body}}}\n");
    let mut out = BTreeMap::new();
    for m in 0..modules.len() {
        if random.below(2) == 0 {
            let (path, code) = tests_of(random, &modules, &files, &made, m);
            out.insert(path, code);
        }
    }
    out.insert(
        "kavach.toml".to_string(),
        "[package]\nname = \"made\"\n".to_string(),
    );
    for (i, f) in files.iter().enumerate() {
        let path = modules
            .get(i)
            .map_or("main".to_string(), |m| m.replace('.', "/"));
        let between = if f.uses.is_empty() { "" } else { "\n" };
        let code = f.code.trim_start();
        out.insert(
            format!("src/{path}.kav"),
            format!("{}{between}{code}", f.uses.concat()),
        );
    }
    // Lines that end as Windows ends them, in one project of five.
    if random.below(5) == 0 {
        for text in out.values_mut() {
            *text = text.replace('\n', "\r\n");
        }
    }
    out
}

/// The tests of the module `m`, which may use its private names and have
/// `use`s of their own, as long as the module hasn't the same.
fn tests_of(
    random: &mut Random,
    modules: &[&str],
    files: &[File],
    made: &[Made],
    m: usize,
) -> (String, String) {
    let uses = files[m].uses.len();
    let mut with = vec![File {
        uses: files[m].uses.clone(),
        brought: files[m].brought.clone(),
        code: String::new(),
    }];
    with.resize_with(files.len().max(m + 1), File::default);
    with.swap(0, m);
    let mut body = String::new();
    for _ in 0..random.below(4) {
        let before = with[m].uses.clone();
        let Some(i) = (!made.is_empty()).then(|| random.below(made.len())) else {
            continue;
        };
        if let Some(value) = value(random, modules, &mut with, made, m, i) {
            // A name put into a list the module itself has would be lost.
            if with[m].uses[..uses] != before[..uses] {
                with[m].uses = before;
                continue;
            }
            body += &format!("    print(`{{{value}}}`)\n");
        }
    }
    let path = format!("src/{}.test.kav", modules[m].replace('.', "/"));
    let uses = with[m].uses[uses..].concat();
    (
        path,
        format!("{uses}\ntest `it holds` {{\n{body}    assert true\n}}\n"),
    )
}

/// The method that `module` adds to `Int`.
fn added(module: &str) -> String {
    format!("of_{}", module.replace('.', "_"))
}

fn declare(
    random: &mut Random,
    modules: &[&str],
    files: &mut [File],
    made: &[Made],
    (module, kind, name): (usize, Kind, &str),
) {
    let mut parts = vec![format!("{}", random.below(9) + 1)];
    for _ in 0..random.below(4) {
        if made.is_empty() {
            break;
        }
        let i = random.below(made.len());
        // A constant calls nothing.
        if kind == Kind::Const && made[i].kind != Kind::Const {
            continue;
        }
        parts.extend(value(random, modules, files, made, module, i));
    }
    // A module of the standard library, which each file brings in itself.
    if kind != Kind::Const && random.below(4) == 0 {
        let file = &mut files[module];
        let alias = *random.of(&["json", "js"]);
        let line = match alias {
            "js" => "use std.json as js\n".to_string(),
            _ => "use std.json\n".to_string(),
        };
        if !file.brought.contains_key(alias) {
            file.brought
                .insert(alias.to_string(), "std.json".to_string());
            file.uses.push(line);
        }
        parts.push(format!("{alias}.stringify(12).len()"));
    }
    // A method that another module adds to `Int`, or this one.
    if kind != Kind::Const && random.below(3) == 0 {
        let from = random.below(modules.len());
        let last = modules[from].rsplit('.').next().unwrap();
        let own = |word: &str| made.iter().any(|m| m.module == module && m.name == word);
        let known = files[module].brought.get(last);
        let free = known.is_none_or(|m| m == modules[from]) && !own(last) && name != last;
        if from == module || free {
            if from != module && known.is_none() {
                let file = &mut files[module];
                file.uses.push(format!("use {}\n", modules[from]));
                file.brought
                    .insert(last.to_string(), modules[from].to_string());
            }
            parts.push(format!("(2).{}()", added(modules[from])));
        }
    }
    let sum = parts.join(" + ");
    let docs = match random.below(3) {
        0 => format!("/// The {name}, as `orders.{name}` says.\n"),
        _ => String::new(),
    };
    let interface = (made.iter()).position(|m| m.kind == Kind::Interface);
    let code = match kind {
        Kind::Const => format!("const {name} = {sum}\n"),
        Kind::Fn => {
            format!("fn {name}(x: Int) -> Int {{\n    // {name} of orders\n    x + {sum}\n}}\n")
        }
        Kind::Record => format!(
            "type {name} {{\n    pub v: Int\n\n    pub fn get(self) -> Int {{\n        self.v + {sum}\n    }}\n}}\n"
        ),
        Kind::Union => format!("type {name} = Big(n: Int) | Small\n"),
        Kind::Interface => format!("interface {name} {{\n    fn got(self) -> Int\n}}\n"),
        Kind::Answers => {
            let of = interface.and_then(|i| named(random, modules, files, made, module, i));
            let of = of.map_or(String::new(), |i| format!(": {i}"));
            format!(
                "type {name}{of} {{\n    pub v: Int\n\n    pub fn got(self) -> Int {{\n        self.v * 2 + {sum}\n    }}\n}}\n"
            )
        }
    };
    files[module].code += &format!("\n{docs}pub {code}");
}

/// A whole number made with the `i`th declaration, in the file `here`.
fn value(
    random: &mut Random,
    modules: &[&str],
    files: &mut [File],
    made: &[Made],
    here: usize,
    i: usize,
) -> Option<String> {
    if made[i].kind == Kind::Interface {
        return None;
    }
    let n = named(random, modules, files, made, here, i)?;
    Some(match made[i].kind {
        Kind::Const => n,
        Kind::Fn => format!("{n}(1)"),
        Kind::Record => format!("{n}(v: 2).get()"),
        Kind::Answers => format!("{n}(v: 3).got()"),
        _ => format!("(match {n}.Big(n: 3) {{ {n}.Big(n) => n, {n}.Small => 0 }})"),
    })
}

/// How the file `here` names the `i`th declaration; it may get a `use`.
/// `None` where its name has another meaning already.
fn named(
    random: &mut Random,
    modules: &[&str],
    files: &mut [File],
    made: &[Made],
    here: usize,
    i: usize,
) -> Option<String> {
    let Made { module, name, .. } = &made[i];
    if *module == here {
        return Some(name.clone());
    }
    let (full, file) = (modules[*module], &mut files[here]);
    let last = full.rsplit('.').next().unwrap();
    let own = |word: &str| made.iter().any(|m| m.module == here && m.name == word);
    let small = |s: &str| s.to_lowercase();
    let (local, line, means, shown) = match random.below(5) {
        0 | 1 => (
            last.to_string(),
            format!("use {full}\n"),
            full.to_string(),
            format!("{last}.{name}"),
        ),
        2 => {
            let alias = format!("{last}_mod");
            (
                alias.clone(),
                format!("use {full} as {alias}\n"),
                full.to_string(),
                format!("{alias}.{name}"),
            )
        }
        3 => (
            name.clone(),
            format!("use {full}.{{{name}}}\n"),
            format!("{full}.{name}"),
            name.clone(),
        ),
        _ => {
            let is_type = name.starts_with(char::is_uppercase);
            let alias = if is_type {
                format!("{name}Too")
            } else {
                format!("{}_too", small(name))
            };
            (
                alias.clone(),
                format!("use {full}.{name} as {alias}\n"),
                format!("{full}.{name}"),
                alias,
            )
        }
    };
    if own(&local) {
        return None;
    }
    match file.brought.get(&local) {
        Some(known) if *known == means => {}
        Some(_) => return None,
        None => {
            // Into the list of an earlier `use` of the module, sometimes.
            let list = format!("use {full}.{{");
            let same = file.uses.iter_mut().find(|u| u.starts_with(&list));
            match same.filter(|_| line.starts_with(&list)) {
                Some(line) => *line = line.replace("}", &format!(", {name}}}")),
                None => file.uses.push(line),
            }
            file.brought.insert(local, means);
        }
    }
    Some(shown)
}
