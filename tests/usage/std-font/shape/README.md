# std.font.shape

`f.shape(text, size) -> Line` shapes `text` at `size` pixels to the em (1 to 1,000; outside is a contract failure): its glyphs, each with `id`, `x`, `y`, `cluster` and `advance`, and the line's `width`, in pixels. Spec [14.31](../../../../docs/spec/14-standard-library/31-font.md).

With the sample font (1,000 units to the em, `A` and `B` 700 wide, a space 300), a letter at 50 pixels is 35 pixels wide.

| Case | Category | Check | About |
|---|---|---|---|
| [chain-widths-of-words](chain-widths-of-words.kav) | chain | positive | words split, shaped, summed |
| [edges-empty-text](edges-empty-text.kav) | edges | positive | `""` has no glyphs |
| [fails-size-past-1000](fails-size-past-1000.kav) | fails | failure | size 1001 panics |
| [misuse-size-is-a-float](misuse-size-is-a-float.kav) | misuse | negative | an `Int` size |
| n/a | basic, inputs, nest | | glyph numbers, places, clusters and advances, sizes 1 and 1,000: in the conformance tests |
| n/a | forms, layout, types, places, mix, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
