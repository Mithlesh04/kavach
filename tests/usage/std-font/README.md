# std-font

Usage tests for `std.font` ([spec 14.31](../../../docs/spec/14-standard-library/31-font.md)): fonts as values, shaped into glyphs and drawn into atlases. Every case builds its font from bytes in the program, so none reads a file or the fonts installed on the machine (`font.installed`, `font.fallback` depend on the machine, and are left out).

| Item | Covers | Cases |
|---|---|---|
| [load](load/README.md) | `font.load`, `Font`'s metrics, `FontError` | 3 |
| [shape](shape/README.md) | `f.shape`, `Line`, `Glyph` | 4 |
| [atlas](atlas/README.md) | `f.atlas`, `atlas.add`, `Atlas`, `GlyphBox` | 4 |
