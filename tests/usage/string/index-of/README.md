# string.index_of

`s.index_of(part: String) -> Int?`: the character position of the first `part`, or `none`. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

Conformance: [text-index-of-counts-characters](../../../conformance/14-standard-library/text-index-of-counts-characters.kav), [text-methods-on-empty-text](../../../conformance/14-standard-library/text-methods-on-empty-text.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-first-position](basic-first-position.kav) | basic | positive | index_of gives the character position of the first match. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-variable](inputs-variable.kav) | inputs | positive | index_of takes its part from a variable and gives none when it is missing. |
| n/a | types | | It takes and gives fixed types, with no generics |
| [nest-in-a-slice](nest-in-a-slice.kav) | nest | positive | index_of's position is used inside slices to cut a pair in two. |
| [chain-after-lower](chain-after-lower.kav) | chain | positive | index_of works on what lower gives. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-if-let-match-and-records.cases.toml](mix-if-let-match-and-records.cases.toml) | mix | positive, 7 rows | index_of with if let, in a match on its optional, with ?? on lines, through ?. on a dict's get, as a sort key, counted in characters, and in a record's method |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | one row per case; each row says what it shows |
| [misuse-arithmetic-on-optional](misuse-arithmetic-on-optional.kav) | misuse | negative | index_of gives an Int?, so a default is needed before arithmetic. |
| n/a | fails | | It never fails: every text gives a result (14.2) |
| [recipes-mask-an-email](recipes-mask-an-email.kav) | recipes | positive | Hide the user part of an email address, keeping its first letter and the domain. |
| [recipes-split-at-the-first-equals](recipes-split-at-the-first-equals.kav) | recipes | positive | Read settings whose values may hold `=`, splitting each line at its first one only. |
| [recipes-count-email-domains](recipes-count-email-domains.kav) | recipes | positive | Count how many sign-ups came from each email domain. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
