# std.font.load

`font.load(bytes) -> Font ! FontError` reads the font in an OpenType or TrueType file's bytes; bytes that aren't a font, or a cut or damaged file, are `BadFont`. A font is data, so it needs no capability. A `Font` has `ascent`, `descent` and `line_gap` in ems. Spec [14.31](../../../../docs/spec/14-standard-library/31-font.md).

The cases build the font from a small TrueType file written in the program as base64 (`runtime/font/src/sample.ttf`, as the conformance tests do), so they read no file.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-sample-font](basic-sample-font.kav) | basic | positive | loaded, one letter shaped |
| [fails-empty-bytes](fails-empty-bytes.kav) | fails | failure | `Bytes([])` is `BadFont` |
| [misuse-takes-bytes](misuse-takes-bytes.kav) | misuse | negative | a path instead of bytes |
| n/a | inputs, chain, edges | | cut files and bytes that aren't a font: in the conformance tests |
| [conformance: font-metrics-are-in-ems](../../../conformance/14-standard-library/README.md) | nest | conformance | the line spacing from its metrics: already a conformance test, linked, not copied |
| n/a | forms, layout, types, places, mix, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
