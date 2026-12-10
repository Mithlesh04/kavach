# std.font.load

`font.load(bytes) -> Font ! FontError` reads the font in an OpenType or TrueType file's bytes; bytes that aren't a font, or a cut or damaged file, are `BadFont`. A font is data, so it needs no capability. A `Font` has `ascent`, `descent` and `line_gap` in ems. Spec [14.31](../../../../docs/spec/14-standard-library/31-font.md).

The cases build the font from a small TrueType file written in the program as base64 (`runtime/font/src/sample.ttf`, as the conformance tests do), so they read no file.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-sample-font](basic-sample-font.kav) | basic | positive | loaded, one letter shaped |
| [fails-empty-bytes](fails-empty-bytes.kav) | fails | failure | `Bytes([])` is `BadFont` |
| [misuse-takes-bytes](misuse-takes-bytes.kav) | misuse | negative | a path instead of bytes |
| [conformance: font-metrics-are-in-ems](../../../conformance/14-standard-library/README.md) | nest | conformance | the line spacing from its metrics: already a conformance test, linked, not copied |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments passed by name |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 1 row | the types it takes and gives, written out |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside another call or expression |
| [chain-results-feed-on.cases.toml](../chain-results-feed-on.cases.toml) | chain | positive, 1 row | its result feeds the next call |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 2 rows | in a function, a lambda, a loop, a `match` arm and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with control flow, errors, optionals, records and dicts |
| [edges-limits.cases.toml](../edges-limits.cases.toml) | edges | positive, 1 row | the smallest and largest size, text with nothing to draw, a cut file |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [recipes-lines-that-fit-a-box](recipes-lines-that-fit-a-box.kav) | recipes | positive | a text box works out how many lines of 20-pixel text fit in 100 pixels, from the font's ascent, descent and line gap |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | stages | | no contract on a value: a bad file is an error value found only while running, as the fails case shows |
