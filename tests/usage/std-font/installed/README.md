# std.font.installed

`font.installed() -> [InstalledFont]` gives the fonts installed on the machine, by family, then style, from the system's font folders. An `InstalledFont` is `family`, `style` and `path`; `installed.load()` reads it as a `Font`. It needs `System`. A machine with no fonts installed, as a container, gives `[]`. Spec [14.31.1](../../../../docs/spec/14-standard-library/31-font.md#14311-installed-fonts).

What is installed depends on the machine, so the case says `Needs: machine` and prints only what holds on every machine.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-families-come-together](basic-families-come-together.kav) | basic | positive | each family's styles come together |
| [conformance: font-installed-fonts-and-fallback](../../../conformance/14-standard-library/font-installed-fonts-and-fallback.kav) | basic | conformance | each has a family and a file: already a conformance test, linked, not copied |
| [conformance: font-installed-fonts-need-system](../../../conformance/14-standard-library/font-installed-fonts-need-system.kav) | misuse | negative | already a conformance test, linked, not copied |
| n/a | forms, inputs, nest, chain, edges, fails, stages | | `std.font` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
