# std.font.atlas

`f.atlas(text, size) -> Atlas` draws each glyph that shaping `text` uses into one image, as distances to the glyph's edge, so it draws sharp at any size; `exact: true` draws coverage for `size` only. `atlas.add(f, text)` adds the glyphs it lacks below the old ones. An `Atlas` has `image`, `size`, `spread` (an eighth of `size`, at least 2), `boxes` by glyph number, and `exact`. Spec [14.31](../../../../docs/spec/14-standard-library/31-font.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-box-for-each-glyph](basic-a-box-for-each-glyph.kav) | basic | positive | boxes for letters, none for a space |
| [inputs-exact-and-spread](inputs-exact-and-spread.kav) | inputs | positive | `exact: true`; the spread at 48 and at 8 |
| [chain-add-grows-the-image](chain-add-grows-the-image.kav) | chain | positive | `add` twice; nothing new keeps the size |
| [misuse-boxes-is-a-dict](misuse-boxes-is-a-dict.kav) | misuse | negative | a dict's item kept as if never missing |
| n/a | nest, edges | | distances, coverage, colour glyphs and sizes past 1,000: in the conformance tests |
| n/a | forms, layout, types, places, mix, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
