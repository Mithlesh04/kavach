// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Where a setting is written in `kavach.toml`, for the last line of a
//! message about it, `\n  --> kavach.toml:<line>`: a tool then reads the
//! message as a mistake in that file, code `settings` (spec 13.6).

use crate::config::relative_path;
use std::path::Path;

/// Where `key` of `[section]` is written in the `kavach.toml` at `root`:
/// its `key = …` line, or its own `[section.key]` header. `None` when the
/// file doesn't write it.
pub(crate) fn place(root: &Path, section: &str, key: &str) -> Option<String> {
    let file = root.join("kavach.toml");
    let text = std::fs::read_to_string(&file).ok()?;
    let mut inside = false;
    for (n, line) in text.lines().enumerate() {
        // A comment after the setting isn't part of it.
        let line = line.split_once('#').map_or(line, |(l, _)| l).trim();
        let found = if line.starts_with('[') {
            inside = line == format!("[{section}]");
            line == format!("[{section}.{key}]")
        } else {
            let rest = line.strip_prefix(key).map(str::trim_start);
            inside && rest.is_some_and(|r| r.starts_with('='))
        };
        if found {
            let file = std::fs::canonicalize(&file).unwrap_or(file);
            return Some(format!("\n  --> {}:{}", relative_path(&file), n + 1));
        }
    }
    None
}

/// Where dependency `name` of the `kavach.toml` at `root` writes `key`,
/// or the dependency itself; empty when the file doesn't say.
pub(crate) fn dependency(root: &Path, name: &str, key: Option<&str>) -> String {
    let own = key.and_then(|k| place(root, &format!("dependencies.{name}"), k));
    own.or_else(|| place(root, "dependencies", name))
        .unwrap_or_default()
}
