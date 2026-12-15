// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach build --lib --bind <language>` (spec 10.10, decision 0221):
//! each language calls one library through the bindings written for it,
//! with numbers, text, errors, a panic caught as an error, records,
//! lists and dicts crossing as JSON, and records of numbers by value as C
//! structs (decision 0228). Each program prints the same lines; Java and
//! Rust, which have no JSON of their own, print JSON as text.

use std::path::{Path, PathBuf};
use std::process::Command;

const LIBRARY: &str = "/// The area of a rectangle.
pub(out) fn area(width: Float, height: Float) -> Float {
    width * height
}

pub(out) fn greet(name: String) -> String {
    `hello {name}`
}

pub(out) fn is_even(n: Int32) -> Bool {
    n % 2 == 0
}

pub type AgeError = Negative | TooOld(age: Int)

pub(out) fn check_age(age: Int) -> Int ! AgeError {
    if age < 0 {
        fail AgeError.Negative
    }
    if age > 150 {
        fail AgeError.TooOld(age: age)
    }
    age
}

pub(out) fn label(age: Int) -> String ! AgeError {
    const a = try check_age(age)
    `age {a}`
}

/// The item at `at`; past the end, a panic.
pub(out) fn pick(xs: [Int], at: Int) -> Int ! AgeError {
    if at < 0 {
        fail AgeError.Negative
    }
    xs[at]
}

pub type Item {
    name: String
    price: Int
}

pub type Order {
    items: [Item]
    text: String? as \"note\"
}

pub(out) fn total(order: Order) -> Int {
    order.items.sum(i => i.price)
}

pub(out) fn cheap(items: [Item], under: Int) -> [Item] {
    items.filter(i => i.price < under)
}

pub(out) fn prices(items: [Item]) -> {String: Int} {
    let m: {String: Int} = {:}
    for i in items {
        m[i.name] = i.price
    }
    m
}

pub type Point {
    x: Float
    y: Float
}

pub type Frame {
    corner: Point
    size: Point
    shown: Bool
    depth: Int32
}

pub(out) fn mid(a: Point, b: Point) -> Point {
    Point(x: (a.x + b.x) / 2.0, y: (a.y + b.y) / 2.0)
}

pub(out) fn moved(f: Frame, by: Float) -> Frame {
    const corner = Point(x: f.corner.x + by, y: f.corner.y + by)
    Frame(corner: corner, size: f.size, shown: not f.shown, depth: f.depth + 1)
}

pub(out) fn grown(f: Frame, by: Float) -> Frame ! AgeError {
    if by < 0.0 {
        fail AgeError.Negative
    }
    const size = Point(x: f.size.x * by, y: f.size.y * by)
    Frame(corner: f.corner, size: size, shown: f.shown, depth: f.depth)
}
";

const SAID: &str = "area 7\ngreet hello Zoë\neven no yes\nage 30\n\
error AgeError TooOld TooOld(age: 200)\nlabel age 40\npick 20\npanic Panicked yes\n\
total 7\ncheap 1 tea\nprices 3 4\nmid 2 3\nmoved 11 no 8\ngrown 4 6\ngrown Negative\nafter 6\n";

/// Builds the library with bindings for `lang` into a folder of its own,
/// writes `files` there, runs `run` in it and checks it printed `said`.
fn check(lang: &str, files: &[(&str, &str)], run: &[&str], said: &str) {
    check_with("llvm", lang, files, run, said);
}

/// As `check`, the library built with `backend`.
fn check_with(backend: &str, lang: &str, files: &[(&str, &str)], run: &[&str], said: &str) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "kavach-bind-{lang}-{backend}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("kavach.toml"), "[package]\nname = \"shop\"\n").unwrap();
    std::fs::write(dir.join("src/lib.kav"), LIBRARY).unwrap();
    let out = dir.join("out");
    let built = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .env("KAVACH_BACKEND", backend)
        .args(["build", "--lib", "--bind", lang, "src/lib.kav", "-o", "out"])
        .current_dir(&dir)
        .output()
        .unwrap();
    let told = String::from_utf8_lossy(&built.stderr);
    assert!(built.status.success(), "{lang}: {told}");
    for (name, text) in files {
        let path = out.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    let ran = Command::new(run[0])
        .args(&run[1..])
        .current_dir(&out)
        .env("LD_LIBRARY_PATH", &out)
        .env("NODE_PATH", node_path())
        .env("DOTNET_CLI_TELEMETRY_OPTOUT", "1")
        .env("DOTNET_NOLOGO", "1")
        .env("DOTNET_SKIP_WORKLOAD_INTEGRITY_CHECK", "1")
        .output()
        .unwrap_or_else(|e| panic!("{lang}: `{}` is needed to run this test: {e}", run[0]));
    let stdout = String::from_utf8_lossy(&ran.stdout).replace("\r\n", "\n");
    let stderr = String::from_utf8_lossy(&ran.stderr);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(stdout, said, "{lang}: {stderr}");
}

