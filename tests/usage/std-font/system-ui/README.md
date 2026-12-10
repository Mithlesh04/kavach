# std.font.system_ui

`font.system_ui() -> (family: String, size: Float)` gives the family the system draws its own windows' text in, and its size in points: `Segoe UI` at 9 on Windows by default, `Sans` at 10 where the system doesn't say. A point is 4/3 of a pixel at scale 1. The family is a name, which may not be installed. It needs `System`. Under a fake `System` it is `(family: "Noto Sans", size: 10.0)`. Spec [14.31.2](../../../../docs/spec/14-standard-library/31-font.md#14312-the-systems-fonts).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-pixels-for-the-interface-text](basic-pixels-for-the-interface-text.kav) | basic | positive | the text's height in pixels at scale 1.5 |
| [conformance: font-system-fonts-are-fake-under-test](../../../conformance/14-standard-library/font-system-fonts-are-fake-under-test.kav) | basic | conformance | the fake's two fonts: already a conformance test, linked, not copied |
| [conformance: font-system-fonts-have-a-family-and-a-size](../../../conformance/14-standard-library/font-system-fonts-have-a-family-and-a-size.kav) | basic | conformance | the machine's, a family and a size above 0 |
| [conformance: font-system-fonts-need-system](../../../conformance/14-standard-library/font-system-fonts-need-system.kav) | misuse | conformance | without `uses System` |
| [forms-fields-or-a-destructured-tuple.cases.toml](../forms-fields-or-a-destructured-tuple.cases.toml) | forms | positive, 2 rows | fields by name, or the tuple destructured |
| [inputs-the-size-in-pixels.cases.toml](../inputs-the-size-in-pixels.cases.toml) | inputs | positive, 1 row | the size worked out into pixels |
| [types-a-named-tuple.cases.toml](../types-a-named-tuple.cases.toml) | types | positive, 1 row | a tuple of a family and a size |
| [nest-in-a-sum.cases.toml](../nest-in-a-sum.cases.toml) | nest | positive, 1 row | inside an expression |
| [chain-family-checked.cases.toml](../chain-family-checked.cases.toml) | chain | positive, 1 row | its family feeds the next call |
| [places-in-functions-lambdas-arms-and-tasks.cases.toml](../places-in-functions-lambdas-arms-and-tasks.cases.toml) | places | positive, 2 rows | in a function, a lambda, a `match` arm and a task |
| [mix-with-records-and-optionals.cases.toml](../mix-with-records-and-optionals.cases.toml) | mix | positive, 1 row | with records, `if` and optionals |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [misuse-needs-system.cases.toml](../misuse-needs-system.cases.toml) | misuse | negative, 1 row | called where `System` isn't listed |
| [recipes-a-settings-screens-default-font](recipes-a-settings-screens-default-font.kav) | recipes | positive | a settings screen shows which font the program's text follows by default; under the fake `System` it is Noto Sans at 10 points |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | edges | | it takes nothing, and under `kavach test` it always gives Noto Sans at 10 points (11.5), so there is no edge value to give it |
| n/a | fails | | no contract and no error: it always gives an answer (`[]` or `none` on a machine with no fonts) |
| n/a | stages | | no contract on a value; what differs between stages is only that `kavach test` fakes `System` (11.5) |
