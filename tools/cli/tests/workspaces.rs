// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Workspaces and packages in a folder of a repository (spec 10.12 and
//! 10.14, decision 0091): members share one `kavach.lock` and one
//! `kavach_modules/` at the root, use each other by `path`, and `check`
//! and `build` at the root run on each member; a git dependency's `dir`
//! picks its package, and a `dir` leaving the repository is refused.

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

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn members_share_one_lock_and_run_together() {
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-workspaces-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);

    // A repository holding a package in a folder of it.
    let repo = dir.join("repo");
    write(
        &repo.join("packages/greet/kavach.toml"),
        "[package]\nname = \"greet\"\n",
    );
    write(
        &repo.join("packages/greet/src/lib.kav"),
        "pub(out) fn hello(n: String) -> String {\n    `hello, {n}`\n}\n",
    );
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-qm", "one"]);
    let url = repo.to_string_lossy().replace('\\', "/");

    // The workspace: a library and an app that uses it and the package.
    let ws = dir.join("ws");
    write(
        &ws.join("kavach.toml"),
        "[workspace]\nmembers = [\"packages/*\"]\n",
    );
    write(
        &ws.join("packages/router/kavach.toml"),
        "[package]\nname = \"router\"\n",
    );
    write(
        &ws.join("packages/router/src/lib.kav"),
        "pub(out) fn route(p: String) -> String\n    example route(\"/a\") == \"route /a\"\n{\n    `route {p}`\n}\n",
    );
    let app = ws.join("packages/app");
    write(
        &app.join("kavach.toml"),
        &format!(
            "[package]\nname = \"app\"\n\n[dependencies]\nrouter = {{ path = \"../router\" }}\ngreet = {{ git = \"{url}\", dir = \"packages/greet\" }}\n"
        ),
    );
    write(
        &app.join("src/main.kav"),
        "use router\nuse greet\n\nfn main() {\n    print(router.route(\"/\"))\n    print(greet.hello(\"ws\"))\n}\n",
    );

    // A command that needs every name's meaning fetches them, as `check`
    // does, from the root too.
    let renamed = kavach(&ws, &["rename", "route", "way", "--dry-run"]);
    assert!(renamed.status.success(), "{}", text(&renamed));
    let updated = kavach(&app, &["update"]);
    assert!(updated.status.success(), "{}", text(&updated));
    // One lock and one `kavach_modules/`, at the root.
    assert!(ws.join("kavach.lock").is_file());
    assert!(ws.join("kavach_modules/greet").is_dir());
    assert!(!app.join("kavach.lock").exists() && !app.join("kavach_modules").exists());
    let ran = kavach(&app, &["run"]);
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "route /\nhello, ws\n",
        "{}",
        text(&ran)
    );

    // `update`, in a member or at the root, updates the one lock: a commit
    // made since is in it, whichever asks.
    let locked = || fs::read_to_string(ws.join("kavach.lock")).unwrap();
    for from in [&app, &ws] {
        let before = locked();
        assert!(before.contains("name = \"greet\""), "{before}");
        git(&repo, &["commit", "-q", "--allow-empty", "-m", "next"]);
        let updated = kavach(from, &["update"]);
        assert!(updated.status.success(), "{}", text(&updated));
        assert!(
            text(&updated).contains("2 dependencies"),
            "{}",
            text(&updated)
        );
        let after = locked();
        assert!(
            after.contains("name = \"greet\"") && after != before,
            "{after}"
        );
    }

    // The app's tests run none of the router's examples (spec 10.12).
    let tested = kavach(&app, &["test"]);
    assert!(!text(&tested).contains("route"), "{}", text(&tested));

    // At the root: each member in the order listed, folders sorted.
    let checked = kavach(&ws, &["check"]);
    assert!(checked.status.success(), "{}", text(&checked));
    let out = text(&checked);
    let (a, r) = (
        out.find("== packages/app").unwrap(),
        out.find("== packages/router").unwrap(),
    );
    assert!(a < r, "{out}");
    let built = kavach(&ws, &["build"]);
    assert!(built.status.success(), "{}", text(&built));
    assert!(text(&built).contains("a library"), "{}", text(&built));

    // A member that fails makes the whole command fail.
    write(
        &ws.join("packages/router/src/lib.kav"),
        "pub(out) fn route(p: String) -> String {\n    p + 1\n}\n",
    );
    let broken = kavach(&ws, &["check"]);
    assert!(!broken.status.success(), "{}", text(&broken));

    // A `dir` leaving the repository is refused.
    write(
        &app.join("kavach.toml"),
        &format!(
            "[package]\nname = \"app\"\n\n[dependencies]\ngreet = {{ git = \"{url}\", dir = \"../secrets\" }}\n"
        ),
    );
    let refused = kavach(&app, &["update"]);
    assert!(!refused.status.success());
    assert!(
        text(&refused).contains("inside the repository"),
        "{}",
        text(&refused)
    );
    let _ = fs::remove_dir_all(&dir);
}

