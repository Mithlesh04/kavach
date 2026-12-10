# dict.len

`d.len() -> Int` gives how many keys the dict holds ([2.2](../../../../docs/spec/02-types/02-collections.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-keys](basic-count-keys.kav) | basic | positive | len of two keys is 2 |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | len of a function's result |
| [inputs-after-adding](inputs-after-adding.kav) | inputs | positive | keys added in a loop, one set twice |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | keys of every built-in value type; empty, one key and two |
| [nest-in-template](nest-in-template.kav) | nest | positive | inside a template string |
| [chain-is-even](chain-is-even.kav) | chain | positive | len, then is_even |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-counted-in-a-while-loop.cases.toml](mix-counted-in-a-while-loop.cases.toml) | mix | positive, 5 rows | words counted in a `while` with `continue`, `break` and a module constant |
| [mix-dicts-in-a-set](mix-dicts-in-a-set.kav) | mix | positive | equal dicts in a set, their sizes through `map` and `sum` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | empty, one, Unicode, nested, 0.0 and -0.0, none values, full |
| [misuse-len-function](misuse-len-function.kav) | misuse | negative | `len(stock)` is refused |
| n/a | fails | | it never fails while running |
| [recipes-count-distinct-words](recipes-count-distinct-words.kav) | recipes | positive | how many different words |
| [recipes-inventory-summary](recipes-inventory-summary.kav) | recipes | positive | products and low stock after deliveries |
| [recipes-anagram-groups](recipes-anagram-groups.kav) | recipes | positive | words grouped by their letters |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so values known while compiling and values worked out while running give the same result in every stage |
| [conformance: map-methods-read-keys-and-values](../../../conformance/02-types/map-methods-read-keys-and-values.kav) | basic | positive | len before and after remove |
