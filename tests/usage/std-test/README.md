# std-test

Usage cases for `std.test` ([spec 14.7](../../../docs/spec/14-standard-library/07-test.md)): the one rule of close floats (`is_close`, `assert_close`, `assert_all_close`, with `use std.test`), and `Gen`, the random choices a type's `sample` method makes its generated values from (no `use`). How the files are written: [format.md](../format.md).

- The close-float cases are programs: they print what the spec fixes, never the wording of `NotClose.why`, which the spec gives only for its one example. Their recipes are `test` blocks, as tests use them, and expect `kavach test` to pass.
- The `Gen` cases are generated tests: they expect `kavach test` to pass (`// expect test pass`, `expect_test = "pass"` in a table), as the conformance tests of `Gen` do.
- `std.test` touches nothing outside the program, so no case has `Needs:`.

| Item | Folder | Cases | Missing |
|---|---|---|---|
| `std.test.is_close` | [is-close/](is-close/README.md) | 22 (17 positive, 2 negative, 3 failure) | - |
| `std.test.assert_close` | [assert-close/](assert-close/README.md) | 17 (13 positive, 1 negative, 3 failure) | - |
| `std.test.assert_all_close` | [assert-all-close/](assert-all-close/README.md) | 14 (10 positive, 1 negative, 3 failure) | - |
| `std.test.Gen.int` | [gen-int/](gen-int/README.md) | 12 (11 positive, 1 negative) | - |
| `std.test.Gen.bool` | [gen-bool/](gen-bool/README.md) | 8 (7 positive, 1 negative) | - |
| `std.test.Gen.pick` | [gen-pick/](gen-pick/README.md) | 11 (10 positive, 1 negative) | - |
| `std.test.Gen.word` | [gen-word/](gen-word/README.md) | 9 (8 positive, 1 negative) | - |
| `std.test.Sample` | [sample/](sample/README.md) | 16 (14 positive, 1 negative, 1 failure) | - |
| `stages`: `assert_close`, `assert_all_close` | [stages-not-close-in-generated-tests.cases.toml](stages-not-close-in-generated-tests.cases.toml) | 2 (2 positive) | - |
| `forms`: the close-float functions | [forms-named-arguments.cases.toml](forms-named-arguments.cases.toml) | 3 (3 positive) | - |
| `types`: the close-float functions | [types-float32.cases.toml](types-float32.cases.toml) | 3 (3 positive) | - |
| `places`: the close-float functions | [places-in-a-helper.cases.toml](places-in-a-helper.cases.toml) | 3 (3 positive) | - |
| `mix`: the close-float functions | [mix-in-a-for-loop.cases.toml](mix-in-a-for-loop.cases.toml) | 3 (3 positive) | - |
| `forms`: `Gen.int`, `Gen.pick` | [forms-gen-named-arguments.cases.toml](forms-gen-named-arguments.cases.toml) | 2 (2 positive) | - |
| `types`: `Gen.pick` | [types-gen-pick.cases.toml](types-gen-pick.cases.toml) | 4 (4 positive) | - |
| `places`: every `Gen` method | [places-gen-in-a-lambda.cases.toml](places-gen-in-a-lambda.cases.toml) | 4 (4 positive) | - |
| `mix`: every `Gen` method | [mix-gen-with-match.cases.toml](mix-gen-with-match.cases.toml) | 4 (4 positive) | - |
| `mix`: `assert_close`, `assert_all_close` | [mix-readings-with-optional-targets.cases.toml](mix-readings-with-optional-targets.cases.toml) | 2 (2 positive) | - |
| `mix`: every `Gen` method, in a union's payload | [mix-gen-in-a-union-payload.cases.toml](mix-gen-in-a-union-payload.cases.toml) | 4 (4 positive) | - |
| `mix`: every `Gen` method, in a loop with `break` | [mix-gen-in-a-loop-with-break.cases.toml](mix-gen-in-a-loop-with-break.cases.toml) | 4 (4 positive) | - |
