# tuple-assignment

One `=` sets several places, written as a tuple on each side: `(a, b) = (b, a)`. The right side is worked out first, then the places are set left to right.

Spec: [1.14 Tuple assignment](../../../../docs/spec/01-basics/14-tuple-assignment.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/01-basics](../../../conformance/01-basics/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-rotate-three](basic-rotate-three.kav) | basic | positive | One tuple assignment moves three values around with no temporary variable. |
| [forms-nested](forms-nested.kav) | forms | positive | Tuples nest on both sides of a tuple assignment. |
| [forms-tuple-value](forms-tuple-value.kav) | forms | positive | The right side may be a const that holds a tuple, not only a tuple written out. |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 9 rows | lets, list items, record fields, dict entries, a call's tuple, `(i, xs[i])`, values worked out first, old values, a field beside a let |
| [types.matrix.toml](types.matrix.toml) | types | positive; matrix, pairwise | two lets or two list items of every type from values.toml swapped |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 5 rows | tuples three levels deep, items of a list in a field, fields of records in a list, a list of lists, inside an `if` inside a `for` |
| [places-loop-fibonacci](places-loop-fibonacci.kav) | places | positive | Inside a loop, a tuple assignment steps two values of a sequence at once. |
| [places-while-gcd](places-while-gcd.kav) | places | positive | Inside a while loop, a tuple assignment runs Euclid's steps for the greatest common divisor. |
| [mix-swap-list-items-in-loop](mix-swap-list-items-in-loop.kav) | mix | positive | One pass of a bubble sort swaps neighbouring list items with tuple assignment inside an if. |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | six places, equal values, the smallest and largest `Int8`, an empty list, Unicode text, three types at once |
| [misuse-parameter-place](misuse-parameter-place.kav) | misuse | negative | A parameter can't be a place in a tuple assignment, as it can't be given a value with `=`. |
| [misuse-one-variable-twice](misuse-one-variable-twice.kav) | misuse | negative | `(low, low) = (1, 9)` |
| [fails-index-past-the-end](fails-index-past-the-end.kav) | fails | failure | `(n, slots[n]) = (at, 0)` sets `n` first, so `slots[5]` panics |
| [recipes-order-a-span](recipes-order-a-span.kav) | recipes | positive | Two ends given in either order are put low first with one tuple assignment. |
| [stages-known-values-stay-known](stages-known-values-stay-known.kav) | stages | negative | a let set by a tuple assignment of known values stays known (1.14) |
| n/a | layout | | made by the tool from the cases above; inside `( … )` a line break never ends the statement (1.1), so no break changes the meaning |
| n/a | chain | | assignment is a statement, not an expression (1.8), so it gives no value to chain |
