# std.window.show_menu

`win.show_menu(items: [MenuItem], x: Float, y: Float) ! WindowError` opens the system's menu with its top-left corner at `x`, `y`, in pixels from the window's top left, as `MouseMoved` gives them. It gives back at once: a pick comes as `Event.MenuChosen(id)` among the window's events, and a menu closed with no pick gives none. It needs `Window`. Spec [14.22.9](../../../../docs/spec/14-standard-library/22-window/09-menus.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-right-click-opens-a-menu](basic-right-click-opens-a-menu.kav) | basic | positive | a menu at the pointer on a right button's release, its pick a later event |
| [conformance: window-menus-fake-shows-nothing](../../../conformance/14-standard-library/window-menus-fake-shows-nothing.kav) | basic | conformance | an empty menu, a closed window: already a conformance test, linked, not copied |
| [conformance: window-menus-need-window](../../../conformance/14-standard-library/window-menus-need-window.kav) | misuse | conformance | without `uses Window` |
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
| [fails-contracts-broken-while-running.cases.toml](../fails-contracts-broken-while-running.cases.toml) | fails | failure, 2 rows | contracts broken by values worked out while running |
| [recipes-a-right-click-menu-on-a-list](recipes-a-right-click-menu-on-a-list.kav) | recipes | positive | a small real task |
| [stages-found-only-while-running.cases.toml](../stages-found-only-while-running.cases.toml) | stages | failure, 1 row | a mistake written in the code that is found only while running |
| n/a | chain | | it gives nothing to chain from |
