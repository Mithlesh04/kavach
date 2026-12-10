# std.test.Gen.pick

`gen.pick(items: [T]) -> T` gives one of the items; the list must not be empty ([spec 14.7](../../../../docs/spec/14-standard-library/07-test.md)). `kavach test` seeds `Gen`, so a run can be repeated (11.9). These cases are generated tests: a type implements `Sample` with the method under test, and a function taking that type has an `ensure` the generated values must meet. Each expects `kavach test` to pass, or, for a misuse, the compiler to refuse it. `Sample` and `Gen` need no `use`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-cup-sizes](basic-cup-sizes.kav) | basic | positive | A cup size picked from three |
| [forms-gen-named-arguments.cases.toml](../forms-gen-named-arguments.cases.toml) | forms | positive, 1 row | its argument by name: row `pick` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-union-variants](inputs-union-variants.kav) | inputs | positive | Items that are a union's variants, from a module constant |
| [types-gen-pick.cases.toml](../types-gen-pick.cases.toml) | types | positive, 4 rows | lists of `Int`, `Float`, `Bool` and `[Int]` |
| [nest-inside-text](nest-inside-text.kav) | nest | positive | The pick inside a text expression |
| [chain-then-len](chain-then-len.kav) | chain | positive | `len` on the text it picks |
| [places-gen-in-a-lambda.cases.toml](../places-gen-in-a-lambda.cases.toml) | places | positive, 1 row | inside a lambda `map` runs, inside `sample`: row `pick` |
| [mix-gen-with-match.cases.toml](../mix-gen-with-match.cases.toml) | mix | positive, 1 row | a `match` on what it gives picks a field: row `pick` |
| [mix-gen-in-a-union-payload.cases.toml](../mix-gen-in-a-union-payload.cases.toml) | mix | positive, 1 row | fills a union variant's payload, chosen by an `if` on a row up to a module constant: row `pick` |
| [mix-gen-in-a-loop-with-break.cases.toml](../mix-gen-in-a-loop-with-break.cases.toml) | mix | positive, 1 row | fills a list in a `for` loop a draw may `break`: row `pick` |
| [edges-one-item](edges-one-item.kav) | edges | positive | From one item, that item every time |
| [misuse-text-not-a-list](misuse-text-not-a-list.kav) | misuse | negative | Text is not a list of items |
| [conformance: test-gen-pick-from-no-items-fails](../../../conformance/14-standard-library/test-gen-pick-from-no-items-fails.kav) | fails | failure | An empty list fails the run |
| [recipes-reply-time](recipes-reply-time.kav) | recipes | positive | A ticket's priority sets one of three reply times |
| [recipes-price-label-with-a-symbol](recipes-price-label-with-a-symbol.kav) | recipes | positive | a currency symbol and a label |
| [recipes-delivery-days-by-zone](recipes-delivery-days-by-zone.kav) | recipes | positive | delivery days by zone and weight |
| n/a | stages | | a `Gen` exists only while `kavach test` makes values (11.3); no other stage calls `sample` |
