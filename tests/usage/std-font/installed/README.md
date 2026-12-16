# std.font.installed

`font.installed() -> [InstalledFont]` gives the fonts installed on the machine, by family, then style, from the system's font folders. An `InstalledFont` is `family`, `style` and `path`; `installed.load()` reads it as a `Font`. It needs `System`. A machine with no fonts installed, as a container, gives `[]`. Spec [14.31.1](../../../../docs/spec/14-standard-library/31-font.md#14311-installed-fonts).

What is installed depends on the machine, so the case says `Needs: machine` and prints only what holds on every machine.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-families-come-together](basic-families-come-together.kav) | basic | positive | each family's styles come together |
| [conformance: font-installed-fonts-and-fallback](../../../conformance/14-standard-library/font-installed-fonts-and-fallback.kav) | basic | conformance | each has a family and a file: already a conformance test, linked, not copied |
| [conformance: font-installed-fonts-need-system](../../../conformance/14-standard-library/font-installed-fonts-need-system.kav) | misuse | negative | already a conformance test, linked, not copied |
| [forms-each-way-to-read-installed-fonts.cases.toml](../forms-each-way-to-read-installed-fonts.cases.toml) | forms | positive, 2 rows | each way to write the call |
| [inputs-text-for-a-fallback.cases.toml](../inputs-text-for-a-fallback.cases.toml) | inputs | positive, 1 row | the text from a variable or a call |
| [types-installed-fonts.cases.toml](../types-installed-fonts.cases.toml) | types | positive, 1 row | the types it gives, written out |
| [nest-installed-in-calls.cases.toml](../nest-installed-in-calls.cases.toml) | nest | positive, 1 row | inside another call |
| [chain-installed-filtered.cases.toml](../chain-installed-filtered.cases.toml) | chain | positive, 1 row | its result feeds the next call |
| [places-installed-in-functions-and-tasks.cases.toml](../places-installed-in-functions-and-tasks.cases.toml) | places | positive, 2 rows | in a function, a task and a lambda |
| [mix-installed-with-dicts-and-optionals.cases.toml](../mix-installed-with-dicts-and-optionals.cases.toml) | mix | positive, 1 row | with dicts, `if let` and `catch` |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [misuse-needs-system.cases.toml](../misuse-needs-system.cases.toml) | misuse | negative, 1 row | called where `System` isn't listed |
| [recipes-a-font-menu](recipes-a-font-menu.kav) | recipes | positive | a settings screen's font menu lists each installed family once; what it lists depends on the machine, so the case is only checked |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | fails | | no contract and no error: it always gives an answer (`[]` or `none` on a machine with no fonts) |
| n/a | stages | | no contract on a value; what differs between stages is only that `kavach test` fakes `System` (11.5) |
| [stages-a-test-has-no-fonts](stages-a-test-has-no-fonts.kav) | stages | positive | a test's fake `System` has no fonts |
| n/a | edges | | its only edge, a machine with no fonts (`[]`), can't be chosen by a case: what it finds depends on the machine |
