# std.window.monitors

`window.monitors() -> [Monitor]` gives the screens connected to the machine, the main one first, so a program can place a window before it opens one. A `Monitor` has `name`, `x`, `y`, `width`, `height`, `scale`, `main`, `work` (the part the task bar leaves free) and `refresh_hz`. It needs `Window`, and gives `[]` where the system shows no windows. The fake window has two monitors. Spec [14.22.3](../../../../docs/spec/14-standard-library/22-window/03-windows-for-applications.md#monitors), [11.5](../../../../docs/spec/11-testing/05-capabilities-are-faked.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-fake-monitor](basic-fake-monitor.kav) | basic | positive | the two fake monitors, field by field |
| [chain-centre-a-window](chain-centre-a-window.kav) | chain | positive | the main monitor places a window |
| [basic-centre-in-the-work-area](basic-centre-in-the-work-area.kav) | basic | positive | a window centred in the main monitor's work area |
| [basic-fastest-refresh-rate](basic-fastest-refresh-rate.kav) | basic | positive | the monitor of the highest `refresh_hz` |
| [misuse-needs-window](misuse-needs-window.kav) | misuse | negative | a `pub` function without `uses Window` |
| n/a | inputs, nest, edges | | it takes no arguments; real monitors depend on the machine |
| n/a | forms, layout, types, places, mix, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
