# std.uuid.Uuid.version

`u.version() -> Int`: the UUID's version, the 4 bits RFC 9562 keeps for it: `4` for `v4`, `7` for `v7`. In `high`, they are bits 12 to 15, counted from the low end: the text's 13th digit. Spec [14.36](../../../../docs/spec/14-standard-library/36-uuid.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-from-text](basic-read-from-text.kav) | basic | positive | 7 from a parsed UUID |
| n/a | forms | | one way to write it: `u.version()` |
| n/a | layout | | made by the tool from other cases |
| n/a | inputs | | it takes nothing |
| n/a | types | | it reads a `Uuid` and gives an `Int` |
| [nest-in-a-match](nest-in-a-match.kav) | nest | positive | matched to a kind |
| n/a | chain | | it gives an `Int`; `v4().version()` and `v7().version()` chain in their folders |
| [places-in-a-filter](places-in-a-filter.kav) | places | positive | inside `filter`'s lambda |
| n/a | mix | | [nest-in-a-match](nest-in-a-match.kav) mixes it with `match` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | nil, max, only its own 4 bits |
| [misuse-without-parentheses](misuse-without-parentheses.kav) | misuse | negative | read as a field |
| n/a | fails | | every `Uuid` has a version |
| [recipes-count-ids-by-version](recipes-count-ids-by-version.kav) | recipes | positive | a log's ids counted by version |
| [recipes-accept-only-version-7](recipes-accept-only-version-7.kav) | recipes | positive | only v7 ids accepted |
| [recipes-ordered-ids-where-asked](recipes-ordered-ids-where-asked.kav) | recipes | positive | v7 where order matters, v4 elsewhere |
| n/a | stages | | it reads bits while running; no stage changes it |
