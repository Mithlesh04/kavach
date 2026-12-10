# std.time.Zone.moment

`z.moment(dt) -> Int` gives the moment, in milliseconds since 1970-01-01 UTC, at which the clocks in the zone `z` show the `DateTime` `dt`. A time the clocks skip moves later by the length of the gap; a time they show twice is its earlier moment. `z.resolve(dt)` says which of the three it was. Spec [14.4](../../../../docs/spec/14-standard-library/04-time.md#time-zones).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-wall-clock-in-berlin](basic-a-wall-clock-in-berlin.kav) | basic | positive | a time on Berlin's clocks as a moment |
| [forms-named-argument](forms-named-argument.kav) | forms | positive | `dt:` by name |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | read from text, a variable, a call, made from parts, moved by a period |
| n/a | types | | it takes a `DateTime` and gives an `Int`; it has no type parameter |
| [nest-inside-utc](nest-inside-utc.kav) | nest | positive | passed straight to `time.utc` |
| n/a | chain | | it gives an `Int`; what follows is `Int`'s own methods, or another call it is passed to, in nest |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | in a lambda `map` runs, over the night the clocks jump |
| [mix-a-default-zone-for-a-missing-name](mix-a-default-zone-for-a-missing-name.kav) | mix | positive | an optional zone name, `??`, `catch` and a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | skipped and repeated times, a fixed offset, the moment 0, before 1970 |
| [misuse-a-date-without-a-time](misuse-a-date-without-a-time.kav) | misuse | negative | a `Date` where a `DateTime` goes |
| [misuse-text-for-the-datetime](misuse-text-for-the-datetime.kav) | misuse | negative | text where a `DateTime` goes |
| n/a | fails | | it never fails: a skipped or repeated time is resolved, not refused (14.4) |
| [recipes-a-meeting-for-two-offices](recipes-a-meeting-for-two-offices.kav) | recipes | positive | New York's 09:00 on Berlin's clocks |
| [recipes-opening-hours-stored-in-utc](recipes-opening-hours-stored-in-utc.kav) | recipes | positive | a shop's hours kept as moments |
| [recipes-a-night-shift-over-the-clock-change](recipes-a-night-shift-over-the-clock-change.kav) | recipes | positive | 8 hours on the wall clock, 9 worked |
| n/a | stages | | 14.4 finds the moment while running, from the zone database; no rule differs by stage |
