# std.window.size

`win.size() -> (width: Int, height: Int)` gives the inside of the window, in pixels; `(0, 0)` once `close()` was called. The fake window has the size it was opened with. Spec [14.22](../../../../docs/spec/14-standard-library/22-window/README.md), [11.5](../../../../docs/spec/11-testing.md#115-capabilities-are-faked-automatically).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-size-asked-then-zero-after-close](basic-the-size-asked-then-zero-after-close.kav) | basic | positive | the size asked, then `(0, 0)` after `close()` |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
