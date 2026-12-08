# kavach-cli

Every `kavach` command and option of spec [10.5](../../../docs/spec/10-modules-and-packages/05-command-line.md), a folder per command. A case runs one command with `Command:` (`command` in a table), from the folder of its files, and its `expect` lines check that command's output and exit code ([format.md](../format.md)). The case's own code is `src/main.kav`; its `File:` lines are the project, or the one file the command is given.

How the cases here read the spec:

- **Exit codes** (10.5): 0 when a command does what it is asked; 1 when it finds problems (errors in the code, failed tests, files `fmt --check` finds not formatted, a file that doesn't exist, a name `kavach new` refuses), and for `kavach audit --fail-on-unsafe` that finds unsafe code and a replay that ends early; 2 for a command `kavach` doesn't know and arguments a command doesn't take. A command that finds errors in the code is checked with the stage forms too: `expect compile error` for `check`, `run` and `build`, `expect test pass` or `fail` for `test`. Errors whose exit code the spec doesn't give have no case: each folder's README lists them as `n/a`.
- **Output.** Where the spec fixes what a command prints (a program's output under `run`, a panic's text, the layout `fmt` writes, the code `fix` writes), the case checks it. Where it doesn't (usage text, `outline`, `query`, `context`, `proto`, `svd`, versions), the case checks the exit code only.
- **`fmt` and `fix`.** A `fmt` case runs in the `fmt` stage and a `fix` case in the `check` and `fix` stages; each one's `Fix:` is the exact code the command writes.
- **`Fix:` of a command-line mistake** is the corrected command, on the line after it, indented by four spaces.

| Folder | Command | Cases | Spec |
|---|---|---|---|
| [new/](new/README.md) | `kavach new` | 6 (4 positive, 2 failure) | 10.5, 10.3 |
| [run/](run/README.md) | `kavach run` and its options | 31 (22 positive, 8 failure, 1 negative) | 10.5, 10.9, 10.13, 10.18 |
| [build/](build/README.md) | `kavach build` and its options | 22 (20 positive, 1 failure, 1 negative) | 10.5, 10.10, 10.17 |
| [check/](check/README.md) | `kavach check`, `--format json` | 15 (6 positive, 1 failure, 1 warning, 7 negative) | 10.5, 13.6 |
| [test/](test/README.md) | `kavach test` and its options | 14 (11 positive, 3 failure) | 10.5, 11.9 |
| [fmt/](fmt/README.md) | `kavach fmt`, `--check` | 24 (23 positive, 1 failure) | 10.5, 12.7 |
| [fix/](fix/README.md) | `kavach fix` | 34 (4 positive, 1 failure, 10 warning, 19 negative) | 10.5, 12.6, 12.7 |
| [add/](add/README.md) | `kavach add --path` | 3 (2 positive, 1 failure) | 10.5, 10.12 |
| [update/](update/README.md) | `kavach update` | 3 (2 positive, 1 failure) | 10.5, 10.12 |
| [audit/](audit/README.md) | `kavach audit`, `--fail-on-unsafe` | 7 (4 positive, 3 failure) | 10.5, 8.1 |
| [approvals/](approvals/README.md) | `kavach approvals` | 1 (1 positive) | 10.5, 8.3 |
| [proto/](proto/README.md) | `kavach proto` | 4 (3 positive, 1 failure) | 10.5, 14.14 |
| [svd/](svd/README.md) | `kavach svd` | 3 (2 positive, 1 failure) | 10.5, 6.5 |
| [version/](version/README.md) | `kavach --version`, `kavach version` | 3 (2 positive, 1 failure) | 10.5 |
| [help/](help/README.md) | `--help`, `-h`, unknown commands | 26 (24 positive, 2 failure) | 10.5 |
| [outline/](outline/README.md) | `kavach outline` | 5 (4 positive, 1 failure) | 13.3 |
| [query/](query/README.md) | `kavach query` | 10 (9 positive, 1 failure) | 13.2, 13.9 |
| [context/](context/README.md) | `kavach context` | 4 (3 positive, 1 failure) | 13.4, 13.9 |
| [eval/](eval/README.md) | `kavach eval` (not built yet) | 1 (1 positive, known bug) | 10.5, 10.9 |

Counts are hand-written cases plus table rows.

## Not covered

- `kavach lsp` (a protocol on standard input and output, not a command's output), `kavach repl` (not built, and its output has no form in the spec), `kavach api check` (not built, and it compares with an earlier release), `kavach mcp` (13.8).
- `kavach run --watch`, `--hot` and `--tracy`, `kavach approve` and `kavach deny`, `kavach add --git` and a git dependency under `kavach update`: they need a running editor session, a profiler, a waiting agent or the network.
- A command run from a folder below the project's root: a case can't name the folder its command runs in.
- Workflows of several commands (`new`, then `fmt`, then `check`; `build`, then the program; `svd`, then using the module): a case runs one command and can't look at the files a command writes.
