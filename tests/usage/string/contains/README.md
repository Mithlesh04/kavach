# string.contains

`s.contains(part: String | Char) -> Bool`: whether `part` is in `s`; empty text is in every text. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

Conformance: [text-contains-needs-text-or-a-char](../../../conformance/14-standard-library/text-contains-needs-text-or-a-char.kav), [chars-join-and-text-contains-a-char](../../../conformance/14-standard-library/chars-join-and-text-contains-a-char.kav), [text-methods-on-empty-text](../../../conformance/14-standard-library/text-methods-on-empty-text.kav), [includes-names-contains](../../../conformance/14-standard-library/includes-names-contains.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-word-in-text](basic-word-in-text.kav) | basic | positive | contains tells whether a part is in the text. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-text-and-char](inputs-text-and-char.kav) | inputs | positive | contains takes text from a variable and a Char from a loop. |
| n/a | types | | A `String` part and a `Char` part are both in inputs-text-and-char |
| [nest-in-a-filter](nest-in-a-filter.kav) | nest | positive | contains is the test inside a filter. |
| [chain-after-split](chain-after-split.kav) | chain | positive | contains is mapped over the parts of a split. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-lines-match-and-optionals.cases.toml](mix-lines-match-and-optionals.cases.toml) | mix | positive, 6 rows | contains in a loop over lines with continue, in match guards, in all and filter lambdas, through ?. on a dict's get, in find on records, and picking a union variant |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | one row per case; each row says what it shows |
| [misuse-list-part](misuse-list-part.kav) | misuse | negative | contains looks for one part, not a list of them. |
| n/a | fails | | It never fails: every text gives a result (14.2) |
| [recipes-flag-blocked-words](recipes-flag-blocked-words.kav) | recipes | positive | Flag a message that mentions a blocked word, whatever its case. |
| [recipes-route-tickets](recipes-route-tickets.kav) | recipes | positive | Send each support ticket to a team by the first keyword its subject contains. |
| [recipes-allergen-labels](recipes-allergen-labels.kav) | recipes | positive | Label each dish of a menu with the allergens its ingredients mention. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
