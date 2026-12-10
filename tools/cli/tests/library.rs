// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach build --lib` (spec 10.10, decision 0026): a library package
//! becomes a shared library with a C header, and another language calls
//! it. Python's `ctypes` is the caller here, as it would be for anyone.

use std::process::Command;

const LIBRARY: &str = "/// The area of a rectangle.
pub(out) fn area(width: Float, height: Float) -> Float {
    width * height
}

/// The `n`th Fibonacci number, through a list, printing as it goes.
pub(out) fn fib(n: Int) -> Int uses Console {
    let xs = [0, 1]
    for i in 2..=n {
        xs.push(xs[i - 1] + xs[i - 2])
    }
    print(`fib({n}) from Kavach`)
    xs[n]
}

pub(out) fn is_even(n: Int32) -> Bool {
    n % 2 == 0
}

pub(out) fn greet(name: String) -> String {
    `hello {name}, {name.len()} letters`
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

pub(out) fn total(xs: [Int]) -> Int {
    xs.sum(x => x)
}

pub type Pixel {
    x: Int16
    lit: Bool
    level: Float32
    at: Int
}

pub(out) fn brighter(p: Pixel) -> Pixel {
    Pixel(x: p.x + 1, lit: not p.lit, level: p.level + p.level, at: p.at)
}

fn helper() -> Int {
    1
}
";

const CALLER: &str = "import ctypes, sys
sys.stdout.reconfigure(encoding='utf-8')
lib = ctypes.CDLL(sys.argv[1])
lib.geometry_area.argtypes = [ctypes.c_double, ctypes.c_double]
lib.geometry_area.restype = ctypes.c_double
lib.geometry_fib.argtypes = [ctypes.c_int64]
lib.geometry_fib.restype = ctypes.c_int64
lib.geometry_is_even.argtypes = [ctypes.c_int32]
lib.geometry_is_even.restype = ctypes.c_bool
print(lib.geometry_area(2.0, 3.5), flush=True)
print(lib.geometry_fib(50), flush=True)
print(lib.geometry_is_even(7), lib.geometry_is_even(-4), flush=True)
lib.geometry_greet.argtypes = [ctypes.c_char_p]
lib.geometry_greet.restype = ctypes.c_void_p
lib.geometry_free.argtypes = [ctypes.c_void_p]
text = lib.geometry_greet('Zoë'.encode('utf-8'))
print(ctypes.string_at(text).decode('utf-8'), flush=True)
lib.geometry_free(text)
lib.geometry_check_age.argtypes = [ctypes.c_int64, ctypes.POINTER(ctypes.c_int64)]
lib.geometry_check_age.restype = ctypes.c_int32
lib.geometry_last_error.restype = ctypes.c_void_p
age = ctypes.c_int64(0)
print(lib.geometry_check_age(30, ctypes.byref(age)), age.value, flush=True)
code = lib.geometry_check_age(200, ctypes.byref(age))
why = lib.geometry_last_error()
print(code, ctypes.string_at(why).decode('utf-8'), flush=True)
lib.geometry_free(why)
print(lib.geometry_check_age(-1, None), flush=True)
lib.geometry_label.argtypes = [ctypes.c_int64, ctypes.POINTER(ctypes.c_void_p)]
lib.geometry_label.restype = ctypes.c_int32
out = ctypes.c_void_p()
print(lib.geometry_label(40, ctypes.byref(out)), ctypes.string_at(out.value).decode('utf-8'), flush=True)
lib.geometry_free(out)
print(lib.geometry_label(40, None), lib.geometry_label(-5, None), flush=True)
lib.geometry_total.argtypes = [ctypes.c_char_p]
lib.geometry_total.restype = ctypes.c_int64
print(lib.geometry_total(b'[1, 2, 3]'), flush=True)
class Pixel(ctypes.Structure):
    _fields_ = [('x', ctypes.c_int16), ('lit', ctypes.c_bool), ('level', ctypes.c_float), ('at', ctypes.c_int64)]
lib.geometry_brighter.argtypes = [Pixel]
lib.geometry_brighter.restype = Pixel
p = lib.geometry_brighter(Pixel(3, True, 1.5, 9))
print(p.x, p.lit, p.level, p.at, flush=True)
";

#[test]
fn other_languages_call_a_kavach_library() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-lib-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("kavach.toml"), "[package]\nname = \"geometry\"\n").unwrap();
    std::fs::write(dir.join("src/lib.kav"), LIBRARY).unwrap();
    // Inside the project, `--lib` builds `src/lib.kav` into `.kavach/lib/`.
    let built = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .args(["build", "--lib"])
        .current_dir(&dir)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&built.stderr);
    assert!(built.status.success(), "{said}");
    let out = dir.join(".kavach/lib");
    let header = std::fs::read_to_string(out.join("geometry.h")).unwrap();
    for line in [
        "double geometry_area(double width, double height);",
        "int64_t geometry_fib(int64_t n);",
        "bool geometry_is_even(int32_t n);",
        "char* geometry_greet(const char* name);",
        "void geometry_free(char* text);",
        "#define GEOMETRY_AGE_ERROR_NEGATIVE 1",
        "#define GEOMETRY_AGE_ERROR_TOO_OLD 2",
        "int32_t geometry_check_age(int64_t age, int64_t* result);",
        "int32_t geometry_label(int64_t age, char** result);",
        "char* geometry_last_error(void);",
        "#define GEOMETRY_PANICKED -1",
        "/* JSON text: xs: [Int] */\nint64_t geometry_total(const char* xs);",
        "/* uses Console */\nint64_t geometry_fib(int64_t n);",
        "typedef struct geometry_Pixel {\n    int16_t x;\n    bool lit;\n    float level;\n    int64_t at;\n} geometry_Pixel;",
        "geometry_Pixel geometry_brighter(geometry_Pixel p);",
    ] {
        assert!(header.contains(line), "{header}");
    }
    assert!(!header.contains("helper"), "{header}");
    let file = if cfg!(windows) {
        "geometry.dll"
    } else {
        "libgeometry.so"
    };
    std::fs::write(dir.join("call.py"), CALLER).unwrap();
    let python = if cfg!(windows) { "python" } else { "python3" };
    let ran = Command::new(python)
        .arg("-I")
        .arg(dir.join("call.py"))
        .arg(out.join(file))
        .output()
        .expect("Python, to call the library");
    let said = String::from_utf8_lossy(&ran.stderr);
    // Python ends lines with `\r\n` on Windows.
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout).replace("\r\n", "\n"),
        "7.0\nfib(50) from Kavach\n12586269025\nFalse True\nhello Zoë, 3 letters\n\
         0 30\n2 TooOld(age: 200)\n1\n0 age 40\n0 1\n6\n4 False 3.0 9\n",
        "{said}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A single file given to `--lib` is a library: it may offer `pub(out)`
