# std-font

Usage tests for `std.font` ([spec 14.31](../../../docs/spec/14-standard-library/31-font.md)): fonts as values, shaped into glyphs and drawn into atlases. Every case builds its font from bytes in the program, so none reads a file, except the installed fonts (14.31.1): those cases say `Needs: machine`, as what is installed depends on the machine. The system's fonts (14.31.2) are read under a fake `System`.

| Item | Covers | Cases |
|---|---|---|
| [load](load/README.md) | `font.load`, `Font`'s metrics, `FontError` | 4 |
| [shape](shape/README.md) | `f.shape`, `Line`, `Glyph` | 5 |
| [atlas](atlas/README.md) | `f.atlas`, `atlas.add`, `Atlas`, `GlyphBox` | 5 |
| [installed](installed/README.md) | `font.installed`, `InstalledFont` | 2 |
| [fallback](fallback/README.md) | `font.fallback`, `installed.load` | 2 |
| [system-ui](system-ui/README.md) | `font.system_ui` | 2 |
| [fixed-width](fixed-width/README.md) | `font.fixed_width` | 2 |
| [chain-family-checked.cases.toml](chain-family-checked.cases.toml) | chain | 2 | its family feeds the next call |
| [chain-installed-filtered.cases.toml](chain-installed-filtered.cases.toml) | chain | 2 | its result feeds the next call |
| [chain-results-feed-on.cases.toml](chain-results-feed-on.cases.toml) | chain | 2 | its result feeds the next call |
| [edges-fallback-text.cases.toml](edges-fallback-text.cases.toml) | edges | 3 | empty text, spaces only, and mixed scripts |
| [edges-limits.cases.toml](edges-limits.cases.toml) | edges | 5 | the smallest and largest size, text with nothing to draw, a cut file |
| [fails-contracts-broken-while-running.cases.toml](fails-contracts-broken-while-running.cases.toml) | fails | 3 | a size outside 1 to 1,000 worked out while running: a panic |
| [forms-each-way-to-read-installed-fonts.cases.toml](forms-each-way-to-read-installed-fonts.cases.toml) | forms | 3 | each way to write the call |
| [forms-fields-or-a-destructured-tuple.cases.toml](forms-fields-or-a-destructured-tuple.cases.toml) | forms | 3 | fields by name, or the tuple destructured |
| [forms-named-arguments.cases.toml](forms-named-arguments.cases.toml) | forms | 4 | arguments passed by name |
| [inputs-text-for-a-fallback.cases.toml](inputs-text-for-a-fallback.cases.toml) | inputs | 3 | the text from a variable or a call |
| [inputs-the-size-in-pixels.cases.toml](inputs-the-size-in-pixels.cases.toml) | inputs | 2 | the size worked out into pixels |
| [inputs-values-from-elsewhere.cases.toml](inputs-values-from-elsewhere.cases.toml) | inputs | 4 | arguments from variables, expressions and calls |
| [misuse-needs-system.cases.toml](misuse-needs-system.cases.toml) | misuse | 4 | called where `System` isn't listed |
| [misuse-wrong-arguments.cases.toml](misuse-wrong-arguments.cases.toml) | misuse | 8 | arguments missing, extra or of the wrong type |
| [mix-installed-with-dicts-and-optionals.cases.toml](mix-installed-with-dicts-and-optionals.cases.toml) | mix | 2 | with dicts, `if let` and `catch` |
| [mix-with-other-features.cases.toml](mix-with-other-features.cases.toml) | mix | 4 | with control flow, errors, optionals, records and dicts |
| [mix-with-records-and-optionals.cases.toml](mix-with-records-and-optionals.cases.toml) | mix | 2 | with records, `if` and optionals |
| [nest-in-a-sum.cases.toml](nest-in-a-sum.cases.toml) | nest | 2 | inside an expression |
| [nest-inside-expressions.cases.toml](nest-inside-expressions.cases.toml) | nest | 3 | inside another call or expression |
| [nest-installed-in-calls.cases.toml](nest-installed-in-calls.cases.toml) | nest | 2 | inside another call |
| [places-in-functions-lambdas-arms-and-tasks.cases.toml](places-in-functions-lambdas-arms-and-tasks.cases.toml) | places | 4 | in a function, a lambda, a `match` arm and a task |
| [places-installed-in-functions-and-tasks.cases.toml](places-installed-in-functions-and-tasks.cases.toml) | places | 3 | in a function, a task and a lambda |
| [places-where-it-may-appear.cases.toml](places-where-it-may-appear.cases.toml) | places | 6 | in a function, a lambda, a loop, a `match` arm and a task |
| [stages-known-while-compiling.cases.toml](stages-known-while-compiling.cases.toml) | stages | 2 | a size written in the code that breaks the contract: refused while compiling |
| [types-a-named-tuple.cases.toml](types-a-named-tuple.cases.toml) | types | 2 | a tuple of a family and a size |
| [types-each-type.cases.toml](types-each-type.cases.toml) | types | 5 | the types it takes and gives, written out |
| [types-installed-fonts.cases.toml](types-installed-fonts.cases.toml) | types | 2 | the types it gives, written out |
