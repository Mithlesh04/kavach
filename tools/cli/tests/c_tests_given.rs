// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `test … with Payments = FakePayments()` (spec 11.8) in tests that
//! reach C, which run in native code (11.2): the implementation answers
//! the capability's calls as it does in the interpreter.

use std::process::Command;

/// `seen` reaches C in `NATIVE`, and not in the interpreter's copy of
/// the program, so the same tests run in both engines.
const NATIVE: &str = "extern c \"c\" {
    fn llabs(n: Int) -> Int
}

fn seen(n: Int) -> Int {
    unsafe { llabs(n) }
}
";
const INTERPRETED: &str = "fn seen(n: Int) -> Int {
    if n < 0 { -n } else { n }
}
";

const PROGRAM: &str = "use prices.{Prices, PriceError, Shelf, Closed, price_of}

capability Orders {
    fn place(item: String, inout total: Int) -> Int ! PriceError
    fn cancel(id: Int) ! PriceError
}

type Counted: Orders {
    placed: Shared<Int>

    fn place(self, item: String, inout total: Int) -> Int ! PriceError uses Prices {
        total += try Prices.quote(item)
        self.placed.update(n => n + 1)
        self.placed.get()
    }

    fn cancel(self, id: Int) ! PriceError {
        if id > self.placed.get() {
            fail PriceError.Denied(reason: `no order {id}`)
        }
        print(`cancelled {id}`)
    }
}

fn open_shelf(base: Int) -> Shelf ! PriceError {
    if seen(base) == 0 {
        fail PriceError.Unknown
    }
    print(`shelf {base}`)
    Shelf(base: base)
}

test \"the value answers, in tasks too\" with Prices = Shelf(base: seen(-20)) {
    assert (try price_of(\"soda\")) == 24
    const unnamed = price_of(\"\") catch e => if e == PriceError.Unknown { -1 } else { -2 }
    assert unnamed == -1
    const job = spawn price_of(\"bread\")
    assert (try job.wait()) == 25
    const ahead = spawn cores price_of(\"tea\")
    assert (try ahead.wait()) == 23
}

test \"two implementations, worked out in order\" with Prices = (try open_shelf(1)), Orders = Counted(placed: Shared(0)) {
    print(`body {seen(-1)}`)
    let total = 0
    assert (try Orders.place(\"soda\", total)) == 1
    assert (try Orders.place(\"tea\", total)) == 2
    assert total == 9
    try Orders.cancel(2)
    Orders.cancel(3) catch e => print(`{e}`)
}

test \"another type of the same capability\" with Prices = Closed() {
    assert seen(-3) == 3
    const said = price_of(\"soda\") catch e => match e {
        PriceError.Denied(reason) => reason.len(),
        _ => 0,
    }
    assert said == 6
}

test \"an error of the value fails the test\" with Prices = (try open_shelf(0)) {
    print(\"never\")
}

test \"an error of the implementation fails the test\" with Prices = Closed() {
    print(seen(-8))
    print(try price_of(\"soda\"))
}

test \"return ends the test\" with Prices = Shelf(base: 1) {
    if seen(-1) == 1 {
        return
    }
    print(\"never\")
}
";

const PRICES: &str = "pub type PriceError = Unknown | Denied(reason: String)

pub capability Prices {
    fn quote(item: String) -> Int ! PriceError
}

pub type Shelf: Prices {
    pub base: Int

    fn quote(self, item: String) -> Int ! PriceError {
        if item == \"\" {
            fail PriceError.Unknown
        }
        self.base + item.len()
    }
}

pub type Closed: Prices {
    fn quote(self, item: String) -> Int ! PriceError {
        fail PriceError.Denied(reason: \"closed\")
    }
}

pub fn price_of(item: String) -> Int ! PriceError uses Prices {
    try Prices.quote(item)
}
";

/// `kavach test` on the program whose `seen` is `seen`.
fn report(name: &str, seen: &str) -> (String, Option<i32>) {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-given-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let write = |file: &str, text: &str| std::fs::write(dir.join(file), text).unwrap();
    write(
        "kavach.toml",
        "[package]\nname = \"given\"\nunsafe = true\n",
    );
    write("src/prices.kav", PRICES);
    let (uses, rest) = PROGRAM.split_once('\n').unwrap();
    let main = format!("{uses}\n\n{seen}{rest}\nfn main() {{\n}}\n");
    write("src/main.kav", &main);
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .arg("test")
        .arg(dir.join("src/main.kav"))
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let text = |b: &[u8]| String::from_utf8_lossy(b).replace("\r\n", "\n");
    let report = text(&out.stdout) + &text(&out.stderr);
    // The hand-written tests' part: the generated tests come after it.
    let end = report.find(" passed, ").unwrap_or(report.len());
    let end = report[end..].find('\n').map_or(report.len(), |n| end + n);
    (report[..end].to_string(), out.status.code())
}

#[test]
fn a_native_test_gives_implementations() {
    let (native, code) = report("native", NATIVE);
    let want = "✓ test \"the value answers, in tasks too\"
shelf 1
body 1
cancelled 2
Denied(reason: \"no order 3\")
✓ test \"two implementations, worked out in order\"
✓ test \"another type of the same capability\"
✗ test \"an error of the value fails the test\"
    failed with error Unknown
8
✗ test \"an error of the implementation fails the test\"
    failed with error Denied(reason: \"closed\")
✓ test \"return ends the test\"
4 passed, 2 failed";
    assert!(native.contains(want), "{native}");
    assert_eq!(code, Some(1), "{native}");
    let (interpreted, code) = report("interpreted", INTERPRETED);
    assert!(interpreted.contains(want), "{interpreted}");
    assert_eq!(code, Some(1), "{interpreted}");
}
