# std.test.Gen.int

`gen.int(from: Int, to: Int) -> Int` gives an `Int` from `from` to `to`, both included ([spec 14.7](../../../../docs/spec/14-standard-library/07-test.md)). `kavach test` seeds `Gen`, so a run can be repeated (11.9). These cases are generated tests: a type implements `Sample` with the method under test, and a function taking that type has an `ensure` the generated values must meet. Each expects `kavach test` to pass, or, for a misuse, the compiler to refuse it. `Sample` and `Gen` need no `use`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-seat-rows](basic-seat-rows.kav) | basic | positive | Seat rows from 1 to 30 always make a label of 5 or 6 characters |
| [inputs-bounds-from-constants](inputs-bounds-from-constants.kav) | inputs | positive | The bounds from module constants, one in an expression |
| [nest-sum-of-two-dice](nest-sum-of-two-dice.kav) | nest | positive | Two calls inside a sum |
| [chain-then-abs](chain-then-abs.kav) | chain | positive | `abs` on the number it gives |
| [edges-whole-int-range](edges-whole-int-range.kav) | edges | positive | From the smallest `Int` to the largest |
| [edges-only-negative](edges-only-negative.kav) | edges | positive | A range of negative numbers only |
| [misuse-float-bounds](misuse-float-bounds.kav) | misuse | negative | The bounds are whole numbers |
| [conformance: test-gen-int-stays-in-its-range](../../../conformance/14-standard-library/test-gen-int-stays-in-its-range.kav) | edges | positive | A range of one number, and one across 0 |
| [conformance: test-gen-int-from-above-to-fails](../../../conformance/14-standard-library/test-gen-int-from-above-to-fails.kav) | fails | failure | `from` above `to` fails the run |
| [recipes-order-line-totals](recipes-order-line-totals.kav) | recipes | positive | Order lines always total from 50 to 10000 |
| n/a | stages | | a `Gen` exists only while `kavach test` makes values (11.3); no other stage calls `sample` |
