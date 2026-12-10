# list.flat_map

`xs.flat_map(f: fn(T) -> [U]) -> [U]` gives the items of every list `f` gives, one after another, in order ([2.2](../../../../docs/spec/02-types/02-collections.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-split-lines](basic-split-lines.kav) | basic | positive | split orders into items |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | named function, lambdas |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type, empty, one and many items |
| [nest-in-map](nest-in-map.kav) | nest | positive | flat_map inside map |
| [chain-clean-tags](chain-clean-tags.kav) | chain | positive | flat_map, map, filter |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 10 rows | records with `map`, `match` in the lambda, optionals with `if let`, tuples in `for`, `try` in the lambda, a generic bound, a task, dict pairs and a range, an example, a test block |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | one, some empty, Unicode, one level only, tuples |
| [misuse-lambda-gives-item](misuse-lambda-gives-item.kav) | misuse | negative | a lambda giving a number |
| n/a | fails | | it fails only where its lambda does |
| [recipes-all-tags-of-posts](recipes-all-tags-of-posts.kav) | recipes | positive | every tag of every post, once |
| [recipes-items-across-orders](recipes-items-across-orders.kav) | recipes | positive | every item of every order, counted |
| [recipes-shifts-per-day](recipes-shifts-per-day.kav) | recipes | positive | each staff shift spread into its days |
| n/a | stages | | flat_map calls its lambda while running; the spec gives it no compile-time result |
| [conformance: list-reading-methods-on-empty-and-full-lists](../../../conformance/02-types/list-reading-methods-on-empty-and-full-lists.kav) | edges | positive | flat_map of an empty list |