/// The shared lock holds every member's git dependencies and no folder, so
/// it is the same whichever member was checked last, the root too when it
/// is a package itself (spec 10.14).
#[test]
fn the_lock_doesnt_change_with_the_member_checked() {
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-workspace-lock-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let library = |at: &Path, name: &str| {
        write(
            &at.join("kavach.toml"),
            &format!("[package]\nname = \"{name}\"\n"),
        );
        write(&at.join("src/lib.kav"), "pub(out) const one = 1\n");
    };
    let ws = dir.join("ws");
    // Each member, the root the first, uses a folder and a repository.
    for (member, folder, repo) in [("", "red", "tea"), ("apps/two", "blue", "soda")] {
        library(&ws.join("packages").join(folder), folder);
        let at = dir.join(repo);
        library(&at, repo);
        git(&at, &["init", "-q"]);
        git(&at, &["add", "-A"]);
        git(&at, &["commit", "-qm", "one"]);
        let up = if member.is_empty() { "" } else { "../../" };
        let members = match member {
            "" => "\n[workspace]\nmembers = [\"apps/*\"]\n",
            _ => "",
        };
        let url = at.to_string_lossy().replace('\\', "/");
        write(
            &ws.join(member).join("kavach.toml"),
            &format!(
                "[package]\nname = \"app\"\n\n[dependencies]\n{folder} = {{ path = \"{up}packages/{folder}\" }}\n{repo} = {{ git = \"{url}\" }}\n{members}"
            ),
        );
        write(
            &ws.join(member).join("src/main.kav"),
            &format!("use {folder}\nuse {repo}\n\nprint({folder}.one + {repo}.one)\n"),
        );
    }
    let (main, two) = ("src/main.kav", "apps/two/src/main.kav");
    let mut locks = Vec::new();
    for file in [main, two, main, two] {
        let checked = kavach(&ws, &["check", file]);
        assert!(checked.status.success(), "{}", text(&checked));
        locks.push(fs::read_to_string(ws.join("kavach.lock")).unwrap());
    }
    let both = &locks[1];
    assert!(
        both.contains("\"tea\"") && both.contains("\"soda\""),
        "{both}"
    );
    assert!(!both.contains("path ="), "{both}");
    assert!(locks[2..].iter().all(|l| l == both), "{locks:?}");
    let _ = fs::remove_dir_all(&dir);
}

/// What a workspace may not be (spec 10.14), each a mistake in the root's
/// `kavach.toml` that names where.
#[test]
fn a_workspace_lists_each_package_once_and_holds_no_other() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-workspaces-wrong-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let main = "fn main() {\n    print(1)\n}\n";
    let member = |name: &str, more: &str| {
        let toml = format!("[package]\nname = \"{name}\"\n{more}");
        write(&dir.join(name).join("kavach.toml"), &toml);
        write(&dir.join(name).join("src/main.kav"), main);
    };
    member("shop", "");
    member("nested", "\n[workspace]\nmembers = []\n");
    let check = |root: &str| {
        write(&dir.join("kavach.toml"), root);
        let out = kavach(&dir, &["check"]);
        (out.status.code(), text(&out))
    };
    for (members, why) in [
        ("[\"shop\", \"sh*\"]", "`shop` is in `members` twice"),
        ("[\"shp\"]", "`shp` has no kavach.toml"),
        ("[\"../shop\"]", "`../shop` isn't a folder inside"),
        (
            "[\"nested\"]",
            "`nested` has a `[workspace]` of its own: a workspace isn't inside another",
        ),
    ] {
        let (code, said) = check(&format!("[workspace]\nmembers = {members}\n"));
        assert_eq!(code, Some(1), "{said}");
        assert!(said.contains(why), "{said}");
        assert!(said.contains("--> kavach.toml:2"), "{said}");
        // And for tools, with its code (spec 13.6).
        let out = kavach(&dir, &["check", "--format", "json"]);
        let json = String::from_utf8_lossy(&out.stdout).to_string();
        assert!(
            json.starts_with("{\"file\":\"kavach.toml\",\"line\":2,"),
            "{json}"
        );
        assert!(json.contains("\"code\":\"settings\""), "{json}");
    }
    // The root's own program needs a `[package]`.
    write(&dir.join("src/main.kav"), main);
    let (code, said) = check("[workspace]\nmembers = [\"shop\"]\n");
    assert_eq!(code, Some(1), "{said}");
    assert!(said.contains("no `[package]`"), "{said}");
    let (code, said) = check("[package]\nname = \"all\"\n\n[workspace]\nmembers = [\"shop\"]\n");
    assert_eq!(code, Some(0), "{said}");
    fs::remove_dir_all(&dir).unwrap();
}

