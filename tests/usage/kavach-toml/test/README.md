# kavach-toml/test

`[test]`: how many cases `kavach test` generates, with `--deep` too, the time budget of each call ([11.9](../../../../docs/spec/11-testing.md#119-running-tests)), and whether `ask` in a test block calls the real model ([11.8](../../../../docs/spec/11-testing.md#118-hand-written-tests)). The cases run with `kavach test` (`expect test pass`).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-keys](basic-keys.kav) | basic | positive | `cases`, `deep_cases` and `time_budget` together |
| [basic-real-ai-false](basic-real-ai-false.kav) | basic | positive | `real_ai = false`: `ask` in a test block gets generated answers |
| [forms-time-budget](forms-time-budget.kav) | forms | positive | a time budget in minutes |
| [forms-time-budget-seconds](forms-time-budget-seconds.kav) | forms | positive | a time budget in seconds |
| [mix-run-keeps-test-settings-out.cases.toml](mix-run-keeps-test-settings-out.cases.toml) | mix | positive, 3 rows | `kavach run` under each key |
| [misuse-unknown-key.cases.toml](misuse-unknown-key.cases.toml) | misuse | negative, 4 rows | keys `[test]` doesn't have |
| n/a | basic | | `real_ai = true`: it calls a real model, which needs the network and a key |
| n/a | edges | | a test stopped past sixty times `time_budget`: the work a budget buys isn't given in numbers |
| n/a | stages | | the settings change only `kavach test`; [mix-run-keeps-test-settings-out](mix-run-keeps-test-settings-out.cases.toml) shows `run` ignores them |
