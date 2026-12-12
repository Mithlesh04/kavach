# std.window.run

`win.run(f)` calls `f(event)` for each event as it comes, until `f` gives `false` or the window closes. It is for programs that only answer events; a game reads `win.poll()` once a frame instead. Spec [14.22](../../../../docs/spec/14-standard-library/22-window/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-escape-ends-run](basic-escape-ends-run.kav) | basic | positive | the spec's Escape key ends `run`, and the next event is left |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.window` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