/// Where npm keeps packages installed with `-g`, for `koffi`.
fn node_path() -> PathBuf {
    let npm = if cfg!(windows) { "npm.cmd" } else { "npm" };
    Command::new(npm)
        .args(["root", "-g"])
        .output()
        .map(|o| PathBuf::from(String::from_utf8_lossy(&o.stdout).trim()))
        .unwrap_or_default()
}

const PYTHON: &str = r#"import sys
sys.stdout.reconfigure(encoding="utf-8")
sys.path.insert(0, ".")
import shop
yn = lambda b: "yes" if b else "no"
print("area", int(shop.area(2.0, 3.5)))
print("greet", shop.greet("Zoë"))
print("even", yn(shop.is_even(7)), yn(shop.is_even(-4)))
print("age", shop.check_age(30))
try:
    shop.check_age(200)
except shop.KavachError as e:
    print("error", type(e).__name__, e.variant, e)
print("label", shop.label(40))
print("pick", shop.pick([10, 20, 30], 1))
try:
    shop.pick([10, 20, 30], 5)
except shop.Panicked as e:
    print("panic", type(e).__name__, yn(str(e).startswith("panicked: index 5")))
items = [{"name": "tea", "price": 3}, {"name": "cake", "price": 4}]
print("total", shop.total({"items": items, "note": None}))
c = shop.cheap(items, 4)
print("cheap", len(c), c[0]["name"])
p = shop.prices(items)
print("prices", p["tea"], p["cake"])
P = shop.Point
m = shop.mid(P(1.0, 2.0), P(3.0, 4.0))
print("mid", int(m.x), int(m.y))
f = shop.Frame(P(1.0, 1.0), P(2.0, 3.0), True, 7)
g = shop.moved(f, 10.0)
print("moved", int(g.corner.x), yn(g.shown), g.depth)
h = shop.grown(f, 2.0)
print("grown", int(h.size.x), int(h.size.y))
try:
    shop.grown(f, -1.0)
except shop.AgeError as e:
    print("grown", e.variant)
print("after", int(shop.area(2.0, 3.0)))
"#;

#[test]
fn python_calls_a_library_through_its_bindings() {
    let python = if cfg!(windows) { "python" } else { "python3" };
    check(
        "python",
        &[("main.py", PYTHON)],
        &[python, "-I", "main.py"],
        SAID,
    );
}

/// Through Cranelift, whose code can't unwind, a panic ends the process
/// (decision 0221): the same calls but that one.
#[test]
fn python_calls_a_library_built_with_cranelift() {
    let python = if cfg!(windows) { "python" } else { "python3" };
    let start = PYTHON.find("try:\n    shop.pick").unwrap();
    let end = PYTHON.find("items = ").unwrap();
    let program = format!("{}{}", &PYTHON[..start], &PYTHON[end..]);
    let said = SAID.replace("panic Panicked yes\n", "");
    let run = [python, "-I", "main.py"];
    check_with("cranelift", "python", &[("main.py", &program)], &run, &said);
}

