# kavach-toml/file

The file `kavach.toml` as a whole: a program with none, one that sets nothing, sections it doesn't have, and sections working together. Every key has a default ([10.11](../../../../docs/spec/10-modules-and-packages/11-settings-reference.md)), so a file that sets nothing behaves as defaults only. A section that isn't listed is an error, so a misspelling is never ignored.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-no-kavach-toml](basic-no-kavach-toml.kav) | basic | positive | a lone file gets every default |
| [basic-defaults-only.cases.toml](basic-defaults-only.cases.toml) | basic | positive, 5 rows | empty, comment-only and nearly empty files set nothing |
| [mix-sections.matrix.toml](mix-sections.matrix.toml) | mix | positive | `[run]`, `[limits]`, `[log]`, `[capabilities]` and `[env.vars]` in one file |
| [misuse-unknown-section.cases.toml](misuse-unknown-section.cases.toml) | misuse | negative, 6 rows | a section kavach.toml doesn't have is an error |
| [recipes-shop-service](recipes-shop-service.kav) | recipes | positive | a shop's whole project settings, used by its program |
| [recipes-a-word-count-tool](recipes-a-word-count-tool.kav) | recipes | positive | a word-count tool: limits, test cases and warnings only |
| [recipes-a-strict-library](recipes-a-strict-library.kav) | recipes | positive | a library with no default capabilities and the NaN watch on |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 6 rows | the same settings with headers, in another order, as dotted keys, as inline tables, mixed, with comments |
| [nest-sub-sections-together](nest-sub-sections-together.kav) | nest | positive | `[log.levels]`, `[limits.files]`, `[env.vars]` and `[build.release]` in one file |
| [places-each-package-its-own-file](places-each-package-its-own-file.kav) | places | positive | a workspace root, a member and its dependency, each read for its own package |
| [edges-every-default-written](edges-every-default-written.kav) | edges | positive | every key written out with its default |
| n/a | inputs, types | | the file as a whole takes no value: each key's values and types are in its section's folder |
| n/a | chain | | a setting gives no value that feeds a next call |
| n/a | layout | | TOML's own layout (spaces, comments, blank lines) is read by the TOML reader; the tool's layout variants rewrite Kavach code only |
| n/a | fails | | a file that isn't valid TOML: the spec doesn't say what happens |
| n/a | stages | | the file is read when compiling, the same by every command |
