# std.window.set_size

`win.set_size(width, height)` asks for an inside of that size in pixels, each side at least 1 (less is a contract failure). The system may give another size, to fit the screen or the window's limits; the `Resized` event that follows says what it got. It needs `Window`. Spec [14.22.3](../../../../docs/spec/14-standard-library/22-window/03-windows-for-applications.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-resized-follows](basic-resized-follows.kav) | basic | positive | the size reads back and `Resized` follows |
| [edges-kept-within-max](edges-kept-within-max.kav) | edges | positive | past `max_size`, and 1 by 1 |
| [fails-zero-side](fails-zero-side.kav) | fails | failure | a side of 0 |
| [misuse-needs-window](misuse-needs-window.kav) | misuse | negative | a function with only `Input` |
| n/a | inputs, nest, chain | | it gives nothing; its sizes are plain `Int`s |
| n/a | forms, layout, types, places, mix, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
