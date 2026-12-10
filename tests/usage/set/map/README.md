# set.map

`s.map(f: fn(T) -> U) -> Set<U>` gives a new set: `f` of each value, in insertion order, with equal results kept once ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-lengths](basic-lengths.kav) | basic | positive | word lengths, one kept once |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | named function, lambdas to numbers and tuples |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type but the floats, whose `==` with 2.5 warns (1.8); the sample alone, with another, and missing |
| [types-float.matrix.toml](types-float.matrix.toml) | types | warning, matrix | `Float` and `Float32`, whose `==` with 2.5 warns (1.8); the sample alone, with another, and missing |
| [nest-in-list-map](nest-in-list-map.kav) | nest | positive | inside a list's map |
| [chain-filter-len](chain-filter-len.kav) | chain | positive | map, filter, len |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-a-union-from-a-match-with-guards.cases.toml](mix-a-union-from-a-match-with-guards.cases.toml) | mix | positive, 5 rows | to a union through `match` guards, equal variants kept once |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | empty, all to one value, Unicode, lists, optionals |
| [misuse-result-is-a-set](misuse-result-is-a-set.kav) | misuse | negative | the result stored as a list |
| n/a | fails | | it fails only where its lambda does |
| [recipes-email-domains](recipes-email-domains.kav) | recipes | positive | the domains of email addresses |
| [recipes-shipping-countries](recipes-shipping-countries.kav) | recipes | positive | the countries of the cities an order ships to |
| [recipes-busy-hours](recipes-busy-hours.kav) | recipes | positive | the hours in which people logged in |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so values known while compiling and values worked out while running give the same result in every stage |
| [conformance: set-map-and-filter-give-sets](../../../conformance/14-standard-library/set-map-and-filter-give-sets.kav) | basic | positive | map and filter on many kinds of sets |
