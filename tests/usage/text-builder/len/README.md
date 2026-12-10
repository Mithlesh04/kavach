# text-builder.len

`b.len() -> Int`: how many characters `b` holds. Spec [2.18](../../../../docs/spec/02-types/18-text-views.md).

Conformance: [text-builders-change-in-place](../../../conformance/02-types/text-builders-change-in-place.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-characters](basic-count-characters.kav) | basic | positive | len gives how many characters a builder holds. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-after-changes](inputs-after-changes.kav) | inputs | positive | len counts what the builder holds after it changed. |
| n/a | types | | It takes and gives fixed types (2.18), with no generics |
| n/a | nest | | It is called inside other calls in the recipes case |
| n/a | chain | | Its result is used by the other cases |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function and a loop |
| [mix-loops-matches-and-lambdas.cases.toml](mix-loops-matches-and-lambdas.cases.toml) | mix | positive, 5 rows | len in a words loop that wraps lines, counting characters in a template, in a match with a range arm, in sum, as a while condition |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | one row per case; each row says what it shows |
| [misuse-length](misuse-length.kav) | misuse | negative | The method is len; length is not a method. |
| n/a | fails | | It never fails (2.18) |
| [recipes-headline](recipes-headline.kav) | recipes | positive | Add words to a headline until the next one would pass 20 characters. |
| [recipes-dotted-contents](recipes-dotted-contents.kav) | recipes | positive | Print a book's contents with dots that fill each line out to the page number. |
| [recipes-sms-within-a-limit](recipes-sms-within-a-limit.kav) | recipes | positive | Fit an SMS into 50 characters, adding each optional part only while it still fits. |
| n/a | stages | | The spec gives no check while compiling for a builder (2.18): it runs the same with literals |
