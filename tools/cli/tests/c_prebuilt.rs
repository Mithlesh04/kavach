// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A static library a package carries for each system (`[c] libraries`,
//! spec 10.7): a C++ library behind a C function, compiled here first,
//! is linked by `kavach build`, `kavach build --lib`, `kavach test` and
//! `kavach run --native`, with the C++ runtime (`cpp = true`). A package
//! without a library for this system stops the build, naming the system.
//! Without a C++ compiler the test says it was not run.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// A C++ library behind a C function, as JoltC is: `joltc_sum(4)` is
/// 1 + 2 + 3 + 4 and the length of "ok", 12.
const JOLTC_CPP: &str = "#include <string>
#include <vector>
extern \"C\" int joltc_sum(int n) {
    std::vector<int> items;
    for (int i = 1; i <= n; i++) items.push_back(i);
    int sum = 0;
    for (int x : items) sum += x;
    return sum + (int)std::string(\"ok\").size();
}
";

const JOLTC_LIB: &str = "extern c \"joltc\" {
    fn joltc_sum(n: Int32) -> Int32
}

pub(out) fn sum(n: Int32) -> Int32 {
    unsafe { joltc_sum(n) }
}
";

const USES_JOLTC: &str = "[dependencies]
joltc = { path = \"../joltc\", unsafe = true }
";

const APP_MAIN: &str = "use joltc

fn total(n: Int32) -> Int32
    example total(4) == 12
{
    joltc.sum(n)
}

fn main() {
    print(total(4))
}
";

const APPLIB_LIB: &str = "use joltc

pub(out) fn total(n: Int32) -> Int32 {
    joltc.sum(n)
}
";

const USER_MAIN: &str = "extern c library Total {
    fn applib_total(n: Int32) -> Int32
}

