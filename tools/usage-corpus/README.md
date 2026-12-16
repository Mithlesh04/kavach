# tools/usage-corpus (`kavach-usage-corpus`)

The tool for the usage cases in [tests/usage/](../../tests/usage/README.md) ([decision 0189](../../docs/decisions/0189-usage-test-corpus.md)). It is for the Kavach repository only: it isn't a command of `kavach`, and developers who write programs in Kavach never need it; their own tests are spec [chapter 11](../../docs/spec/11-testing/README.md)'s.

Build it once with `cargo build -p kavach-usage-corpus`; it is `target/debug/kavach-usage-corpus`. Run it from anywhere inside the repository. With `--root <folder>` it reads [another repository's corpus](../../docs/architecture/usage-tests.md#a-corpus-outside-this-repository) instead. Its commands only read the cases, except `run`, which runs the cases one feature names (by spec section, item or ID, never the whole corpus at once) through a `kavach` binary; `index` writes the tables it keeps. What each command answers is in [usage-tests.md](../../docs/architecture/usage-tests.md#commands-for-people-and-ai).

| File | Job |
|---|---|
| `src/main.rs` | The commands, and finding `tests/usage` from the current folder |
| `src/corpus.rs` | Which corpus is read, and with `--root` its settings: `corpus.toml`, `project.toml`, `fixtures/` |
| `src/prepare.rs` | What each case gets from its corpus: the project, modules, fixtures, `{repo}`, its stages |
| `src/source.rs` | A corpus's case files, each case made when it is asked for |
| `src/select.rs` | Which cases `run`, `count` and `export` take: IDs, `--spec`, `--find`, `--seeds`, `--sample` |
| `src/case.rs` | Reading a case: its header, a table's rows, and what kind of case it is |
| `src/check.rs` | `check`: the format rules that need no build, one `path: problem` line each |
| `src/index.rs` | `index [--check]`: the README tables the tool keeps |
| `src/gaps.rs` | `gaps [spec \| group/item]`: categories, dimensions and kinds an item lacks |
| `src/spec_gaps.rs` | `gaps spec`: spec sections, functions and type parameters no case covers |
| `src/find.rs` | `find`: cases by item or by header |
| `src/show.rs` | `show`: one case, or one table row as the program made of it |
| `src/map.rs` | `map`: every case by spec section, as JSON for the docs site |
| `src/run.rs` | `run`: its options, running this repository's cases in parallel, `run.json` and `report.txt` |
| `src/batch.rs` | `run --root`: a corpus of any size, case by case, and going on after a stop |
| `src/output.rs` | The output folder of `--root`: its marker, its shards, the space on its disk |
| `src/probe.rs` | `trace` and hash lines, and the checks `same-twice`, `same-on-every-machine`, `within-budget` |
| `src/machines.rs` | `machines`: the hashes of several machines compared |
| `src/count.rs` | `count`: cases, time and disk space, before a run |
| `src/export.rs` | `export --root`: the cases as a dataset |
| `src/runcase.rs` | A case read in full for running: every header and block, its `expect` lines and marked codes |
| `src/matrix.rs` | A matrix's combinations, each made when asked for: the ones its strength gives, one per bad value, and each of them once per number of a `range` axis |
| `src/covering.rs` | The covering array of a strength (in-parameter-order) |
| `src/known.rs` | `Known-bug:` marks: plain (every engine) or `native:` / `interp:` (that engine's stages only), and what the stages come to under one |
| `src/stages.rs` | One case through its stages (`check`, `run`, `build`, `release`, `fmt`, `fix`, `test`) or its `Command:` lines |
| `src/compare.rs` | What the stages compare: output, exit, panic, stderr, error and warning codes, a `Fix:` |
| `src/layout.rs` | `run --layouts`: the program as tokens, and the `spaces`, `tight` and `comments` variants |
| `src/layout_lines.rs` | The variants that break brackets over lines: `lines`, `lines-bare`, `open-close`, `params`, `nested` |
| `src/proc.rs` | One program run with a time limit, its process group ended with it |
