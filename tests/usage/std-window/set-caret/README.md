# std.window.set_caret

`win.set_caret(x, y, width, height)` says where the text being typed is, in pixels from the window's top left, so an input method shows its list of choices beside it. It is said again when the caret moves. It needs `Input`. Spec [14.22](../../../../docs/spec/14-standard-library/22-window/README.md), [14.22.2](../../../../docs/spec/14-standard-library/22-window/02-text-input.md).

The table of 14.22 doesn't give the four numbers' type; 14.22.8 says an `AccessNode`'s `bounds`, four `Float`s, are taken "as `set_caret` takes them", so the case passes `Float`s.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-caret-follows-the-composing-text](basic-caret-follows-the-composing-text.kav) | basic | positive | the caret placed from a scripted `Composing` event |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments passed by name |
| [layout-over-lines.cases.toml](../layout-over-lines.cases.toml) | layout | positive, 1 row | written over lines, with comments and spaces |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | values from variables, expressions, calls and collections |
| [types-every-type.cases.toml](../types-every-type.cases.toml) | types | positive, 1 row | every type it takes or gives |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside other expressions, or with calls nested in it |
| [places-calls-in-functions-loops-and-tasks.cases.toml](../places-calls-in-functions-loops-and-tasks.cases.toml) | places | positive, 6 rows | in a function, a loop, an `if`, a `match` arm, a lambda and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with control flow, optionals, records, lambdas and errors |
| [edges-limits-and-closed-windows.cases.toml](../edges-limits-and-closed-windows.cases.toml) | edges | positive, 1 row | edge values, and a closed window |
| [misuse-needs-capability.cases.toml](../misuse-needs-capability.cases.toml) | misuse | negative, 1 row | called where its capability isn't listed |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [recipes-a-one-line-text-box](../set-text-input/recipes-a-one-line-text-box.kav) | recipes | positive | a small real task that uses it |
| n/a | chain | | it gives nothing to chain from |
| n/a | fails | | the spec gives it no contract and no error, so correct code can't make it fail |
| n/a | stages | | it has no contract on a value, so a value known while compiling and one worked out while running give the same; a real window is never opened here, only `kavach test`'s fake (11.8) |
