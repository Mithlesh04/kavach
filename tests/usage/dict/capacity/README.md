# dict.capacity

`Dict.capacity(n: Int) -> {K: V}` and `Dict.capacity(n: Int, first: {K: V}) -> {K: V}` make a dict of at most `n` keys, for an `n` worked out while the program runs. Its type is the plain `{K: V}`; the limit belongs to the value and goes with its copies. A number known while compiling is a compile error that names `Dict<max: n>`; below 0 counts as 0; more first entries than `n` is a panic ([2.2](../../../../docs/spec/02-types/02-collections.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-room-for-n](basic-room-for-n.kav) | basic | positive | an index of two |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | parameter, expressions, first entries, below 0 |
| [types.matrix.toml](types.matrix.toml) | types | positive, pairwise | every item type of values.toml, sized ones too, at a capacity below 0, of 0, 1, just full and with room left |
| [nest-as-argument](nest-as-argument.kav) | nest | positive | given straight to a function |
| [chain-keys](chain-keys.kav) | chain | positive | capacity with first entries, then keys |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-default-argument-and-module-constant.cases.toml](mix-default-argument-and-module-constant.cases.toml) | mix | positive, 5 rows | made in a function with a default argument, filled from a module constant |
| [edges-copy-keeps-limit](edges-copy-keeps-limit.kav) | edges | positive | a copy is full too |
| [misuse-first-not-a-dict](misuse-first-not-a-dict.kav) | misuse | negative | a list as the first entries |
| [fails-too-many-first](fails-too-many-first.kav) | fails | failure | three first entries for two |
| [recipes-cache-of-n-cities](recipes-cache-of-n-cities.kav) | recipes | positive | a cache sized while running |
| [recipes-price-cache](recipes-price-cache.kav) | recipes | positive | a price cache sized while running |
| [recipes-scoreboard-per-player](recipes-scoreboard-per-player.kav) | recipes | positive | a scoreboard with one key per player |
| [stages-known-number](stages-known-number.kav) | stages | negative | a size known while compiling names `Dict<max: 3>` |
| [stages-worked-out-number](stages-worked-out-number.kav) | stages | positive | the same size worked out while running |
| [conformance: capacity-holds-at-most-n](../../../conformance/02-types/capacity-holds-at-most-n.kav) | basic | positive | `Dict.capacity(n, first)`, and 2000 keys |
| [conformance: capacity-full-map-panics](../../../conformance/02-types/capacity-full-map-panics.kav) | fails | failure | a new key in a full dict |
| [conformance: capacity-with-a-known-number-is-an-error](../../../conformance/02-types/capacity-with-a-known-number-is-an-error.kav) | misuse | negative | a known number names the type to write |
