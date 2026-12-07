# std.window.preferences

`window.preferences() -> Preferences` reads what the person chose for their desktop: `theme` (`Theme.Light` or `Theme.Dark`), `accent` (three `Float`s from 0 to 1), `high_contrast`, `reduced_motion` and `text_scale`. It needs `Window`. Under `with Window = fake` it gives the defaults. Spec [14.22.4](../../../../docs/spec/14-standard-library/22-window/04-desktop-preferences.md), [11.5](../../../../docs/spec/11-testing.md#115-capabilities-are-faked-automatically).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-fake-defaults](basic-fake-defaults.kav) | basic | positive | each default field |
| [chain-text-size-from-scale](chain-text-size-from-scale.kav) | chain | positive | text size and colours worked out from them |
| [misuse-theme-is-not-text](misuse-theme-is-not-text.kav) | misuse | negative | `theme == "Dark"` |
| n/a | inputs, nest, edges | | it takes no arguments; a real desktop's choice depends on the machine |
