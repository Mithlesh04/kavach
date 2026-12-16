# list.remove

`xs.remove(at) -> T` takes out the item at position `at` and gives it back; the items after it move down by one. A position out of range panics with the message `xs[at]` gives, and is a compile error when it is certain. It changes the list, so it needs a `let`; its result may be left unused ([2.2](../../../../docs/spec/02-types/02-collections.md), [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)). Several items at once go through [remove_many](../remove-many/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-next-in-line](basic-next-in-line.kav) | basic | positive | the first in a queue leaves it |
| [forms-alone-on-a-line](forms-alone-on-a-line.kav) | forms | positive | the result left unused |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | a const, the last position, one found by value; on an item, a dict's entry and a field |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every type of values.toml × the first, middle and only item, pairwise |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 3 rows | inside a `push`, a template, a tuple |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 3 rows | `upper`, `len` and arithmetic, `split` and an index |
| [places.cases.toml](places.cases.toml) | places | positive, 3 rows | a `while` loop, a task, a `match` arm |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 4 rows | `if let` with `index_of`, two calls in a row, a copy made before, `insert` to put it back |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | the only and the last item, `none` as an item, an empty list as an item, another script, a full limited list |
| [misuse.cases.toml](misuse.cases.toml) | misuse | negative, 6 rows | on a `const`, a value, two positions, a list, Python's `del`, C#'s `removeAt` |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 2 rows | a position past the end or below zero |
| [recipes-cancel-an-order](recipes-cancel-an-order.kav) | recipes | positive | an order cancelled by its number, or an error |
| [stages-known-positions.cases.toml](stages-known-positions.cases.toml) | stages | negative, 2 rows | a known position that is certain to be wrong is a compile error |
| [conformance: remove-takes-a-position-not-a-value](../../../conformance/02-types/remove-takes-a-position-not-a-value.kav) | misuse | conformance | what each message says to write |
