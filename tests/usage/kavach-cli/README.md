# kavach-cli

Every `kavach` command and option of spec [10.5](../../../docs/spec/10-modules-and-packages/05-command-line.md), a folder per command. A case runs one command with `Command:` (`command` in a table), or several in order, from the folder of its files, and its `expect` lines check the last command's output and exit code ([format.md](../format.md)). The case's own code is `src/main.kav`; its `File:` lines are the project, or the one file the command is given.

How the cases here read the spec:

- **Exit codes** (10.5): 0 when a command does what it is asked; 1 when it finds problems (errors in the code, failed tests, files `fmt --check` finds not formatted, a file that doesn't exist, a name `kavach new` refuses), and for `kavach audit --fail-on-unsafe` that finds unsafe code and a replay that ends early; 2 for a command `kavach` doesn't know and arguments a command doesn't take. A command that finds errors in the code is checked with the stage forms too: `expect compile error` for `check`, `run` and `build`, `expect test pass` or `fail` for `test`. Errors whose exit code the spec doesn't give have no case: each folder's README lists them as `n/a`.
- **Output.** Where the spec fixes what a command prints (a program's output under `run`, a panic's text, the layout `fmt` writes, the code `fix` writes), the case checks it. Where it doesn't (usage text, `outline`, `query`, `context`, `proto`, `svd`, versions), the case checks the exit code only.
- **`fmt` and `fix`.** A `fmt` case runs in the `fmt` stage and a `fix` case in the `check` and `fix` stages; each one's `Fix:` is the exact code the command writes.
- **`Fix:` of a command-line mistake** is the corrected command, on the line after it, indented by four spaces.

| Folder | Command | Cases | Spec |
|---|---|---|---|
| [new/](new/README.md) | `kavach new` | 10 (8 positive, 2 failure) | 10.5, 10.3 |
| [run/](run/README.md) | `kavach run` and its options | 36 (27 positive, 8 failure, 1 negative) | 10.5, 10.9, 10.13, 10.18 |
| [build/](build/README.md) | `kavach build` and its options | 25 (22 positive, 2 failure, 1 negative) | 10.5, 10.10, 10.17 |
| [check/](check/README.md) | `kavach check`, `--format json` | 17 (8 positive, 1 failure, 1 warning, 7 negative) | 10.5, 13.6 |
| [test/](test/README.md) | `kavach test` and its options, found cases, `tests/` | 23 (16 positive, 7 failure) | 10.5, 11.9, 11.4, 10.6 |
| [fmt/](fmt/README.md) | `kavach fmt`, `--check` | 25 (24 positive, 1 failure) | 10.5, 12.7 |
| [fix/](fix/README.md) | `kavach fix` | 38 (6 positive, 1 failure, 10 warning, 21 negative) | 10.5, 12.6, 12.7, 10.15 |
| [add/](add/README.md) | `kavach add --path`, `--unsafe`, and `--git` command lines refused before a fetch | 15 (7 positive, 8 failure) | 10.5, 10.12 |
| [update/](update/README.md) | `kavach update` | 5 (4 positive, 1 failure) | 10.5, 10.12 |
| [audit/](audit/README.md) | `kavach audit`, `--fail-on-unsafe`, `--panics` (not built yet) | 12 (8 positive, 4 failure; 1 known bug) | 10.5, 8.1, 10.12, 11.10 |
| [audit-verify/](audit-verify/README.md) | `kavach audit verify`, `--key` | 11 (5 positive, 6 failure) | 10.5, 8.6 |
| [approvals/](approvals/README.md) | `kavach approvals`, and `approve` and `deny` command lines refused | 8 (2 positive, 6 failure) | 10.5, 8.3 |
| [proto/](proto/README.md) | `kavach proto` | 5 (4 positive, 1 failure) | 10.5, 14.14 |
| [svd/](svd/README.md) | `kavach svd` | 5 (4 positive, 1 failure) | 10.5, 6.5 |
| [version/](version/README.md) | `kavach --version`, `kavach version` | 4 (3 positive, 1 failure) | 10.5 |
| [help/](help/README.md) | `--help`, `-h`, unknown commands | 35 (30 positive, 5 failure) | 10.5 |
| [outline/](outline/README.md) | `kavach outline` | 6 (5 positive, 1 failure) | 13.3 |
| [query/](query/README.md) | `kavach query` | 13 (12 positive, 1 failure) | 13.2, 13.9 |
| [context/](context/README.md) | `kavach context` | 7 (6 positive, 1 failure) | 13.4, 13.9 |
| [edit/](edit/README.md) | `kavach edit` | 9 (6 positive, 3 failure) | 13.5, 13.13 |
| [read/](read/README.md) | `kavach read` | 13 (10 positive, 3 failure) | 13.13 |
| [count/](count/README.md) | `kavach count` | 6 (5 positive, 1 failure) | 13.13 |
| [find/](find/README.md) | `kavach find` | 4 (4 positive) | 13.13 |
| [callers/](callers/README.md) | `kavach callers` | 4 (3 positive, 1 failure) | 13.13 |
| [move/](move/README.md) | `kavach move` | 5 (4 positive, 1 failure) | 13.13 |
| [delete/](delete/README.md) | `kavach delete` | 6 (2 positive, 4 failure) | 13.13 |
| [do/](do/README.md) | `kavach do` | 3 (2 positive, 1 failure) | 13.15 |
| [output/](output/README.md) | `kavach output` | 2 (1 positive, 1 failure) | 13.14 |
| [rename/](rename/README.md) | `kavach rename` | 5 (4 positive, 1 failure) | 13.5 |
| [mcp/](mcp/README.md) | `kavach mcp`, its command line | 5 (4 positive, 1 failure) | 13.8, 10.5 |
| [eval/](eval/README.md) | `kavach eval` | 26 (22 positive, 4 failure) | 10.5, 10.9 |

Counts are hand-written cases plus table rows.

## Not covered

- `kavach lsp` (a protocol on standard input and output, not a command's output), `kavach repl` (not built, and its output has no form in the spec), `kavach api check` (not built, and it compares with an earlier release), and what `kavach mcp` serves (13.8): protocol messages, not a command's output.
- `kavach run --watch`, `--hot` and `--hot --native`, `--tracy`, answering a request with `kavach approve` and `kavach deny`, fetching with `kavach add --git` and a git dependency under `kavach update`: they need a running editor session, a profiler, a waiting agent or the network. Command lines these commands refuse before they act are covered.
- The symbol file `kavach build` writes beside a program (10.5): it is binary, and `Expect-file:` holds text.
- A command run from a folder below the project's root: a case can't name the folder its command runs in.
- Running the program `kavach build` writes, and saving a command's output to use it next (`svd`, then using the module): a case runs only `kavach` commands, one after another, and checks the last one's output. Workflows of several commands, such as `add` then `run` or `fix` then `check`, are the `chain` and `recipes` cases.
