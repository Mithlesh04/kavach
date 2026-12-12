# std.window.set_caret

`win.set_caret(x, y, width, height)` says where the text being typed is, in pixels from the window's top left, so an input method shows its list of choices beside it. It is said again when the caret moves. It needs `Input`. Spec [14.22](../../../../docs/spec/14-standard-library/22-window/README.md), [14.22.2](../../../../docs/spec/14-standard-library/22-window/02-text-input.md).

The table of 14.22 doesn't give the four numbers' type; 14.22.8 says an `AccessNode`'s `bounds`, four `Float`s, are taken "as `set_caret` takes them", so the case passes `Float`s.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-caret-follows-the-composing-text](basic-caret-follows-the-composing-text.kav) | basic | positive | the caret placed from a scripted `Composing` event |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.window` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
