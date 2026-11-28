# compiler/driver (`kavach-driver`)

Runs the compiler pipeline on one file: lexer → parser → resolver → type checker. It collects every message and renders it for a terminal:

```text
error: `totl` is not defined; did you mean `total`?
 --> hello.kav:7:11
  |
7 |     print(totl)
  |           ^^^^
```

Everything that compiles Kavach goes through `compile()`, so messages look the same in the CLI, the interpreter and (later) the language server.

It also reads `kavach.toml` (spec 10.4), found in the file's folder or a parent: `[package] unsafe`, `[limits]` (spec 12.1) and `[test]` (spec 11.9). Other sections belong to later phases.

| File | Job |
|---|---|
| `src/lib.rs` | `compile`, `compile_sources`, `Options`, `Compiled` (tree, resolution, literal types, file table, messages), `render`; adds the standard library modules the program uses after its own files, and shows only syntax errors when there are any (spec 13.6) |
| `src/agent_config.rs` | Agents' and `ask` calls' settings as a run uses them: `agent_config`, `agents_folder`, `ask_model`, the default model (spec 8.4, 8.5) |
| `src/project.rs` | Projects: every file of `src/`, parsed as one source; `orders.total` rewritten to the name it links to |
| `src/deps.rs` | Dependencies (spec 10.12): `[dependencies]` by path or git, and each dependency's files as modules of its package |
| `src/git_fetch.rs` | A git dependency's commit, fetched into `kavach_modules/` (spec 10.12) |
| `src/lock_file.rs` | Reading and writing `kavach.lock` (spec 10.12) |
| `src/workspace.rs` | Workspaces (spec 10.14): the members a root `kavach.toml` lists, and the folder holding a member's `kavach.lock` and `kavach_modules/` |
| `src/grants.rs` | What a dependency is granted (spec 10.12): whole capabilities or parts such as `Fs.read`, never more than the package above it |
| `src/fetch_checks.rs` | What a dependency may name: only sources safe to fetch (no options, passwords or unencrypted transports), commits, and folder names every system can make |
| `src/std_modules.rs` | Which standard library modules a program uses: those it names with `std.<name>`, by a public type or variant, or through a built-in such as `ask` (decision 0024) |
| `src/std_table.rs` | The standard library modules written in Kavach: each one's path, module name and source |
| `src/config.rs` | `kavach.toml`: finding and reading it |
| `src/run_config.rs` | `[run]`: the program's most cores and whether its GPU maps stay on the CPU (spec 4.9, 15.2) |
| `src/limits.rs` | File and function length limits, with a suggested split (spec 12.1) |
| `src/type_unions.rs` | `type Item = String \| Int` (spec 2.6): a `type` line of bare names that are all types made an inline union's name, before names are resolved |
| `src/operators.rs` | Operators on a program's own types made into the method calls they stand for, once checked (spec 2.16) |
| `src/frozen.rs` | Frozen values made into plain code, once checked (spec 2.20): a value frozen without a key is the value, a sealed one `(value, key)` |
| `src/version.rs` | What built a program (spec 10.5): the compiler's version and commit (from `build.rs`), the text each executable carries, and finding it again |
| `build.rs` | Records the commit the compiler is built from |
| `src/schema.rs` | The JSON Schema of a type: what `ask<T>` sends the model (spec 8.4) and `json.schema<T>()` gives (2.12), for the interpreter and native code |
