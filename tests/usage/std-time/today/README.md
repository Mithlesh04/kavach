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
| [mix-here-in-utc-and-in-tokyo](mix-here-in-utc-and-in-tokyo.kav) | mix | positive | the date here, in UTC and in Tokyo at one moment |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | the moment 0, the ends of a day, before 1970, a leap day |
| [edges-a-day-begins-in-each-zone.cases.toml](edges-a-day-begins-in-each-zone.cases.toml) | edges | positive, 8 rows | a day's first and last millisecond with the machine in another zone, the date in UTC beside it |
| [edges-a-day-of-25-hours](edges-a-day-of-25-hours.kav) | edges | positive | the day Berlin leaves summer time |
| [edges-at-most-a-day-from-utc](edges-at-most-a-day-from-utc.kav) | edges | positive | in a program, with `TZ` 14 hours ahead |
| [conformance: time-today-is-the-local-date](../../../conformance/14-standard-library/time-today-is-the-local-date.kav) | edges | conformance | the local date, with daylight saving time, a fixed offset and a task |
| [misuse-not-text](misuse-not-text.kav) | misuse | negative | kept as a `String` |
| [misuse-a-zone-given](misuse-a-zone-given.kav) | misuse | negative | a zone given as an argument |
| n/a | fails | | it never fails, and needs no capability (14.4) |
| [recipes-days-left-in-a-trial](recipes-days-left-in-a-trial.kav) | recipes | positive | a trial banner counts down |
| [recipes-a-weekend-reply-note](recipes-a-weekend-reply-note.kav) | recipes | positive | a note chosen by today's weekday |
| [recipes-age-today](recipes-age-today.kav) | recipes | positive | an age from a birth date and today |
| [recipes-a-log-file-for-each-local-day](recipes-a-log-file-for-each-local-day.kav) | recipes | positive | a log file named by the local day |
| [stages-an-example-starts-on-new-year](stages-an-example-starts-on-new-year.kav) | stages | positive | an example's day is 2026-01-01, a Thursday |
| [stages-the-date-in-the-machine-s-zone](stages-the-date-in-the-machine-s-zone.kav) | stages | positive | the zone `TZ` names when run, `UTC` in a test |
