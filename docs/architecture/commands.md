# How the `kavach` commands work

What happens between typing a command and its answer, for whoever changes or adds one. What each command does for its users is in [spec 10.5](../spec/10-modules-and-packages/05-command-line.md). The commands that find and change code have a page of their own: [code-commands.md](code-commands.md).

## The parts

`tools/cli` is a thin layer: it reads the command line, calls a library, prints the answer and picks the exit code. The work is in the libraries, so the editor and the tests do it the same way.

```
 kavach <command>
       │
       ▼
   tools/cli ─────────── reads the line, prints, picks the exit code
       │
       ├─► compiler/pipeline ─► driver ─► lexer, parser, resolver, checker
       │        └─► lower ─► LLVM or Cranelift ─► link
       ├─► compiler/interp ..... run, test, eval
       ├─► tools/ai ............ outline, read, find, count, edit, do, mcp
       ├─► tools/lsp ........... rename, move, delete, callers, fix, lsp
       └─► tools/fmt ........... fmt
```

| Commands | Start in | The work is in |
|---|---|---|
| `new` | `project.rs` | There |
| `ai-rules` | `ai_rules.rs` | There; the rules are `ai_rules.md` beside it |
| `check` | `board.rs`, `check_json` in `main.rs` | `kavach_pipeline::check_file` |
| `run` | `main.rs`, `arguments.rs` | `compiler/interp` |
| `run --native`, `build` | `native.rs`, `pack.rs`, `bundle.rs`, `library.rs`, `board.rs` | `compiler/pipeline`, the backends, `compiler/link` |
| `run --watch`, `run --hot` | `watch.rs`, `watched.rs`, `hot_native.rs` | `compiler/interp`, the Cranelift JIT |
| `test` | `test_command.rs`, `keep.rs`, `native_tests.rs` | `compiler/interp/src/testing` |
| `eval` | `eval.rs` | `tools/ai/src/evaluate.rs`, `compiler/interp` |
| `fmt` | `fmt.rs` | `tools/fmt` |
| `fix` | `fix.rs`, `crash_fix.rs` | `tools/lsp/src/fixes.rs` |
| `add`, `update` | `deps.rs` | `kavach_driver::deps` |
| `audit`, `api check` | `audit.rs`, `audit_panics.rs`, `audit_verify.rs`, `api.rs` | There, from the checked program |
| `agents`, `approvals`, `approve`, `deny` | `agents.rs`, `approvals.rs` | Files in each agent's folder, which the running program reads |
| `proto`, `svd` | `proto.rs`, `main.rs` | There; `kavach_svd` |
| `outline`, `read`, `find`, `callers`, `count`, `query`, `context`, `edit`, `rename`, `move`, `delete`, `do`, `output` | `code_tools.rs`, `context.rs`, `edit.rs`, `short.rs` | [code-commands.md](code-commands.md) |
| `mcp`, `lsp` | `main.rs` | `tools/ai/src/mcp.rs`, `tools/lsp` |

Files without a folder are in [`tools/cli/src/`](../../tools/cli/README.md).

## Before any command

`main` in `tools/cli/src/main.rs` does four things, in this order, as some must come before the first thread:

1. **Room for files.** A program run here opens its sockets in this process, so the limit on open files is raised.
2. **Stop signals.** For `run`, Ctrl+C and SIGTERM are caught, so that the program ends as `cli.exit` ends it ([decision 0063](../decisions/0063-stop-signals-through-libc-and-windows-sys.md)). On Unix a thread inherits which signals it blocks, so this comes before the others start.
3. **A thread with a 256 MB stack.** The compiler walks expressions by recursion, and the language sets no limit on how deep one is (spec 1.8). Every other thread that compiles gets as much: the language server's checks, and `each` in `tools/lsp/src/at_once.rs`.
4. **The command itself,** in `cli`. A panic in the compiler ends with exit code 101.

On Windows, `tools/cli/build.rs` has 28 of the system's libraries (windows, sound, video) loaded when first used. Most commands use none, and loading them took most of the time `kavach` needed to start: 79 ms, now 8 ms.