/// A library's root module has the package's name, so a module of `src/`
/// may not have it too (spec 10.12); a program's may.
#[test]
fn a_librarys_module_is_not_named_as_the_package() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-own-module-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    write(&dir.join("kavach.toml"), "[package]\nname = \"shop\"\n");
    write(
        &dir.join("src/shop.kav"),
        "pub fn open() -> Bool {\n    true\n}\n",
    );
    write(
        &dir.join("src/main.kav"),
        "use shop\n\nfn main() {\n    print(shop.open())\n}\n",
    );
    let out = kavach(&dir, &["run"]);
    assert_eq!(text(&out), "true\n");
    write(&dir.join("src/lib.kav"), "pub fn x() -> Int {\n    1\n}\n");
    let out = kavach(&dir, &["check"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(
        text(&out).contains("`use shop` names two modules"),
        "{}",
        text(&out)
    );
    fs::remove_dir_all(&dir).unwrap();
}

/// `kavach fmt` with no file at a workspace's root formats each member's
/// files too (spec 10.5, 10.14).
#[test]
fn fmt_at_the_root_formats_the_members() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-workspaces-fmt-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    write(
        &dir.join("kavach.toml"),
        "[workspace]\nmembers = [\"shop\"]\n",
    );
    write(
        &dir.join("shop/kavach.toml"),
        "[package]\nname = \"shop\"\n",
    );
    let main = dir.join("shop/src/main.kav");
    write(&main, "fn main() {\nprint(1)\n}\n");
    let out = kavach(&dir, &["fmt", "--check"]);
    let said = text(&out).replace('\\', "/");
    assert_eq!(out.status.code(), Some(1), "{said}");
    assert!(said.contains("not formatted: shop/src/main.kav"), "{said}");
    assert_eq!(kavach(&dir, &["fmt"]).status.code(), Some(0));
    let tidy = fs::read_to_string(&main).unwrap();
    assert_eq!(tidy, "fn main() {\n    print(1)\n}\n");
    fs::remove_dir_all(&dir).unwrap();
}

/// A package inside a library's folder that uses it by `path`, with no
/// `[workspace]` (spec 13.5): its uses are found and changed, from either
/// folder.
#[test]
fn a_package_inside_that_uses_the_library_is_looked_at_too() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-inner-package-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let package = |name: &str, more: &str| {
        format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2026\"\n{more}")
    };
    write(&dir.join("kavach.toml"), &package("shapes", ""));
    write(
        &dir.join("src/calls.kav"),
        "pub(out) fn give_area(w: Int) -> Int {\n    w * w\n}\n",
    );
    write(&dir.join("src/lib.kav"), "pub(out) use calls.{give_area}\n");
    let uses = "\n[dependencies]\nshapes = { path = \"..\" }\n";
    write(&dir.join("media/kavach.toml"), &package("media", uses));
    let video = dir.join("media/src/video.kav");
    write(
        &video,
        "use shapes\n\npub(out) fn twice(w: Int) -> Int {\n    shapes.give_area(w) * 2\n}\n",
    );
    write(
        &dir.join("media/src/lib.kav"),
        "pub(out) use video.{twice}\n",
    );
    // It uses nothing of the others, so it is no part of them.
    write(&dir.join("other/kavach.toml"), &package("other", ""));
    write(
        &dir.join("other/src/lib.kav"),
        "pub(out) fn give_area() -> Int {\n    1\n}\n",
    );

    for from in [dir.clone(), dir.join("media")] {
        let out = kavach(&from, &["callers", "give_area"]);
        let said = text(&out);
        assert!(out.status.success(), "{said}");
        assert!(said.contains("shapes.give_area(w) * 2"), "{said}");
        assert!(said.contains("use calls.{give_area}"), "{said}");
        assert!(!said.contains("other"), "{said}");
    }
    for (from, old, new) in [
        (dir.join("media"), "give_area", "area_of"),
        (dir.clone(), "area_of", "area"),
    ] {
        let out = kavach(&from, &["rename", old, new]);
        assert!(out.status.success(), "{}", text(&out));
        let all = [&video, &dir.join("src/lib.kav"), &dir.join("src/calls.kav")]
            .map(|f| fs::read_to_string(f).unwrap());
        assert!(all.iter().all(|t| !t.contains(old)), "{all:?}");
        assert!(all[0].contains(&format!("shapes.{new}(w) * 2")), "{all:?}");
    }
    let _ = fs::remove_dir_all(&dir);
}
