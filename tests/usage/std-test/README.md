# std-test

Usage cases for `std.test` ([spec 14.7](../../../docs/spec/14-standard-library/07-test.md)): the one rule of close floats (`is_close`, `assert_close`, `assert_all_close`, with `use std.test`), and `Gen`, the random choices a type's `sample` method makes its generated values from (no `use`). How the files are written: [format.md](../format.md).

- The close-float cases are programs: they print what the spec fixes, never the wording of `NotClose.why`, which the spec gives only for its one example. Their recipes are `test` blocks, as tests use them, and expect `kavach test` to pass.
- The `Gen` cases are generated tests: they expect `kavach test` to pass (`// expect test pass`, `expect_test = "pass"` in a table), as the conformance tests of `Gen` do.
- `std.test` touches nothing outside the program, so no case has `Needs:`.

| Item | Folder | Cases | Missing |
|---|---|---|---|
| `std.test.is_close` | [is-close/](is-close/README.md) | 19 (14 positive, 2 negative, 3 failure) | - |
| `std.test.assert_close` | [assert-close/](assert-close/README.md) | 14 (10 positive, 1 negative, 3 failure) | - |
| `std.test.assert_all_close` | [assert-all-close/](assert-all-close/README.md) | 11 (7 positive, 1 negative, 3 failure) | - |
| `std.test.Gen.int` | [gen-int/](gen-int/README.md) | 8 (7 positive, 1 negative) | - |
| `std.test.Gen.bool` | [gen-bool/](gen-bool/README.md) | 4 (3 positive, 1 negative) | - |
| `std.test.Gen.pick` | [gen-pick/](gen-pick/README.md) | 7 (6 positive, 1 negative) | - |
| `std.test.Gen.word` | [gen-word/](gen-word/README.md) | 5 (4 positive, 1 negative) | - |
| `stages`: `assert_close`, `assert_all_close` | [stages-not-close-in-generated-tests.cases.toml](stages-not-close-in-generated-tests.cases.toml) | 2 (2 positive) | - |
