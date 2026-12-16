# std.time.today

`time.today() -> Date` gives today's date where the program runs, as the clocks in the machine's zone show it (`time.now().date` is the date in UTC). Reading the clock needs no capability. A `test` block reads the real clock unless it freezes it (`time.freeze`); an example's clock is frozen at 2026-01-01 00:00 UTC. These cases read it only on a frozen clock, so their results are fixed. Spec [14.4](../../../../docs/spec/14-standard-library/04-time.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-frozen-clock](basic-frozen-clock.kav) | basic | positive | the day the clock was frozen on |
| n/a | forms, inputs | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | types | | it takes nothing and gives a `Date`; it has no type parameter |
| [nest-as-an-argument](nest-as-an-argument.kav) | nest | positive | as the receiver of `days_until` |
| [chain-add-days-then-weekday](chain-add-days-then-weekday.kav) | chain | positive | `add_days`, then `weekday` |
| [places-an-example-and-a-test](places-an-example-and-a-test.kav) | places | positive | a helper's `example`, and a `test` |
| [mix-a-day-at-a-time.cases.toml](mix-a-day-at-a-time.cases.toml) | mix | positive, 3 rows | a `for` loop that sleeps a day each round, over a new year and a leap day |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | the moment 0, the ends of a day, before 1970, a leap day |
| [misuse-not-text](misuse-not-text.kav) | misuse | negative | kept as a `String` |
| n/a | fails | | it never fails, and needs no capability (14.4) |
| [recipes-days-left-in-a-trial](recipes-days-left-in-a-trial.kav) | recipes | positive | a trial banner counts down |
| [recipes-a-weekend-reply-note](recipes-a-weekend-reply-note.kav) | recipes | positive | a note chosen by today's weekday |
| [recipes-age-today](recipes-age-today.kav) | recipes | positive | an age from a birth date and today |
| [stages-an-example-starts-on-new-year](stages-an-example-starts-on-new-year.kav) | stages | positive | an example's day is 2026-01-01, a Thursday |
