# std.system.board

`system.board() -> Board` gives `Board(maker:, product:, version:)`: the motherboard, on Windows and Linux. It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#every-part-of-the-machine)). Every field is the machine's, so no case prints one.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-the-motherboard](basic-read-the-motherboard.kav) | basic | positive | read with its type written out |
| n/a | inputs | | it takes no arguments |
| [nest-passed-to-a-label](nest-passed-to-a-label.kav) | nest | positive | the product passed to a function |
| [chain-maker-trimmed](chain-maker-trimmed.kav) | chain | positive | `maker.trim()` |
| n/a | edges | | no argument to push to an edge |
| [misuse-serial-is-an-id](misuse-serial-is-an-id.kav) | misuse | negative | the serial number is in `system.ids()` |
| [recipes-bug-report-line](recipes-bug-report-line.kav) | recipes | positive | a bug report's board line, without the empty parts |
| [conformance: system-parts-come-typed](../../../conformance/14-standard-library/system-parts-come-typed.kav) | basic | positive | read with the other parts |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.board` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
