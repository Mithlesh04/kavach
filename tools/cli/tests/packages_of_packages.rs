// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A package fetched from git whose own dependencies come from git too
//! (spec 10.12): they are fetched into the same `kavach_modules/`, the
//! project's entry decides a version, two packages that differ stop the
//! build, and nothing comes in unseen: no `unsafe` code, and no folder of
//! this computer. `https://example.invalid/` is a folder here: git is
//! told so, and the network isn't used.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Repos(PathBuf);

impl Repos {
    /// A repository with one library, at tag `v1`.
    fn add(&self, name: &str, extra: &str, code: &str) {
        let dir = self.0.join("repos").join(name);
        package(&dir, name, extra, "lib.kav", code);
        git(&dir, &["init", "-q"]);
        self.tag(name, "v1");
    }

    fn tag(&self, name: &str, tag: &str) {
        let dir = self.0.join("repos").join(name);
        git(&dir, &["add", "."]);
        git(&dir, &["commit", "-qm", tag]);
        git(&dir, &["tag", tag]);
    }

    /// Runs a new project with these dependencies: what it prints, or
    /// why it can't.
    fn run(&self, name: &str, deps: &str, code: &str) -> Result<String, String> {
        let app = self.0.join(name);
        package(
            &app,
            name,
            &format!("\n[dependencies]\n{deps}"),
            "main.kav",
            code,
        );
        let repos = self.0.join("repos").to_string_lossy().replace('\\', "/");
        let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
            .args(["run", "src/main.kav"])
            .current_dir(&app)
            .env("GIT_CONFIG_COUNT", "1")
            .env("GIT_CONFIG_KEY_0", format!("url.{repos}/.insteadOf"))
            .env("GIT_CONFIG_VALUE_0", "https://example.invalid/")
            .output()
            .unwrap();
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).into_owned())
        } else {
            Err(String::from_utf8_lossy(&out.stderr).into_owned())
        }
    }
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}");
}

fn package(dir: &Path, name: &str, extra: &str, file: &str, code: &str) {
    fs::create_dir_all(dir.join("src")).unwrap();
    let head = format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2026\"\n");
    fs::write(dir.join("kavach.toml"), head + extra).unwrap();
    fs::write(dir.join("src").join(file), code).unwrap();
}

/// An entry for `name`, at `tag`, with more keys.
fn at(name: &str, tag: &str, more: &str) -> String {
    format!("{name} = {{ git = \"https://example.invalid/{name}\", tag = \"{tag}\"{more} }}\n")
}

fn needs(entry: &str) -> String {
    format!("\n[dependencies]\n{entry}")
}

