# std.font.fallback

`font.fallback(text) -> InstalledFont?` gives an installed font with a glyph for each character of `text` (spaces and controls aside), or `none`: the families each system's own text falls back to first, then the rest. `installed.load() -> Font ! FontError` reads the font from its file, with no `Fs.read`. Both need `System`. Spec [14.31.1](../../../../docs/spec/14-standard-library/31-font.md#14311-installed-fonts).

What is installed depends on the machine, so the case says `Needs: machine` and prints only what holds on every machine.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-load-and-shape](basic-load-and-shape.kav) | basic | positive | found, loaded and shaped, or none on a machine with no fonts |
| [conformance: font-installed-fonts-and-fallback](../../../conformance/14-standard-library/font-installed-fonts-and-fallback.kav) | basic | conformance | the fallback is installed and loads: already a conformance test, linked, not copied |
| [forms-each-way-to-read-installed-fonts.cases.toml](../forms-each-way-to-read-installed-fonts.cases.toml) | forms | positive, 1 row | each way to write the call |
| [inputs-text-for-a-fallback.cases.toml](../inputs-text-for-a-fallback.cases.toml) | inputs | positive, 2 rows | the text from a variable or a call |
| [types-installed-fonts.cases.toml](../types-installed-fonts.cases.toml) | types | positive, 1 row | the types it gives, written out |
| [nest-installed-in-calls.cases.toml](../nest-installed-in-calls.cases.toml) | nest | positive, 1 row | inside another call |
| [chain-installed-filtered.cases.toml](../chain-installed-filtered.cases.toml) | chain | positive, 1 row | its result feeds the next call |
| [places-installed-in-functions-and-tasks.cases.toml](../places-installed-in-functions-and-tasks.cases.toml) | places | positive, 1 row | in a function, a task and a lambda |
| [mix-installed-with-dicts-and-optionals.cases.toml](../mix-installed-with-dicts-and-optionals.cases.toml) | mix | positive, 1 row | with dicts, `if let` and `catch` |
| [edges-fallback-text.cases.toml](../edges-fallback-text.cases.toml) | edges | positive, 3 rows | empty text, spaces only, and mixed scripts |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [misuse-needs-system.cases.toml](../misuse-needs-system.cases.toml) | misuse | negative, 1 row | called where `System` isn't listed |
| [recipes-a-name-in-any-script](recipes-a-name-in-any-script.kav) | recipes | positive | a chat program finds which installed font draws a person's name in any script, or keeps its own; only checked, as the fonts depend on the machine |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | fails | | no contract and no error: it always gives an answer (`[]` or `none` on a machine with no fonts) |
| n/a | stages | | no contract on a value; what differs between stages is only that `kavach test` fakes `System` (11.5) |
