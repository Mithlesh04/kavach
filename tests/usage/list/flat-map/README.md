# list.flat_map

`xs.flat_map(f: fn(T) -> [U]) -> [U]` gives the items of every list `f` gives, one after another, in order ([2.2](../../../../docs/spec/02-types/02-collections.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-split-lines](basic-split-lines.kav) | basic | positive | split orders into items |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | named function, lambdas |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-in-map](nest-in-map.kav) | nest | positive | flat_map inside map |
| [chain-clean-tags](chain-clean-tags.kav) | chain | positive | flat_map, map, filter |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | one, some empty, Unicode, one level only, tuples |
| [misuse-lambda-gives-item](misuse-lambda-gives-item.kav) | misuse | negative | a lambda giving a number |
| n/a | fails | | it fails only where its lambda does |
| [recipes-all-tags-of-posts](recipes-all-tags-of-posts.kav) | recipes | positive | every tag of every post, once |
| n/a | stages | | flat_map calls its lambda while running; the spec gives it no compile-time result |
| [conformance: list-reading-methods-on-empty-and-full-lists](../../../conformance/02-types/list-reading-methods-on-empty-and-full-lists.kav) | edges | positive | flat_map of an empty list |
