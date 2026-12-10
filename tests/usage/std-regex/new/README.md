# std.regex.new

`regex.new(pattern: String) -> Regex ! RegexError`: a pattern for the linear-time engine, safe for patterns and text from users. A pattern that isn't valid fails with `BadPattern(at)`, the one variant of `RegexError`; one written in quotes is refused while compiling. Spec [14.8](../../../../docs/spec/14-standard-library/08-regex.md).

Conformance: [regex-is-linear-time](../../../conformance/14-standard-library/regex-is-linear-time.kav), [regex-flags-laziness-and-unicode](../../../conformance/14-standard-library/regex-flags-laziness-and-unicode.kav), [regex-unicode-property-classes](../../../conformance/14-standard-library/regex-unicode-property-classes.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-digits](basic-digits.kav) | basic | positive | regex.new makes a pattern for the linear-time engine. |
| [forms-named-argument.cases.toml](../forms-named-argument.cases.toml) | forms | positive, 1 row | the first argument passed by position and by name: row `new` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | regex.new takes its pattern from a parameter, passing its error on with try. |
| n/a | types | | takes `String`s and gives one fixed type (14.8); it has no type parameter |
| [nest-used-at-once](nest-used-at-once.kav) | nest | positive | regex.new is called inside parentheses and used at once. |
| [chain-then-split](chain-then-split.kav) | chain | positive | split works on the Regex regex.new gives. |
| [places-in-a-for-loop.cases.toml](../places-in-a-for-loop.cases.toml) | places | positive, 1 row | called on each line inside a `for` loop: row `new` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | a record's field holds the result, and prints inside the record: row `new` |
| [mix-match-bad-pattern](mix-match-bad-pattern.kav) | mix | positive | a `RegexError` matched as `BadPattern` |
| [mix-loops-errors-and-records.cases.toml](mix-loops-errors-and-records.cases.toml) | mix | positive, 6 rows | made by a dict's values, skipped with catch and continue, in a helper with require, from a module constant, as a record's field, chosen by a default argument |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | one row per case; each row says what it shows |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | regex.new can fail, so its error is handled with try, catch or match. |
| [fails-bad-pattern](fails-bad-pattern.kav) | fails | failure | A pattern that isn't valid fails with a RegexError, handled here with catch. |
| [recipes-check-user-names](recipes-check-user-names.kav) | recipes | positive | Check user names: 3 to 16 small letters, digits or underscores. |
| [recipes-search-with-a-user-pattern](recipes-search-with-a-user-pattern.kav) | recipes | positive | Run searches whose patterns a user typed, reporting a pattern that isn't valid instead of stopping. |
| [recipes-mask-words-from-a-list](recipes-mask-words-from-a-list.kav) | recipes | positive | Build one pattern from a list of words to mask, then mask them in chat messages. |
| [stages-a-bad-literal-pattern](stages-a-bad-literal-pattern.kav) | stages | negative | a bad pattern written in quotes is refused while compiling (7.7) |