#[cfg(unix)]
const NODE: &str = r#"const shop = require('./shop.js');
const yn = (b) => (b ? 'yes' : 'no');
console.log('area', Math.trunc(shop.area(2.0, 3.5)));
console.log('greet', shop.greet('Zoë'));
console.log('even', yn(shop.isEven(7)), yn(shop.isEven(-4)));
console.log('age', String(shop.checkAge(30)));
try { shop.checkAge(200); } catch (e) { console.log('error', e.constructor.name, e.variant, e.message); }
console.log('label', shop.label(40));
console.log('pick', String(shop.pick([10, 20, 30], 1)));
try { shop.pick([10, 20, 30], 5); } catch (e) {
  console.log('panic', e.constructor.name, yn(e.message.startsWith('panicked: index 5')));
}
const items = [{ name: 'tea', price: 3 }, { name: 'cake', price: 4 }];
console.log('total', String(shop.total({ items, note: null })));
const c = shop.cheap(items, 4);
console.log('cheap', c.length, c[0].name);
const p = shop.prices(items);
console.log('prices', p.tea, p.cake);
const m = shop.mid({ x: 1, y: 2 }, { x: 3, y: 4 });
console.log('mid', m.x, m.y);
const f = { corner: { x: 1, y: 1 }, size: { x: 2, y: 3 }, shown: true, depth: 7 };
const g = shop.moved(f, 10);
console.log('moved', g.corner.x, yn(g.shown), g.depth);
const h = shop.grown(f, 2);
console.log('grown', h.size.x, h.size.y);
try { shop.grown(f, -1); } catch (e) { console.log('grown', e.variant); }
console.log('after', Math.trunc(shop.area(2.0, 3.0)));
"#;

#[test]
#[cfg(unix)]
fn node_calls_a_library_through_its_bindings() {
    check("node", &[("main.js", NODE)], &["node", "main.js"], SAID);
}

#[cfg(unix)]
const GO: &str = r#"package main

import (
	"errors"
	"fmt"
	"shop"
	"strings"
)

func yn(b bool) string {
	if b {
		return "yes"
	}
	return "no"
}

func main() {
	fmt.Println("area", int(shop.Area(2.0, 3.5)))
	fmt.Println("greet", shop.Greet("Zoë"))
	fmt.Println("even", yn(shop.IsEven(7)), yn(shop.IsEven(-4)))
	a, _ := shop.CheckAge(30)
	fmt.Println("age", a)
	var e *shop.Error
	_, err := shop.CheckAge(200)
	errors.As(err, &e)
	fmt.Println("error", e.Type, e.Variant, e.Text)
	l, _ := shop.Label(40)
	fmt.Println("label", l)
	n, _ := shop.Pick([]int{10, 20, 30}, 1)
	fmt.Println("pick", n)
	_, err = shop.Pick([]int{10, 20, 30}, 5)
	errors.As(err, &e)
	fmt.Println("panic", e.Type, yn(strings.HasPrefix(e.Text, "panicked: index 5")))
	items := []map[string]any{{"name": "tea", "price": 3}, {"name": "cake", "price": 4}}
	fmt.Println("total", shop.Total(map[string]any{"items": items, "note": nil}))
	c := shop.Cheap(items, 4).([]any)
	fmt.Println("cheap", len(c), c[0].(map[string]any)["name"])
	p := shop.Prices(items).(map[string]any)
	fmt.Println("prices", p["tea"], p["cake"])
	m := shop.Mid(shop.Point{X: 1, Y: 2}, shop.Point{X: 3, Y: 4})
	fmt.Println("mid", m.X, m.Y)
	f := shop.Frame{Corner: shop.Point{X: 1, Y: 1}, Size: shop.Point{X: 2, Y: 3}, Shown: true, Depth: 7}
	g := shop.Moved(f, 10)
	fmt.Println("moved", g.Corner.X, yn(g.Shown), g.Depth)
	h, _ := shop.Grown(f, 2)
	fmt.Println("grown", h.Size.X, h.Size.Y)
	_, err = shop.Grown(f, -1)
	errors.As(err, &e)
	fmt.Println("grown", e.Variant)
	fmt.Println("after", int(shop.Area(2.0, 3.0)))
}
"#;

#[test]
#[cfg(unix)]
fn go_calls_a_library_through_its_bindings() {
    let files = [("go.mod", "module shop\n\ngo 1.21\n"), ("cmd/main.go", GO)];
    check("go", &files, &["go", "run", "./cmd"], SAID);
}

#[cfg(unix)]
const CSHARP: &str = r#"using System;
using System.Collections.Generic;
using Kavach;

