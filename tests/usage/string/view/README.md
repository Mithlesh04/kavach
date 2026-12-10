# string.view

`s.view() -> StrView`: all of `s` as a view, with nothing copied; the view's own methods (`trim`, `split`, `lines`, slices) give views too. Spec [2.18](../../../../docs/spec/02-types/18-text-views.md).

Conformance: [text-views-read-without-copying](../../../conformance/02-types/text-views-read-without-copying.kav), [a-view-is-not-a-string](../../../conformance/02-types/a-view-is-not-a-string.kav), [views-of-views-count-from-their-own-start](../../../conformance/02-types/views-of-views-count-from-their-own-start.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-trimmed-view](basic-trimmed-view.kav) | basic | positive | view gives a StrView of the text; its trim copies nothing and prints as text. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | view works on a parameter, and the view's parts are read as numbers. |
| n/a | types | | A view goes where a view is taken; misuse-view-as-string-argument shows it is not a String |
| [nest-in-a-conversion](nest-in-a-conversion.kav) | nest | positive | A slice of a view is read as a number with nothing copied. |
| [chain-to-string-then-upper](chain-to-string-then-upper.kav) | chain | positive | A view's split part is copied out with to_string and put in capitals. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-parsing.cases.toml](mix-parsing.cases.toml) | mix | positive, 7 rows | in a loop over lines with a match, find with if let, lambdas, == with text, a record's field, a spawned task, a match on a Char |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | one row per case; each row says what it shows |
| [misuse-view-as-string-argument](misuse-view-as-string-argument.kav) | misuse | negative | A StrView is not a String: to_string copies it out where a String is taken. |
| n/a | fails | | It never fails (2.18) |
| [recipes-read-settings](recipes-read-settings.kav) | recipes | positive | Parse key=value settings with views, copying out only what is kept. |
| [recipes-total-without-copying](recipes-total-without-copying.kav) | recipes | positive | Total an order file's quantity times price, reading numbers straight from views. |
| [recipes-list-ini-sections](recipes-list-ini-sections.kav) | recipes | positive | List the section names of an INI file, copying out only the names it keeps. |
| n/a | stages | | The spec gives no check while compiling for it (2.18) |
