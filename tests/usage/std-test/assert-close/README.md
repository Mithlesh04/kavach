# std.test.assert_close

`test.assert_close<T: Floating>(a: T, b: T, rel:, abs:, ulps:) ! NotClose` gives nothing when `a` and `b` are close, by the one rule of close floats, and otherwise fails with a `NotClose` naming both values, their difference and what was allowed ([spec 14.7](../../../../docs/spec/14-standard-library/07-test.md#close-floats)). It fails with an error, not a panic, so code outside tests can handle it; in a `test` block, `try` turns it into the test's failure. A tolerance below 0 or `NaN` breaks its contract: a panic. It needs `use std.test` and no capability.

The wording of `why` is fixed by the spec only for its one example, so these cases print their own words when it fails, never `why`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-check-a-total](basic-check-a-total.kav) | basic | positive | A sum of three prices is close to 0.6 |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | `a:`, `b:` and a tolerance by name: row `assert_close` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | A measured value with `rel`, `abs` or both |
| [types-float32.cases.toml](../types-float32.cases.toml) | types | positive, 1 row | `Float32` values, with `Float32`'s defaults: row `assert_close` |
| [nest-inside-a-match](nest-inside-a-match.kav) | nest | positive | Its result matched as `ok` or `err` inside `print` |
| n/a | chain | | It gives nothing but its error |
| [places-in-a-helper.cases.toml](../places-in-a-helper.cases.toml) | places | positive, 1 row | in a helper that fails with `NotClose`, caught in main: row `assert_close` |
| [mix-in-a-for-loop.cases.toml](../mix-in-a-for-loop.cases.toml) | mix | positive, 1 row | each pair checked in a `for` loop, counted: row `assert_close` |
| [mix-readings-with-optional-targets.cases.toml](../mix-readings-with-optional-targets.cases.toml) | mix | positive, 1 row | in a generic function bound to `Floating` with a `catch` fallback; a `for` loop matches each record's optional target with a guard: row `assert_close` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | Both zeros, two infinities, `Float32`, a tiny number and 0 |
| [misuse-error-not-handled](misuse-error-not-handled.kav) | misuse | negative | Its `NotClose` must be handled |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 3 rows | `NaN` and `NaN`, infinity and the largest float, the two infinities: `NotClose` |
| [conformance: assert-close-names-both-values](../../../conformance/14-standard-library/assert-close-names-both-values.kav) | fails | failure | What `why` says |
| [conformance: assert-close-fails-a-test](../../../conformance/14-standard-library/assert-close-fails-a-test.kav) | fails | failure | `try` in a `test` block fails the test |
| [recipes-test-a-unit-conversion](recipes-test-a-unit-conversion.kav) | recipes | positive | A `test` block checks a temperature conversion |
| [recipes-check-a-ledger-total](recipes-check-a-ledger-total.kav) | recipes | positive | a ledger total checked to the cent |
| [recipes-test-compound-interest](recipes-test-compound-interest.kav) | recipes | positive | compound interest checked in tests |
| [stages-not-close-in-generated-tests.cases.toml](../stages-not-close-in-generated-tests.cases.toml), row `std.test.assert_close` | stages | positive | in a function's generated tests `NotClose` is a declared error, not a failure |
