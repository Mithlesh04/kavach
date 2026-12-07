# std.test.assert_close

`test.assert_close<T: Floating>(a: T, b: T, rel:, abs:, ulps:) ! NotClose` gives nothing when `a` and `b` are close, by the one rule of close floats, and otherwise fails with a `NotClose` naming both values, their difference and what was allowed ([spec 14.7](../../../../docs/spec/14-standard-library/07-test.md#close-floats)). It fails with an error, not a panic, so code outside tests can handle it; in a `test` block, `try` turns it into the test's failure. A tolerance below 0 or `NaN` breaks its contract: a panic. It needs `use std.test` and no capability.

The wording of `why` is fixed by the spec only for its one example, so these cases print their own words when it fails, never `why`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-check-a-total](basic-check-a-total.kav) | basic | positive | A sum of three prices is close to 0.6 |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | A measured value with `rel`, `abs` or both |
| [nest-inside-a-match](nest-inside-a-match.kav) | nest | positive | Its result matched as `ok` or `err` inside `print` |
| n/a | chain | | It gives nothing but its error |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | Both zeros, two infinities, `Float32`, a tiny number and 0 |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 3 rows | `NaN` and `NaN`, infinity and the largest float, the two infinities: `NotClose` |
| [misuse-error-not-handled](misuse-error-not-handled.kav) | misuse | negative | Its `NotClose` must be handled |
| [conformance: assert-close-names-both-values](../../../conformance/14-standard-library/assert-close-names-both-values.kav) | fails | failure | What `why` says |
| [conformance: assert-close-fails-a-test](../../../conformance/14-standard-library/assert-close-fails-a-test.kav) | fails | failure | `try` in a `test` block fails the test |
| [recipes-test-a-unit-conversion](recipes-test-a-unit-conversion.kav) | recipes | positive | A `test` block checks a temperature conversion |
| [stages-not-close-in-generated-tests.cases.toml](../stages-not-close-in-generated-tests.cases.toml), row `std.test.assert_close` | stages | positive | in a function's generated tests `NotClose` is a declared error, not a failure |
