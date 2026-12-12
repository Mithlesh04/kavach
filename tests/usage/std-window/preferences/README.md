# std.window.preferences

`window.preferences() -> Preferences` reads what the person chose for their desktop: `theme` (`Theme.Light` or `Theme.Dark`), `accent` (three `Float`s from 0 to 1), `high_contrast`, `reduced_motion` and `text_scale`, and for text boxes `caret_blink_ms`, `wheel_lines`, `double_click_ms` and `double_click_distance`, with defaults. It needs `Window`. Under `with Window = fake` it gives the defaults. Spec [14.22.4](../../../../docs/spec/14-standard-library/22-window/04-desktop-preferences.md), [11.5](../../../../docs/spec/11-testing.md#115-capabilities-are-faked-automatically).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-fake-defaults](basic-fake-defaults.kav) | basic | positive | each default field |
| [basic-clicks-caret-and-wheel](basic-clicks-caret-and-wheel.kav) | basic | positive | a double click, the caret's blink and the wheel from the fake's defaults |
| [conformance: window-preferences-made-without-the-input-fields](../../../conformance/14-standard-library/window-preferences-made-without-the-input-fields.kav) | basic | conformance | the four new fields' defaults in a record made by hand: already a conformance test, linked, not copied |
| [chain-text-size-from-scale](chain-text-size-from-scale.kav) | chain | positive | text size and colours worked out from them |
| [misuse-theme-is-not-text](misuse-theme-is-not-text.kav) | misuse | negative | `theme == "Dark"` |
| n/a | inputs, nest, edges | | it takes no arguments; a real desktop's choice depends on the machine |
| n/a | forms, layout, types, places, mix, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
