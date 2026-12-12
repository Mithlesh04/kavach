# std.window.set_text_input

`win.set_text_input(on)` lets input methods (IME) compose text in the window: while a person composes, `Composing(text, from, to)` events come, an empty one when it ends, and `Text` gives what was typed. Off at first, so a game's keys never open an input method. It needs `Input`. Spec [14.22.2](../../../../docs/spec/14-standard-library/22-window/02-text-input.md), [14.22](../../../../docs/spec/14-standard-library/22-window/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-composed-then-typed](basic-composed-then-typed.kav) | basic | positive | scripted composing, its end, then the text |
| [conformance: window-text-input-needs-input](../../../conformance/14-standard-library/window-text-input-needs-input.kav) | misuse | conformance | a function with only `Window`: already a conformance test, linked, not copied |
| n/a | inputs, nest, chain, edges, misuse, fails, stages | | `std.window` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | forms, layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
