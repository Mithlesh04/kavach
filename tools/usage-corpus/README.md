# tools/usage-corpus (`kavach-usage-corpus`)

The tool for the usage cases in [tests/usage/](../../tests/usage/README.md) ([decision 0189](../../docs/decisions/0189-usage-test-corpus.md)). It is for the Kavach repository only: it isn't a command of `kavach`, and developers who write programs in Kavach never need it; their own tests are spec [chapter 11](../../docs/spec/11-testing/README.md)'s.

Build it once with `cargo build -p kavach-usage-corpus`; it is `target/debug/kavach-usage-corpus`. Run it from anywhere inside the repository. Its commands only read the cases and never run one; `index` writes the tables it keeps. What each command answers is in [usage-tests.md](../../docs/architecture/usage-tests.md#commands-for-people-and-ai).

| File | Job |
|---|---|
| `src/main.rs` | The commands, and finding `tests/usage` from the current folder |
| `src/case.rs` | Reading a case: its header, a table's rows, and what kind of case it is |
| `src/check.rs` | `check`: the format rules that need no build, one `path: problem` line each |
| `src/index.rs` | `index [--check]`: the README tables the tool keeps |
| `src/gaps.rs` | `gaps [spec \| group/item]`: categories, dimensions and kinds an item lacks |
| `src/spec_gaps.rs` | `gaps spec`: spec sections, functions and type parameters no case covers |
| `src/find.rs` | `find`: cases by item or by header |
| `src/show.rs` | `show`: one case, or one table row as the program made of it |
| `src/map.rs` | `map`: every case by spec section, as JSON for the docs site |
