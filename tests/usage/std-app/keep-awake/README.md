# std.app.keep_awake

`app.keep_awake(on: Bool)` asks the system not to dim or turn off the screen, or put the machine to sleep, until `keep_awake(false)` or the program's end. The last call wins: calls are not counted. It gives nothing and never fails. It needs `Window`. Under `kavach test` it does nothing. Spec [14.30](../../../../docs/spec/14-standard-library/30-app.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-awake-while-slides-show](basic-awake-while-slides-show.kav) | basic | positive | on before the slides, off after |
| [conformance: app-keep-awake-does-nothing-under-test](../../../conformance/14-standard-library/app-keep-awake-does-nothing-under-test.kav) | basic | conformance | many calls, the last wins: already a conformance test, linked, not copied |
| [conformance: app-keep-awake-needs-window](../../../conformance/14-standard-library/app-keep-awake-needs-window.kav) | misuse | conformance | without `uses Window` |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.app` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
