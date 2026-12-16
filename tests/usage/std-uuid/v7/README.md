# std.uuid.v7

`uuid.v7() -> Uuid uses Random`: a UUID ordered by time, version 7. Its first 48 bits are the milliseconds since 1970-01-01 UTC (`time.now_ms()`), then 74 random bits. Reading the clock needs no capability. Spec [14.36](../../../../docs/spec/14-standard-library/36-uuid.md).

Its random bits are never printed. On a clock frozen with `time.freeze` (14.4), its first 48 bits are fixed, so those cases check its text's start in a `test` block.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-version-seven](basic-version-seven.kav) | basic | positive | its version is 7 |
| n/a | forms | | one way to write it: `uuid.v7()`, with no arguments |
| n/a | layout | | made by the tool from other cases |
| n/a | inputs | | it takes nothing: the time comes from the clock |
| [types-an-optional-parent](types-an-optional-parent.kav) | types | positive | a `uuid.Uuid?` |
| [nest-the-version-digit](nest-the-version-digit.kav) | nest | positive | its text's version digit |
| [chain-first-group-on-a-frozen-clock](chain-first-group-on-a-frozen-clock.kav) | chain | positive | `display`, `split`, on a frozen clock |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | inside `map`'s lambda |
| [mix-a-clock-set-back-sorts-first](mix-a-clock-set-back-sorts-first.kav) | mix | positive | the clock set back: the newer id sorts first |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | 0, 1, 1000 ms, 2026-01-01, the largest 48 bits |
| [misuse-a-time-argument](misuse-a-time-argument.kav) | misuse | negative | the time passed in |
| n/a | fails | | the spec names no failure |
| [fails-a-clock-it-cant-hold.cases.toml](fails-a-clock-it-cant-hold.cases.toml) | fails | failure, 2 rows | a clock before 1970 or past the year 10889 |
| [recipes-rows-sorted-by-id](recipes-rows-sorted-by-id.kav) | recipes | positive | rows sorted by id come back in the order added |
| [recipes-newest-posts-first](recipes-newest-posts-first.kav) | recipes | positive | the newest posts first, on a frozen clock |
| [recipes-ids-made-in-two-tasks](recipes-ids-made-in-two-tasks.kav) | recipes | positive | ids made in two tasks, all version 7 |
| [stages-in-a-test-on-a-frozen-clock](stages-in-a-test-on-a-frozen-clock.kav) | stages | positive | the real clock when run, a frozen one in a `test` |

Sorting by time, as `Uuid`s and as text: conformance [uuid-v7-sorts-by-time](../../../conformance/14-standard-library/uuid-v7-sorts-by-time.kav).

Two made in one millisecond are in a random order (14.36), so no case compares them.
