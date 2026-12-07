# std-cli

Usage cases for `std.cli`: the program's arguments, parsing them into types, ending the program and holding its stop ([spec 14.6](../../../docs/spec/14-standard-library/06-io-and-cli.md)). How a case is written: [format.md](../format.md).

A case gives its arguments with the `// args:` header (the conformance tests' own), or a table with its `args` key. A case can't send its program a stop signal, so `on_stop` is tried only with no stop asked.

| Item | Folder | Cases | Missing |
|---|---|---|---|
| `std.cli.args` | [args/](args/README.md) | 7 (5 positive, 1 failure, 1 negative) | - |
| `std.cli.exit` | [exit/](exit/README.md) | 8 (2 positive, 4 failure, 2 negative) | - |
| `std.cli.parse` | [parse/](parse/README.md) | 9 (7 positive, 1 failure, 1 negative) | - |
| `std.cli.on_stop` | [on-stop/](on-stop/README.md) | 8 (7 positive, 1 negative) | - |
| `stages`: `args`, `exit`, `parse` | [stages-test-needs-env.cases.toml](stages-test-needs-env.cases.toml) | 3 (3 negative) | - |

Counts are this group's own files and table rows; the cases the conformance suite already has are linked from each item's README.

## Open questions

- 11.5, 14.6: what `cli.args` and `cli.parse` give under `with Env = fake` and in generated tests. Proposed: no arguments, `[]`, so `parse` gives the defaults or the error for a required option.
