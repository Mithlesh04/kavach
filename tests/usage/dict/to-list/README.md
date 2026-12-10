# dict.to_list

`d.to_list() -> [(K, V)]` gives the keys and values as pairs, in insertion order, so the list's methods apply ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-pairs](basic-pairs.kav) | basic | positive | two pairs in order |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | a function's result |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | keys of every built-in value type; empty, one key and two |
| [nest-in-for](nest-in-for.kav) | nest | positive | pairs taken apart by a `for` |
| [chain-map-join](chain-map-join.kav) | chain | positive | to_list, map, join |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-a-task-for-each-pair.cases.toml](mix-a-task-for-each-pair.cases.toml) | mix | positive, 3 rows | a spawned task for each pair, waited for in order |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | empty, tuple keys, none values, dict values, Unicode |
| [misuse-pairs-as-names](misuse-pairs-as-names.kav) | misuse | negative | the pairs stored as text |
| n/a | fails | | it never fails while running |
| [recipes-top-two-scores](recipes-top-two-scores.kav) | recipes | positive | the top two scores |
| [recipes-most-common-words](recipes-most-common-words.kav) | recipes | positive | the two most common words |
| [recipes-numbered-invoice-lines](recipes-numbered-invoice-lines.kav) | recipes | positive | a cart written as numbered invoice lines |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so values known while compiling and values worked out while running give the same result in every stage |
| [conformance: dict-to-list-gives-the-pairs-in-order](../../../conformance/14-standard-library/dict-to-list-gives-the-pairs-in-order.kav) | chain | positive | to_list, sort_by, a slice |
