# json.bigint

`j.bigint()` gives a whole `Number` of any size, or a `Text` holding one, as a `BigInt?`. See spec [2.12](../../../../docs/spec/02-types/12-json.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-big-id](basic-a-big-id.kav) | basic | positive | A whole number too big for `Int` |
| n/a | forms | | One form: a method call on a `Json` |
| n/a | layout | | No line break changes the call; the tool makes layout cases |
| n/a | inputs | | It takes no argument |
| n/a | types | | It gives a `BigInt?` only; a `Number` and a `Text` are in edges |
| [nest-in-arithmetic](nest-in-arithmetic.kav) | nest | positive | Inside `BigInt` arithmetic |
| [chain-from-big-as-text](chain-from-big-as-text.kav) | chain | positive | Reads back what `json.of(…, big_as_text: true)` wrote |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | In a lambda given to `map` |
| [mix-if-let-compare](mix-if-let-compare.kav) | mix | positive | With `if let` and a comparison |
| [mix-fail-and-catch-in-a-loop.cases.toml](mix-fail-and-catch-in-a-loop.cases.toml) | mix | positive, 4 rows | A function that `fail`s on `none`, caught in a `for` loop that `continue`s |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | Huge, small, text holding one, a fraction, a bool |
| [misuse-into-an-int](misuse-into-an-int.kav) | misuse | negative | A `BigInt` given where an `Int` goes |
| n/a | fails | | Reading a `Json` never fails (2.12): it gives `none` |
| [recipes-newest-id](recipes-newest-id.kav) | recipes | positive | Find the newest of post ids sent as text |
| [recipes-total-bytes-served](recipes-total-bytes-served.kav) | recipes | positive | Add up byte counters too big for Int |
| [recipes-order-ids-as-keys](recipes-order-ids-as-keys.kav) | recipes | positive | Big order ids used as dict keys |
| [stages-known-and-parsed](stages-known-and-parsed.kav) | stages | positive | The same result on a `Json` known while compiling and one parsed while running |

Covered by conformance, not repeated: [json-int-and-bigint-read-only-whole-numbers](../../../conformance/02-types/json-int-and-bigint-read-only-whole-numbers.kav), [json-huge-exponents-are-out-of-range](../../../conformance/02-types/json-huge-exponents-are-out-of-range.kav).
