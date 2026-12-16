# set.fold

`s.fold(start, f)` makes one value from a set's values, in the order they were added, as a list's [fold](../../list/fold/README.md) does ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-joined-names](basic-joined-names.kav) | basic | positive | fold joins a set's names into one text, in the order they were added. |
| n/a | forms | | it has one form; the functions it takes are in [list/fold](../../list/fold/README.md) |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | the starts and functions it takes are in [list/fold](../../list/fold/README.md) |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | values of every type of values.toml: none, one and two |
| n/a | nest | | the same as a list's: [list/fold](../../list/fold/README.md) |
| [chain-after-map](chain-after-map.kav) | chain | positive | map keeps equal results once, so the fold after it adds each length once. |
| n/a | places | | a method call is an expression: nest, chain and recipes show it in templates, loops and functions |
| n/a | mix | | the same as a list's: [list/fold](../../list/fold/README.md) |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | a value given twice, taken out and added again, none left, a full set |
| [misuse-reduce](misuse-reduce.kav) | misuse | negative | reduce is another language's name for fold, and its start would come last: the error names fold(start, f). |
| n/a | fails | | it fails only where its function does |
| [recipes-a-shared-key-for-a-set-of-tags](recipes-a-shared-key-for-a-set-of-tags.kav) | recipes | positive | A set of permissions becomes one number, a bit for each, which can be stored in a file. |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so known values and values worked out while running give the same result in every stage |
