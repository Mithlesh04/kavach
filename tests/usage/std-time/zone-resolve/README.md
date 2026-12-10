# std.time.Zone.resolve

`z.resolve(dt) -> Local` says which moments the clocks in `z` show the `DateTime` `dt` at: `Exact(ms)`, `Skipped(earlier, later)` when the clocks jump past it, or `Repeated(earlier, later)` when they show it twice. `z.moment(dt)` gives `later` for a skipped time and `earlier` for a repeated one. In 2026, New York's clocks jump from 02:00 to 03:00 on 8 March and go back from 02:00 to 01:00 on 1 November. Spec [14.4](../../../../docs/spec/14-standard-library/04-time.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-time-that-happens-once](basic-a-time-that-happens-once.kav) | basic | positive | `Exact` in Asia/Kolkata |
| [forms-named-argument](forms-named-argument.kav) | forms | positive | `dt:` by name |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-a-datetime-made-from-parts](inputs-a-datetime-made-from-parts.kav) | inputs | positive | a `DateTime` made from parts |
| n/a | types | | it takes a `DateTime` and gives a `Local`; it has no type parameter |
| [nest-inside-a-match-expression](nest-inside-a-match-expression.kav) | nest | positive | a repeated time's two moments, an hour apart |
| n/a | chain | | it gives a `Local`, a union with no methods; it goes on through `match`, in nest |
| [places-in-a-for-loop](places-in-a-for-loop.kav) | places | positive | each time around a jump, in a `for` loop |
| [mix-skipped-agrees-with-moment](mix-skipped-agrees-with-moment.kav) | mix | positive | `Skipped`'s `later` is what `moment` gives |
| [mix-earlier-or-later-by-a-default-argument.cases.toml](mix-earlier-or-later-by-a-default-argument.cases.toml) | mix | positive, 7 rows | a default named argument and a guard choose the earlier or later moment |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | around the jump and the repeat, a fixed offset, UTC |
| [misuse-not-a-moment](misuse-not-a-moment.kav) | misuse | negative | a `Local` kept as an `Int` |
| n/a | fails | | it never fails: every `DateTime` resolves to one of the three (14.4) |
| [recipes-the-later-run-of-a-repeated-time](recipes-the-later-run-of-a-repeated-time.kav) | recipes | positive | a nightly job runs at the later 01:30 |
| [recipes-jobs-on-the-night-clocks-jump](recipes-jobs-on-the-night-clocks-jump.kav) | recipes | positive | a skipped time moved later, in Berlin |
| [recipes-alarms-that-ring-twice](recipes-alarms-that-ring-twice.kav) | recipes | positive | repeated times found, in New York |
| n/a | stages | | 14.4 resolves while running, from the zone database; no rule differs by stage |
