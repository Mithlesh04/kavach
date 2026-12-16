# std.table.Table.fold

`t.fold(start, f)`: one value from all the rows, `f(so_far, row)` for each row in order, as a list's [fold](../../list/fold/README.md) does. Spec [14.34](../../../../docs/spec/14-standard-library/34-table.md), [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-total-of-a-column](basic-total-of-a-column.kav) | basic | positive | one column added up |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 3 rows | a short lambda, one with a block, a named function |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | a start from a typed constant is in types, a table worked out by a call in chain |
| [types-results.cases.toml](types-results.cases.toml) | types | positive, 6 rows | an `Int`, text, a `Bool`, a tuple, a list and a record as the result |
| n/a | nest | | in another fold's function and in templates: [list/fold](../../list/fold/README.md) has them, with the same meaning |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 4 rows | after `filter`, `sort_by` and a slice; then a number's `text` |
| n/a | places | | a method call is an expression: forms, chain and mix show it in a loop, an argument and a constant |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 3 rows | the same as over `rows()`, for each group, an error that ends it |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | no rows, one row, the order, the table unchanged |
| [misuse.cases.toml](misuse.cases.toml) | misuse | negative, 4 rows | a whole start for floats, a missing column, `reduce`, a whole row added |
| [fails-divided-by-a-month-of-zero](fails-divided-by-a-month-of-zero.kav) | fails | failure | a division by zero inside the function |
| [recipes-a-running-balance](recipes-a-running-balance.kav) | recipes | positive | the balance now and the lowest one, from a bank statement's CSV text |
| n/a | stages | | the spec checks none of its values while compiling: values known while compiling and worked out while running give the same result at every stage |
| [conformance: table-fold-goes-through-the-rows](../../../conformance/14-standard-library/table-fold-goes-through-the-rows.kav) | basic | conformance | two columns folded; linked, not copied |
