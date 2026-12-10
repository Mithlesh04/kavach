# std.test.is_close

`test.is_close<T: Floating>(a: T, b: T, rel:, abs:, ulps:) -> Bool` says whether `a` and `b` are close, by the one rule of close floats ([spec 14.7](../../../../docs/spec/14-standard-library/07-test.md#close-floats)): equal, or `|a - b| <= max(abs, rel * max(|a|, |b|))`, or at most `ulps` steps apart when `ulps` is above 0. `NaN` is close to nothing; an infinity only to itself. The defaults are `near`'s: `rel` `1e-9` and `abs` `1e-12` for `Float`, `1e-5` and `1e-6` for `Float32`, `ulps` `0` (off). A tolerance below 0 or `NaN` breaks its contract: a panic. It needs `use std.test` and no capability.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-tenth-plus-two-tenths](basic-a-tenth-plus-two-tenths.kav) | basic | positive | `0.1 + 0.2` is close to `0.3` |
| [conformance: close-floats-default-to-near](../../../conformance/14-standard-library/close-floats-default-to-near.kav) | basic | positive | The defaults for `Float` and `Float32` |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | `a:`, `b:` and a tolerance by name: row `is_close` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | Variables, with no tolerance, exact, one step, a tiny share, a wide gap |
| [conformance: close-floats-take-rel-and-abs](../../../conformance/14-standard-library/close-floats-take-rel-and-abs.kav) | inputs | positive | `rel` and `abs` |
| [conformance: close-floats-count-steps](../../../conformance/14-standard-library/close-floats-count-steps.kav) | inputs | positive | `ulps`, and both zeros as one place |
| [types-float32.cases.toml](../types-float32.cases.toml) | types | positive, 1 row | `Float32` values, with `Float32`'s defaults: row `is_close` |
| [nest-inside-a-filter](nest-inside-a-filter.kav) | nest | positive | Inside the lambda of `filter` |
| n/a | chain | | It gives a `Bool`, which has no methods to chain (14.2) |
| [places-in-a-helper.cases.toml](../places-in-a-helper.cases.toml) | places | positive, 1 row | in a helper that fails with `NotClose`, caught in main: row `is_close` |
| [mix-in-a-for-loop.cases.toml](../mix-in-a-for-loop.cases.toml) | mix | positive, 1 row | each pair checked in a `for` loop, counted: row `is_close` |
| [mix-a-dict-filtered-by-a-closure](mix-a-dict-filtered-by-a-closure.kav) | mix | positive | a lambda closing over each tolerance of a `for` loop filters a dict's keys |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | Both zeros, the smallest float, the largest, huge numbers, opposite signs, `Float32` zeros |
| [conformance: close-floats-nan-is-close-to-nothing](../../../conformance/14-standard-library/close-floats-nan-is-close-to-nothing.kav) | edges | positive | `NaN` |
| [conformance: close-floats-infinity-only-itself](../../../conformance/14-standard-library/close-floats-infinity-only-itself.kav) | edges | positive | Infinities |
| [misuse-whole-numbers](misuse-whole-numbers.kav) | misuse | negative | Whole numbers are not `Floating` |
| [misuse-float-and-float32](misuse-float-and-float32.kav) | misuse | negative | Both values must be of one type |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 3 rows | A negative `abs`, a negative `ulps`, a `NaN` `rel`, each worked out while running: a panic |
| [conformance: close-floats-negative-tolerance-panics](../../../conformance/14-standard-library/close-floats-negative-tolerance-panics.kav) | fails | failure | A negative `rel` |
| [recipes-check-an-average](recipes-check-an-average.kav) | recipes | positive | An average of readings is close to the one worked out by hand |
| [recipes-readings-near-a-target](recipes-readings-near-a-target.kav) | recipes | positive | readings within one percent of a target |
| [recipes-newton-square-root](recipes-newton-square-root.kav) | recipes | positive | a square root improved until close |
| [stages-negative-ulps-written-out](stages-negative-ulps-written-out.kav) | stages | negative | `ulps: -1` written out always breaks `require ulps >= 0`: a compile error (7.7) |
| [stages-negative-rel-written-out](stages-negative-rel-written-out.kav) | stages | negative | A negative `rel` written out is a compile error |
