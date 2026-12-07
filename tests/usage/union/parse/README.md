# union.parse

`Union.parse(text)` gives the enum variant whose name is `text`, or `none`. It reads names, never values. See spec [2.6](../../../../docs/spec/02-types/06-unions.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-text-to-a-variant](basic-text-to-a-variant.kav) | basic | positive | A name read |
| n/a | forms | | There is one way to write it: `Type.parse(text)` |
| n/a | layout | | Made by the tool from other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | A literal, part of a line, joined text, a call, text that is no name |
| [conformance: enum-helpers-need-an-enum](../../../conformance/02-types/enum-helpers-need-an-enum.kav) | types | conformance | Refused on a union with fields |
| [nest-in-a-list](nest-in-a-list.kav) | nest | positive | Inside a list literal |
| [chain-read-through](chain-read-through.kav) | chain | positive | `?.name()` and `??` after it |
| n/a | places | | A call; where calls may go is covered by `all` and `match` |
| n/a | mix | | Covered by the recipe, with `for`, `split` and `if let` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | A value, other case, spaces, empty text |
| [conformance: enums-list-name-and-parse](../../../conformance/02-types/enums-list-name-and-parse.kav) | edges | conformance | A name no variant has gives `none` |
| [misuse-number-given](misuse-number-given.kav) | misuse | negative | A number given |
| n/a | fails | | It gives `none`, never fails |
| [recipes-read-statuses](recipes-read-statuses.kav) | recipes | positive | Statuses read from the lines of an export |
| [stages-written-text-is-worked-out-while-running](stages-written-text-is-worked-out-while-running.kav) | stages | warning, failure | `.unwrap()` of a parse of written text panics while running, not refused |
