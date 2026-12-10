# std.test.assert_all_close

`test.assert_all_close<T: Floating>(a: [T], b: [T], rel:, abs:, ulps:) ! NotClose` gives nothing when the lists are as long and each item of `a` is close to `b`'s in the same place; otherwise it fails with a `NotClose` naming the lengths, or how many items aren't close and the first of them ([spec 14.7](../../../../docs/spec/14-standard-library/07-test.md#close-floats)). A tolerance below 0 or `NaN` breaks its contract: a panic. It needs `use std.test` and no capability.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-check-two-results](basic-check-two-results.kav) | basic | positive | Two computed results are close to the ones wanted |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | `a:`, `b:` and a tolerance by name: row `assert_all_close` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-mapped-list-with-rel](inputs-mapped-list-with-rel.kav) | inputs | positive | A list made by `map`, held in a variable, with a `rel` |
| [types-float32.cases.toml](../types-float32.cases.toml) | types | positive, 1 row | `Float32` values, with `Float32`'s defaults: row `assert_all_close` |
| [nest-inside-a-match](nest-inside-a-match.kav) | nest | positive | Its result matched as `ok` or `err` inside `print` |
| n/a | chain | | It gives nothing but its error |
| [places-in-a-helper.cases.toml](../places-in-a-helper.cases.toml) | places | positive, 1 row | in a helper that fails with `NotClose`, caught in main: row `assert_all_close` |
| [mix-in-a-for-loop.cases.toml](../mix-in-a-for-loop.cases.toml) | mix | positive, 1 row | each pair checked in a `for` loop, counted: row `assert_all_close` |
| [mix-readings-with-optional-targets.cases.toml](../mix-readings-with-optional-targets.cases.toml) | mix | positive, 1 row | in a generic function bound to `Floating` with a `catch` fallback; a `for` loop matches each record's optional target with a guard: row `assert_all_close` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | Two empty lists, one item each, `Float32` lists |
| [misuse-whole-numbers](misuse-whole-numbers.kav) | misuse | negative | Lists of whole numbers are not lists of floats |
| [fails-nan-item](fails-nan-item.kav) | fails | failure | A `NaN` item is close to nothing, not even `NaN` |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 2 rows | A negative `abs` or `ulps`, worked out while running: a panic |
| [conformance: assert-all-close-names-the-first](../../../conformance/14-standard-library/assert-all-close-names-the-first.kav) | fails | failure | Lists of other lengths, and the first item not close |
| [recipes-test-prices-with-tax](recipes-test-prices-with-tax.kav) | recipes | positive | A `test` block checks prices with tax added |
| [recipes-test-normalised-weights](recipes-test-normalised-weights.kav) | recipes | positive | normalised weights checked in a test |
| [recipes-compare-two-runs](recipes-compare-two-runs.kav) | recipes | positive | two runs compared item by item |
| [stages-not-close-in-generated-tests.cases.toml](../stages-not-close-in-generated-tests.cases.toml), row `std.test.assert_all_close` | stages | positive | in a function's generated tests `NotClose` is a declared error, not a failure |
