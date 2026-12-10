# std.font.shape

`f.shape(text, size) -> Line` shapes `text` at `size` pixels to the em (1 to 1,000; outside is a contract failure): its glyphs, each with `id`, `x`, `y`, `cluster` and `advance`, and the line's `width`, in pixels. Spec [14.31](../../../../docs/spec/14-standard-library/31-font.md).

With the sample font (1,000 units to the em, `A` and `B` 700 wide, a space 300), a letter at 50 pixels is 35 pixels wide.

| Case | Category | Check | About |
|---|---|---|---|
| [chain-widths-of-words](chain-widths-of-words.kav) | chain | positive | words split, shaped, summed |
| [edges-empty-text](edges-empty-text.kav) | edges | positive | `""` has no glyphs |
| [fails-size-past-1000](fails-size-past-1000.kav) | fails | failure | size 1001 panics |
| [misuse-size-is-a-float](misuse-size-is-a-float.kav) | misuse | negative | an `Int` size |
| n/a | basic | | glyph numbers, places, clusters and advances, sizes 1 and 1,000: in the conformance tests |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments passed by name |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 2 rows | the types it takes and gives, written out |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside another call or expression |
| [chain-results-feed-on.cases.toml](../chain-results-feed-on.cases.toml) | chain | positive, 1 row | its result feeds the next call |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 2 rows | in a function, a lambda, a loop, a `match` arm and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 2 rows | with control flow, errors, optionals, records and dicts |
| [edges-limits.cases.toml](../edges-limits.cases.toml) | edges | positive, 2 rows | the smallest and largest size, text with nothing to draw, a cut file |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [fails-contracts-broken-while-running.cases.toml](../fails-contracts-broken-while-running.cases.toml) | fails | failure, 1 row | a size outside 1 to 1,000 worked out while running: a panic |
| [stages-known-while-compiling.cases.toml](../stages-known-while-compiling.cases.toml) | stages | negative, 1 row | a size written in the code that breaks the contract: refused while compiling |
| [recipes-centre-a-button-label](recipes-centre-a-button-label.kav) | recipes | positive | a button 100 pixels wide centres its label: the label's shaped width decides where its first glyph goes |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
