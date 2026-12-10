# std.input.Pad.rumble

`pad.rumble(strong, weak, millis)` makes a gamepad vibrate for `millis` milliseconds (0 to 60,000): its strong (low) motor at `strong` and its weak (high) one at `weak`, each from 0 to 1. A number outside its range breaks the `require`, so it panics. Nothing happens for a pad that is gone or can't rumble, and under `kavach test` it does nothing. It needs `Input`. Spec [14.26](../../../../docs/spec/14-standard-library/26-input.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-fake-does-nothing](basic-fake-does-nothing.kav) | basic | positive | a pad made by hand, rumbled under `with Input = fake` |
| [conformance: rumble-outside-its-range-panics](../../../conformance/14-standard-library/rumble-outside-its-range-panics.kav) | fails | failure | `strong` past 1: already a conformance test, linked, not copied |
| [conformance: rumbling-a-gone-pad-does-nothing](../../../conformance/14-standard-library/rumbling-a-gone-pad-does-nothing.kav) | edges | conformance | a pad that is gone: already a conformance test, linked, not copied |
| [conformance: rumbling-a-pad-needs-input](../../../conformance/14-standard-library/rumbling-a-pad-needs-input.kav) | misuse | negative | already a conformance test, linked, not copied |
| [forms-each-way-to-read.cases.toml](../forms-each-way-to-read.cases.toml) | forms | positive, 1 row | each way to write it |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 1 row | the types it takes and gives, written out |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 2 rows | in a function, a lambda, a loop, a `match` arm and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with optionals, dicts, `if let`, `if` and `while` |
| [edges-scripted-pads.cases.toml](../edges-scripted-pads.cases.toml) | edges | positive, 2 rows | a pad gone, one never connected, the order of numbers, a button let go, the range's ends |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 2 rows | arguments missing, extra or of the wrong type |
| [fails-rumble-out-of-range.cases.toml](../fails-rumble-out-of-range.cases.toml) | fails | failure, 4 rows | a value outside its range worked out while running: a panic |
| [stages-rumble-known-while-compiling.cases.toml](../stages-rumble-known-while-compiling.cases.toml) | stages | negative, 3 rows | a value written in the code outside its range: refused while compiling |
| [recipes-shake-harder-for-bigger-hits](recipes-shake-harder-for-bigger-hits.kav) | recipes | positive | a game rumbles the pad harder for a bigger hit, capped at full strength, so `rumble`'s range is never broken |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | nest, chain | | it gives nothing, so it is neither inside an expression nor has a result to chain from |
