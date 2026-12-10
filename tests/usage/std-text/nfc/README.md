# std.text.nfc

`text.nfc(s: String) -> String`: `s` in Unicode normal form C (UAX #15): a letter and its accent joined into one code point. Spec [14.9](../../../../docs/spec/14-standard-library/09-text-and-collections.md).

Conformance: [text-normal-forms](../../../conformance/14-standard-library/text-normal-forms.kav), [text-nfkd-splits-compatibility-characters](../../../conformance/14-standard-library/text-nfkd-splits-compatibility-characters.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-join-accent](basic-join-accent.kav) | basic | positive | nfc joins a letter and its combining accent into one code point. |
| [forms-named-argument.cases.toml](../forms-named-argument.cases.toml) | forms | positive, 1 row | the text passed by position and by name, as `s:`: row `nfc` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-parameters](inputs-parameters.kav) | inputs | positive | nfc makes two parameters written with different code points compare equal. |
| n/a | types | | takes one `String` and gives one fixed type (14.9); it has no type parameter |
| [nest-in-len](nest-in-len.kav) | nest | positive | The length of nfc's result counts the joined letter once. |
| [chain-then-upper](chain-then-upper.kav) | chain | positive | upper works on what nfc gives. |
| [places-in-a-for-loop.cases.toml](../places-in-a-for-loop.cases.toml) | places | positive, 1 row | called on each line inside a `for` loop: row `nfc` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | a record's field holds the result, and prints inside the record: row `nfc` |
| [mix-keys-matches-and-lambdas.cases.toml](mix-keys-matches-and-lambdas.cases.toml) | mix | positive, 5 rows | keys of a dict, a guard in a match arm, map over words, count over lines, a record method |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | one row per case; each row says what it shows |
| [misuse-as-a-method](misuse-as-a-method.kav) | misuse | negative | nfc is a function of std.text, not a method of String. |
| n/a | fails | | can't fail: it gives a value, or `none`, for any text (14.9) |
| [recipes-look-up-a-name](recipes-look-up-a-name.kav) | recipes | positive | Look up a name in a dict by a key that is the same however the name was typed. |
| [recipes-count-distinct-names](recipes-count-distinct-names.kav) | recipes | positive | Count the distinct names in a sign-up list, where the same name was typed with different code points. |
| [recipes-log-in-by-name](recipes-log-in-by-name.kav) | recipes | positive | Find a user's role by the name typed at login, whatever code points the keyboard sent. |
| n/a | stages | | 14.9 checks no literal while compiling, so a literal and text from outside give the same result at every stage |
