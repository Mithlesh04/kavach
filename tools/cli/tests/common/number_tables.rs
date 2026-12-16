// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! For `number_pairs.rs`: the tables of spec 2.1 read from the spec, the
//! operands tried, the value each operation gives, and running a program
//! in every engine.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The names that stand for several types in the tables.
pub const CLASS: [&str; 2] = ["Int8", "Decimal"];

/// A table of spec 2.1: its columns, and each row with its cells.
pub struct Table {
    columns: Vec<String>,
    rows: Vec<(String, Vec<String>)>,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

impl Table {
    /// The table whose first heading starts with `first`.
    pub fn read(first: &str) -> Table {
        let path = root().join("docs/spec/02-types/01-built-in-types.md");
        let spec = std::fs::read_to_string(path).expect("the spec");
        let cells = |l: &str| -> Vec<String> {
            l.trim_matches('|')
                .split('|')
                .map(|c| c.trim().trim_matches('`').to_string())
                .collect()
        };
        let mut lines = (spec.lines()).skip_while(|l| !l.starts_with(&format!("| {first} \\")));
        let columns = cells(lines.next().expect("the table"))[1..].to_vec();
        let rows: Vec<_> = (lines.skip(1).take_while(|l| l.starts_with('|')))
            .map(|l| {
                let mut c = cells(l);
                (c.remove(0), c)
            })
            .collect();
        assert!(columns.len() >= 6 && rows.len() >= 8, "{columns:?}");
        Table { columns, rows }
    }

    pub fn cell(&self, row: &str, column: &str) -> &str {
        let c = self.columns.iter().position(|c| c == column);
        let r = self.rows.iter().find(|(r, _)| r == row);
        &r.unwrap_or_else(|| panic!("no row {row}")).1[c.expect("a column")]
    }
}

/// A number on one side: written in the source, or held in a variable.
#[derive(Clone)]
pub struct Operand {
    /// Its row and column in the tables.
    pub class: &'static str,
    /// A variable's type; `None` for a written number.
    pub ty: Option<&'static str>,
}

/// Both written numbers, and a variable of each number type.
pub fn operands() -> Vec<Operand> {
    let sized = [
        "Int8",
        "Int16",
        "Int32",
        "UInt8",
        "UInt16",
        "UInt32",
        "UInt64",
        "Int<bits: 12>",
        "UInt<bits: 100>",
        "Int<range: 0..=1000>",
    ];
    let one = |class, ty| Operand { class, ty };
    let mut all = vec![one("2", None), one("2.5", None), one("Int", Some("Int"))];
    all.extend(sized.map(|t| one("Int8", Some(t))));
    for t in ["Float", "Float32", "Decimal", "BigInt"] {
        all.push(one(t, Some(t)));
    }
    all.push(one("Decimal", Some("Decimal<digits: 10, places: 2>")));
    all
}

impl Operand {
    /// Its name in a failure: `Int8`, or `2 written`.
    pub fn name(&self) -> String {
        self.ty
            .map_or(format!("{} written", self.class), str::to_string)
    }

    /// Its type as a message names it.
    pub fn type_name(&self) -> &'static str {
        match (self.ty, self.class) {
            (Some(t), _) => t,
            (_, "2.5") => "Float",
            _ => "Int",
        }
    }

    fn fraction(&self) -> bool {
        self.class == "2.5" || self.class.starts_with("Float") || self.class == "Decimal"
    }

    /// Its value on the left (`l`) or the right of `op`: small, and
    /// exact in every type; for `**`, with an exact result.
    pub fn number(&self, side: &str, op: &str) -> f64 {
        match (side, op, self.fraction()) {
            ("l", "**", false) => 4.0,
            ("l", "**", true) => 2.25,
            ("l", _, false) => 6.0,
            ("l", _, true) => 7.5,
            (_, "**", true) => 0.5,
            (_, _, true) => 2.5,
            _ => 2.0,
        }
    }

    /// That value written.
    pub fn written(&self, side: &str, op: &str) -> String {
        format!("{}", self.number(side, op))
    }

    /// Its code in an expression: a variable's name, or the number.
    pub fn text(&self, side: &str, op: &str) -> String {
        match (self.ty, self.class) {
            (Some(_), _) => side.to_string(),
            (_, "1 + 1") => "1 + 1".to_string(),
            _ => self.written(side, op),
        }
    }

    /// `v` as a value of this type prints it.
    pub fn shown(&self, v: f64) -> String {
        match self.class.starts_with("Float") {
            true => format!("{v:?}"),
            false => format!("{v}"),
        }
    }
}

