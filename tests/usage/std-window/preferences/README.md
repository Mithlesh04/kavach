# std.window.preferences

`window.preferences() -> Preferences` reads what the person chose for their desktop: `theme` (`Theme.Light` or `Theme.Dark`), `accent` (three `Float`s from 0 to 1), `high_contrast`, `reduced_motion` and `text_scale`, and for text boxes `caret_blink_ms`, `wheel_lines`, `double_click_ms` and `double_click_distance`, with defaults. It needs `Window`. Under `with Window = fake` it gives the defaults. Spec [14.22.4](../../../../docs/spec/14-standard-library/22-window/04-desktop-preferences.md), [11.5](../../../../docs/spec/11-testing/05-capabilities-are-faked.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-fake-defaults](basic-fake-defaults.kav) | basic | positive | each default field |
| [basic-clicks-caret-and-wheel](basic-clicks-caret-and-wheel.kav) | basic | positive | a double click, the caret's blink and the wheel from the fake's defaults |
| [conformance: window-preferences-made-without-the-input-fields](../../../conformance/14-standard-library/window-preferences-made-without-the-input-fields.kav) | basic | conformance | the four new fields' defaults in a record made by hand: already a conformance test, linked, not copied |
| [chain-text-size-from-scale](chain-text-size-from-scale.kav) | chain | positive | text size and colours worked out from them |
| [misuse-theme-is-not-text](misuse-theme-is-not-text.kav) | misuse | negative | `theme == "Dark"` |
| [layout-over-lines.cases.toml](../layout-over-lines.cases.toml) | layout | positive, 1 row | written over lines, with comments and spaces |
| [types-every-type.cases.toml](../types-every-type.cases.toml) | types | positive, 1 row | every type it takes or gives |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside other expressions, or with calls nested in it |
| [places-module-functions.cases.toml](../places-module-functions.cases.toml) | places | positive, 12 rows | read in a function, a block, an `if`, a task, a loop and a lambda |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with control flow, optionals, records, lambdas and errors |
| [recipes-colours-from-the-desktop](recipes-colours-from-the-desktop.kav) | recipes | positive | a small real task |
| n/a | inputs, edges | | it takes no arguments; a real desktop's choice depends on the machine |
| n/a | forms | | one form only: a method with no arguments (the `_id` functions under it have no signature in the spec) |
| n/a | fails | | the spec gives it no contract and no error, so correct code can't make it fail |
| n/a | stages | | it has no contract on a value, so a value known while compiling and one worked out while running give the same; a real window is never opened here, only `kavach test`'s fake (11.8) |
