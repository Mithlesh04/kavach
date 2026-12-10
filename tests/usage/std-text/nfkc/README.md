# std.text.nfkc

`text.nfkc(s: String) -> String`: `s` in normal form KC: as `nfc`, and compatibility characters turned into plain ones (`ﬁ` into `fi`, full-width `１` into `1`). Spec [14.9](../../../../docs/spec/14-standard-library/09-text-and-collections.md).

Conformance: [text-normal-forms](../../../conformance/14-standard-library/text-normal-forms.kav), [text-nfkd-splits-compatibility-characters](../../../conformance/14-standard-library/text-nfkd-splits-compatibility-characters.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-ligature](basic-ligature.kav) | basic | positive | nfkc turns a ligature into its plain letters. |
| [forms-named-argument.cases.toml](../forms-named-argument.cases.toml) | forms | positive, 1 row | the text passed by position and by name, as `s:`: row `nfkc` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | nfkc reads full-width digits typed into a form, so Int can read them. |
| n/a | types | | takes one `String` and gives one fixed type (14.9); it has no type parameter |
| [nest-in-a-comparison](nest-in-a-comparison.kav) | nest | positive | nfkc's result is compared with plain text. |
| [chain-then-lower](chain-then-lower.kav) | chain | positive | lower works on what nfkc gives for full-width capitals. |
| [places-in-a-for-loop.cases.toml](../places-in-a-for-loop.cases.toml) | places | positive, 1 row | called on each line inside a `for` loop: row `nfkc` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | a record's field holds the result, and prints inside the record: row `nfkc` |
| [mix-loops-matches-and-records.cases.toml](mix-loops-matches-and-records.cases.toml) | mix | positive, 5 rows | find_int over lines, match arms on text, map then unique, a record method in a template, map over words |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | one row per case; each row says what it shows |
| [misuse-two-texts](misuse-two-texts.kav) | misuse | negative | nfkc takes one text. |
| n/a | fails | | can't fail: it gives a value, or `none`, for any text (14.9) |
| [recipes-search-titles](recipes-search-titles.kav) | recipes | positive | Search titles so a full-width query or a ligature in a title still matches. |
| [recipes-full-width-quantities](recipes-full-width-quantities.kav) | recipes | positive | Read quantities typed with a full-width keyboard by turning them into plain digits first. |
| [recipes-unique-user-names](recipes-unique-user-names.kav) | recipes | positive | Refuse user names that only look new, such as a ligature or full-width letters standing for a taken name. |
| n/a | stages | | 14.9 checks no literal while compiling, so a literal and text from outside give the same result at every stage |
