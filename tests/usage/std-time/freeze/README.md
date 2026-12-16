# std.time.freeze

`time.freeze(ms: Int)`, only directly in a `test` block: from then on in the test, `now_ms` gives `ms` and `sleep`, each round of `every` and the wait of `after` move the clock on at once. The monotonic clock counts only what the test slept. Spec [14.4](../../../../docs/spec/14-standard-library/04-time.md#the-clock-in-tests).

These cases are `test` blocks and examples, run with `kavach test` (`expect test pass`); `Needs: clock` says they use the frozen clock, never the real one.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-freeze-reads-back](basic-freeze-reads-back.kav) | basic | positive | `now_ms` and `now` read the frozen moment |
| n/a | forms | | one way to write it: a function of the module with one argument |
| [forms-with-a-zone](forms-with-a-zone.kav) | forms | positive | `zone:`, the machine's zone |
| n/a | layout | | made by the tool from other cases |
| [inputs-an-expression](inputs-an-expression.kav) | inputs | positive | an expression |
| n/a | types | | it takes an `Int` and gives nothing |
| [nest-weekday-of-today](nest-weekday-of-today.kav) | nest | positive | `today().weekday()` inside `assert` |
| [chain-sleep-moves-the-clock](chain-sleep-moves-the-clock.kav) | chain | positive | `sleep`, `now`, `today`, `add_days` |
| [conformance: freeze-is-only-for-tests](../../../conformance/14-standard-library/freeze-is-only-for-tests.kav) | places | conformance | only directly in a `test` block: anywhere else is a compile error |
| [mix-a-function-under-test-reads-today](mix-a-function-under-test-reads-today.kav) | mix | positive | a function under test reads `today` |
| [mix-every-moves-the-clock](mix-every-moves-the-clock.kav) | mix | positive | each round of `every` moves the frozen clock on |
| [mix-after-moves-the-clock](mix-after-moves-the-clock.kav) | mix | positive | the wait of `after` moves the frozen clock on |
| [mix-two-freezes-and-a-default-argument.cases.toml](mix-two-freezes-and-a-default-argument.cases.toml) | mix | positive, 4 rows | frozen twice in a test, a function with a `require` and a default argument reads `today` |
| [edges-the-moment-zero-and-before](edges-the-moment-zero-and-before.kav) | edges | positive | the moment 0 and -1 |
| [misuse-a-duration-for-a-moment](misuse-a-duration-for-a-moment.kav) | misuse | negative | a `Duration` is refused |
| [misuse-a-zone-s-name-as-text](misuse-a-zone-s-name-as-text.kav) | misuse | negative | a zone's name given as text |
| n/a | fails | | the spec names no failure: any `Int` is a moment |
| [recipes-a-trial-that-ends](recipes-a-trial-that-ends.kav) | recipes | positive | a 30-day trial, checked at once |
| [recipes-a-timesheet-with-a-lunch-break](recipes-a-timesheet-with-a-lunch-break.kav) | recipes | positive | minutes worked around a lunch break |
| [recipes-a-token-that-expires](recipes-a-token-that-expires.kav) | recipes | positive | a token's 15 minutes, and the clock set back |
| [recipes-opening-hours-on-local-clocks](recipes-opening-hours-on-local-clocks.kav) | recipes | positive | one moment in two cities |
| [stages-an-example-sees-a-frozen-clock](stages-an-example-sees-a-frozen-clock.kav) | stages | positive | under `kavach test`, an example's clock starts frozen at 2026-01-01 |

A second freeze and the monotonic clock: conformance [tests-freeze-the-clock](../../../conformance/14-standard-library/tests-freeze-the-clock.kav).
