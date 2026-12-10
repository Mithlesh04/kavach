# std.app.tray

`app.tray(icon: Image, tooltip: String) -> Tray ! AppError` shows `icon` in the system's tray until the `Tray` drops; `tray.events(send)` puts each click on it, a `TrayEvent` (`Clicked`, `DoubleClicked` or `RightClicked`), into the sending end of a channel. An icon is at most 256 by 256 pixels. It needs `Window`. Linux and macOS fail with `Unavailable` for now. Under `kavach test` nothing is shown, and `with Window = fake(tray: [...])` scripts the clicks. Spec [14.30](../../../../docs/spec/14-standard-library/30-app.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-double-click-opens-the-inbox](basic-double-click-opens-the-inbox.kav) | basic | positive | scripted clicks answered in order |
| [conformance: app-tray-clicks-come-in-the-order-scripted](../../../conformance/14-standard-library/app-tray-clicks-come-in-the-order-scripted.kav) | basic | conformance | the first tray hears the script, a second nothing: already a conformance test, linked, not copied |
| [conformance: app-tray-icons-are-at-most-256-pixels](../../../conformance/14-standard-library/app-tray-icons-are-at-most-256-pixels.kav) | edges | conformance | 256 pixels a side, and one past |
| [conformance: app-tray-needs-window](../../../conformance/14-standard-library/app-tray-needs-window.kav) | misuse | conformance | without `uses Window` |
| [conformance: app-tray-fake-takes-tray-events](../../../conformance/14-standard-library/app-tray-fake-takes-tray-events.kav) | misuse | conformance | a window's event in `tray:` |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments passed by name |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 1 row | the types it takes and gives, written out |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 1 row | in a function, a lambda, a loop, a `match` arm and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with files, dicts, records, optionals, `catch` and loops |
| [edges-limits.cases.toml](../edges-limits.cases.toml) | edges | positive, 1 row | Unicode and one-letter names, the ends of each limit, nothing scripted |
| [misuse-wrong-arguments-or-capability.cases.toml](../misuse-wrong-arguments-or-capability.cases.toml) | misuse | negative, 1 row | arguments of the wrong type or number, a missing capability, or a secret printed |
| [fails-unavailable-in-a-test.cases.toml](../fails-unavailable-in-a-test.cases.toml) | fails | failure, 1 row | `Unavailable` from a value 14.30 refuses: the test fails |
| [recipes-a-sync-tools-tray-menu](recipes-a-sync-tools-tray-menu.kav) | recipes | positive | a sync tool answers clicks on its tray icon: a click shows its window, a right click its menu; the test scripts the clicks |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | stages | | no contract on a value: every mistake is an error value (`AppError.Unavailable`) found only while running, so a value known while compiling and one worked out while running give the same |
| n/a | nest, chain | | a `Tray` is only held, and its one method, `events`, gives nothing |
