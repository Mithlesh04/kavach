# freeze

`x.freeze()` gives a `Frozen<T>`: a value whose fields and items never change, even in a `let`, all the way down. `freeze(nested: false)` freezes only the top level, and `freeze(key: k)` seals it. See spec [2.20](../../../../docs/spec/02-types/20-frozen-values.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-freeze-a-dict](basic-freeze-a-dict.kav) | basic | positive | A frozen dict, read |
| [conformance: nested-false-freezes-only-the-top-level](../../../conformance/02-types/nested-false-freezes-only-the-top-level.kav) | forms | conformance | `freeze(nested: false)`: already a conformance test, linked, not copied |
| [conformance: a-key-seals-a-frozen-value](../../../conformance/02-types/a-key-seals-a-frozen-value.kav) | forms | conformance | `freeze(key: k)`: already a conformance test, linked, not copied |
| [conformance: a-plain-value-goes-into-a-frozen-one-as-a-copy](../../../conformance/02-types/a-plain-value-goes-into-a-frozen-one-as-a-copy.kav) | forms | conformance | `const f: Frozen<[Int]> = xs`: already a conformance test, linked, not copied |
| n/a | layout | | Made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | A record, a call's result, a list literal, a `with` copy, text |
| [types.cases.toml](types.cases.toml) | types | positive, one row per built-in type | A frozen list of each type, read |
| [nest-in-a-reading-function](nest-in-a-reading-function.kav) | nest | positive | Given to a function that only reads |
| [chain-map-makes-a-plain-list](chain-map-makes-a-plain-list.kav) | chain | positive | `map` after it makes a plain list |
| [places-a-record-field](places-a-record-field.kav) | places | positive | A record field of type `Frozen<T>` |
| [mix-loop-over-frozen-orders](mix-loop-over-frozen-orders.kav) | mix | positive | A `for` loop over frozen records |
| [mix-control-flow-and-data.cases.toml](mix-control-flow-and-data.cases.toml) | mix | positive, 18 rows | In `if`/`else`, `match` with a guard, `while` with `break`, `for` with `continue`, `fail`/`catch`/`try`, `?.` and `??`, `if let`, a lambda, a generic bound, a record method, a named argument, `with`, a dict, a tuple, a union payload, a template and a set, a module constant, a task |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | Empty, a number, empty and Unicode text, deep nesting |
| [misuse-change-a-loop-item](misuse-change-a-loop-item.kav) | misuse | negative | A loop's item stays frozen |
| [misuse-method-result-stays-frozen](misuse-method-result-stays-frozen.kav) | misuse | negative | What `get` hands out stays frozen |
| [conformance: a-frozen-value-cant-be-frozen-again](../../../conformance/02-types/a-frozen-value-cant-be-frozen-again.kav) | misuse | conformance | Already a conformance test, linked, not copied |
| [conformance: a-frozen-list-cant-change-in-place](../../../conformance/02-types/a-frozen-list-cant-change-in-place.kav) | misuse | conformance | Already a conformance test, linked, not copied |
| [conformance: nested-is-written-true-or-false](../../../conformance/02-types/nested-is-written-true-or-false.kav) | misuse | conformance | Already a conformance test, linked, not copied |
| [misuse-remove-and-insert.cases.toml](misuse-remove-and-insert.cases.toml) | misuse | negative, 4 rows | `remove`, `remove_many`, `insert` and an assigned field |
| n/a | fails | | Freezing never fails while running |
| [recipes-hand-out-a-price-list](recipes-hand-out-a-price-list.kav) | recipes | positive | A frozen price list handed out and read for a bill |
| [recipes-tax-rates-table](recipes-tax-rates-table.kav) | recipes | positive | a frozen tax table read by a plain function |
| [recipes-freeze-config-after-loading](recipes-freeze-config-after-loading.kav) | recipes | positive | a config built from arguments, then frozen |
| [conformance: freeze-is-deep-by-default](../../../conformance/02-types/freeze-is-deep-by-default.kav) | edges | conformance | Already a conformance test, linked, not copied |
| [conformance: parts-of-a-frozen-value-stay-frozen](../../../conformance/02-types/parts-of-a-frozen-value-stay-frozen.kav) | edges | conformance | Already a conformance test, linked, not copied |
| [conformance: items-a-method-gives-stay-frozen](../../../conformance/02-types/items-a-method-gives-stay-frozen.kav) | edges | conformance | Already a conformance test, linked, not copied |
| [conformance: a-frozen-value-goes-to-a-function-that-only-reads](../../../conformance/02-types/a-frozen-value-goes-to-a-function-that-only-reads.kav) | nest | conformance | Already a conformance test, linked, not copied |
| n/a | stages | | Every rule of a frozen value is checked while compiling, and freezing costs nothing while running, so no stage changes a result |
