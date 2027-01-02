// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Dependencies from git (spec 10.12): `kavach add` fetches one and writes
//! `kavach.lock` with its exact commit; later builds keep that commit,
//! even after the repository moves on, until `kavach update`; a copy
//! changed after it was fetched no longer matches the lock's sum and is
//! refused; and a package that uses `unsafe` is refused until its entry
//! allows it.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn kavach(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_kavach"))
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
}

fn git(dir: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
        .status
        .success();
    assert!(ok, "git {args:?}");
}

fn project(dir: &Path, name: &str, extra: &str) {
    fs::create_dir_all(dir.join("src")).unwrap();
    let toml =
        format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2026\"\n{extra}");
    fs::write(dir.join("kavach.toml"), toml).unwrap();
}

fn stdout(out: &Output) -> String {
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn a_git_dependency_stays_at_its_locked_commit() {
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-packages-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let (lib, app) = (dir.join("money"), dir.join("app"));

    // A library in a repository of its own: version 1, then version 2.
    project(&lib, "money", "");
    fs::write(
        lib.join("src/lib.kav"),
        "pub(out) fn cents(n: Int) -> Int {\n    n * 100\n}\n",
    )
    .unwrap();
    git(&lib, &["init", "-q"]);
    git(&lib, &["add", "."]);
    git(&lib, &["commit", "-qm", "one"]);

    project(&app, "app", "");
    fs::write(
        app.join("src/main.kav"),
        "use money\n\nfn main() {\n    print(money.cents(3))\n}\n",
    )
    .unwrap();
    let url = lib.to_string_lossy().replace('\\', "/");
    let added = kavach(&app, &["add", "money", "--git", &url]);
    assert!(
        added.status.success(),
        "{}",
        String::from_utf8_lossy(&added.stderr)
    );
    // It is pure, so it gets no `can` (spec 10.12).
    assert!(String::from_utf8_lossy(&added.stderr).contains("it uses no capabilities"));
    assert!(
        !fs::read_to_string(app.join("kavach.toml"))
            .unwrap()
            .contains("can =")
    );
    let lock = fs::read_to_string(app.join("kavach.lock")).unwrap();
    assert!(
        lock.contains("name = \"money\"") && lock.contains("commit = \""),
        "{lock}"
    );
    assert_eq!(stdout(&kavach(&app, &["run", "src/main.kav"])), "300\n");
    // Fetched into the project, as npm's node_modules.
    let fetched = app.join("kavach_modules").join("money");
    assert!(fetched.join("src/lib.kav").is_file());

    // The repository moves on; the lock keeps the build where it was.
    fs::write(
        lib.join("src/lib.kav"),
        "pub(out) fn cents(n: Int) -> Int {\n    n * 1000\n}\n",
    )
    .unwrap();
    git(&lib, &["commit", "-qam", "two"]);
    assert_eq!(stdout(&kavach(&app, &["run", "src/main.kav"])), "300\n");
    assert!(kavach(&app, &["update"]).status.success());
    assert_eq!(stdout(&kavach(&app, &["run", "src/main.kav"])), "3000\n");
    // One folder for each package, moved to the new commit.
    let folders = fs::read_dir(app.join("kavach_modules")).unwrap().count();
    assert_eq!(folders, 1);
    assert!(
        fs::read_to_string(fetched.join("src/lib.kav"))
            .unwrap()
            .contains("1000")
    );

    // A source that isn't safe to fetch is refused, and not added.
    let plain = kavach(&app, &["add", "evil", "--git", "http://example.com/evil"]);
    assert!(!plain.status.success());
    assert!(String::from_utf8_lossy(&plain.stderr).contains("https://"));
    let secret = kavach(
        &app,
        &["add", "evil", "--git", "https://me:token@example.com/evil"],
    );
    assert!(String::from_utf8_lossy(&secret.stderr).contains("password or token"));
    assert!(
        !fs::read_to_string(app.join("kavach.toml"))
            .unwrap()
            .contains("evil")
    );

    // A package that uses `unsafe`, refused until its entry allows it.
    let raw = dir.join("raw");
    project(&raw, "raw", "unsafe = true\n");
    fs::write(
        raw.join("src/lib.kav"),
        "pub(out) fn one() -> Int {\n    1\n}\n",
    )
    .unwrap();
    let refused = kavach(&app, &["add", "raw", "--path", "../raw"]);
    assert!(!refused.status.success());
    assert!(String::from_utf8_lossy(&refused.stderr).contains("uses `unsafe` code"));
    assert!(
        !fs::read_to_string(app.join("kavach.toml"))
            .unwrap()
            .contains("raw")
    );
    assert!(
        kavach(&app, &["add", "raw", "--path", "../raw", "--unsafe"])
            .status
            .success()
    );

    let _ = fs::remove_dir_all(&dir);
}

/// The `sha256 = "…"` line of `kavach.lock` in `app`.
fn locked_sum(app: &Path) -> String {
    let lock = fs::read_to_string(app.join("kavach.lock")).unwrap();
    let line = lock.lines().find(|l| l.starts_with("sha256 = ")).unwrap();
    assert_eq!(line.len(), "sha256 = \"\"".len() + 64, "{lock}");
    line.to_string()
}

#[test]
fn a_changed_copy_of_a_dependency_is_refused() {
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-lock-sums-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let (lib, app) = (dir.join("money"), dir.join("app"));
    project(&lib, "money", "");
    fs::write(
        lib.join("src/lib.kav"),
        "pub(out) fn cents(n: Int) -> Int {\n    n * 100\n}\n",
    )
    .unwrap();
    git(&lib, &["init", "-q"]);
    git(&lib, &["add", "."]);
    git(&lib, &["commit", "-qm", "one"]);
    project(&app, "app", "");
    fs::write(
        app.join("src/main.kav"),
        "use money\n\nfn main() {\n    print(money.cents(3))\n}\n",
    )
    .unwrap();
    let url = lib.to_string_lossy().replace('\\', "/");
    assert!(
        kavach(&app, &["add", "money", "--git", &url])
            .status
            .success()
    );
    // The lock records a SHA-256 of the fetched files (spec 10.12).
    let first = locked_sum(&app);
    assert_eq!(stdout(&kavach(&app, &["run", "src/main.kav"])), "300\n");

    // A file changed in the copy stops the build, named with `/` on
    // every system.
    let copy = app.join("kavach_modules").join("money");
    fs::write(
        copy.join("src/lib.kav"),
        "pub(out) fn cents(n: Int) -> Int {\n    n * 1\n}\n",
    )
    .unwrap();
    fs::write(copy.join("src/extra.kav"), "\n").unwrap();
    let refused = kavach(&app, &["run", "src/main.kav"]);
    assert!(!refused.status.success());
    let why = String::from_utf8_lossy(&refused.stderr);
    assert!(
        why.contains("kavach_modules/money/src/lib.kav (changed)")
            && why.contains("kavach_modules/money/src/extra.kav (added)"),
        "{why}"
    );

    // Deleted, it is fetched again at the locked commit, with the same sum.
    fs::remove_dir_all(&copy).unwrap();
    assert_eq!(stdout(&kavach(&app, &["run", "src/main.kav"])), "300\n");
    assert_eq!(locked_sum(&app), first);

    // `kavach update` fetches it again even at the same commit, so a
    // changed copy is replaced, not written into the lock.
    fs::write(copy.join("src/extra.kav"), "\n").unwrap();
    assert!(kavach(&app, &["update"]).status.success());
    assert_eq!(locked_sum(&app), first);
    assert!(!copy.join("src/extra.kav").exists());

    // A new commit gets a new sum.
    fs::write(
        lib.join("src/lib.kav"),
        "pub(out) fn cents(n: Int) -> Int {\n    n * 1000\n}\n",
    )
    .unwrap();
    git(&lib, &["commit", "-qam", "two"]);
    assert!(kavach(&app, &["update"]).status.success());
    assert_ne!(locked_sum(&app), first);
    assert_eq!(stdout(&kavach(&app, &["run", "src/main.kav"])), "3000\n");

    let _ = fs::remove_dir_all(&dir);
}

/// A package in a folder of a repository, added with `--dir`: its `can`
/// lists what its own code uses, not what the standard library's functions,
/// its tests or the repository's other packages do. The package beside it
/// shares its folder, fetched without the history.
#[test]
fn a_package_of_a_bigger_repository_is_added_with_only_what_it_uses() {
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-packages-dir-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let repo = dir.join("repo");
    let web = repo.join("packages/web");
    project(
        &web,
        "web",
        "\n[dependencies]\ncore = { path = \"../core\", can = [\"Clock\"] }\n",
    );
    fs::write(
        web.join("src/lib.kav"),
        "use core\nuse std.http\nuse std.net\n\npub(out) fn open(at: String) -> net.Listener ! Error uses Net {\n    try net.listen(at)\n}\n\npub(out) fn hello() -> http.Response {\n    http.text(200, core.name())\n}\n",
    )
    .unwrap();
    fs::create_dir_all(web.join("tests")).unwrap();
    fs::write(
        web.join("tests/wrong.kav"),
        "use std.fs\n\nfn main() uses Fs {\n    fs.nothing()\n}\n",
    )
    .unwrap();
    let core = repo.join("packages/core");
    project(&core, "core", "");
    fs::write(
        core.join("src/lib.kav"),
        "pub(out) fn name() -> String {\n    \"core\"\n}\n",
    )
    .unwrap();
    let other = repo.join("packages/other");
    project(&other, "other", "");
    fs::write(
        other.join("src/lib.kav"),
        "use std.fs\n\npub(out) fn read() -> String ! Error uses Fs {\n    try fs.read_text(\"a\")\n}\n",
    )
    .unwrap();
    git(&repo, &["init", "-q"]);
    for more in ["one", "two"] {
        fs::write(repo.join("README.md"), more).unwrap();
        git(&repo, &["add", "."]);
        git(&repo, &["commit", "-qm", more]);
    }
    let url = format!("file:///{}", repo.to_string_lossy().replace('\\', "/"))
        .replace("file:////", "file:///");
    let app = dir.join("app");
    project(&app, "app", "");
    fs::write(
        app.join("src/main.kav"),
        "use web\n\nfn main() {\n    print(web.hello().body)\n}\n",
    )
    .unwrap();

    let without = kavach(&app, &["add", "web", "--git", &url]);
    assert!(!without.status.success());
    let added = kavach(
        &app,
        &["add", "web", "--git", &url, "--dir", "packages/web"],
    );
    let why = String::from_utf8_lossy(&added.stderr).to_string();
    assert!(added.status.success(), "{why}");
    let toml = fs::read_to_string(app.join("kavach.toml")).unwrap();
    assert!(
        toml.contains("dir = \"packages/web\", can = [\"Net\"]"),
        "{toml}"
    );
    let checked = kavach(&app, &["check"]);
    let why = String::from_utf8_lossy(&checked.stderr).to_string();
    assert!(checked.status.success(), "{why}");
    // One copy for both, with no history.
    let copies: Vec<String> = fs::read_dir(app.join("kavach_modules"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
        .collect();
    assert_eq!(copies, ["web"]);
    assert!(app.join("kavach_modules/web/.git/shallow").is_file());
    let lock = fs::read_to_string(app.join("kavach.lock")).unwrap();
    assert!(
        lock.contains("name = \"core\"") && lock.contains("name = \"web\""),
        "{lock}"
    );
    // `--dir` is for a repository only.
    let refused = kavach(
        &app,
        &["add", "core", "--path", "../repo", "--dir", "packages/core"],
    );
    assert_eq!(refused.status.code(), Some(2));
    let _ = fs::remove_dir_all(&dir);
}
