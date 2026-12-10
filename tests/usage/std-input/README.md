# std-input

Usage tests for `std.input` ([spec 14.26](../../../docs/spec/14-standard-library/26-input.md)): gamepads. Cases use pads made by hand, the button list, or `with Input = fake` under `kavach test`, so no real gamepad is read.

| Item | Covers | Cases |
|---|---|---|
| [buttons](buttons/README.md) | `input.buttons` | 5 |
| [pads](pads/README.md) | `input.pads` | 4 |
| [is-down](is-down/README.md) | `pad.is_down`, `Pad` | 6 |
| [rumble](rumble/README.md) | `pad.rumble` | 2 |
| [edges-scripted-pads.cases.toml](edges-scripted-pads.cases.toml) | edges | 7 | a pad gone, one never connected, the order of numbers, a button let go, the range's ends |
| [fails-rumble-out-of-range.cases.toml](fails-rumble-out-of-range.cases.toml) | fails | 4 | a value outside its range worked out while running: a panic |
| [forms-each-way-to-read.cases.toml](forms-each-way-to-read.cases.toml) | forms | 5 | each way to write it |
| [inputs-values-from-elsewhere.cases.toml](inputs-values-from-elsewhere.cases.toml) | inputs | 2 | arguments from variables, expressions and calls |
| [misuse-wrong-arguments.cases.toml](misuse-wrong-arguments.cases.toml) | misuse | 6 | arguments missing, extra or of the wrong type |
| [mix-with-other-features.cases.toml](mix-with-other-features.cases.toml) | mix | 6 | with optionals, dicts, `if let`, `if` and `while` |
| [nest-inside-expressions.cases.toml](nest-inside-expressions.cases.toml) | nest | 3 | inside another expression |
| [places-where-it-may-appear.cases.toml](places-where-it-may-appear.cases.toml) | places | 9 | in a function, a lambda, a loop, a `match` arm and a task |
| [stages-rumble-known-while-compiling.cases.toml](stages-rumble-known-while-compiling.cases.toml) | stages | 3 | a value written in the code outside its range: refused while compiling |
| [types-each-type.cases.toml](types-each-type.cases.toml) | types | 7 | the types it takes and gives, written out |
