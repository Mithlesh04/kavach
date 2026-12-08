# kavach-toml/limits

`[limits]` and `[limits.files]`: how long a file and a function may be, how strictly, and which files count ([12.1](../../../../docs/spec/12-maintainability.md#121-file-and-function-length)). A file over `file_lines` is a compile error and a function whose body is over `fn_lines` a warning at every `level` but `off`, both with the code `too-long` (13.6). The hand-written cases use `file_lines = 3`, which any case file passes, since its header lines count too. The tables mark the file's first line past the limit and the long function's `fn` line. The conformance tests in [12-maintainability](../../../conformance/12-maintainability/README.md) cover the `.kav` file limit, its exception and the function warning.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-keys.cases.toml](basic-keys.cases.toml) | basic | positive, 11 rows | each key with a valid value |
| [basic-level-off](basic-level-off.kav) | basic | positive | `level = "off"`: no limit is checked |
| [basic-level-warn.cases.toml](basic-level-warn.cases.toml) | basic | warning, 1 row | `level = "warn"`: a file past the limit is a warning |
| [basic-fn-lines.cases.toml](basic-fn-lines.cases.toml) | basic | warning, 3 rows | a function past `fn_lines` is a warning at every level but `off` |
| [edges-fn-lines-body-only](edges-fn-lines-body-only.kav) | edges | positive | `fn_lines` counts the body from `{` to `}`: signature lines before it don't count |
| [basic-exclude](basic-exclude.kav) | basic | positive | an excluded file isn't counted |
| [basic-include-without-kav](basic-include-without-kav.kav) | basic | positive | `include` without `.kav` files |
| [basic-file-exception-text](basic-file-exception-text.kav) | basic | positive | `[limits.files]` for a text file |
| [misuse-file-over-limit.cases.toml](misuse-file-over-limit.cases.toml) | misuse | negative, 2 rows | a file over `file_lines` |
| [misuse-include-other-file](misuse-include-other-file.kav) | misuse | negative | an included config file over the limit |
| [misuse-unknown-key.cases.toml](misuse-unknown-key.cases.toml) | misuse | negative, 4 rows | keys `[limits]` doesn't have |
| [mix.matrix.toml](mix.matrix.toml) | mix | positive | every key together |
| n/a | stages | | limits are checked when compiling (12.1), so every stage gives the same error or warning |
