# std.window.set_position

`win.set_position(x, y)` moves the window there; a `Moved` event follows. On Wayland it does nothing. Spec [14.22.3](../../../../docs/spec/14-standard-library/22-window/03-windows-for-applications.md), [11.5](../../../../docs/spec/11-testing.md#115-capabilities-are-faked-automatically).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-moved-follows](basic-moved-follows.kav) | basic | positive | read back, and one event follows |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
