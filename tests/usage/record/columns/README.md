# record.columns

A record type that implements `Columns` is kept field by field in every list of it (all the `x` values, then all the `y` values), so a loop over a few fields reads only their memory. Nothing else changes: every operation gives what it gives for any record. Its fields are numbers (not `Decimal` or `BigInt`), `Bool` or `Char`; it is written where the type is declared, and not together with `Drop`. Spec [2.26](../../../../docs/spec/02-types/26-column-layouts.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-move-two-dots](basic-move-two-dots.kav) | basic | positive | one field of each item changed from another |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 6 rows | a list with a limit, of fixed length, a `Ring`; a default, a method, `Display` beside `Columns` |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | `Columns` takes nothing; what a record's fields are given is in [field](../field/README.md) |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | a field of every whole-number and float type, `Bool` and `Char` × one, three and a hundred items, pairwise |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 3 rows | the list in a record's field, a dict's value, another list |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 5 rows | `filter` and `sum`, `sort_by` and `map`, a slice, `max_by`, `group_by` |
| [places.cases.toml](places.cases.toml) | places | positive, 4 rows | a module constant, a parameter and a result, a task, an `inout` argument |
| [places-in-another-module](places-in-another-module.kav) | places | positive | the type in one module, the list in another |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 6 rows | record patterns in `match`, `with`, swaps, JSON, `insert` and `remove`, a frozen list |
| [mix-mapped-on-the-gpu](mix-mapped-on-the-gpu.kav) | mix | positive | the list through a `gpu fn` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | an empty list, emptied and filled again, fields of three widths, a copy, an item taken out |
| [edges-twenty-thousand-items](edges-twenty-thousand-items.kav) | edges | positive | a list that grows to 20 000 items |
| [misuse-fields.cases.toml](misuse-fields.cases.toml) | misuse | negative, 10 rows | text, a list, an optional, a dict, a tuple, `Decimal`, `BigInt`, a record, a union, a distinct type |
| [misuse-a-type-parameter](misuse-a-type-parameter.kav) | misuse | negative | a field of type `T` |
| [misuse-added-later](misuse-added-later.kav) | misuse | negative | `extend Point: Columns` |
| [misuse-with-drop](misuse-with-drop.kav) | misuse | negative | `Columns` and `Drop` together |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 3 rows | an index past the end, a field that overflows, a full list |
| [recipes-bounce-balls](recipes-bounce-balls.kav) | recipes | positive | a physics step over many balls |
| [recipes-totals-of-a-sales-table](recipes-totals-of-a-sales-table.kav) | recipes | positive | a table summed over two fields |
| [stages-same-with-and-without](stages-same-with-and-without.kav) | stages | positive | one loop over a `Columns` type and over a plain record |
| [stages-a-known-index](stages-a-known-index.kav) | stages | negative | a known index past the end is a compile error |
| [conformance: a-columns-record-gives-the-same-results](../../../conformance/02-types/a-columns-record-gives-the-same-results.kav) | mix | conformance | many operations on one list |
