# union.from

`Union.from(value)` gives the enum variant that carries `value`, or `none`. It takes an `Int` for number values and a `String` for text values. See spec [2.6](../../../../docs/spec/02-types/06-unions.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-number-to-a-variant](basic-number-to-a-variant.kav) | basic | positive | A number read |
| n/a | forms | | There is one way to write it: `Type.from(value)` |
| n/a | layout | | Made by the tool from other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | A literal, arithmetic, a call, a value no variant has |
| [conformance: enum-variants-carry-text](../../../conformance/02-types/enum-variants-carry-text.kav) | types | conformance | Text values |
| [nest-in-a-list](nest-in-a-list.kav) | nest | positive | Inside a list literal |
| [chain-read-through](chain-read-through.kav) | chain | positive | `?.name()` after it |
| n/a | places | | A call; where calls may go is covered by `all` and `match` |
| n/a | mix | | Covered by the recipe, with `for` and `??` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | A name, other case, an empty text value |
| [misuse-text-for-a-number-enum](misuse-text-for-a-number-enum.kav) | misuse | negative | Text for a number-valued enum |
| n/a | fails | | It gives `none`, never fails |
| [recipes-reply-codes](recipes-reply-codes.kav) | recipes | positive | A server's status codes as variants |
| n/a | stages | | The same as [parse](../parse/README.md): a call is never a known value (1.8), so its result is worked out while running |