Console.OutputEncoding = System.Text.Encoding.UTF8;
Console.WriteLine($"area {(int)Shop.Area(2.0, 3.5)}");
Console.WriteLine($"greet {Shop.Greet("Zoë")}");
Console.WriteLine($"even {Yn(Shop.IsEven(7))} {Yn(Shop.IsEven(-4))}");
Console.WriteLine($"age {Shop.CheckAge(30)}");
try { Shop.CheckAge(200); }
catch (Shop.KavachException e) { Console.WriteLine($"error {e.GetType().Name} {e.Variant} {e.Message}"); }
Console.WriteLine($"label {Shop.Label(40)}");
Console.WriteLine($"pick {Shop.Pick(new[] { 10, 20, 30 }, 1)}");
try { Shop.Pick(new[] { 10, 20, 30 }, 5); }
catch (Shop.Panicked e) { Console.WriteLine($"panic {e.GetType().Name} {Yn(e.Message.StartsWith("panicked: index 5"))}"); }
var items = new[] {
    new Dictionary<string, object> { ["name"] = "tea", ["price"] = 3 },
    new Dictionary<string, object> { ["name"] = "cake", ["price"] = 4 },
};
Console.WriteLine($"total {Shop.Total(new Dictionary<string, object?> { ["items"] = items, ["note"] = null })}");
var c = Shop.Cheap(items, 4)!.AsArray();
Console.WriteLine($"cheap {c.Count} {c[0]!["name"]}");
var p = Shop.Prices(items)!;
Console.WriteLine($"prices {p["tea"]} {p["cake"]}");
var m = Shop.Mid(new Shop.Point { X = 1, Y = 2 }, new Shop.Point { X = 3, Y = 4 });
Console.WriteLine($"mid {m.X} {m.Y}");
var f = new Shop.Frame { Corner = new Shop.Point { X = 1, Y = 1 }, Size = new Shop.Point { X = 2, Y = 3 }, Shown = true, Depth = 7 };
var g = Shop.Moved(f, 10);
Console.WriteLine($"moved {g.Corner.X} {Yn(g.Shown)} {g.Depth}");
var h = Shop.Grown(f, 2);
Console.WriteLine($"grown {h.Size.X} {h.Size.Y}");
try { Shop.Grown(f, -1); } catch (Shop.AgeError e) { Console.WriteLine($"grown {e.Variant}"); }
Console.WriteLine($"after {(int)Shop.Area(2.0, 3.0)}");

static string Yn(bool b) => b ? "yes" : "no";
"#;

#[test]
#[cfg(unix)]
fn csharp_calls_a_library_through_its_bindings() {
    let version = Command::new("dotnet").arg("--version").output();
    let version = version.map(|o| String::from_utf8_lossy(&o.stdout).to_string());
    let major = version.unwrap_or_default();
    let major = major.split('.').next().unwrap_or("8").trim();
    let project = format!(
        "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    <OutputType>Exe</OutputType>\n    \
         <TargetFramework>net{major}.0</TargetFramework>\n    <Nullable>enable</Nullable>\n  </PropertyGroup>\n</Project>\n"
    );
    let files = [("app.csproj", project.as_str()), ("Program.cs", CSHARP)];
    check(
        "csharp",
        &files,
        &["dotnet", "run", "--project", "app.csproj"],
        SAID,
    );
}

#[cfg(unix)]
const JAVA: &str = r#"public class Main {
    static String yn(boolean b) { return b ? "yes" : "no"; }

    public static void main(String[] args) {
        System.out.println("area " + (int) Shop.area(2.0, 3.5));
        System.out.println("greet " + Shop.greet("Zoë"));
        System.out.println("even " + yn(Shop.isEven(7)) + " " + yn(Shop.isEven(-4)));
        System.out.println("age " + Shop.checkAge(30));
        try { Shop.checkAge(200); } catch (Shop.KavachException e) {
            System.out.println("error " + e.getClass().getSimpleName() + " " + e.variant + " " + e.getMessage());
        }
        System.out.println("label " + Shop.label(40));
        System.out.println("pick " + Shop.pick("[10,20,30]", 1));
        try { Shop.pick("[10,20,30]", 5); } catch (Shop.Panicked e) {
            System.out.println("panic " + e.getClass().getSimpleName() + " " + yn(e.getMessage().startsWith("panicked: index 5")));
        }
        String items = "[{\"name\":\"tea\",\"price\":3},{\"name\":\"cake\",\"price\":4}]";
        System.out.println("total " + Shop.total("{\"items\":" + items + ",\"note\":null}"));
        System.out.println("cheap " + Shop.cheap(items, 4));
        System.out.println("prices " + Shop.prices(items));
        Shop.Point m = Shop.mid(new Shop.Point(1, 2), new Shop.Point(3, 4));
        System.out.println("mid " + (int) m.x() + " " + (int) m.y());
        Shop.Frame f = new Shop.Frame(new Shop.Point(1, 1), new Shop.Point(2, 3), true, 7);
        Shop.Frame g = Shop.moved(f, 10);
        System.out.println("moved " + (int) g.corner().x() + " " + yn(g.shown()) + " " + g.depth());
        Shop.Frame h = Shop.grown(f, 2);
        System.out.println("grown " + (int) h.size().x() + " " + (int) h.size().y());
        try { Shop.grown(f, -1); } catch (Shop.AgeError e) { System.out.println("grown " + e.variant); }
        System.out.println("after " + (int) Shop.area(2.0, 3.0));
    }
}
"#;

