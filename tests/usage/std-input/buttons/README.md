# std.input.buttons

`input.buttons() -> [String]` gives the buttons of the standard gamepad layout, named by their place, not by the letter printed on them: `South`, `East`, `North`, `West`, `LeftBumper`, `RightBumper`, `LeftTrigger`, `RightTrigger`, `Select`, `Start`, `Mode`, `LeftStick`, `RightStick`, `DPadUp`, `DPadDown`, `DPadLeft` and `DPadRight`. always in that order. It reads no device. Spec [14.26](../../../../docs/spec/14-standard-library/26-input.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-seventeen-by-place](basic-seventeen-by-place.kav) | basic | positive | 17 names, `South` among them |
| [chain-filter-the-dpad](chain-filter-the-dpad.kav) | chain | positive | the four d-pad buttons |
| [edges-the-order-is-fixed](edges-the-order-is-fixed.kav) | edges | positive | the whole list, in the spec's order |
| [misuse-is-a-list](misuse-is-a-list.kav) | misuse | negative | kept in a `String` |
| n/a | inputs | | it takes no arguments |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 1 row | the types it takes and gives, written out |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside another expression |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 2 rows | in a function, a lambda, a loop, a `match` arm and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with optionals, dicts, `if let`, `if` and `while` |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [recipes-a-controls-screen](recipes-a-controls-screen.kav) | recipes | positive | a controls screen lists the buttons held on the first pad, in the layout's order, as one line |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | fails | | no contract and no error: a machine where pads can't be read has none, which is not an error (14.26), and an unknown name is `false` |
| n/a | stages | | no contract on a value, so a value known while compiling and one worked out while running give the same |
| n/a | forms | | one form only: it takes no arguments |