fn main() ! LibraryError {
    const lib = unsafe { try Total.open(\"LIBRARY\") }
    print(unsafe { lib.applib_total(4) })
}
";

fn kavach() -> Command {
    Command::new(env!("CARGO_BIN_EXE_kavach"))
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn said(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// This system as `[c] libraries` names it.
fn system() -> String {
    format!("{}-{}", std::env::consts::ARCH, std::env::consts::OS)
}

/// The static library's file name on this system.
fn library_file() -> &'static str {
    if cfg!(windows) {
        "joltc.lib"
    } else {
        "libjoltc.a"
    }
}

/// Compiles `JOLTC_CPP` into the static library `lib/<library_file()>`
/// in `package`, as a package's author would; `Err` with what was
/// missing when this machine can't.
fn compile_library(package: &Path) -> Result<(), String> {
    let source = package.join("cpp/joltc.cpp");
    write(&source, JOLTC_CPP);
    std::fs::create_dir_all(package.join("lib")).unwrap();
    let object = package.join("cpp/joltc.o");
    let out = package.join("lib").join(library_file());
    #[cfg(windows)]
    let (mut compile, mut archive) = {
        let (Some(mut cl), Some(mut lib)) = (
            kavach_link::msvc_tool("cl.exe"),
            kavach_link::msvc_tool("lib.exe"),
        ) else {
            return Err("no MSVC `cl.exe` and `lib.exe`".into());
        };
        cl.args(["/nologo", "/c", "/O2", "/MT", "/EHsc"])
            .arg(format!("/Fo{}", object.display()))
            .arg(&source);
        lib.arg("/NOLOGO")
            .arg(format!("/OUT:{}", out.display()))
            .arg(&object);
        (cl, lib)
    };
    #[cfg(not(windows))]
    let (mut compile, mut archive) = {
        let mut cxx = Command::new("c++");
        cxx.args(["-c", "-O2", "-fPIC", "-o"])
            .arg(&object)
            .arg(&source);
        let mut ar = Command::new("ar");
        ar.arg("rcs").arg(&out).arg(&object);
        (cxx, ar)
    };
    for cmd in [&mut compile, &mut archive] {
        let ran = cmd.output().map_err(|e| format!("{cmd:?}: {e}"))?;
        if !ran.status.success() {
            return Err(format!("{cmd:?}: {}", said(&ran)));
        }
    }
    Ok(())
}

/// The joltc package, carrying `libraries`, and the folder it is in.
fn joltc(name: &str, libraries: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-cprebuilt-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let toml = format!(
        "[package]\nname = \"joltc\"\nunsafe = true\n\n[c]\nlibraries = {{ {libraries} }}\ncpp = true\n"
    );
    write(&dir.join("joltc/kavach.toml"), &toml);
    write(&dir.join("joltc/src/lib.kav"), JOLTC_LIB);
    dir
}

/// A package named `name` in `dir` that uses joltc, with `file`.
fn user_of_joltc(dir: &Path, name: &str, file: &str, text: &str) -> PathBuf {
    let root = dir.join(name);
    let toml = format!("[package]\nname = \"{name}\"\n\n{USES_JOLTC}");
    write(&root.join("kavach.toml"), &toml);
    write(&root.join(file), text);
    root
}

fn run(cmd: &mut Command, at: &Path) -> Output {
    cmd.current_dir(at).output().unwrap()
}

#[test]
fn a_packages_prebuilt_library_is_linked() {
    let file = library_file();
    let dir = joltc("linked", &format!("\"{}\" = \"lib/{file}\"", system()));
    if let Err(why) = compile_library(&dir.join("joltc")) {
        println!("not run: can't compile a C++ library here: {why}");
        let _ = std::fs::remove_dir_all(&dir);
        return;
    }
    let app = user_of_joltc(&dir, "app", "src/main.kav", APP_MAIN);
    let exe = app.join(format!("app{}", std::env::consts::EXE_SUFFIX));
    let made = run(
        kavach().args(["build", "src/main.kav", "-o"]).arg(&exe),
        &app,
    );
    assert!(made.status.success(), "build: {}", said(&made));
    let ran = Command::new(&exe).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "12\n",
        "{}",
        said(&ran)
    );
    let jit = run(kavach().args(["run", "--native", "src/main.kav"]), &app);
    assert_eq!(
        String::from_utf8_lossy(&jit.stdout),
        "12\n",
        "{}",
        said(&jit)
    );
    let tested = run(kavach().args(["test", "src/main.kav"]), &app);
    let text = said(&tested);
    assert!(
        text.lines().any(|l| l == "✓ total: example total(4) == 12"),
        "{text}"
    );
    assert!(text.contains(" 0 failed"), "{text}");
    // A Kavach library holding it, loaded by another program.
    let applib = user_of_joltc(&dir, "applib", "src/lib.kav", APPLIB_LIB);
    let built = run(kavach().args(["build", "--lib"]), &applib);
    assert!(built.status.success(), "build --lib: {}", said(&built));
    let (prefix, ext) = (
        std::env::consts::DLL_PREFIX,
        std::env::consts::DLL_EXTENSION,
    );
    let library = applib.join(format!(".kavach/lib/{prefix}applib.{ext}"));
    // The path as a Kavach text: each `\` written twice.
    let quoted = library.to_string_lossy().replace('\\', "\\\\");
    let user = dir.join("user");
    write(
        &user.join("kavach.toml"),
        "[package]\nname = \"user\"\nunsafe = true\n",
    );
    write(
        &user.join("main.kav"),
        &USER_MAIN.replace("LIBRARY", &quoted),
    );
    let loaded = run(kavach().args(["run", "--native", "main.kav"]), &user);
    assert_eq!(
        String::from_utf8_lossy(&loaded.stdout),
        "12\n",
        "{}",
        said(&loaded)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A package with no library for this system stops the build, naming it.
#[test]
fn no_library_for_this_system_is_an_error() {
    let dir = joltc("missing", "\"x86_64-elsewhere\" = \"lib/libjoltc.a\"");
    write(&dir.join("joltc/lib/libjoltc.a"), "!<arch>\n");
    let app = user_of_joltc(&dir, "app", "src/main.kav", APP_MAIN);
    let made = run(kavach().args(["build", "src/main.kav"]), &app);
    let text = said(&made);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(!made.status.success(), "{text}");
    let wanted = format!(
        "the package `joltc` carries no library for {}, the system this builds on: its `[c] libraries` has x86_64-elsewhere",
        system()
    );
    assert!(text.contains(&wanted), "{text}");
}

/// A library whose file isn't there stops only the build that links it:
/// `kavach check` needs no library (spec 10.7).
#[test]
fn a_missing_library_file_stops_only_the_build() {
    let kind = if cfg!(windows) { "lib" } else { "a" };
    let dir = joltc("nofile", &format!("\"{}\" = \"lib/none.{kind}\"", system()));
    let app = user_of_joltc(&dir, "app", "src/main.kav", APP_MAIN);
    let checked = run(kavach().args(["check", "src/main.kav"]), &app);
    let made = run(kavach().args(["build", "src/main.kav"]), &app);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(checked.status.success(), "{}", said(&checked));
    assert!(!made.status.success(), "{}", said(&made));
    assert!(
        said(&made).contains("the package `joltc` has no file `"),
        "{}",
        said(&made)
    );
}
