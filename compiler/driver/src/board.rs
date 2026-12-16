// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Boards (spec 10.19, decision 0222): `[build] board` names a
//! dependency whose `kavach.toml` has a `[board]` table, which says what
//! the board's processor is, where its memory is and how to run a built
//! program on it.

use serde::Deserialize;
use std::path::{Path, PathBuf};

/// A board package's `[board]` (spec 10.19).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BoardTable {
    target: String,
    cpu: String,
    linker_script: String,
    #[serde(default)]
    run: Vec<String>,
}

/// The board a project is built for.
#[derive(Clone, Debug)]
pub struct Board {
    /// The board package's name, as `[build] board` gives it.
    pub name: String,
    pub target: String,
    pub cpu: String,
    pub linker_script: PathBuf,
    /// The command that runs a built file, `{elf}` standing for its path;
    /// empty when the board has none.
    pub run: Vec<String>,
    /// The C files of the board and of every other package (spec 10.7).
    pub c: Vec<crate::c_sources::CPackage>,
    /// How many tasks may run at once, and each one's stack's bytes
    /// (`[build] tasks`, `task_stack`).
    pub tasks: (u32, u32),
}

impl Board {
    /// The command that runs the built file `elf`, if the board has one.
    pub fn run_command(&self, elf: &Path) -> Option<std::process::Command> {
        let (program, args) = self.run.split_first()?;
        let mut cmd = std::process::Command::new(program);
        let elf = elf.display().to_string();
        cmd.args(args.iter().map(|a| a.replace("{elf}", &elf)));
        Some(cmd)
    }
}

/// The board the project of `file` names in `[build] board`, or `None`
/// when it names none.
pub fn of_file(file: &Path) -> Result<Option<Board>, String> {
    let config = crate::Config::for_file(file)?;
    let (Some(name), Some(root)) = (config.build.board.clone(), config.root.clone()) else {
        return Ok(None);
    };
    let tasks = (
        config.build.tasks.unwrap_or(4),
        config.build.task_stack.unwrap_or(2048),
    );
    let many = !(1..=16).contains(&tasks.0);
    if many || tasks.1 < 512 {
        let key = if many { "tasks" } else { "task_stack" };
        return Err(format!(
            "`[build] tasks` is from 1 to 16, and `task_stack` at least 512 bytes (spec 10.19){}",
            at(&root, "build", key)
        ));
    }
    let mut board = of_project(&root, &name)?;
    board.tasks = tasks;
    Ok(Some(board))
}

/// Where `key` of `[section]` is written, for a message's last line.
fn at(root: &Path, section: &str, key: &str) -> String {
    crate::toml_places::place(root, section, key).unwrap_or_default()
}

/// The key of a board's `[board]` a mistake is about: the first one that
/// is unknown or of the wrong type, or the table's first when one is
/// missing.
fn wrong_key(section: &toml::Value) -> Option<&str> {
    let table = section.as_table()?;
    let fits = |key: &str, v: &toml::Value| match key {
        "target" | "cpu" | "linker_script" => v.is_str(),
        "run" => (v.as_array()).is_some_and(|xs| xs.iter().all(toml::Value::is_str)),
        _ => false,
    };
    let wrong = table.iter().find(|(k, v)| !fits(k, v));
    wrong
        .or_else(|| table.iter().next())
        .map(|(k, _)| k.as_str())
}

fn of_project(root: &Path, name: &str) -> Result<Board, String> {
    let packages = crate::deps::resolve(root, false)?;
    let Some(package) = packages.iter().find(|p| p.name == name) else {
        return Err(format!(
            "`[build] board` names `{name}`, which isn't a dependency: add it under `[dependencies]` (spec 10.19){}",
            at(root, "build", "board")
        ));
    };
    let file = package.root.join("kavach.toml");
    let text = std::fs::read_to_string(&file)
        .map_err(|e| format!("can't read {}: {e}", file.display()))?;
    let table: toml::Table = text
        .parse()
        .map_err(|e| format!("{}: {e}", file.display()))?;
    let Some(section) = table.get("board") else {
        return Err(format!(
            "`{name}` is not a board package: its kavach.toml has no `[board]` (spec 10.19){}",
            at(root, "build", "board")
        ));
    };
    let board: BoardTable = section.clone().try_into().map_err(|e: toml::de::Error| {
        let key = wrong_key(section).unwrap_or_default();
        format!(
            "`{key}` in `[board]`: {} (spec 10.19){}",
            e.message(),
            at(&package.root, "board", key)
        )
    })?;
    let linker_script = package.root.join(&board.linker_script);
    if !linker_script.is_file() {
        return Err(format!(
            "`linker_script` in `[board]`: {} isn't there (spec 10.19){}",
            linker_script.display(),
            at(&package.root, "board", "linker_script")
        ));
    }
    Ok(Board {
        name: name.to_string(),
        target: board.target,
        cpu: board.cpu,
        linker_script,
        run: board.run,
        c: crate::c_sources::of_project(root)?,
        tasks: (4, 2048),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_run_command_names_the_file() {
        let board = Board {
            name: "b".into(),
            target: "thumbv7m-none-eabi".into(),
            cpu: "cortex-m3".into(),
            linker_script: PathBuf::from("link.ld"),
            run: vec!["qemu".into(), "-kernel".into(), "{elf}".into()],
            c: vec![],
            tasks: (4, 2048),
        };
        let cmd = board.run_command(Path::new("out.elf")).expect("a command");
        let args: Vec<_> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(args, ["-kernel", "out.elf"]);
        let none = Board {
            run: vec![],
            ..board
        };
        assert!(none.run_command(Path::new("out.elf")).is_none());
    }

    #[test]
    fn a_board_mistake_names_its_key() {
        let key = |extra: &str| {
            let text = format!("cpu = \"c\"\nlinker_script = \"l\"\n{extra}");
            let table = toml::Value::Table(text.parse().expect("toml"));
            wrong_key(&table).map(String::from)
        };
        assert_eq!(key("ram = 3\n").as_deref(), Some("ram"));
        assert_eq!(key("run = \"qemu\"\n").as_deref(), Some("run"));
        // `target` is missing: the table's first key.
        assert_eq!(key("").as_deref(), Some("cpu"));
    }

    #[test]
    fn a_board_table_lists_only_its_keys() {
        let good: Result<BoardTable, _> =
            toml::from_str("target = \"t\"\ncpu = \"c\"\nlinker_script = \"l\"\n");
        assert!(good.is_ok());
        let bad: Result<BoardTable, _> =
            toml::from_str("target = \"t\"\ncpu = \"c\"\nlinker_script = \"l\"\nram = 3\n");
        assert!(bad.is_err());
    }
}
