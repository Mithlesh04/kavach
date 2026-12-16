# 0305. A project sets its own layout and length limits

- **Status:** Accepted (a maintainer, 2026-12-16)
- **Date:** 2026-12-16
- **Changes:** spec [10.3](../spec/10-modules-and-packages/03-project-layout.md#a-layout-of-your-own), [10.4](../spec/10-modules-and-packages/04-kavach-toml.md), [10.11](../spec/10-modules-and-packages/11-settings-reference.md), [12.1](../spec/12-maintainability.md#121-file-and-function-length)

## Context

Where files go, what they are called and how long they may be isn't part of the core language: no program means something else because its folder is `app/` and not `src/`. Yet `src/`, `src/main.kav`, `src/lib.kav` and `tests/` were fixed. A team that moves code to Kavach, or keeps several languages in one repository, often has a layout already.

The length limits ([decision 0009](0009-size-limits-and-enforced-architecture.md)) could be changed in a project, but not for a file in no project: nothing could make `kavach run long.kav` run. The error didn't say that a setting exists, and `include` and `exclude` were accepted and not read.

## Decision

1. Kavach's layout and limits are **defaults**. A project may change them in `kavach.toml`; one that says nothing gets today's.
2. A new section `[layout]` has four keys: `source` (`"src"`), `main` (`"main.kav"`) and `lib` (`"lib.kav"`), which are files in the source folder, and `tests` (`"tests"`).
3. Every tool asks one function where the folders are (`kavach_driver::Layout`), so none of them can disagree.
4. A package's layout is its own. A project that uses a package, or a workspace with members, says nothing about theirs.
5. `source = "."` is for a small project with its files beside `kavach.toml`. The tests folder, `kavach_modules/`, folders whose names start with `.` and folders with a `kavach.toml` of their own aren't part of it.
6. In a file of no project, a file over 500 lines is a **warning**, not an error.
7. The message about a long file first suggests how to split it, then names the two settings that allow it.
8. `[limits] include` and `exclude` are built: which files are counted, the program's own and other text files.
9. A module's name still comes from its file's path in the source folder: the language needs that one.

## Consequences

- A project with another layout works with every command, the language server and the MCP server.
- Reading a project starts with one more place to look, its `[layout]`. Most projects have none, as `kavach new` writes none.
- `kavach run long.kav` runs a lone file of any length, with a warning.
- A setting that names a file or folder that isn't there is an error, so a misspelled one isn't ignored.

## Alternatives considered

- **Keys in `[package]`, as Cargo's `[lib] path` and npm's `main`:** `[package]` says what the package is. Four keys on where its files are make a topic of their own, as `[limits]` and `[test]` are.
- **`main` as a path from `kavach.toml`** (`main = "app/start.kav"`), as Cargo's `path`: it names the source folder twice, and allows a main file outside it, whose modules would then be unclear.
- **Finding the layout by looking** (a `main.kav` anywhere), as Python's setuptools does: a stray file would change what a project is.
- **No fixed folders at all, as Go:** a Go package is a folder, and one folder holds one package. A Kavach module is a file, so a project needs to say where its modules start.
- **Several source folders:** a workspace does that, with a name for each part.
- **A list of files to leave out of the source folder:** nobody asked for it, and a folder of its own does the same.
- **No limit at all for a file in no project:** the warning costs nothing, and a file that grew past 500 lines is when the advice helps.
