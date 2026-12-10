# text-builder.is_empty

`b.is_empty() -> Bool`: whether `b` holds no characters. Spec [2.18](../../../../docs/spec/02-types/18-text-views.md).

Conformance: [text-builders-change-in-place](../../../conformance/02-types/text-builders-change-in-place.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-new-builder](basic-new-builder.kav) | basic | positive | A new builder is empty. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-after-push](inputs-after-push.kav) | inputs | positive | is_empty is false once text is pushed. |
| n/a | types | | It takes and gives fixed types (2.18), with no generics |
| n/a | nest | | It is called inside other calls in the recipes case |
| n/a | chain | | Its result is used by the other cases |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function and a loop |
| [mix-loops-optionals-and-records.cases.toml](mix-loops-optionals-and-records.cases.toml) | mix | positive, 6 rows | is_empty in an if that is the last value, deciding an optional result, as a while condition, over a dict of builders, in a record method, in a lambda |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | one row per case; each row says what it shows |
| [misuse-builder-as-condition](misuse-builder-as-condition.kav) | misuse | negative | A builder is not a Bool: ask is_empty. |
| n/a | fails | | It never fails (2.18) |
| [recipes-join-filled-fields](recipes-join-filled-fields.kav) | recipes | positive | Join the filled-in parts of an address, with a comma only between them. |
| [recipes-csv-with-one-header](recipes-csv-with-one-header.kav) | recipes | positive | Export paid orders as CSV, writing the header only before the first row. |
| [recipes-list-in-a-sentence](recipes-list-in-a-sentence.kav) | recipes | positive | Write a shopping list as a sentence, with commas and an `and` before the last item. |
| n/a | stages | | The spec gives no check while compiling for a builder (2.18): it runs the same with literals |
