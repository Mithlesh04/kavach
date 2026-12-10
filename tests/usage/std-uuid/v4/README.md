# std.uuid.v4

`uuid.v4() -> Uuid uses Random`: a random UUID, version 4, with 122 random bits. Spec [14.36](../../../../docs/spec/14-standard-library/36-uuid.md).

Its bits come from the system, so no case prints one. Each checks what the spec promises: the version, the text's shape, a record's field, the same UUID under one seed, and the capability.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-version-four](basic-version-four.kav) | basic | positive | its version is 4 |
| n/a | forms | | one way to write it: `uuid.v4()`, with no arguments |
| n/a | layout | | made by the tool from other cases |
| n/a | inputs | | it takes nothing |
| [types-a-field-of-a-record](types-a-field-of-a-record.kav) | types | positive | a `uuid.Uuid` field |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | its text's length in a template |
| [chain-display-then-split](chain-display-then-split.kav) | chain | positive | `display`, `split`, `map` |
| [places-a-public-function-with-uses](places-a-public-function-with-uses.kav) | places | positive | a `pub fn` with `uses Random` |
| [places-inside-a-spawned-task](places-inside-a-spawned-task.kav) | places | positive | in a `spawn` |
| [mix-same-seed-same-id](mix-same-seed-same-id.kav) | mix | positive | inside `random.seeded` |
| [edges-a-thousand-are-all-different](edges-a-thousand-are-all-different.kav) | edges | positive | a thousand, all version 4, all different |
| [misuse-a-public-function-without-uses](misuse-a-public-function-without-uses.kav) | misuse | negative | `uses Random` left out |
| [misuse-kept-as-text](misuse-kept-as-text.kav) | misuse | negative | a `String` where a `Uuid` is given |
| n/a | fails | | the spec names no failure |
| [recipes-find-an-upload-by-its-id](recipes-find-an-upload-by-its-id.kav) | recipes | positive | ids for uploads, one found again |
| [recipes-a-session-for-each-login](recipes-a-session-for-each-login.kav) | recipes | positive | a session id for each login |
| [recipes-retried-requests-charged-once](recipes-retried-requests-charged-once.kav) | recipes | positive | a retried request charged once |
| n/a | stages | | its bits are drawn while running; under `kavach test` they come from the test run's seed, which no case can print |

Version 4, RFC 9562's variant and two being different: conformance [uuid-v4-is-random-with-version-4](../../../conformance/14-standard-library/uuid-v4-is-random-with-version-4.kav).
