# std.time.parse_period

`time.parse_period(text)` gives the `Period` that ISO 8601 text writes (`P1Y2M3DT4H5.5S`): whole months (a year is 12), whole days, and a `Duration`. It also reads weeks (`W`, 7 days each) and a `-` before the `P`. Anything else, such as units out of order or twice, a fraction anywhere but the seconds, more than 12 digits, or a period past its limits, fails with `Invalid(text)`. `p.iso()` writes a period back. See [spec 14.4](../../../../docs/spec/14-standard-library/04-time.md#periods).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-month](basic-a-month.kav) | basic | positive | `P1M` and its three fields |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 6 rows | weeks, a `-` before the `P`, a sign on a part, parts of both signs |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | it takes one `String`, written or worked out alike |
| [types-the-three-fields](types-the-three-fields.kav) | types | positive | `months` and `days` are `Int`, `duration` a `Duration` |
| [nest-compared-with-a-period-made-in-code](nest-compared-with-a-period-made-in-code.kav) | nest | positive | `P2W` equals `Period(days: 14)` |
| [chain-added-to-a-date](chain-added-to-a-date.kav) | chain | positive | added to a `Date`, then `iso` |
| n/a | places | | the same as any call that can fail; the recipe calls it in `main` |
| [mix-a-zone-follows-its-calendar](mix-a-zone-follows-its-calendar.kav) | mix | positive | `P1D` and `PT24H` added in Berlin across the jump to summer time |
| [mix-a-fallback-period-added-to-a-date.cases.toml](mix-a-fallback-period-added-to-a-date.cases.toml) | mix | positive, 8 rows | a default period through `catch`, a guard on its months, added to a date in a template |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 9 rows | nothing, seconds into minutes and hours, fractions, days never months |
| [conformance: periods-read-and-write-iso-text](../../../conformance/14-standard-library/periods-read-and-write-iso-text.kav) | edges | conformance | the full form, weeks, signs, `PT0S` |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 13 rows | order, repeats, fractions, `T`s, signs, digits, limits |
| [conformance: periods-refuse-anything-else](../../../conformance/14-standard-library/periods-refuse-anything-else.kav) | fails | conformance | `P`, `PT`, lower case, a comma |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | the error left unhandled |
| [misuse-a-duration-for-the-text](misuse-a-duration-for-the-text.kav) | misuse | negative | a `Duration` where the text goes |
| [recipes-next-renewals-of-a-plan](recipes-next-renewals-of-a-plan.kav) | recipes | positive | three monthly renewals from the 31st |
| [recipes-trial-then-grace](recipes-trial-then-grace.kav) | recipes | positive | a trial, then a grace period, from settings text |
| [recipes-normalise-typed-periods](recipes-normalise-typed-periods.kav) | recipes | positive | typed periods written back in ISO form |
| [stages-a-duration-breaks-a-date-s-require](stages-a-duration-breaks-a-date-s-require.kav) | stages | failure | a period with hours added to a `Date`: a panic while running |
| [conformance: periods-are-iso-text-in-json](../../../conformance/14-standard-library/periods-are-iso-text-in-json.kav) | mix | conformance | a `Period` in JSON |
