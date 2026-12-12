# std.font.system_ui

`font.system_ui() -> (family: String, size: Float)` gives the family the system draws its own windows' text in, and its size in points: `Segoe UI` at 9 on Windows by default, `Sans` at 10 where the system doesn't say. A point is 4/3 of a pixel at scale 1. The family is a name, which may not be installed. It needs `System`. Under a fake `System` it is `(family: "Noto Sans", size: 10.0)`. Spec [14.31.2](../../../../docs/spec/14-standard-library/31-font.md#14312-the-systems-fonts).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-pixels-for-the-interface-text](basic-pixels-for-the-interface-text.kav) | basic | positive | the text's height in pixels at scale 1.5 |
| [conformance: font-system-fonts-are-fake-under-test](../../../conformance/14-standard-library/font-system-fonts-are-fake-under-test.kav) | basic | conformance | the fake's two fonts: already a conformance test, linked, not copied |
| [conformance: font-system-fonts-have-a-family-and-a-size](../../../conformance/14-standard-library/font-system-fonts-have-a-family-and-a-size.kav) | basic | conformance | the machine's, a family and a size above 0 |
| [conformance: font-system-fonts-need-system](../../../conformance/14-standard-library/font-system-fonts-need-system.kav) | misuse | conformance | without `uses System` |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.font` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
