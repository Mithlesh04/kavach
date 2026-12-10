# text-builder.view

`b.view() -> StrView`: the text of `b` now, as a view, with nothing copied; the view keeps that text when `b` changes later. Spec [2.18](../../../../docs/spec/02-types/18-text-views.md).

Conformance: [text-builders-change-in-place](../../../conformance/02-types/text-builders-change-in-place.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-trim-without-copying](basic-trim-without-copying.kav) | basic | positive | view gives the builder's text as a StrView, which prints as text. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| n/a | inputs | | It takes nothing but the builder |
| n/a | types | | It takes and gives fixed types (2.18), with no generics |
| n/a | nest | | It is called inside other calls in the recipes case |
| [chain-split-and-count](chain-split-and-count.kav) | chain | positive | A view's split counts the fields of a builder with nothing copied. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function and a loop |
| [mix-loops-optionals-and-records.cases.toml](mix-loops-optionals-and-records.cases.toml) | mix | positive, 6 rows | view in a lines loop, compared with a String, find with ??, split into a dict, kept in a record field, sliced in a template |
| [edges-kept-after-clear](edges-kept-after-clear.kav) | edges | positive | A view taken before clear keeps the text the builder had. |
| [misuse-view-as-string](misuse-view-as-string.kav) | misuse | negative | A view is not a String: where a String is taken, to_string copies the text out. |
| n/a | fails | | It never fails (2.18) |
| [recipes-search-a-log](recipes-search-a-log.kav) | recipes | positive | Look for a word in a log being built, and count its lines, without copying it out. |
| [recipes-review-a-built-command](recipes-review-a-built-command.kav) | recipes | positive | Build a shell command from parts, then check the built text through a view before running it. |
| [recipes-read-back-what-was-built](recipes-read-back-what-was-built.kav) | recipes | positive | Build a settings line, then read it back into a dict through views, copying only the parts kept. |
| n/a | stages | | The spec gives no check while compiling for a builder (2.18): it runs the same with literals |
