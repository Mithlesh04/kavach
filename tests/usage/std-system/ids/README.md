# std.system.ids

`system.ids() -> Ids` gives `Ids(system_uuid:, board_serial:, macs:)`: what names this exact machine. Windows, and Linux for root. It needs `System.critical.read` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#every-part-of-the-machine)). These are the most private facts of a machine: cases never print, compare or count them.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-the-ids](basic-read-the-ids.kav) | basic | positive | read with its type written out; nothing printed from it |
| n/a | inputs | | it takes no arguments |
| n/a | nest | | the ids are private: a case may not print or combine them |
| n/a | chain | | the ids are private: a case may not print or combine them |
| n/a | edges | | no argument to push to an edge |
| [misuse-system-is-not-enough](misuse-system-is-not-enough.kav) | misuse | negative | `uses System` doesn't cover it (`macs`) |
| [recipes-machine-key](recipes-machine-key.kav) | recipes | positive | a machine key from the UUID or a MAC, on ids written in the case |
| [conformance: system-critical-is-not-covered-by-system](../../../conformance/14-standard-library/system-critical-is-not-covered-by-system.kav) | misuse | negative | the same rule, for `board_serial` |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.ids` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
