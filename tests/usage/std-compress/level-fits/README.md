# std.compress.level_fits

`compress.level_fits(format: Format, level: Int?) -> Bool`: whether `level` is one of `format`'s levels; `none` always is. Gzip and deflate take 0 to 9, zstd 1 to 22, brotli 0 to 11, lz4 only 0. Spec [14.21](../../../../docs/spec/14-standard-library/21-compress.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-zstd-19](basic-zstd-19.kav) | basic | positive | zstd 19 |
| [forms-named-arguments](forms-named-arguments.kav) | forms | positive | `format:` and `level:` by name |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-level-from-settings](inputs-a-level-from-settings.kav) | inputs | positive | a variable, `none` |
| n/a | types | | takes a `Format` and an `Int?`, gives a `Bool`; `none` is in inputs |
| [nest-guard-before-encoding](nest-guard-before-encoding.kav) | nest | positive | inside an `if` before `encode` |
| [chain-filter-the-levels](chain-filter-the-levels.kav) | chain | positive | inside `filter` |
| [places-in-a-require](places-in-a-require.kav) | places | positive | in a function's `require` |
| [mix-settings-as-tuples](mix-settings-as-tuples.kav) | mix | positive | tuples, `for` and `from_name` |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 6 rows | nested `for` with `break`, counts in a dict, a guarded `match`, a record method, frozen tuples, a module constant |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 14 rows | each format's ends and one past |
| [misuse-the-arguments-swapped](misuse-the-arguments-swapped.kav) | misuse | negative | level first |
| n/a | fails | | never fails: any level gives `true` or `false` |
| [recipes-fall-back-to-the-usual-level](recipes-fall-back-to-the-usual-level.kav) | recipes | positive | a level from settings, or the usual one |
| [recipes-check-settings-from-json](recipes-check-settings-from-json.kav) | recipes | positive | settings from JSON checked: unknown format, level out of range |
| [recipes-the-highest-level-that-fits](recipes-the-highest-level-that-fits.kav) | recipes | positive | an asked level lowered to the highest that fits |
| n/a | stages | | no `require` and no sized result: the result is the same whether its values are known while compiling or worked out while running |

Every format's range: conformance [compress-levels-fit-each-formats-range](../../../conformance/14-standard-library/compress-levels-fit-each-formats-range.kav).
