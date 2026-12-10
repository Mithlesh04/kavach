# std.test.Gen.bool

`gen.bool() -> Bool` gives `true` or `false` ([spec 14.7](../../../../docs/spec/14-standard-library/07-test.md)). `kavach test` seeds `Gen`, so a run can be repeated (11.9). These cases are generated tests: a type implements `Sample` with the method under test, and a function taking that type has an `ensure` the generated values must meet. Each expects `kavach test` to pass, or, for a misuse, the compiler to refuse it. `Sample` and `Gen` need no `use`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-switch-label](basic-switch-label.kav) | basic | positive | A switch is on or off, and its label is one of two words |
| [conformance: test-gen-word-is-lowercase-letters](../../../conformance/14-standard-library/test-gen-word-is-lowercase-letters.kav) | basic | positive | `gen.bool()` in a record with other generated fields |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | It takes no arguments |
| n/a | types | | takes nothing and gives a `Bool`; it has no type parameter |
| [nest-inside-an-if](nest-inside-an-if.kav) | nest | positive | The condition of an `if` expression |
| n/a | chain | | It gives a `Bool`, which has no methods to chain (14.2) |
| [places-gen-in-a-lambda.cases.toml](../places-gen-in-a-lambda.cases.toml) | places | positive, 1 row | inside a lambda `map` runs, inside `sample`: row `bool` |
| [mix-gen-with-match.cases.toml](../mix-gen-with-match.cases.toml) | mix | positive, 1 row | a `match` on what it gives picks a field: row `bool` |
| [mix-gen-in-a-union-payload.cases.toml](../mix-gen-in-a-union-payload.cases.toml) | mix | positive, 1 row | fills a union variant's payload, chosen by an `if` on a row up to a module constant: row `bool` |
| [mix-gen-in-a-loop-with-break.cases.toml](../mix-gen-in-a-loop-with-break.cases.toml) | mix | positive, 1 row | fills a list in a `for` loop a draw may `break`: row `bool` |
| n/a | edges | | A `Bool` has only its two values, and both are in its range |
| [misuse-a-chance](misuse-a-chance.kav) | misuse | negative | It takes no chance or other argument |
| n/a | fails | | it takes no arguments and always gives a value: nothing can fail |
| [recipes-shipping-fee](recipes-shipping-fee.kav) | recipes | positive | Express or not, a shipping fee from 0 to 80 |
| [recipes-a-lamp-that-is-on-or-off](recipes-a-lamp-that-is-on-or-off.kav) | recipes | positive | a lamp's brightness only when lit |
| [recipes-tax-unless-exempt](recipes-tax-unless-exempt.kav) | recipes | positive | tax of 18% unless exempt |
| n/a | stages | | a `Gen` exists only while `kavach test` makes values (11.3); no other stage calls `sample` |
