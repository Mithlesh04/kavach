# std.window.monitors

`window.monitors() -> [Monitor]` gives the screens connected to the machine, the main one first, so a program can place a window before it opens one. A `Monitor` has `name`, `x`, `y`, `width`, `height`, `scale` and `main`. It needs `Window`, and gives `[]` where the system shows no windows. The fake window has one monitor. Spec [14.22.3](../../../../docs/spec/14-standard-library/22-window/03-windows-for-applications.md#monitors), [11.5](../../../../docs/spec/11-testing.md#115-capabilities-are-faked-automatically).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-fake-monitor](basic-fake-monitor.kav) | basic | positive | the fake monitor, field by field |
| [chain-centre-a-window](chain-centre-a-window.kav) | chain | positive | the main monitor places a window |
| [misuse-needs-window](misuse-needs-window.kav) | misuse | negative | a `pub` function without `uses Window` |
| n/a | inputs, nest, edges | | it takes no arguments; real monitors depend on the machine |
