# json.decimal

`j.decimal()` gives a `Number`, exactly, or a `Text` holding one, as a `Decimal?`. See spec [2.12](../../../../docs/spec/02-types/12-json.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-exact-sum](basic-exact-sum.kav) | basic | positive | Read exactly, so 0.1 + 0.2 is 0.3 |
| n/a | forms | | One form: a method call on a `Json` |
| n/a | layout | | No line break changes the call; the tool makes layout cases |
| n/a | inputs | | It takes no argument |
| n/a | types | | It gives a `Decimal?` only; a `Number` and a `Text` are in edges |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | Inside a template, read from text |
| [chain-sum-an-array](chain-sum-an-array.kav) | chain | positive | `list()` then `sum` with `decimal()` |
| [places-function-result](places-function-result.kav) | places | positive | A function's result, keeping its scale |
| [mix-if-expression](mix-if-expression.kav) | mix | positive | Compared with a limit in an `if` expression |
| [mix-fail-at-a-bad-price.cases.toml](mix-fail-at-a-bad-price.cases.toml) | mix | positive, 6 rows | Added over `enumerate`, a `fail` at the first bad price, the result matched |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | Scale kept, a whole number, text, past the exponent limit |
| [misuse-into-a-float](misuse-into-a-float.kav) | misuse | negative | A `Decimal` given where a `Float` goes |
| n/a | fails | | Reading a `Json` never fails (2.12): out of range gives `none` |
| [recipes-invoice-total](recipes-invoice-total.kav) | recipes | positive | An exact invoice total from JSON lines |
| [recipes-wallet-balance](recipes-wallet-balance.kav) | recipes | positive | A wallet balance from credits and debits |
| [recipes-cheapest-offer](recipes-cheapest-offer.kav) | recipes | positive | The cheapest of several shops' offers |
| [stages-known-and-parsed](stages-known-and-parsed.kav) | stages | positive | The same result on a `Json` known while compiling and one parsed while running |

Covered by conformance, not repeated: [json-keeps-decimal-places](../../../conformance/02-types/json-keeps-decimal-places.kav), [json-huge-exponents-are-out-of-range](../../../conformance/02-types/json-huge-exponents-are-out-of-range.kav).
