# int.is_odd

`x.is_odd()` says whether a whole number of a fixed size is not a multiple of 2, negative numbers too: `(-3).is_odd()` is `true`, where `x % 2 == 1` misses it ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md), [1.8](../../../../docs/spec/01-basics/08-operators.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-house-number](basic-house-number.kav) | basic | positive | 27 is odd |
| [conformance: number-even-odd-and-bit-counts](../../../conformance/14-standard-library/number-even-odd-and-bit-counts.kav) | basic | conformance | already a conformance test, linked, not copied |
| n/a | forms | | one form: the method |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | on a call's result |
| [types.cases.toml](types.cases.toml) | types | positive, 8 rows | each whole-number type of a fixed size |
| [nest-in-if](nest-in-if.kav) | nest | positive | as an `if`'s test, for -3 |
| n/a | chain | | it gives a `Bool`, which has no method that a chain would use here |
| [places-in-a-match-guard](places-in-a-match-guard.kav) | places | positive | the guard of a `match` arm |
| [mix-with-count](mix-with-count.kav) | mix | positive | the test of a list's `count` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | each type's ends, zero, negatives |
| [misuse-argument](misuse-argument.kav) | misuse | negative | an argument given |
| n/a | fails | | is_odd never fails |
| [recipes-collatz-steps](recipes-collatz-steps.kav) | recipes | positive | the Collatz steps from 6 |
| [recipes-card-number-check](recipes-card-number-check.kav) | recipes | positive | a card number's Luhn check |
| [recipes-delivery-route](recipes-delivery-route.kav) | recipes | positive | a delivery route up one side and back the other |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | the row `is-odd`: knowing the value while compiling changes nothing |
