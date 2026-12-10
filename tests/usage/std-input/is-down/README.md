# std.input.is_down

`pad.is_down(button) -> Bool` tells whether the button, named by its place in the standard layout, is held now. A `Pad` is a record (`id`, `name`, `buttons` held now, `left`, `right`, `left_trigger`, `right_trigger`, `gyro`), so a program can make one by hand. Spec [14.26](../../../../docs/spec/14-standard-library/26-input.md).

| Case | Category | Check | About |
|---|---|---|---|
| [inputs-button-from-a-variable](inputs-button-from-a-variable.kav) | inputs | positive | names from a loop's variable |
| [nest-in-a-condition](nest-in-a-condition.kav) | nest | positive | two calls in one condition; a pad changed with `with` |
| [edges-no-buttons-held](edges-no-buttons-held.kav) | edges | positive | nothing held, an empty name |
| [edges-a-name-that-is-no-button](edges-a-name-that-is-no-button.kav) | edges | positive | `"Jump"` gives `false` |
| [misuse-button-is-a-name](misuse-button-is-a-name.kav) | misuse | negative | a number for a button |
| [conformance: a-pad-button-is-down-while-held](../../../conformance/14-standard-library/README.md) | basic | conformance | held and not held, and a trigger: already a conformance test, linked, not copied |
| n/a | chain | | it gives a `Bool` |
| [forms-each-way-to-read.cases.toml](../forms-each-way-to-read.cases.toml) | forms | positive, 1 row | each way to write it |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 1 row | the types it takes and gives, written out |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 2 rows | in a function, a lambda, a loop, a `match` arm and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 2 rows | with optionals, dicts, `if let`, `if` and `while` |
| [edges-scripted-pads.cases.toml](../edges-scripted-pads.cases.toml) | edges | positive, 1 row | a pad gone, one never connected, the order of numbers, a button let go, the range's ends |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 2 rows | arguments missing, extra or of the wrong type |
| [recipes-jump-once-per-press](recipes-jump-once-per-press.kav) | recipes | positive | a game jumps once when South goes down, not every frame it is held: it compares this frame's state with the last |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | fails | | no contract and no error: a machine where pads can't be read has none, which is not an error (14.26), and an unknown name is `false` |
| n/a | stages | | no contract on a value, so a value known while compiling and one worked out while running give the same |
