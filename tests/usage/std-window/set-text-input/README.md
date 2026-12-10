# std.window.set_text_input

`win.set_text_input(on)` lets input methods (IME) compose text in the window: while a person composes, `Composing(text, from, to)` events come, an empty one when it ends, and `Text` gives what was typed. Off at first, so a game's keys never open an input method. It needs `Input`. Spec [14.22.2](../../../../docs/spec/14-standard-library/22-window/02-text-input.md), [14.22](../../../../docs/spec/14-standard-library/22-window/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-composed-then-typed](basic-composed-then-typed.kav) | basic | positive | scripted composing, its end, then the text |
| [conformance: window-text-input-needs-input](../../../conformance/14-standard-library/window-text-input-needs-input.kav) | misuse | conformance | a function with only `Window`: already a conformance test, linked, not copied |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments passed by name |
| [layout-over-lines.cases.toml](../layout-over-lines.cases.toml) | layout | positive, 1 row | written over lines, with comments and spaces |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | values from variables, expressions, calls and collections |
| [types-every-type.cases.toml](../types-every-type.cases.toml) | types | positive, 1 row | every type it takes or gives |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside other expressions, or with calls nested in it |
| [places-calls-in-functions-loops-and-tasks.cases.toml](../places-calls-in-functions-loops-and-tasks.cases.toml) | places | positive, 6 rows | in a function, a loop, an `if`, a `match` arm, a lambda and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with control flow, optionals, records, lambdas and errors |
| [misuse-needs-capability.cases.toml](../misuse-needs-capability.cases.toml) | misuse | negative, 1 row | called where its capability isn't listed |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [recipes-a-one-line-text-box](recipes-a-one-line-text-box.kav) | recipes | positive | a small real task |
| n/a | chain | | it gives nothing to chain from |
| n/a | edges | | nothing to read back: it has no getter, and the fake window shows nothing (11.5) |
| n/a | fails | | the spec gives it no contract and no error, so correct code can't make it fail |
| n/a | stages | | it has no contract on a value, so a value known while compiling and one worked out while running give the same; a real window is never opened here, only `kavach test`'s fake (11.8) |
