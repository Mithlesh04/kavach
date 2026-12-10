# int.is_even

`x.is_even()` says whether a whole number of a fixed size is a multiple of 2: `0.is_even()` is `true` ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)). It gives a `Bool`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-seats](basic-seats.kav) | basic | positive | 14 is even |
| [conformance: number-even-odd-and-bit-counts](../../../conformance/14-standard-library/number-even-odd-and-bit-counts.kav) | basic | conformance | already a conformance test, linked, not copied |
| n/a | forms | | one form: the method |
| n/a | layout | | made by the tool from the other cases |
| [inputs-expression](inputs-expression.kav) | inputs | positive | on a sum in parentheses |
| [types.cases.toml](types.cases.toml) | types | positive, 8 rows | each whole-number type of a fixed size |
| [nest-in-filter](nest-in-filter.kav) | nest | positive | inside `filter`'s lambda |
| n/a | chain | | it gives a `Bool`, which has no method that a chain would use here |
| [places-in-a-contract](places-in-a-contract.kav) | places | positive | the test of a `require` |
| [mix-with-if](mix-with-if.kav) | mix | positive | an `if` on it in a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | each type's ends, zero, -1, -2 |
| [misuse-float](misuse-float.kav) | misuse | negative | is_even on a `Float` |
| n/a | fails | | is_even never fails |
| [recipes-striped-rows](recipes-striped-rows.kav) | recipes | positive | light and dark rows in turn |
| [recipes-isbn-check-digit](recipes-isbn-check-digit.kav) | recipes | positive | an ISBN-13 check digit |
| [recipes-pick-teams](recipes-pick-teams.kav) | recipes | positive | players dealt into two teams |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | the row `is-even`: knowing the value while compiling changes nothing |
