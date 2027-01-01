# 10.3 Project layout

This is the layout `kavach new` makes and every tool expects, unless the project sets another ([below](#a-layout-of-your-own)). Other chapters name these folders: `src/` there means the project's source folder, `src/main.kav` its main file and `tests/` its tests folder.

```
my-app/
├── kavach.toml          project settings and dependencies
├── kavach.lock          exact dependency versions (generated, commit it)
├── AGENTS.md, CLAUDE.md rules for AI tools, yours to change (13.16)
├── kavach_modules/      fetched dependencies (generated, never commit it; 10.12)
├── src/
│   ├── main.kav         entry point (for applications)
│   ├── orders.kav
│   ├── orders.test.kav  hand-written tests of `orders` (few; see 11.8)
│   └── billing/
│       ├── invoice.kav
│       └── invoice.test.kav
└── tests/               stories across many modules
    └── found/           failing inputs found by `kavach test` (generated, commit it)
```

A library has `src/lib.kav` instead of `src/main.kav`.

A file named `name.test.kav` is the tests of `name.kav` beside it, not a module of its own (11.8). So a glance at a folder shows which modules have hand-written tests.

Build output and caches go to `.kavach/`, which is never committed: `kavach build` writes the executable to `.kavach/bin/<name>` (`<name>.exe` on Windows), where `<name>` is the package name.

The files a build makes on the way go to `.kavach/tmp/` too: the object files and linker input of `kavach build` and `kavach build --lib`, and the program `kavach test` builds for the tests that reach C (11.2). Each build has a folder of its own there, removed when it ends; one a stopped build left behind (Ctrl+C) is removed by a later build once it is a day old. So a project's build stays on the project's drive. The objects of a package's C files (10.7) are kept in `.kavach/tmp/c/`, so later builds reuse them. For a file in no project (10.9), the same folders go in the system's temporary folder. `kavach run --native` compiles into memory and writes no files.

## A layout of your own

Where files go isn't part of the language, so a project may set it in `kavach.toml` ([decision 0305](../../decisions/0305-a-project-sets-its-own-layout.md)). Each key may be left out, and then has the default:

```toml
[layout]
source = "app"        # default "src": the folder of the program's modules
main = "start.kav"    # default "main.kav": the entry file, in the source folder
lib = "api.kav"       # default "lib.kav": a library's root, in the source folder
tests = "checks"      # default "tests": stories, and `found/`
```

```
my-app/
├── kavach.toml
├── app/
│   ├── start.kav        entry point
│   ├── orders.kav
│   └── orders.test.kav  still beside the file it tests
└── checks/
    └── found/
```

- **Every tool follows it:** every command, the language server and the MCP server.
- **Names of modules** come from the path in the source folder, as before: `app/billing/invoice.kav` is `billing.invoice`. A library's root has the package's name, whatever its file is called.
- **Paths** are written with `/`, and stay inside the project. `source` and `tests` start at the folder `kavach.toml` is in, `main` and `lib` at the source folder: `main = "cmd/start.kav"` is fine. One that leaves the project, starts with `/` or a drive, or has a `\` is an error.
- **What a key names must be there,** with its name written as the disk has it, so a misspelled key isn't ignored and the project works on every system. Only `tests` may be missing, as a project may have no tests folder yet.
- **Two keys can't name one place:** `source` and `tests` the same folder, the source folder inside the tests folder, or `main` and `lib` the same file. The tests folder may be inside the source folder: its files are then no modules.
- **`source = "."`** is a small project with its files beside `kavach.toml`. These are never part of a source folder, so not of this one either: the tests folder, `kavach_modules/`, folders whose names start with `.`, and folders with a `kavach.toml` of their own, such as a workspace's members.

  ```
  tiny/
  ├── kavach.toml          [layout] source = "."
  ├── main.kav
  └── orders.kav
  ```
- **Each package has its own layout.** A project writes nothing about the layout of its dependencies (10.12), of a board package (10.19) or of its workspace's members (10.14): each one's `kavach.toml` says it.
- `name.test.kav` beside `name.kav`, `found/` in the tests folder, `kavach_modules/` and `.kavach/` keep their names.
