# std.font.fallback

`font.fallback(text) -> InstalledFont?` gives an installed font with a glyph for each character of `text` (spaces and controls aside), or `none`: the families each system's own text falls back to first, then the rest. `installed.load() -> Font ! FontError` reads the font from its file, with no `Fs.read`. Both need `System`. Spec [14.31.1](../../../../docs/spec/14-standard-library/31-font.md#14311-installed-fonts).

What is installed depends on the machine, so the case says `Needs: machine` and prints only what holds on every machine.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-load-and-shape](basic-load-and-shape.kav) | basic | positive | found, loaded and shaped, or none on a machine with no fonts |
| [conformance: font-installed-fonts-and-fallback](../../../conformance/14-standard-library/font-installed-fonts-and-fallback.kav) | basic | conformance | the fallback is installed and loads: already a conformance test, linked, not copied |
| n/a | forms, inputs, nest, chain, edges, misuse, fails, stages | | `std.font` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
