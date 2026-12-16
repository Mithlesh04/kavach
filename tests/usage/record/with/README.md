# with

`value with { field: new, … }` makes a copy of a record with some fields changed. It also takes a `partial` value (see [partial](../partial/README.md)). See spec [2.4](../../../../docs/spec/02-types/04-records.md#updating-a-record).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-change-two-fields](basic-change-two-fields.kav) | basic | positive | Two fields changed, the original kept |
| [forms-nested-with](forms-nested-with.kav) | forms | positive | A `with` inside a `with` for a nested record |
| [forms-clear-an-optional-field](forms-clear-an-optional-field.kav) | forms | positive | A field set back to `none` |
| [layout.matrix.toml](layout.matrix.toml) | layout | positive, pairwise | Fields over lines after commas, comments between them, the closing brace on the last field's line, after `=`; every type; 1, 2 and 6 fields (1.1) |
| [layout-breaks.matrix.toml](layout-breaks.matrix.toml) | layout | negative, pairwise | `with` starting the next line: the line before has ended (1.1) |
| [inputs-record-from-a-call](inputs-record-from-a-call.kav) | inputs | positive | The record a call gives, values from parameters |
| [types-generic-record](types-generic-record.kav) | types | positive | A generic record keeps its field types |
| [nest-in-a-list-literal](nest-in-a-list-literal.kav) | nest | positive | Copies as items of a list literal |
| [chain-then-a-method](chain-then-a-method.kav) | chain | positive | A method called on the copy |
| [places-in-a-loop](places-in-a-loop.kav) | places | positive | A new copy on each turn of a loop |
| [places-in-a-return](places-in-a-return.kav) | places | positive | A function's last line |
| [mix-with-in-match-arms](mix-with-in-match-arms.kav) | mix | positive | A different copy in each `match` arm |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 13 rows | A `for` with `continue`, `if let`, an example, match guards, a dict value, a closure, an error function in a loop, tasks, a `Shared` update, a module constant, a union payload, a test block, named arguments with defaults |
| [edges-same-value-gives-an-equal-record](edges-same-value-gives-an-equal-record.kav) | edges | positive | A field set to the value it has |
| [misuse-value-of-the-wrong-type](misuse-value-of-the-wrong-type.kav) | misuse | negative | A value of another type for a field |
| [misuse-on-an-optional-record](misuse-on-an-optional-record.kav) | misuse | negative | `with` on the optional `find` gives, before `if let` takes the record out |
| [fails-breaks-an-invariant](fails-breaks-an-invariant.kav) | fails | failure; failure under test | A copy that breaks the type's invariant panics |
| [recipes-apply-a-discount](recipes-apply-a-discount.kav) | recipes | positive | Discounted copies of a list of products |
| [recipes-promote-senior-staff](recipes-promote-senior-staff.kav) | recipes | positive | staff with 5 or more years copied with a raise |
| [recipes-move-a-game-piece](recipes-move-a-game-piece.kav) | recipes | positive | a position copied with one coordinate changed per move |
| [stages-literal-too-big-for-a-field](stages-literal-too-big-for-a-field.kav) | stages | negative | A literal that doesn't fit an `Int8` field, given by `with`: a compile error |
| [stages-worked-out-too-big-for-a-field](stages-worked-out-too-big-for-a-field.kav) | stages | failure | The same value worked out while running: a panic |

Covered by conformance, not repeated: one field changed ([with-makes-a-copy](../../../conformance/02-types/with-makes-a-copy.kav)), a field the type doesn't have ([with-names-only-existing-fields](../../../conformance/02-types/with-names-only-existing-fields.kav)), on a frozen record ([with-on-a-frozen-record-gives-a-plain-value](../../../conformance/02-types/with-on-a-frozen-record-gives-a-plain-value.kav)), on anonymous records ([anonymous-records-copy-with-with](../../../conformance/02-types/anonymous-records-copy-with-with.kav), [with-on-an-anonymous-record-names-its-fields](../../../conformance/02-types/with-on-an-anonymous-record-names-its-fields.kav), [with-on-an-anonymous-record-keeps-field-types](../../../conformance/02-types/with-on-an-anonymous-record-keeps-field-types.kav)).
