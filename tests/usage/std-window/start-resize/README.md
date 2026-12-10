# std.window.start_resize

`win.start_resize(edge: Edge)` hands a resize from that side or corner to the system, which follows the pointer until the left button is let go. `Edge` is `North`, `South`, `East`, `West` and the four corners. It needs `Window`. macOS does nothing with it. The case is the spec's `pressed`. Spec [14.22.3](../../../../docs/spec/14-standard-library/22-window/03-windows-for-applications.md#borderless-windows).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-pressed-in-the-corner](basic-pressed-in-the-corner.kav) | basic | positive | the spec's `pressed`: the corner resizes, the top moves |
| [conformance: window-edges-name-sides-and-corners](../../../conformance/14-standard-library/window-edges-name-sides-and-corners.kav) | basic | conformance | every `Edge`: already a conformance test, linked, not copied |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments passed by name |
| [layout-over-lines.cases.toml](../layout-over-lines.cases.toml) | layout | positive, 1 row | written over lines, with comments and spaces |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | values from variables, expressions, calls and collections |
| [types-every-type.cases.toml](../types-every-type.cases.toml) | types | positive, 8 rows | every type it takes or gives |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside other expressions, or with calls nested in it |
| [places-calls-in-functions-loops-and-tasks.cases.toml](../places-calls-in-functions-loops-and-tasks.cases.toml) | places | positive, 6 rows | in a function, a loop, an `if`, a `match` arm, a lambda and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with control flow, optionals, records, lambdas and errors |
| [misuse-needs-capability.cases.toml](../misuse-needs-capability.cases.toml) | misuse | negative, 1 row | called where its capability isn't listed |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [recipes-a-borderless-window-frame](recipes-a-borderless-window-frame.kav) | recipes | positive | a small real task |
| n/a | chain | | it gives nothing to chain from |
| n/a | edges | | nothing to read back: it has no getter, and the fake window shows nothing (11.5) |
| n/a | fails | | the spec gives it no contract and no error, so correct code can't make it fail |
| n/a | stages | | it has no contract on a value, so a value known while compiling and one worked out while running give the same; a real window is never opened here, only `kavach test`'s fake (11.8) |
