# union.name

`v.name()` gives the name of the variant `v` holds, as text. It works on any declared union's value, with or without fields. See spec [2.6](../../../../docs/spec/02-types/06-unions.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-name-of-a-variant](basic-name-of-a-variant.kav) | basic | positive | A variant's name |
| n/a | forms | | There is one way to write it: `v.name()` |
| n/a | layout | | Made by the tool from other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | From a written variant, a call, a list item, parsed text |
| [conformance: enums-list-name-and-parse](../../../conformance/02-types/enums-list-name-and-parse.kav) | types | conformance | On a variant with fields |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | Inside a template |
| [chain-then-upper](chain-then-upper.kav) | chain | positive | Then a text method |
| n/a | places | | A method call; where calls may go is covered by `all`, `parse` and `match` |
| n/a | mix | | Covered by the recipe, with a function and a template |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | Text values, number values, a built-in name, fields |
| [misuse-on-an-inline-union](misuse-on-an-inline-union.kav) | misuse | negative | On an inline union |
| n/a | fails | | It can't fail while running |
| [recipes-log-line](recipes-log-line.kav) | recipes | positive | A status in a log line |
| n/a | stages | | It always gives a name and never fails, so no stage changes its result |
