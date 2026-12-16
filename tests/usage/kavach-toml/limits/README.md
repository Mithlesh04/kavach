# kavach-toml/limits

`[limits]` and `[limits.files]`: how long a file and a function may be, how strictly, and which files count ([12.1](../../../../docs/spec/12-maintainability.md#121-file-and-function-length)). A file over `file_lines` is a compile error and a function whose body is over `fn_lines` a warning at every `level` but `off`, both with the code `too-long` (13.6). The hand-written cases use `file_lines = 3`, which any case file passes, since its header lines count too. The tables mark the file's first line past the limit and the long function's `fn` line. The conformance tests in [12-maintainability](../../../conformance/12-maintainability/README.md) cover the `.kav` file limit, its exception and the function warning.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-keys.cases.toml](basic-keys.cases.toml) | basic | positive, 11 rows | each key with a valid value |
| [basic-level-off](basic-level-off.kav) | basic | positive | `level = "off"`: no limit is checked |
| [basic-level-warn.cases.toml](basic-level-warn.cases.toml) | basic | warning, 1 row | `level = "warn"`: a file past the limit is a warning |
| [basic-fn-lines.cases.toml](basic-fn-lines.cases.toml) | basic | warning, 3 rows | a function past `fn_lines` is a warning at every level but `off` |
| [edges-fn-lines-body-only](edges-fn-lines-body-only.kav) | edges | positive | `fn_lines` counts the body from `{` to `}`: signature lines before it don't count |
| [edges-an-excluded-files-long-function](edges-an-excluded-files-long-function.kav) | edges | positive | an excluded `.kav` file's long function gets no warning |
| [basic-exclude](basic-exclude.kav) | basic | positive | an excluded file isn't counted |
| [basic-include-without-kav](basic-include-without-kav.kav) | basic | positive | `include` without `.kav` files |
| [basic-file-exception-text](basic-file-exception-text.kav) | basic | positive | `[limits.files]` for a text file |
| [misuse-file-over-limit.cases.toml](misuse-file-over-limit.cases.toml) | misuse | negative, 2 rows | a file over `file_lines` |
| [misuse-include-other-file](misuse-include-other-file.kav) | misuse | negative | an included config file over the limit |
| [misuse-patterns-that-match.cases.toml](misuse-patterns-that-match.cases.toml) | misuse | negative, 8 rows | `*` for a name or a part of one, `**` for no folder and for two, an exact path |
| [misuse-unknown-key.cases.toml](misuse-unknown-key.cases.toml) | misuse | negative, 4 rows | keys `[limits]` doesn't have |
| [mix.matrix.toml](mix.matrix.toml) | mix | positive | every key together |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 7 rows | a file's own limit under a header, as a literal key, an inline table, dotted keys, and as `0x3` and `1_0` |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 7 rows | `file_lines` and `fn_lines` at a file's and a body's own length and above, `warn`, and `off` with limits of 1 |
| [inputs-patterns-that-dont-match.cases.toml](inputs-patterns-that-dont-match.cases.toml) | inputs | positive, 7 rows | files no pattern of `include` matches, or that `exclude` names, or in a folder with its own `kavach.toml` |
| [nest-files-for-two-modules](nest-files-for-two-modules.kav) | nest | positive | `[limits.files]` for the entry and a module in a folder |
| [places-dependency-not-counted](places-dependency-not-counted.kav) | places | positive | a dependency's files aren't counted; a member's own `[limits]` are [syntax/workspace mix-root-limits-not-on-members](../../syntax/workspace/mix-root-limits-not-on-members.kav) |
| [recipes-team-limits](recipes-team-limits.kav) | recipes | positive | a team's limits with an exception for a data table |
| [recipes-docs-kept-short](recipes-docs-kept-short.kav) | recipes | positive | guides held to the limit, the changes file left out |
| [recipes-warnings-while-prototyping](recipes-warnings-while-prototyping.kav) | recipes | positive | tight limits as warnings, none reported |
| [recipes-small-functions-by-rule](recipes-small-functions-by-rule.kav) | recipes | positive | `fn_lines = 12`, small named steps |
| n/a | types | | each key takes one TOML type (10.11): whole numbers, a level word, lists of patterns; another type isn't covered (group README) |
| n/a | chain | | a setting gives no value that feeds a next call |
| n/a | fails | | limits are checked when compiling (12.1): nothing about them fails while running |
| n/a | layout | | TOML's own layout (spaces, comments, blank lines) is read by the TOML reader; the tool's layout variants rewrite Kavach code only |
| n/a | stages | | limits are checked when compiling (12.1), so every stage gives the same error or warning |