/// functions (spec 10.10).
#[test]
fn a_single_file_given_to_lib_offers_its_functions() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-lib-file-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = "pub(out) fn add(a: Int, b: Int) -> Int {\n    a + b\n}\n";
    std::fs::write(dir.join("mathlib.kav"), file).unwrap();
    let built = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .args(["build", "--lib", "mathlib.kav"])
        .current_dir(&dir)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&built.stderr).into_owned();
    let header = std::fs::read_to_string(dir.join("mathlib.h")).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(built.status.success(), "{said}");
    assert!(
        header.contains("int64_t mathlib_add(int64_t a, int64_t b);"),
        "{header}"
    );
}

/// A library that calls itself back through C, as a C callback would:
/// `outer` opens its own file (`extern c library`, spec 10.7) and, every
/// 50 calls deep, calls the exported `inner` through it.
const BACK: &str = "extern c library Me {
    fn back_inner(n: Int) -> Int
}

pub(out) fn inner(n: Int) -> Int {
    n + 1
}

fn deep(me: Me, n: Int) -> Int uses Console {
    if n % 50 == 0 {
        print(`back in {unsafe { me.back_inner(n) }}`)
    }
    deep(me, n + 1) + 1
}

pub(out) fn outer(path: String) -> Int ! LibraryError uses Console {
    const me = unsafe { try Me.open(path) }
    deep(me, 0)
}
";

const BACK_CALLER: &str = "import ctypes, sys
lib = ctypes.CDLL(sys.argv[1])
lib.back_outer.argtypes = [ctypes.c_char_p, ctypes.POINTER(ctypes.c_int64)]
lib.back_outer.restype = ctypes.c_int32
print('failed', lib.back_outer(sys.argv[1].encode('utf-8'), None), flush=True)
";

/// Each call back in gets its own stack below where it began, and gives
/// the outer call its own limit back as it leaves (spec 10.10, 3.8): the
/// outer call's endless recursion is a panic, not a crash past the
/// thread's stack, however often it called back in on the way down. The
/// panic unwinds past the frames the calls back in left, to `outer`'s
/// export.
#[test]
fn a_call_back_in_gives_the_outer_call_its_stack_limit_back() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-lib-back-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let toml = "[package]\nname = \"back\"\nunsafe = true\n";
    std::fs::write(dir.join("kavach.toml"), toml).unwrap();
    std::fs::write(dir.join("src/lib.kav"), BACK).unwrap();
    std::fs::write(dir.join("call.py"), BACK_CALLER).unwrap();
    let file = if cfg!(windows) {
        "back.dll"
    } else {
        "libback.so"
    };
    let python = if cfg!(windows) { "python" } else { "python3" };
    let mut runs = Vec::new();
    for backend in ["llvm", "cranelift"] {
        let built = Command::new(env!("CARGO_BIN_EXE_kavach"))
            .env("KAVACH_BACKEND", backend)
            .args(["build", "--lib"])
            .current_dir(&dir)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&built.stderr);
        assert!(built.status.success(), "{backend}: {said}");
        let ran = Command::new(python)
            .arg("-I")
            .arg(dir.join("call.py"))
            .arg(dir.join(".kavach/lib").join(file))
            .output()
            .expect("Python, to call the library");
        runs.push((backend, ran));
    }
    let _ = std::fs::remove_dir_all(&dir);
    for (backend, ran) in runs {
        let out = String::from_utf8_lossy(&ran.stdout).replace("\r\n", "\n");
        let said = String::from_utf8_lossy(&ran.stderr);
        let back = out.lines().filter(|l| l.starts_with("back in ")).count();
        assert!(back >= 2, "{backend}: {out}{said}");
        assert!(
            said.contains("panic: stack overflow: calls are nested too deeply"),
            "{backend}: {out}{said}"
        );
        // Through LLVM, `outer` can fail: its panic is its error -1
        // (decision 0221). Cranelift's code can't unwind: it ends.
        if backend == "llvm" {
            assert!(out.contains("failed -1"), "{backend}: {out}{said}");
            assert_eq!(ran.status.code(), Some(0), "{backend}: {out}{said}");
        } else {
            assert_eq!(ran.status.code(), Some(101), "{backend}: {out}{said}");
        }
    }
}
