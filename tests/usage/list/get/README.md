# list.get

`xs.get(i: Int) -> T?` gives the item at position `i`, or `none` when `i` is past the end or below 0 ([2.2](../../../../docs/spec/02-types/02-collections.md), [2.19](../../../../docs/spec/02-types/19-indexing-and-slicing.md)). `xs[i]` panics instead.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-maybe-item](basic-maybe-item.kav) | basic | positive | an item, and none past the end |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | literal, length arithmetic, index_of result, item arithmetic, length, negative |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type, empty, one and many items |
| [nest-in-sum](nest-in-sum.kav) | nest | positive | `(xs.get(i) ?? 0) + …` |
| [chain-optional-method](chain-optional-method.kav) | chain | positive | `get(i)?.upper() ?? "?"` |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 10 rows | `match` with a guard, `while` until `none`, `?.` on an optional field, an error function with `try`, a generic bound, a dict of lists, tasks, a method with a default, examples, a tuple of optionals in a test block |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | empty, one, last, Unicode, nested, largest and smallest Int |
| [misuse-optional-arithmetic](misuse-optional-arithmetic.kav) | misuse | negative | `get(0) + 5` is refused |
| n/a | fails | | it never fails while running |
| [recipes-read-optional-arguments](recipes-read-optional-arguments.kav) | recipes | positive | optional arguments with defaults |
| [recipes-read-csv-columns-safely](recipes-read-csv-columns-safely.kav) | recipes | positive | a column that may be missing from a CSV line |
| [recipes-neighbours-in-a-queue](recipes-neighbours-in-a-queue.kav) | recipes | positive | who stands before and after each person |
| [stages-known-index-past-end](stages-known-index-past-end.kav) | stages | positive | a known index past the end compiles and gives none |
| [conformance: get-of-a-negative-index-is-none](../../../conformance/02-types/get-of-a-negative-index-is-none.kav) | edges | positive | a negative index gives none |
| [conformance: list-first-last-and-get-of-nothing-are-none](../../../conformance/02-types/list-first-last-and-get-of-nothing-are-none.kav) | edges | positive | get on an empty list |
