# list.parallel_map

`xs.parallel_map(f, max: n)` runs `f` on each item in a task of its own, at most `max` tasks at a time, and gives the results in the items' order. Without `max`, or with 0, every task starts at once. Given a function that can fail, it fails with the first error in the items' order; a panic in an item's task is a panic where it was called: "an item of `parallel_map` panicked: …" ([9.3](../../../../docs/spec/09-concurrency/03-doing-many-things-at-once.md#93-doing-many-things-at-once)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-page-lengths](basic-page-lengths.kav) | basic | positive | each page's length, in order |
| n/a | forms | | it has one form: the method call, with `max` by name |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | named function, lambdas, `max` written, worked out, and 0 |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-in-map](nest-in-map.kav) | nest | positive | inside a map's lambda |
| [chain-then-sum](chain-then-sum.kav) | chain | positive | parallel_map, then sum |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas and functions |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | empty, one, `max` past the count, `max: 1`, negatives |
| [misuse-workers-argument](misuse-workers-argument.kav) | misuse | negative | `workers:` instead of `max:` |
| [fails-an-item-panics](fails-an-item-panics.kav) | fails | failure | a division by zero in one item's task |
| [fails-first-error-in-order](fails-first-error-in-order.kav) | fails | positive | the first error in the items' order |
| [recipes-count-words-in-documents](recipes-count-words-in-documents.kav) | recipes | positive | words counted in several documents at once |
| [stages-every-core-count.matrix.toml](stages-every-core-count.matrix.toml) | stages | positive, matrix | sizes × `max`, at 1, 2 and all cores, in run and build: the results map gives |
| [conformance: parallel-map-keeps-order-and-limit](../../../conformance/09-concurrency/parallel-map-keeps-order-and-limit.kav) | basic | positive | the order of starts and ends with `max: 2` |
| [conformance: parallel-map-passes-a-panic-on](../../../conformance/09-concurrency/parallel-map-passes-a-panic-on.kav) | fails | failure | a panic in an item's task |
| [conformance: built-in-methods-pass-a-functions-error-on](../../../conformance/05-errors/built-in-methods-pass-a-functions-error-on.kav) | fails | positive | an error from the function given |
