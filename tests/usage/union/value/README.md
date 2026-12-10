# union.value

`v.value()` gives the value an enum variant carries: an `Int` for number values, a `String` for text values. See spec [2.6](../../../../docs/spec/02-types/06-unions.md). The ways to write a value are in [../literals.cases.toml](../literals.cases.toml).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-number-value](basic-number-value.kav) | basic | positive | A number value |
| n/a | forms | | There is one way to write it: `v.value()` |
| n/a | layout | | Made by the tool from other cases |
| n/a | inputs | | It takes no argument |
| [conformance: enum-variants-carry-text](../../../conformance/02-types/enum-variants-carry-text.kav) | types | conformance | A text value |
| [conformance: enum-variants-have-numbers](../../../conformance/02-types/enum-variants-have-numbers.kav) | types | conformance | A number value, a negative one too |
| [nest-in-arithmetic](nest-in-arithmetic.kav) | nest | positive | In arithmetic |
| [chain-text-value](chain-text-value.kav) | chain | positive | Then a text method |
| n/a | places | | A method call; where calls may go is covered by `all` and `match` |
| [mix-sum-in-a-record-method](mix-sum-in-a-record-method.kav) | mix | positive | In `sum`'s lambda, in a record's method |
| [mix-tasks-add-their-values](mix-tasks-add-their-values.kav) | mix | positive | In spawned tasks, their results added after `wait()` |
| [mix-dict-keyed-by-the-value](mix-dict-keyed-by-the-value.kav) | mix | positive | The key of a dict filled from `all()`, read with `if let` |
| [mix-example-and-require](mix-example-and-require.kav) | mix | positive | In a function with `require` and `example` lines |
| [edges-empty-text-value](edges-empty-text-value.kav) | edges | positive | Empty text |
| [conformance: variant-text-is-any-text](../../../conformance/02-types/variant-text-is-any-text.kav) | edges | conformance | Spaces, any script, a quote |
| [misuse-number-as-text](misuse-number-as-text.kav) | misuse | negative | An `Int` value where a `String` goes |
| [conformance: enum-numbers-are-all-or-none](../../../conformance/02-types/enum-numbers-are-all-or-none.kav) | misuse | conformance | Every variant has a value, or none does |
| [conformance: enum-numbers-are-unique](../../../conformance/02-types/enum-numbers-are-unique.kav) | misuse | conformance | No two variants share a value |
| [conformance: enum-values-are-all-numbers-or-all-text](../../../conformance/02-types/enum-values-are-all-numbers-or-all-text.kav) | misuse | conformance | One kind of value per type |
| n/a | fails | | It can't fail while running |
| [recipes-request-line](recipes-request-line.kav) | recipes | positive | An HTTP request line from a method |
| [recipes-http-status-lines](recipes-http-status-lines.kav) | recipes | positive | Status lines and a count of errors |
| [recipes-country-codes-in-csv](recipes-country-codes-in-csv.kav) | recipes | positive | Customers written as CSV with country codes |
| n/a | stages | | It always gives a value and never fails, so no stage changes its result |
