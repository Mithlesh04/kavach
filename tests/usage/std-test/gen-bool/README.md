# std.test.Gen.bool

`gen.bool() -> Bool` gives `true` or `false` ([spec 14.7](../../../../docs/spec/14-standard-library/07-test.md)). `kavach test` seeds `Gen`, so a run can be repeated (11.9). These cases are generated tests: a type implements `Sample` with the method under test, and a function taking that type has an `ensure` the generated values must meet. Each expects `kavach test` to pass, or, for a misuse, the compiler to refuse it. `Sample` and `Gen` need no `use`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-switch-label](basic-switch-label.kav) | basic | positive | A switch is on or off, and its label is one of two words |
| n/a | inputs | | It takes no arguments |
| [nest-inside-an-if](nest-inside-an-if.kav) | nest | positive | The condition of an `if` expression |
| n/a | chain | | It gives a `Bool`, which has no methods to chain (14.2) |
| n/a | edges | | A `Bool` has only its two values, and both are in its range |
| [misuse-a-chance](misuse-a-chance.kav) | misuse | negative | It takes no chance or other argument |
| [conformance: test-gen-word-is-lowercase-letters](../../../conformance/14-standard-library/test-gen-word-is-lowercase-letters.kav) | basic | positive | `gen.bool()` in a record with other generated fields |
| [recipes-shipping-fee](recipes-shipping-fee.kav) | recipes | positive | Express or not, a shipping fee from 0 to 80 |
| n/a | stages | | a `Gen` exists only while `kavach test` makes values (11.3); no other stage calls `sample` |
