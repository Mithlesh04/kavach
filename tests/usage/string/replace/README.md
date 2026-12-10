# string.replace

`s.replace(old: String, new: String) -> String`: `s` with every `old` replaced by `new`. An empty `old` panics, as an empty separator does for `split`. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

Conformance: [text-replace-changes-every-match](../../../conformance/14-standard-library/text-replace-changes-every-match.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-every-match](basic-every-match.kav) | basic | positive | replace changes every separator in a date. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-variables](inputs-variables.kav) | inputs | positive | replace takes what to find and what to put from variables. |
| n/a | types | | It takes and gives fixed types, with no generics |
| [nest-in-a-conversion](nest-in-a-conversion.kav) | nest | positive | replace is called inside a conversion to read a price written with a comma. |
| [chain-then-upper](chain-then-upper.kav) | chain | positive | upper works on what replace gives. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-cleaning.cases.toml](mix-cleaning.cases.toml) | mix | positive, 7 rows | in a loop over lines, a match guard with recursion, ?. on a dict, a closure, require and example, a frozen dict, with |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | one row per case; each row says what it shows |
| [misuse-count-argument](misuse-count-argument.kav) | misuse | negative | replace takes no count: it always changes every match. |
| [fails-empty-old](fails-empty-old.kav) | fails | failure | An empty part to replace, worked out while running, panics, as an empty separator does for split. |
| [recipes-url-slug](recipes-url-slug.kav) | recipes | positive | Make the slug of a URL from a title. |
| [recipes-fill-a-message](recipes-fill-a-message.kav) | recipes | positive | Fill a message's [name]-style blanks from a dict of values for each customer. |
| [recipes-clean-phone-numbers](recipes-clean-phone-numbers.kav) | recipes | positive | Strip spaces, dashes and brackets from typed phone numbers and keep the ones with 10 digits. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