#[test]
fn a_fetched_package_fetches_its_own() {
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "kavach-packages-of-packages-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    let all = Repos(dir.clone());
    let money = "pub(out) fn cents(n: Int) -> Int {\n    n * 100\n}\n";
    all.add("money", "", money);
    let lib = dir.join("repos/money/src/lib.kav");
    fs::write(&lib, money.replace("100", "1000")).unwrap();
    all.tag("money", "v2");
    let price = "use money\n\npub(out) fn price() -> Int {\n    money.cents(3)\n}\n";
    all.add("shop", &needs(&at("money", "v1", "")), price);
    all.add("cafe", &needs(&at("money", "v2", "")), price);

    // The dependency of a dependency is fetched beside it, and locked.
    let shop = at("shop", "v1", "");
    let main = "use shop\n\nfn main() {\n    print(shop.price())\n}\n";
    assert_eq!(all.run("app", &shop, main), Ok("300\n".to_string()));
    assert!(dir.join("app/kavach_modules/money/src/lib.kav").is_file());
    let lock = fs::read_to_string(dir.join("app/kavach.lock")).unwrap();
    assert_eq!(lock.matches("[[package]]").count(), 2, "{lock}");
    assert_eq!(all.run("app", &shop, main), Ok("300\n".to_string()));

    // The project's own entry decides, wherever it is written.
    for deps in [
        shop.clone() + &at("money", "v2", ""),
        at("money", "v2", "") + &shop,
    ] {
        let _ = fs::remove_dir_all(dir.join("decides"));
        assert_eq!(all.run("decides", &deps, main), Ok("3000\n".to_string()));
    }

    // Two packages that differ, and a project that doesn't say.
    let both = shop.clone() + &at("cafe", "v1", "");
    let why = all.run("differ", &both, main).unwrap_err();
    assert!(
        why.contains("`cafe` uses `money` at tag `v2`, and `shop` at tag `v1`")
            && why.contains("name the one to use in the project's `[dependencies]`"),
        "{why}"
    );
    let chosen = both + &at("money", "v1", "");
    assert_eq!(all.run("differ", &chosen, main), Ok("300\n".to_string()));

    // One name, two repositories.
    let other = "money = { git = \"https://example.invalid/shop\", tag = \"v1\" }\n";
    let why = all.run("names", &(shop + other), main).unwrap_err();
    assert!(why.contains("two packages are named `money`"), "{why}");

    // No `unsafe` code that the project didn't allow.
    let one = "pub(out) fn one() -> Int {\n    1\n}\n";
    all.add("raw", "unsafe = true\n", one);
    let uses = "use raw\n\npub(out) fn one() -> Int {\n    raw.one()\n}\n";
    all.add("user", &needs(&at("raw", "v1", ", unsafe = true")), uses);
    let main = "use user\n\nfn main() {\n    print(user.one())\n}\n";
    let why = all.run("unseen", &at("user", "v1", ""), main).unwrap_err();
    assert!(
        why.contains("write `unsafe = true` in the entry of `user`"),
        "{why}"
    );
    let allowed = at("user", "v1", ", unsafe = true");
    assert_eq!(all.run("unseen", &allowed, main), Ok("1\n".to_string()));

    // No folder of this computer, as a `path` or as a repository.
    let folder = dir.join("repos/money").to_string_lossy().replace('\\', "/");
    all.add(
        "taker",
        &needs(&format!("money = {{ git = \"{folder}\" }}\n")),
        one,
    );
    all.add("looker", &needs("money = { path = \"../money\" }\n"), one);
    for name in ["taker", "looker"] {
        let main = format!("use {name}\n\nfn main() {{\n    print({name}.one())\n}}\n");
        let why = all.run("folders", &at(name, "v1", ""), &main).unwrap_err();
        assert!(
            why.contains("a fetched package can't name one") || why.contains("no folder"),
            "{name}: {why}"
        );
    }

    let _ = fs::remove_dir_all(&dir);
}

/// A fetched package names another of its repository with `path`: that
/// package, at the same commit, as `git` and `dir` would name it.
#[test]
fn a_fetched_package_names_its_neighbour_by_path() {
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-neighbours-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let all = Repos(dir.clone());
    let repo = dir.join("repos/rath");
    let cents = "pub(out) fn cents(n: Int) -> Int {\n    n * 100\n}\n";
    package(&repo.join("packages/coins"), "coins", "", "lib.kav", cents);
    let price = "use coins\n\npub(out) fn price() -> Int {\n    coins.cents(3)\n}\n";
    let near = needs("coins = { path = \"../coins\" }\n");
    package(
        &repo.join("packages/router"),
        "router",
        &near,
        "lib.kav",
        price,
    );
    git(&repo, &["init", "-q"]);
    all.tag("rath", "v1");

    let entry = "router = { git = \"https://example.invalid/rath\", tag = \"v1\", dir = \"packages/router\" }\n";
    let main = "use router\n\nfn main() {\n    print(router.price())\n}\n";
    assert_eq!(all.run("app", entry, main), Ok("300\n".to_string()));
    let lock = fs::read_to_string(dir.join("app/kavach.lock")).unwrap();
    assert_eq!(lock.matches("[[package]]").count(), 2, "{lock}");
    // One copy of the repository holds both.
    let modules = dir.join("app/kavach_modules");
    let shared = modules.join("router/packages/coins/src/lib.kav");
    assert!(shared.is_file() && !modules.join("coins").exists());
    let _ = fs::remove_dir_all(&dir);
}
