# std.text.nfkd

`text.nfkd(s: String) -> String`: `s` in normal form KD: as `nfd`, and compatibility characters turned into plain ones. Spec [14.9](../../../../docs/spec/14-standard-library/09-text-and-collections.md).

Conformance: [text-normal-forms](../../../conformance/14-standard-library/text-normal-forms.kav), [text-nfkd-splits-compatibility-characters](../../../conformance/14-standard-library/text-nfkd-splits-compatibility-characters.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-ligature](basic-ligature.kav) | basic | positive | nfkd turns a ligature into its plain letters. |
| [forms-named-argument.cases.toml](../forms-named-argument.cases.toml) | forms | positive, 1 row | the text passed by position and by name, as `s:`: row `nfkd` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | nfkd works on a parameter, splitting accents too. |
| n/a | types | | takes one `String` and gives one fixed type (14.9); it has no type parameter |
| [nest-in-a-comparison](nest-in-a-comparison.kav) | nest | positive | nfkd's result is compared with plain text. |
| [chain-then-lower](chain-then-lower.kav) | chain | positive | lower works on what nfkd gives for a Roman numeral. |
| [places-in-a-for-loop.cases.toml](../places-in-a-for-loop.cases.toml) | places | positive, 1 row | called on each line inside a `for` loop: row `nfkd` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | a record's field holds the result, and prints inside the record: row `nfkd` |
| [mix-keys-matches-and-tuples.cases.toml](mix-keys-matches-and-tuples.cases.toml) | mix | positive, 5 rows | lengths over words, a guard in a match arm, keys of a dict, a lambda in all, a tuple of two forms |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | one row per case; each row says what it shows |
| [misuse-bytes-argument](misuse-bytes-argument.kav) | misuse | negative | nfkd takes text, not Bytes. |
| n/a | fails | | can't fail: it gives a value, or `none`, for any text (14.9) |
| [recipes-make-a-slug](recipes-make-a-slug.kav) | recipes | positive | Make a URL slug: split accents and compatibility characters off, keep ASCII, join the words with -. |
| [recipes-plain-unit-labels](recipes-plain-unit-labels.kav) | recipes | positive | Write unit labels with superscripts and Roman numerals as plain characters for an old printer. |
| [recipes-catch-styled-spam](recipes-catch-styled-spam.kav) | recipes | positive | Catch blocked words in profile bios even when written in styled or full-width letters. |
| n/a | stages | | 14.9 checks no literal while compiling, so a literal and text from outside give the same result at every stage |
