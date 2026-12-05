// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! C's forms for system APIs (spec 10.7, decision 0154), through the C
//! library's own functions: UTF-16 and ANSI text, addresses moved and
//! cast, calls through a function's address, C variables, state for
//! callbacks, C unions and records given to callbacks. Each program runs
//! in memory and as executables built by LLVM and by Cranelift.

use std::process::Command;

fn kavach() -> Command {
    Command::new(env!("CARGO_BIN_EXE_kavach"))
}

/// Runs `program` (in a package that allows `unsafe`) in memory, and as
/// executables built with each backend: each must print `expected`,
/// and nothing on standard error, where leaks would be reported.
fn native(name: &str, program: &str, expected: &str) {
    run_in_memory(name, program, expected);
    run_built(name, program, expected);
}

/// The package of `program`, in a new folder; its main file.
fn package(name: &str, program: &str) -> std::path::PathBuf {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-csys-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let toml = format!("[package]\nname = \"{name}\"\nunsafe = true\n");
    std::fs::write(dir.join("kavach.toml"), toml).unwrap();
    let file = dir.join("src/main.kav");
    std::fs::write(&file, program).unwrap();
    file
}

/// `program` run by `kavach run --native` prints `expected`.
fn run_in_memory(name: &str, program: &str, expected: &str) {
    let file = package(name, program);
    let jit = kavach()
        .env("KAVACH_CHECK_LEAKS", "1")
        .env("KAVACH_C_TEXT", "from C")
        .args(["run", "--native"])
        .arg(&file)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&jit.stderr);
    assert_eq!(
        String::from_utf8_lossy(&jit.stdout),
        expected,
        "jit: {said}"
    );
    assert!(said.trim().is_empty(), "jit: {said}");
    let _ = std::fs::remove_dir_all(file.parent().unwrap().parent().unwrap());
}

/// `program` built by LLVM and by Cranelift prints `expected`.
fn run_built(name: &str, program: &str, expected: &str) {
    let file = package(name, program);
    let dir = file.parent().unwrap().parent().unwrap().to_path_buf();
    for backend in ["llvm", "cranelift"] {
        let exe = dir.join(format!("{name}-{backend}{}", std::env::consts::EXE_SUFFIX));
        let built = kavach()
            .env("KAVACH_BACKEND", backend)
            .arg("build")
            .arg(&file)
            .arg("-o")
            .arg(&exe)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&built.stderr);
        assert!(built.status.success(), "{backend}: {said}");
        let ran = Command::new(&exe)
            .env("KAVACH_CHECK_LEAKS", "1")
            .env("KAVACH_C_TEXT", "from C")
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&ran.stderr);
        let out = String::from_utf8_lossy(&ran.stdout);
        assert_eq!(out, expected, "{backend}: {said}");
        assert!(said.trim().is_empty(), "{backend}: {said}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A `String` goes to a `Ptr<UInt16>` as UTF-16 ending in a zero unit,
/// and `p.text()` reads it back: `memcpy` copies the 6 units of
/// "Zoë 😀" and the zero after them.
const UTF16: &str = "extern c \"c\" {
    fn memcpy(to: Ptr<UInt16>, from: Ptr<UInt16>, n: UInt64) -> Ptr<UInt16>
}

