# tests/

Language-level tests. Unit tests for compiler code live next to that code instead.

| Folder | Contents |
|---|---|
| [conformance/](conformance/README.md) | Small `.kav` programs that check one spec rule each. Subfolders mirror spec chapters: `01-basics/`, `02-types/`, … |
| [usage/](usage/README.md) | Every way to use every item: keywords, operators, types, methods, stdlib functions. Cases, tables and matrices, written from the spec now and run before 1.0 ([decision 0189](../docs/decisions/0189-usage-test-corpus.md)) |
| [boards/](boards/README.md) | Board packages the tests build programs for and run in QEMU (spec 10.19) |
| `integration/` | Larger programs that exercise many features together (CLI, packages, agents) |

## Conformance tests

Tests cover the spec chapter by chapter, one rule per file. A folder may have its own `kavach.toml`, which the runner reads. The test format and the list of chapters are in [conformance/README.md](conformance/README.md).

Conformance tests check the **language rules**. Programs written in Kavach need far fewer hand-written tests, because `kavach test` generates them from types and contracts ([spec chapter 11](../docs/spec/11-testing/README.md)).

Why this matters: conformance tests are written against the **spec**, not the compiler. Any future Kavach implementation can prove it is correct by passing them. That is part of how the language outlives any single implementation.
