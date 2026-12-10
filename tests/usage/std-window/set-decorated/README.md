# std.window.set_decorated

`win.set_decorated(on)` says whether the system draws the window's title bar and border; `window.open` takes it as `decorated: Bool = true`, and `false` makes a borderless window. It needs `Window`. Spec [14.22.3](../../../../docs/spec/14-standard-library/22-window/03-windows-for-applications.md#borderless-windows).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-border-given-back](basic-border-given-back.kav) | basic | positive | borderless, then bordered; the inside keeps its size |
| [conformance: window-borderless-windows-can-get-a-border-back](../../../conformance/14-standard-library/window-borderless-windows-can-get-a-border-back.kav) | basic | conformance | on a real window: already a conformance test, linked, not copied |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments passed by name |
| [layout-over-lines.cases.toml](../layout-over-lines.cases.toml) | layout | positive, 1 row | written over lines, with comments and spaces |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | values from variables, expressions, calls and collections |
| [types-every-type.cases.toml](../types-every-type.cases.toml) | types | positive, 1 row | every type it takes or gives |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside other expressions, or with calls nested in it |
| [places-calls-in-functions-loops-and-tasks.cases.toml](../places-calls-in-functions-loops-and-tasks.cases.toml) | places | positive, 6 rows | in a function, a loop, an `if`, a `match` arm, a lambda and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with control flow, optionals, records, lambdas and errors |
| [misuse-needs-capability.cases.toml](../misuse-needs-capability.cases.toml) | misuse | negative, 1 row | called where its capability isn't listed |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [recipes-a-palette-beside-the-editor](../open/recipes-a-palette-beside-the-editor.kav) | recipes | positive | a small real task that uses it |
| n/a | chain | | it gives nothing to chain from |
| n/a | edges | | nothing to read back: it has no getter, and the fake window shows nothing (11.5) |
| n/a | fails | | the spec gives it no contract and no error, so correct code can't make it fail |
| n/a | stages | | it has no contract on a value, so a value known while compiling and one worked out while running give the same; a real window is never opened here, only `kavach test`'s fake (11.8) |
