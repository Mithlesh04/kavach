# partial

`partial R` is the record `R` with every field one that may be left out. Each field is left out, given a value, or cleared, and `x with changes` applies them. See spec [2.24](../../../../docs/spec/02-types/24-types-made-from-types.md#every-field-optional-partial).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-left-out-reads-none](basic-left-out-reads-none.kav) | basic | positive | A field left out reads as `none` |
| [forms-print-shows-given-and-cleared](forms-print-shows-given-and-cleared.kav) | forms | positive | Printing leaves out what was left out |
| [forms-apply-with](forms-apply-with.kav) | forms | positive | `u with changes` |
| [forms-set-through-let](forms-set-through-let.kav) | forms | positive | A field assigned through a `let` |
| [forms-give-only-when-set](forms-give-only-when-set.kav) | forms | positive | `if let` gives a field only when an optional holds a value |
| n/a | layout | | Made by the tool from the other cases |
| n/a | inputs | | Its values are anonymous record literals, whose inputs are in [anonymous](../anonymous/README.md) |
| [types-of-an-anonymous-record](types-of-an-anonymous-record.kav) | types | positive | `partial` of an anonymous record type |
| n/a | nest | | Its values nest as anonymous records do ([anonymous](../anonymous/README.md)) |
| n/a | chain | | `changes.without(…)` then `has` is [has/chain-after-without](../has/chain-after-without.kav) |
| [places-list-applied-in-a-loop](places-list-applied-in-a-loop.kav) | places | positive | A list of changes applied in a loop |
| [mix-json-merge-patch](mix-json-merge-patch.kav) | mix | positive | Decoded from JSON and written back |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 6 rows | A union payload in a match, checked in a function that fails, read with `if let`, in a task, applied to a frozen record, a test block |
| [edges-cleared-is-not-left-out](edges-cleared-is-not-left-out.kav) | edges | positive | `==` compares the states |
| [misuse-clear-a-required-field](misuse-clear-a-required-field.kav) | misuse | negative | `none` for a field that can't be cleared |
| [misuse-whole-record-given](misuse-whole-record-given.kav) | misuse | negative | A record where a `partial` goes |
| [fails-null-for-a-required-field](fails-null-for-a-required-field.kav) | fails | failure | JSON `null` for a field that can't be cleared |
| [recipes-patch-a-profile](recipes-patch-a-profile.kav) | recipes | positive | A PATCH body applied to a profile |
| [recipes-settings-over-defaults](recipes-settings-over-defaults.kav) | recipes | positive | each user's settings over the defaults |
| [recipes-apply-contact-edits](recipes-apply-contact-edits.kav) | recipes | positive | edits applied one by one, a cleared field too |
| n/a | stages | | The pair already exists: a literal `none` for a field that can't be cleared is a compile error ([misuse-clear-a-required-field](misuse-clear-a-required-field.kav)); the same `null` read from JSON while running is an error value ([fails-null-for-a-required-field](fails-null-for-a-required-field.kav)) |

Its method `has` is [has](../has/README.md).
