// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! C files a package carries (`[c]`, spec 10.7, decision 0182): a
//! dependency's C file, compiled with its define and its own flag, is
//! linked by `kavach build` with each backend and by `kavach test`'s
//! native program, its object kept for the next build; `kavach run
//! --native` links it into a shared library it loads, kept for the next
//! run, which has its C variable on every system. A two-file C++
//! library with an include folder is compiled again when a header there
//! changes. Without a C compiler the test says it was not run.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const ADDER_TOML: &str = "[package]
name = \"adder\"
unsafe = true

[c]
sources = [\"c/adder.c\"]
defines = [\"STEP=40\"]
flags = { \"c/adder.c\" = [\"-DBONUS=0\"] }
";

const ADDER_H: &str = "int add_step(int a);\n";

const ADDER_C: &str = "#include \"adder.h\"
#ifndef STEP
#error \"STEP is not defined\"
#endif
#ifndef BONUS
#error \"BONUS, a flag of this file only, is not defined\"
#endif
int add_step(int a) { return a + STEP + BONUS; }
int adder_count = 7;
";

const ADDER_LIB: &str = "extern c \"adder\" {
    fn add_step(a: Int32) -> Int32
    const adder_count: Ptr<Int32>
}

pub(out) fn answer(a: Int32) -> Int32 {
    unsafe { add_step(a) }
}

pub(out) fn count() -> Int32 {
    unsafe { adder_count.read(0) }
}
";

const APP_TOML: &str = "[package]
name = \"app\"

[dependencies]
adder = { path = \"../adder\", unsafe = true }
";

const APP_MAIN: &str = "use adder

fn answer_of(a: Int32) -> Int32
    example answer_of(2) == 42
{
    adder.answer(a)
}

fn main() {
    print(answer_of(2))
    print(adder.count())
}
";

fn kavach() -> Command {
    Command::new(env!("CARGO_BIN_EXE_kavach"))
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// The objects kept in the app's `.kavach/tmp/c/`.
fn kept(app: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(app.join(".kavach/tmp/c"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn said(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// The adder package and the app using it, in a new folder named after
/// `name`: the app's folder.
fn project(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-csources-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    write(&dir.join("adder/kavach.toml"), ADDER_TOML);
    write(&dir.join("adder/c/adder.h"), ADDER_H);
    write(&dir.join("adder/c/adder.c"), ADDER_C);
    write(&dir.join("adder/src/lib.kav"), ADDER_LIB);
    let app = dir.join("app");
    write(&app.join("kavach.toml"), APP_TOML);
    write(&app.join("src/main.kav"), APP_MAIN);
    app
}

#[test]
fn a_packages_c_file_is_compiled_and_linked() {
    let app = project("build");
    let dir = app.parent().unwrap().to_path_buf();
    let exe = app.join(format!("app{}", std::env::consts::EXE_SUFFIX));
    let mut objects = Vec::new();
    for backend in ["llvm", "cranelift"] {
        let made = kavach()
            .env("KAVACH_BACKEND", backend)
            .args(["build", "src/main.kav", "-o"])
            .arg(&exe)
            .current_dir(&app)
            .output()
            .unwrap();
        let text = said(&made);
        if text.contains("can't find a C compiler") || text.contains("can't find the MSVC") {
            println!("not run: no C compiler here: {text}");
            let _ = std::fs::remove_dir_all(&dir);
            return;
        }
        assert!(made.status.success(), "{backend}: {text}");
        let ran = Command::new(&exe).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&ran.stdout), "42\n7\n", "{backend}");
        // One object, made by the first build and kept by the second.
        objects.push(kept(&app));
    }
    assert_eq!(objects[0].len(), 1, "{objects:?}");
    assert!(objects[0][0].starts_with("adder-adder-"), "{objects:?}");
    assert_eq!(objects[0], objects[1]);
    let tested = kavach()
        .args(["test", "src/main.kav"])
        .current_dir(&app)
        .output()
        .unwrap();
    let text = said(&tested);
    assert!(
        text.lines()
            .any(|l| l == "✓ answer_of: example answer_of(2) == 42"),
        "{text}"
    );
    assert!(text.contains(" 0 failed"), "{text}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// `kavach run --native` builds the C files into a shared library and
/// loads it; a second run reuses the library, compiling nothing.
#[test]
fn run_native_loads_a_packages_c_files() {
    let app = project("jit");
    let library = std::env::consts::DLL_EXTENSION;
    let mut runs = Vec::new();
    for _ in 0..2 {
        let jit = kavach()
            .args(["run", "--native", "src/main.kav"])
            .current_dir(&app)
            .output()
            .unwrap();
        let text = said(&jit);
        if text.contains("can't find a C compiler") || text.contains("can't find the MSVC") {
            println!("not run: no C compiler here: {text}");
            let _ = std::fs::remove_dir_all(app.parent().unwrap());
            return;
        }
        assert!(jit.status.success(), "{text}");
        assert_eq!(String::from_utf8_lossy(&jit.stdout), "42\n7\n", "{text}");
        let files = kept(&app);
        let made: Vec<_> = (files.iter())
            .filter(|f| f.ends_with(&format!(".{library}")))
            .map(|f| {
                let at = app.join(".kavach/tmp/c").join(f);
                (f.clone(), at.metadata().unwrap().modified().unwrap())
            })
            .collect();
        runs.push((files, made));
    }
    let (files, made) = &runs[0];
    // The object and the library, nothing else.
    assert_eq!(files.len(), 2, "{files:?}");
    assert_eq!(made.len(), 1, "{files:?}");
    assert!(made[0].0.starts_with("run-native-"), "{files:?}");
    // The second run found both and touched neither.
    assert_eq!(runs[0], runs[1]);
    let _ = std::fs::remove_dir_all(app.parent().unwrap());
}

/// A package with C files must say `unsafe = true`.
#[test]
fn c_files_need_unsafe() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-csources-safe-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    write(
        &dir.join("kavach.toml"),
        &ADDER_TOML.replace("unsafe = true\n", ""),
    );
    write(&dir.join("c/adder.c"), ADDER_C);
    write(&dir.join("src/main.kav"), "fn main() {\n    print(1)\n}\n");
    let out = kavach()
        .args(["check", "src/main.kav"])
        .current_dir(&dir)
        .output()
        .unwrap();
    let text = said(&out);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(text.contains("needs `unsafe = true`"), "{text}");
    // Its path from here, as every other setting's error shows it.
    assert!(text.contains("`[c]` in kavach.toml: "), "{text}");
}

const SHAPES_TOML: &str = "[package]
name = \"shapes\"
unsafe = true

[c]
sources = [\"cpp/area.cpp\", \"cpp/scale.cc\"]
includes = [\"include\"]
";

/// In the include folder, not beside the files.
const SQUARE_HPP: &str = "#define SCALE 2
class Square {
public:
    explicit Square(int side) : side_(side) {}
    int area() const { return side_ * side_; }
private:
    int side_;
};
int scaled(int area);
";

/// Two C++ files: `scaled` keeps C++'s name, `shapes_area` is C's.
const AREA_CPP: &str = "#include <vector>
#include \"shapes/square.hpp\"
extern \"C\" int shapes_area(int side) {
    std::vector<Square> squares{Square(side)};
    return scaled(squares[0].area());
}
";

const SCALE_CC: &str = "#include <shapes/square.hpp>
int scaled(int area) { return area * SCALE; }
";

const SHAPES_LIB: &str = "extern c \"shapes\" {
    fn shapes_area(side: Int32) -> Int32
}

pub(out) fn area(side: Int32) -> Int32 {
    unsafe { shapes_area(side) }
}
";

/// A two-file C++ library behind a C function, with an include folder:
/// built and run, then run again natively after a header there changed.
#[test]
fn a_packages_cpp_files_are_compiled_and_linked() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-csources-cpp-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    write(&dir.join("shapes/kavach.toml"), SHAPES_TOML);
    let header = dir.join("shapes/include/shapes/square.hpp");
    write(&header, SQUARE_HPP);
    write(&dir.join("shapes/cpp/area.cpp"), AREA_CPP);
    write(&dir.join("shapes/cpp/scale.cc"), SCALE_CC);
    write(&dir.join("shapes/src/lib.kav"), SHAPES_LIB);
    let app = dir.join("app");
    let toml = "[package]\nname = \"app\"\n\n[dependencies]\nshapes = { path = \"../shapes\", unsafe = true }\n";
    write(&app.join("kavach.toml"), toml);
    let main = "use shapes\n\nfn main() {\n    print(shapes.area(3))\n}\n";
    write(&app.join("src/main.kav"), main);
    let exe = app.join(format!("app{}", std::env::consts::EXE_SUFFIX));
    let made = kavach()
        .args(["build", "src/main.kav", "-o"])
        .arg(&exe)
        .current_dir(&app)
        .output()
        .unwrap();
    let text = said(&made);
    if text.contains("can't find a C++ compiler") || text.contains("can't find the MSVC") {
        println!("not run: no C++ compiler here: {text}");
        let _ = std::fs::remove_dir_all(&dir);
        return;
    }
    assert!(made.status.success(), "{text}");
    let ran = Command::new(&exe).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "18\n",
        "{}",
        said(&ran)
    );
    let objects = kept(&app);
    assert_eq!(objects.len(), 2, "{objects:?}");
    write(&header, &SQUARE_HPP.replace("SCALE 2", "SCALE 3"));
    let jit = kavach()
        .args(["run", "--native", "src/main.kav"])
        .current_dir(&app)
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&jit.stdout),
        "27\n",
        "{}",
        said(&jit)
    );
    // Both objects were compiled again, and replaced the old ones.
    let now: Vec<String> = kept(&app)
        .into_iter()
        .filter(|f| !f.starts_with("run-native-"))
        .collect();
    assert_eq!(now.len(), 2, "{now:?}");
    assert!(
        now.iter().all(|f| !objects.contains(f)),
        "{objects:?} {now:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
