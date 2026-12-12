# std.system.ids

`system.ids() -> Ids` gives `Ids(system_uuid:, board_serial:, macs:)`: what names this exact machine. Windows, and Linux for root. It needs `System.critical.read` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#every-part-of-the-machine)). These are the most private facts of a machine: cases never print, compare or count them.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-the-ids](basic-read-the-ids.kav) | basic | positive | read with its type written out; nothing printed from it |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives a value of one fixed type; it has no type parameter |
| n/a | nest | | the ids are private: a case may not print or combine them |
| n/a | chain | | the ids are private: a case may not print or combine them |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | read in a helper a spawned task runs: row `ids` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | checked into an anonymous record's field: row `ids` |
| n/a | edges | | no argument to push to an edge |
| [misuse-system-is-not-enough](misuse-system-is-not-enough.kav) | misuse | negative | `uses System` doesn't cover it (`macs`) |
| [conformance: system-critical-is-not-covered-by-system](../../../conformance/14-standard-library/system-critical-is-not-covered-by-system.kav) | misuse | negative | the same rule, for `board_serial` |
| n/a | fails | | nothing here fails: what a system doesn't say comes back as `""`, 0 or an empty list (14.25) |
| [recipes-machine-key](recipes-machine-key.kav) | recipes | positive | a machine key from the UUID or a MAC, on ids written in the case |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.ids` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
