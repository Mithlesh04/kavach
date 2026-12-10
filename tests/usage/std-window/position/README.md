# std.window.position

`win.position() -> (x: Int, y: Int)` gives where the window's outer top-left corner is, in pixels on the desktop; `(0, 0)` where the system doesn't say (Wayland), and once `close()` was called. Spec [14.22.3](../../../../docs/spec/14-standard-library/22-window/03-windows-for-applications.md), [11.5](../../../../docs/spec/11-testing.md#115-capabilities-are-faked-automatically).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-where-set-position-put-it](basic-where-set-position-put-it.kav) | basic | positive | where `set_position` put it, then `(0, 0)` after `close()` |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