fn main() {
    unsafe {
        const out: Ptr<UInt16> = alloc(16)
        const _ = memcpy(out, \"Zoë 😀\", 14)
        print(out.text() ?? \"none\")
        print(`{out.read(2)} {out.read(4)} {out.read(6)}`)
        const kept = memcpy(out, out, 0)
        print(kept.text() ?? \"none\")
        free(out)
        const nothing: Ptr<UInt16> = Ptr.from_int(0)
        print(nothing.text() ?? \"none\")
    }
}
";

#[test]
fn text_goes_to_c_as_utf16_and_comes_back() {
    native("utf16", UTF16, "Zoë 😀\n235 55357 0\nZoë 😀\nnone\n");
}

/// Windows' own wide-text functions read the copy: `wcslen` counts
/// UTF-16 units there (on Linux and macOS a `wchar_t` is 32 bits).
#[cfg(windows)]
#[test]
fn windows_functions_read_utf16() {
    let program = "extern c \"c\" {
    fn wcslen(s: Ptr<UInt16>) -> UInt64
}

fn main() {
    print(unsafe { wcslen(\"Zoë 😀\") })
}
";
    native("wcslen", program, "6\n");
}

/// `p.offset(n)` moves by bytes and `p.cast<U>()` keeps the address
/// (spec 6.4); `p.text_ansi()` reads ASCII as `p.text()` does, and a null
/// pointer as `none` (10.7).
const ADDRESSES: &str = "fn main() {
    unsafe {
        const words: Ptr<UInt32> = alloc(2)
        words[1] = 258
        print(words.offset(4).read(0))
        print(words.offset(4).offset(-4).read(1))
        const bytes = words.cast<UInt8>()
        print(`{bytes[4]} {bytes.offset(5).read(0)}`)
        bytes[0] = 72
        bytes[1] = 105
        print(bytes.text_ansi() ?? \"none\")
        free(words)
        const nothing: Ptr<UInt8> = Ptr.from_int(0)
        print(nothing.text_ansi() ?? \"none\")
    }
}
";

#[test]
fn pointers_move_by_bytes_and_change_type() {
    native("addresses", ADDRESSES, "258\n258\n2 1\nHi\nnone\n");
}

/// On Windows, `p.text_ansi()` reads a byte that isn't UTF-8 through the
/// ANSI code page, never panicking (spec 10.7); `p.text()` would.
#[cfg(windows)]
#[test]
fn ansi_text_is_read_through_the_code_page() {
    let program = "fn main() {
    unsafe {
        const p: Ptr<UInt8> = alloc(2)
        p[0] = 233
        print((p.text_ansi() ?? \"\").len())
        free(p)
    }
}
";
    native("ansi", program, "1\n");
}

/// C functions called through their addresses, as COM's tables and
/// `objc_msgSend` are: the address of a C function (a C variable naming
/// it), of a Kavach function C gave back (`memcpy` of 0 bytes gives its
/// first argument), and read from a table in memory.
const THROUGH: &str = "type Table {
    twice: Ptr<fn(Int32) -> Int32>
    length: Ptr<fn(String) -> UInt64>
}

extern c \"c\" {
    const llabs: Ptr<fn(Int) -> Int>
    const strlen: Ptr<fn(String) -> UInt64>
    fn memcpy(to: fn(Int32) -> Int32, from: fn(Int32) -> Int32, n: UInt64) -> Ptr<fn(Int32) -> Int32>
}

fn twice(n: Int32) -> Int32 {
    n * 2
}

fn main() {
    unsafe {
        print(llabs.call(-42))
        print(strlen.call(\"hello\"))
        const doubled = memcpy(twice, twice, 0)
        print(doubled.call(21))
        const table: Ptr<Table> = alloc(1)
        table.write(0, Table(twice: doubled, length: strlen))
        print(table.read(0).twice.call(5))
        print(table[0].length.call(\"four\"))
        free(table)
        const same: Ptr<fn(Int) -> Int> = Ptr.from_int(llabs.address())
        print(same.call(-7))
    }
}
";

#[test]
fn c_functions_are_called_through_their_addresses() {
    native("through", THROUGH, "42\n5\n42\n10\n4\n7\n");
}

/// A C variable's address: the C library's environment, which holds
/// `KAVACH_C_TEXT` (`environ`; on Windows `_environ`, which only the
/// older `msvcrt.dll` exports, so it runs in memory there).
#[test]
fn c_variables_are_read_through_their_addresses() {
    let name = if cfg!(windows) { "_environ" } else { "environ" };
    let program = ENVIRON.replace("environ", name);
    if cfg!(windows) {
        run_in_memory("environ", &program, "true\n");
    } else {
        native("environ", &program, "true\n");
    }
}

/// A variable of a static C library, through its import slot on
/// Windows: the C runtime's `__security_cookie`, never 0.
#[cfg(windows)]
#[test]
fn static_c_variables_are_linked_on_windows() {
    let program = "extern c \"c\" {
    const __security_cookie: Ptr<UInt64>
}

fn main() {
    print(unsafe { __security_cookie.read(0) != 0 })
}
";
    run_built("cookie", program, "true\n");
}

const ENVIRON: &str = "extern c \"c\" {
    const environ: Ptr<Ptr<Ptr<UInt8>>>
}

fn main() {
    unsafe {
        const all = environ.read(0)
        let i = 0
        let found = false
        while all.read(i).address() != 0 {
            if (all.read(i).text() ?? \"\").starts_with(\"KAVACH_C_TEXT=\") {
                found = true
            }
            i += 1
        }
        print(found)
    }
}
";

/// State for a callback (`user_data`): a `Shared` goes to C as its
/// address and comes back to the callback typed, and a C function gives
/// one back as `Shared<T>?`. `qsort_s` (Windows) and `qsort_r` (Linux)
/// take the state with the callback; `memcpy` and `memmove` of 0 bytes
/// give back their first argument. Leaks would be reported.
const STATE: &str = "type Count {
    calls: Int
}

extern c \"c\" {
    fn SORT(items: Ptr<Int32>, count: UInt64, size: UInt64, compare: fn(COMPARED) -> Int32, state: Shared<Count>)
    fn memcpy(to: Shared<Count>, from: Shared<Count>, n: UInt64) -> Shared<Count>?
    const memmove: Ptr<fn(Shared<Count>, Shared<Count>, UInt64) -> Shared<Count>?>
}

fn by_value(COMPARING) -> Int32 {
    seen.update(c => Count(calls: c.calls + 1))
    unsafe { a.read(0) - b.read(0) }
}

fn main() {
    const seen = Shared(Count(calls: 0))
    unsafe {
        const xs: Ptr<Int32> = alloc(4)
        xs[0] = 3
        xs[1] = 1
        xs[2] = 2
        xs[3] = 0
        SORT(xs, 4, 4, by_value, seen)
        print(`{xs[0]} {xs[1]} {xs[2]} {xs[3]}`)
        free(xs)
        print(seen.get().calls > 0)
        const back = memcpy(seen, seen, 0) ?? Shared(Count(calls: -1))
        back.update(c => Count(calls: 100))
        print(seen.get().calls)
        const again = memmove.call(seen, seen, 0) ?? Shared(Count(calls: -1))
        again.update(c => Count(calls: c.calls * 2))
        print(seen.get().calls)
    }
}
";

#[test]
fn callbacks_get_their_state_back() {
    let (sort, compared, comparing) = if cfg!(windows) {
        (
            "qsort_s",
            "Shared<Count>, Ptr<Int32>, Ptr<Int32>",
            "seen: Shared<Count>, a: Ptr<Int32>, b: Ptr<Int32>",
        )
    } else {
        (
            "qsort_r",
            "Ptr<Int32>, Ptr<Int32>, Shared<Count>",
            "a: Ptr<Int32>, b: Ptr<Int32>, seen: Shared<Count>",
        )
    };
    let program = STATE
        .replace("SORT", sort)
        .replace("COMPARED", compared)
        .replace("COMPARING", comparing);
    native("state", &program, "0 1 2 3\ntrue\n100\n200\n");
}

/// C unions (spec 10.7): made from one field and read as another, inside
/// a record (laid out as C lays out a struct inside a struct) copied by
/// C's `memcpy`, and by value: a union of 8 bytes goes to `llabs` and
/// comes back as C's `long long` does.
const UNIONS: &str = "type Pair {
    low: UInt32
    high: Int32
}

extern c \"c\" {
    union Wide {
        whole: Int
        parts: Pair
        real: Float
    }
    fn memcpy(to: Ptr<Tagged>, from: Ptr<Tagged>, n: UInt64) -> Ptr<Tagged>
    fn llabs(n: Wide) -> Wide
}

type Tagged {
    kind: UInt8
    value: Wide
}

fn main() {
    unsafe {
        const w = Wide(whole: 4294967298)
        print(`{w.parts.low} {w.parts.high}`)
        print(Wide(real: 1.5).whole)
        const ts: Ptr<Tagged> = alloc(2)
        ts[0] = Tagged(kind: 7, value: Wide(parts: Pair(low: 5, high: -1)))
        const _ = memcpy(ts + 1, ts, 16)
        print(`{ts[1].kind} {ts[1].value.whole}`)
        free(ts)
        print(llabs(Wide(whole: -42)).whole)
    }
}
";

#[test]
fn c_unions_share_their_bytes() {
    let expected = "2 1\n4609434218613702656\n7 -4294967291\n42\n";
    native("unions", UNIONS, expected);
}

/// Records by value given to a callback (spec 10.7): C calls the
/// function made for it as C passes records, here through the callback's
/// own address (which `memcpy` of 0 bytes gives back) with records by
/// value: one in a register, one of 16 bytes in two registers (System V)
/// or as the address of a copy (Windows).
const RECORDS_BACK: &str = "type Point {
    x: Int32
    y: Int32
}

type Weighed {
    at: Point
    weight: Float
}

extern c \"c\" {
    fn memcpy(to: fn(Point, Weighed) -> Int, from: fn(Point, Weighed) -> Int, n: UInt64) -> Ptr<fn(Point, Weighed) -> Int>
}

fn measure(p: Point, w: Weighed) -> Int {
    Int(p.x) * 1000 + Int(p.y) * 100 + Int(w.at.x) * 10 + Int(w.weight)
}

fn main() {
    unsafe {
        const f = memcpy(measure, measure, 0)
        print(f.call(Point(x: 3, y: 4), Weighed(at: Point(x: 1, y: 7), weight: 2.0)))
    }
}
";

#[test]
fn callbacks_take_records_by_value() {
    native("byval-back", RECORDS_BACK, "3412\n");
}
