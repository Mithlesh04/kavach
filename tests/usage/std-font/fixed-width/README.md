# std.font.fixed_width

`font.fixed_width() -> (family: String, size: Float)` gives the fixed-width family for code and terminals, and its size in points: `Consolas` on Windows, `Monospace` on Linux, each at the interface font's size. It needs `System`. Under a fake `System` it is `(family: "Noto Sans Mono", size: 10.0)`. Spec [14.31.2](../../../../docs/spec/14-standard-library/31-font.md#14312-the-systems-fonts).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-code-editors-font-label](basic-a-code-editors-font-label.kav) | basic | positive | a settings label from the family and size |
| [conformance: font-system-fonts-are-fake-under-test](../../../conformance/14-standard-library/font-system-fonts-are-fake-under-test.kav) | basic | conformance | the fake's two fonts: already a conformance test, linked, not copied |
| [conformance: font-system-fonts-have-a-family-and-a-size](../../../conformance/14-standard-library/font-system-fonts-have-a-family-and-a-size.kav) | basic | conformance | the machine's, a family and a size above 0 |
| [conformance: font-system-fonts-need-system](../../../conformance/14-standard-library/font-system-fonts-need-system.kav) | misuse | conformance | without `uses System` |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.font` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
