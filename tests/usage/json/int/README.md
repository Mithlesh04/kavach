# json.int

`j.int()` gives a `Number` written without a fraction or exponent that fits `Int`, as an `Int?`; any other value gives `none`. See spec [2.12](../../../../docs/spec/02-types/12-json.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-a-field](basic-read-a-field.kav) | basic | positive | A whole number a Json `Number` holds |
| n/a | forms | | One form: a method call on a `Json` |
| n/a | layout | | No line break changes the call; the tool makes layout cases |
| n/a | inputs | | It takes no argument |
| n/a | types | | It gives an `Int?` only; `bigint()` reads bigger numbers |
| [nest-in-arithmetic](nest-in-arithmetic.kav) | nest | positive | Inside `+`, each with a default |
| [chain-sum-an-array](chain-sum-an-array.kav) | chain | positive | `list()` then `sum` with `int()` |
| [places-in-a-require](places-in-a-require.kav) | places | positive | In a `require` clause |
| [mix-match-a-range](mix-match-a-range.kav) | mix | positive | Matched against ranges |
| [mix-generic-total-in-a-for-loop.cases.toml](mix-generic-total-in-a-for-loop.cases.toml) | mix | positive, 5 rows | Kept with `if let` in a `for` loop, added by a generic function with a `Number` bound |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | The largest `Int`, `7.0`, text, null |
| [misuse-optional-as-int](misuse-optional-as-int.kav) | misuse | negative | An `Int?` given where an `Int` goes |
| n/a | fails | | Reading a `Json` never fails (2.12): a number that doesn't fit gives `none` |
| [recipes-count-items](recipes-count-items.kav) | recipes | positive | Add up the quantities of an order's lines |
| [recipes-page-count](recipes-page-count.kav) | recipes | positive | How many pages a result needs |
| [recipes-reorder-alerts](recipes-reorder-alerts.kav) | recipes | positive | Products to reorder, and quantities that aren't numbers |
| [stages-known-and-parsed](stages-known-and-parsed.kav) | stages | positive | The same result on a `Json` known while compiling and one parsed while running |

Covered by conformance, not repeated: [json-int-and-bigint-read-only-whole-numbers](../../../conformance/02-types/json-int-and-bigint-read-only-whole-numbers.kav).
