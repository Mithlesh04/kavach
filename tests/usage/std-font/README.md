# std-font

Usage tests for `std.font` ([spec 14.31](../../../docs/spec/14-standard-library/31-font.md)): fonts as values, shaped into glyphs and drawn into atlases. Every case builds its font from bytes in the program, so none reads a file, except the installed fonts (14.31.1): those cases say `Needs: machine`, as what is installed depends on the machine. The system's fonts (14.31.2) are read under a fake `System`.

| Item | Covers | Cases |
|---|---|---|
| [load](load/README.md) | `font.load`, `Font`'s metrics, `FontError` | 3 |
| [shape](shape/README.md) | `f.shape`, `Line`, `Glyph` | 4 |
| [atlas](atlas/README.md) | `f.atlas`, `atlas.add`, `Atlas`, `GlyphBox` | 4 |
| [installed](installed/README.md) | `font.installed`, `InstalledFont` | 1 |
| [fallback](fallback/README.md) | `font.fallback`, `installed.load` | 1 |
| [system-ui](system-ui/README.md) | `font.system_ui` | 1 |
| [fixed-width](fixed-width/README.md) | `font.fixed_width` | 1 |
