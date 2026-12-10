# std.font.atlas

`f.atlas(text, size) -> Atlas` draws each glyph that shaping `text` uses into one image, as distances to the glyph's edge, so it draws sharp at any size; `exact: true` draws coverage for `size` only. `atlas.add(f, text)` adds the glyphs it lacks below the old ones. An `Atlas` has `image`, `size`, `spread` (an eighth of `size`, at least 2), `boxes` by glyph number, and `exact`. Spec [14.31](../../../../docs/spec/14-standard-library/31-font.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-box-for-each-glyph](basic-a-box-for-each-glyph.kav) | basic | positive | boxes for letters, none for a space |
| [inputs-exact-and-spread](inputs-exact-and-spread.kav) | inputs | positive | `exact: true`; the spread at 48 and at 8 |
| [chain-add-grows-the-image](chain-add-grows-the-image.kav) | chain | positive | `add` twice; nothing new keeps the size |
| [misuse-boxes-is-a-dict](misuse-boxes-is-a-dict.kav) | misuse | negative | a dict's item kept as if never missing |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 2 rows | arguments passed by name |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 2 rows | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 2 rows | the types it takes and gives, written out |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside another call or expression |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 2 rows | in a function, a lambda, a loop, a `match` arm and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with control flow, errors, optionals, records and dicts |
| [edges-limits.cases.toml](../edges-limits.cases.toml) | edges | positive, 2 rows | the smallest and largest size, text with nothing to draw, a cut file |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 2 rows | arguments missing, extra or of the wrong type |
| [fails-contracts-broken-while-running.cases.toml](../fails-contracts-broken-while-running.cases.toml) | fails | failure, 2 rows | a size outside 1 to 1,000 worked out while running: a panic |
| [stages-known-while-compiling.cases.toml](../stages-known-while-compiling.cases.toml) | stages | negative, 1 row | a size written in the code that breaks the contract: refused while compiling |
| [recipes-a-text-field-grows-its-atlas](recipes-a-text-field-grows-its-atlas.kav) | recipes | positive | a text field adds each typed letter to its atlas: only a letter it lacks makes the image grow |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
