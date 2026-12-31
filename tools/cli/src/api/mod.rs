// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach api check` (spec 12.5): what would break the packages that use
//! this library, compared with its last released version in git.

mod compare;
mod offers;

use compare::breaks;
use kavach_driver::{Config, Layout};
use std::path::Path;
use std::process::{Command, ExitCode};

/// `kavach api check [--against <ref>]`.
pub(crate) fn check(against: Option<&str>) -> ExitCode {
    match compared(against) {
        Ok(code) => code,
        Err(why) => crate::problem(&why),
    }
}

fn compared(against: Option<&str>) -> Result<ExitCode, String> {
    let root = crate::project::root()
        .ok_or("no kavach.toml here or above: `kavach api check` runs in a library's project")?;
    let layout = Layout::of(&root)?;
    if !layout.lib.is_file() {
        return Err(format!(
            "this package has no {}, so it offers other packages nothing to check (spec 10.3)",
            layout.shown(&layout.lib)
        ));
    }
    let against = match against {
        Some(given) => given.to_string(),
        None => git(&root, &["describe", "--tags", "--abbrev=0"]).map_err(|_| {
            "no git tag to compare with: tag each release, or name a tag, branch or commit with `--against <ref>`"
        })?,
    };
    let old_root = std::env::temp_dir().join(format!("kavach-api-{}", std::process::id()));
    let old = old_version(&root, &against, &old_root);
    let _ = std::fs::remove_dir_all(&old_root);
    let (old, was) = old?;
    let config = Config::for_file(&layout.lib)?;
    let now = offers::offers(&layout)?;

    let defaults = [default_caps(&was), default_caps(&config)];
    let mut found = breaks(&old, &now, [&defaults[0], &defaults[1]]);
    let new_defaults = (defaults[1].iter()).filter(|c| !defaults[0].contains(c));
    found.extend(new_defaults.map(|c| compare::Break {
        name: "[capabilities] default".into(),
        why: format!("`{c}` is new: it is part of every signature"),
        at: ("kavach.toml".into(), 1),
        never: false,
    }));

    let (from, to) = (&was.package.version, &config.package.version);
    let name = match config.package.name.is_empty() {
        true => "this library",
        false => &config.package.name,
    };
    println!("{name} {to} against {against}");
    if found.is_empty() {
        println!("no breaking changes");
        return Ok(ExitCode::SUCCESS);
    }
    for b in &found {
        println!("✗ {}: {}\n    {}:{}", b.name, b.why, b.at.0, b.at.1);
    }
    let changes = match found.len() {
        1 => "1 breaking change".to_string(),
        n => format!("{n} breaking changes"),
    };
    let next = next_breaking(from);
    if numbers(to) < next {
        let next = next.map(|n| n.to_string()).join(".");
        println!("{changes}: they need version {next}, and kavach.toml says {to}");
        return Ok(ExitCode::from(1));
    }
    if found.iter().any(|b| b.never) {
        println!("{changes}: a function goes one release after it is marked `deprecated`");
        return Ok(ExitCode::from(1));
    }
    println!("{changes}, as version {to} may have after {from}");
    Ok(ExitCode::SUCCESS)
}

/// What the version at `against` offered, and its `kavach.toml`. Its files
/// are written to `folder`, outside the repository, to be read as any
/// project's.
fn old_version(
    root: &Path,
    against: &str,
    folder: &Path,
) -> Result<(offers::Offers, Config), String> {
    // A name git could read as an option names no version.
    if against.starts_with('-') {
        return Err(format!("`{against}` is no tag, branch or commit"));
    }
    let commit = format!("{against}^{{commit}}");
    git(root, &["rev-parse", "--verify", "--quiet", &commit])
        .map_err(|_| format!("`{against}` is no tag, branch or commit of this repository"))?;
    let listed = git(
        root,
        &[
            "-c",
            "core.quotePath=false",
            "ls-tree",
            "-r",
            "--name-only",
            against,
            ".",
        ],
    )?;
    let wanted = |p: &&str| p.ends_with(".kav") || *p == "kavach.toml";
    for path in listed.lines().filter(wanted) {
        let text = git(root, &["show", &format!("{against}:./{path}")])?;
        let to = folder.join(path);
        let made = to.parent().map_or(Ok(()), std::fs::create_dir_all);
        made.and_then(|()| std::fs::write(&to, text))
            .map_err(|e| format!("can't write {}: {e}", to.display()))?;
    }
    if !folder.join("kavach.toml").is_file() {
        return Err(format!("`{against}` has no kavach.toml in this folder"));
    }
    let layout = Layout::of(folder)?;
    let offers = offers::offers(&layout).map_err(|e| format!("in {against}, {e}"))?;
    Ok((offers, Config::for_file(&layout.lib)?))
}

fn default_caps(c: &Config) -> Vec<String> {
    let usual = || vec!["Console".to_string()];
    c.capabilities.default.clone().unwrap_or_else(usual)
}

/// The three numbers of a version: `1.2.0`; a missing one is 0.
fn numbers(version: &str) -> [u64; 3] {
    let plain = version.split(['-', '+']).next().unwrap_or(version);
    let mut parts = plain.split('.').map(|n| n.trim().parse().unwrap_or(0));
    std::array::from_fn(|_| parts.next().unwrap_or(0))
}

/// The first version after `from` that may break (spec 12.5): `2.0.0`
/// after `1.4.2`, and `0.4.0` after `0.3.1`.
fn next_breaking(from: &str) -> [u64; 3] {
    match numbers(from) {
        [0, second, _] => [0, second + 1, 0],
        [first, ..] => [first + 1, 0, 0],
    }
}

/// What git prints with `args` in `root`, or why it failed.
fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .map_err(|e| format!("can't run git: {e}"))?;
    match out.status.success() {
        true => Ok(String::from_utf8_lossy(&out.stdout).trim_end().to_string()),
        false => Err(format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::{next_breaking, numbers};

    #[test]
    fn a_breaking_change_needs_the_next_first_number() {
        for (from, next) in [
            ("1.4.2", [2, 0, 0]),
            ("0.3.1", [0, 4, 0]),
            ("0.0.7", [0, 1, 0]),
            ("2.0.0-beta.1", [3, 0, 0]),
            ("1.2", [2, 0, 0]),
        ] {
            assert_eq!(next_breaking(from), next, "{from}");
        }
        assert!(numbers("1.10.0") > numbers("1.9.3"));
    }
}
