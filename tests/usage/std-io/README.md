# std-io

Usage cases for `std.io`: reading lines, hidden input, writing without a line end, and asking whether output is a terminal ([spec 14.6](../../../docs/spec/14-standard-library/06-io-and-cli.md)). How a case is written: [format.md](../format.md).

A case runs with its output captured, so output is never a terminal (`is_terminal` and `colors` are `false`). Its standard input is the text of its `Stdin:` header, a pipe; without one, every read meets the end of input at once. `Console` is a default capability (8.1 rule 7), so a missing `uses Console` can't be shown in a one-file case.

| Item | Folder | Cases | Missing |
|---|---|---|---|
| `std.io.read_line` | [read-line/](read-line/README.md) | 9 (7 positive, 2 negative) | - |
| `std.io.read_hidden` | [read-hidden/](read-hidden/README.md) | 7 (6 positive, 1 negative) | - |
| `std.io.write` | [write/](write/README.md) | 13 (11 positive, 2 negative) | - |
| `std.io.is_terminal` | [is-terminal/](is-terminal/README.md) | 4 (3 positive, 1 negative) | - |
| `std.io.colors` | [colors/](colors/README.md) | 5 (4 positive, 1 negative) | - |

Counts are this group's own files and table rows; the cases the conformance suite already has are linked from each item's README.

## Open questions

- 14.6: what `io.read_line` gives under `kavach test`. Only 14.3 says it, in passing ("as `io.read_line` does there"). Proposed: 14.6 says that under `kavach test` standard input is empty, so `read_line` gives `none` at once.
- 14.6, 11.8: what `io.read_hidden` gives under `kavach test`. Proposed: `none` at once, as `read_line`. Its `stages` case waits for the answer.
