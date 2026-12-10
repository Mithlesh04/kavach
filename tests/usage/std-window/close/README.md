# std.window.close

`win.close()` closes the window; a window is closed anyway when its last holder ends. After it, the window has no events left to give, and its size is `(0, 0)`. Spec [14.22](../../../../docs/spec/14-standard-library/22-window/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-no-events-left](basic-no-events-left.kav) | basic | positive | no events and no size after `close()` |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
