# kavach-toml/test

`[test]`: how many cases `kavach test` generates, with `--deep` too, and the time budget of each call ([11.9](../../../../docs/spec/11-testing/09-running-tests.md)). The cases run with `kavach test` (`expect test pass`).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-keys](basic-keys.kav) | basic | positive | `cases`, `deep_cases` and `time_budget` together |
| [forms-time-budget](forms-time-budget.kav) | forms | positive | a time budget in minutes |
| [forms-time-budget-seconds](forms-time-budget-seconds.kav) | forms | positive | a time budget in seconds |
| [mix-run-keeps-test-settings-out.cases.toml](mix-run-keeps-test-settings-out.cases.toml) | mix | positive, 3 rows | `kavach run` under each key |
| [misuse-unknown-key.cases.toml](misuse-unknown-key.cases.toml) | misuse | negative, 4 rows | keys `[test]` doesn't have |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 7 rows | small and large counts, and a budget in ms, s and m |
| [types-time-budget-not-a-time.cases.toml](types-time-budget-not-a-time.cases.toml) | types | negative, 6 rows | a `time_budget` that is a number, a boolean, a list, or text that isn't a time |
| [places.cases.toml](places.cases.toml) | places | positive, 3 rows | `[test]` in a workspace root, a member, or both |
| [fails-test-runs-forever](fails-test-runs-forever.kav) | fails | failure | a test that never ends is stopped, and `kavach test` fails |
| [recipes-shop-ci-budget](recipes-shop-ci-budget.kav) | recipes | positive | a shop's counts and budget for its contracts and test |
| [recipes-fast-local-checks](recipes-fast-local-checks.kav) | recipes | positive | fewer cases and a half-second budget |
| [recipes-a-nightly-deep-run](recipes-a-nightly-deep-run.kav) | recipes | positive | many deep cases and two seconds a call |
| n/a | nest | | `[test]` has no sub-section (10.11) |
| n/a | chain | | a setting gives no value that feeds a next call |
| n/a | layout | | TOML's own layout (spaces, comments, blank lines) is read by the TOML reader; the tool's layout variants rewrite Kavach code only |
| n/a | edges | | a test stopped past sixty times `time_budget`: the work a budget buys isn't given in numbers |
| n/a | stages | | the settings change only `kavach test`; [mix-run-keeps-test-settings-out](mix-run-keeps-test-settings-out.cases.toml) shows `run` ignores them |
