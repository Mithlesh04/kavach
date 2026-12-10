# anonymous-record

A record value or type written inline, `(w: 2, h: 3)` and `(w: Int, h: Int)`, with no declaration. It matches by its field names and types; an alias (`type Size = (w: Int, h: Int)`) names it. See spec [2.14](../../../../docs/spec/02-types/14-anonymous-records.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-return-two-named-values](basic-return-two-named-values.kav) | basic | positive | A function's result with two named fields |
| [forms-alias](forms-alias.kav) | forms | positive | An alias and the written-out shape are one type |
| [forms-function-field](forms-function-field.kav) | forms | positive | A function in a field, called |
| [forms-nested](forms-nested.kav) | forms | positive | One inside another |
| n/a | layout | | Made by the tool from the other cases |
| n/a | inputs | | A literal takes any expression as a field value, as a declared record does (field values are in [literals.cases.toml](../literals.cases.toml)) |
| [conformance: anonymous-record-fields-take-optionals](../../../conformance/02-types/anonymous-record-fields-take-optionals.kav) | types | conformance | Optional fields, linked, not copied |
| [nest-as-a-call-argument](nest-as-a-call-argument.kav) | nest | positive | A literal inside a call's arguments |
| [chain-field-then-method](chain-field-then-method.kav) | chain | positive | A call's result, a field, then a method |
| [places-items-of-a-list](places-items-of-a-list.kav) | places | positive | Items of a list |
| [places-made-in-a-lambda](places-made-in-a-lambda.kav) | places | positive | Built by a lambda |
| [mix-sort-by-a-field](mix-sort-by-a-field.kav) | mix | positive | Sorted by a field |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 13 rows | Taken apart from a result, match guards in a `for`, an optional with `?.` and `if let`, dict values, `with` in a loop, a closure in a field, a generic bound, a function that fails, tasks, set items, printed in a list and a template, an alias as a module constant, inside a tuple |
| [edges-unicode-and-empty-text](edges-unicode-and-empty-text.kav) | edges | positive | Empty and Japanese text in fields |
| [edges-fields-keep-order](edges-fields-keep-order.kav) | edges | positive | An anonymous record's fields keep the order written, not name order, in print, in JSON and in its schema |
| [misuse-field-of-another-type](misuse-field-of-another-type.kav) | misuse | negative | A field value of another type |
| [misuse-a-field-it-lacks](misuse-a-field-it-lacks.kav) | misuse | negative | A field it doesn't have |
| n/a | fails | | Checked when compiling: nothing about the record fails while running |
| [recipes-word-stats](recipes-word-stats.kav) | recipes | positive | Word count and longest word as named fields |
| [recipes-temperature-range-per-city](recipes-temperature-range-per-city.kav) | recipes | positive | a function gives each city's low and high as one record |
| [recipes-pick-columns-for-a-report](recipes-pick-columns-for-a-report.kav) | recipes | positive | two columns picked out of employee records |
| [stages-literal-too-big-for-a-field](stages-literal-too-big-for-a-field.kav) | stages | negative | A literal that doesn't fit an `Int8` field of a literal: a compile error |
| [stages-worked-out-too-big-for-a-field](stages-worked-out-too-big-for-a-field.kav) | stages | failure | The same value worked out while running: a panic |

Covered by conformance, not repeated: [anonymous-records-need-no-type](../../../conformance/02-types/anonymous-records-need-no-type.kav), [anonymous-records-match-by-field-names](../../../conformance/02-types/anonymous-records-match-by-field-names.kav), [anonymous-records-copy-with-with](../../../conformance/02-types/anonymous-records-copy-with-with.kav), [anonymous-record-fields-change-through-let](../../../conformance/02-types/anonymous-record-fields-change-through-let.kav), [anonymous-record-fields-of-a-const-cannot-change](../../../conformance/02-types/anonymous-record-fields-of-a-const-cannot-change.kav), [anonymous-record-fields-take-optionals](../../../conformance/02-types/anonymous-record-fields-take-optionals.kav), [one-named-field-makes-a-record](../../../conformance/02-types/one-named-field-makes-a-record.kav), [declared-types-stay-nominal](../../../conformance/02-types/declared-types-stay-nominal.kav).
