# std.input.pads

`input.pads() -> [Pad]` gives the gamepads connected now, by their numbers, for a game loop that reads them once a frame. It needs `Input`. A machine where gamepads can't be read has none; under a test, `with Input = fake` gives none. Spec [14.26](../../../../docs/spec/14-standard-library/26-input.md), [11.8](../../../../docs/spec/11-testing/08-hand-written-tests.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-fake-has-no-pads](basic-fake-has-no-pads.kav) | basic | positive | `[]` under `with Input = fake` |
| [chain-steer-with-the-first-pad](chain-steer-with-the-first-pad.kav) | chain | positive | a frame's steering with no pad |
| [misuse-needs-input](misuse-needs-input.kav) | misuse | negative | a function that lists only `Window` |
| n/a | inputs | | it takes no arguments |
| [forms-each-way-to-read.cases.toml](../forms-each-way-to-read.cases.toml) | forms | positive, 3 rows | each way to write it |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 4 rows | the types it takes and gives, written out |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 2 rows | inside another expression |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 3 rows | in a function, a lambda, a loop, a `match` arm and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 2 rows | with optionals, dicts, `if let`, `if` and `while` |
| [edges-scripted-pads.cases.toml](../edges-scripted-pads.cases.toml) | edges | positive, 4 rows | a pad gone, one never connected, the order of numbers, a button let go, the range's ends |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [recipes-steer-a-ship-each-frame](recipes-steer-a-ship-each-frame.kav) | recipes | positive | a game moves its ship by the first pad's left stick each frame; the test scripts the stick pushed fully right |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | fails | | no contract and no error: a machine where pads can't be read has none, which is not an error (14.26), and an unknown name is `false` |
| n/a | stages | | no contract on a value, so a value known while compiling and one worked out while running give the same |
