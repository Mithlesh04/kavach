# std.window.set_menu

`win.set_menu(items: [MenuItem]) ! WindowError` gives the window the system's menu bar, in place of the one before; `set_menu([])` takes it away. `MenuItem` is `Item(id:, label:, shortcut:, enabled:, checked:)`, `Submenu(label:, items:, enabled:)` or `Separator`. A pick comes as `Event.MenuChosen(id)`. The program keeps the menu's state and sets it again. It needs `Window`. Linux and macOS have no menus yet, and fail with `WindowError.Unavailable`. Spec [14.22.9](../../../../docs/spec/14-standard-library/22-window/09-menus.md).

The case runs under the fake window, which accepts the menu and shows nothing (11.8).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-menu-from-the-programs-state](basic-menu-from-the-programs-state.kav) | basic | positive | a menu made from the editor's state, set again after a scripted pick |
| [conformance: window-menu-chosen-comes-as-scripted](../../../conformance/14-standard-library/window-menu-chosen-comes-as-scripted.kav) | basic | conformance | scripted picks come in order: already a conformance test, linked, not copied |
| [conformance: window-menus-fake-shows-nothing](../../../conformance/14-standard-library/window-menus-fake-shows-nothing.kav) | basic | conformance | every kind of item, an empty bar, a closed window |
| [conformance: window-menu-shortcut-is-checked](../../../conformance/14-standard-library/window-menu-shortcut-is-checked.kav) | fails | conformance | `Ctrl+S` breaks the contract |
| [conformance: window-menus-need-window](../../../conformance/14-standard-library/window-menus-need-window.kav) | misuse | conformance | without `uses Window` |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments passed by name |
| [layout-over-lines.cases.toml](../layout-over-lines.cases.toml) | layout | positive, 1 row | written over lines, with comments and spaces |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | values from variables, expressions, calls and collections |
| [types-every-type.cases.toml](../types-every-type.cases.toml) | types | positive, 3 rows | every type it takes or gives |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside other expressions, or with calls nested in it |
| [places-calls-in-functions-loops-and-tasks.cases.toml](../places-calls-in-functions-loops-and-tasks.cases.toml) | places | positive, 5 rows | in a function, a loop, an `if`, a `match` arm, a lambda and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with control flow, optionals, records, lambdas and errors |
| [edges-limits-and-closed-windows.cases.toml](../edges-limits-and-closed-windows.cases.toml) | edges | positive, 3 rows | edge values, and a closed window |
| [misuse-needs-capability.cases.toml](../misuse-needs-capability.cases.toml) | misuse | negative, 1 row | called where its capability isn't listed |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [fails-contracts-broken-while-running.cases.toml](../fails-contracts-broken-while-running.cases.toml) | fails | failure, 5 rows | contracts broken by values worked out while running |
| [recipes-an-editor-menu-and-its-commands](recipes-an-editor-menu-and-its-commands.kav) | recipes | positive | a small real task |
| [stages-found-only-while-running.cases.toml](../stages-found-only-while-running.cases.toml) | stages | failure, 1 row | a mistake written in the code that is found only while running |
| n/a | chain | | it gives nothing to chain from |
