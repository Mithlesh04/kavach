# std.text.nfd

`text.nfd(s: String) -> String`: `s` in Unicode normal form D: a letter and its accent split into two code points. Spec [14.9](../../../../docs/spec/14-standard-library/09-text-and-collections.md).

Conformance: [text-normal-forms](../../../conformance/14-standard-library/text-normal-forms.kav), [text-nfkd-splits-compatibility-characters](../../../conformance/14-standard-library/text-nfkd-splits-compatibility-characters.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-split-accent](basic-split-accent.kav) | basic | positive | nfd splits a letter and its accent into two code points. |
| [forms-named-argument.cases.toml](../forms-named-argument.cases.toml) | forms | positive, 1 row | the text passed by position and by name, as `s:`: row `nfd` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | nfd works on a parameter, to count a word's code points once split. |
| n/a | types | | takes one `String` and gives one fixed type (14.9); it has no type parameter |
| [nest-in-a-comparison](nest-in-a-comparison.kav) | nest | positive | nfd's result is compared with text written in split form. |
| [chain-then-nfc](chain-then-nfc.kav) | chain | positive | nfd then nfc gives back the joined form. |
| [places-in-a-for-loop.cases.toml](../places-in-a-for-loop.cases.toml) | places | positive, 1 row | called on each line inside a `for` loop: row `nfd` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | a record's field holds the result, and prints inside the record: row `nfd` |
| [mix-lengths-matches-and-lambdas.cases.toml](mix-lengths-matches-and-lambdas.cases.toml) | mix | positive, 5 rows | lengths in a template, match on the length gained, a key in brackets, count over chars, code points in map |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | one row per case; each row says what it shows |
| [misuse-no-text](misuse-no-text.kav) | misuse | negative | nfd takes the text to change. |
| n/a | fails | | can't fail: it gives a value, or `none`, for any text (14.9) |
| [recipes-remove-accents](recipes-remove-accents.kav) | recipes | positive | Take the accents off a word: split it with nfd and drop the combining marks. |
| [recipes-count-accents](recipes-count-accents.kav) | recipes | positive | Count the accents of each word by splitting its letters from their combining marks. |
| [recipes-sort-names-ignoring-accents](recipes-sort-names-ignoring-accents.kav) | recipes | positive | Sort a class list so accented names sit with their plain letter, not after Z. |
| n/a | stages | | 14.9 checks no literal while compiling, so a literal and text from outside give the same result at every stage |
