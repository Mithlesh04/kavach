# std.regex.advanced

`regex.advanced(pattern: String) -> Regex ! RegexError`: also allows lookahead, lookbehind and backreferences; matching gives up, with a panic, after a fixed amount of work. Spec [14.8](../../../../docs/spec/14-standard-library/08-regex.md).

Conformance: [advanced-regex-gives-up](../../../conformance/14-standard-library/advanced-regex-gives-up.kav), [advanced-regex-counts-work-per-search](../../../conformance/14-standard-library/advanced-regex-counts-work-per-search.kav), [advanced-regex-splits-like-a-tokenizer](../../../conformance/14-standard-library/advanced-regex-splits-like-a-tokenizer.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-backreference](basic-backreference.kav) | basic | positive | regex.advanced allows backreferences: (\w)\1 finds a doubled letter. |
| [forms-named-argument.cases.toml](../forms-named-argument.cases.toml) | forms | positive, 1 row | the first argument passed by position and by name: row `advanced` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | regex.advanced takes a lookahead pattern from a parameter. |
| n/a | types | | takes `String`s and gives one fixed type (14.8); it has no type parameter |
| [nest-used-at-once](nest-used-at-once.kav) | nest | positive | regex.advanced is called inside parentheses and used at once. |
| [chain-then-find-all](chain-then-find-all.kav) | chain | positive | find_all with a lookbehind takes the amounts after each dollar sign. |
| [places-in-a-for-loop.cases.toml](../places-in-a-for-loop.cases.toml) | places | positive, 1 row | called on each line inside a `for` loop: row `advanced` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | a record's field holds the result, and prints inside the record: row `advanced` |
| [mix-lookarounds-in-loops-and-unions.cases.toml](mix-lookarounds-in-loops-and-unions.cases.toml) | mix | positive, 5 rows | a lookahead in a filter, a backreference over lines, a catch falling back to regex.new, rules in a dict, a union payload checked with all |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | one row per case; each row says what it shows |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | regex.advanced can fail, so its error is handled with try, catch or match. |
| [fails-bad-pattern](fails-bad-pattern.kav) | fails | failure | An advanced pattern that isn't valid fails with a RegexError. |
| [recipes-password-rules](recipes-password-rules.kav) | recipes | positive | Check a password has a digit and a letter, with two lookaheads, and is at least 8 long. |
| [recipes-doubled-words](recipes-doubled-words.kav) | recipes | positive | Point to the lines of a draft that repeat a word, using a backreference. |
| [recipes-rupee-amounts](recipes-rupee-amounts.kav) | recipes | positive | Add up the amounts in a note that follow a rupee sign, leaving other numbers out, with a lookbehind. |
| [stages-a-bad-literal-pattern](stages-a-bad-literal-pattern.kav) | stages | negative | a bad advanced pattern written in quotes is refused while compiling (7.7) |
