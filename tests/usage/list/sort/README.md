# list.sort

`items.sort() -> [T]` gives a sorted copy of a list whose items have an order ([1.8](../../../../docs/spec/01-basics/08-operators.md#18-operators)): numbers, text, characters, `Bool`, `Bytes`, and tuples and lists of them. The list itself doesn't change. `NaN` sorts after every number ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-scores](basic-scores.kav) | basic | positive | three scores |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | a call result, `+`, a slice, a mapped list |
| [nest-each-group](nest-each-group.kav) | nest | positive | sort inside map |
| [chain-top-three](chain-top-three.kav) | chain | positive | sort, reverse, first three |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 11 rows | tuples in `for`, a `Comparable` bound, a `match` with a guard, an error function with `try`, optional fields, a dict's lists in `for`, tasks, a method with a default, an example, a test block, a frozen constant |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | one item, repeats, Int limits, UInt8, case and accents, scripts, Bools, tuples |
| [misuse-reverse-argument](misuse-reverse-argument.kav) | misuse | negative | `sort(reverse: true)` |
| [misuse-set-has-no-order](misuse-set-has-no-order.kav) | misuse | negative | sort of a set |
| n/a | fails | | sort never fails while running |
| [recipes-guest-list-in-order](recipes-guest-list-in-order.kav) | recipes | positive | a guest list in order |
| [recipes-top-three-scores](recipes-top-three-scores.kav) | recipes | positive | each class's top three scores and its lowest |
| [recipes-sort-version-numbers](recipes-sort-version-numbers.kav) | recipes | positive | versions sorted by their numbers, not their text |
| n/a | stages | | it has no `require` on a number and never fails itself, so values known while compiling give nothing different from values worked out while running (1.8, 7.7) |
| [conformance: sort-and-slices-give-copies](../../../conformance/14-standard-library/sort-and-slices-give-copies.kav) | edges | positive | the list doesn't change; empty list |
| [conformance: sort-puts-nan-last](../../../conformance/14-standard-library/sort-puts-nan-last.kav) | edges | positive | `NaN` last |
| [conformance: list-sort-orders-chars-decimals-and-sized-numbers](../../../conformance/14-standard-library/list-sort-orders-chars-decimals-and-sized-numbers.kav) | edges | positive | Chars, infinities, Int8, Decimal |
| [conformance: sort-takes-every-ordered-type](../../../conformance/14-standard-library/sort-takes-every-ordered-type.kav) | types | positive | lists, Bytes and text views |
| [conformance: sort-needs-items-with-an-order](../../../conformance/14-standard-library/sort-needs-items-with-an-order.kav) | misuse | negative | a list of records |
| [conformance: list-sort-is-not-a-text-method](../../../conformance/14-standard-library/list-sort-is-not-a-text-method.kav) | misuse | negative | sort of a `String` |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type has an order: sort, sort_by, min, max, min_by and max_by agree on empty, one and many items |
