# text-builder.clear

`b.clear()`: empties `b`, keeping its room. Spec [2.18](../../../../docs/spec/02-types/18-text-views.md).

Conformance: [text-builders-change-in-place](../../../conformance/02-types/text-builders-change-in-place.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-empty-it](basic-empty-it.kav) | basic | positive | clear empties a builder. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| n/a | inputs | | It takes nothing but the builder |
| n/a | types | | It takes and gives fixed types (2.18), with no generics |
| n/a | nest | | It is called inside other calls in the recipes case |
| n/a | chain | | Its result is used by the other cases |
| [places-in-a-for-loop](places-in-a-for-loop.kav) | places | positive | One builder is cleared and filled again on each round of a loop. |
| [mix-loops-unions-and-inout.cases.toml](mix-loops-unions-and-inout.cases.toml) | mix | positive, 5 rows | clear in a lines loop that makes paragraphs, with a copy kept, through inout, as a match arm on text and on a union variant |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 2 rows | one row per case; each row says what it shows |
| [misuse-on-a-string](misuse-on-a-string.kav) | misuse | negative | A String never changes, so it has no clear; a builder does. |
| n/a | fails | | It never fails (2.18) |
| [recipes-send-in-pieces](recipes-send-in-pieces.kav) | recipes | positive | Send a text in pieces of at most 10 characters, reusing one builder. |
| [recipes-one-line-per-team](recipes-one-line-per-team.kav) | recipes | positive | Print one line per team, reusing one builder that is cleared before each team. |
| [recipes-batched-inserts](recipes-batched-inserts.kav) | recipes | positive | Write SQL inserts two rows at a time, clearing the builder after each statement is sent. |
| n/a | stages | | The spec gives no check while compiling for a builder (2.18): it runs the same with literals |
