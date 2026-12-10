# union.name

`v.name()` gives the name of the variant `v` holds, as text. It works on any declared union's value, with or without fields. See spec [2.6](../../../../docs/spec/02-types/06-unions.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-name-of-a-variant](basic-name-of-a-variant.kav) | basic | positive | A variant's name |
| n/a | forms | | There is one way to write it: `v.name()` |
| n/a | layout | | Made by the tool from other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | From a written variant, a call, a list item, parsed text |
| [inputs-found-from-a-value](inputs-found-from-a-value.kav) | inputs | positive | From what `from` found by a text value, with a `??` fallback |
| [conformance: enums-list-name-and-parse](../../../conformance/02-types/enums-list-name-and-parse.kav) | types | conformance | On a variant with fields |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | Inside a template |
| [chain-then-upper](chain-then-upper.kav) | chain | positive | Then a text method |
| n/a | places | | A method call; where calls may go is covered by `all`, `parse` and `match` |
| [mix-dict-counts-by-name](mix-dict-counts-by-name.kav) | mix | positive | The key of a dict, counted in a `for` loop |
| [mix-optional-chain-in-a-lambda](mix-optional-chain-in-a-lambda.kav) | mix | positive | After `?.` in a lambda that keeps a local dict, with `??` |
| [mix-display-in-a-list](mix-display-in-a-list.kav) | mix | positive | In an enum's `Display`, shown in a list and a template |
| [mix-test-block](mix-test-block.kav) | mix | positive | In a `test` block, over `all()` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | Text values, number values, a built-in name, fields |
| [misuse-on-an-inline-union](misuse-on-an-inline-union.kav) | misuse | negative | On an inline union |
| n/a | fails | | It can't fail while running |
| [recipes-log-line](recipes-log-line.kav) | recipes | positive | A status in a log line |
| [recipes-css-class-from-state](recipes-css-class-from-state.kav) | recipes | positive | A stock state as a CSS class |
| [recipes-area-per-kind-of-shape](recipes-area-per-kind-of-shape.kav) | recipes | positive | Areas added up per kind of shape |
| n/a | stages | | It always gives a name and never fails, so no stage changes its result |
