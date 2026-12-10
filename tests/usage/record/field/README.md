# record.field

Reading a record's field with `record.name`, and setting it through a `let` (`user.age = 32`, `count += 1`). The field must be one the type declares. See spec [2.4](../../../../docs/spec/02-types/04-records.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-a-field](basic-read-a-field.kav) | basic | positive | A field is read with a dot |
| n/a | forms | | One way to write it: `.name` |
| n/a | layout | | Made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | The record comes from a literal, a list item, a `with` copy, a dict value |
| n/a | types | | A field of each type is read in [declare.cases.toml](../declare.cases.toml) |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | Fields inside a template |
| [chain-through-nested-records](chain-through-nested-records.kav) | chain | positive | A field of a field, then a method |
| [places-in-a-for-loop](places-in-a-for-loop.kav) | places | positive | Read for each record of a list |
| [mix-field-of-a-found-record](mix-field-of-a-found-record.kav) | mix | positive | `?.item` on the optional `find` gives |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 12 rows | In a match guard, an optional field in a `for`, an error function with `try`, `require` and `ensure`, a closure, a generic record with a bound, records in a dict, a union payload, tasks, a module constant, a `while` with `break`, a frozen record |
| [mix-destructuring.cases.toml](mix-destructuring.cases.toml) | mix | positive, 8 rows | Fields taken apart: renamed, nested, with a default, by the type's name, in a `for` with `enumerate`, into `let`s, inside a tuple, in a loop over a range |
| [edges-nested-field-set-through-let](edges-nested-field-set-through-let.kav) | edges | positive | Setting a nested field changes only the copy |
| [edges-op-assign-on-a-field](edges-op-assign-on-a-field.kav) | edges | positive | `+=` on a field |
| [misuse-misspelled-field](misuse-misspelled-field.kav) | misuse | negative | A field the type doesn't have |
| n/a | fails | | Reading a field never fails while running |
| [recipes-bill-total](recipes-bill-total.kav) | recipes | positive | Each line's amount and the bill's total |
| [recipes-bank-account-balance](recipes-bank-account-balance.kav) | recipes | positive | a balance changed through its field, with an overdraft warning |
| [recipes-level-up-a-hero](recipes-level-up-a-hero.kav) | recipes | positive | a hero's fields changed as points come in |
| [stages-literal-too-big-for-a-field](stages-literal-too-big-for-a-field.kav) | stages | negative | A literal that doesn't fit an `Int8` field, set through a `let`: a compile error |
| [stages-worked-out-too-big-for-a-field](stages-worked-out-too-big-for-a-field.kav) | stages | failure | The same value worked out while running: a panic |

Covered by conformance, not repeated: a field set through a `let` ([records-are-values](../../../conformance/02-types/records-are-values.kav)), a field of a `const` ([field-of-a-const-record-cannot-change](../../../conformance/02-types/field-of-a-const-record-cannot-change.kav)).
