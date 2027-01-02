# compiler/driver (`kavach-driver`)

Runs the front end of the compiler on a program: lexer → parser → resolver → type checker, then the rewrites after checking (operators, indexing, tensors, tables and frozen values become plain calls). It collects every message and renders it for a terminal:

```text
error: `totl` is not defined; did you mean `total`?
 --> hello.kav:7:11
  |
7 |     print(totl)
  |           ^^^^
```

Everything that compiles Kavach goes through `compile()` or `compile_sources()`, so messages look the same in the CLI, the interpreter and the language server. The driver stops after checking. The rest of the pipeline (the tagged literals' checkers, run by the interpreter; lowering to KIR; the choice of backend) is in [`kavach-pipeline`](../pipeline/README.md), which the tools call ([decision 0166](../../docs/decisions/0166-the-driver-owns-the-pipeline.md)).

It also reads `kavach.toml` (spec 10.4; every key in 10.11), found in the file's folder or a parent, once per compile: `Compiled::config` holds it, and lowering and the interpreter take their `[log]`, `[run]`, `[build]` and agent settings from there.

| File | Job |
|---|---|
| `src/lib.rs` | `compile`, `compile_sources`, `Compiled` (tree, resolution, the checker's tables, file table, `kavach.toml`, messages); adds the standard library modules the program uses after its own files, and shows only syntax errors when there are any (spec 13.6) |
| `src/compiled.rs` | Where things are in a `Compiled` program: the file and line of a byte offset, its own items, whether code is in the standard library, its messages rendered |
| `src/render.rs` | Messages rendered for a terminal (`render`), and source files' paths as messages show them (`display_path`) |
| `src/options.rs` | `Options`: what the compiler is told about a file, from `kavach.toml` |
| `src/agent_config.rs` | Agents' and `ask` calls' settings as a run uses them: `agent_config`, `agents_folder`, `ask_model`, the default model (spec 8.4, 8.5) |
| `src/project.rs` | Projects: every file of `src/`, parsed as one source; `orders.total` rewritten to the name it links to |
| `src/dep_asked.rs` | Which entry named a dependency first: a package that several others name is used once |
| `src/layout.rs` | `[layout]` (spec 10.3): where a project's modules, main file, library root, stories and found cases are. Every tool asks it |
| `src/file_names.rs` | A warning for a file no file can `use`, as its name can't be a module's (spec 10.1) |
| `src/deps.rs` | Dependencies (spec 10.12): `[dependencies]` by path or git, and each dependency's files as modules of its package |
| `src/git_fetch.rs` | A git dependency's commit, fetched into `kavach_modules/` (spec 10.12) |
| `src/json_names.rs` | The fields' names in JSON, settled after parsing: `json camel` gives each field the camelCase one (spec 2.12, decision 0290) |
| `src/lock_file.rs` | Reading and writing `kavach.lock` (spec 10.12) |
| `src/nearby.rs` | The packages `rename`, `callers` and the like look at together (spec 13.5): a workspace, and those a `path` dependency joins to it |
| `src/workspace.rs` | Workspaces (spec 10.14): the members a root `kavach.toml` lists, and the folder holding a member's `kavach.lock` and `kavach_modules/` |
| `src/grants.rs` | What a dependency is granted (spec 10.12): whole capabilities or parts such as `Fs.read`, never more than the package above it |
| `src/fetch_checks.rs` | What a dependency may name: only sources safe to fetch (no options, passwords or unencrypted transports), commits, and folder names every system can make |
| `src/std_modules.rs` | Which standard library modules a program uses: those it names with `std.<name>`, by a public type or variant, or through a built-in such as `ask`, less the names that are the program's own (decision 0024) |
| `src/std_modules/words.rs` | The words a file uses as code, the names it declares and those it brings in with `use`, found once for each text: what `std_modules.rs` decides from |
| `src/std_table.rs` | The standard library modules written in Kavach: each one's path, module name and source |
| `src/std_table_http.rs` | `std.http`'s modules written in Kavach, apart from `std.http` itself, which `std_table.rs` puts in their place |
| `src/config.rs` | `kavach.toml`: finding and reading it |
| `src/build_config.rs` | `[build]`: how `kavach build` makes the program, and what an app says about itself (spec 10.5, 10.17) |
| `src/c_sources.rs` | `[c]` (spec 10.7, decision 0182): the C files and defines of a project and its dependencies, checked: `.c` files inside the package, `unsafe = true`, defines that are C names |
| `src/default_caps.rs` | `[capabilities] default` (spec 8.1, decision 0148): what every function of a package may use without writing `uses` |
| `src/run_config.rs` | `[run]`: the program's most cores and whether its GPU maps stay on the CPU (spec 4.9, 15.2), and the NaN watch (5.9) |
| `src/limits.rs` | File and function length limits, with a suggested split (spec 12.1) |
| `src/type_unions.rs` | `type Item = String \| Int` (spec 2.6): a `type` line of bare names that are all types made an inline union's name, before names are resolved |
| `src/variants.rs` | Methods written more than once with one name (spec 2.16, decision 0136), renamed `mul#2`, `mul#3` … before names are resolved |
| `src/operators.rs` | Operators on a program's own types made into the method calls they stand for, once checked (spec 2.16) |
| `src/indexing.rs` | Indexing and slicing on a program's own types made into the method calls they stand for, once checked (spec 2.16) |
| `src/tensors.rs` | `std.tensor`'s rules made plain code, once checked (spec 14.33): `Tensor<U>(t)` is `t.converted<U>()`, `Tensor<T, dims: 2>(t)` is `t.with_dims(2, …)`, and a number given where a tensor is asked for becomes one |
| `src/tables.rs` | A table's column, `t["amount"]`, made the call it stands for, once checked (spec 14.34) |
| `src/frozen.rs` | Frozen values made into plain code, once checked (spec 2.20): a value frozen without a key is the value; a sealed one, the hidden record `Sealed<T, K>`, is read as its `value` |
| `src/hot_changes.rs` | What changed between two generations of a program running hot (spec 10.5), for both engines: only function bodies, or a declaration, named in the message ("changed the type `Player`") |
| `src/plugins/` | `plugin.load<T>` (spec 8.10, decision 0219) made into Kavach code before checking (`mod.rs`, `glue.rs`): a type that implements `T` by asking the plugin's process, and the answers to its capability calls; and what the plugin's host program checks (`child.rs`): the plugin, the game's types as `host`, the pure parts of `std` only |
| `src/version.rs` | What built a program (spec 10.5): the compiler's version and commit (from `build.rs`), the text each executable carries, and finding it again |
| `build.rs` | Records the commit the compiler is built from |
| `src/schema.rs` | The JSON Schema of a type: what `ask<T>` sends the model (spec 8.4) and `json.schema<T>()` gives (2.12), for the interpreter and native code |
| `tests/codes.rs` | Every message has the code it was made with (spec 13.6, decision 0165), and no error the conformance tests expect is the catch-all `check` |
| `tests/codes_core.rs` | The codes spec 13.6 gives the mistakes of chapters 1 to 7 |
| `tests/fuzz.rs` | The compiler never panics on hostile input: seeded random and broken programs and `kavach.toml` files |
| `tests/lost_tasks.rs` | What each warning about a cancelled task says to write (spec 9.2), which checks with no message |
| `tests/mixed_literals.rs` | Each type the help under a mixed list or dict literal writes compiles (spec 2.6) |
| `tests/refusals.rs` | The refusal a capability's error has without writing it: every order of files and declarations, each form of union, and another package's (spec 8.2) |
| `tests/long_lists.rs` | Checking a long list written out takes time in step with its items, not their square |
| `tests/settings.rs` | Spec 10.11's list of settings matches the code, and `kavach.toml` is read once, when compiling |
| `tests/std_words.rs` | A built-in type's name brings in no standard library module, and no variant's name alone brings in HTTP (decision 0024) |
| `tests/syntax_first.rs` | A file with syntax errors gets only those (spec 13.6) |
| `tests/written_keys.rs` | Which values given to the standard library are keys written in the program (spec 8.7), across modules and test files |
