# std.time.now_ms

`time.now_ms() -> Int` gives the milliseconds since 1970-01-01 UTC: a moment. Reading the clock needs no capability. A `test` block reads the real clock unless it freezes it (`time.freeze`); an example's clock is frozen at 2026-01-01 00:00 UTC. These cases read it only on a frozen clock, so their results are fixed. Spec [14.4](../../../../docs/spec/14-standard-library/04-time.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-frozen-clock](basic-frozen-clock.kav) | basic | positive | the moment the clock was frozen at |
| n/a | forms, inputs | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | types | | it takes nothing and gives an `Int`; it has no type parameter |
| [nest-inside-utc](nest-inside-utc.kav) | nest | positive | inside `time.utc`, written out with `iso` |
| n/a | chain | | it gives an `Int`; what follows is `Int`'s own methods |
| [places-a-helper-reached-from-a-test](places-a-helper-reached-from-a-test.kav) | places | positive | a helper with no `uses`, called from a test |
| [mix-overdue-orders](mix-overdue-orders.kav) | mix | positive | a lambda in `filter`, a `for` loop with sleeps |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | 0, before 1970, 2100, one millisecond |
| [misuse-not-a-duration](misuse-not-a-duration.kav) | misuse | negative | kept as a `Duration` |
| n/a | fails | | it never fails, and needs no capability (14.4) |
| [recipes-session-expiry](recipes-session-expiry.kav) | recipes | positive | a session expires after 30 minutes |
| [recipes-three-requests-a-minute](recipes-three-requests-a-minute.kav) | recipes | positive | a rate limiter over the last minute |
| [recipes-a-cache-entry-goes-stale](recipes-a-cache-entry-goes-stale.kav) | recipes | positive | a cache entry fresh for five minutes |
| [stages-an-example-starts-at-2026](stages-an-example-starts-at-2026.kav) | stages | positive | an example's clock starts at 2026-01-01 |

More frozen-clock uses are in [freeze](../freeze/README.md).