/// What Java and Rust print: JSON as text.
#[cfg(unix)]
fn said_as_text() -> String {
    SAID.replace("cheap 1 tea", r#"cheap [{"name":"tea","price":3}]"#)
        .replace("prices 3 4", r#"prices {"tea":3,"cake":4}"#)
}

#[test]
#[cfg(unix)]
fn java_calls_a_library_through_its_bindings() {
    let said = said_as_text();
    let run = "javac -encoding UTF-8 -d classes Shop.java Main.java && \
               java --enable-native-access=ALL-UNNAMED -Dstdout.encoding=UTF-8 -cp classes Main";
    check("java", &[("Main.java", JAVA)], &["sh", "-c", run], &said);
}

#[cfg(unix)]
const RUST: &str = r##"mod shop;

fn yn(b: bool) -> &'static str {
    if b { "yes" } else { "no" }
}

fn main() {
    println!("area {}", shop::area(2.0, 3.5) as i64);
    println!("greet {}", shop::greet("Zoë"));
    println!("even {} {}", yn(shop::is_even(7)), yn(shop::is_even(-4)));
    println!("age {}", shop::check_age(30).unwrap());
    let e = shop::check_age(200).unwrap_err();
    println!("error {} {} {e}", e.kind, e.variant);
    println!("label {}", shop::label(40).unwrap());
    println!("pick {}", shop::pick("[10,20,30]", 1).unwrap());
    let e = shop::pick("[10,20,30]", 5).unwrap_err();
    println!("panic {} {}", e.kind, yn(e.text.starts_with("panicked: index 5")));
    let items = r#"[{"name":"tea","price":3},{"name":"cake","price":4}]"#;
    println!("total {}", shop::total(&format!(r#"{{"items":{items},"note":null}}"#)));
    println!("cheap {}", shop::cheap(items, 4));
    println!("prices {}", shop::prices(items));
    let m = shop::mid(shop::Point { x: 1.0, y: 2.0 }, shop::Point { x: 3.0, y: 4.0 });
    println!("mid {} {}", m.x, m.y);
    let size = shop::Point { x: 2.0, y: 3.0 };
    let f = shop::Frame { corner: shop::Point { x: 1.0, y: 1.0 }, size, shown: true, depth: 7 };
    let g = shop::moved(f, 10.0);
    println!("moved {} {} {}", g.corner.x, yn(g.shown), g.depth);
    let h = shop::grown(f, 2.0).unwrap();
    println!("grown {} {}", h.size.x, h.size.y);
    println!("grown {}", shop::grown(f, -1.0).unwrap_err().variant);
    println!("after {}", shop::area(2.0, 3.0) as i64);
}
"##;

#[test]
#[cfg(unix)]
fn rust_calls_a_library_through_its_bindings() {
    let manifest = "[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
                    [[bin]]\nname = \"app\"\npath = \"main.rs\"\n\n[workspace]\n";
    let build = "fn main() {\n    let here = std::env::var(\"CARGO_MANIFEST_DIR\").unwrap();\n    \
                 println!(\"cargo:rustc-link-search=native={here}\");\n}\n";
    let files = [
        ("Cargo.toml", manifest),
        ("build.rs", build),
        ("main.rs", RUST),
    ];
    // A target folder of its own: the test's own build holds the other.
    let run = "CARGO_TARGET_DIR=target cargo run -q --offline";
    check("rust", &files, &["sh", "-c", run], &said_as_text());
}
