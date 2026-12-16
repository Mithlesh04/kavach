// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A panic about a secret shows `<secret>` for its values (spec 8.7).
//! Every kind of panic that shows a value is made from a made-up secret,
//! in a task each, so one program tries them all, in the interpreter,
//! with `run --native` and as an executable. The secret's digits are
//! looked for in all it writes, and each message is compared whole.

use std::path::PathBuf;
use std::process::Command;

/// In every made-up secret below.
const MARK: &str = "7731";

const VAULT: &str = "
type Vault {
    secret pin: Int
    secret small: Int8
    secret ratio: Float
    secret cost: Decimal<digits: 10, places: 2>
    secret huge: BigInt
    secret text: String
    secret xs: [Int]
    secret ages: {String: Int}
    secret money: Money
}

extend Int {
    fn narrow(self) -> Int8 {
        const held = self + 1
        Int8(held)
    }

    fn twice(self) -> Int {
        self - Int(self.narrow())
    }
}

fn squared(secret n: Int) -> secret Int {
    n * n * n
}

type Money: Add, Index<Int, Int> {
    amount: Int

    fn add(self, other: Money) -> Money {
        Money(amount: Int(Int8(self.amount + other.amount)))
    }

    fn index(self, key: Int) -> Int {
        [self.amount][key]
    }
}
";

/// Each panic: its code, with `v` the vault and `xs` a plain list, and
/// its message.
const PANICS: &[(&str, &str)] = &[
    ("Int8(v.pin)", "<secret> doesn't fit in Int8"),
    ("UInt8(v.pin + 1)", "<secret> doesn't fit in UInt8"),
    ("Int(v.ratio)", "<secret> doesn't fit in Int"),
    ("Int(v.huge)", "<secret> doesn't fit in Int"),
    ("Int8(v.cost)", "<secret> doesn't fit in Int8"),
    (
        "v.pin * v.pin * v.pin",
        "integer overflow: <secret> * <secret> doesn't fit in Int",
    ),
    (
        "v.pin ** 9",
        "integer overflow: <secret> ** <secret> doesn't fit in Int",
    ),
    (
        "v.small + 100",
        "integer overflow: <secret> + <secret> doesn't fit in Int8",
    ),
    (
        "squared(v.pin)",
        "integer overflow: <secret> * <secret> doesn't fit in Int",
    ),
    ("v.pin / (v.pin - v.pin)", "division by zero"),
    ("v.pin % (v.pin - v.pin)", "division by zero"),
    (
        "xs[v.pin]",
        "index <secret> is out of range: the list has <secret> items",
    ),
    (
        "v.xs[7]",
        "index <secret> is out of range: the list has <secret> items",
    ),
    ("v.pin.narrow()", "<secret> doesn't fit in Int8"),
    ("v.pin.twice()", "<secret> doesn't fit in Int8"),
    ("v.xs.map(x => Int8(x))", "<secret> doesn't fit in Int8"),
    (
        "v.xs.map(it => it ** 9)",
        "integer overflow: <secret> ** <secret> doesn't fit in Int",
    ),
    (
        "v.xs.sum(x => x) * v.pin * v.pin",
        "integer overflow: <secret> * <secret> doesn't fit in Int",
    ),
    ("Money(amount: 1) + v.money", "<secret> doesn't fit in Int8"),
    (
        "Money(amount: 1)[v.pin]",
        "index <secret> is out of range: the list has <secret> items",
    ),
    ("Char(v.pin)", "<secret> is not a character's code point"),
    (
        "v.text[v.pin]",
        "index <secret> is out of range: the text has <secret> characters",
    ),
    (
        "[v.xs[0], 9_223_372_036_854_775_807].sum(x => x)",
        "integer overflow: <secret> + <secret> doesn't fit in Int",
    ),
    (
        "v.pin ** Int(v.small - 100)",
        "<secret> ** <secret>: a whole number to a negative power isn't whole; use floats",
    ),
];

/// The program that runs every panic of `PANICS`, and after it `more`.
fn program(more: &str) -> String {
    let mut src = VAULT.to_string();
    for (i, (code, _)) in PANICS.iter().enumerate() {
        src += &format!("\nfn p{i}(v: Vault, xs: [Int]) {{\n    const _ = {code}\n}}\n");
    }
    src += "\nfn main() {
    const v = Vault(pin: 77317731, small: 77, ratio: 7731.7731e300, cost: 7731.77, huge: BigInt(7731) ** 99, text: \"MARK-7731\", xs: [77317731], ages: {\"MARK-7731\": 1}, money: Money(amount: 7731))
    const xs = [1, 2, 3]
";
    for i in 0..PANICS.len() {
        src += &format!("    (spawn p{i}(v, xs)).wait() catch e => print(e)\n");
    }
    src + more + "}\n"
}

/// What `src` writes, to standard output and to the error output, in
/// each engine.
fn run(name: &str, src: &str) -> Vec<(String, String)> {
    let modes = ["run", "native", "build"];
    let outs = modes.map(|mode| {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("kavach-secret-panics-{}", std::process::id()))
            .join(format!("{name}-{mode}"));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("p.kav"), src).unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_kavach"));
        command.current_dir(&dir);
        match mode {
            "run" => command.args(["run", "p.kav"]),
            "native" => command.args(["run", "--native", "p.kav"]),
            _ => {
                let exe = format!("p{}", std::env::consts::EXE_SUFFIX);
                let built = command.args(["build", "p.kav", "-o", &exe]).output();
                let built = built.unwrap();
                let why = String::from_utf8_lossy(&built.stderr).to_string();
                assert!(built.status.success(), "{name}: {why}");
                command = Command::new(dir.join(exe));
                command.current_dir(&dir)
            }
        };
        let out = command.output().unwrap();
        let text = |b: &[u8]| String::from_utf8_lossy(b).to_string();
        (text(&out.stdout), text(&out.stderr))
    });
    for (mode, (out, err)) in modes.iter().zip(&outs) {
        // Without the lines of the program a warning quotes: `12 | …`.
        let own = |l: &&str| {
            let l = l.trim_start_matches(|c: char| c == ' ' || c.is_ascii_digit());
            !l.starts_with('|')
        };
        let all: Vec<&str> = out.lines().chain(err.lines().filter(own)).collect();
        let all = all.join("\n");
        assert!(
            !all.contains(MARK),
            "{name}, {mode} shows the secret:\n{all}"
        );
    }
    outs.to_vec()
}

