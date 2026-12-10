# std.window.set_accessibility

`win.set_accessibility(tree: [AccessNode])` tells screen readers what is in a window the program draws itself: a tree of nodes, the first its root. An `AccessNode` has an `id`, a `role` (`AccessRole`), and a `name`, `value`, `states` (`[AccessState]`), `children` (ids) and `bounds` with defaults. A broken tree, or two `Focused` nodes, is a panic. It needs `Window`. Spec [14.22.8](../../../../docs/spec/14-standard-library/22-window/08-accessibility.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-form-read-in-order](basic-a-form-read-in-order.kav) | basic | positive | a dialog's field, check box and button, read back |
| [conformance: window-access-tree-is-kept](../../../conformance/14-standard-library/window-access-tree-is-kept.kav) | basic | conformance | the tree kept, changed and read back: already a conformance test, linked, not copied |
| [conformance: window-access-node-defaults](../../../conformance/14-standard-library/window-access-node-defaults.kav) | basic | conformance | a node's defaults |
| [conformance: window-access-broken-tree-panics](../../../conformance/14-standard-library/window-access-broken-tree-panics.kav) | fails | conformance | a child not in the tree |
| [conformance: window-access-two-focused-panics](../../../conformance/14-standard-library/window-access-two-focused-panics.kav) | fails | conformance | two `Focused` nodes |
| [conformance: window-access-needs-window](../../../conformance/14-standard-library/window-access-needs-window.kav) | misuse | conformance | without `uses Window` |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments passed by name |
| [layout-over-lines.cases.toml](../layout-over-lines.cases.toml) | layout | positive, 1 row | written over lines, with comments and spaces |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | values from variables, expressions, calls and collections |
| [types-every-type.cases.toml](../types-every-type.cases.toml) | types | positive, 33 rows | every type it takes or gives |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside other expressions, or with calls nested in it |
| [places-calls-in-functions-loops-and-tasks.cases.toml](../places-calls-in-functions-loops-and-tasks.cases.toml) | places | positive, 6 rows | in a function, a loop, an `if`, a `match` arm, a lambda and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with control flow, optionals, records, lambdas and errors |
| [edges-limits-and-closed-windows.cases.toml](../edges-limits-and-closed-windows.cases.toml) | edges | positive, 3 rows | edge values, and a closed window |
| [misuse-needs-capability.cases.toml](../misuse-needs-capability.cases.toml) | misuse | negative, 1 row | called where its capability isn't listed |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [fails-contracts-broken-while-running.cases.toml](../fails-contracts-broken-while-running.cases.toml) | fails | failure, 5 rows | contracts broken by values worked out while running |
| [recipes-a-dialog-screen-readers-can-use](recipes-a-dialog-screen-readers-can-use.kav) | recipes | positive | a small real task |
| [stages-found-only-while-running.cases.toml](../stages-found-only-while-running.cases.toml) | stages | failure, 1 row | a mistake written in the code that is found only while running |
| n/a | chain | | it gives nothing to chain from |