/// What `l op r` prints, worked out here as a `gives`.
pub fn value(gives: &str, l: &Operand, op: &str, r: &Operand) -> String {
    let (a, b) = (l.number("l", op), r.number("r", op));
    macro_rules! work {
        ($a:expr, $b:expr, $pow:expr) => {
            match op {
                "+" => $a + $b,
                "-" => $a - $b,
                "*" => $a * $b,
                "/" => $a / $b,
                "%" => $a % $b,
                _ => $pow,
            }
        };
    }
    if gives == "Float" {
        return format!("{:?}", work!(a, b, a.powf(b)));
    }
    if gives == "Float32" {
        let (a, b) = (a as f32, b as f32);
        return format!("{:?}", work!(a, b, a.powf(b)));
    }
    if gives.starts_with("Decimal") {
        // The places of each side, and what each operator keeps (2.1).
        let places = |o: &Operand| usize::from(o.fraction());
        let v = work!(a, b, f64::NAN);
        return match op {
            "/" => format!("{v}"),
            "*" => format!("{v:.*}", places(l) + places(r)),
            _ => format!("{v:.*}", places(l).max(places(r))),
        };
    }
    let (a, b) = (a as i64, b as i64);
    work!(a, b, a.pow(b as u32)).to_string()
}

/// The errors of `src`: each one's line, code and text.
pub fn errors(src: &str) -> Vec<(usize, &'static str, String)> {
    let c = kavach_driver::compile(src, "case.kav", kavach_driver::Options::default());
    (c.messages.iter())
        .filter(|m| m.severity == kavach_driver::Severity::Error)
        .map(|m| (c.shown_location(m.span.start).1, m.code, m.text.clone()))
        .collect()
}

/// The expression message `text` says to write in place of `l op r`.
pub fn code_of(text: &str, l: &str, op: &str) -> Option<String> {
    let last = text.rsplit('`').nth(1)?;
    if [
        "Convert it",
        "Convert the whole number",
        "Convert the range",
        "Divide as",
        "round once",
        "Work it out in `Decimal`s: `",
        "compare them as",
    ]
    .iter()
    .any(|s| text.contains(s))
    {
        return Some(last.to_string());
    }
    text.contains("convert with `")
        .then(|| format!("{l} {op} {last}"))
}

fn kavach() -> Command {
    Command::new(env!("CARGO_BIN_EXE_kavach"))
}

fn output(c: &mut Command) -> String {
    let out = c.output().expect("it starts");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{c:?}: {err}");
    String::from_utf8(out.stdout)
        .expect("text")
        .replace('\r', "")
}

fn folder() -> PathBuf {
    use std::sync::atomic::{AtomicU32, Ordering};
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let name = format!("kavach-number-pairs-{}-{n}", std::process::id());
    let dir = std::env::temp_dir().join(name);
    std::fs::create_dir_all(&dir).expect("a folder");
    dir
}

/// What `src` prints in the interpreter.
pub fn interpret(src: &str) -> String {
    let dir = folder();
    let file = dir.join("case.kav");
    std::fs::write(&file, src).expect("written");
    let out = output(kavach().arg("run").arg(&file));
    let _ = std::fs::remove_dir_all(dir);
    out
}

/// Part of a program: its declarations, the call `main` makes, and what
/// that prints.
pub type Part = (String, String, String);

/// Checks that `parts` print what they should in the interpreter, with
/// Cranelift and with LLVM, in programs of at most 400 lines (the
/// compiler takes 500, spec 12.1).
pub fn run_everywhere(parts: &[Part]) {
    let mut programs = vec![(String::new(), String::new(), String::new())];
    let mut lines = 0;
    for (code, call, want) in parts {
        let more = code.lines().count() + 1;
        if lines + more > 400 {
            programs.push(Default::default());
            lines = 0;
        }
        lines += more;
        let last = programs.last_mut().expect("a program");
        last.0 += code;
        last.1 += &format!("    {call}\n");
        last.2 += want;
    }
    std::thread::scope(|s| {
        for (code, calls, want) in &programs {
            s.spawn(move || run_one(&format!("{code}fn main() {{\n{calls}}}\n"), want));
        }
    });
}

fn run_one(src: &str, want: &str) {
    let same = |how: &str, got: &str| {
        let differs = (got.lines().zip(want.lines()).enumerate()).find(|(_, (g, w))| g != w);
        assert!(
            differs.is_none() && got.lines().count() == want.lines().count(),
            "{how}: {differs:?}\n{src}"
        );
    };
    same("interpreter", &interpret(src));
    let dir = folder();
    let file = dir.join("case.kav");
    std::fs::write(&file, src).expect("written");
    for backend in ["cranelift", "llvm"] {
        let exe = dir.join(format!("{backend}{}", std::env::consts::EXE_SUFFIX));
        output(
            (kavach().env("KAVACH_BACKEND", backend))
                .arg("build")
                .arg(&file)
                .arg("-o")
                .arg(&exe),
        );
        same(backend, &output(&mut Command::new(&exe)));
    }
    let _ = std::fs::remove_dir_all(dir);
}