#[test]
fn every_panic_hides_the_secret() {
    let src = program("");
    let outs = run("tasks", &src);
    let line = |i: usize| {
        let start = src.find(&format!("fn p{i}(")).unwrap();
        src[..start].lines().count() + 2
    };
    let want: Vec<String> = (PANICS.iter().enumerate())
        .map(|(i, (_, message))| format!("panicked: {message} at p.kav:{}", line(i)))
        .collect();
    for (mode, (out, err)) in ["run", "native", "build"].iter().zip(&outs) {
        // The methods' panics are in the methods, lines of their own.
        let same = |want: &String, got: &str| {
            let place = |s: &str| s.rfind(" at p.kav:").unwrap_or(s.len());
            let inner = ["narrow()", "twice()", "squared(", "Money("];
            let i = want.rsplit(':').next().unwrap();
            let code = src.lines().nth(i.parse::<usize>().unwrap() - 1).unwrap();
            match inner.iter().any(|c| code.contains(c)) {
                true => want[..place(want)] == got[..place(got)],
                false => want == got,
            }
        };
        let got: Vec<&str> = out.lines().collect();
        let wrong: Vec<String> = (want.iter().enumerate())
            .filter(|(i, w)| !got.get(*i).is_some_and(|g| same(w, g)))
            .map(|(i, w)| format!("{}: wants {w}, got {:?}", PANICS[i].0, got.get(i)))
            .collect();
        assert!(wrong.is_empty(), "{mode}:\n{}\n{err}", wrong.join("\n"));
    }
}

/// `main`'s own panic, and statements whose checks aren't an expression's.
#[test]
fn a_panic_of_the_program_hides_the_secret() {
    let cases = [
        (
            "assign",
            "let n = v.small\n    n += 100",
            "integer overflow",
        ),
        (
            "cores",
            "on cores(Int(v.small) - 100) for i in 0..4 {\n        const _ = i\n    }",
            "but the count is <secret>",
        ),
        (
            "cores-value",
            "const _ = on cores(Int(v.small) - 100) [2, 1].sort()",
            "but the count is <secret>",
        ),
        (
            "size",
            "const short: String<max: 3> = v.text\n    const _ = short",
            "doesn't fit String<max: 3>",
        ),
        (
            "into",
            "let n = 100\n    n *= v.pin\n    n *= v.pin\n    n *= v.pin",
            "integer overflow",
        ),
        ("place", "let ys = [1]\n    ys[v.pin] = 2", "out of range"),
        ("drop", "let ys = v.xs\n    ys[5] += 1", "out of range"),
        ("key", "let m = v.ages\n    m[\"x\"] += 1", "no key"),
        ("range", "const s = v.xs[3:2:v.pin - v.pin]", "panic"),
        (
            "cost",
            "let c = v.cost\n    while true {\n        c = c * c\n    }",
            "overflow",
        ),
    ];
    for (name, code, kind) in cases {
        let src = format!(
            "{VAULT}\nfn main() {{\n    const v = Vault(pin: 77317731, small: 77, ratio: 1.5, cost: 7731.77, huge: BigInt(1), text: \"MARK-7731\", xs: [77317731], ages: {{\"MARK-7731\": 1}}, money: Money(amount: 7731))\n    {code}\n}}\n"
        );
        let outs = run(name, &src);
        for (_, err) in &outs {
            assert!(err.contains(kind), "{name}: {err}");
        }
    }
}

/// A panic on the same line that is about nothing secret keeps its
/// values, and so does one of a secret `reveal` made plain.
#[test]
fn other_panics_keep_their_values() {
    for (name, code, shown) in [
        (
            "other",
            "const n = [v.pin].len() + xs[8]",
            "index 8 is out of range: the list has 3 items",
        ),
        (
            "revealed",
            "const n = reveal(v.small) + 100",
            "integer overflow: 77 + 100",
        ),
    ] {
        let src = format!(
            "{VAULT}\nfn cut(n: Int) -> [Int] {{\n    (0..n).to_list()\n}}\n\nfn main() {{\n    const v = Vault(pin: 77317731, small: 77, ratio: 1.5, cost: 1.5, huge: BigInt(1), text: \"\", xs: [], ages: {{:}}, money: Money(amount: 1))\n    const xs = cut(3)\n    {code}\n}}\n"
        );
        for (_, err) in run(name, &src) {
            assert!(err.contains(shown), "{name}: {err}");
        }
    }
}
