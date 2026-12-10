# text-builder.remove

`b.remove(start, end)`: takes out characters `start..end`; positions past the end are clamped, and a `start` after `end` panics. Spec [2.18](../../../../docs/spec/02-types/18-text-views.md).

Conformance: [text-builder-start-after-end-panics](../../../conformance/02-types/text-builder-start-after-end-panics.kav), [text-builders-change-in-place](../../../conformance/02-types/text-builders-change-in-place.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-first-word](basic-first-word.kav) | basic | positive | remove takes out the characters from start up to end. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-range-from-len](inputs-range-from-len.kav) | inputs | positive | remove takes a range worked out from the builder's len, to drop a last separator. |
| n/a | types | | It takes and gives fixed types (2.18), with no generics |
| n/a | nest | | It is called inside other calls in the recipes case |
| n/a | chain | | Its result is used by the other cases |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function and a loop |
| [mix-loops-matches-and-errors.cases.toml](mix-loops-matches-and-errors.cases.toml) | mix | positive, 5 rows | remove in a while loop from the end, with an end a match gives, in a while true loop with break, from tuples, guarded by fail and catch |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | one row per case; each row says what it shows |
| [misuse-one-position](misuse-one-position.kav) | misuse | negative | remove takes a start and an end; to remove to the end, give len as the end. |
| n/a | fails | | A start after the end panics: already a conformance test, linked above |
| [recipes-strip-a-comment](recipes-strip-a-comment.kav) | recipes | positive | Take an HTML comment out of a page being built. |
| [recipes-drop-the-last-comma](recipes-drop-the-last-comma.kav) | recipes | positive | List what is in stock with a comma after each, then remove the comma left after the last one. |
| [recipes-cut-filler-words](recipes-cut-filler-words.kav) | recipes | positive | Cut filler words out of a draft sentence where the builder's view finds them. |
| n/a | stages | | The spec gives no check while compiling for a builder (2.18): it runs the same with literals |
