// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Callbacks on C's own threads (spec 10.7): C calling a Kavach callback
//! on the thread that called into C, or on a task's, runs it; C calling
//! it from a thread C started itself (a pthread, or `CreateThread` on
//! Windows) ends the program with a panic that names the callback, before
//! any of its code runs there. Checked in programs built by each backend
//! and in `kavach run --native`. Without a C compiler the test says it
//! was not run.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const SPAWNER_TOML: &str = "[package]
name = \"spawner\"
unsafe = true

[c]
sources = [\"c/spawner.c\"]
";

const SPAWNER_C: &str = "typedef int (*callback)(int);

struct job { callback f; int n; int got; };

#ifdef _WIN32
#include <windows.h>
static DWORD WINAPI body(LPVOID p) {
    struct job *j = p;
    j->got = j->f(j->n);
    return 0;
}
int call_on_thread(callback f, int n) {
    struct job j = { f, n, 0 };
    HANDLE t = CreateThread(NULL, 0, body, &j, 0, NULL);
    WaitForSingleObject(t, INFINITE);
    CloseHandle(t);
    return j.got;
}
#else
#include <pthread.h>
static void *body(void *p) {
    struct job *j = p;
    j->got = j->f(j->n);
    return 0;
}
int call_on_thread(callback f, int n) {
    struct job j = { f, n, 0 };
    pthread_t t;
    pthread_create(&t, 0, body, &j);
    pthread_join(t, 0);
    return j.got;
}
#endif

int call_here(callback f, int n) { return f(n); }
";

const SPAWNER_LIB: &str = "extern c \"spawner\" {
    fn call_here(f: fn(Int32) -> Int32, n: Int32) -> Int32
    fn call_on_thread(f: fn(Int32) -> Int32, n: Int32) -> Int32
}

fn twice(n: Int32) -> Int32 {
    n * 2
}

pub(out) fn here(n: Int32) -> Int32 {
    unsafe { call_here(twice, n) }
}

pub(out) fn on_thread(n: Int32) -> Int32 {
    unsafe { call_on_thread(twice, n) }
}
";

const APP_TOML: &str = "[package]
name = \"app\"

[dependencies]
spawner = { path = \"../spawner\", unsafe = true }
";

const APP_MAIN: &str = "use spawner

fn in_task() -> Int32 {
    spawner.here(2)
}

fn main() ! Error {
    print(spawner.here(1))
    const t = spawn in_task()
    print(try t.wait())
    print(spawner.on_thread(3))
    print(\"not reached\")
}
";

/// What the program prints before C's own thread calls the callback.
const BEFORE: &str = "2\n4\n";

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

/// The spawner package and the app using it, in a new folder named after
/// `name`: the app's folder.
fn project(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-cthreads-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    write(&dir.join("spawner/kavach.toml"), SPAWNER_TOML);
    write(&dir.join("spawner/c/spawner.c"), SPAWNER_C);
    write(&dir.join("spawner/src/lib.kav"), SPAWNER_LIB);
    let app = dir.join("app");
    write(&app.join("kavach.toml"), APP_TOML);
    write(&app.join("src/main.kav"), APP_MAIN);
    app
}

fn no_compiler(text: &str) -> bool {
    text.contains("can't find a C compiler") || text.contains("can't find the MSVC")
}

/// The run of the program: what it printed, then the panic, which names
/// the callback, and exit code 101.
fn refused(ran: &Output, how: &str) {
    let text = said(ran);
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        BEFORE,
        "{how}: {text}"
    );
    let stderr = String::from_utf8_lossy(&ran.stderr);
    assert!(
        stderr.starts_with("panic: C called the callback `twice` from a thread of its own"),
        "{how}: {text}"
    );
    assert!(stderr.contains("queue"), "{how}: {text}");
    assert!(stderr.contains("\n  at "), "{how}: {text}");
    assert_eq!(ran.status.code(), Some(101), "{how}: {text}");
}

#[test]
fn a_callback_on_cs_own_thread_is_refused() {
    let app = project("build");
    let dir = app.parent().unwrap().to_path_buf();
    let exe = app.join(format!("app{}", std::env::consts::EXE_SUFFIX));
    for backend in ["llvm", "cranelift"] {
        let made = kavach()
            .env("KAVACH_BACKEND", backend)
            .args(["build", "src/main.kav", "-o"])
            .arg(&exe)
            .current_dir(&app)
            .output()
            .unwrap();
        let text = said(&made);
        if no_compiler(&text) {
            println!("not run: no C compiler here: {text}");
            let _ = std::fs::remove_dir_all(&dir);
            return;
        }
        assert!(made.status.success(), "{backend}: {text}");
        refused(&Command::new(&exe).output().unwrap(), backend);
    }
    let jit = kavach()
        .args(["run", "--native", "src/main.kav"])
        .current_dir(&app)
        .output()
        .unwrap();
    refused(&jit, "run --native");
    let _ = std::fs::remove_dir_all(&dir);
}
