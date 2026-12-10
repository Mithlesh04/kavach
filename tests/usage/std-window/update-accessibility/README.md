# std.window.update_accessibility

`win.update_accessibility(nodes: [AccessNode])` changes a window's accessibility tree: each node given takes the place of the node with its `id`, whole, or is new. A node is taken away by giving its parent without it. Before `set_accessibility` it is a panic. It needs `Window`. Spec [14.22.8](../../../../docs/spec/14-standard-library/22-window/08-accessibility.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-slider-moved-by-a-screen-reader](basic-a-slider-moved-by-a-screen-reader.kav) | basic | positive | a scripted `Increment` answered with the slider's new value |
| [conformance: window-access-tree-is-kept](../../../conformance/14-standard-library/window-access-tree-is-kept.kav) | basic | conformance | nodes added, replaced and left out, `Focused` moved: already a conformance test, linked, not copied |
| [conformance: window-access-update-before-set-panics](../../../conformance/14-standard-library/window-access-update-before-set-panics.kav) | fails | conformance | an update before any tree |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments passed by name |
| [layout-over-lines.cases.toml](../layout-over-lines.cases.toml) | layout | positive, 1 row | written over lines, with comments and spaces |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | values from variables, expressions, calls and collections |
| [types-every-type.cases.toml](../types-every-type.cases.toml) | types | positive, 1 row | every type it takes or gives |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside other expressions, or with calls nested in it |
| [places-calls-in-functions-loops-and-tasks.cases.toml](../places-calls-in-functions-loops-and-tasks.cases.toml) | places | positive, 5 rows | in a function, a loop, an `if`, a `match` arm, a lambda and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with control flow, optionals, records, lambdas and errors |
| [edges-limits-and-closed-windows.cases.toml](../edges-limits-and-closed-windows.cases.toml) | edges | positive, 2 rows | edge values, and a closed window |
| [misuse-needs-capability.cases.toml](../misuse-needs-capability.cases.toml) | misuse | negative, 1 row | called where its capability isn't listed |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [fails-contracts-broken-while-running.cases.toml](../fails-contracts-broken-while-running.cases.toml) | fails | failure, 3 rows | contracts broken by values worked out while running |
| [recipes-a-dialog-screen-readers-can-use](../set-accessibility/recipes-a-dialog-screen-readers-can-use.kav) | recipes | positive | a small real task that uses it |
| [stages-found-only-while-running.cases.toml](../stages-found-only-while-running.cases.toml) | stages | failure, 1 row | a mistake written in the code that is found only while running |
| n/a | chain | | it gives nothing to chain from |
