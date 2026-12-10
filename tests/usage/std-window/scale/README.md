# std.window.scale

`win.scale() -> Float` gives how many pixels make one point on the window's screen: `2.0` on most high-DPI screens, and 1 on the fake window. Spec [14.22](../../../../docs/spec/14-standard-library/22-window/README.md), [11.5](../../../../docs/spec/11-testing.md#115-capabilities-are-faked-automatically).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-one-on-the-fake-window](basic-one-on-the-fake-window.kav) | basic | positive | 1 on the fake window |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