## From words to a command

`cli` takes the command line through these steps. Each may answer and end, or take out the words that are its own and pass on the rest. **The order matters**: a step sees only what those before it left.

| Step | What it does |
|---|---|
| `edit::undo_interrupted` | Puts back a change that was cut off while it was saved ([how](code-commands.md#saving-all-or-nothing)). First, so that no command reads half a change |
| `env::take_flags` | Takes `--env`, `--env-file`, `--no-env-file` |
| `short::answer` | With `--short`, or a short form such as `t`, runs the command again as a process of its own and answers from its output |
| `test_command::by_place` | `test orders.total` becomes `test src/orders.kav --fn total` |
| `help::for_command` | `kavach build --help` |
| `record::take_flags` | Takes `--record` and `--replay`, and opens the journal |
| `project::workspace` | `check`, `test` and `build` at a workspace's root run in each member's folder, one process each |
| `watch::watch` | `run --watch` |
| `library::take_bind`, `project::unknown_flag` | Takes `--bind`; refuses an unknown option of `run` and `build` |
| `project::expand` | Fills in the file: `kavach run` becomes `kavach run <root>/src/main.kav` |
| `pack`, `bundle`, `native::take_…` | Take `--compress`, `--bundle`, `--tracy`, `--watch-nan`, `--release`, `--debug` |
| `env::prepare` | Reads the `.env` file, for `run`, `test` and `build` |
| `match` on what is left | Calls the command's function |

**A flag of Kavach comes before the file.** What follows the file of `run` is the program's own. This is why each step looks only up to the first `.kav` file or `--`: `kavach run app.kav --tracy` gives `--tracy` to the program. `arguments.rs` then refuses words that no code of the program reads, so a flag in the wrong place is never ignored without a word.

**Which file.** `project::root` is the nearest folder upwards with a `kavach.toml`. Its `[layout]` names the source folder and the main file (spec 10.3), and every command asks `Layout` for them, never a fixed `src/main.kav`.

## Checking a program

Nearly every command begins with `kavach_pipeline::check_file`:

1. Read the nearest `kavach.toml`, first: a wrong `[layout]` is often why a file isn't found.
2. Read the file, and fetch git dependencies that aren't here yet (spec 10.12).
3. Check the app's settings (spec 10.17).
4. Collect the program's files: every file of the project, or the one file when there is no project. `Part` says which: the program, a library, or the program with its tests.
5. Run the front end, `kavach_driver::compile_sources`: lexer, parser, resolver, checker.
6. Without errors, run the checkers of tagged literals, such as SQL, in the interpreter (spec 10.15).

The result is a `Compiled`: the files joined into one text, the syntax tree, what each name means, each expression's type, and the messages. `shown` in `main.rs` prints the messages, and stops when one is an error.

`kavach check --format json` prints the same messages, a JSON line each (spec 13.6).

## Running and building

| | `kavach run` | `kavach run --native` | `kavach build` |
|---|---|---|---|
| After the check | The interpreter runs the `Compiled` | Lowered to KIR, then Cranelift writes code into memory | Lowered to KIR, then LLVM writes an object file, which is linked |
| If LLVM can't | | | Cranelift builds it: LLVM's tools are missing (a note says so), or the program uses something the LLVM backend doesn't support |
| What can't be built | Runs everything | Exit code 3, naming the line | Exit code 3, naming the line |

- **The choice of backend** is in one place, `compiler/pipeline/src/native.rs`. `KAVACH_BACKEND=cranelift` always takes Cranelift.
- **Shaders.** Only the WGSL backend can write a pipeline's shaders, so the interpreter is given them before it starts (`give_shaders`). Only a program with a pipeline pays for this.
- **`--dry-run`** has two guards: the interpreter simulates each call that would change something, and `forbid_changes` refuses what gets past it.
- **`--compress`, `--bundle` and a board** change what is written at the end: a packed file, an app folder, or an ELF file for the board's own command to run.
- **`build --lib`** writes a shared library and its C header, and with `--bind`, code for other languages.

### Running again on a change

The files are looked at every 300 ms, with no outside library. `Looker` in `watched.rs` knows two kinds: the files the program is built from, and the files inside the project that it read while it ran.

| Command | On a change |
|---|---|
| `run --watch` | The program is a process of its own: it is stopped and started again |
| `run --hot` | The interpreter takes the new function bodies and goes on with its values. More than bodies, or a file the program read: it starts again. With errors: it goes on as it was |
| `run --hot --native` | The JIT swaps in the new code, built with no inlining, so that no old copy stays inside a caller. What can't be swapped starts the program again as a new process, as a native thread can't be stopped from outside |

## Testing

`kavach test` never changes the machine: `forbid_changes` is called before anything runs.

1. `check_tests` checks the program with its test files.
2. `compiler/interp/src/testing` runs the `example` clauses and `test` blocks, then calls each function with generated values, and checks its contracts (spec 11).
3. Each run prints its seed; `--seed` repeats it. A failing case is saved in `tests/found/`, and `--keep` turns those that pass now into `example` clauses.
4. Tests that reach C can't run in the interpreter. `native_tests.rs` writes one program from the project's files and these tests (`test_source.rs`), builds it, and runs each test as a process, so a crash in C ends only that test.
5. A watchdog thread stops a test that runs for more than sixty times its time budget.

## One expression: `eval`

`eval.rs` adds a file to the project, with one function that prints the expression, and runs that function in the interpreter. Modules the expression names are brought in by `kavach_ai::evaluated`, so no `use` is needed. With `--in orders`, the function goes at the end of that module's text, where it sees its private names. Nothing is written to the disk.

## Short answers: `--short` and `output`

An AI assistant pays for every line it reads. With `--short`, `short.rs`:

1. starts the same `kavach` as a process of its own, with `KAVACH_SHORT` set, so that its messages are one line each;
2. writes all it prints to `.kavach/output.txt`, and stops it after 30 seconds (`--limit`) or 50 MB;
3. prints a short answer: of `test` only what failed, of `check` only the messages, of `run` the first 10 and last 20 lines when there are more than 40.

`kavach output 40-80` and `kavach output --find <text>` read more from the kept file, without running anything.

## Layout and fixes

| Command | How it stays safe |
|---|---|
| `fmt` | Changes only the layout, never a name. A file that doesn't parse isn't written |
| `fix` | Makes one fix, checks the text again, and finds the next in the new result. A fix that would lose a comment or change a number's type is left out (`kept.rs`) |
| `fix file:12` | Shows the ways to fix a crash on that line, and writes the one `--option` names |

## Exit codes

| Code | Means | In the code |
|---|---|---|
| 0 | It worked | |
| 1 | It ran and found a problem: an error in the program, a failed test, a file that isn't there, a wrong `kavach.toml` | `problem` |
| 2 | A wrong command line: nothing ran | `fail`, `help::wrong` |
| 3 | The native compiler can't build this | `native::unsupported` |
| 101 | A panic | |
| 124 | `--short` stopped it | `short.rs` |
| other | The program's own, from `cli.exit` | `finish` |

## Adding a command

1. Write it in spec 10.5 first.
2. Put the work in a library: `tools/ai` when it answers or edits by place, `tools/lsp` when it needs every use of a name, `compiler/pipeline` when it checks or builds. In `tools/cli`, add a module that only reads arguments and prints.
3. Add its line to the `match` in `main.rs`, or to `SHORT` in `code_tools.rs`, and its help to `help.rs`.
4. If it takes a file, add it to the list in `project::expand`, so that it works in a project with none.
5. If an assistant may use it, add it to `COMMANDS` in `tools/ai/src/line.rs` and to the MCP tool's description in `mcp.rs`. Leave it out when a person should decide, as with `approve`.
6. Test it in `tools/cli/tests/`, and add a case to `tests/usage/kavach-cli/`.
