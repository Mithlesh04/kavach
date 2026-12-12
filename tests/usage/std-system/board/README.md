# std.system.board

`system.board() -> Board` gives `Board(maker:, product:, version:)`: the motherboard, on Windows and Linux. It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#every-part-of-the-machine)). Every field is the machine's, so no case prints one.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-the-motherboard](basic-read-the-motherboard.kav) | basic | positive | read with its type written out |
| [conformance: system-parts-come-typed](../../../conformance/14-standard-library/system-parts-come-typed.kav) | basic | positive | read with the other parts |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives a value of one fixed type; it has no type parameter |
| [nest-passed-to-a-label](nest-passed-to-a-label.kav) | nest | positive | the product passed to a function |
| [chain-maker-trimmed](chain-maker-trimmed.kav) | chain | positive | `maker.trim()` |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | read in a helper a spawned task runs: row `board` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | checked into an anonymous record's field: row `board` |
| n/a | edges | | no argument to push to an edge |
| [misuse-serial-is-an-id](misuse-serial-is-an-id.kav) | misuse | negative | the serial number is in `system.ids()` |
| n/a | fails | | nothing here fails: what a system doesn't say comes back as `""`, 0 or an empty list (14.25) |
| [recipes-bug-report-line](recipes-bug-report-line.kav) | recipes | positive | a bug report's board line, without the empty parts |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.board` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
